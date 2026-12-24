//! Reading a repository for a window, cloning and creating repositories, and the folders or
//! `gitcraft://` links a launch hands over. Both interfaces call these.

use crate::actions::{Engine, UndoInfo};
use crate::metrics::INITIAL_COMMITS;
use crate::{external, git, graph, manage, operation, prefs, read_jobs, rewrite};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A repository as the window shows it: its data, the graph lanes, and where history paging
/// continues.
#[derive(Clone, Serialize)]
pub struct RepoView {
    pub path: String,
    pub name: String,
    #[serde(flatten)]
    pub data: git::RepoData,
    pub graph: graph::GraphLayout,
    pub history_cursor: Option<HistoryCursor>,
    pub undo: UndoInfo,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HistoryCursor {
    pub revs: Vec<String>,
    pub offset: usize,
    pub layout: graph::LayoutCursor,
    #[serde(default)]
    pub filter: git::HistoryFilter,
    /// Stashes made on commits further down, placed when their page loads.
    #[serde(default)]
    pub stashes: Vec<git::Stash>,
    /// The order the first page was read in (`--date-order`, or Git's plain order).
    #[serde(default = "date_order")]
    pub date_order: bool,
    /// The start of every commit id listed so far, to check Git's plain order with.
    #[serde(skip)]
    pub seen: std::collections::HashSet<u64>,
}

fn date_order() -> bool {
    true
}

#[derive(Serialize)]
pub struct HistoryPage {
    pub commits: Vec<git::Commit>,
    pub graph: graph::GraphLayout,
    pub has_more: bool,
    pub history_cursor: Option<HistoryCursor>,
}

/// Housekeeping threads [`open_repo`] started that haven't finished.
static HOUSEKEEPING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many housekeeping threads [`open_repo`] started are still running (from before they start
/// any Git process until they are done). For the back-end benchmark, which waits for them so
/// their Git processes count towards the open that started them.
#[doc(hidden)]
pub fn housekeeping_running() -> usize { HOUSEKEEPING.load(std::sync::atomic::Ordering::Acquire) }

/// Read a repository: its first `max` commits, branches, status and the graph layout.
pub fn open_repo(engine: &Engine, path: &str, max: Option<usize>, view: Option<git::RefView>) -> Result<RepoView, String> {
    // Tabs saved by versions that turned /Users/x into \Users\x on macOS/Linux: restore the slashes.
    let path = if cfg!(not(windows)) && path.starts_with('\\') { path.replace('\\', "/") } else { path.to_owned() };
    let p = PathBuf::from(&path);
    if !p.exists() {
        return Err(tr!("core-system-the-folder-doesnt-exist", path = path));
    }
    let root = git::repo_root(&p).ok_or_else(|| tr!("core-system-is-not-a-git-repository", path = path))?;
    // Housekeeping that the history doesn't wait for.
    let cleanup_root = root.clone();
    HOUSEKEEPING.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    std::thread::spawn(move || {
        struct Done;
        impl Drop for Done { fn drop(&mut self) { HOUSEKEEPING.fetch_sub(1, std::sync::atomic::Ordering::AcqRel); } }
        let _done = Done;
        let operation = operation::lock_for(&cleanup_root);
        if let Ok(_guard) = operation.try_lock() {
            rewrite::cleanup_replay_files(&cleanup_root);
        };
    });
    let view = view.unwrap_or_default();
    // Windows paths use backslashes; on macOS/Linux the path must stay as-is (a blanket replace turns /Users/x into \Users\x).
    let root_s = if cfg!(windows) { root.to_string_lossy().replace('/', "\\") } else { root.to_string_lossy().into_owned() };
    // The undo history is found beside the repository's Git folder: looked up while the
    // history is read.
    let (data, undo) = std::thread::scope(|s| {
        let undo = s.spawn(crate::read_jobs::inherit(|| engine.undo_info(&root_s)));
        let data = git::load_view_checked(&root, max.unwrap_or(INITIAL_COMMITS).clamp(prefs::MIN_INITIAL_COMMITS, 5000), &view);
        (data, undo.join().unwrap_or_default())
    });
    let mut data = data?;
    let pinned_sha = view.pinned.as_ref().and_then(|p| data.refs.iter().find(|r| &r.full == p)).map(|r| r.sha.clone());
    let mut layout = graph::LayoutCursor::new(pinned_sha.as_deref());
    // Stashes are rows of the graph too, unless the history is filtered.
    let loaded = data.commits.len();
    let pending = if view.filter.is_active() { Vec::new() } else { place_stashes(&mut data.commits, data.stashes.clone()) };
    if data.commits.len() != loaded {
        data.index_of = data.commits.iter().enumerate().map(|(i, c)| (c.sha.clone(), i)).collect();
    }
    let graph = layout.append(&data.commits);
    let seen = if data.history_date_order { Default::default() } else {
        let mut seen = std::collections::HashSet::new();
        git::plain_order_holds(&data.commits, &mut seen);
        seen
    };
    let history_cursor = data.has_more.then(|| HistoryCursor { revs: data.history_revs.clone(), offset: loaded, layout, filter: view.filter.clone(), stashes: pending, date_order: data.history_date_order, seen });
    Ok(RepoView { name: git::repo_name(&root), undo, path: root_s, data, graph, history_cursor })
}

/// The next page of history after `cursor`.
pub fn history_page(path: &str, mut cursor: HistoryCursor, max: Option<usize>) -> Result<HistoryPage, String> {
    let (mut commits, has_more) = git::history_page_in(Path::new(path), &cursor.revs, cursor.offset, max.unwrap_or(2000).clamp(100, 5000), &cursor.filter, cursor.date_order, &mut cursor.seen)?;
    cursor.offset += commits.len();
    cursor.stashes = place_stashes(&mut commits, std::mem::take(&mut cursor.stashes));
    let graph = cursor.layout.append(&commits);
    Ok(HistoryPage { commits, graph, has_more, history_cursor: has_more.then_some(cursor) })
}

/// Put each stash into `commits` as a row of its own, at its date but above the commit it was
/// made on, with that commit as its only parent, so the graph draws it as a short branch.
/// Returns the stashes whose commit isn't among `commits` (a later page has it).
pub fn place_stashes(commits: &mut Vec<git::Commit>, stashes: Vec<git::Stash>) -> Vec<git::Stash> {
    let mut later = Vec::new();
    for s in stashes {
        let Some(base) = commits.iter().position(|c| c.sha == s.base) else {
            later.push(s);
            continue;
        };
        let at = commits[..base].iter().position(|c| c.time <= s.time).unwrap_or(base);
        commits.insert(at, git::Commit { sha: s.sha.clone(), parents: vec![s.base.clone()], author: s.author.clone(), email: s.email.clone(), time: s.time, summary: s.display_message().to_owned(), body: String::new() });
    }
    later
}

/// One commit's full message, author and parents.
pub fn commit_details(path: &str, sha: &str) -> Result<git::Commit, String> {
    let output = git::run(Path::new(path), &["log", "--encoding=UTF-8", "--no-walk", "-1", "--format=%H%x00%P%x00%aN%x00%aE%x00%at%x00%s%x00%b%x00", sha, "--"]);
    if !output.ok {
        return Err(output.message());
    }
    git::parse_commits(&output.stdout).into_iter().next().ok_or_else(|| tr!("core-system-the-selected-commit-is-no-longer").into())
}

/// The files a commit changed.
pub fn commit_files(path: &str, sha: &str) -> Vec<git::CommitFile> {
    let dir = PathBuf::from(path);
    let o = git::run(&dir, &["rev-list", "--parents", "-n1", sha]);
    let parents: Vec<String> = o.stdout.split_whitespace().skip(1).map(|s| s.to_string()).collect();
    let c = git::Commit { sha: sha.to_owned(), parents, author: String::new(), email: String::new(), time: 0, summary: String::new(), body: String::new() };
    git::commit_file_entries(&dir, &c)
}

/// A commit's files and its signature state (`%G?`), as the right panel shows them when the
/// commit is clicked. One `git show` gives its parents, the signature state and the files changed
/// against its first parent (all files for a root commit), where [`commit_files`] and
/// [`commit_signature`] took a `rev-list`, a `diff` and a `log`. When that read fails they are
/// asked as before, so the answer is the same either way.
pub fn commit_files_and_signature(path: &str, sha: &str) -> (Vec<git::CommitFile>, String) {
    let dir = Path::new(path);
    // UTF-8 whatever i18n.logOutputEncoding says: in UTF-16 the header would be full of NULs.
    let output = git::run(dir, &["show", "--no-color", "--no-show-signature", "--encoding=UTF-8", "--root", "--diff-merges=first-parent", "--name-status", "-z", "-M",
        "--format=%P%x00%G?", "--end-of-options", sha, "--"]);
    // "<parents>\0<signature state>\0", a newline when files follow, then the name-status records.
    let parsed = output.ok.then(|| {
        let mut fields = output.stdout.splitn(3, '\0');
        let parents: Vec<String> = fields.next()?.split_whitespace().map(str::to_owned).collect();
        let signature = fields.next()?.trim().to_owned();
        let files = git::parse_name_status(fields.next().unwrap_or_default().trim_start_matches('\n'));
        Some((parents, signature, files))
    }).flatten();
    let Some((parents, signature, files)) = parsed else {
        return (commit_files(path, sha), commit_signature(path, sha).unwrap_or_default());
    };
    let signature = signature_with_console(path, sha, signature);
    let commit = git::Commit { sha: sha.to_owned(), parents, author: String::new(), email: String::new(), time: 0, summary: String::new(), body: String::new() };
    // A root commit's files were listed by `diff-tree`, which leaves out the `diff.*` settings
    // (`diff.orderFile`, `diff.ignoreSubmodules`) that `show` follows: list them that way still.
    let files = if commit.parents.is_empty() { git::commit_files(dir, &commit) } else { files };
    (git::stash_untracked_entries(dir, &commit, files), signature)
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum TreeKind {
    Directory,
    File,
    Submodule,
    UnsupportedPath,
}

pub struct TreeEntry {
    pub name: String,
    pub kind: TreeKind,
    pub oid: String,
}

/// Read one level of a historical tree without touching the index or working directory.
pub fn commit_directory(path: &str, sha: &str, folder: &str) -> Result<Vec<TreeEntry>, String> {
    if !matches!(sha.len(), 40 | 64) || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(tr!("core-system-the-selected-commit-is-invalid").into());
    }
    let tree = if folder.is_empty() { sha.to_owned() } else { format!("{sha}:{folder}") };
    let command = git::git_command(Path::new(path), &["ls-tree", "-z", &tree]);
    let output = read_jobs::run_bytes(command, 64 * 1024 * 1024, None);
    if !output.ok {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(parse_commit_directory(&output.stdout))
}

fn parse_commit_directory(stdout: &[u8]) -> Vec<TreeEntry> {
    let mut entries: Vec<TreeEntry> = stdout.split(|byte| *byte == 0).filter_map(|row| {
        let tab = row.iter().position(|byte| *byte == b'\t')?;
        let (metadata, name) = (&row[..tab], &row[tab + 1..]);
        let mut fields = std::str::from_utf8(metadata).ok()?.split_whitespace();
        let _mode = fields.next()?;
        let kind = match fields.next()? {
            "tree" => TreeKind::Directory,
            "blob" => TreeKind::File,
            "commit" => TreeKind::Submodule,
            _ => return None,
        };
        let (name, kind) = match std::str::from_utf8(name) {
            Ok(name) => (name.to_owned(), kind),
            Err(_) => (name.escape_ascii().to_string(), TreeKind::UnsupportedPath),
        };
        Some(TreeEntry { name, kind, oid: fields.next()?.into() })
    }).collect();
    entries.sort_by(|a, b| (a.kind != TreeKind::Directory).cmp(&(b.kind != TreeKind::Directory)).then(a.name.cmp(&b.name)));
    entries
}

#[cfg(test)]
#[test]
fn historical_directory_keeps_valid_entries_beside_unsupported_paths() {
    let entries = parse_commit_directory(b"100644 blob abc\tbroken\xff.txt\x00100644 blob def\tvalid.txt\0");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].kind, TreeKind::UnsupportedPath);
    assert_eq!(entries[0].name, "broken\\xff.txt");
    assert_eq!(entries[1].kind, TreeKind::File);
    assert_eq!(entries[1].name, "valid.txt");
}

/// The signature state of a commit (`%G?`: G good, B bad, N none ...).
pub fn commit_signature(path: &str, sha: &str) -> Result<String, String> {
    let output = git::run(Path::new(path), &["log", "--encoding=UTF-8", "-1", "--no-show-signature", "--format=%G?", "--end-of-options", sha, "--"]);
    if output.ok { Ok(signature_with_console(path, sha, output.stdout.trim().to_owned())) } else { Err(output.message()) }
}

/// `signature`, or on Windows, when it is `E` (couldn't be checked) or `B` (bad, which is also
/// what a failing SSH verifier gives) from a read started without a console, the state read again
/// with the console: the verifier Git started may need one. Both are rare, so this seldom costs a
/// second read.
fn signature_with_console(path: &str, sha: &str, signature: String) -> String {
    if !cfg!(windows) || !matches!(signature.as_str(), "E" | "B") {
        return signature;
    }
    let output = read_jobs::with_console(|| git::run(Path::new(path), &["log", "--encoding=UTF-8", "-1", "--no-show-signature", "--format=%G?", "--end-of-options", sha, "--"]));
    if output.ok { output.stdout.trim().to_owned() } else { signature }
}

/// Whether `sha` is already on the checked-out branch's upstream.
pub fn head_is_upstream(path: &str, sha: &str) -> bool {
    if !matches!(sha.len(), 40 | 64) || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return false;
    }
    let dir = Path::new(path);
    let upstream = git::run(dir, &["rev-parse", "--verify", "@{upstream}"]);
    upstream.ok && git::run(dir, &["merge-base", "--is-ancestor", sha, upstream.stdout.trim()]).ok
}

