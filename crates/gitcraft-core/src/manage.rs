//! Stage 4: repository management — remotes, worktrees, submodules, branch clean-up and Gitflow.
//! Gitflow uses these config keys:
//! `gitflow.branch.master` / `gitflow.branch.develop` / `gitflow.prefix.*`, defaults main, develop,
//! feature/, release/, hotfix/ and an empty version-tag prefix.

use crate::git::{self, GitOut};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub struct RepositoryScan {
    pub repositories: Vec<PathBuf>,
    pub linked_worktrees: usize,
    pub unreadable: usize,
}

/// Scan the chosen directory without descending into Git metadata or following filesystem links.
pub fn scan_repositories(root: &Path, mut progress: impl FnMut(usize) -> bool) -> Result<RepositoryScan, String> {
    let mut folders = vec![root.to_path_buf()];
    let mut repositories: std::collections::HashMap<PathBuf, (PathBuf, bool)> = Default::default();
    let mut report = RepositoryScan { repositories: Vec::new(), linked_worktrees: 0, unreadable: 0 };
    let mut visited = 0;
    while let Some(folder) = folders.pop() {
        if !progress(visited) {
            return Err(tr!("core-system-repository-scan-canceled").into());
        }
        visited += 1;
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if folder == root => return Err(tr!("core-system-could-not-scan-this-folder", error = error)),
            Err(_) => {
                report.unreadable += 1;
                continue;
            }
        };
        if let Some((key, root, primary)) = scanned_worktree(&folder) {
            match repositories.entry(key) {
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert((root, primary));
                }
                std::collections::hash_map::Entry::Occupied(mut entry) => {
                    let (other, other_primary) = entry.get();
                    if (primary && !*other_primary) || (primary == *other_primary && &root < other) {
                        entry.insert((root, primary));
                    }
                    report.linked_worktrees += 1;
                }
            }
        }
        for entry in entries {
            let Ok(entry) = entry else {
                report.unreadable += 1;
                continue;
            };
            if entry.file_name() == ".git" {
                continue;
            }
            match entry.file_type() {
                Ok(kind) if kind.is_dir() && !kind.is_symlink() && !directory_reparse_point(&entry) => folders.push(entry.path()),
                Ok(_) => {}
                Err(_) => report.unreadable += 1,
            }
        }
    }
    report.repositories = repositories.into_values().map(|(path, _)| path).collect();
    report.repositories.sort();
    Ok(report)
}

fn scanned_worktree(folder: &Path) -> Option<(PathBuf, PathBuf, bool)> {
    let git_path = folder.join(".git");
    if !git_path.exists() {
        return None;
    }
    let result = git::run_limited(folder,
        &["rev-parse", "--path-format=absolute", "--git-common-dir", "--git-dir", "--show-toplevel"], 64 * 1024);
    if !result.ok {
        return None;
    }
    let mut paths = result.stdout.lines();
    let common_dir = Path::new(paths.next()?).canonicalize().ok()?;
    let git_dir = Path::new(paths.next()?).canonicalize().ok()?;
    let top = Path::new(paths.next()?).canonicalize().ok()?;
    if folder.canonicalize().ok()? != top {
        return None;
    }
    let primary = git_dir == common_dir;
    Some((common_dir, top, primary))
}

fn directory_reparse_point(entry: &std::fs::DirEntry) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Directory junctions needn't report symlink file type.
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        entry.metadata().map_or(true, |metadata| metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
    }
    #[cfg(not(windows))]
    {
        let _ = entry;
        false
    }
}

#[test]
fn repository_scan_groups_the_main_checkout_and_linked_worktrees() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("projects");
    let primary = root.join("source");
    let linked = root.join("linked");
    let nested = root.join("container").join("independent");
    std::fs::create_dir_all(&primary).unwrap();
    std::fs::create_dir_all(&nested).unwrap();
    assert!(git::run(&primary, &["init", "-b", "main"]).ok);
    assert!(git::run(&primary, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.com",
        "-c", "commit.gpgSign=false", "commit", "--allow-empty", "-m", "Initial"]).ok);
    assert!(git::run(&primary, &["worktree", "add", "-b", "linked", linked.to_str().unwrap()]).ok);
    assert!(git::run(&nested, &["init", "-b", "main"]).ok);
    let hidden_repo = primary.join(".git").join("skip-me");
    std::fs::create_dir_all(&hidden_repo).unwrap();
    assert!(git::run(&hidden_repo, &["init", "-b", "main"]).ok);
    let report = scan_repositories(&root, |_| true).unwrap();
    assert_eq!(report.repositories, [nested.canonicalize().unwrap(), primary.canonicalize().unwrap()]);
    assert_eq!(report.linked_worktrees, 1);
    assert!(scan_repositories(&root, |visited| visited < 1).is_err());
}

pub const GITFLOW_DEFAULTS: [(&str, &str); 6] = [
    ("gitflow.branch.master", "main"),
    ("gitflow.branch.develop", "develop"),
    ("gitflow.prefix.feature", "feature/"),
    ("gitflow.prefix.release", "release/"),
    ("gitflow.prefix.hotfix", "hotfix/"),
    ("gitflow.prefix.versiontag", ""),
];

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GitflowConfig {
    pub master: String,
    pub develop: String,
    pub feature: String,
    pub release: String,
    pub hotfix: String,
    pub versiontag: String,
    /// Gitflow has been initialised in this repository (its keys exist).
    pub initialized: bool,
}

pub fn gitflow_config(dir: &Path) -> GitflowConfig {
    let get = |k: &str| {
        let o = git::run(dir, &["config", "--get", k]);
        o.ok.then(|| o.stdout.trim_end_matches(['\r', '\n']).to_string())
    };
    let initialized = get("gitflow.branch.develop").is_some();
    let val = |k: &str| get(k).unwrap_or_else(|| GITFLOW_DEFAULTS.iter().find(|(n, _)| *n == k).unwrap().1.to_string());
    GitflowConfig {
        master: val("gitflow.branch.master"),
        develop: val("gitflow.branch.develop"),
        feature: val("gitflow.prefix.feature"),
        release: val("gitflow.prefix.release"),
        hotfix: val("gitflow.prefix.hotfix"),
        versiontag: val("gitflow.prefix.versiontag"),
        initialized,
    }
}

fn exists(dir: &Path, branch: &str) -> bool {
    git::run(dir, &["show-ref", "--verify", "--quiet", &format!("refs/heads/{branch}")]).ok
}

fn err(msg: impl Into<String>) -> GitOut {
    GitOut { ok: false, stdout: String::new(), stderr: msg.into() }
}

fn ok() -> GitOut {
    GitOut { ok: true, stdout: String::new(), stderr: String::new() }
}