/// The hosting service of a repository's origin (or first) remote.
pub fn remote_of(path: &str, gitlab_host: &str) -> Result<crate::hosting::RemoteRepo, String> {
    try_remote_of(path, gitlab_host)?.ok_or_else(|| tr!("core-system-this-repositorys-remote-isnt-on-a").to_owned())
}

pub fn try_remote_of(path: &str, gitlab_host: &str) -> Result<Option<crate::hosting::RemoteRepo>, String> {
    let dir = Path::new(path);
    let remotes = git::run(dir, &["remote"]);
    if !remotes.ok { return Err(remotes.message()); }
    let remote = remotes.stdout.lines().find(|name| *name == "origin").or_else(|| remotes.stdout.lines().next());
    let Some(remote) = remote else { return Ok(None); };
    let url = git::run(dir, &["remote", "get-url", "--", remote]);
    if !url.ok { return Err(url.message()); }
    Ok(crate::hosting::parse_remote(url.stdout.trim(), gitlab_host))
}

/// What an interactive rebase onto `base` would replay, and the state it expects to find.
pub fn rebase_plan(path: &str, base: &str) -> Result<(rewrite::PlanState, Vec<git::Commit>), String> {
    let dir = Path::new(path);
    let lock = operation::lock_for(dir);
    let _guard = read_jobs::lock(&lock)?;
    let expected = rewrite::plan_state(dir, base)?;
    let commits = rewrite::rebase_commits(dir, base)?;
    Ok((expected, commits))
}

/// Create a repository in a new, empty folder `parent/name`.
pub fn init_repo(engine: &Engine, parent: &str, name: &str, options: Option<manage::InitOptions>) -> Result<manage::InitOutcome, String> {
    let name = name.trim();
    if name.is_empty() || Path::new(name).components().count() != 1 || !matches!(Path::new(name).components().next(), Some(std::path::Component::Normal(_))) {
        return Err(tr!("core-system-enter-a-folder-name-without-parent").into());
    }
    let dir = PathBuf::from(parent).join(name);
    let nonempty = match std::fs::read_dir(&dir) {
        Ok(mut entries) => entries.next().transpose().map_err(|e| e.to_string())?.is_some(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => return Err(error.to_string()),
    };
    if nonempty {
        return Err(tr!("core-system-choose-an-empty-folder-for-a").into());
    }
    let opts = options.unwrap_or_default();
    if !opts.license.is_empty() && !crate::licenses::TEMPLATES.iter().any(|(id, _)| *id == opts.license) {
        return Err(tr!("core-system-unknown-license-template").into());
    }
    let branch = if opts.branch.trim().is_empty() { "main" } else { opts.branch.trim() };
    // Git init can leave a partial .git directory behind when -b is invalid.
    let existing = Path::new(parent).ancestors().find(|path| path.is_dir()).unwrap_or(Path::new("."));
    let check = git::run(existing, &["check-ref-format", "--branch", branch]);
    if !check.ok || check.stdout.trim() != branch {
        return Err(tr!("core-git-enter-a-valid-name-git-reserves", kind = "branch"));
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let o = engine.git(&dir, &["init", "-b", branch]);
    if !o.ok {
        return Err(o.message());
    }
    let f = manage::init_files(&dir, name, &opts, &|a: &[&str]| engine.git(&dir, a));
    if !f.ok {
        return Err(f.message());
    }
    Ok(manage::initialize_lfs(&dir, opts.lfs, &|args| engine.git(&dir, args)))
}

/// What the Clone dialog can ask for besides the address and folder.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct CloneOptions {
    /// Only the newest this-many commits (--depth).
    pub depth: Option<u32>,
    /// Only commits newer than this date, YYYY-MM-DD (--shallow-since).
    pub since: Option<String>,
    /// Clone just this branch (--single-branch --branch).
    pub branch: Option<String>,
    /// Extra flags parsed as quoted argument fields without shell expansion.
    pub custom_flags: Option<String>,
    /// Start with a sparse checkout (--sparse) and check out only `sparse_paths`.
    pub sparse: Option<bool>,
    pub sparse_paths: Option<Vec<String>>,
    /// Leave file contents out of the first download (--filter blob:none).
    pub blobless: Option<bool>,
    pub folder_name: Option<String>,
    pub initialize_submodules: Option<bool>,
}

/// The `git clone` arguments in a fixed order: branch, depth, progress, since, custom flags, sparse, filter.
pub fn clone_args(o: &CloneOptions) -> Result<Vec<String>, String> {
    let mut a: Vec<String> = Vec::new();
    if let Some(b) = o.branch.as_deref().map(str::trim).filter(|b| !b.is_empty()) {
        a.extend(["--single-branch".to_string(), "--branch".to_string(), b.to_string()]);
    }
    if let Some(d) = o.depth.filter(|d| *d > 0) {
        a.extend(["--depth".to_string(), d.to_string()]);
    }
    a.push("--progress".into());
    if let Some(since) = o.since.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        a.extend(["--shallow-since".to_string(), since.to_string()]);
    }
    if o.initialize_submodules == Some(true) {
        a.push("--recurse-submodules".into());
    }
    if let Some(flags) = o.custom_flags.as_deref() {
        a.extend(external::argument_fields(flags)?);
    }
    if o.sparse == Some(true) {
        a.push("--sparse".into());
    }
    if o.blobless == Some(true) {
        a.extend(["--filter".to_string(), "blob:none".to_string()]);
    }
    Ok(a)
}