/// "Initialize Gitflow": store the branch names and prefixes, and create develop from main if needed.
pub fn gitflow_init(dir: &Path, cfg: &GitflowConfig, run: &dyn Fn(&[&str]) -> GitOut) -> GitOut {
    if [&cfg.feature, &cfg.release, &cfg.hotfix].iter().any(|prefix| prefix.trim().is_empty()) {
        return err(tr!("core-system-gitflow-prefix-required"));
    }
    if !exists(dir, &cfg.master) {
        return err(tr!("core-system-branch-is-required", branch = cfg.master));
    }
    // Validate both names and create the development branch before marking Gitflow initialized.
    for name in [&cfg.master, &cfg.develop] {
        let check = git::run(dir, &["check-ref-format", "--branch", name]);
        if !check.ok || check.stdout.trim() != name {
            return err(tr!("core-git-enter-a-valid-name-git-reserves", kind = "branch"));
        }
    }
    let previous = git::run(dir, &["config", "--local", "--null", "--list"]);
    if !previous.ok { return previous; }
    if !exists(dir, &cfg.develop) {
        let created = run(&["branch", "--", &cfg.develop, &format!("refs/heads/{}", cfg.master)]);
        if !created.ok { return created; }
    }
    let pairs = [
        ("gitflow.branch.master", &cfg.master),
        ("gitflow.prefix.feature", &cfg.feature),
        ("gitflow.prefix.release", &cfg.release),
        ("gitflow.prefix.hotfix", &cfg.hotfix),
        ("gitflow.prefix.versiontag", &cfg.versiontag),
        ("gitflow.branch.develop", &cfg.develop),
    ];
    for (index, (key, value)) in pairs.iter().enumerate() {
        let result = run(&["config", "--local", key, value]);
        if !result.ok {
            // Restore only the keys this action wrote. Never replace the whole Git configuration.
            for (written, _) in pairs[..index].iter().rev() {
                let old = previous.stdout.split_terminator('\0').find_map(|item| item.strip_prefix(*written)?.strip_prefix('\n'));
                let restored = match old {
                    Some(value) => run(&["config", "--local", written, value]),
                    None => run(&["config", "--local", "--unset", written]),
                };
                if !restored.ok { return err(tr!("core-system-gitflow-config-restore-failed", detail = result.message())); }
            }
            return result;
        }
    }
    ok()
}

/// Start a feature (from develop), release (from develop) or hotfix (from main) and check it out.
pub fn gitflow_start(dir: &Path, kind: &str, name: &str, run: &dyn Fn(&[&str]) -> GitOut) -> GitOut {
    let cfg = gitflow_config(dir);
    let name = name.trim().replace(' ', "-");
    if name.is_empty() {
        return err(tr!("core-system-gitflow-name-is-required", kind = kind));
    }
    let (prefix, from) = match kind {
        "feature" => (&cfg.feature, &cfg.develop),
        "release" => (&cfg.release, &cfg.develop),
        "hotfix" => (&cfg.hotfix, &cfg.master),
        _ => return err(tr!("core-system-unknown-gitflow-branch-type")),
    };
    if prefix.trim().is_empty() { return err(tr!("core-system-gitflow-prefix-required")); }
    if kind != "feature" {
        let tag = format!("{}{name}", cfg.versiontag);
        if let Err(error) = validate_gitflow_tag(dir, &tag) { return err(error); }
    }
    if !exists(dir, from) {
        return err(tr!("core-system-gitflow-branch-required-to-start", branch = from, kind = kind));
    }
    run(&["checkout", "-q", "--no-overwrite-ignore", "-b", &format!("{prefix}{name}"), &format!("refs/heads/{from}"), "--"])
}

/// Finish: a feature merges into develop; a release or hotfix merges into main (tagged with the
/// version-tag prefix + name), then into develop. The branch is deleted unless `keep`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitflowFinishPlan {
    pub source: GitflowTip,
    pub targets: Vec<GitflowTip>,
    pub tag: Option<String>,
    pub existing_tag_commit: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitflowTip {
    pub branch: String,
    pub sha: String,
}

fn gitflow_finish_prefix<'a>(config: &'a GitflowConfig, kind: &str) -> Result<&'a str, String> {
    match kind {
        "feature" => Ok(&config.feature),
        "release" => Ok(&config.release),
        "hotfix" => Ok(&config.hotfix),
        _ => Err(tr!("core-system-unknown-gitflow-branch-type-2").into()),
    }
}

fn gitflow_checkpoint(dir: &Path) -> std::path::PathBuf {
    dir.join(git::run(dir, &["rev-parse", "--git-path", "gitcraft-gitflow-finish.json"]).stdout.trim())
}

fn gitflow_checkpoint_matches(dir: &Path, source: &GitflowTip, production: &GitflowTip, tag: &str, commit: &str) -> bool {
    let saved: serde_json::Value = std::fs::read_to_string(gitflow_checkpoint(dir)).ok()
        .and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
    saved["branch"] == source.branch && saved["source"] == source.sha && saved["production"] == production.branch
        && saved["tag"] == tag && saved["commit"] == commit
        && git::run(dir, &["merge-base", "--is-ancestor", &source.sha, commit]).ok
        && git::run(dir, &["merge-base", "--is-ancestor", commit, &production.sha]).ok
}

fn validate_gitflow_tag(dir: &Path, tag: &str) -> Result<(), String> {
    if tag.starts_with('-') || !git::run(dir, &["check-ref-format", &format!("refs/tags/{tag}")]).ok {
        return Err(tr!("core-system-the-tag-is-invalid", tag = tag));
    }
    Ok(())
}

fn gitflow_tag_commit(dir: &Path, tag: &str) -> Result<Option<String>, String> {
    validate_gitflow_tag(dir, tag)?;
    let reference = format!("refs/tags/{tag}");
    if !git::run(dir, &["show-ref", "--verify", "--quiet", &reference]).ok {
        return Ok(None);
    }
    let result = git::run(dir, &["rev-parse", "--verify", &format!("{reference}^{{commit}}")]);
    if !result.ok {
        return Err(tr!("core-system-tag-exists-and-does-not-point", tag = tag));
    }
    Ok(Some(result.stdout.trim().to_owned()))
}

pub fn preview_gitflow_finish(dir: &Path, kind: &str, name: &str) -> Result<GitflowFinishPlan, String> {
    review_gitflow_finish(dir, kind, name, false)
}