pub fn valid_clone_folder(name: &str) -> bool {
    !name.is_empty() && !matches!(name, "." | "..") && !name.ends_with([' ', '.']) &&
        !name.chars().any(|character| character.is_control() || matches!(character, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) &&
        (!cfg!(windows) || {
            let base = name.split('.').next().unwrap_or_default().to_ascii_uppercase();
            !matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL") &&
                !["COM", "LPT"].iter().any(|prefix| base.strip_prefix(prefix).is_some_and(|suffix| matches!(suffix, "1"|"2"|"3"|"4"|"5"|"6"|"7"|"8"|"9"|"¹"|"²"|"³")))
        })
}

pub fn clone_folder_base(url: &str) -> String {
    let parsed = url.contains("://").then(|| url::Url::parse(url).ok()).flatten();
    let path = parsed.as_ref().map(|url| url.path()).unwrap_or(url);
    let part = path.trim_end_matches(['/', '\\']).rsplit(['/', '\\', ':']).next().unwrap_or_default();
    let name = part.strip_suffix(".git").unwrap_or(part);
    if valid_clone_folder(name) { name.into() } else { "repository".into() }
}

pub fn available_clone_folder(parent: &Path, base: &str) -> Result<String, String> {
    for n in 1..=1000 {
        let name = if n == 1 { base.to_owned() } else { format!("{base}-{n}") };
        match std::fs::symlink_metadata(parent.join(&name)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(name),
            Err(error) => return Err(error.to_string()),
            Ok(_) => {}
        }
    }
    Err(tr!("core-system-no-available-clone-folder-name-was").into())
}

/// A free folder name in `parent` for a clone of `url`.
pub fn suggest_clone_folder(url: &str, parent: &str) -> Result<String, String> {
    available_clone_folder(Path::new(parent), &clone_folder_base(url.trim()))
}

// Manual and workspace clones can overlap, even for the same URL or parent.
// Never let progress, cancellation or cleanup for one target another invocation.
fn clone_job_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("clone-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// The clone form takes repository-relative paths. Non-cone patterns without a
/// leading slash would include matching names at every depth.
fn sparse_clone_pattern(path: &str) -> String {
    let mut pattern = String::from("/");
    let path = path.strip_prefix("./").unwrap_or(path).trim_start_matches('/');
    for ch in path.chars() {
        if matches!(ch, '*' | '?' | '[' | ']' | '\\') { pattern.push('\\'); }
        pattern.push(ch);
    }
    pattern
}

/// Clone into a new folder in the selected parent.
pub fn clone_repo(engine: &Engine, url: &str, parent: &str, options: Option<CloneOptions>) -> Result<String, String> {
    let url = url.trim().to_owned();
    if url.is_empty() || url.starts_with('-') || url.contains(['\r', '\n', '\0']) {
        return Err(tr!("core-system-enter-a-repository-url-or-path").into());
    }
    // Absolute, so Git (which runs in the parent folder) and the steps after it use one place.
    let parent = std::path::absolute(parent).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
    let opts = options.unwrap_or_default();
    let base = clone_folder_base(&url);
    let name = match opts.folder_name.as_deref().map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) if !valid_clone_folder(name) => return Err(tr!("core-system-use-a-single-valid-folder-name").into()),
        Some(name) => {
            let available = available_clone_folder(&parent, name)?;
            if available != name {
                return Err(tr!("core-system-folder-already-exists-try", name = name, available = available));
            }
            name.to_owned()
        }
        None => available_clone_folder(&parent, &base)?,
    };
    let dest = parent.join(&name);
    let dest_s = dest.to_string_lossy().into_owned();
    let mut args: Vec<String> = vec!["clone".into()];
    let clone_options = clone_args(&opts)?;
    let no_worktree = clone_options.iter().any(|flag| matches!(flag.as_str(), "--bare" | "--mirror" | "--no-checkout" | "-n"));
    let defer_checkout = !no_worktree && !manage::git_lfs_available(&parent);
    args.extend(clone_options.iter().cloned());
    // A local copy ignores history limits. Use Git’s normal transport for a shallow clone.
    let shallow = opts.depth.is_some_and(|depth| depth > 0) || opts.since.as_deref().is_some_and(|since| !since.trim().is_empty());
    if shallow && parent.join(&url).is_dir() && !clone_options.iter().any(|flag| flag == "--no-local") {
        args.push("--no-local".into());
    }
    if defer_checkout {
        args.push("--no-checkout".into());
    }
    args.extend(["--".into(), url]);
    args.push(dest_s);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let id = clone_job_id();
    let o = engine.job(&id, "clone", &parent, &refs);
    if !o.ok {
        return Err(o.message());
    }
    if defer_checkout {
        if manage::tree_uses_lfs(&dest, "HEAD")? {
            return Err(tr!("core-system-lfs-required-history-downloaded", folder = dest.display()));
        }
        let head = git::run(&dest, &["rev-parse", "--verify", "HEAD"]);
        if head.ok {
            let out = engine.git(&dest, &["checkout", "-q", "HEAD"]);
            if !out.ok {
                return Err(out.message());
            }
        }
        let requested: Vec<_> = clone_options.iter().filter_map(|arg| arg.strip_prefix("--recurse-submodules=")).collect();
        if opts.initialize_submodules == Some(true) || !requested.is_empty() || clone_options.iter().any(|arg| arg == "--recurse-submodules" || arg == "--recursive") {
            let mut update = vec!["submodule", "update", "--init", "--recursive"];
            if clone_options.iter().any(|arg| arg == "--shallow-submodules") {
                update.push("--depth=1");
            }
            if clone_options.iter().any(|arg| arg == "--remote-submodules") {
                update.push("--remote");
            }
            if !requested.is_empty() {
                update.push("--");
                update.extend(requested);
            }
            let out = engine.job(&id, "submodules", &dest, &update);
            if !out.ok {
                return Err(tr!("core-system-the-repository-was-cloned-but-its", message = out.message()));
            }
        }
    }
    if opts.sparse == Some(true) && !no_worktree {
        // Only the chosen paths are checked out; with none, only the files in the top folder.
        let mut set: Vec<String> = vec!["sparse-checkout".into(), "set".into(), "--no-cone".into()];
        let paths: Vec<String> = opts.sparse_paths.unwrap_or_default().into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
        if !paths.is_empty() {
            set.push("--".into());
            set.extend(paths.iter().map(|path| sparse_clone_pattern(path)));
        } else {
            set.extend(["/*".into(), "!/*/".into()]);
        }
        let refs: Vec<&str> = set.iter().map(String::as_str).collect();
        let s = engine.git(&dest, &refs);
        if !s.ok {
            return Err(tr!("core-system-the-repository-was-cloned-but-the", message = s.message()));
        }
    }
    Ok(dest.to_string_lossy().into_owned())
}

/// Something a launch asks the window to open.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum LaunchIntent {
    Repository { path: String },
    Clone { url: String },
}

/// A `gitcraft://clone?url=` link, when it names a plain http(s) repository address.
pub fn clone_launch(value: &str) -> Option<LaunchIntent> {
    if value.len() > 8192 || value.chars().any(char::is_control) {
        return None;
    }
    let launch = url::Url::parse(value).ok()?;
    if launch.scheme() != "gitcraft" || launch.host_str() != Some("clone") || !matches!(launch.path(), "" | "/") ||
        launch.port().is_some() || !launch.username().is_empty() || launch.password().is_some() || launch.fragment().is_some() {
        return None;
    }
    let mut fields = launch.query_pairs();
    let (name, value) = fields.next()?;
    if name != "url" || fields.next().is_some() {
        return None;
    }
    clone_url(&value).map(|url| LaunchIntent::Clone { url })
}

/// A repository address a launch may ask to clone: plain http(s) with a host and a path, and no
/// credentials, query or fragment.
pub fn clone_url(value: &str) -> Option<String> {
    if value.chars().any(char::is_control) {
        return None;
    }
    let url = url::Url::parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() || !url.username().is_empty() ||
        url.password().is_some() || url.query().is_some() || url.fragment().is_some() || matches!(url.path(), "" | "/") {
        return None;
    }
    Some(url.into())
}