pub fn review_gitflow_finish(dir: &Path, kind: &str, name: &str, keep: bool) -> Result<GitflowFinishPlan, String> {
    let config = gitflow_config(dir);
    let prefix = gitflow_finish_prefix(&config, kind)?;
    if prefix.trim().is_empty() { return Err(tr!("core-system-gitflow-prefix-required").into()); }
    let source_name = format!("{prefix}{name}");
    let tip = |branch: String| -> Result<GitflowTip, String> {
        if branch.starts_with('-') || !exists(dir, &branch) {
            return Err(tr!("core-system-gitflow-branch-required-to-finish-this", branch = branch, kind = kind));
        }
        let reference = format!("refs/heads/{branch}^{{commit}}");
        let oid = git::run(dir, &["rev-parse", "--verify", &reference]);
        if !oid.ok { return Err(tr!("core-system-gitflow-branch-required-to-finish-this", branch = branch, kind = kind)); }
        Ok(GitflowTip { branch, sha: oid.stdout.trim().to_owned() })
    };
    let source = tip(source_name)?;
    let targets = if kind == "feature" { vec![tip(config.develop)?] }
        else { vec![tip(config.master)?, tip(config.develop)?] };
    let root = git::repo_root(dir).unwrap_or_else(|| dir.to_path_buf());
    for worktree in git::try_worktrees(dir)? {
        if crate::worktrees::same_path(Path::new(&worktree.path), &root) { continue; }
        if !keep && worktree.has_branch(&source.branch) {
            return Err(tr!("core-system-gitflow-source-in-use", branch = source.branch, path = worktree.path));
        }
        if targets.iter().any(|target| worktree.has_branch(&target.branch)) {
            return Err(tr!("core-system-the-target-branch-is-checked-out", branch = worktree.branch, path = worktree.path));
        }
    }
    let tag = (kind != "feature").then(|| format!("{}{name}", config.versiontag));
    let existing_tag_commit = tag.as_ref().map(|tag| {
        let Some(commit) = gitflow_tag_commit(dir, tag)? else { return Ok(None); };
        if !gitflow_checkpoint_matches(dir, &source, &targets[0], tag, &commit) {
            return Err(tr!("core-system-tag-already-exists-and-does-not", tag = tag));
        }
        Ok(Some(commit))
    }).transpose()?.flatten();
    Ok(GitflowFinishPlan { source, targets, tag, existing_tag_commit })
}

pub fn gitflow_finish(dir: &Path, kind: &str, name: &str, keep: bool, tag_message: &str, run: &dyn Fn(&[&str]) -> GitOut) -> GitOut {
    gitflow_finish_reviewed(dir, kind, name, keep, tag_message, None, run)
}