/// What the program's arguments ask to open: one folder, or a `gitcraft://` link. `args[0]` is
/// the program.
pub fn startup_paths(args: &[String], cwd: &Path) -> Vec<LaunchIntent> {
    let args = args.get(1..).unwrap_or_default();
    let args = if args.first().is_some_and(|arg| arg == "--") { &args[1..] } else { args };
    let Some(argument) = args.first().filter(|arg| !arg.starts_with('-')) else { return Vec::new() };
    if argument.starts_with("gitcraft:") {
        return clone_launch(argument).into_iter().collect();
    }
    let argument = explorer_argument(argument);
    let path = cwd.join(argument.as_ref());
    if path.is_dir() { vec![LaunchIntent::Repository { path: path.to_string_lossy().into_owned() }] } else { Vec::new() }
}

/// Explorer passes the folder as `"%1"`. For a drive root that is `"C:\"`, and Windows argument
/// parsing reads the `\"` as an escaped quote, so the program receives `C:"`. Restore the separator.
pub fn explorer_argument(argument: &str) -> std::borrow::Cow<'_, str> {
    match argument.strip_suffix('"') {
        Some(folder) if cfg!(windows) => std::borrow::Cow::Owned(format!("{folder}\\")),
        _ => std::borrow::Cow::Borrowed(argument),
    }
}

/// Run `f` as a cancellable read named `id` (see [`read_jobs`]).
pub fn read<T>(id: Option<String>, f: impl FnOnce() -> T) -> T {
    read_jobs::scope(id, f)
}

#[cfg(test)]
mod tests {
    #[test]
    fn clone_job_ids_are_per_invocation() {
        assert_ne!(super::clone_job_id(), super::clone_job_id());
    }

    use super::*;

    #[test]
    fn feature_clone_launch_requires_a_reviewable_web_url() {
        assert!(matches!(clone_launch("gitcraft://clone?url=https%3A%2F%2Fexample.invalid%2Fteam%2Fproject.git"), Some(LaunchIntent::Clone { .. })));
        for invalid in [
            "gitcraft://clone?url=file%3A%2F%2F%2Fproject",
            "gitcraft://clone?url=https%3A%2F%2Fname%40example.invalid%2Fproject",
            "gitcraft://clone?url=https%3A%2F%2Fexample.invalid%2Fproject%3Ftoken%3Dsecret",
            "gitcraft://clone?url=https%3A%2F%2Fexample.invalid%2Fproject&url=other",
        ] {
            assert!(clone_launch(invalid).is_none());
        }
    }

    #[test]
    fn explorer_drive_roots_keep_their_separator() {
        if cfg!(windows) {
            assert_eq!(explorer_argument("C:\""), "C:\\");
            assert_eq!(explorer_argument("D:\\repo\""), "D:\\repo\\");
        } else {
            assert_eq!(explorer_argument("folder\""), "folder\"");
        }
        assert_eq!(explorer_argument(r"C:\repo"), r"C:\repo");
    }

    #[test]
    fn clone_arguments_keep_a_fixed_order() {
        let all = CloneOptions {
            depth: Some(5),
            since: Some("2025-01-31".into()),
            branch: Some("dev".into()),
            custom_flags: Some("--no-tags   --quiet".into()),
            sparse: Some(true),
            sparse_paths: None,
            blobless: Some(true),
            ..Default::default()
        };
        assert_eq!(
            clone_args(&all).unwrap(),
            ["--single-branch", "--branch", "dev", "--depth", "5", "--progress", "--shallow-since", "2025-01-31", "--no-tags", "--quiet", "--sparse", "--filter", "blob:none"]
        );
        assert_eq!(clone_args(&CloneOptions::default()).unwrap(), ["--progress"]);
        let blank = CloneOptions { branch: Some("  ".into()), depth: Some(0), ..Default::default() };
        assert_eq!(clone_args(&blank).unwrap(), ["--progress"]);
    }

    #[test]
    fn stashes_sit_at_their_date_above_the_commit_they_were_made_on() {
        let commit = |sha: &str, time: i64, parents: &[&str]| git::Commit { sha: sha.into(), parents: parents.iter().map(|p| p.to_string()).collect(), author: String::new(), email: String::new(), time, summary: String::new(), body: String::new() };
        let stash = |sha: &str, base: &str, time: i64| git::Stash { index: 0, sha: sha.into(), message: format!("On main: {sha}"), base: base.into(), author: "A".into(), email: "a@example.invalid".into(), time };
        let mut commits = vec![commit("c3", 30, &["c2"]), commit("c2", 20, &["c1"]), commit("c1", 10, &[])];
        // s1 is newer than everything but was made on c2; s0 was made on c1 between c1 and c2;
        // s9's commit is on a later page.
        let later = place_stashes(&mut commits, vec![stash("s1", "c2", 40), stash("s0", "c1", 15), stash("s9", "c0", 5)]);
        let order: Vec<&str> = commits.iter().map(|c| c.sha.as_str()).collect();
        assert_eq!(order, ["s1", "c3", "c2", "s0", "c1"]);
        assert_eq!(commits[0].parents, ["c2"], "a stash row's only parent is its commit");
        assert_eq!(commits[0].summary, "s1");
        assert_eq!(later[0].source_branch(), Some("main"));
        assert_eq!(later[0].message, "On main: s9");
        assert_eq!(later.len(), 1);
        assert_eq!(later[0].sha, "s9");
    }

    #[test]
    fn clone_folders_come_from_the_address() {
        assert_eq!(clone_folder_base("https://example.invalid/team/project.git"), "project");
        assert_eq!(clone_folder_base("git@example.invalid:team/tool.git"), "tool");
        assert_eq!(clone_folder_base("https://example.invalid/"), "repository");
    }
}

#[cfg(test)]
mod commit_selection_tests {
    use super::*;