pub(crate) fn gitflow_finish_reviewed(
    dir: &Path, kind: &str, name: &str, keep: bool, tag_message: &str, expected: Option<&GitflowFinishPlan>, run: &dyn Fn(&[&str]) -> GitOut,
) -> GitOut {
    let plan = match review_gitflow_finish(dir, kind, name, keep) {
        Ok(plan) => plan,
        Err(error) => return err(error),
    };
    let changed = || err(tr!("core-git-a-branch-or-tag-changed-after"));
    if expected.is_some_and(|review| review != &plan) { return changed(); }
    let source_ref = format!("refs/heads/{}", plan.source.branch);
    let current = |reference: &str| git::run(dir, &["rev-parse", "--verify", "--end-of-options", reference]).stdout.trim().to_owned();
    for (index, target) in plan.targets.iter().enumerate() {
        if index == 0 && plan.existing_tag_commit.is_some() { continue; }
        if !exists(dir, &plan.source.branch) { return err(tr!("core-system-gitflow-nothing-to-finish", kind = kind)); }
        if !exists(dir, &target.branch) {
            return if kind == "feature" {
                err(tr!("core-system-branch-is-required-to-finish-feature", branch = target.branch))
            } else {
                err(tr!("core-system-gitflow-branch-required-to-finish", branch = target.branch, kind = kind))
            };
        }
        let target_ref = format!("refs/heads/{}", target.branch);
        if current(&source_ref) != plan.source.sha || current(&target_ref) != target.sha { return changed(); }
        let checkout = run(&["checkout", "-q", "--no-guess", "--no-overwrite-ignore", &target.branch, "--"]);
        if !checkout.ok { return checkout; }
        let on_target = || git::run(dir, &["symbolic-ref", "-q", "HEAD"]).stdout.trim() == target_ref;
        if !on_target() || current("HEAD") != target.sha || current(&source_ref) != plan.source.sha { return changed(); }
        let args = crate::extras::merge_args(dir, "merge", &["--no-ff", "--no-edit", "--no-overwrite-ignore", "--", &source_ref]);
        let merged = run(&args.iter().map(String::as_str).collect::<Vec<_>>());
        if !merged.ok { return merged; }
        let commit = current("HEAD");
        if !on_target() || !git::run(dir, &["merge-base", "--is-ancestor", &plan.source.sha, &commit]).ok {
            return changed();
        }
        if let Some(tag) = plan.tag.as_ref().filter(|_| index == 0) {
            let saved = serde_json::json!({
                "branch": plan.source.branch, "source": plan.source.sha, "production": target.branch, "tag": tag, "commit": commit
            });
            if let Err(error) = std::fs::write(gitflow_checkpoint(dir), saved.to_string()) { return err(error.to_string()); }
            let message = if tag_message.trim().is_empty() { tag.as_str() } else { tag_message.trim() };
            let tagged = run(&["tag", "-a", "--cleanup=whitespace", "-m", message, "--", tag, &commit]);
            if !tagged.ok { return tagged; }
        }
    }
    if !keep {
        if current(&source_ref) != plan.source.sha { return changed(); }
        return run(&["branch", "-d", "--", &plan.source.branch]);
    }
    ok()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CleanupBranch {
    pub tip: String,
    pub name: String,
    pub time: i64,
    pub upstream: String,
    /// Fully merged into the repository's default branch.
    pub merged: bool,
    pub patch_equivalent: bool,
    pub upstream_gone: bool,
    pub remote_branch: Option<crate::actions::RemoteBranch>,
}

pub(crate) fn default_branch(dir: &Path) -> Option<(String, String)> {
    let checked = |reference: &str| git::run(dir, &["show-ref", "--verify", "--quiet", reference]).ok;
    let names = git::run(dir, &["remote"]).stdout;
    for name in std::iter::once("origin").chain(names.lines().filter(|name| *name != "origin")) {
        let prefix = format!("refs/remotes/{name}/");
        let result = git::run(dir, &["symbolic-ref", "-q", &format!("{prefix}HEAD")]);
        if let Some(branch) = result.stdout.trim().strip_prefix(&prefix).filter(|_| result.ok && checked(result.stdout.trim())) {
            return Some((result.stdout.trim().to_owned(), branch.to_owned()));
        }
    }
    let preferred = git::run(dir, &["config", "--get", "init.defaultBranch"]).stdout;
    for branch in [preferred.trim(), "main", "master"] {
        for prefix in ["refs/heads/", "refs/remotes/origin/"] {
            let reference = format!("{prefix}{branch}");
            if !branch.is_empty() && checked(&reference) { return Some((reference, branch.to_owned())); }
        }
    }
    None
}

/// Omit the default branch and all branches attached to a worktree.
pub fn cleanup_list(dir: &Path) -> Vec<CleanupBranch> {
    review_cleanup(dir, false)
}

pub fn review_cleanup(dir: &Path, detect_patches: bool) -> Vec<CleanupBranch> {
    cleanup_review(dir, detect_patches).map(|review| review.candidates).unwrap_or_default()
}

#[derive(Clone, Debug, Default)]
pub struct CleanupReview {
    pub candidates: Vec<CleanupBranch>,
    pub excluded: Vec<CleanupExclusion>,
}

#[derive(Clone, Debug)]
pub enum CleanupExclusion {
    DefaultBranch(String),
    CheckedOut { branch: String, worktree: String },
}

pub fn cleanup_review(dir: &Path, detect_patches: bool) -> Result<CleanupReview, String> {
    let (target, default) = default_branch(dir)
        .ok_or(tr!("core-system-a-default-branch-could-not-be"))?;
    let merged = git::run(dir, &["for-each-ref", "--merged", &target, "--format=%(objectname)", "refs/heads/"]);
    if !merged.ok { return Err(merged.message()); }
    let merged: std::collections::HashSet<_> = merged.stdout.lines().collect();
    let tracking = crate::actions::branch_deletion::TrackingRefs::read(dir)?;
    let refs = git::run(dir, &["for-each-ref", "--format=%(refname)%00%(objectname)%00%(upstream)%00%(committerdate:unix)%00%(upstream:remotename)%00%(upstream:remoteref)%00%(worktreepath)%00%(upstream:track)%00", "refs/heads/"]);
    if !refs.ok { return Err(refs.message()); }
    let target_patches = if detect_patches {
        read_patch_ids(dir, &["log", "--encoding=UTF-8", "--first-parent", "--no-merges", "-n512", "--format=commit %H", "-p", "--no-ext-diff", "--no-textconv", &target])
    } else { Default::default() };
    let mut review = CleanupReview::default();
    let mut fields = refs.stdout.split('\0');
    let incomplete = tr!("core-system-git-returned-an-incomplete-branch-record");
    let mut first = true;
    while let Some(reference) = fields.next() {
        let reference = if first { reference } else { reference.strip_prefix('\n').ok_or(incomplete)? };
        first = false;
        if reference.is_empty() { break; }
        let tip = fields.next().ok_or(incomplete)?;
        let upstream_ref = fields.next().ok_or(incomplete)?;
        let time = fields.next().ok_or(incomplete)?;
        let remote = fields.next().ok_or(incomplete)?;
        let remote_ref = fields.next().ok_or(incomplete)?;
        let worktree = fields.next().ok_or(incomplete)?;
        let track = fields.next().ok_or(incomplete)?;
        let Some(name) = reference.strip_prefix("refs/heads/") else { continue };
        if name == default {
            review.excluded.push(CleanupExclusion::DefaultBranch(name.into()));
            continue;
        }
        if !worktree.is_empty() {
            review.excluded.push(CleanupExclusion::CheckedOut { branch: name.into(), worktree: worktree.into() });
            continue;
        }
        let upstream = match remote_ref.strip_prefix("refs/heads/") {
            Some(branch) if branch != default && !remote.is_empty() && remote != "." => format!("{remote}/{branch}"),
            _ => String::new(),
        };
        let merged = merged.contains(tip);
        let remote_branch = tracking.upstream(upstream_ref, remote, remote_ref);
        let patch_equivalent = detect_patches && !merged && crate::read_jobs::check().is_ok()
            && patch_equivalent(dir, &target, reference, &target_patches);
        review.candidates.push(CleanupBranch { name: name.into(), time: time.parse().unwrap_or_default(), upstream, merged,
            patch_equivalent, upstream_gone: track == "[gone]", tip: tip.into(), remote_branch });
    }
    Ok(review)
}

fn read_patch_ids(dir: &Path, args: &[&str]) -> std::collections::HashSet<String> {
    let source = crate::read_jobs::run_bytes(git::git_command(dir, args), 8 * 1024 * 1024, None);
    if !source.ok || source.stdout.is_empty() { return Default::default(); }
    let ids = crate::read_jobs::run(git::git_command(dir, &["patch-id", "--stable"]), 256 * 1024, Some(source.stdout));
    if !ids.ok { return Default::default(); }
    ids.stdout.lines().filter_map(|line| line.split_whitespace().next().map(str::to_owned)).collect()
}

fn patch_equivalent(dir: &Path, target: &str, branch: &str, target_patches: &std::collections::HashSet<String>) -> bool {
    let range = format!("{target}..{branch}");
    let merges = git::run(dir, &["rev-list", "--merges", "-n1", &range]);
    if !merges.ok || !merges.stdout.trim().is_empty() { return false; }
    let cherry = git::run_limited(dir, &["cherry", target, branch], 128 * 1024);
    if cherry.ok && !cherry.stdout.trim().is_empty() && cherry.stdout.lines().all(|line| line.starts_with("- ")) {
        return true;
    }
    if target_patches.is_empty() { return false; }
    let range = format!("{target}...{branch}");
    read_patch_ids(dir, &["diff", "--no-ext-diff", "--no-textconv", &range, "--"])
        .iter().any(|patch| target_patches.contains(patch))
}

#[derive(Serialize, Clone, Debug)]
pub struct Remote {
    pub name: String,
    pub fetch_url: String,
    pub push_url: String,
}

pub fn remotes(dir: &Path) -> Vec<Remote> {
    git::run(dir, &["remote"]).stdout.lines().map(|name| Remote {
        name: name.into(),
        fetch_url: git::run(dir, &["remote", "get-url", name]).stdout.trim_end_matches(['\r', '\n']).into(),
        push_url: git::run(dir, &["remote", "get-url", "--push", name]).stdout.trim_end_matches(['\r', '\n']).into(),
    }).collect()
}

/// Git fetches from the first URL and pushes to every effective push destination.
pub struct RemoteDestinations {
    pub fetch: Result<String, String>,
    pub push: Result<Vec<String>, String>,
}

pub fn remote_destinations(dir: &Path, name: &str) -> RemoteDestinations {
    let fetch = git::run(dir, &["remote", "get-url", "--", name]);
    let push = git::run(dir, &["remote", "get-url", "--push", "--all", "--", name]);
    let fetch = if fetch.ok { Ok(fetch.stdout.trim_end_matches(['\r', '\n']).to_owned()) } else { Err(fetch.message()) };
    let push = if push.ok { Ok(push.stdout.lines().map(str::to_owned).collect()) } else { Err(push.message()) };
    RemoteDestinations { fetch, push }
}

/// The edit form has one field per URL. Keep raw values (before URL rewrites)
/// and distinguish a multi-value configuration from an empty push override.
pub struct RemoteEditUrls {
    pub fetch: String,
    pub push: String,
    pub multiple: bool,
}

pub fn remote_edit_urls(dir: &Path, name: &str) -> Result<RemoteEditUrls, String> {
    let read = |key: &str| {
        let out = git::run(dir, &["config", "--null", "--get-all", &format!("remote.{name}.{key}")]);
        if !out.ok && !out.stderr.trim().is_empty() { return Err(out.message()); }
        let mut values = out.stdout.split_terminator('\0');
        Ok((values.next().unwrap_or_default().to_owned(), values.next().is_some()))
    };
    let (fetch, multiple_fetch) = read("url")?;
    let (push, multiple_push) = read("pushurl")?;
    Ok(RemoteEditUrls { fetch, push, multiple: multiple_fetch || multiple_push })
}

#[derive(Serialize, Clone, Debug)]
pub struct Submodule {
    pub path: String,
    pub sha: String,
    /// in-sync, out-of-sync, uninitialized or conflict (from `git submodule status`).
    pub state: String,
    pub url: String,
}

fn submodule_entries(dir: &Path) -> std::collections::BTreeMap<String, (String, String)> {
    submodule_entries_at(dir, None)
}

pub(crate) fn submodule_entries_at(dir: &Path, tree: Option<&str>) -> std::collections::BTreeMap<String, (String, String)> {
    let blob = tree.map(|tree| format!("{tree}:.gitmodules"));
    let (option, source) = blob.as_deref().map_or(("--file", ".gitmodules"), |blob| ("--blob", blob));
    let config = git::run(dir, &["config", option, source, "-z", "--get-regexp", "^submodule\\..*\\.(path|url)$"]);
    let mut modules: std::collections::BTreeMap<String, (String, String)> = Default::default();
    for record in config.stdout.split('\0') {
        let Some((key, value)) = record.split_once('\n') else { continue };
        if let Some(name) = key.strip_prefix("submodule.").and_then(|k| k.strip_suffix(".path")) { modules.entry(name.into()).or_default().0 = value.into(); }
        if let Some(name) = key.strip_prefix("submodule.").and_then(|k| k.strip_suffix(".url")) { modules.entry(name.into()).or_default().1 = value.into(); }
    }
    modules
}

pub fn submodules(dir: &Path) -> Vec<Submodule> {
    let modules = submodule_entries(dir);
    let status = git::run(dir, &["-c", "core.quotePath=false", "submodule", "status"]);
    modules.into_values().filter(|(path, _)| !path.is_empty()).map(|(path, url)| {
        let found = status.stdout.lines().find(|line| line.len() > 2 && line[1..].split_once(' ').is_some_and(|(_, rest)| rest == path || rest.strip_prefix(&path).is_some_and(|suffix| suffix.starts_with(" ("))));
        let sha = found.and_then(|line| line[1..].split_once(' ')).map(|(sha, _)| sha.into()).unwrap_or_default();
        let state = match found.and_then(|line| line.chars().next()) { Some('-') | None => "uninitialized", Some('+') => "out-of-sync", Some('U') => "conflict", _ => "in-sync" };
        Submodule { path, url, sha, state: state.into() }
    }).collect()
}

pub struct SubmoduleDetails {
    pub name: String,
    pub url: String,
    pub recorded: Option<String>,
    pub staged: Option<String>,
    pub checked_out: Option<String>,
    pub dirty: Option<bool>,
    pub registered: bool,
    pub conflicted: bool,
    pub config_token: String,
}

fn submodule_config_token(dir: &Path) -> Result<String, String> {
    use std::io::Read;
    let path = dir.join(".gitmodules");
    let metadata = std::fs::symlink_metadata(&path).map_err(|error| tr!("core-system-could-not-inspect-gitmodules", error = error))?;
    if !metadata.is_file() {
        return Err(tr!("core-system-gitmodules-must-be-a-regular-file").into());
    }
    const LIMIT: u64 = 1024 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(path).and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|error| tr!("core-system-could-not-read-gitmodules", error = error))?;
    if bytes.len() as u64 > LIMIT {
        return Err(tr!("core-system-gitmodules-exceeds-the-1-mib-review").into());
    }
    Ok(crate::files::content_token(Some(&bytes)))
}

pub(crate) fn submodule_entry(dir: &Path, path: &str) -> Result<(String, String), String> {
    let mut matches = submodule_entries(dir).into_iter().filter(|(_, (file, _))| file == path);
    let (name, (_, url)) = matches.next().ok_or(tr!("core-system-the-path-is-no-longer-listed"))?;
    if matches.next().is_some() {
        return Err(tr!("core-system-more-than-one-submodule-uses-this").into());
    }
    Ok((name, url))
}

pub fn submodule_details(dir: &Path, path: &str) -> Result<SubmoduleDetails, String> {
    let folder = crate::files::repo_file(dir, path)?;
    let config_token = submodule_config_token(dir)?;
    let (name, url) = submodule_entry(dir, path)?;

    let index = git::run(dir, &["--literal-pathspecs", "ls-files", "--stage", "-z", "--", path]);
    if !index.ok {
        return Err(index.message());
    }
    let mut staged = None;
    let mut conflicted = false;
    for record in index.stdout.split_terminator('\0') {
        let (header, file) = match record.split_once('\t') { Some(parts) => parts, None => continue };
        if file != path { continue; }
        let parts: Vec<_> = header.split_whitespace().collect();
        if let ["160000", sha, stage] = parts.as_slice() {
            if *stage == "0" {
                staged = Some((*sha).to_owned());
            } else {
                conflicted = true;
            }
        }
    }
    let tree = git::run(dir, &["--literal-pathspecs", "ls-tree", "-z", "HEAD", "--", path]);
    let recorded = tree.stdout.split_once('\t').and_then(|(header, _)| header.strip_prefix("160000 commit ")).map(str::to_owned);
    let config_key = format!("submodule.{name}.url");
    let registered = git::run(dir, &["config", "--local", "--get", &config_key]).ok;
    let mut checked_out = None;
    let mut dirty = None;
    if folder.join(".git").exists() && folder.canonicalize().ok().zip(dir.canonicalize().ok())
        .is_some_and(|(folder, root)| folder.starts_with(&root) && folder != root)
    {
        let head = git::run(&folder, &["rev-parse", "--verify", "HEAD"]);
        if head.ok {
            checked_out = Some(head.stdout.trim().to_owned());
            let status = git::run_limited(&folder, &["status", "--porcelain", "-z", "--untracked-files=normal", "--ignore-submodules=none"], 1024 * 1024);
            dirty = status.ok.then_some(!status.stdout.is_empty());
        }
    }
    Ok(SubmoduleDetails { name, url, recorded, staged, checked_out, dirty, registered, conflicted, config_token })
}

pub fn validate_submodule_url(url: &str) -> Result<(), String> {
    if url.is_empty() || url.starts_with('-') || url.chars().any(char::is_control) {
        Err(tr!("core-system-enter-a-remote-url-or-path").into())
    } else {
        Ok(())
    }
}

pub(crate) fn verify_submodule_url_review(dir: &Path, path: &str, token: &str, new_url: &str) -> Result<String, String> {
    validate_submodule_url(new_url)?;
    let root = dir.canonicalize().map_err(|error| tr!("core-system-could-not-resolve-repository-folder", error = error))?;
    let folder = crate::files::repo_file(&root, path)?;
    if folder.canonicalize().is_ok_and(|actual| actual != folder) {
        return Err(tr!("core-system-resolve-the-linked-submodule-folder-before").into());
    }
    if submodule_config_token(dir)? != token {
        return Err(tr!("core-system-gitmodules-changed-since-this-review-open").into());
    }
    submodule_entry(dir, path).map(|(name, _)| name)
}