    /// Clicking a commit reads its files and signature state with one `git show`: for a root
    /// commit, a rename, a merge, an empty commit, a stash with untracked files and a signed
    /// commit the answer must equal what the separate reads give.
    #[test]
    fn one_read_gives_the_files_and_signature_the_separate_reads_give() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let path = dir.to_string_lossy().into_owned();
        let checked = |args: &[&str]| { let out = git::run(dir, args); assert!(out.ok, "{args:?}: {}", out.message()); out.stdout.trim().to_owned() };
        for args in [&["init", "-q", "-b", "main"][..], &["config", "user.name", "Test"], &["config", "user.email", "test@example.com"], &["config", "commit.gpgsign", "false"]] {
            checked(args);
        }
        let lines: String = (1..=30).map(|n| format!("line {n}\n")).collect();
        std::fs::write(dir.join("a.txt"), &lines).unwrap();
        std::fs::write(dir.join("b.txt"), "b\n").unwrap();
        checked(&["add", "."]);
        checked(&["commit", "-q", "-m", "root"]);
        let mut commits = vec![checked(&["rev-parse", "HEAD"])];
        checked(&["mv", "a.txt", "renamed.txt"]);
        std::fs::write(dir.join("renamed.txt"), lines.replace("line 3\n", "line three\n")).unwrap();
        std::fs::remove_file(dir.join("b.txt")).unwrap();
        checked(&["add", "-A"]);
        checked(&["commit", "-q", "-m", "rename and delete"]);
        commits.push(checked(&["rev-parse", "HEAD"]));
        checked(&["switch", "-q", "-c", "side"]);
        std::fs::write(dir.join("side.txt"), "side\n").unwrap();
        checked(&["add", "."]);
        checked(&["commit", "-q", "-m", "side"]);
        checked(&["switch", "-q", "main"]);
        std::fs::write(dir.join("main.txt"), "main\n").unwrap();
        checked(&["add", "."]);
        checked(&["commit", "-q", "-m", "main"]);
        checked(&["merge", "-q", "--no-ff", "--no-edit", "side"]);
        commits.push(checked(&["rev-parse", "HEAD"]));
        checked(&["commit", "-q", "--allow-empty", "-m", "empty"]);
        commits.push(checked(&["rev-parse", "HEAD"]));
        std::fs::write(dir.join("main.txt"), "changed\n").unwrap();
        std::fs::write(dir.join("untracked.txt"), "untracked\n").unwrap();
        checked(&["stash", "push", "-q", "--include-untracked"]);
        commits.push(checked(&["rev-parse", "stash@{0}"]));

        let key = dir.join("signing-key");
        let keygen = std::process::Command::new("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "", "-C", "test", "-f"]).arg(&key).output();
        if keygen.is_ok_and(|out| out.status.success()) {
            let public = std::fs::read_to_string(dir.join("signing-key.pub")).unwrap();
            std::fs::write(dir.join("allowed-signers"), format!("test@example.com {public}")).unwrap();
            let key = key.to_string_lossy().replace('\\', "/");
            let allowed = dir.join("allowed-signers").to_string_lossy().replace('\\', "/");
            for args in [&["config", "gpg.format", "ssh"][..], &["config", "user.signingkey", &key], &["config", "gpg.ssh.allowedSignersFile", &allowed]] {
                checked(args);
            }
            checked(&["commit", "-q", "-S", "--allow-empty", "-m", "signed"]);
            commits.push(checked(&["rev-parse", "HEAD"]));
        } else {
            eprintln!("ssh-keygen is not available: a signed commit is not compared");
        }

        let same = |label: &str| for sha in &commits {
            let (files, signature) = commit_files_and_signature(&path, sha);
            assert_eq!(serde_json::to_value(&files).unwrap(), serde_json::to_value(commit_files(&path, sha)).unwrap(), "{label}: files of {sha}");
            assert_eq!(signature, commit_signature(&path, sha).unwrap(), "{label}: signature of {sha}");
        };
        same("default settings");
        // An order file changes the order `diff` and `show` list files in, but not `diff-tree`'s
        // (a root commit's): the files still come in the order the separate reads give.
        std::fs::write(dir.join("order"), "b.txt\nside.txt\n*\n").unwrap();
        checked(&["config", "diff.orderFile", "order"]);
        same("diff.orderFile");
        checked(&["config", "--unset", "diff.orderFile"]);
        // A log printed in UTF-16 still gives the same files and signature states.
        let signatures: Vec<String> = commits.iter().map(|sha| commit_signature(&path, sha).unwrap()).collect();
        checked(&["config", "i18n.logOutputEncoding", "UTF-16LE"]);
        for (sha, expected) in commits.iter().zip(&signatures) {
            let (files, signature) = commit_files_and_signature(&path, sha);
            assert_eq!(serde_json::to_value(&files).unwrap(), serde_json::to_value(commit_files(&path, sha)).unwrap(), "UTF-16 log: files of {sha}");
            assert_eq!(&signature, expected, "UTF-16 log: signature of {sha}");
        }
        checked(&["config", "--unset", "i18n.logOutputEncoding"]);
        let (stash_files, _) = commit_files_and_signature(&path, &commits[4]);
        assert!(stash_files.iter().any(|file| file.change.path == "untracked.txt" && file.storage.is_some()), "the stash's untracked file is listed");
        if commits.len() > 5 {
            assert_eq!(commit_files_and_signature(&path, &commits[5]).1, "G");
        }
    }
}