/// Git LFS: whether it's installed, the tracked patterns and the current locks.
#[derive(Serialize, Default, Clone)]
pub struct LfsInfo {
    pub available: bool,
    pub version: String,
    /// LFS hooks are installed in this repository.
    pub enabled: bool,
    pub patterns: Vec<String>,
    pub locks: Vec<LfsLock>,
}

#[derive(Serialize, Clone)]
pub struct LfsLock {
    pub id: String,
    pub path: String,
    pub owner: String,
    pub ours: bool,
}

/// The message id for a checkout that needs Git LFS; show it with `gitcraft_l10n::text`.
pub const LFS_REQUIRED: &str = msg!("core-system-this-revision-uses-git-lfs");

pub fn git_lfs_available(dir: &Path) -> bool {
    crate::read_jobs::run_bounded(git::git_command(dir, &["lfs", "version"]), None,
        std::time::Duration::from_secs(5), tr!("core-system-git-lfs-version-check-timed-out")).ok
}

pub fn tree_uses_lfs(dir: &Path, revision: &str) -> Result<bool, String> {
    let expression = format!("{revision}^{{tree}}");
    let resolved = git::run(dir, &["rev-parse", "--verify", "-q", "--end-of-options", &expression]);
    if !resolved.ok { return Ok(false); } // An unborn branch or a target Git will diagnose itself.
    let tree = resolved.stdout.trim();
    let paths = crate::read_jobs::run_bytes(git::git_command(dir, &["ls-tree", "-r", "-z", "--name-only", tree]), 16 * 1024 * 1024, None);
    if !paths.ok { return Err(tr!("core-system-could-not-check-the-target-tree").into()); }
    if paths.stdout.is_empty() { return Ok(false); }
    let temp = tempfile::tempdir().map_err(|error| error.to_string())?;
    let index = temp.path().join("index");
    let mut command = git::git_command(dir, &["read-tree", tree]);
    command.env("GIT_INDEX_FILE", &index);
    let load = crate::read_jobs::run(command, 128 * 1024, None);
    if !load.ok { return Err(load.message()); }
    let mut command = git::git_command(dir, &["check-attr", "--cached", "--stdin", "-z", "filter"]);
    command.env("GIT_INDEX_FILE", &index);
    let attributes = crate::read_jobs::run_bytes(command, 32 * 1024 * 1024, Some(paths.stdout));
    if !attributes.ok { return Err(tr!("core-system-could-not-read-the-target-trees").into()); }
    let fields: Vec<_> = attributes.stdout.split(|byte| *byte == 0).collect();
    Ok(fields.as_chunks::<3>().0.iter().any(|row| row[2] == b"lfs"))
}

pub fn require_lfs_for_checkout(dir: &Path, revision: &str) -> Result<(), String> {
    if !git_lfs_available(dir) && tree_uses_lfs(dir, revision)? {
        return Err(gitcraft_l10n::text(LFS_REQUIRED).into());
    }
    Ok(())
}

/// Git LFS lists repository-relative patterns, with a separate source
/// attributes file and an optional lockable annotation.
fn lfs_rules(dir: &Path) -> Result<Vec<(String, String)>, String> {
    let tracked = git::run(dir, &["lfs", "track"]);
    if !tracked.ok { return Err(tracked.message()); }
    Ok(tracked.stdout.lines()
        .skip_while(|line| *line != "Listing tracked patterns").skip(1)
        .take_while(|line| *line != "Listing excluded patterns")
        .filter_map(|line| {
            let (name, source) = line.strip_prefix("    ")?.strip_suffix(')')?.rsplit_once(" (")?;
            Some((name.to_owned(), source.to_owned()))
        }).collect())
}

/// Resolve the selection against the current listing. A root rule and a
/// nested rule can have the same name: never guess which file to change.
pub(crate) fn untrack_lfs(dir: &Path, name: &str, run: impl Fn(&Path, &[&str]) -> GitOut) -> Result<(), String> {
    let rules = lfs_rules(dir)?;
    let mut found = rules.iter().filter(|(label, _)| label == name);
    let unavailable = || tr!("core-system-lfs-rule-unavailable", pattern = name);
    let (_, source) = found.next().ok_or_else(unavailable)?;
    if found.next().is_some() { return Err(unavailable()); }
    let source = Path::new(source);
    if source.file_name().and_then(|s| s.to_str()) != Some(".gitattributes") { return Err(unavailable()); }
    let file = crate::files::repo_path(dir, source)?;
    if !file.symlink_metadata().is_ok_and(|m| m.is_file()) { return Err(unavailable()); }
    let parent = file.parent().ok_or_else(unavailable)?;
    let root = dir.canonicalize().map_err(|e| e.to_string())?;
    if !parent.canonicalize().is_ok_and(|path| path.starts_with(&root)) { return Err(unavailable()); }
    let relative = source.parent().ok_or_else(unavailable)?.to_string_lossy().replace('\\', "/");
    let pattern = name.strip_suffix(" [lockable]").unwrap_or(name);
    let local = if relative.is_empty() { pattern } else {
        pattern.strip_prefix(&relative).and_then(|p| p.strip_prefix('/')).ok_or_else(unavailable)?
    };
    let out = run(parent, &["lfs", "untrack", "--", local]);
    if !out.ok { return Err(out.message()); }
    if lfs_rules(dir)?.iter().any(|(label, _)| label == name) {
        return Err(tr!("core-system-lfs-rule-still-present", pattern = name));
    }
    Ok(())
}

pub fn lfs_info(dir: &Path) -> LfsInfo {
    let v = git::run(dir, &["lfs", "version"]);
    if !v.ok {
        return LfsInfo::default();
    }
    let hook = git::run(dir, &["rev-parse", "--git-path", "hooks/pre-push"]).stdout.trim().to_string();
    let enabled = std::fs::read_to_string(dir.join(hook)).map(|s| s.contains("git lfs")).unwrap_or(false);
    let patterns = lfs_rules(dir).unwrap_or_default().into_iter().map(|(name, _)| name).collect();
    LfsInfo { available: true, version: v.stdout.trim().to_string(), enabled, patterns, locks: vec![] }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LfsPrunePreview {
    pub objects: Vec<String>,
    pub bytes: u64,
    pub remote: String,
    pub supports_verification: bool,
}

pub(crate) const LFS_VERIFY_PRUNE_ARGS: &[&str] = &[
    "-c", "lfs.fetchexclude=", "-c", "lfs.basictransfersonly=true", "-c", "lfs.standalonetransferagent=",
    "lfs", "prune", "--verify-remote", "--verify-unreachable", "--when-unverified=halt",
];

pub fn preview_lfs_prune(dir: &Path) -> Result<LfsPrunePreview, String> {
    let env = crate::read_jobs::run_bounded(git::git_command(dir, &["lfs", "env"]), None,
        std::time::Duration::from_secs(10), tr!("core-system-git-lfs-configuration-check-timed-out"));
    if !env.ok { return Err(env.message()); }
    let media = env.stdout.lines().find_map(|line| line.strip_prefix("LocalMediaDir="))
        .ok_or(tr!("core-system-git-lfs-did-not-report-its"))?;
    let common = git::run(dir, &["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    if !common.ok { return Err(common.message()); }
    let common_path = Path::new(common.stdout.trim());
    let expected = common_path.canonicalize().map_err(|error| error.to_string())?.join("lfs").join("objects");
    let media = Path::new(media);
    let default_storage = match media.canonicalize() {
        Ok(resolved) => resolved == expected,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => media == common_path.join("lfs").join("objects"),
        Err(error) => return Err(error.to_string()),
    };
    if !default_storage {
        return Err(tr!("core-system-cache-cleanup-is-unavailable-for-a").into());
    }
    let remote = git::run(dir, &["config", "--get", "lfs.pruneremotetocheck"]);
    let remote = if remote.ok && !remote.stdout.trim().is_empty() { remote.stdout.trim().to_owned() } else { "origin".into() };
    let named_endpoint = format!("Endpoint ({remote})=");
    let endpoint = env.stdout.lines().find_map(|line| line.strip_prefix(&named_endpoint))
        .or_else(|| env.stdout.lines().find_map(|line| line.strip_prefix("Endpoint=")));
    // Standalone file transfers can report verification success even with an empty remote.
    // Require a Git LFS batch endpoint and use only its basic transfer when pruning.
    let supports_verification = git::run(dir, &["remote", "get-url", "--", &remote]).ok &&
        endpoint.is_some_and(|endpoint| endpoint.starts_with("https://") || endpoint.starts_with("http://"));
    let mut command = git::git_command(dir, &["-c", "lfs.fetchexclude=", "lfs", "prune", "--dry-run", "--verbose", "--no-verify-remote"]);
    command.env("LC_ALL", "C");
    let result = crate::read_jobs::run(command, 8 * 1024 * 1024, None);
    if !result.ok { return Err(result.message()); }
    let mut objects = Vec::new();
    let mut bytes = 0_u64;
    for line in result.stdout.split(['\r', '\n']).chain(result.stderr.split(['\r', '\n'])) {
        let Some(details) = line.trim().strip_prefix("* ") else { continue };
        let Some(oid) = details.split_whitespace().next().filter(|oid| oid.len() == 64 && oid.bytes().all(|byte| byte.is_ascii_hexdigit())) else {
            return Err(tr!("core-system-git-lfs-returned-an-unrecognized-cache").into());
        };
        let object = expected.join(&oid[..2]).join(&oid[2..4]).join(oid);
        let resolved = object.canonicalize().map_err(|error| error.to_string())?;
        if resolved != object || !resolved.is_file() {
            return Err(tr!("core-system-a-git-lfs-cache-object-points").into());
        }
        bytes = bytes.saturating_add(resolved.metadata().map_err(|error| error.to_string())?.len());
        objects.push(oid.to_owned());
    }
    objects.sort_unstable();
    if objects.windows(2).any(|pair| pair[0] == pair[1]) || (objects.is_empty() &&
        (result.stdout.contains("would be pruned") || result.stderr.contains("would be pruned"))) {
        return Err(tr!("core-system-git-lfs-returned-incomplete-cache-details").into());
    }
    Ok(LfsPrunePreview { objects, bytes, remote, supports_verification })
}

pub fn lfs_lockable(dir: &Path, path: &str) -> Result<bool, String> {
    let result = git::run_limited(dir, &["check-attr", "-z", "filter", "lockable", "--", path], 64 * 1024);
    if !result.ok { return Err(result.message()); }
    let fields: Vec<_> = result.stdout.split_terminator('\0').collect();
    if fields.len() != 6 { return Err(tr!("core-system-git-returned-incomplete-lockable-attributes").into()); }
    Ok(fields[2] == "lfs" && fields[5] == "set")
}

pub fn lfs_locks(dir: &Path) -> Result<Vec<LfsLock>, String> {
    let mut command = git::git_command(dir, &["lfs", "locks", "--verify", "--json"]);
    command.env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never");
    let locks = crate::read_jobs::run_bounded(command, None, std::time::Duration::from_secs(20), tr!("core-system-the-git-lfs-lock-server-did"));
    if !locks.ok || !locks.stderr.trim().is_empty() { return Err(locks.message()); }
    parse_lfs_locks(&locks.stdout)
}

pub(crate) fn parse_lfs_locks(json: &str) -> Result<Vec<LfsLock>, String> {
    let value: serde_json::Value = serde_json::from_str(json.trim()).map_err(|e| e.to_string())?;
    let mut locks = Vec::new();
    for (key, ours) in [("ours", true), ("theirs", false)] {
        let rows = value.get(key).filter(|v| v.is_array() || v.is_null())
            .ok_or(tr!("core-system-the-git-lfs-server-did-not"))?;
        for row in rows.as_array().into_iter().flatten() {
            locks.push(LfsLock {
                id: row["id"].as_str().ok_or(tr!("core-system-missing-git-lfs-lock-id"))?.to_owned(),
                path: row["path"].as_str().ok_or(tr!("core-system-missing-git-lfs-lock-path"))?.to_owned(),
                owner: row["owner"]["name"].as_str().unwrap_or_default().to_owned(),
                ours,
            });
        }
    }
    Ok(locks)
}

/// The file menu generates anchored rules with escaped glob characters.
/// Query Git using the literal path, so later exceptions are honored.
fn ignored_literal(dir: &Path, pattern: &str) -> Option<bool> {
    let mut chars = pattern.strip_prefix('/')?.chars();
    let mut name = String::new();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => name.push(chars.next()?),
            '*' | '?' | '[' => return None,
            _ => name.push(ch),
        }
    }
    if name.is_empty() { return None; }
    Some(git::run(dir, &["check-ignore", "--no-index", "--", &name]).ok)
}

/// Add a pattern to .gitignore unless an effective copy already exists.
pub fn ignore(dir: &Path, pattern: &str) -> Result<bool, String> {
    use std::io::Write;
    if pattern.contains(['\r','\n','\0']) {return Err(tr!("core-system-an-ignore-rule-must-be-a").into());}
    let p=dir.join(".gitignore");
    let cur=match std::fs::read(&p) {
        Ok(bytes)=>bytes,
        Err(error) if error.kind()==std::io::ErrorKind::NotFound=>Vec::new(),
        Err(error)=>return Err(tr!("core-system-could-not-read-gitignore-its-contents", error = error)),
    };
    if cur.contains(&0) {return Err(tr!("core-system-this-gitignore-contains-binary-or-unsupported").into());}
    if cur.split(|byte|*byte==b'\n').enumerate().any(|(index,line)| {
        let line=line.strip_suffix(b"\r").unwrap_or(line);
        let line=if index==0 {line.strip_prefix(&[0xef,0xbb,0xbf]).unwrap_or(line)} else {line};
        line==pattern.as_bytes()
    }) && ignored_literal(dir, pattern) != Some(false) {return Ok(false);}
    let newline=if cur.windows(2).any(|pair|pair==b"\r\n") {b"\r\n".as_slice()} else {b"\n".as_slice()};
    let mut appended=Vec::new();
    if !cur.is_empty() && !cur.ends_with(b"\n") {appended.extend_from_slice(newline);}
    appended.extend_from_slice(pattern.as_bytes());appended.extend_from_slice(newline);
    // Append original bytes instead of decoding/replacing existing rules.
    std::fs::OpenOptions::new().create(true).append(true).open(&p).and_then(|mut file|file.write_all(&appended)).map_err(|error|error.to_string())?;
    if ignored_literal(dir, pattern) == Some(false) {
        return Err(tr!("core-system-ignore-overridden", pattern = pattern));
    }
    Ok(true)
}

#[derive(Serialize, Default, Clone)]
pub struct SparseInfo {
    pub enabled: bool,
    pub cone: bool,
    pub patterns: Vec<String>,
}

pub(crate) fn sparse_mode(dir: &Path) -> (bool, bool) {
    let flag = |key: &str| git::run(dir, &["config", "--bool", "--get", key]).stdout.trim() == "true";
    let enabled = flag("core.sparseCheckout");
    (enabled, enabled && flag("core.sparseCheckoutCone"))
}

pub fn sparse_info(dir: &Path) -> SparseInfo {
    let (enabled, cone) = sparse_mode(dir);
    let patterns = if enabled { git::run(dir, &["sparse-checkout", "list"]).stdout.lines().map(|s| s.to_string()).collect() } else { Vec::new() };
    SparseInfo { enabled, cone, patterns }
}

/// .gitignore templates offered when creating a repository (GitCraft's own short versions).
pub const GITIGNORE_TEMPLATES: [(&str, &str); 8] = [
    ("Node", "node_modules/\ndist/\nbuild/\ncoverage/\n.env\n.env.*\nnpm-debug.log*\nyarn-error.log*\n.DS_Store\n"),
    ("Rust", "/target/\n**/*.rs.bk\n*.pdb\n"),
    ("Python", "__pycache__/\n*.py[cod]\n.venv/\nvenv/\n.env\n*.egg-info/\ndist/\nbuild/\n.pytest_cache/\n"),
    ("Java", "*.class\n*.jar\n*.war\ntarget/\nbuild/\n.gradle/\nout/\n.idea/\n*.iml\n"),
    ("VisualStudio", "bin/\nobj/\n.vs/\n*.user\n*.suo\n*.cache\npackages/\nTestResults/\n"),
    ("Go", "/bin/\n*.exe\n*.test\n*.out\nvendor/\n"),
    ("Unity", "/[Ll]ibrary/\n/[Tt]emp/\n/[Oo]bj/\n/[Bb]uild/\n/[Bb]uilds/\n/[Ll]ogs/\n/[Uu]ser[Ss]ettings/\n*.csproj\n*.sln\n"),
    ("macOS / Windows", ".DS_Store\nThumbs.db\nDesktop.ini\n"),
];

/// The MIT licence, filled in with the year and name.
pub fn mit_license(year: i32, name: &str) -> String {
    format!(
        "MIT License\n\nCopyright (c) {year} {name}\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\nof this software and associated documentation files (the \"Software\"), to deal\nin the Software without restriction, including without limitation the rights\nto use, copy, modify, merge, publish, distribute, sublicense, and/or sell\ncopies of the Software, and to permit persons to whom the Software is\nfurnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all\ncopies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR\nIMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,\nFITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE\nAUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER\nLIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,\nOUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE\nSOFTWARE.\n"
    )
}

#[derive(Deserialize, Default)]
pub struct InitOptions {
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub gitignore: Vec<String>,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub readme: bool,
    /// Set up Git LFS for the new repository (`git lfs install --local`).
    #[serde(default)]
    pub lfs: bool,
}

/// Write the starting files and make the first commit if there are any.
pub fn init_files(dir: &Path, name: &str, opts: &InitOptions, run: &dyn Fn(&[&str]) -> GitOut) -> GitOut {
    if git::run(dir, &["rev-parse", "--verify", "HEAD"]).ok || std::fs::read_dir(dir).map(|items| items.filter_map(Result::ok).any(|e| e.file_name() != ".git")).unwrap_or(true) {
        return err(tr!("core-system-choose-an-empty-folder-for-a"));
    }
    let mut generated = Vec::new();
    let write_new = |name: &str, contents: String| -> Result<(), std::io::Error> {
        use std::io::Write;
        std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(name))?.write_all(contents.as_bytes())
    };
    let mut wrote = false;
    let mut ignore = String::new();
    for t in &opts.gitignore {
        if let Some((n, body)) = GITIGNORE_TEMPLATES.iter().find(|(n, _)| n == t) {
            ignore.push_str(&format!("# {n}\n{body}\n"));
        }
    }
    if !ignore.is_empty() {
        if let Err(e) = write_new(".gitignore", ignore) {
            return err(e.to_string());
        }
        generated.push(".gitignore");
        wrote = true;
    }
    if opts.license == "MIT" {
        let who = git::run(dir, &["config", "user.name"]).stdout.trim().to_string();
        let year: i32 = chrono::Local::now().format("%Y").to_string().parse().unwrap_or(2026);
        if let Err(e) = write_new("LICENSE", mit_license(year, if who.is_empty() { "the authors" } else { &who })) {
            return err(e.to_string());
        }
        generated.push("LICENSE");
        wrote = true;
    }
    if opts.readme {
        if let Err(e) = write_new("README.md", format!("# {name}\n")) {
            return err(e.to_string());
        }
        generated.push("README.md");
        wrote = true;
    }
    if !wrote {
        // The first commit is made even with nothing to add; when Git has no author name yet this is skipped quietly.
        let _ = run(&["commit", "-q", "--allow-empty", "-m", "Initial commit"]);
        return ok();
    }
    let mut args = vec!["add", "--"];
    args.extend(generated);
    let o = run(&args);
    if !o.ok {
        return o;
    }
    run(&["commit", "-q", "-m", "Initial commit"])
}

#[derive(Serialize)]
pub struct InitOutcome { pub path: String, pub warning: Option<String> }
pub fn initialize_lfs(dir: &Path, requested: bool, run: &dyn Fn(&[&str]) -> GitOut) -> InitOutcome {
    let warning = if requested {
        let result = run(&["lfs", "install", "--local"]);
        (!result.ok).then(|| tr!("core-system-repository-created-but-git-lfs-setup", message = result.message()))
    } else { None };
    InitOutcome { path: dir.to_string_lossy().into_owned(), warning }
}
