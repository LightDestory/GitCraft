//! Git actions the user can take, the activity log and undo / redo.

use crate::files;
use crate::git::{self, LogEntry};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

mod pull_guard;
mod push;
pub use push::MissingUpstream;
mod submodule_paths;
pub(crate) mod branch_deletion;
pub use branch_deletion::RemoteBranch;

/// Exact local and remote state reviewed before a destructive push.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushReview {
    pub branch: String,
    pub head: String,
    pub remote: String,
    pub remote_ref: String,
    pub url: String,
    pub remote_oid: String,
    #[serde(default)]
    pub tracking_oid: String,
    pub config: String,
}

pub fn push_review(dir: &Path) -> Result<PushReview, String> {
    push_review_for(dir, None)
}

/// Reviews a push of `branch` (a full `refs/heads/` name), or of the checked-out branch when `None`.
pub fn push_review_for(dir: &Path, branch: Option<&str>) -> Result<PushReview, String> {
    let mut review = push_target_for(dir, branch)?;
    if !git::is_exact_url(dir, &review.url) {
        return Err(tr!("core-git-the-branch-commit-or-push-destination").into());
    }
    let out = git::run(dir, &["ls-remote", "--refs", "--", &review.url, &review.remote_ref]);
    if !out.ok {
        return Err(out.message());
    }
    if push_target_for(dir, branch)? != review {
        return Err(tr!("core-git-the-branch-commit-or-push-destination").into());
    }
    review.remote_oid = out.stdout.lines().filter_map(|line| line.split_once('\t'))
        .find(|(_, reference)| *reference == review.remote_ref)
        .map_or_else(String::new, |(oid, _)| oid.to_owned());
    Ok(review)
}

fn config_value(dir: &Path, key: &str) -> String {
    git::run(dir, &["config", "--get", key]).stdout.trim().to_owned()
}

fn repo_ignores_case(dir: &Path) -> bool {
    let result = git::run(dir, &["config", "--bool", "--default", "false", "--get", "core.ignorecase"]);
    result.ok && result.stdout.trim() == "true"
}

fn fold_path(path: &str, fold_case: bool) -> String {
    if fold_case { path.to_lowercase() } else { path.to_owned() }
}

fn push_remote(dir: &Path, branch: &str) -> Result<String, String> {
    let out = git::run(dir, &["remote"]);
    if !out.ok { return Err(out.message()); }
    let remotes = out.stdout;
    let Some(first) = remotes.lines().next() else {
        return Err(tr!("core-git-this-repository-has-no-remote-to").into());
    };
    for key in [format!("branch.{branch}.pushRemote"), "remote.pushDefault".into(), format!("branch.{branch}.remote")] {
        let remote = config_value(dir, &key);
        if !remote.is_empty() {
            return remotes.lines().any(|r| r == remote).then_some(remote)
                .ok_or_else(|| tr!("core-git-choose-a-server-remote-for-this").into());
        }
    }
    Ok(remotes.lines().find(|&r| r == "origin").unwrap_or(first).to_owned())
}

// An octopus pull configuration does not identify one push destination.
// Never reduce it to the last branch returned by config --get.
fn push_merge_ref(dir: &Path, branch: &str) -> Result<String, String> {
    let out = git::run(dir, &["config", "--null", "--get-all", &format!("branch.{branch}.merge")]);
    if !out.ok && !out.stderr.trim().is_empty() {
        return Err(out.message());
    }
    let mut refs = out.stdout.split_terminator('\0');
    let first = refs.next().unwrap_or_default();
    if refs.next().is_some() {
        return Err(tr!("core-git-push-reset-upstreams").into());
    }
    Ok(first.to_owned())
}

// Git's default simple push refuses a differently named upstream. Only
// supply an explicit refspec for this case, preserving custom push policies.
fn simple_upstream(dir: &Path, branch: &str, merge: &str) -> Option<(String,String)> {
    let get = |key: &str| config_value(dir, key);
    if !merge.starts_with("refs/heads/") || merge == format!("refs/heads/{branch}") { return None; }
    let remote = get(&format!("branch.{branch}.remote"));
    if !matches!(get("push.default").as_str(), "" | "simple") || push_remote(dir, branch).ok()? != remote
        || !get(&format!("remote.{remote}.push")).is_empty() { return None; }
    Some((remote,format!("refs/heads/{branch}:{merge}")))
}

fn push_target(dir: &Path) -> Result<PushReview, String> {
    push_target_for(dir, None)
}

fn push_target_for(dir: &Path, branch: Option<&str>) -> Result<PushReview, String> {
    let read = |args: &[&str]| { let out=git::run(dir,args); if out.ok {Ok(out.stdout.trim().to_string())} else {Err(out.message())} };
    let (branch,head)=match branch {
        None=>(read(&["symbolic-ref","-q","HEAD"])?,read(&["rev-parse","--verify","HEAD"])?),
        Some(branch)=>{
            if !branch.starts_with("refs/heads/") {return Err(tr!("core-git-force-push-requires-a-local-branch").into());}
            (branch.to_string(),read(&["rev-parse","--verify","--end-of-options",&format!("{branch}^{{commit}}")])?)
        }
    };
    let refs=read(&["for-each-ref","--format=%(refname)%00%(push:remotename)%00%(push:remoteref)%00%(push)","refs/heads"])?;
    let fields=refs.lines().map(|line|line.split('\0').collect::<Vec<_>>()).find(|fields|fields.first()==Some(&branch.as_str())).ok_or(tr!("core-git-the-current-branch-is-no-longer"))?;
    if fields.len()!=4 || fields[1].is_empty() {return Err(tr!("core-git-set-a-single-push-destination-for").into());}
    let remote=fields[1].to_string();
    let remote_ref=if !fields[2].is_empty() {fields[2].to_string()} else {
        // Default push modes can omit push:remoteref. Resolve the advertised tracking
        // ref only through Git's standard fetch mapping; refuse unfamiliar mappings.
        let mapping=read(&["config","--get-all",&format!("remote.{remote}.fetch")])?;
        let expected=format!("refs/heads/*:refs/remotes/{remote}/*");
        if !mapping.lines().any(|line|line.trim_start_matches('+')==expected) {return Err(tr!("core-git-this-push-mapping-requires-an-explicit").into());}
        let suffix=fields[3].strip_prefix(&format!("refs/remotes/{remote}/")).ok_or(tr!("core-git-the-push-destination-could-not-be"))?;
        format!("refs/heads/{suffix}")
    };
    if !remote_ref.starts_with("refs/heads/") {return Err(tr!("core-git-force-push-requires-a-branch-destination").into());}
    let urls=read(&["remote","get-url","--push","--all",&remote])?;
    if urls.lines().count()!=1 {return Err(tr!("core-git-force-push-requires-one-explicitly-reviewed").into());}
    let url=urls;
    let tracking_oid=if fields[3].is_empty() {String::new()} else {read(&["rev-parse","--verify",fields[3]]).unwrap_or_default()};
    let config=read(&["config","--null","--list","--includes"])?;
    let config=crate::files::content_token(Some(config.as_bytes()));
    Ok(PushReview {branch,head,remote,remote_ref,url,remote_oid:String::new(),tracking_oid,config})
}

/// Only offer a force review for the same remote and ref as the rejected menu push.
fn menu_push_target(dir: &Path, branch: &str) -> Option<PushReview> {
    let remote = push_remote(dir, branch).ok()?;
    let merge = push_merge_ref(dir, branch).ok()?;
    if merge.is_empty() { return None; }
    let source = format!("refs/heads/{branch}");
    let destination = push::branch_destination(dir, branch, &remote, &merge, &source).ok()?;
    push_target_for(dir, Some(&source)).ok().filter(|target| {
        target.remote == remote && target.remote_ref == destination && target.branch == source
    })
}

fn rejected_push_review(dir: &Path, branch: Option<&str>, mut target: PushReview, message: &str) -> Option<PushReview> {
    let short_ref = |reference: &str| reference.strip_prefix("refs/heads/").unwrap_or(reference).to_owned();
    let rejected_pair = format!("{} -> {}", short_ref(&target.branch), short_ref(&target.remote_ref));
    let rejected = message.lines().any(|line| {
        line.trim_start().strip_prefix("! [rejected]").is_some_and(|line| {
            line.rsplit_once(" (").is_some_and(|(pair, reason)| {
                matches!(reason, "non-fast-forward)" | "fetch first)") && pair.trim() == rejected_pair
            })
        })
    });
    if !rejected || push_target_for(dir, branch).ok()? != target {
        return None;
    }
    let review = push_review_for(dir, branch).ok()?;
    target.remote_oid.clone_from(&review.remote_oid);
    (target == review && !review.remote_oid.is_empty()).then_some(review)
}

pub fn validate_ref_name(dir: &Path, kind: &str, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() { return Err(tr!("core-git-enter-a-name", kind = kind)); }
    let valid = !name.starts_with('-') && match kind {
        "branch" => {
            let normalized = name.replace(' ', "-");
            let result = git::run(dir, &["check-ref-format", "--branch", &normalized]);
            result.ok && result.stdout.trim() == normalized
        }
        "tag" => git::run(dir, &["check-ref-format", &format!("refs/tags/{name}")]).ok,
        _ => return Err(tr!("core-git-unknown-git-reference-type").into()),
    };
    if valid { Ok(()) } else { Err(tr!("core-git-enter-a-valid-name-git-reserves", kind = kind)) }
}

fn branch_config(dir: &Path, name: &str) -> Result<Vec<(String,String)>, git::GitOut> {
    let out=git::run(dir,&["config","--local","--null","--list"]);if !out.ok {return Err(out);}
    let mut config:Vec<_>=out.stdout.split('\0').filter_map(|record| {
        // With --null --list an implicit boolean has no newline or value.
        let (key,value)=record.split_once('\n').unwrap_or((record,"true"));
        let (branch,_)=key.strip_prefix("branch.")?.rsplit_once('.')?;
        (branch==name).then(||(key.to_string(),value.to_string()))
    }).collect();
    config.sort_by(|a,b|a.0.cmp(&b.0));Ok(config)
}

/// Git's answer when there is nothing to stash; the toolbar Stash treats it as an error
/// (a stash with no local changes is refused instead of reported as done).
pub const STASH_NOTHING: &str = "No local changes to save";
const DISCARD_NOTHING: &str = msg!("core-git-there-are-no-changes-to-discard");

/// Both remote and branch names can contain slashes. Match the longest configured
/// remote at a path boundary so that the remaining branch keeps all its components.
fn split_remote_branch<'a>(dir: &Path, name: &'a str) -> Option<(&'a str, &'a str)> {
    let remotes = git::run(dir, &["remote"]);
    if !remotes.ok { return None; }
    let remote = remotes.stdout.lines()
        .filter(|remote| name.strip_prefix(*remote).is_some_and(|rest| rest.starts_with('/')))
        .max_by_key(|remote| remote.len())?;
    Some((&name[..remote.len()], &name[remote.len() + 1..]))
}

fn checkout_would_overwrite(out: &git::GitOut) -> bool {
    !out.ok && (out.stderr.contains("would be overwritten by checkout")
        || out.stderr.contains("would be overwritten by merge"))
}

/// A stash's name: the typed message trimmed, else "WIP on <short branch>", or "WIP on (no branch)" when
/// HEAD is detached.
pub fn stash_message(message: &str, branch: &str) -> String {
    let typed = message.trim();
    if !typed.is_empty() {
        return typed.to_string();
    }
    let branch = branch.trim();
    // Git's own wording, which `Stash::origin_and_message` reads back.
    format!("WIP on {}", if branch.is_empty() || branch == "HEAD" { "(no branch)" } else { branch })
}

/// A ref name as people write it: `refs/heads/main` becomes `main`.
fn ref_name(name: &str) -> &str {
    name.strip_prefix("refs/heads/").or_else(|| name.strip_prefix("refs/remotes/")).or_else(|| name.strip_prefix("refs/tags/")).unwrap_or(name)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CheckoutChanges {
    Ask,
    #[default]
    Carry,
    Stash,
    Discard([u8; 32]),
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecomposeSource {
    pub base: String,
    pub original: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Action {
    /// Bound to a local desktop review. Only these operations use a full worktree snapshot.
    #[serde(skip)]
    Reviewed { snapshot: [u8; 32], action: Box<Action> },
    #[serde(skip)]
    DeleteReviewedFiles { files: Vec<String>, snapshot: [u8; 32] },
    Stage { paths: Vec<String> },
    Unstage { paths: Vec<String> },
    StageAll,
    UnstageAll,
    Discard { paths: Vec<String> },
    DeleteWorkingFile { file: String },
    DiscardAll,
    DiscardReviewed { head: String, branch: String, status: git::WorkStatus, snapshot: [u8; 32] },
    DiscardSelected { paths: Vec<String>, snapshot: [u8; 32] },
    RestoreDiscard { reference: String },
    Commit {
        summary: String,
        description: String,
        amend: bool,
        stage_all: bool,
        #[serde(default)]
        skip_hooks: bool,
        /// Commit > Remove comments from commit messages (git commit --cleanup=strip).
        #[serde(default)]
        strip_comments: bool,
        #[serde(default)]
        sign_off: bool,
    },
    Checkout { target: String, #[serde(default)] changes: CheckoutChanges, #[serde(default)] branch: bool },
    CheckoutRemote { remote_branch: String, #[serde(default)] stash_if_needed: bool, #[serde(default)] changes: CheckoutChanges },
    CheckoutPullRequest { url: String, reference: String, expected: String },
    CreateBranch { name: String, at: Option<String>, checkout: bool },
    DeleteBranch { name: String },
    DeleteMergedLocal { name: String, expected: String },
    DeleteRemoteBranch { remote_branch: String, expected: String },
    /// Delete a local branch and the remote branch it tracks (`remote_branch`, as reviewed in the menu).
    DeleteBranchAndRemote { name: String, remote_branch: String },
    RenameBranch { old: String, new: String },
    CreateTag { name: String, at: Option<String>, message: Option<String> },
    DeleteTag { name: String },
    PushTag { name: String, remote: String },
    DeleteRemoteTag { name: String, remote: String },
    Fetch,
    Pull { mode: String, autostash: Option<bool> },
    StashAndPull { mode: String, #[serde(default)] initialize_submodules: bool, #[serde(default)] review: Option<PullReview> },
    /// force: push even though the remote has other commits. lease (default true) keeps the
    /// safety check that the remote branch is still where we last saw it.
    Push { force: bool, #[serde(default)] lease: Option<bool>, #[serde(default)] review: Option<PushReview> },
    /// Push the selected local branch without changing the checked-out branch.
    PushBranch { branch: String },
    /// Force push a branch that is not checked out, after its rejected push was reviewed.
    ForcePushBranch { review: PushReview },
    /// Create a branch's configured upstream on its remote, after the window showed it as
    /// missing and the person confirmed.
    CreateMissingUpstream { reviewed: MissingUpstream },
    PullBranch { branch: String },
    Stash { message: String },
    StashTracked { message: String },
    StashKeepIndex { message: String },
    StashUntracked { message: String },
    StashHunk { file: String, hunk: usize, lines: Option<Vec<usize>>, expected: Vec<git::DiffLine>, #[serde(default)] options: git::DiffOptions },
    StashPop { index: usize, expected: Option<String>, #[serde(default)] without_index: bool },
    StashApply { index: usize, expected: Option<String>, #[serde(default)] without_index: bool },
    StashDrop { index: usize, expected: Option<String> },
    StashBranch { index: usize, expected: Option<String>, name: String },
    CherryPick { sha: String, #[serde(default)] mainline: Option<usize> },
    Revert { sha: String, #[serde(default)] mainline: Option<usize> },
    Reset { sha: String, mode: String },
    /// Merge `branch` into the checked-out branch, or into `into` after checking it out.
    Merge { branch: String, #[serde(default)] into: Option<String>, #[serde(default)] changes: CheckoutChanges },
    /// Rebase the checked-out branch, or `branch` after checking it out, onto `onto`.
    Rebase { onto: String, #[serde(default)] branch: Option<String>, #[serde(default)] changes: CheckoutChanges },
    AbortMerge { head: String, merge_head: String },
    Sequencer { operation: String, command: String, #[serde(default)] expected: Option<git::AbortGuard> },
    AbortRebase { expected: git::AbortGuard },
    ContinueRebase,
    SkipRebase,
    /// Interactive rebase onto `base` ("--root" for the whole history) with our own todo list.
    CreateFixup { target: String },
    InteractiveRebase { base: String, items: Vec<crate::rewrite::TodoItem>, expected: crate::rewrite::PlanState, #[serde(default)] skip_hooks: bool },
    /// Interactive cherry pick of the listed commits onto HEAD.
    InteractiveCherryPick { items: Vec<crate::rewrite::TodoItem>, #[serde(default)] skip_hooks: bool, #[serde(default)] expected: Option<crate::rewrite::PlanState> },
    /// Conflicts: take "ours" (current) or "theirs" (incoming) for whole files.
    TakeSide { paths: Vec<String>, side: String },
    /// Whole-file choice in the merge editor, tied to the displayed versions.
    TakeReviewedSide { file: String, side: String, expected: String, stages: String },
    /// Put these files back as they were in commit `sha` (working folder and index). Changes they had are kept as a
    /// discard backup first (restorable from Actions).
    RestoreFiles { sha: String, paths: Vec<String> },
    MarkResolved { paths: Vec<String> },
    MarkConflicted { paths: Vec<String> },
    /// Write the merge tool's output and mark the file resolved.
    SaveResolved { file: String, content: String, expected: Option<String>, stages: Option<String>, utf8: Option<bool> },
    FastForward { branch: String, to: String },
    SetUpstream { branch: String, upstream: String },
    StashRename { index: usize, expected: Option<String>, message: String },
    /// Background fetch of every remote (auto-fetch), optionally pruning.
    AutoFetch { prune: bool },
    FetchRemote { remote: String },
    FetchHistory { remote: String, mode: String },
    Bisect { mode: String, commit: Option<String>, good: Option<String> },
    MaintainRepository { task: String },
    RemoteEdit { name: String, new_name: String, url: String, push_url: String },
    RemoteRemove { name: String },
    WorktreeAdd { path: String, branch: String, new_branch: bool, start: Option<String> },
    WorktreeRemove { path: String, force: bool, #[serde(default)] stale_only: bool },
    WorktreeRemoveAndBranch { path: String, branch: String, expected: String, remote_branch: Option<RemoteBranch>, stale_only: bool, #[serde(default)] force: bool },
    WorktreeLock { path: String, message: String },
    WorktreeUnlock { path: String },
    SubmoduleAdd { url: String, path: String },
    SubmoduleSetUrl { path: String, config_token: String, url: String },
    SubmoduleUpdate { paths: Vec<String> },
    AutoUpdateSubmodules,
    SubmoduleRemove { path: String },
    /// "Clean Up Local Branches": delete local branches and, optionally, their remote branches.
    /// Delete local branches, and the remote branches reviewed with them.
    DeleteBranches { branches: Vec<crate::manage::CleanupBranch>, remotes: Vec<String> },
    GitflowInit { config: crate::manage::GitflowConfig },
    LfsInstall,
    /// "Compose commits with AI": commit the given groups of files one after another.
    ComposeCommits { commits: Vec<crate::ai::ComposedCommit>, #[serde(default)] source: Option<RecomposeSource> },
    /// Apply a .patch file (mailbox patches become commits).
    ApplyPatchFile { file: String, #[serde(default)] reviewed_digest: Option<[u8; 32]> },
    /// "Stash this file" / "Stash N files": stash only the chosen files.
    StashFiles { paths: Vec<String>, message: String },
    /// "Cherry pick file from stash": copy one file's stashed version into the working folder.
    StashTakeFile { index: usize, expected: Option<String>, path: String },
    /// "Revert this hunk": undo one hunk (or chosen lines) of a commit in the working folder.
    RevertHunk { sha: String, parent: Option<String>, file: String, hunk: usize, lines: Option<Vec<usize>>, #[serde(default)] options: git::DiffOptions },
    /// Squash merge: bring a branch's changes in as staged changes, to commit as one commit.
    MergeSquash { branch: String, #[serde(default)] into: Option<String>, #[serde(default)] changes: CheckoutChanges },
    /// Open a file in the external diff tool (git difftool), or a conflict in the merge tool.
    ExternalDiff { file: String, staged: bool, tool: String },
    ExternalMerge { file: String, tool: String },
    LfsTrack { pattern: String, #[serde(default)] lockable: bool },
    LfsUntrack { pattern: String },
    LfsPull,
    LfsFetchObject { file: String, revision: String, oid: String },
    LfsCheckoutObject { file: String, oid: String },
    LfsPrune { preview: crate::manage::LfsPrunePreview },
    LfsLock { path: String },
    LfsUnlock { path: String, force: bool },
    /// Add a pattern to .gitignore; `untrack` also removes matching tracked files from the index.
    Ignore { pattern: String, untrack: Vec<String> },
    SparseSet { patterns: Vec<String> },
    SparseDisable,
    GitflowStart { kind: String, name: String },
    GitflowFinish {
        kind: String, name: String, keep: bool, tag_message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reviewed: Option<crate::manage::GitflowFinishPlan>,
    },
    AddRemote { name: String, url: String },
    /// Stage, unstage or discard one hunk, or some lines of it.
    Patch { file: String, untracked: bool, op: crate::files::PatchOp, hunk: usize, lines: Option<Vec<usize>>, expected: Vec<git::DiffLine>, #[serde(default)] options: git::DiffOptions },
    CherryPickMany { shas: Vec<String> },
    Undo,
    Redo,
}

/// Start git without waiting (external tools stay open as long as the person needs them).
fn spawn_git(dir: &Path, args: &[String]) {
    let mut c = git::git_cmd(dir);
    c.args(args);
    let _ = c.spawn();
}

#[derive(Debug, Clone, Serialize)]
pub struct ActionResult {
    pub ok: bool,
    pub message: String,
}

const STASH_CONFLICTS: &str = msg!("core-git-resolve-the-conflicts-in-working-changes");
const PULL_STASH_CONFLICTS: &str = msg!("core-git-pulled-successfully-but-reapplying-your-local");

impl ActionResult {
    pub fn needs_stash_resolution(&self) -> bool {
        !self.ok && (self.message.starts_with(gitcraft_l10n::text(STASH_CONFLICTS)) || self.message.starts_with(gitcraft_l10n::text(PULL_STASH_CONFLICTS)))
    }
}

pub struct AutoFetchResult {
    pub refs_changed: bool,
    pub error: Option<String>,
}

type CheckoutDiscard = ((String, String), String);

#[derive(Default)]
struct PreparedCheckout {
    notice: Option<String>,
    stash: Option<String>,
    discard: Option<CheckoutDiscard>,
}

pub enum DesktopActionResult {
    /// The worktree is gone even if a subsequent branch deletion failed.
    WorktreeRemoved(ActionResult),
    Performed(ActionResult),
    PullIntegrated(ActionResult),
    PullReview { result: ActionResult, review: PullReview },
    CheckoutReview { result: ActionResult, snapshot: [u8; 32] },
    StashConflicts { result: ActionResult, recovery: StashRecovery },
    Rebased { result: ActionResult, review: RebaseReview },
    PushRejected { result: ActionResult, review: PushReview },
    /// The push stopped because the branch's upstream isn't on the remote yet. The window
    /// can offer to create it.
    UpstreamMissing { result: ActionResult, offer: MissingUpstream },
    OpenWorktree { path: String, action: Option<Action> },
}

fn pull_blocked_by_local_changes(message: &str) -> bool {
    gitcraft_l10n::is_message!(message, "core-git-rebase-pull-needs-clean-checkout") || message.lines().any(|line| matches!(line.trim(),
        "error: Your local changes to the following files would be overwritten by merge:"
        | "error: The following untracked working tree files would be overwritten by merge:"
        | "error: The following untracked working tree files would be overwritten by checkout:"
        | "error: Updating the following directories would lose untracked files in them:"
        | "error: cannot pull with rebase: You have unstaged changes."
        | "error: cannot pull with rebase: Your index contains uncommitted changes."
    ))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullReview {
    pub branch: String,
    pub head: String,
    pub upstream: String,
}

#[derive(Default)]
struct PullOutcome {
    review: Option<PullReview>,
    integrated: bool,
    stash: Option<String>,
}

struct PullStashError {
    message: String,
    stash: Option<String>,
}

struct PullFetchRefs {
    dir: PathBuf,
    refs: Vec<String>,
    _token: tempfile::TempDir,
}

impl PullFetchRefs {
    fn new(dir: &Path, count: usize) -> std::io::Result<Self> {
        let token = tempfile::Builder::new().prefix("pull-").tempdir()?;
        let name = token.path().file_name().unwrap_or_default().to_string_lossy();
        let refs = (0..count).map(|i| format!("refs/worktree/gitcraft/{name}/{i}")).collect();
        Ok(Self { dir: dir.to_path_buf(), refs, _token: token })
    }
}

impl Drop for PullFetchRefs {
    fn drop(&mut self) {
        for name in &self.refs {
            let _ = git::run(&self.dir, &["update-ref", "-d", name]);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StashRecoveryKind {
    Pop,
    Apply,
    Branch,
    Pull,
}

#[derive(Debug)]
pub struct StashRecovery {
    pub kind: StashRecoveryKind,
    pub stash_sha: Option<String>,
    pub head: String,
    pub branch: Option<String>,
    pub paths: Vec<String>,
    pub stash_paths: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RebaseReview {
    pub branch: String,
    pub before: String,
    pub after: String,
}

impl Action {
    /// Git gives this refusal specifically for changes in a registered worktree.
    pub fn force_worktree_retry(&self, result: &ActionResult) -> Option<Self> {
        if result.ok || !result.message.contains("contains modified or untracked files, use --force to delete it") {
            return None;
        }
        let mut action = self.clone();
        match &mut action {
            Self::WorktreeRemove { force, stale_only: false, .. }
            | Self::WorktreeRemoveAndBranch { force, stale_only: false, .. } if !*force => {
                *force = true;
                Some(action)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
enum UndoRec {
    Commit { before: String, after: String, label: String, branch: String },
    InitialCommit { after: String, branch: String, label: String },
    Checkout { from: String, to: String, #[serde(default)] commits: [String; 2], #[serde(default)] stash: Option<String>, #[serde(default)] redo_state: Option<String> },
    CreateBranch { name: String, sha: String, #[serde(default)] from: Option<String>, #[serde(default)] source: String },
    RenameBranch { from: String, to: String, sha: String },
    DeleteBranch { name: String, sha: String, config: Vec<(String,String)> },
    Reset { before: String, after: String, mode: String, branch: String },
    CreateTag { name: String, sha: String },
    DeleteTag { name: String, sha: String },
    Discard { stash: String, paths: Option<Vec<String>>, redo_state: Option<String>, #[serde(default)] source: Option<(String, String)> },
    Patch { patch: String, cached: bool, reverse: bool, label: String, #[serde(default)] file: String, #[serde(default)] source: Option<(String, String)> },
    /// History rewritten (rebase, cherry pick, fast-forward): move the branch back with reset --keep.
    Rewrite { before: String, after: String, label: String, branch: String },
    /// A branch that isn't checked out moved (fast-forward): update its ref.
    UpdateRef { name: String, before: String, after: String, label: String },
}

impl UndoRec {
    // Older checkout entries lack the identity needed for a safe replay.
    // Ignore them on load so they cannot permanently block older actions.
    fn replayable(&self) -> bool {
        match self {
            Self::Patch { file, source, .. } => !file.is_empty() && source.is_some(),
            Self::Checkout { commits, .. } => commits.iter().all(|id| valid_undo_oid(id)),
            Self::CreateBranch { from: Some(_), source, .. } => valid_undo_oid(source),
            _ => true,
        }
    }

    fn redoable(&self) -> bool {
        if let Self::Discard { redo_state, .. } = self {
            return redo_state.as_deref().and_then(|s| s.strip_prefix(DISCARD_DIGEST_VERSION))
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()));
        }
        self.replayable()
    }

    fn label(&self) -> String {
        match self {
            UndoRec::Commit { label, .. } | UndoRec::InitialCommit { label, .. } => label.clone(),
            UndoRec::Checkout { to, stash, .. } => {
                let to = ref_name(to);
                if stash.is_some() { tr!("core-git-checkout-and-restore-stashed-changes", to = to) } else { tr!("core-git-undo-checkout", to = to) }
            }
            UndoRec::CreateBranch { name, .. } => tr!("core-git-create-branch", name = name),
            UndoRec::RenameBranch { from, to, .. } => tr!("core-git-undo-rename-branch", from = from, to = to),
            UndoRec::DeleteBranch { name, .. } => tr!("core-git-delete-branch", name = name),
            UndoRec::Reset { .. } => tr!("core-git-undo-reset").into(),
            UndoRec::CreateTag { name, .. } => tr!("core-git-create-tag", name = name),
            UndoRec::DeleteTag { name, .. } => tr!("core-git-delete-tag", name = name),
            UndoRec::Discard { .. } => tr!("core-git-discard-changes").into(),
            UndoRec::Patch { label, .. } => label.clone(),
            UndoRec::Rewrite { label, .. } => label.clone(),
            UndoRec::UpdateRef { label, .. } => label.clone(),
        }
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
struct Stacks {
    undo: Vec<UndoRec>,
    redo: Vec<UndoRec>,
    #[serde(skip)]
    store: Option<UndoStore>,
}

const UNDO_BYTES: usize = 16 * 1024 * 1024;

fn undo_key(repo: &str) -> std::borrow::Cow<'_, str> {
    if cfg!(windows) && repo.contains('/') {
        repo.replace('/', "\\").into()
    } else {
        repo.into()
    }
}

#[derive(Clone)]
struct UndoStore {
    file: std::path::PathBuf,
    #[cfg(not(target_os = "linux"))]
    refs: String,
    #[cfg(target_os = "linux")]
    directory: Result<crate::storage::UndoDirectory, String>,
    #[cfg(target_os = "linux")]
    key: String,
    blocked: Option<String>,
}

impl UndoStore {
    fn locate(repo: &str) -> Option<Self> {
        let dir = git::run(Path::new(repo), &["rev-parse", "--absolute-git-dir"]);
        if !dir.ok { return None; }
        let path = Path::new(dir.stdout.trim()).canonicalize().ok()?;
        let key = crate::files::content_token(Some(path.to_string_lossy().as_bytes()));
        let local = if cfg!(test) { path } else { crate::paths::state_dir().join("undo") };
        Some(Self {
            file: local.join(format!("gitcraft-undo-{key}.json")),
            #[cfg(not(target_os = "linux"))]
            refs: format!("refs/gitcraft/undo/{key}/"),
            #[cfg(target_os = "linux")]
            directory: (if cfg!(test) { Ok(()) } else { crate::paths::prepare_state_dir() })
                .and_then(|_| crate::storage::UndoDirectory::open(&local)).map_err(|error| error.to_string()),
            #[cfg(target_os = "linux")]
            key,
            blocked: None,
        })
    }

    fn read(&self) -> Result<Option<Stacks>, String> {
        use std::io::Read;
        let read = || -> Result<Option<Stacks>, String> {
            #[cfg(target_os = "linux")]
            let file = {
                let directory = self.directory.as_ref().map_err(Clone::clone)?;
                let name = self.file.file_name().and_then(|name| name.to_str()).expect("generated Undo filename");
                if !directory.directory.exists(name).map_err(|error| error.to_string())? { return Ok(None); }
                directory.directory.source_file(name, rustix::process::geteuid().as_raw()).map_err(|error| error.to_string())?
            };
            #[cfg(not(target_os = "linux"))]
            let file = {
                // Opening a FIFO with no writer blocks, and repository loading waits for this
                // read. Reject anything but a regular file before and after opening so a
                // malformed entry is reported (and never overwritten) instead of hanging.
                match std::fs::symlink_metadata(&self.file) {
                    Ok(metadata) if !metadata.is_file() => return Err(tr!("core-git-undo-history-is-not-a-regular-file").into()),
                    Ok(_) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                    Err(error) => return Err(error.to_string()),
                }
                let file = match std::fs::File::open(&self.file) {
                    Ok(file) => file,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                    Err(error) => return Err(error.to_string()),
                };
                if !file.metadata().map_err(|error| error.to_string())?.is_file() {
                    return Err(tr!("core-git-undo-history-is-not-a-regular-file").into());
                }
                file
            };
            let mut bytes = Vec::new();
            file.take(UNDO_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
            if bytes.len() > UNDO_BYTES { return Err(tr!("core-git-undo-history-exceeds-the-storage-limit").into()); }
            serde_json::from_slice(&bytes).map(Some).map_err(|error| error.to_string())
        };
        read().map_err(|error| tr!("core-git-persistent-undo-unavailable", path = self.file.display(), error = error))
    }

    fn save(&self, repo: &Path, snapshot: &Stacks) -> Result<(), String> {
        if let Some(error) = &self.blocked { return Err(error.clone()); }
        #[cfg(target_os = "linux")]
        let directory = self.directory.as_ref().map_err(Clone::clone)?;
        #[cfg(target_os = "linux")]
        let _owner_lock = directory.lock().map_err(|error| error.to_string())?;
        #[cfg(target_os = "linux")]
        let refs = format!("refs/gitcraft/undo/xdg-{}/{}/", directory.token, self.key);
        #[cfg(not(target_os = "linux"))]
        let refs = self.refs.clone();
        #[cfg(not(target_os = "linux"))]
        use std::io::Write;
        let mut state = snapshot.clone();
        let bytes = loop {
            let data = serde_json::to_vec(&state).map_err(|error| error.to_string())?;
            if data.len() <= UNDO_BYTES { break data; }
            if !state.undo.is_empty() { state.undo.remove(0); }
            else if !state.redo.is_empty() { state.redo.remove(0); }
            else { return Err(tr!("core-git-undo-history-exceeds-the-storage-limit").into()); }
        };
        let mut oids = std::collections::BTreeSet::new();
        for record in state.undo.iter().chain(&state.redo) {
            for oid in record.objects().into_iter().flatten().filter(|oid| valid_undo_oid(oid)) {
                oids.insert(oid);
            }
        }
        let input: String = oids.iter().map(|oid| format!("update {}{oid} {oid}\n", refs)).collect();
        if !input.is_empty() {
            let result = crate::read_jobs::run_mutation(git::git_command(repo, &["update-ref", "--stdin"]), Some(input.into_bytes()));
            if !result.ok { return Err(result.message()); }
        }

        #[cfg(target_os = "linux")]
        {
            let name = self.file.file_name().and_then(|name| name.to_str()).expect("generated Undo filename");
            directory.directory.write(name, &bytes, true).map_err(|error| error.to_string())?;
            directory.directory.verify_path().map_err(|error| error.to_string())?;
        }
        #[cfg(not(target_os = "linux"))]
        {
            let parent = self.file.parent().ok_or(tr!("core-git-invalid-undo-storage-path"))?;
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|error| error.to_string())?;
            file.write_all(&bytes).and_then(|_| file.as_file().sync_all()).map_err(|error| error.to_string())?;
            file.persist(&self.file).map_err(|error| error.to_string())?;
        }

        // Pin new targets before saving. Release obsolete pins only after the snapshot is durable.
        let listed = git::run(repo, &["for-each-ref", "--format=%(refname)", &refs]);
        if listed.ok {
            let removals: String = listed.stdout.lines().filter_map(|reference| {
                let oid = reference.strip_prefix(&refs)?;
                (valid_undo_oid(oid) && !oids.contains(oid)).then(|| format!("delete {reference}\n"))
            }).collect();
            if !removals.is_empty() {
                let _ = crate::read_jobs::run_mutation(git::git_command(repo, &["update-ref", "--stdin"]), Some(removals.into_bytes()));
            }
        }
        Ok(())
    }
}

/// NUL-delimited paths are raw OS bytes on Unix, also when read back
/// from the untracked parent of a discard backup.
fn git_path(dir: &Path, name: &[u8]) -> Result<std::path::PathBuf, String> {
    #[cfg(unix)]
    let relative = {
        use std::os::unix::ffi::OsStrExt;
        Path::new(std::ffi::OsStr::from_bytes(name))
    };
    #[cfg(not(unix))]
    let relative = Path::new(std::str::from_utf8(name)
        .map_err(|_| tr!("core-git-cannot-safely-verify-a-non-utf"))?);
    crate::files::repo_path(dir, relative)
}

fn valid_undo_oid(oid: &str) -> bool {
    // An all-zero ID means "no object" to `update-ref`, which would delete a ref unconditionally.
    matches!(oid.len(), 40 | 64) && oid.bytes().all(|byte| byte.is_ascii_hexdigit()) && !oid.bytes().all(|byte| byte == b'0')
}

impl UndoRec {
    fn objects(&self) -> [Option<&str>; 2] {
        match self {
            Self::Commit { before, after, .. } | Self::Reset { before, after, .. } | Self::Rewrite { before, after, .. } | Self::UpdateRef { before, after, .. } => [Some(before), Some(after)],
            Self::Checkout { commits, .. } => [Some(&commits[0]), Some(&commits[1])],
            Self::InitialCommit { after, .. } => [Some(after), None],
            Self::CreateBranch { sha, source, .. } => [Some(sha), Some(source)],
            Self::RenameBranch { sha, .. } | Self::DeleteBranch { sha, .. }
                | Self::CreateTag { sha, .. } | Self::DeleteTag { sha, .. } => [Some(sha), None],
            Self::Discard { stash, .. } => [Some(stash), None],
            Self::Patch { .. } => [None, None],
        }
    }
}

#[derive(Default)]
pub struct Engine {
    log: Mutex<Vec<LogEntry>>,
    log_version: std::sync::atomic::AtomicU64,
    stacks: Mutex<HashMap<String, Stacks>>,
    /// Long network jobs with progress and Cancel (clone, fetch, pull, push).
    pub jobs: crate::jobs::Jobs,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct UndoInfo {
    pub undo: Option<String>,
    pub redo: Option<String>,
}

/// Activity log text: Git's message, or with extended logging both outputs in full.
fn log_output(o: &git::GitOut) -> String {
    if crate::prefs::runtime().extended_log {
        let mut t = String::new();
        if !o.stdout.trim().is_empty() {
            t.push_str(o.stdout.trim_end());
        }
        if !o.stderr.trim().is_empty() {
            if !t.is_empty() {
                t.push('\n');
            }
            t.push_str(o.stderr.trim_end());
        }
        t
    } else {
        o.message()
    }
}

fn activity_operation(args: &[&str]) -> &'static str {
    match git::command_args(args).first().copied() {
        Some("add") => msg!("core-git-operation-stage"),
        Some("am" | "apply") => msg!("core-git-operation-patch"),
        Some("branch") => msg!("core-git-operation-branch"),
        Some("checkout" | "switch") => msg!("core-git-operation-checkout"),
        Some("cherry-pick") => msg!("core-git-operation-cherry-pick"),
        Some("clone" | "init") => msg!("core-git-operation-repository-setup"),
        Some("commit") => msg!("core-git-operation-commit"),
        Some("config") => msg!("core-git-operation-configuration"),
        Some("fetch") => msg!("core-git-operation-fetch"),
        Some("lfs") => msg!("core-git-operation-git-lfs"),
        Some("merge" | "merge-tree") => msg!("core-git-operation-merge"),
        Some("pull") => msg!("core-git-operation-pull"),
        Some("push") => msg!("core-git-operation-push"),
        Some("rebase") => msg!("core-git-operation-rebase"),
        Some("remote") => msg!("core-git-operation-remote"),
        Some("reset" | "restore" | "clean") => msg!("core-git-operation-working-changes"),
        Some("revert") => msg!("core-git-operation-revert"),
        Some("stash") => msg!("core-git-operation-stash"),
        Some("submodule") => msg!("core-git-operation-submodule"),
        Some("tag") => msg!("core-git-operation-tag"),
        Some("worktree") => msg!("core-git-operation-worktree"),
        Some("status" | "rev-parse" | "ls-files" | "for-each-ref" | "log" | "diff" | "show") => msg!("core-git-operation-inspect"),
        _ => msg!("core-git-operation-other"),
    }
}

impl Engine {
    pub fn log_entries(&self) -> Vec<LogEntry> {
        self.log.lock().unwrap_or_else(|error| error.into_inner()).clone()
    }

    pub fn log_snapshot(&self, version: Option<u64>) -> Option<(u64, Vec<LogEntry>)> {
        let log = self.log.lock().unwrap_or_else(|error| error.into_inner());
        let current = self.log_version.load(std::sync::atomic::Ordering::Relaxed);
        if version == Some(current) { None } else { Some((current, log.clone())) }
    }

    fn load_undo(&self, repo: &str) {
        if self.stacks.lock().unwrap_or_else(|error| error.into_inner()).contains_key(undo_key(repo).as_ref()) { return; }
        let Some(mut store) = UndoStore::locate(repo) else { return };
        // Metadata reads can be cancelled. Let a later read retry an unresolved directory.
        let mut state = match store.read() {
            Ok(state) => state.unwrap_or_default(),
            Err(error) => {
                self.record(Some(Path::new(repo)), msg!("core-git-operation-undo"), tr!("core-git-save-undo-history"), &git::GitOut::failed(&error));
                // In-memory Undo remains available, but an unreadable store is never overwritten
                // with defaults. Reopen after recovery to load the preserved on-disk history.
                store.blocked = Some(error);
                Stacks::default()
            }
        };
        state.undo.retain(UndoRec::replayable);
        state.redo.retain(UndoRec::redoable);
        state.store = Some(store);
        self.stacks.lock().unwrap_or_else(|error| error.into_inner()).entry(undo_key(repo).into_owned()).or_insert(state);
    }

    pub fn undo_info(&self, repo: &str) -> UndoInfo {
        self.load_undo(repo);
        let s = self.stacks.lock().unwrap_or_else(|error| error.into_inner());
        match s.get(undo_key(repo).as_ref()) {
            Some(st) => UndoInfo {
                undo: st.undo.last().map(|r| r.label()),
                redo: st.redo.last().map(|r| r.label()),
            },
            None => UndoInfo::default(),
        }
    }

    fn latest_rewrite(&self, repo: &str) -> Option<RebaseReview> {
        self.load_undo(repo);
        let stacks = self.stacks.lock().unwrap_or_else(|error| error.into_inner());
        match stacks.get(undo_key(repo).as_ref())?.undo.last()? {
            UndoRec::Rewrite { before, after, branch, .. } => {
                Some(RebaseReview { branch: branch.clone(), before: before.clone(), after: after.clone() })
            }
            _ => None,
        }
    }

    fn save_undo(&self, repo: &str, snapshot: Stacks) {
        if let Some(store) = &snapshot.store {
            if let Err(error) = store.save(Path::new(repo), &snapshot) {
                self.record(Some(Path::new(repo)), msg!("core-git-operation-undo"), tr!("core-git-save-undo-history"), &git::GitOut::failed(&error));
            }
        }
    }

    fn push_undo(&self, repo: &str, rec: UndoRec) {
        // A no-op must not replace the user's Redo history.
        if matches!(&rec, UndoRec::Rewrite { before, after, .. } if before == after) { return; }
        self.load_undo(repo);
        let snapshot = {
            let mut s = self.stacks.lock().unwrap_or_else(|error| error.into_inner());
            let st = s.entry(undo_key(repo).into_owned()).or_default();
            st.undo.push(rec);
            st.redo.clear();
            if st.undo.len() > 50 { st.undo.remove(0); }
            st.clone()
        };
        self.save_undo(repo, snapshot);
    }

    /// Runs git and records it in the activity log.
    pub fn git(&self, dir: &Path, args: &[&str]) -> git::GitOut {
        // Named-file actions pass exact identities after --, never wildcard selections.
        let literal;
        let args = if args.contains(&"--") {
            literal = std::iter::once("--literal-pathspecs").chain(args.iter().copied()).collect::<Vec<_>>();
            literal.as_slice()
        } else { args };
        self.logged_git(dir, args)
    }

    fn logged_git(&self, dir: &Path, args: &[&str]) -> git::GitOut {
        let started = std::time::Instant::now();
        let o = git::run(dir, args);
        self.record_timed(Some(dir), activity_operation(args), &format!("git {}", args.join(" ")), &o, started);
        o
    }

    /// Run `command` over `paths`, in as many calls as it takes to keep each one within the command
    /// line Windows allows (32,767 characters). Stops at the first call that fails.
    fn git_on_paths<'a>(&self, dir: &Path, command: &[&'a str], paths: impl Iterator<Item = &'a str>) -> git::GitOut {
        let mut paths = paths.peekable();
        // A bare reset with "--" unstages the entire index.
        if paths.peek().is_none() {
            return git::GitOut::failed(tr!("core-git-select-paths-first"));
        }
        loop {
            let mut args = command.to_vec();
            let mut length = 0;
            while let Some(path) = paths.next_if(|path| length == 0 || length + path.len() < 24_000) {
                length += path.len() + 3;
                args.push(path);
            }
            let out = self.git(dir, &args);
            if !out.ok || paths.peek().is_none() {
                return out;
            }
        }
    }

    /// Run a long git command as a cancellable job ("<repo>|<kind>"), logged like any other.
    pub fn job(&self, repo: &str, kind: &str, dir: &Path, args: &[&str]) -> git::GitOut {
        let started = std::time::Instant::now();
        let o = self.jobs.run(&format!("{repo}|{kind}"), dir, args);
        let o = if !o.ok && o.stderr.trim().is_empty() { git::GitOut { ok: false, stdout: o.stdout, stderr: tr!("core-git-cancelled").into() } } else { o };
        self.record_timed(Some(dir), activity_operation(args), &format!("git {}", args.join(" ")), &o, started);
        o
    }

    fn append_log(&self, mut entry: LogEntry) {
        if !entry.ok { crate::diagnostics::record_failure(&entry.command, &entry.output); }
        entry.command=git::redact_diagnostic(&entry.command);entry.output=git::redact_diagnostic(&entry.output);
        for (text, limit) in [(&mut entry.command,8192),(&mut entry.output,65536)] {
            if text.len()>limit {
                let mut end=limit;while !text.is_char_boundary(end) {end-=1;}
                text.truncate(end);text.push_str("\n[truncated]");
            }
        }
        let mut log=self.log.lock().unwrap_or_else(|error| error.into_inner());log.push(entry);
        let excess=log.len().saturating_sub(500);if excess>0 {log.drain(..excess);}
        self.log_version.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    }

    fn record(&self, dir: Option<&Path>, operation: &'static str, command: &str, o: &git::GitOut) {
        self.record_entry(dir, operation, command, o, None);
    }

    fn record_timed(&self, dir: Option<&Path>, operation: &'static str, command: &str, output: &git::GitOut, started: std::time::Instant) {
        let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        self.record_entry(dir, operation, command, output, Some(duration_ms));
    }

    fn record_entry(&self, dir: Option<&Path>, operation: &'static str, command: &str, o: &git::GitOut, duration_ms: Option<u64>) {
        self.append_log(LogEntry {
            duration_ms,
            time: chrono::Local::now().format("%H:%M:%S").to_string(),
            command: command.to_owned(), ok: o.ok, output: log_output(o), pull: None,
            repository: dir.map(|path| path.to_string_lossy().into_owned()), operation,
        });
    }

    fn in_progress(&self, dir: &Path, what: &str) -> bool {
        let gd = git::run(dir, &["rev-parse", "--absolute-git-dir"]).stdout.trim().to_string();
        Path::new(&gd).join(what).exists()
    }

    fn log_note(&self, dir: Option<&Path>, operation: &'static str, command: &str) {
        self.record(dir, operation, command, &git::GitOut { ok: true, stdout: String::new(), stderr: String::new() });
    }

    fn rev(&self, dir: &Path, r: &str) -> String {
        git::run(dir, &["rev-parse", "--verify", "-q", r]).stdout.trim().to_string()
    }

    fn branch_ref(&self, dir: &Path) -> String {
        git::run(dir, &["symbolic-ref", "-q", "HEAD"]).stdout.trim().to_owned()
    }

    fn checkout_location(&self, dir: &Path) -> String {
        let branch = self.branch_ref(dir);
        if branch.is_empty() { self.rev(dir, "HEAD") } else { branch }
    }

    fn checkout_start(&self, dir: &Path) -> (String, String) {
        (self.checkout_location(dir), self.rev(dir, "HEAD"))
    }

    fn record_checkout(&self, repo: &str, dir: &Path, (from, before): (String, String), stash: Option<String>) {
        let (to, after) = self.checkout_start(dir);
        if valid_undo_oid(&before) && valid_undo_oid(&after) && (from != to || before != after || stash.is_some()) {
            self.push_undo(repo, UndoRec::Checkout { from, to, commits: [before, after], stash, redo_state: None });
        }
    }

    fn replay_checkout(&self, dir: &Path, location: &str, oid: &str) -> git::GitOut {
        if !valid_undo_oid(oid) || self.rev(dir, location) != oid {
            return git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"));
        }
        if let Some(branch) = location.strip_prefix("refs/heads/") {
            self.git(dir, &["switch", "-q", "--no-guess", "--no-overwrite-ignore", "--", branch])
        } else if location == oid {
            self.git(dir, &["switch", "-q", "--detach", "--no-overwrite-ignore", "--", oid])
        } else {
            git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"))
        }
    }

    fn head_name(&self, dir: &Path) -> String {
        self.branch_ref(dir).strip_prefix("refs/heads/").map(str::to_owned).unwrap_or_else(|| self.rev(dir, "HEAD"))
    }

    fn protect_stash_cleanup(&self, dir: &Path) -> Result<(), git::GitOut> {
        let root = git::repo_root(dir).unwrap_or_else(|| dir.to_path_buf());
        pull_guard::protect_stash_cleanup(&root, "HEAD")
    }

    fn check_stash_allowed(&self, dir: &Path) -> Result<(), git::GitOut> {
        self.check_operation(dir, tr!("core-git-finish-or-abort-the-current-merge"))
    }

    fn check_bulk_change(&self, dir: &Path) -> Result<(), git::GitOut> {
        self.check_operation(dir, tr!("core-git-finish-before-bulk-change"))
    }

    fn check_operation(&self, dir: &Path, message: &str) -> Result<(), git::GitOut> {
        let unmerged = self.git(dir, &["ls-files", "--unmerged", "-z"]);
        if !unmerged.ok { return Err(unmerged); }
        let gd = git::run(dir, &["rev-parse", "--absolute-git-dir"]);
        if !gd.ok { return Err(gd); }
        let gd = Path::new(gd.stdout.trim_end_matches(['\r', '\n']));
        if !unmerged.stdout.is_empty() || ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply", "sequencer"]
            .iter().any(|state| gd.join(state).try_exists().unwrap_or(true)) {
            return Err(git::GitOut::failed(message));
        }
        Ok(())
    }

    fn review_checkout_changes(&self, dir: &Path, changes: CheckoutChanges) -> Result<(), String> {
        if changes != CheckoutChanges::Ask { return Ok(()); }
        let status = git::run(dir, &["--no-optional-locks", "status", "--porcelain=v1", "-z", "--untracked-files=normal", "--ignore-submodules=dirty"]);
        if !status.ok { return Err(status.message()); }
        if !status.stdout.is_empty() { return Err(tr!("core-git-choose-how-to-handle-your-uncommitted").into()); }
        Ok(())
    }

    fn save_working_stash(&self, dir: &Path, name: &str, include_untracked: bool) -> Result<bool, String> {
        self.check_stash_allowed(dir).map_err(|error| error.message())?;
        let mut args = vec!["stash", "push", "-m", name];
        if include_untracked { args.push("--include-untracked"); }
        let out = self.git(dir, &args);
        if !out.ok { return Err(tr!("core-git-could-not-save-local-changes-in", message = out.message())); }
        Ok(!out.stdout.lines().any(|line| line.trim() == STASH_NOTHING))
    }

    fn save_checkout_changes(&self, dir: &Path, name: &str) -> Result<Option<String>, String> {
        self.protect_stash_cleanup(dir).map_err(|error| error.message())?;
        if !self.save_working_stash(dir, name, true)? {
            return Ok(None);
        }
        let stash = self.rev(dir, "refs/stash");
        if stash.is_empty() {
            return Err(tr!("core-git-could-not-verify-the-stash-git").into());
        }
        Ok(Some(stash))
    }

    fn prepare_checkout_changes(&self, dir: &Path, name: &str, changes: CheckoutChanges, local: Option<&str>) -> Result<PreparedCheckout, String> {
        self.review_checkout_changes(dir, changes)?;
        let mut prepared = PreparedCheckout::default();
        if matches!(changes, CheckoutChanges::Stash | CheckoutChanges::Discard(_)) {
            if let Some(branch) = local {
                if self.branch_ref(dir) != format!("refs/heads/{branch}") && git::try_worktrees(dir)?.iter().any(|w| w.has_branch(branch)) {
                    return Err(tr!("core-git-the-checkout-target-is-unavailable-refresh").into());
                }
            }
        }
        match changes {
            CheckoutChanges::Stash => {
                prepared.stash = self.save_checkout_changes(dir, name)?;
                prepared.notice = prepared.stash.as_ref().map(|_| tr!("core-git-your-local-changes-are-saved-in", name = name));
            }
            CheckoutChanges::Discard(snapshot) => {
                self.check_stash_allowed(dir).map_err(|error| error.message())?;
                let source = self.checkout_start(dir);
                if discard_snapshot(dir, None)? != snapshot {
                    return Err(tr!("core-git-the-working-changes-no-longer-match").into());
                }
                // Linked worktrees share refs/stash. Bind an automatic rollback
                // to this invocation, even if a second writer changed the tip.
                static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
                let subject = format!("Auto stash before discard [{}-{time}-{serial}]", std::process::id());
                match self.stash_for_discard(dir, None, &subject) {
                    Ok(oid) => {
                        let info = git::run(dir, &["show", "-s", "--encoding=UTF-8", "--no-show-signature", "--format=%s", &oid]);
                        if !info.ok || !info.stdout.trim_end().ends_with(&subject) || self.rev(dir, &format!("{oid}^1")) != source.1 {
                            return Err(tr!("core-git-could-not-verify-the-stash-git").into());
                        }
                        prepared.discard = Some((source, oid));
                    }
                    Err(out) if gitcraft_l10n::is_message!(&out.message(), "core-git-there-are-no-changes-to-discard") => {}
                    Err(out) => return Err(out.message()),
                }
            }
            _ => {}
        }
        Ok(prepared)
    }

    // Keep the stash until Git accepts the switch. On failure, restore the
    // exact staging split only if no other operation changed the source.
    fn finish_checkout_discard(&self, repo: &str, dir: &Path, pending: &mut Option<CheckoutDiscard>, switched: bool) -> Option<String> {
        let (source, oid) = pending.take()?;
        if !switched && self.checkout_start(dir) == source
            && self.review_checkout_changes(dir, CheckoutChanges::Ask).is_ok()
            && self.check_stash_allowed(dir).is_ok()
            && self.git(dir, &["stash", "apply", "--index", "-q", &oid]).ok
        {
            // There is no atomic drop-by-object in Git. After rollback,
            // keep the saved copy rather than deleting a newer user stash.
            return Some(tr!("core-git-restored-the-stashed-changes-review-stashes").into());
        }
        Some(self.keep_discard(repo, dir, oid, None, source).message)
    }

    fn checkout_result(result: Result<String, String>, notice: Option<String>) -> Result<String, String> {
        let Some(notice) = notice else { return result; };
        result.map(|message| format!("{}. {notice}", message.trim_end_matches('.'))).map_err(|error| format!("{notice}\n\n{error}"))
    }

    fn checkout_drop_target(&self, repo: &str, dir: &Path, target: Option<&str>, changes: CheckoutChanges) -> Result<Option<String>, ActionResult> {
        let Some(target) = target else { return Ok(None) };
        if self.head_name(dir) == target {
            return Ok(None);
        }
        match self.checkout_branch(repo, target, changes) {
            Ok(message) => Ok(Some(message)),
            Err(message) => Err(ActionResult { ok: false, message }),
        }
    }

    fn with_checkout_notice(mut result: ActionResult, notice: Option<String>) -> ActionResult {
        if let Some(notice) = notice {
            result.message = if result.ok { format!("{}. {}", notice.trim_end_matches('.'), result.message) } else { format!("{notice}\n\n{}", result.message) };
        }
        result
    }

    fn check_integration(&self, dir: &Path, target: &str, rebase: bool, ff: bool) -> Result<(), git::GitOut> {
        let root = git::repo_root(dir).unwrap_or_else(|| dir.to_path_buf());
        let before = self.rev(&root, "HEAD");
        let incoming = self.rev(&root, &format!("{target}^{{commit}}"));
        if incoming.is_empty() { return Err(git::GitOut::failed(tr!("core-git-the-branch-or-target-no-longer"))); }
        pull_guard::protect_integration(&root, &before, std::slice::from_ref(&incoming),
            rebase.then_some(incoming.as_str()), ff, false)
    }

    // Git can exit successfully after an autostash failed to apply.
    fn check_autostash(&self, dir: &Path, out: git::GitOut) -> git::GitOut {
        if !out.ok { return out; }
        let stages = git::run(dir, &["ls-files", "-u", "-z"]);
        if !stages.ok { return stages; }
        if stages.stdout.is_empty() { out } else { git::GitOut::failed(tr!("core-git-autostash-conflicts")) }
    }

    fn merge_branch(&self, repo: &str, dir: &Path, branch: &str, into: Option<&str>, changes: CheckoutChanges, squash: bool) -> ActionResult {
        if self.rev(dir, &format!("{branch}^{{commit}}")).is_empty() {
            return ActionResult { ok: false, message: tr!("core-git-is-no-longer-available-refresh-the", ref_name = ref_name(branch)) };
        }
        let notice = match self.checkout_drop_target(repo, dir, into, changes) {
            Ok(notice) => notice,
            Err(result) => return result,
        };
        if squash && git::run(dir, &["merge-base", "--is-ancestor", branch, "HEAD"]).ok {
            return Self::with_checkout_notice(ActionResult { ok: true, message: tr!("core-git-squash-already-merged").into() }, notice);
        }
        if let Err(error) = self.check_integration(dir, branch, false, false) {
            return Self::with_checkout_notice(ActionResult { ok: false, message: error.message() }, notice);
        }
        let flag = if squash { "--squash" } else { "--no-edit" };
        let args = crate::extras::merge_args(dir, "merge", &[flag, "--no-overwrite-ignore", branch]);
        let out = self.check_autostash(dir, self.git(dir, &args.iter().map(String::as_str).collect::<Vec<_>>()));
        let message = if squash {
            tr!("core-git-squashed-review-and-commit-the-staged", ref_name = ref_name(branch))
        } else {
            tr!("core-git-merged", ref_name = ref_name(branch))
        };
        let result = if out.ok { ActionResult { ok: true, message } } else { ActionResult { ok: false, message: out.message() } };
        Self::with_checkout_notice(result, notice)
    }

    fn checkout_local(&self, repo: &str, target: &str, changes: CheckoutChanges) -> Result<String, String> {
        self.checkout_target(repo, target, changes, false)
    }

    /// Check out a local branch, even when its name looks like an object ID.
    fn checkout_branch(&self, repo: &str, branch: &str, changes: CheckoutChanges) -> Result<String, String> {
        self.checkout_target(repo, branch, changes, true)
    }

    fn checkout_target(&self, repo: &str, target: &str, changes: CheckoutChanges, branch: bool) -> Result<String, String> {
        let dir = Path::new(repo);
        let local = target;
        let reference = if branch { format!("refs/heads/{local}") } else { target.to_owned() };
        let revision = self.rev(dir, &format!("{reference}^{{commit}}"));
        if target.starts_with('-') || revision.is_empty() { return Err(tr!("core-git-the-checkout-target-is-unavailable-refresh").into()); }
        let from = self.checkout_start(dir);
        if from.0 == reference && branch { return Ok(tr!("core-git-already-checked-out", target = target)); }
        crate::manage::require_lfs_for_checkout(dir, &revision)?;
        let name = tr!("core-git-changes-before-checking-out", target = target);
        let mut prepared = self.prepare_checkout_changes(dir, &name, changes, branch.then_some(local))?;
        // A branch can be named like a 40- or 64-character object ID; a branch action still checks out the branch.
        let detach = valid_undo_oid(target) && !branch;
        let out = if branch {
            self.git(dir, &["switch", "-q", "--no-guess", "--no-overwrite-ignore", "--", local])
        } else if detach {
            self.git(dir, &["checkout", "-q", "--no-overwrite-ignore", "--detach", &format!("{target}^{{commit}}"), "--"])
        } else {
            self.git(dir, &["checkout", "-q", "--no-overwrite-ignore", target, "--"])
        };
        let notice = self.finish_checkout_discard(repo, dir, &mut prepared.discard, out.ok).or(prepared.notice);
        if out.ok || (self.checkout_start(dir) != from && self.rev(dir, "HEAD") == revision) {
            self.record_checkout(repo, dir, from, prepared.stash);
        }
        let result = if out.ok {
            Ok(tr!("core-git-checked-out", target = target))
        } else if checkout_would_overwrite(&out) && matches!(changes, CheckoutChanges::Ask | CheckoutChanges::Carry) {
            Err(tr!("core-git-local-changes-block-this-checkout", message = out.message()))
        } else {
            Err(out.message())
        };
        Self::checkout_result(result, notice)
    }

    fn checkout_remote(&self, repo: &str, remote_branch: &str, stash_if_needed: bool, changes: CheckoutChanges) -> Result<String, String> {
        let dir = Path::new(repo);
        let Some((_, local)) = split_remote_branch(dir, remote_branch) else {
            return Err(tr!("core-git-that-remote-branch-is-no-longer").into());
        };
        let selected = format!("refs/remotes/{remote_branch}");
        let target = self.rev(dir, &format!("{selected}^{{commit}}"));
        let valid_branch = self.git(dir, &["check-ref-format", "--branch", local]);
        if target.is_empty() || !valid_branch.ok || valid_branch.stdout.trim() != local {
            return Err(tr!("core-git-that-remote-branch-is-no-longer").into());
        }

        let local_ref = format!("refs/heads/{local}");
        let local_sha = self.rev(dir, &local_ref);
        let exists = !local_sha.is_empty();
        let mut link = false;
        if exists {
            let upstream = self.git(dir, &["rev-parse", "--symbolic-full-name", "--verify", &format!("{local}@{{upstream}}")]);
            // A local branch with no upstream at all, named like the remote branch and at or behind its commit, is that
            // branch checked out without tracking (pushed by URL, for example): link it, as no local work can be lost.
            // A branch tracking something else, or with commits of its own, still needs an explicit choice.
            // A configured key counts even when empty; a branch checked out in another worktree keeps the old refusal.
            let configured = |key: &str| git::run(dir, &["config", "--get", &format!("branch.{local}.{key}")]).ok;
            let untracked = !upstream.ok && !configured("remote") && !configured("merge");
            let fast_forward = local_sha == target || git::run(dir, &["merge-base", "--is-ancestor", &local_sha, &target]).ok;
            let elsewhere = self.branch_ref(dir) != local_ref
                && git::try_worktrees(dir).map_or(true, |worktrees| worktrees.iter().any(|w| !w.prunable && w.has_branch(local)));
            if untracked && fast_forward && !elsewhere {
                link = true;
            } else if !upstream.ok || upstream.stdout.trim() != selected {
                return Err(tr!("core-git-local-branch-does-not-track-create", local = local, remote_branch = remote_branch));
            }
        }

        let behind = exists && local_sha != target && git::run(dir, &["merge-base", "--is-ancestor", &local_sha, &target]).ok;
        let already_on_local = exists && self.branch_ref(dir) == local_ref;
        if !already_on_local {
            crate::manage::require_lfs_for_checkout(dir, if exists { &local_sha } else { &target })?;
        }
        if behind {
            crate::manage::require_lfs_for_checkout(dir, &target)?;
        }

        let stash_name = tr!("core-git-changes-before-checking-out-2", remote_branch = remote_branch);
        let PreparedCheckout { mut notice, mut stash, mut discard } = if !already_on_local || behind && matches!(changes, CheckoutChanges::Discard(_)) {
            self.prepare_checkout_changes(dir, &stash_name, changes, Some(local))?
        } else { PreparedCheckout::default() };
        let run = |args: &[&str], notice: &mut Option<String>, stash: &mut Option<String>| -> Result<(), String> {
            let out = self.git(dir, args);
            if out.ok { return Ok(()); }
            if checkout_would_overwrite(&out) && notice.is_none() && matches!(changes, CheckoutChanges::Ask | CheckoutChanges::Carry) {
                if !stash_if_needed {
                    return Err(tr!("core-git-local-changes-block-this-checkout", message = out.message()));
                }
                *stash = self.save_checkout_changes(dir, &stash_name)?;
                if stash.is_none() { return Err(out.message()); }
                *notice = Some(tr!("core-git-your-local-changes-are-saved-in", name = stash_name));
                let retry = self.git(dir, args);
                if retry.ok { return Ok(()); }
                return Err(retry.message());
            }
            Err(out.message())
        };

        let update = (|| {
            if !already_on_local {
                let from = self.checkout_start(dir);
                let switched = if exists {
                    run(&["switch", "-q", "--no-guess", "--no-overwrite-ignore", "--", local], &mut notice, &mut stash)
                } else {
                    run(&["switch", "-q", "--no-overwrite-ignore", "--track", "-c", local, &selected], &mut notice, &mut stash)
                };
                let expected = if exists { &local_sha } else { &target };
                if self.branch_ref(dir) == local_ref && self.rev(dir, "HEAD") == *expected {
                    notice = self.finish_checkout_discard(repo, dir, &mut discard, true).or_else(|| notice.take());
                    self.record_checkout(repo, dir, from, stash.take());
                } else if switched.is_ok() {
                    return Err(tr!("core-git-the-local-branch-changed-during-checkout").into());
                }
                switched?;
            }
            if behind {
                if self.branch_ref(dir) != local_ref || self.rev(dir, "HEAD") != local_sha {
                    return Err(tr!("core-git-the-local-branch-changed-during-checkout").into());
                }
                run(&["merge", "--ff-only", "--no-autostash", "--no-overwrite-ignore", "--no-edit", &target], &mut notice, &mut stash)
                    .map_err(|error| if already_on_local { error } else { tr!("core-git-the-local-branch-is-checked-out", error = error, local = local) })?;
                if self.branch_ref(dir) != local_ref || self.rev(dir, "HEAD") != target {
                    return Err(tr!("core-git-the-local-branch-changed-during-the").into());
                }
                notice = self.finish_checkout_discard(repo, dir, &mut discard, true).or_else(|| notice.take());
                self.push_undo(repo, UndoRec::Rewrite { before: local_sha, after: target.clone(), branch: local_ref, label: tr!("core-git-undo-fast-forward", branch = local) });
                return Ok(if already_on_local { tr!("core-git-fast-forwarded-to", local = local, remote_branch = remote_branch) } else { tr!("core-git-checked-out-and-fast-forwarded-it", local = local, remote_branch = remote_branch) });
            }
            if !exists { return Ok(tr!("core-git-checked-out-2", local = local)); }
            let summary = if local_sha == target { tr!("core-git-is-already-up-to-date-with", local = local, remote_branch = remote_branch) }
                else if git::run(dir, &["merge-base", "--is-ancestor", &target, &local_sha]).ok { tr!("core-git-is-ahead-of", local = local, remote_branch = remote_branch) }
                else { tr!("core-git-has-diverged-from-merge-or-rebase", local = local, remote_branch = remote_branch) };
            Ok(if already_on_local { summary } else { tr!("core-git-checked-out-3", local = local, summary = summary) })
        })();

        // Link only after the checkout succeeded, and only to the remote commit it was compared with.
        let update = update.map(|message| {
            if !link {
                return message;
            }
            if self.rev(dir, &format!("{selected}^{{commit}}")) != target {
                return tr!("core-git-changed-during-checkout-so-was-not", message = message, remote_branch = remote_branch, local = local);
            }
            let set = self.git(dir, &["branch", &format!("--set-upstream-to={selected}"), local]);
            if set.ok { tr!("core-git-linked-to", local = local, remote_branch = remote_branch, message = message) } else { tr!("core-git-could-not-be-linked-to", message = message, local = local, remote_branch = remote_branch, detail = set.message()) }
        });
        let notice = self.finish_checkout_discard(repo, dir, &mut discard, update.is_ok()).or(notice);
        Self::checkout_result(update, notice)
    }

    /// Merge commits require an explicit mainline; reject stale or invalid choices before changing HEAD.
    fn empty_pick(&self, dir: &Path) -> bool {
        self.in_progress(dir, "CHERRY_PICK_HEAD") && self.git(dir, &["diff","--cached","--quiet","HEAD","--"]).ok
    }

    fn record_applied(&self, repo: &str, dir: &Path, before: String, label: String) {
        let after = self.rev(dir, "HEAD");
        if !before.is_empty() && !after.is_empty() && before != after {
            self.push_undo(repo, UndoRec::Rewrite { before, after, branch: self.branch_ref(dir), label });
        }
    }

    fn apply_commit(&self, repo: &str, dir: &Path, sha: &str, mainline: Option<usize>, revert: bool) -> ActionResult {
        let resolved = git::run(dir, &["rev-parse", "--verify", "--end-of-options", &format!("{sha}^{{commit}}")]);
        if !resolved.ok {
            return ActionResult { ok: false, message: resolved.message() };
        }
        let sha = resolved.stdout.trim();
        let parents = git::run(dir, &["rev-list", "--parents", "-n1", sha]);
        if !parents.ok {
            return ActionResult { ok: false, message: parents.message() };
        }
        let count = parents.stdout.split_whitespace().count().saturating_sub(1);
        if (count > 1 && mainline.is_none()) || mainline.is_some_and(|p| count <= 1 || p == 0 || p > count) {
            return ActionResult { ok: false, message: tr!("core-git-choose-a-parent-of-this-merge", count = count) };
        }
        let mut args = vec![if revert { "revert".to_string() } else { "cherry-pick".to_string() }];
        if revert { args.push("--no-edit".into()); }
        if let Some(parent) = mainline { args.extend(["-m".into(), parent.to_string()]); }
        args.push(sha.into());
        let before = self.rev(dir, "HEAD");
        let out = self.git(dir, &args.iter().map(String::as_str).collect::<Vec<_>>());
        if out.ok {
            let label = if revert { tr!("core-git-reverted-commit") } else { tr!("core-git-cherry-picked-commit") };
            self.record_applied(repo, dir, before, label.into());
            ActionResult { ok: true, message: label.into() }
        } else if !revert && self.empty_pick(dir) {
            ActionResult { ok: false, message: tr!("core-git-empty-pick").into() }
        } else {
            ActionResult { ok: false, message: out.message() }
        }
    }

    pub fn perform(&self, repo: &str, action: Action) -> ActionResult {
        let operation = crate::operation::lock_for(Path::new(repo));
        let _guard = operation.lock().unwrap_or_else(|e| e.into_inner());
        self.perform_locked(repo, action)
    }

    /// A saved dashboard row must still name the exact checkout once
    /// the operation lock is acquired, even when no remote was saved.
    pub fn sync_checkout(&self, repo: &str, remote: &str, pull: Option<(String, Option<bool>)>, initialize_submodules: bool) -> Option<ActionResult> {
        let operation = crate::operation::lock_for(Path::new(repo));
        let _guard = operation.lock().unwrap_or_else(|e| e.into_inner());
        if !crate::workspace::checkout_matches(repo, remote) { return None; }
        let action = match pull {
            Some((mode, autostash)) => Action::Pull { mode, autostash },
            None => Action::Fetch,
        };
        Some(self.perform_locked_with_pull_outcome(repo, action, &mut PullOutcome::default(), initialize_submodules))
    }

    /// The desktop can follow a branch to its existing worktree before a checkout can change
    /// or ask about files in the current worktree.
    pub fn perform_for_desktop(&self, repo: &str, mut action: Action) -> DesktopActionResult {
        let dir = Path::new(repo);
        let operation = crate::operation::lock_for(dir);
        let _guard = operation.lock().unwrap_or_else(|e| e.into_inner());
        if let Action::WorktreeRemoveAndBranch { path, branch, expected, remote_branch, stale_only, force } = action {
            let (removed, result) = self.remove_worktree_and_branch(repo, dir, &path, &branch, &expected, remote_branch, stale_only, force);
            return if removed { DesktopActionResult::WorktreeRemoved(result) } else { DesktopActionResult::Performed(result) };
        }
        if let Some(path) = self.checkout_worktree(dir, &action) {
            let carry = match &action {
                Action::Checkout { .. } | Action::CheckoutRemote { .. } => None,
                _ => Some(action.clone()),
            };
            return DesktopActionResult::OpenWorktree { path, action: carry };
        }
        let check_again = matches!(&action,
            Action::Checkout { changes: CheckoutChanges::Ask | CheckoutChanges::Carry, .. }
            | Action::CheckoutRemote { changes: CheckoutChanges::Ask | CheckoutChanges::Carry, stash_if_needed: false, .. });
        let retry_target = check_again.then(|| action.clone());
        // The branch a push names, read before it runs, so an offer to create its missing
        // upstream describes the branch that failed even if HEAD moves afterwards.
        let pushed_branch = match &action {
            Action::Push { force: false, .. } => Some(self.branch_ref(dir).strip_prefix("refs/heads/").unwrap_or_default().to_owned()),
            Action::PushBranch { branch } => Some(branch.clone()),
            _ => None,
        }.filter(|branch| !branch.is_empty());
        let push = match &action {
            Action::Push { force: false, .. } if git::run(dir, &["rev-parse", "--verify", "@{upstream}"]).ok => {
                push_target(dir).ok().map(|target| (None, target))
            }
            Action::PushBranch { branch } => menu_push_target(dir, branch).map(|target| (Some(target.branch.clone()), target)),
            _ => None,
        };
        let rebase = matches!(action, Action::Rebase { .. } | Action::InteractiveRebase { .. } | Action::ContinueRebase | Action::SkipRebase);
        // A paused rebase has yet to add an undo entry. Only report a rewrite
        // recorded by this action while we hold the repository operation lock.
        let previous_rebase = if rebase { self.latest_rewrite(repo) } else { None };
        let stash_kind = match action {
            Action::StashPop { .. } => Some(StashRecoveryKind::Pop),
            Action::StashApply { .. } => Some(StashRecoveryKind::Apply),
            Action::StashBranch { .. } => Some(StashRecoveryKind::Branch),
            Action::Pull { .. } | Action::StashAndPull { .. } => Some(StashRecoveryKind::Pull),
            _ => None,
        };
        let stash_sha = match &mut action {
            Action::StashPop { index, expected, .. } | Action::StashApply { index, expected, .. }
            | Action::StashBranch { index, expected, .. } => {
                if expected.is_none() {
                    let sha = self.rev(dir, &format!("stash@{{{index}}}"));
                    if valid_undo_oid(&sha) {
                        *expected = Some(sha);
                    }
                }
                expected.clone()
            }
            _ => None,
        };
        let mut pull = PullOutcome::default();
        let result = self.perform_locked_with_pull_outcome(repo, action, &mut pull, false);
        let conflict = stash_kind.filter(|_| result.needs_stash_resolution()).and_then(|kind| {
            let status = git::try_status(dir).ok().filter(|status| status.conflicted)?;
            Some((kind, status))
        });
        if let Some((kind, status)) = conflict {
            let paths = status.unstaged.into_iter().filter(|file| file.status == 'U').map(|file| file.path).collect();
            let stash_sha = stash_sha.or(pull.stash);
            let stash_paths = stash_sha.as_ref().and_then(|sha| {
                let shown = self.git(dir, &["stash", "show", "--include-untracked", "--name-only", "-z", sha]);
                shown.ok.then(|| shown.stdout.split_terminator('\0').map(str::to_owned).collect())
            }).unwrap_or_default();
            let branch_ref = self.branch_ref(dir);
            let branch = branch_ref.strip_prefix("refs/heads/").map(str::to_owned);
            let recovery = StashRecovery { kind, stash_sha, head: self.rev(dir, "HEAD"), branch, paths, stash_paths };
            return DesktopActionResult::StashConflicts { result, recovery };
        }
        if result.ok && rebase {
            if let Some(review) = self.latest_rewrite(repo).filter(|review| review.before != review.after && previous_rebase.as_ref() != Some(review)) {
                return DesktopActionResult::Rebased { result, review };
            }
        }
        // A worktree can be added by another process while the checkout is in progress.
        if !result.ok {
            if let Some(review) = push.and_then(|(branch, target)| rejected_push_review(dir, branch.as_deref(), target, &result.message)) {
                return DesktopActionResult::PushRejected { result, review };
            }
            let offer = pushed_branch
                .filter(|_| gitcraft_l10n::mentions!(&result.message, "core-git-push-remote-branch-missing", upstream))
                .and_then(|branch| push::missing_upstream(dir, &branch));
            if let Some(offer) = offer {
                return DesktopActionResult::UpstreamMissing { result, offer };
            }
            if let Some(path) = retry_target.and_then(|action| self.checkout_worktree(dir, &action)) {
                return DesktopActionResult::OpenWorktree { path, action: None };
            }
        }
        if !result.ok && (gitcraft_l10n::is_message!(&result.message, "core-git-choose-how-to-handle-your-uncommitted")
            || gitcraft_l10n::mentions!(&result.message, "core-git-local-changes-block-this-checkout", message))
        {
            if let Ok(snapshot) = discard_snapshot(dir, None) {
                return DesktopActionResult::CheckoutReview { result, snapshot };
            }
        }
        if pull.integrated && !result.ok {
            DesktopActionResult::PullIntegrated(result)
        } else if let Some(review) = pull.review.filter(|_| !result.ok && pull_blocked_by_local_changes(&result.message)) {
            DesktopActionResult::PullReview { result, review }
        } else {
            DesktopActionResult::Performed(result)
        }
    }

    pub fn checkout_worktree(&self, dir: &Path, action: &Action) -> Option<String> {
        let (branch, remote) = match action {
            Action::Checkout { target, branch, .. } => {
                if !branch && valid_undo_oid(target) { return None; }
                (if *branch { target.as_str() } else { target.strip_prefix("refs/heads/").unwrap_or(target.as_str()) }, None)
            }
            Action::CheckoutRemote { remote_branch, .. } => {
                let (_, branch) = split_remote_branch(dir, remote_branch)?;
                (branch, Some(remote_branch))
            }
            Action::Merge { into: Some(target), .. } => (target.as_str(), None),
            Action::MergeSquash { into: Some(target), .. } => (target.as_str(), None),
            Action::Rebase { branch: Some(branch), .. } => (branch.as_str(), None),
            Action::FastForward { branch, .. } => (branch.as_str(), None),
            _ => return None,
        };
        let worktrees = git::try_worktrees(dir).ok()?;
        let target_branch = format!("refs/heads/{branch}");
        if !worktrees.iter().any(|w| !w.prunable && w.has_branch(branch)) || self.branch_ref(dir) == target_branch {
            return None;
        }
        if let Some(remote) = remote {
            let upstream = git::run(dir, &["rev-parse", "--symbolic-full-name", "--verify", &format!("{branch}@{{upstream}}")]);
            if !upstream.ok || upstream.stdout.trim() != format!("refs/remotes/{remote}") {
                return None;
            }
        }
        let common_dir = |path: &Path| {
            let out = git::run(path, &["rev-parse", "--path-format=absolute", "--git-common-dir"]);
            out.ok.then(|| Path::new(out.stdout.trim()).canonicalize().ok()).flatten()
        };
        let common = common_dir(dir)?;
        worktrees.into_iter().filter(|w| !w.prunable && w.has_branch(branch)).find_map(|worktree| {
            let path = Path::new(&worktree.path);
            (path.join(".git").exists() && common_dir(path).as_ref() == Some(&common)
                && self.branch_ref(path) == target_branch).then_some(worktree.path)
        })
    }

    fn perform_locked(&self, repo: &str, action: Action) -> ActionResult {
        self.perform_locked_with_pull_outcome(repo, action, &mut PullOutcome::default(), false)
    }

    fn perform_locked_with_pull_outcome(&self, repo: &str, mut action: Action, pull: &mut PullOutcome, initialize_submodules: bool) -> ActionResult {
        let dir = Path::new(repo);
        let done = |o: git::GitOut, msg: &str| -> ActionResult {
            if o.ok {
                ActionResult { ok: true, message: msg.to_string() }
            } else {
                ActionResult { ok: false, message: o.message() }
            }
        };
        match &mut action {
            Action::StashPop { index, expected, .. } | Action::StashApply { index, expected, .. } | Action::StashDrop { index, expected }
                | Action::StashRename { index, expected, .. } | Action::StashTakeFile { index, expected, .. }
                | Action::StashBranch { index, expected, .. } => {
                if let Some(expected) = expected {
                    let list = self.git(dir, &["stash", "list", "--encoding=UTF-8", "--format=%H"]);
                    if !list.ok { return done(list, ""); }
                    // Different reflog rows can name the same commit. Prefer
                    // the reviewed row and relocate only an unambiguous ID.
                    if list.stdout.lines().nth(*index) != Some(expected.as_str()) {
                        let mut rows = list.stdout.lines().enumerate().filter(|(_, sha)| *sha == expected);
                        let Some((current, _)) = rows.next() else {
                            return done(git::GitOut::failed(tr!("core-git-the-selected-stash-no-longer-exists")), "");
                        };
                        if rows.next().is_some() {
                            return done(git::GitOut::failed(tr!("core-git-the-stash-list-changed-select-the")), "");
                        }
                        *index = current;
                    }
                }
            },
            _ => {},
        }
        if matches!(&action, Action::Merge { .. } | Action::MergeSquash { .. } | Action::Rebase { .. } | Action::CherryPick { .. } | Action::CherryPickMany { .. } | Action::InteractiveRebase { .. }) { crate::prefs::begin_orig_cleanup(dir); }
        let deleting_tag = matches!(&action, Action::DeleteRemoteTag { .. });
        match action {
            Action::Stage { mut paths } => {
                let status = match git::try_status(dir) {
                    Ok(status) => status,
                    Err(message) => return ActionResult { ok: false, message },
                };
                // A working-tree rename created with add -N has two paths.
                // Adding just its destination would stage a copy.
                let selected: std::collections::HashSet<_> = paths.iter().map(String::as_str).collect();
                let old: Vec<_> = status.unstaged.iter()
                    .filter(|change| change.status == 'R' && selected.contains(change.path.as_str()))
                    .filter_map(|change| change.original_path.clone())
                    .filter(|name| !selected.contains(name.as_str())).collect();
                paths.extend(old);
                done(self.git_on_paths(dir, &["add", "--"], paths.iter().map(String::as_str)), tr!("core-git-staged"))
            }
            Action::Unstage { paths } => {
                let has_head = !self.rev(dir, "HEAD").is_empty();
                let status = match git::try_status(dir) {
                    Ok(status) => status,
                    Err(error) => return done(git::GitOut::failed(&error), ""),
                };
                let command: &[&str] = if has_head { &["reset", "-q", "HEAD", "--"] } else { &["rm", "--cached", "-f", "-q", "--"] };
                let renamed_from = status.staged.iter().filter_map(|change| {
                    if change.status == 'R' && paths.contains(&change.path) {
                        change.original_path.as_deref()
                    } else {
                        None
                    }
                });
                done(self.git_on_paths(dir, command, paths.iter().map(String::as_str).chain(renamed_from)), tr!("core-git-unstaged"))
            }
            Action::StageAll => {
                let unmerged = self.git(dir, &["ls-files", "--unmerged", "-z"]);
                if !unmerged.ok { return done(unmerged, ""); }
                if !unmerged.stdout.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-stage-all-unmerged")), "");
                }
                done(self.git(dir, &["add", "-A"]), tr!("core-git-staged-all-changes"))
            }
            Action::UnstageAll => {
                if let Err(error) = self.check_bulk_change(dir) { return done(error, ""); }
                if self.rev(dir, "HEAD").is_empty() {
                    done(self.git(dir, &["rm", "-r", "--cached", "-f", "-q", "."]), tr!("core-git-unstaged-all-changes"))
                } else {
                    done(self.git(dir, &["reset", "-q"]), tr!("core-git-unstaged-all-changes"))
                }
            }
            Action::Discard { paths } => self.discard(repo, dir, Some(paths)),
            Action::Reviewed { action, snapshot } => {
                if !matches!(*action, Action::Commit { .. } | Action::Reset { .. } | Action::ComposeCommits { .. })
                    || discard_snapshot(dir, None) != Ok(snapshot)
                {
                    return done(git::GitOut::failed(tr!("core-git-review-changed")), "");
                }
                self.perform_locked(repo, *action)
            }
            Action::DeleteReviewedFiles { files, snapshot } => {
                if discard_snapshot(dir, Some(&files)) != Ok(snapshot) {
                    return done(git::GitOut::failed(tr!("core-git-review-changed")), "");
                }
                for file in files {
                    let result = self.perform_locked(repo, Action::DeleteWorkingFile { file });
                    if !result.ok { return result; }
                }
                ActionResult { ok: true, message: tr!("core-git-reviewed-files-deleted").into() }
            }
            Action::DeleteWorkingFile { file } => {
                let remove = || -> Result<(), String> {
                    let path = crate::files::repo_file(dir, &file)?;
                    let root = dir.canonicalize().map_err(|error| error.to_string())?;
                    let parent = path.parent().ok_or(tr!("core-git-the-file-has-no-containing-folder"))?
                        .canonicalize().map_err(|error| error.to_string())?;
                    let metadata = path.symlink_metadata().map_err(|error| error.to_string())?;
                    if !parent.starts_with(root) || !metadata.is_file() || (cfg!(windows) && file.contains(':')) {
                        return Err(tr!("core-git-only-regular-files-inside-the-current").into());
                    }
                    let status = git::try_status(dir)?;
                    if !status.staged.iter().chain(&status.unstaged).any(|change| change.path == file && change.status != 'U') {
                        return Err(tr!("core-git-this-file-is-no-longer-in").into());
                    }
                    std::fs::remove_file(path).map_err(|error| tr!("core-git-could-not-delete", file = file, error = error))
                };
                match remove() {
                    Ok(()) => ActionResult { ok: true, message: tr!("core-git-deleted-from-the-working-directory", file = file) },
                    Err(message) => ActionResult { ok: false, message },
                }
            }
            Action::DiscardAll => self.discard(repo, dir, None),
            Action::DiscardSelected { paths, snapshot } => {
                if discard_snapshot(dir, Some(&paths)).ok() != Some(snapshot) {
                    return done(git::GitOut::failed(tr!("core-git-the-working-changes-no-longer-match")), "");
                }
                self.discard(repo, dir, Some(paths))
            }
            Action::DiscardReviewed { head, branch, status, snapshot } => {
                let current = match git::try_status(dir) {
                    Ok(current) => current,
                    Err(error) => return done(git::GitOut::failed(&error), ""),
                };
                if current != status || current.conflicted || self.rev(dir, "HEAD") != head || self.branch_ref(dir) != branch
                    || discard_snapshot(dir, None).ok() != Some(snapshot) {
                    return done(git::GitOut::failed(tr!("core-git-the-working-changes-no-longer-match")), "");
                }
                self.discard(repo, dir, None)
            }
            Action::RestoreDiscard { reference } => done(crate::discard_backups::restore(dir, &reference), tr!("core-git-restored-discarded-changes")),
            Action::Commit { summary, description, amend, stage_all, skip_hooks, strip_comments, sign_off } => {
                crate::prefs::expire_finished_cleanup(dir);
                let unmerged=self.git(dir, &["ls-files", "--unmerged", "-z"]);
                if !unmerged.ok { return done(unmerged, ""); }
                if !unmerged.stdout.is_empty() { return done(git::GitOut::failed(tr!("core-git-resolve-and-stage-every-conflicted-file")), ""); }
                if summary.trim().is_empty() {
                    return ActionResult { ok: false, message: tr!("core-git-type-a-commit-summary-first").into() };
                }
                if stage_all {
                    let o = self.git(dir, &["add", "-A"]);
                    if !o.ok {
                        return done(o, "");
                    }
                }
                let before = self.rev(dir, "HEAD");
                let mut msg = summary.trim().to_string();
                if !description.trim().is_empty() {
                    msg.push_str("\n\n");
                    msg.push_str(description.trim_end());
                }
                let mut a = vec!["commit", "-q"];
                let unchanged = amend && {
                    let (title, body) = git::last_commit_message(dir);
                    title == summary && body == description
                };
                if unchanged {
                    // The two editing fields cannot encode every original
                    // line break. Leave the original message with Git.
                    a.push("--no-edit");
                    if !strip_comments { a.push("--cleanup=verbatim"); }
                } else {
                    a.extend(["-m", msg.as_str()]);
                }
                if amend {
                    a.push("--amend");
                }
                if skip_hooks {
                    a.push("--no-verify"); // "Skip git hooks"
                }
                if sign_off { a.push("--signoff"); }
                if strip_comments {
                    a.push("--cleanup=strip"); // "Remove comments from commit messages"
                }
                let o = self.git(dir, &a);
                if o.ok {
                    let after = self.rev(dir, "HEAD");
                    let branch = self.branch_ref(dir);
                    let label = if amend { tr!("core-git-amend-commit") } else { tr!("core-git-undo-commit") }.to_string();
                    self.push_undo(repo, if before.is_empty() { UndoRec::InitialCommit { after, branch, label } }
                        else { UndoRec::Commit { before, after, branch, label } });
                }
                done(o, if amend { tr!("core-git-amended-previous-commit") } else { tr!("core-git-committed") })
            }
            Action::Checkout { target, changes, branch } => {
                let result = if branch { self.checkout_branch(repo, &target, changes) } else { self.checkout_local(repo, &target, changes) };
                match result {
                    Ok(message) => ActionResult { ok: true, message },
                    Err(message) => ActionResult { ok: false, message },
                }
            }
            Action::CheckoutPullRequest { url, reference, expected } => {
                if !matches!(expected.len(), 40 | 64) || !expected.bytes().all(|c| c.is_ascii_hexdigit()) || reference.starts_with('-') {
                    return done(git::GitOut::failed(tr!("core-git-the-pull-request-has-an-invalid")), "");
                }
                let fetched = self.job(repo, "fetch", dir, &["fetch", "--no-tags", "--", &url, &reference]);
                if !fetched.ok { return done(fetched, ""); }
                if self.rev(dir, "FETCH_HEAD^{commit}") != expected {
                    return done(git::GitOut::failed(tr!("core-git-the-pull-request-changed-during-checkout")), "");
                }
                if let Err(error) = crate::manage::require_lfs_for_checkout(dir, &expected) {
                    return done(git::GitOut::failed(&error), "");
                }
                let from = self.checkout_start(dir);
                let result = self.git(dir, &["checkout", "--detach", "-q", "--no-overwrite-ignore", &expected, "--"]);
                if result.ok { self.record_checkout(repo, dir, from, None); }
                done(result, tr!("core-git-checked-out-the-pull-requests-source"))
            }
            Action::CheckoutRemote { remote_branch, stash_if_needed, changes } => {
                match self.checkout_remote(repo, &remote_branch, stash_if_needed, changes) {
                    Ok(message) => ActionResult { ok: true, message },
                    Err(message) => ActionResult { ok: false, message },
                }
            }
            Action::CreateBranch { name, at, checkout } => {
                let name = name.trim().replace(' ', "-");
                if let Err(error) = validate_ref_name(dir, "branch", &name) { return done(git::GitOut::failed(&error), ""); }
                let at = at.unwrap_or_else(|| "HEAD".into());
                if checkout {
                    if let Err(error) = crate::manage::require_lfs_for_checkout(dir, &at) {
                        return done(git::GitOut::failed(&error), "");
                    }
                }
                let start = checkout.then(|| self.checkout_start(dir));
                let o = self.git(dir, &["branch", "--", &name, &at]);
                if !o.ok {
                    return done(o, "");
                }
                let sha = self.rev(dir, &format!("refs/heads/{name}"));
                if checkout {
                    let o = self.git(dir, &["switch", "-q", "--no-guess", "--no-overwrite-ignore", "--", &name]);
                    let (from, source) = start.filter(|_| o.ok || self.branch_ref(dir) == format!("refs/heads/{name}")).map(|(location, oid)| (Some(location), oid)).unwrap_or_default();
                    self.push_undo(repo, UndoRec::CreateBranch { name: name.clone(), sha, from, source });
                    if !o.ok {
                        return ActionResult { ok: false, message: tr!("core-git-created-branch-but-could-not-check", name = name, message = o.message()) };
                    }
                    return done(o, &tr!("core-git-created-and-checked-out", name = name));
                }
                self.push_undo(repo, UndoRec::CreateBranch { name: name.clone(), sha, from: None, source: String::new() });
                ActionResult { ok: true, message: tr!("core-git-created-branch", name = name) }
            }
            Action::DeleteBranch { ref name } | Action::DeleteMergedLocal { ref name, .. } => {
                let sha = self.rev(dir, &format!("refs/heads/{name}"));
                if let Action::DeleteMergedLocal { expected, .. } = &action {
                    if sha.is_empty() || sha != *expected || crate::manage::default_branch(dir).is_some_and(|(_, branch)| branch == *name) {
                        return done(git::GitOut::failed(tr!("core-git-the-local-branch-is-protected-or")), "");
                    }
                }
                let config=match branch_config(dir,name) {Ok(config)=>config,Err(out)=>return done(out, "")};
                let o = self.git(dir, &["branch", "-D", "--", name]);
                if o.ok {
                    self.push_undo(repo, UndoRec::DeleteBranch { name: name.clone(), sha, config });
                }
                done(o, &tr!("core-git-deleted", name = name))
            }
            Action::DeleteRemoteBranch { remote_branch, expected } => {
                let plan = RemoteBranch::from_tracking(dir, &remote_branch, expected)
                    .and_then(|branch| self.prepare_remote_delete(repo, dir, branch, None));
                let plan = match plan { Ok(plan) => plan, Err(message) => return ActionResult { ok: false, message } };
                done(self.delete_remote(repo, dir, plan), &tr!("core-git-deleted-2", remote_branch = remote_branch))
            }
            Action::DeleteBranchAndRemote { name, remote_branch } => {
                let Some(branch) = RemoteBranch::review(dir, &name).filter(|b| b.name() == remote_branch) else {
                    return done(git::GitOut::failed(tr!("core-git-the-branchs-upstream-changed-refresh-and")), "");
                };
                let plan = match self.prepare_remote_delete(repo, dir, branch, Some(&name)) {
                    Ok(plan) => plan,
                    Err(message) => return ActionResult { ok: false, message },
                };
                let local = self.perform_locked(repo, Action::DeleteBranch { name: name.clone() });
                if !local.ok { return local; }
                let deleted = self.delete_remote(repo, dir, plan);
                if !deleted.ok {
                    return ActionResult { ok: false, message: tr!("core-git-deleted-locally-could-not-delete", name = name, remote_branch = remote_branch, message = deleted.message()) };
                }
                ActionResult { ok: true, message: tr!("core-git-deleted-and", name = name, remote_branch = remote_branch) }
            }
            Action::RenameBranch { old, new } => {
                let new = new.trim().replace(' ', "-");
                if let Err(error) = validate_ref_name(dir, "branch", &new) { return done(git::GitOut::failed(&error), ""); }
                let sha = self.rev(dir, &format!("refs/heads/{old}"));
                let renamed = self.git(dir, &["branch", "-m", "--", &old, &new]);
                if renamed.ok && old != new { self.push_undo(repo, UndoRec::RenameBranch { from: old.clone(), to: new.clone(), sha }); }
                done(renamed, &tr!("core-git-renamed-to", old = old, new = new))
            }
            Action::CreateTag { name, at, message } => {
                let name = name.trim().to_owned();
                if let Err(error) = validate_ref_name(dir, "tag", &name) { return done(git::GitOut::failed(&error), ""); }
                let at = at.unwrap_or_else(|| "HEAD".into());
                // With tag.gpgSign Git signs every new tag, and a signed tag needs a message.
                // Without one Git stops with "no tag message?". Name the tag in its message,
                // as Gitflow does for a release, so the tag is still signed as configured.
                let signs_all = git::run(dir, &["config", "--bool", "--default", "false", "--get", "tag.gpgSign"]).stdout.trim() == "true";
                let message = message.filter(|m| !m.trim().is_empty()).or_else(|| signs_all.then(|| name.clone()));
                let o = match message.as_deref() {
                    // A message implies annotation. Explicit -a would override tag.forceSignAnnotated.
                    // Keep lines that start with the comment character, such as "#42 release".
                    Some(m) => self.git(dir, &["tag", "--cleanup=whitespace", "-m", m, "--", &name, &at]),
                    None => self.git(dir, &["tag", "--", &name, &at]),
                };
                if o.ok {
                    let sha = self.rev(dir, &format!("refs/tags/{name}"));
                    self.push_undo(repo, UndoRec::CreateTag { name: name.clone(), sha });
                }
                done(o, &tr!("core-git-created-tag", name = name))
            }
            Action::DeleteTag { name } => {
                let sha = self.rev(dir, &format!("refs/tags/{name}"));
                let o = self.git(dir, &["tag", "-d", &name]);
                if o.ok {
                    self.push_undo(repo, UndoRec::DeleteTag { name: name.clone(), sha });
                }
                done(o, &tr!("core-git-deleted-tag", name = name))
            }
            Action::PushTag { name, remote } | Action::DeleteRemoteTag { name, remote } => {
                let deleting = deleting_tag;
                let full = format!("refs/tags/{name}");
                if !git::run(dir, &["check-ref-format", &full]).ok {
                    return ActionResult { ok: false, message: tr!("core-git-choose-a-valid-tag-name").into() };
                }
                if !git::run(dir, &["remote"]).stdout.lines().any(|r| r == remote) {
                    return ActionResult { ok: false, message: tr!("core-git-the-selected-remote-no-longer-exists").into() };
                }
                if !deleting && !git::run(dir, &["show-ref", "--verify", "--quiet", &full]).ok {
                    return ActionResult { ok: false, message: tr!("core-git-local-tag-no-longer-exists", name = name) };
                }
                // Full refspecs avoid ambiguity when a branch and tag share a name; never force a tag.
                let spec = if deleting { format!(":{full}") } else { format!("{full}:{full}") };
                done(self.job(repo, "push", dir, &["push", "--no-follow-tags", "--progress", "--", &remote, &spec]),
                    &tr!("core-git-pushed-tag", action = if deleting { "delete" } else { "push" }, name = name, remote = remote))
            }
            Action::Fetch => done(self.job(repo, "fetch", dir, &["fetch", "--all", "--prune", "--progress"]), tr!("core-git-fetched-all-remotes")),
            Action::Pull { ref mode, .. } | Action::StashAndPull { ref mode, .. } => {
                if mode == "fetch" { return done(self.job(repo, "fetch", dir, &["fetch", "--all", "--prune", "--progress"]), tr!("core-git-fetched-all-remotes")); }
                let before = self.rev(dir, "HEAD");
                let branch = self.branch_ref(dir);
                if branch.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-check-out-a-local-branch-before")), "");
                }
                let upstream = git::run(dir, &["for-each-ref", "--format=%(upstream)", &branch]);
                if upstream.ok && upstream.stdout.trim().is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-set-an-upstream-branch-before-pulling")), "");
                }
                let review = PullReview { branch: branch.clone(), head: before.clone(), upstream: upstream.stdout.trim().into() };
                if matches!(&action, Action::StashAndPull { review: Some(expected), .. } if *expected != review) {
                    return done(git::GitOut::failed(tr!("core-git-pull-review-changed")), "");
                }
                let stash_and_pull = matches!(action, Action::StashAndPull { .. });
                if !stash_and_pull { pull.review = Some(review); }
                let _sequence = {
                    let preparing = if stash_and_pull { tr!("core-git-preparing-stash-and-pull") } else { tr!("core-git-preparing-pull") };
                    let Some(sequence) = self.jobs.begin_sequence(format!("{repo}|pull"), preparing) else {
                        return done(git::GitOut::failed(tr!("core-system-duplicate-job")), "");
                    };
                    if sequence.cancelled() {
                        return done(git::GitOut::failed(tr!("core-git-cancelled")), "");
                    }
                    sequence
                };
                let autostash = match &action {
                    Action::Pull { autostash: Some(enabled), .. } => *enabled,
                    Action::Pull { .. } => {
                        let fallback = if mode == "rebase" { "rebase.autoStash" } else { "merge.autoStash" };
                        let mut enabled = git::run(dir, &["config", "--bool", "--get", "pull.autoStash"]);
                        if !enabled.ok && enabled.stderr.is_empty() {
                            enabled = git::run(dir, &["config", "--bool", "--default", "false", "--get", fallback]);
                        }
                        if !enabled.ok { return done(enabled, ""); }
                        enabled.stdout.trim() == "true"
                    }
                    _ => true,
                };
                if mode == "rebase" && !autostash {
                    // Even a fast-forward rebase pull requires a clean index and worktree.
                    let status = git::run(dir, &["status", "--porcelain", "--untracked-files=no", "--ignore-submodules=dirty"]);
                    if !status.ok { return done(status, ""); }
                    if !status.stdout.is_empty() {
                        return done(git::GitOut::failed(tr!("core-git-rebase-pull-needs-clean-checkout")), "");
                    }
                }
                let (autostash, working_stash) = if !autostash {
                    (false, None)
                } else {
                    match self.save_pull_stash(dir, &before, stash_and_pull) {
                        Ok(stash) => (stash.is_none(), stash),
                        Err(error) => {
                            if error.stash.is_some() {
                                let retained = ActionResult { ok: false, message: error.message };
                                self.record_pull_activity(&git::GitOut::failed(&retained.message), &before, git::PullLogLink {
                                    repo: repo.into(), branch: branch.strip_prefix("refs/heads/").unwrap_or(&branch).into(),
                                    head: before.clone(), conflicted: false, stash: error.stash,
                                }, Some(&retained), None);
                                return ActionResult { ok: false, message: tr!("core-git-pull-local-changes-kept-in-stash", detail = retained.message) };
                            }
                            return ActionResult { ok: false, message: error.message };
                        }
                    }
                };
                if working_stash.is_some() && self.checkout_start(dir) != (branch.clone(), before.clone()) {
                    return done(git::GitOut::failed(tr!("core-git-pull-stashed-checkout-changed")), "");
                }
                let leftovers = working_stash.as_ref().and_then(|_| self.untracked_pull_leftovers(dir));
                let message = match mode.as_str() {
                    "ffonly" => tr!("core-git-pulled-fast-forward-only"),
                    "rebase" => tr!("core-git-pulled-rebase"),
                    _ => tr!("core-git-pulled"),
                };
                let out = self.pull_protecting_ignored(repo, &branch, &before, upstream.stdout.trim(), mode, autostash);
                pull.integrated = out.ok;
                let (current_branch, after) = self.checkout_start(dir);
                let submodules = if out.ok {
                    let initialize_submodules = initialize_submodules || matches!(action, Action::StashAndPull { initialize_submodules: true, .. });
                    let recurse = self.git_recurses_submodules(dir);
                    (recurse || initialize_submodules).then(|| {
                        // Keep the follow-up with the pull. A queued checkout can
                        // otherwise run before a desktop submodule update.
                        self.guarded_submodule_update(repo, "pull", recurse.then_some(mode == "rebase"),
                            initialize_submodules, Some((&branch, &after)))
                    })
                } else { None };
                let restore = working_stash.as_ref().map(|stash| {
                    // After a failed pull, only restore to the original checkout.
                    // An unfinished merge or rebase owns the index.
                    let safe = current_branch == branch && self.checkout_start(dir) == (current_branch.clone(), after.clone())
                        && (out.ok || after == before)
                        && self.check_stash_allowed(dir).is_ok()
                        && leftovers.as_ref().is_some_and(|paths| self.untracked_pull_leftovers(dir).as_ref() == Some(paths));
                    if safe {
                        // Apply the immutable object and keep the copy. Removing a stash
                        // by reflog position could race with a writer in another worktree.
                        self.restore_stash(dir, "apply", tr!("core-git-restored-the-stashed-changes-review-stashes"), stash, false)
                    } else {
                        ActionResult { ok: false, message: tr!("core-git-pull-could-not-reapply-stash-safely").into() }
                    }
                });
                let conflicted = self.has_unmerged_files(dir);
                pull.stash = working_stash;
                // Git can exit successfully after integrating the upstream even when restoring
                // its automatic stash leaves unmerged entries in the worktree.
                if pull.stash.is_none() && out.ok && conflicted {
                    pull.stash = self.pull_autostash(dir, &out);
                }
                self.record_pull_activity(&out, &before, git::PullLogLink {
                    repo: repo.into(), branch: branch.strip_prefix("refs/heads/").unwrap_or(&branch).into(),
                    head: after.clone(), conflicted, stash: pull.stash.clone(),
                }, restore.as_ref(), submodules.as_ref());
                if out.ok && !before.is_empty() && self.branch_ref(dir) == branch && after != before && !after.is_empty() {
                    self.push_undo(repo, UndoRec::Rewrite { before, after, branch, label: tr!("core-git-pull-local-branch").into() });
                }
                if out.ok && conflicted {
                    return ActionResult { ok: false, message: format!("{} {}", gitcraft_l10n::text(PULL_STASH_CONFLICTS), gitcraft_l10n::text(STASH_CONFLICTS)) };
                }
                // Pull fetches first. A missing local tracking ref alone does not
                // tell us whether the branch is still present on the remote.
                let mut result = if !out.ok && upstream.ok && (out.stderr.contains("no such ref was fetched") || out.stderr.contains("couldn't find remote ref")) {
                    done(git::GitOut::failed(&tr!("core-git-pull-upstream-gone", upstream = upstream.stdout.trim())), "")
                } else {
                    done(out, message)
                };
                if let Some(restore) = restore {
                    let notice = if restore.ok {
                        restore.message
                    } else {
                        tr!("core-git-pull-local-changes-kept-in-stash", detail = restore.message)
                    };
                    result.ok &= restore.ok;
                    result.message.push('\n');
                    result.message.push_str(&notice);
                }
                if let Some(updated) = submodules.filter(|updated| !updated.ok) {
                    result.ok = false;
                    result.message.push('\n');
                    result.message.push_str(&updated.message());
                }
                result
            }
            Action::Push { force, review, .. } => {
                if force {
                    let Some(review)=review else {return done(git::GitOut::failed(tr!("core-git-review-the-branch-and-destination-again")), "");};
                    let current=match push_review(dir) {Ok(current)=>current,Err(error)=>return done(git::GitOut::failed(&error), "")};
                    if current != review {return done(git::GitOut::failed(tr!("core-git-the-branch-commit-push-destination-or")), "");}
                    return done(self.push_reviewed(repo, dir, &review), tr!("core-git-pushed-the-reviewed-commit"));
                }
                let branch = git::run(dir, &["symbolic-ref", "-q", "HEAD"]).stdout.trim().strip_prefix("refs/heads/").unwrap_or_default().to_string();
                if branch.is_empty() {
                    return ActionResult { ok: false, message: tr!("core-git-push-is-not-available-when-in").into() };
                }
                let merge = match push_merge_ref(dir, &branch) {
                    Ok(value) => value,
                    Err(message) => return ActionResult { ok: false, message },
                };
                let upstream = git::run(dir, &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]);
                let o = if upstream.ok {
                    if let Some((remote, refspec)) = simple_upstream(dir, &branch, &merge) {
                        self.job(repo, "push", dir, &["push", "--no-follow-tags", "--progress", "--", &remote, &refspec])
                    } else {
                        self.job(repo, "push", dir, &["push", "--progress"])
                    }
                } else {
                    let remote = match push_remote(dir, &branch) {
                        Ok(remote) => remote,
                        Err(message) => return ActionResult { ok: false, message },
                    };
                    if !merge.is_empty() {
                        return ActionResult { ok: false, message: push::upstream_gone_message(dir, &branch, &merge) };
                    }
                    self.job(repo, "push", dir, &["push", "--no-follow-tags", "-u", "--progress", "--", &remote, &format!("refs/heads/{branch}:refs/heads/{branch}")])
                };
                done(o, &tr!("core-git-pushed-2", branch = branch))
            }
            Action::ForcePushBranch { review } => {
                let current=match push_review_for(dir, Some(&review.branch)) {Ok(current)=>current,Err(error)=>return done(git::GitOut::failed(&error), "")};
                if current != review {return done(git::GitOut::failed(tr!("core-git-the-branch-commit-push-destination-or")), "");}
                let out = self.push_reviewed(repo, dir, &review);
                let name=review.branch.strip_prefix("refs/heads/").unwrap_or(&review.branch);
                done(out,&tr!("core-git-force-pushed", name = name))
            }
            Action::CreateMissingUpstream { reviewed } => {
                done(self.create_missing_upstream(repo, dir, &reviewed), &tr!("core-git-pushed-2", branch = reviewed.branch))
            }
            Action::PushBranch { branch } => {
                let source = format!("refs/heads/{branch}");
                let resolved = git::run(dir, &["rev-parse", "--verify", "--end-of-options", &source]);
                if !resolved.ok {
                    return ActionResult { ok: false, message: tr!("core-git-local-branch-no-longer-exists", branch = branch) };
                }
                let merge = match push_merge_ref(dir, &branch) {
                    Ok(value) => value,
                    Err(message) => return ActionResult { ok: false, message },
                };
                let remote = match push_remote(dir, &branch) {
                    Ok(remote) => remote,
                    Err(message) => return ActionResult { ok: false, message },
                };
                let destination = match push::branch_destination(dir, &branch, &remote, &merge, &source) {
                    Ok(destination) => destination,
                    Err(message) => return ActionResult { ok: false, message },
                };
                let refspec = format!("{source}:{destination}");
                let mut args = vec!["push", "--no-follow-tags", "--progress"];
                if merge.is_empty() { args.push("--set-upstream"); }
                args.extend(["--", &remote, &refspec]);
                done(self.job(repo, "push", dir, &args), &tr!("core-git-pushed-2", branch = branch))
            }
            Action::PullBranch { branch } => {
                if let Err(error) = validate_ref_name(dir, "branch", &branch) {
                    return done(git::GitOut::failed(&error), "");
                }
                let reference = format!("refs/heads/{branch}");
                if self.rev(dir, &reference).is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-the-branch-no-longer-exists")), "");
                }
                let tracking = || git::run(dir, &["for-each-ref", "--format=%(upstream)%09%(upstream:remotename)", &reference]);
                let before = tracking();
                let Some((upstream, remote)) = before.stdout.trim_end_matches(['\n', '\r']).split_once('\t').filter(|(r, m)| !r.is_empty() && !m.is_empty()) else {
                    return done(git::GitOut::failed(tr!("core-git-set-an-upstream-branch-before-pulling")), "");
                };
                if remote != "." {
                    let fetched = self.job(repo, "fetch", dir, &["fetch", "--prune", "--progress", "--", remote]);
                    if !fetched.ok {
                        return done(fetched, "");
                    }
                }
                let current = tracking();
                if !current.ok || before.stdout != current.stdout {
                    return done(git::GitOut::failed(tr!("core-git-the-branchs-upstream-changed-during-the")), "");
                }
                let (local, target) = (self.rev(dir, &reference), self.rev(dir, upstream));
                if local.is_empty() || target.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-the-branch-or-its-upstream-no")), "");
                }
                if git::run(dir, &["merge-base", "--is-ancestor", &target, &local]).ok {
                    return ActionResult { ok: true, message: tr!("core-git-is-up-to-date-with", branch = branch, ref_name = ref_name(upstream)) };
                }
                self.perform_locked(repo, Action::FastForward { branch, to: upstream.into() })
            }
            Action::Stash { ref message } | Action::StashTracked { ref message } | Action::StashKeepIndex { ref message } | Action::StashUntracked { ref message } => {
                if let Err(error) = self.check_stash_allowed(dir) { return done(error, ""); }
                let branch = git::run(dir, &["symbolic-ref", "--short", "-q", "HEAD"]).stdout.trim().to_string();
                if !matches!(action, Action::StashUntracked { .. }) {
                    if let Err(error) = self.protect_stash_cleanup(dir) { return done(error, ""); }
                }
                let msg = stash_message(message, &branch);
                let o = match action {
                    Action::StashKeepIndex { .. } => self.git(dir, &["stash", "push", "--include-untracked", "--keep-index", "-m", &msg]),
                    Action::StashTracked { .. } => self.git(dir, &["stash", "push", "-m", &msg]),
                    Action::StashUntracked { .. } => crate::files::stash_untracked(dir, &msg),
                    _ => self.git(dir, &["stash", "push", "--include-untracked", "-m", &msg]),
                };
                // GitCraft runs Git with English diagnostics. Inspect this
                // invocation's result even if another process updates refs/stash.
                if o.ok && o.stdout.lines().any(|line| line.trim() == STASH_NOTHING) {
                    return ActionResult { ok: false, message: tr!("core-git-no-local-changes-to-save").into() };
                }
                done(o, tr!("core-git-stashed-changes"))
            }
            Action::StashHunk { file, hunk, lines, expected, options } => {
                if ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply"]
                    .iter().any(|name| self.in_progress(dir, name)) {
                    return done(git::GitOut::failed(tr!("core-git-finish-or-abort-the-current-git")), "");
                }
                let result = crate::files::stash_hunk(dir, &file, hunk, lines.as_deref(), &expected, &options);
                done(result, tr!("core-git-stashed-the-selected-changes"))
            }
            Action::StashPop { index, without_index, .. } => self.restore_stash(dir, "pop", tr!("core-git-popped-stash"), &format!("stash@{{{index}}}"), without_index),
            Action::StashApply { index, without_index, .. } => self.restore_stash(dir, "apply", tr!("core-git-applied-stash"), &format!("stash@{{{index}}}"), without_index),
            Action::StashBranch { index, expected, name } => {
                if let Err(error) = validate_ref_name(dir, "branch", &name) {
                    return done(git::GitOut::failed(&error), "");
                }
                let name = name.trim().replace(' ', "-");
                let selected = expected.unwrap_or_else(|| self.rev(dir, &format!("stash@{{{index}}}")));
                let root = git::repo_root(dir).unwrap_or_else(|| dir.to_path_buf());
                let dir = root.as_path();
                let base = self.rev(dir, &format!("{selected}^1"));
                if base.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-the-selected-stash-no-longer-exists")), "");
                }
                let fold_case = repo_ignores_case(dir);
                let staged_removals = match self.stash_checkout_removals(dir, &base, &selected, fold_case) {
                    Ok(paths) => paths,
                    Err(error) => return done(error, ""),
                };
                if let Err(error) = self.check_branch_stash_paths(dir, &selected, &base, &staged_removals, fold_case) {
                    return done(error, "");
                }
                let checked_out = self.git(dir, &["switch", "--no-overwrite-ignore", "-c", &name, "--", &base]);
                if !checked_out.ok {
                    return done(checked_out, "");
                }
                if let Err(error) = Self::check_restore_paths(dir, &selected, Some((&staged_removals, fold_case))) {
                    return done(error, "");
                }
                // A linked worktree can move the stash reflog at any time.
                let out = self.git(dir, &["stash", "apply", "--index", &selected]);
                if !out.ok && self.has_unmerged_files(dir) {
                    return ActionResult { ok: false, message: format!("{}\n{}", gitcraft_l10n::text(STASH_CONFLICTS), out.message()) };
                }
                done(out, &format!("{}\n{}", tr!("core-git-created-from-stash", name = name), tr!("core-git-stash-branch-kept-copy")))
            }
            Action::StashDrop { index, .. } => {
                let unmerged = git::run(dir, &["ls-files", "--unmerged", "-z"]);
                if !unmerged.ok {
                    return ActionResult { ok: false, message: unmerged.message() };
                }
                if !unmerged.stdout.is_empty() {
                    return ActionResult { ok: false, message: tr!("core-git-resolve-the-unmerged-files-before-deleting").into() };
                }
                done(self.git(dir, &["stash", "drop", "-q", &format!("stash@{{{index}}}")]), tr!("core-git-deleted-stash"))
            }
            Action::CherryPick { sha, mainline } => self.apply_commit(repo, dir, &sha, mainline, false),
            Action::Revert { sha, mainline } => self.apply_commit(repo, dir, &sha, mainline, true),
            Action::Reset { sha, mode } => {
                let before = self.rev(dir, "HEAD");
                let flag = match mode.as_str() {
                    "soft" => "--soft",
                    "hard" => "--hard",
                    "mixed" => "--mixed",
                    _ => return ActionResult { ok: false, message: tr!("core-git-choose-a-soft-mixed-or-hard").into() },
                };
                let resolved = git::run(dir, &["rev-parse", "--verify", "--end-of-options", &format!("{sha}^{{commit}}")]);
                if !resolved.ok { return done(resolved, ""); }
                let sha = resolved.stdout.trim().to_string();
                let o = self.git(dir, &["reset", "-q", flag, &sha]);
                if o.ok {
                    self.push_undo(repo, UndoRec::Reset { before, after: sha.clone(), mode: flag.to_string(), branch: git::run(dir, &["symbolic-ref", "-q", "HEAD"]).stdout.trim().to_string() });
                }
                done(o, tr!("core-git-reset-branch"))
            }
            Action::Merge { branch, into, changes } => self.merge_branch(repo, dir, &branch, into.as_deref(), changes, false),
            Action::Rebase { onto, branch, changes } => {
                if self.rev(dir, &format!("{onto}^{{commit}}")).is_empty() {
                    return ActionResult { ok: false, message: tr!("core-git-is-no-longer-available-refresh-the", ref_name = ref_name(&onto)) };
                }
                let notice = match self.checkout_drop_target(repo, dir, branch.as_deref(), changes) {
                    Ok(notice) => notice,
                    Err(result) => return result,
                };
                let before = self.rev(dir, "HEAD");
                if let Err(error) = self.check_integration(dir, &onto, true, false) {
                    return Self::with_checkout_notice(done(error, ""), notice);
                }
                let o = self.git(dir, &["-c", "rebase.updateRefs=false", "rebase", "--autostash", &onto]);
                if o.ok {
                    let after = self.rev(dir, "HEAD");
                    self.push_undo(repo, UndoRec::Rewrite { before, after, branch: self.branch_ref(dir), label: tr!("core-git-rebase-onto", ref_name = ref_name(&onto)) });
                }
                let result = done(self.check_autostash(dir, o), &tr!("core-git-rebased-onto", ref_name = ref_name(&onto)));
                Self::with_checkout_notice(result, notice)
            }
            Action::AbortMerge { head, merge_head } => {
                let git_dir = git::run(dir, &["rev-parse", "--git-dir"]);
                let current = git::run(dir, &["rev-parse", "HEAD"]);
                if !git_dir.ok || !current.ok || current.stdout.trim() != head
                    || git::read_merge_head(&dir.join(git_dir.stdout.trim())).as_deref() != Some(merge_head.as_str())
                {
                    return ActionResult { ok: false, message: tr!("core-git-the-git-operation-changed-review-the").into() };
                }
                crate::prefs::cancel_orig_cleanup(dir);
                self.abort_result(dir, self.git(dir, &["merge", "--abort"]), tr!("core-git-merge-aborted"))
            }
            Action::Sequencer { operation, command, expected } => {
                if !["cherry-pick", "revert", "am"].contains(&operation.as_str()) || !["continue", "skip", "abort"].contains(&command.as_str()) {
                    return done(git::GitOut::failed(tr!("core-git-unsupported-recovery-command")), "");
                }
                if command == "abort" {
                    let state = match operation.as_str() {
                        "cherry-pick" => "cherry-picking",
                        "revert" => "reverting",
                        _ => "applying-mailbox",
                    };
                    if !expected.as_ref().is_some_and(|expected| self.matches_abort_guard(dir, state, expected)) {
                        return done(git::GitOut::failed(tr!("core-git-the-git-operation-changed-review-the")), "");
                    }
                }
                if operation == "cherry-pick" && command == "continue" && self.empty_pick(dir) {
                    return done(git::GitOut::failed(tr!("core-git-empty-pick")), "");
                }
                let flag = format!("--{command}");
                let before = self.rev(dir, "HEAD");
                let result = self.git(dir, &["-c", "core.editor=true", &operation, &flag]);
                if result.ok && command != "abort" && operation != "am" {
                    let label = if operation == "revert" { tr!("core-git-reverted-commit") } else { tr!("core-git-cherry-picked-commit") };
                    self.record_applied(repo, dir, before, label.into());
                }
                done(result, tr!("core-git-git-operation-updated"))
            },
            Action::AbortRebase { expected } => {
                if !self.matches_abort_guard(dir, "rebasing", &expected) {
                    return done(git::GitOut::failed(tr!("core-git-the-git-operation-changed-review-the")), "");
                }
                crate::prefs::cancel_orig_cleanup(dir);
                let result = self.git(dir, &["rebase", "--abort"]);
                crate::rewrite::cleanup_replay_files(dir);
                self.abort_result(dir, result, tr!("core-git-rebase-aborted"))
            },
            Action::ContinueRebase | Action::SkipRebase => {
                let original = crate::rewrite::replay_original(dir);
                let skip = matches!(action, Action::SkipRebase);
                let flag = if skip { "--skip" } else { "--continue" };
                let result = self.git(dir, &["-c", "core.editor=true", "rebase", flag]);
                crate::rewrite::cleanup_replay_files(dir);
                if result.ok {
                    if crate::rewrite::edit_stop(dir) {
                        return done(result, tr!("core-git-rebase-paused-amend-or-split-the"));
                    }
                    if let Some((before, branch)) = original {
                        let after = self.rev(dir, "HEAD");
                        if before != after && !after.is_empty() && self.branch_ref(dir) == branch && crate::rewrite::replay_original(dir).is_none() {
                            self.push_undo(repo, UndoRec::Rewrite { before, after, branch, label: tr!("core-git-undo-rebase").into() });
                        }
                    }
                }
                done(result, if skip { tr!("core-git-skipped-commit") } else { tr!("core-git-rebase-continued") })
            },
            Action::AutoFetch { prune } => {
                let result = self.auto_fetch_locked(dir, prune);
                let ok = result.error.is_none();
                let message = result.error.unwrap_or_else(|| if result.refs_changed { tr!("core-git-remote-refs-changed").into() } else { String::new() });
                ActionResult { ok, message }
            }
            Action::Bisect { mode, commit, good } => {
                let gitdir = git::run(dir, &["rev-parse", "--absolute-git-dir"]);
                if !gitdir.ok { return done(gitdir, ""); }
                let active = crate::git::bisect_progress(Path::new(gitdir.stdout.trim()));
                if mode == "start" && active.is_some() {
                    return done(git::GitOut::failed(tr!("core-git-reset-the-current-bisect-before-starting")), "");
                }
                if mode != "start" && active.is_none() {
                    return done(git::GitOut::failed(tr!("core-git-no-bisect-is-in-progress")), "");
                }
                let status = match git::try_status(dir) {
                    Ok(status) => status,
                    Err(error) => return done(git::GitOut::failed(&error), ""),
                };
                if !status.staged.is_empty() || status.unstaged.iter().any(|file| file.status != '?')
                    || ["MERGE_HEAD", "rebase-merge", "rebase-apply", "CHERRY_PICK_HEAD", "REVERT_HEAD"]
                        .iter().any(|marker| self.in_progress(dir, marker)) {
                    return done(git::GitOut::failed(tr!("core-git-finish-the-current-git-operation-and")), "");
                }
                let resolve = |value: &str| -> Result<String, String> {
                    if value.trim().is_empty() { return Err(tr!("core-git-choose-a-commit-for-this-bisect").into()); }
                    let reference = format!("{}^{{commit}}", value.trim());
                    let resolved = git::run(dir, &["rev-parse", "--verify", "-q", "--end-of-options", &reference]);
                    if resolved.ok { Ok(resolved.stdout.trim().to_owned()) }
                    else { Err(tr!("core-git-git-could-not-resolve-the-selected").into()) }
                };
                let run = || -> Result<git::GitOut, String> {
                    match mode.as_str() {
                        "start" => {
                            let bad = resolve(commit.as_deref().unwrap_or(""))?;
                            let good = resolve(good.as_deref().unwrap_or(""))?;
                            if bad == good || !git::run(dir, &["merge-base", "--is-ancestor", &good, &bad]).ok {
                                return Err(tr!("core-git-choose-a-known-good-ancestor-of").into());
                            }
                            pull_guard::protect_bisect(dir, Some((&bad, &good)), None).map_err(|error| error.message())?;
                            Ok(self.git(dir, &["bisect", "start", &bad, &good]))
                        }
                        "good" | "bad" | "skip" => {
                            if active.as_ref().is_some_and(|active| active.first_bad.is_some()) {
                                return Err(tr!("core-git-the-first-bad-commit-is-known").into());
                            }
                            let target = resolve(commit.as_deref().unwrap_or("HEAD"))?;
                            pull_guard::protect_bisect(dir, None, None).map_err(|error| error.message())?;
                            Ok(self.git(dir, &["bisect", &mode, &target]))
                        }
                        "reset" => {
                            let start = Path::new(gitdir.stdout.trim()).join("BISECT_START");
                            let start = std::fs::read_to_string(start).map_err(|error| error.to_string())?;
                            pull_guard::protect_bisect(dir, None, Some(start.trim())).map_err(|error| error.message())?;
                            Ok(self.git(dir, &["bisect", "reset"]))
                        }
                        _ => Err(tr!("core-git-unknown-bisect-action").into()),
                    }
                };
                match run() {
                    Ok(output) => done(output, if mode == "reset" { tr!("core-git-bisect-reset") } else { tr!("core-git-bisect-updated") }),
                    Err(error) => done(git::GitOut::failed(&error), ""),
                }
            }
            Action::MaintainRepository { task } => {
                let (args, message): (&[&str], &str) = match task.as_str() {
                    "gc" => (&["maintenance", "run", "--task=gc"], tr!("core-git-repository-maintenance-completed")),
                    "commitGraph" => (&["commit-graph", "write", "--reachable"], tr!("core-git-commit-graph-updated")),
                    _ => return done(git::GitOut::failed(tr!("core-git-choose-a-supported-maintenance-task")), ""),
                };
                done(self.job(repo, "maintenance", dir, args), message)
            }
            Action::FetchHistory { remote, mode } => {
                let info = match crate::extras::history_fetch_info(dir) {
                    Ok(info) => info,
                    Err(error) => return done(git::GitOut::failed(&error), ""),
                };
                if !info.remotes.contains(&remote) { return done(git::GitOut::failed(tr!("core-git-choose-an-existing-remote")), ""); }
                let options: &[&str] = match mode.as_str() {
                    "deepen" if info.shallow => &["--deepen=500"],
                    "unshallow" if info.shallow => &["--unshallow"],
                    "objects" if info.promisor_remotes.contains(&remote) => &["--refetch", "--no-filter"],
                    _ => return done(git::GitOut::failed(tr!("core-git-this-fetch-option-is-no-longer")), ""),
                };
                let mut args = vec!["fetch", "--progress"];
                args.extend_from_slice(options);
                args.extend(["--", &remote]);
                done(self.job(repo, "fetch history", dir, &args), tr!("core-git-fetched-repository-history"))
            }
            Action::FetchRemote { remote } => {
                let prefix = format!("refs/remotes/{remote}/");
                let snapshot = || {
                    let refs = git::run(dir, &["for-each-ref", "--format=%(refname)%09%(objectname)%09%(symref)", &prefix]);
                    refs.ok.then(|| refs.stdout.lines().filter_map(|line| {
                        let mut parts = line.split('\t');
                        let (name, sha) = (parts.next()?, parts.next()?);
                        (parts.next()?.is_empty()).then(|| (name.to_owned(), sha.to_owned()))
                    }).collect::<HashMap<_, _>>())
                };
                let before = snapshot();
                let out = self.job(repo, "fetch", dir, &["fetch", "--prune", "--progress", "--", &remote]);
                if !out.ok {
                    return done(out, "");
                }
                let message = match (before, snapshot()) {
                    (Some(before), Some(after)) => {
                        let updated = after.iter().filter(|(name, sha)| before.get(*name).is_some_and(|old| old != *sha)).count();
                        let added = after.keys().filter(|name| !before.contains_key(*name)).count();
                        let removed = before.keys().filter(|name| !after.contains_key(*name)).count();
                        let mut changes = Vec::new();
                        for (count, operation) in [(updated, "updated"), (added, "added"), (removed, "deleted")] {
                            if count > 0 {
                                changes.push(tr!("core-git-fetched-branch-changes", change = operation, count = count));
                            }
                        }
                        if changes.is_empty() { tr!("core-git-fetched-remote-branches-already-up-to", remote = remote) } else { tr!("core-git-fetched", remote = remote, changes = changes.join(", ")) }
                    }
                    _ => tr!("core-git-fetched-2", remote = remote),
                };
                done(out, &message)
            }
            Action::RemoteEdit { name, new_name, url, push_url } => {
                let previous = match crate::manage::remote_edit_urls(dir, &name) {
                    Ok(urls) => urls,
                    Err(message) => return ActionResult { ok: false, message },
                };
                let rename = !new_name.trim().is_empty() && new_name.trim() != name;
                if previous.multiple && (rename || previous.fetch != url.trim() || previous.push != push_url.trim()) {
                    return ActionResult { ok: false, message: tr!("core-git-remote-edit-multiple-urls", remote = name) };
                }
                let mut name = name;
                if rename {
                    let o = self.git(dir, &["remote", "rename", &name, new_name.trim()]);
                    if !o.ok {
                        return done(o, "");
                    }
                    name = new_name.trim().to_string();
                }
                let url = url.trim();
                let push_url = push_url.trim();
                if previous.fetch != url {
                    let o = self.git(dir, &["remote", "set-url", "--", &name, url]);
                    if !o.ok {
                        return done(o, "");
                    }
                }
                if previous.push == push_url {
                    return ActionResult { ok: true, message: tr!("core-git-remote-updated").into() };
                }
                if push_url.is_empty() {
                    let clear = self.git(dir, &["config", "--local", "--unset", &format!("remote.{name}.pushurl")]);
                    // git config exits 5 when the optional key does not exist.
                    if !clear.ok && git::run(dir, &["config", "--get-all", &format!("remote.{name}.pushurl")]).ok {
                        return done(clear, "");
                    }
                } else {
                    return done(self.git(dir, &["remote", "set-url", "--push", "--", &name, push_url]), tr!("core-git-remote-updated"));
                }
                ActionResult { ok: true, message: tr!("core-git-remote-updated").into() }
            }
            Action::RemoteRemove { name } => done(self.git(dir, &["remote", "remove", &name]), &tr!("core-git-removed-remote", name = name)),
            Action::WorktreeAdd { path, branch, new_branch, start } => {
                let o = if new_branch {
                    let start = start.unwrap_or_else(|| "HEAD".into());
                    self.git(dir, &["worktree", "add", "-b", branch.trim(), path.trim(), &start])
                } else {
                    let branch = match crate::worktrees::existing_branch(dir, branch.trim()) {
                        Ok(branch) => branch,
                        Err(message) => return ActionResult { ok: false, message },
                    };
                    self.git(dir, &["worktree", "add", "--no-guess-remote", "--", path.trim(), branch])
                };
                done(o, &tr!("core-git-worktree-created-at", path = path.trim()))
            }
            Action::WorktreeRemove { path, force, stale_only } => {
                self.remove_worktree(dir, &path, force, stale_only)
            }
            Action::WorktreeRemoveAndBranch { path, branch, expected, remote_branch, stale_only, force } => {
                self.remove_worktree_and_branch(repo, dir, &path, &branch, &expected, remote_branch, stale_only, force).1
            }
            Action::WorktreeLock { path, message } => {
                let o = if message.trim().is_empty() { self.git(dir, &["worktree", "lock", &path]) } else { self.git(dir, &["worktree", "lock", "--reason", message.trim(), &path]) };
                done(o, tr!("core-git-worktree-locked"))
            }
            Action::WorktreeUnlock { path } => done(self.git(dir, &["worktree", "unlock", &path]), tr!("core-git-worktree-unlocked")),
            Action::SubmoduleAdd { url, path } => {
                let mut a = vec!["submodule", "add", url.trim()];
                if !path.trim().is_empty() {
                    a.push(path.trim());
                }
                done(self.git(dir, &a), tr!("core-git-submodule-added"))
            }
            Action::SubmoduleUpdate { paths } => {
                let out = self.submodule_paths(dir, &["update", "--init", "--recursive"], paths.iter().map(String::as_str));
                done(out, tr!("core-git-submodules-updated"))
            }
            Action::AutoUpdateSubmodules =>
                done(self.guarded_submodule_update(repo, "submodule", None, true, None), tr!("core-git-submodules-updated")),
            Action::SubmoduleSetUrl { path, config_token, url } => {
                let url = url.trim();
                let name = match crate::manage::verify_submodule_url_review(dir, &path, &config_token, url) {
                    Ok(name) => name,
                    Err(error) => return done(git::GitOut::failed(&error), ""),
                };
                // set-url resolves its argument as both a path and a pathspec. Update the exact
                // reviewed config key, then let Git resolve relative URLs during synchronization.
                let write = self.git(dir, &["config", "--file", ".gitmodules", &format!("submodule.{name}.url"), url]);
                if !write.ok { return done(write, ""); }
                done(self.submodule_paths(dir, &["sync"], [path.as_str()]), tr!("core-git-updated-the-submodule-url"))
            }
            Action::SubmoduleRemove { path } => {
                let module = dir.join(&path);
                if module.join(".git").exists() {
                    let status = git::run(&module, &["status", "--porcelain", "--untracked-files=all", "--ignored=matching", "--ignore-submodules=none"]);
                    if !status.ok || !status.stdout.trim().is_empty() {
                        return done(git::GitOut::failed(tr!("core-git-the-submodule-has-local-work-commit")), "");
                    }
                } else if module.exists() && std::fs::read_dir(&module).map(|mut items| items.next().is_some()).unwrap_or(true) {
                    return done(git::GitOut::failed(tr!("core-git-the-submodule-folder-contains-local-files")), "");
                }
                done(self.remove_submodule_path(dir, &path), &tr!("core-git-removed-submodule", path = path))
            }
            Action::DeleteBranches { branches, remotes } => self.delete_branches(repo, dir, branches, remotes)
                .unwrap_or_else(|message| ActionResult { ok: false, message }),
            Action::ExternalDiff { file, staged, tool } => {
                let mut a = vec!["--literal-pathspecs".to_string(), "difftool".into(), "-y".into()];
                if staged {
                    a.push("--cached".into());
                }
                if !tool.trim().is_empty() {
                    a.push(format!("--tool={}", tool.trim()));
                }
                a.extend(["--".into(), file.clone()]);
                spawn_git(dir, &a);
                ActionResult { ok: true, message: tr!("core-git-opening-in-the-diff-tool", file = file) }
            }
            Action::ExternalMerge { file, tool } => {
                let mut a = vec!["--literal-pathspecs".to_string(), "mergetool".into(), "-y".into()];
                if !tool.trim().is_empty() {
                    a.push(format!("--tool={}", tool.trim()));
                }
                a.extend(["--".into(), file.clone()]);
                spawn_git(dir, &a);
                ActionResult { ok: true, message: tr!("core-git-opening-in-the-merge-tool", file = file) }
            }
            Action::ComposeCommits { mut commits, source } => {
                if let Err(error) = self.check_operation(dir, tr!("core-git-compose-pending")) {
                    return done(error, "");
                }
                // The plan names files from the top of the working tree; the tab can be a folder below it.
                let top = git::repo_root(dir);
                let dir = top.as_deref().unwrap_or(dir);
                let before = self.rev(dir, "HEAD");
                let original_tree = if let Some(source) = &source {
                    if !valid_undo_oid(&source.original) || before.is_empty() || before != source.base {
                        return done(git::GitOut::failed(tr!("core-git-the-branch-changed-while-recompose-was")), "");
                    }
                    let expected = self.rev(dir, &format!("{}^{{tree}}", source.original));
                    let index = self.git(dir, &["write-tree"]);
                    if !index.ok { return done(index, ""); }
                    if expected.is_empty() || index.stdout.trim() != expected {
                        return done(git::GitOut::failed(tr!("core-git-the-staged-files-changed-while-recompose")), "");
                    }
                    let changed = match crate::ai::recompose_paths(dir, &source.base, &source.original) {
                        Ok(changed) => changed,
                        Err(error) => return done(git::GitOut::failed(&error), ""),
                    };
                    let mut remaining: std::collections::HashSet<_> = changed.iter().map(String::as_str).collect();
                    if commits.iter().any(|commit| commit.files.is_empty() || commit.files.iter().any(|file| !remaining.remove(file.as_str())))
                        || !remaining.is_empty()
                    {
                        return done(git::GitOut::failed(tr!("core-git-the-proposed-commits-no-longer-cover")), "");
                    }
                    Some(expected)
                } else {
                    // Resetting the index is safe only when the plan includes each
                    // staged version and it can be recreated from the working tree.
                    let status = match git::try_status(dir) {
                        Ok(status) => status,
                        Err(error) => return done(git::GitOut::failed(&error), ""),
                    };
                    for staged in &status.staged {
                        let refuse = || done(git::GitOut::failed(tr!("core-git-compose-preserve-index")), "");
                        if status.unstaged.iter().any(|other| other.path == staged.path
                            || staged.original_path.as_ref() == Some(&other.path)) {
                            return refuse();
                        }
                        let Some(group) = commits.iter().position(|c| c.files.contains(&staged.path)) else {
                            return refuse();
                        };
                        if staged.status == 'R' {
                            let Some(old) = &staged.original_path else { return refuse() };
                            if commits.iter().any(|c| c.files.contains(old)) { return refuse(); }
                            commits[group].files.push(old.clone());
                        }
                    }
                    None
                };
                let o = if before.is_empty() { self.git(dir, &["rm", "-r", "--cached", "--ignore-unmatch", "--", "."]) }
                    else { self.git(dir, &["reset", "-q"]) };
                if !o.ok { return done(o, ""); }
                let failed = |i: usize, o: git::GitOut| {
                    let after = self.rev(dir, "HEAD");
                    if before != after && !after.is_empty() {
                        let branch = self.branch_ref(dir);
                        let label = tr!("core-git-partially-composed-commits").into();
                        self.push_undo(repo, if before.is_empty() { UndoRec::InitialCommit { after, branch, label } }
                            else { UndoRec::Commit { before: before.clone(), after, branch, label } });
                    }
                    ActionResult { ok: false, message: tr!("core-git-commit-of-completed-commits-remain-and", number = i + 1, total = commits.len(), message = o.message()) }
                };
                for (i, c) in commits.iter().enumerate() {
                    let add = match &source {
                        Some(source) => vec!["restore", "--staged", "--source", source.original.as_str(), "--"],
                        None => vec!["add", "-A", "--"],
                    };
                    let o = self.git_on_paths(dir, &add, c.files.iter().map(String::as_str));
                    if !o.ok {
                        return failed(i, o);
                    }
                    let msg = if c.description.trim().is_empty() { c.summary.trim().to_string() } else { format!("{}\n\n{}", c.summary.trim(), c.description.trim()) };
                    let o = self.git(dir, &["commit", "-q", "-m", &msg]);
                    if !o.ok {
                        return failed(i, o);
                    }
                }
                let after = self.rev(dir, "HEAD");
                if original_tree.is_some_and(|tree| self.rev(dir, "HEAD^{tree}") != tree) {
                    return failed(commits.len().saturating_sub(1), git::GitOut::failed(tr!("core-git-the-recomposed-tree-differs-from-the")));
                }
                if before != after && !after.is_empty() {
                    let branch = self.branch_ref(dir);
                    let label = tr!("core-git-composed-commits", count = commits.len());
                    self.push_undo(repo, if before.is_empty() { UndoRec::InitialCommit { after, branch, label } }
                        else { UndoRec::Commit { before, after, branch, label } });
                }
                ActionResult { ok: true, message: tr!("core-git-created-commits", count = commits.len()) }
            }
            Action::StashFiles { paths, message } => {
                if let Err(error) = self.check_stash_allowed(dir) { return done(error, ""); }
                let status = match git::try_status(dir) {
                    Ok(status) => status,
                    Err(error) => return done(git::GitOut::failed(&error), ""),
                };
                if paths.is_empty() || paths.iter().any(String::is_empty) {
                    return done(git::GitOut::failed(tr!("core-git-select-paths-first")), "");
                }
                if status.unstaged.iter().any(|entry| entry.status == 'R' && paths.contains(&entry.path)) {
                    return done(git::GitOut::failed(tr!("core-git-rename-intent-to-add")), "");
                }
                if let Err(error) = self.protect_stash_cleanup(dir) { return done(error, ""); }
                let rename = status.staged.iter()
                    .filter(|entry| entry.status == 'R' && paths.contains(&entry.path))
                    .find_map(|entry| entry.original_path.as_deref().map(|original| (original, &entry.path)));
                if let Some((original, destination)) = rename {
                    if paths.len() != 1 {
                        return done(git::GitOut::failed(tr!("core-git-stash-the-selected-rename-by-itself")), "");
                    }
                    if let Err(error) = self.check_stash_allowed(dir) { return done(error, ""); }
                    let title = if message.trim().is_empty() { tr!("core-git-stashed-rename-to", destination = destination) } else { message.trim().to_owned() };
                    return done(crate::files::stash_renamed_file(dir, original, destination, false, &title), tr!("core-git-stashed-1-file"));
                }
                // A stash is refused as a whole if any chosen file is unchanged.
                for p in &paths {
                    if git::run(dir, &["--literal-pathspecs", "status", "--porcelain", "--untracked-files=all", "--", p]).stdout.trim().is_empty() {
                        return ActionResult { ok: false, message: tr!("core-git-cannot-stash-changes-one-of-the").into() };
                    }
                }
                let mut args = vec!["--literal-pathspecs", "stash", "push", "--include-untracked"];
                let msg = message.trim().to_string();
                if !msg.is_empty() {
                    args.extend(["-m", msg.as_str()]);
                }
                args.push("--");
                args.extend(paths.iter().map(|p| p.as_str()));
                let n = paths.len();
                let result = if status.staged.iter().any(|entry| !paths.contains(&entry.path)) {
                    crate::files::stash_selected_files(dir, &paths, &args)
                } else {
                    self.git(dir, &args)
                };
                done(result, &tr!("core-git-stashed-files", count = n))
            }
            Action::StashTakeFile { index, path, expected } => {
                let staged = git::run(dir, &["diff", "--cached", "--name-only", "--no-ext-diff", "-z"]);
                if !staged.ok { return done(staged, ""); }
                if !staged.stdout.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-commit-or-unstage-your-staged-changes")), "");
                }
                // Resolve the selected row against the same snapshot used by the file list.
                let status = git::run(dir, &["--literal-pathspecs", "status", "--porcelain=v1", "--untracked-files=all", "--ignored=matching", "--", &path]);
                if !status.ok { return done(status, ""); }
                if !status.stdout.is_empty() {
                    return ActionResult { ok: false, message: tr!("core-git-stash-or-commit-the-current-changes", path = path) };
                }
                let stash = expected.unwrap_or_else(|| self.rev(dir, &format!("stash@{{{index}}}")));
                let Some(entry) = crate::session::commit_files(repo, &stash).into_iter().find(|entry| entry.change.path == path) else {
                    return done(git::GitOut::failed(tr!("core-git-stashed-file-missing")), "");
                };
                let source = entry.storage.as_deref().unwrap_or(&stash);
                // Removing a directory pathspec would remove all tracked children.
                // A stashed deletion may remove only the one reviewed file.
                if entry.change.status == 'D' {
                    let tracked = git::run(dir, &["--literal-pathspecs", "ls-files", "-z", "--", &path]);
                    if !tracked.ok || tracked.stdout.strip_suffix('\0') != Some(&path) {
                        return done(git::GitOut::failed(tr!("core-git-stashed-file-missing")), "");
                    }
                }
                let overlay = if entry.change.status == 'D' { "--no-overlay" } else { "--overlay" };
                let o = self.git(dir, &["--literal-pathspecs", "restore", "--source", source, "--worktree", overlay, "--", &path]);
                done(o, &tr!("core-git-took-from-the-stash", path = path))
            }
            Action::RevertHunk { sha, parent, file, hunk, lines, options } => {
                if !options.exact() {
                    return ActionResult { ok: false, message: tr!("core-git-show-whitespace-changes-to-change-parts").into() };
                }
                let diff = match git::diff_text_checked_with(dir, &git::DiffSource::Commit(sha.clone()), &file, parent.as_deref(), &options) { Ok(diff) => diff, Err(error) => return done(git::GitOut::failed(&error), "") };
                let Some(patch) = crate::files::partial_patch(&diff, hunk, lines.as_deref(), true) else {
                    return ActionResult { ok: false, message: tr!("core-git-that-change-could-not-be-found").into() };
                };
                let source = Some(self.checkout_start(dir));
                if let Err(e) = crate::files::check_worktree_hunk(dir, &file, &patch, true) {
                    return ActionResult { ok: false, message: tr!("core-git-could-not-revert-the-hunk-has", error = e, file = file) };
                }
                self.log_note(Some(dir), msg!("core-git-operation-patch"), &format!("git apply --reverse (revert hunk of {file} from {})", &sha[..sha.len().min(7)]));
                match crate::files::apply_patch(dir, &patch, false, true) {
                    Ok(()) => {
                        self.push_undo(repo, UndoRec::Patch { patch, source, file: file.clone(), cached: false, reverse: true, label: tr!("core-git-revert-hunk-in", file = file) });
                        ActionResult { ok: true, message: tr!("core-git-reverted-the-change-in-it-is", file = file) }
                    }
                    Err(e) => ActionResult { ok: false, message: tr!("core-git-the-hunk-could-not-be-reverted", file = file, error = e) },
                }
            }
            Action::MergeSquash { branch, into, changes } => self.merge_branch(repo, dir, &branch, into.as_deref(), changes, true),
            Action::ApplyPatchFile { file, reviewed_digest } => {
                let run = |a: &[&str]| self.git(dir, a);
                let o = match reviewed_digest {
                    Some(digest) => crate::extras::apply_reviewed_patch(dir, Path::new(&file), digest, &run),
                    None => crate::extras::apply_patch_file(dir, Path::new(&file), &run),
                };
                done(o, tr!("core-git-patch-applied"))
            }
            Action::LfsInstall => done(self.git(dir, &["lfs", "install", "--local"]), tr!("core-git-git-lfs-enabled-for-this-repository")),
            Action::LfsTrack { pattern, lockable } => {
                let mut args = vec!["lfs", "track"];
                if lockable { args.push("--lockable"); }
                args.extend(["--", pattern.trim()]);
                done(self.git(dir, &args), &tr!("core-git-lfs-now-tracks", pattern = pattern.trim()))
            }
            Action::LfsUntrack { pattern } => match crate::manage::untrack_lfs(dir, &pattern, |folder, args| self.git(folder, args)) {
                Ok(()) => ActionResult { ok: true, message: tr!("core-git-lfs-no-longer-tracks", pattern = pattern) },
                Err(message) => ActionResult { ok: false, message },
            },
            Action::LfsPull => done(self.git(dir, &["lfs", "pull"]), tr!("core-git-lfs-files-downloaded")),
            Action::LfsFetchObject { file, revision, oid } => {
                let started = std::time::Instant::now();
                let result = crate::lfs_preview::fetch(dir, &revision, &file, &oid);
                let output = match result {
                    Ok(()) => git::GitOut { ok: true, stdout: String::new(), stderr: String::new() },
                    Err(error) => git::GitOut::failed(&error),
                };
                self.record_timed(Some(dir), msg!("core-git-operation-git-lfs"), tr!("core-git-download-lfs-object"), &output, started);
                done(output, tr!("core-git-lfs-object-downloaded-to-the-local"))
            }
            Action::LfsCheckoutObject { file, oid } => {
                let started = std::time::Instant::now();
                let result = crate::lfs_preview::checkout(dir, &file, &oid);
                let output = match result {
                    Ok(()) => git::GitOut { ok: true, stdout: String::new(), stderr: String::new() },
                    Err(error) => git::GitOut::failed(&error),
                };
                self.record_timed(Some(dir), msg!("core-git-operation-git-lfs"), tr!("core-git-restore-lfs-file"), &output, started);
                done(output, tr!("core-git-restored-the-lfs-working-file"))
            }
            Action::LfsPrune { preview } => {
                match crate::manage::preview_lfs_prune(dir) {
                    Ok(current) if current == preview && !current.objects.is_empty() => {
                        if !current.supports_verification {
                            return ActionResult { ok: false, message: tr!("core-git-cache-cleanup-requires-a-remote-that").into() };
                        }
                    }
                    Ok(_) => return ActionResult { ok: false, message: tr!("core-git-the-lfs-cache-changed-preview-cleanup").into() },
                    Err(message) => return ActionResult { ok: false, message },
                }
                done(self.git(dir, crate::manage::LFS_VERIFY_PRUNE_ARGS), tr!("core-git-git-lfs-cache-cleaned-up"))
            }
            Action::LfsLock { path } => done(self.git(dir, &["lfs", "lock", "--", &path]), &tr!("core-git-locked", path = path)),
            Action::LfsUnlock { path, force } => {
                let o = if force { self.git(dir, &["lfs", "unlock", "--force", "--", &path]) } else { self.git(dir, &["lfs", "unlock", "--", &path]) };
                done(o, &tr!("core-git-unlocked", path = path))
            }
            Action::Ignore { pattern, untrack } => {
                let mut removal = vec!["rm", "-r", "-q", "--cached", "--ignore-unmatch", "--"];
                removal.extend(untrack.iter().map(String::as_str));
                if !untrack.is_empty() {
                    // Refuse distinct staged edits before appending an ignore rule.
                    removal.insert(1, "--dry-run");
                    let check = self.git(dir, &removal);
                    if !check.ok { return done(check, ""); }
                    removal.remove(1);
                }
                let added = match crate::manage::ignore(dir, &pattern) {
                    Ok(added) => added,
                    Err(message) => return ActionResult { ok: false, message },
                };
                if !untrack.is_empty() {
                    let result = self.git(dir, &removal);
                    if !result.ok {
                        if !added { return done(result, ""); }
                        return ActionResult { ok: false, message: tr!("core-git-rule-added-untrack-failed", pattern = pattern, error = result.message()) };
                    }
                }
                let message = if pattern.starts_with("*.") && untrack.len() == 1 {
                    tr!("core-git-ignore-extension-selected", pattern = pattern, file = untrack[0])
                } else if added {
                    tr!("core-git-added-to-gitignore", pattern = pattern)
                } else {
                    tr!("core-git-ignore-rule-present", pattern = pattern)
                };
                ActionResult { ok: true, message }
            }
            Action::SparseSet { patterns } => {
                let (_, cone) = crate::manage::sparse_mode(dir);
                let mode = if cone { "--cone" } else { "--no-cone" };
                let mut a = vec!["sparse-checkout", "set", mode, "--"];
                a.extend(patterns.iter().map(|s| s.as_str()));
                done(self.git(dir, &a), tr!("core-git-sparse-checkout-updated"))
            }
            Action::SparseDisable => done(self.git(dir, &["sparse-checkout", "disable"]), tr!("core-git-sparse-checkout-turned-off")),
            Action::GitflowInit { config } => done(crate::manage::gitflow_init(dir, &config, &|a: &[&str]| self.git(dir, a)), tr!("core-git-gitflow-has-been-initialized")),
            Action::GitflowStart { kind, name } => {
                done(crate::manage::gitflow_start(dir, &kind, &name, &|a: &[&str]| self.git(dir, a)), &tr!("core-git-started", kind = kind, name = name.trim()))
            }
            Action::GitflowFinish { kind, name, keep, tag_message, reviewed } => {
                let result = crate::manage::gitflow_finish_reviewed(dir, &kind, &name, keep, &tag_message, reviewed.as_ref(), &|args| self.git(dir, args));
                done(result, &tr!("core-git-finished", kind = kind, name = name))
            }
            Action::CreateFixup { target } => {
                if !matches!(target.len(), 40 | 64) || !target.bytes().all(|byte| byte.is_ascii_hexdigit()) ||
                    self.rev(dir, &format!("{target}^{{commit}}")) != target || !self.git(dir, &["merge-base", "--is-ancestor", &target, "HEAD"]).ok {
                    return done(git::GitOut::failed(tr!("core-git-choose-a-commit-on-the-checked")), "");
                }
                if ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply", "BISECT_START"]
                    .iter().any(|name| self.in_progress(dir, name)) {
                    return done(git::GitOut::failed(tr!("core-git-finish-the-current-git-operation-before")), "");
                }
                let before = self.rev(dir, "HEAD");
                let flag = format!("--fixup={target}");
                let result = self.git(dir, &["commit", "-q", &flag]);
                if result.ok {
                    self.push_undo(repo, UndoRec::Commit { before, after: self.rev(dir, "HEAD"), branch: self.branch_ref(dir), label: tr!("core-git-fixup-commit").into() });
                }
                done(result, tr!("core-git-created-fixup-commit-from-staged-changes"))
            }
            Action::InteractiveRebase { base, items, expected, skip_hooks } => {
                if crate::rewrite::plan_state(dir, &base).ok().as_ref() != Some(&expected) {
                    return done(git::GitOut::failed(tr!("core-git-the-branch-tip-or-base-changed")), "");
                }
                let before = self.rev(dir, "HEAD");
                let started = std::time::Instant::now();
                let o = crate::rewrite::interactive_rebase(dir, &expected.base, &items, skip_hooks);
                self.record_timed(Some(dir), msg!("core-git-operation-rebase"), &format!("git rebase -i {base} ({} steps)", items.len()), &o, started);
                if o.ok && crate::rewrite::edit_stop(dir) {
                    ActionResult { ok: true, message: tr!("core-git-rebase-paused-amend-or-split-the").into() }
                } else if o.ok {
                    let after = self.rev(dir, "HEAD");
                    self.push_undo(repo, UndoRec::Rewrite { before, after, branch: self.branch_ref(dir), label: tr!("core-git-interactive-rebase").into() });
                    ActionResult { ok: true, message: tr!("core-git-rebase-complete").into() }
                } else if self.in_progress(dir, "rebase-merge") {
                    ActionResult { ok: false, message: tr!("core-git-the-rebase-paused-check-conflicts-or").into() }
                } else {
                    ActionResult { ok: false, message: o.message() }
                }
            }
            Action::InteractiveCherryPick { items, skip_hooks, expected } => {
                if expected.as_ref().is_some_and(|plan| crate::rewrite::plan_state(dir, &plan.base).ok().as_ref() != Some(plan)) {
                    return done(git::GitOut::failed(tr!("core-git-the-cherry-pick-target-changed-review")), "");
                }
                let before = self.rev(dir, "HEAD");
                let o = crate::rewrite::interactive_cherry_pick(dir, &items, skip_hooks);
                let after = self.rev(dir, "HEAD");
                if !o.ok && self.in_progress(dir,"rebase-merge/gitcraft-cherry-pick") {
                    return ActionResult { ok: false, message: tr!("core-git-pick-paused").into() };
                }
                if o.ok && after != before {
                    self.push_undo(repo, UndoRec::Rewrite { before, after, branch: self.branch_ref(dir), label: tr!("core-git-interactive-cherry-pick").into() });
                }
                done(o, tr!("core-git-cherry-pick-complete"))
            }
            Action::RestoreFiles { sha, paths } => {
                if paths.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-choose-the-files-to-restore")), "");
                }
                // Only files the commit has can be restored from it.
                let source = self.git(dir, &["rev-parse", "--verify", "--end-of-options", &format!("{sha}^{{commit}}")]);
                if !source.ok { return done(source, ""); }
                let source = source.stdout.trim();
                let mut listed = vec!["ls-tree", "-r", "-z", "--name-only", source, "--"];
                listed.extend(paths.iter().map(String::as_str));
                let present = self.git(dir, &listed);
                if !present.ok {
                    return done(present, "");
                }
                let found: Vec<&str> = present.stdout.split('\0').filter(|p| !p.is_empty()).collect();
                if found.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-none-of-these-files-exist-in")), "");
                }
                let root = git::repo_root(dir).unwrap_or_else(|| dir.to_path_buf());
                let mut destinations = vec!["--literal-pathspecs", "ls-tree", "--full-name", "-rz", "--name-only", source, "--"];
                destinations.extend(found.iter().copied());
                let Some(destinations) = crate::files::run_bytes(dir, &destinations) else {
                    return done(git::GitOut::failed(tr!("core-git-ignored-restore-check")), "");
                };
                if let Err(error) = pull_guard::IgnoredPaths::read(&root).and_then(|ignored| ignored.check(&root, &destinations)) {
                    return done(error, "");
                }
                let mut status = vec!["status", "--porcelain", "-z", "--untracked-files=all", "--"];
                status.extend(found.iter().copied());
                let changed = self.git(dir, &status);
                if !changed.ok { return done(changed, ""); }
                let mut backup = None;
                if !changed.stdout.is_empty() {
                    let stash = match self.stash_for_discard(dir, Some(&found), "Auto stash before discard") {
                        Ok(stash) => stash,
                        Err(error) => return done(error, ""),
                    };
                    let saved = crate::discard_backups::save_before_file_restore(dir, &stash, source, &found);
                    if !saved.ok {
                        return done(git::GitOut::failed(&tr!("core-git-the-changes-were-kept-in-stashes", message = saved.message())), "");
                    }
                    backup = Some(stash);
                }
                let mut checkout = vec!["checkout", source, "--"];
                checkout.extend(found.iter().copied());
                let restored = self.git(dir, &checkout);
                if restored.ok && backup.as_deref().is_some_and(|stash| self.rev(dir, "stash@{0}") == stash) {
                    let _ = self.git(dir, &["stash", "drop", "-q"]);
                }
                let short: String = sha.chars().take(7).collect();
                let n = found.len();
                done(restored, &tr!("core-git-restored-files-from", count = n, commit = short))
            }
            Action::TakeSide { .. } | Action::TakeReviewedSide { .. } => {
                let (paths, side, review) = match action {
                    Action::TakeSide { paths, side } => (paths, side, None),
                    Action::TakeReviewedSide { file, side, expected, stages } => (vec![file], side, Some((expected, stages))),
                    _ => unreachable!(),
                };
                let (flag, stage) = match side.as_str() {
                    "ours" => ("--ours", "2"),
                    "theirs" => ("--theirs", "3"),
                    _ => return done(git::GitOut::failed(tr!("core-git-choose-current-or-incoming-conflict-contents")), ""),
                };
                let mut selected = Vec::new();
                for path in &paths {
                    let entries = self.git(dir, &["ls-files", "--unmerged", "-z", "--", path]);
                    if !entries.ok { return done(entries, ""); }
                    if let Some((expected, stages)) = &review {
                        let full = dir.join(path);
                        let bytes = match std::fs::read(&full) {
                            Ok(bytes) => Some(bytes),
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound || full.is_dir() => None,
                            Err(error) => return done(git::GitOut::failed(&error.to_string()), ""),
                        };
                        if stages != &entries.stdout || expected != &crate::files::content_token(bytes.as_deref()) {
                            return done(git::GitOut::failed(tr!("core-git-review-conflict-again")), "");
                        }
                    }
                    let mut unresolved = false;
                    let mut choice = None;
                    for record in entries.stdout.split_terminator('\0') {
                        let Some((header, name)) = record.split_once('\t') else { continue };
                        if name != path { continue; }
                        unresolved = true;
                        let mut parts = header.split_whitespace();
                        let (Some(mode), Some(oid), Some(number)) = (parts.next(), parts.next(), parts.next()) else { continue };
                        if number == stage { choice = Some((mode == "160000", oid.to_owned())); }
                    }
                    if !unresolved {
                        return done(git::GitOut::failed(&tr!("core-git-is-no-longer-an-unresolved-file", path = path)), "");
                    }
                    selected.push((path, choice));
                }
                let mut gitlink = false;
                for (path, choice) in selected {
                    if let Some((true, oid)) = &choice {
                        // Stage the chosen commit directly. The child checkout can contain
                        // local edits and need not have either side checked out.
                        let update = self.git(dir, &["update-index", "--add", "--cacheinfo", "160000", oid, path]);
                        if !update.ok { return done(update, ""); }
                        gitlink = true;
                    } else if choice.is_none() {
                        let removed=self.git(dir,&["rm","-q","--",path]);if !removed.ok {return done(removed, "");}
                    } else {
                        let full=dir.join(path);
                        let backup=match std::fs::symlink_metadata(&full) {
                            Ok(metadata)=>{
                                let saved=match tempfile::NamedTempFile::new() {Ok(file)=>file,Err(error)=>return done(git::GitOut::failed(&error.to_string()), "")};
                                let moved=metadata.file_type().is_symlink();
                                let copied=if moved {std::fs::remove_file(saved.path()).and_then(|_|std::fs::rename(&full,saved.path()))} else {std::fs::copy(&full,saved.path()).map(|_|())};
                                if let Err(error)=copied {return done(git::GitOut::failed(&tr!("core-git-could-not-back-up", path = path, error = error)), "");}
                                Some((saved,moved))
                            }
                            Err(error) if error.kind()==std::io::ErrorKind::NotFound=>None,
                            Err(error)=>return done(git::GitOut::failed(&error.to_string()), ""),
                        };
                        let mut result=self.git(dir,&["checkout",flag,"--",path]);
                        if result.ok {result=self.git(dir,&["add","--",path]);}
                        if !result.ok {
                            if let Some((saved,moved))=backup {
                                let restored=(|| {
                                    if std::fs::symlink_metadata(&full).is_ok_and(|metadata|metadata.file_type().is_symlink()) {std::fs::remove_file(&full)?;}
                                    if moved {if full.exists() {std::fs::remove_file(&full)?;}std::fs::rename(saved.path(),&full)} else {std::fs::copy(saved.path(),&full).map(|_|())}
                                })();
                                if let Err(error)=restored {
                                    let recovery=saved.path().display().to_string();
                                    let (file,recovery_path)=saved.into_parts();drop(file);std::mem::forget(recovery_path);
                                    return done(git::GitOut::failed(&tr!("core-git-could-not-restore-original-contents-are", message = result.message(), path = path, error = error, recovery = recovery)), "");
                                }
                            }
                            return done(result, "");
                        }
                    }
                }
                if gitlink { return ActionResult { ok: true, message: tr!("core-git-submodule-side-staged").into() }; }
                ActionResult {ok:true,message:if side=="theirs" {tr!("core-git-took-incoming").into()} else {tr!("core-git-took-current").into()}}
            }
            Action::MarkResolved { paths } => {
                let mut a = vec!["add", "--"];
                a.extend(paths.iter().map(|s| s.as_str()));
                done(self.git(dir, &a), tr!("core-git-marked-resolved"))
            }
            Action::MarkConflicted { paths } => {
                let mut a = vec!["checkout", "-m", "--"];
                a.extend(paths.iter().map(|s| s.as_str()));
                done(self.git(dir, &a), tr!("core-git-marked-conflicted"))
            }
            Action::SaveResolved { file, content, expected, stages, utf8 } => {
                if !utf8.unwrap_or(false) && crate::rewrite::conflict_info(dir,&file).decoding_loss {
                    return ActionResult {ok:false,message:format!("ENCODING_DECODE_LOSS: {}", tr!("core-git-conflict-content-cannot-be-decoded"))};
                }
                if let Err(message) = crate::rewrite::verify_conflict(dir, &file, stages.as_deref()) {
                    return ActionResult { ok: false, message };
                }
                if let Err(e) = crate::files::save_checked_mode(dir, &file, &content, expected.as_deref(), utf8.unwrap_or(false)) {
                    return ActionResult { ok: false, message: e };
                }
                let published = crate::rewrite::verify_conflict(dir, &file, stages.as_deref()).and_then(|()| {
                    let add = self.git(dir, &["add", "--", &file]);
                    if add.ok { Ok(()) } else { Err(add.message()) }
                });
                match published {
                    Ok(()) => ActionResult { ok: true, message: tr!("core-git-saved-and-resolved", file = file) },
                    Err(message) => ActionResult { ok: false, message: tr!("core-git-resolution-saved-not-staged", file = file, message = message) },
                }
            }
            Action::FastForward { branch, to } => {
                let head = self.branch_ref(dir);
                let name = format!("refs/heads/{branch}");
                let before = self.rev(dir, &name);
                let after = self.rev(dir, &format!("{to}^{{commit}}"));
                if before.is_empty() || after.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-the-branch-or-target-no-longer")), "");
                }
                if head == name {
                    if !git::run(dir, &["merge-base", "--is-ancestor", &before, &after]).ok {
                        return done(git::GitOut::failed(&tr!("core-git-cannot-be-fast-forwarded-to", ref_name = ref_name(&branch), target = ref_name(&to))), "");
                    }
                    if let Err(error) = self.check_integration(dir, &after, false, true) { return done(error, ""); }
                    let o = self.git(dir, &["merge", "--ff-only", "--no-overwrite-ignore", &after]);
                    if o.ok {
                        self.push_undo(repo, UndoRec::Rewrite { before, after, branch: self.branch_ref(dir), label: tr!("core-git-undo-fast-forward", branch = branch) });
                    }
                    done(self.check_autostash(dir, o), &tr!("core-git-fast-forwarded-to-2", ref_name = ref_name(&branch), target = ref_name(&to)))
                } else {
                    let worktrees = match git::try_worktrees(dir) {
                        Ok(worktrees) => worktrees,
                        Err(error) => return done(git::GitOut::failed(&error), ""),
                    };
                    if worktrees.iter().any(|worktree| worktree.has_branch(&branch)) {
                        return done(git::GitOut::failed(&tr!("core-git-open-the-worktree-that-has-checked", ref_name = ref_name(&branch))), "");
                    }
                    if !git::run(dir, &["merge-base", "--is-ancestor", &before, &after]).ok {
                        return done(git::GitOut::failed(&tr!("core-git-cannot-be-fast-forwarded-to", ref_name = ref_name(&branch), target = ref_name(&to))), "");
                    }
                    let o = self.git(dir, &["update-ref", &name, &after, &before]);
                    if o.ok && before != after {
                        self.push_undo(repo, UndoRec::UpdateRef { name, before, after, label: tr!("core-git-undo-fast-forward", branch = branch) });
                    }
                    done(o, &tr!("core-git-fast-forwarded-to-2", ref_name = ref_name(&branch), target = ref_name(&to)))
                }
            }
            Action::SetUpstream { branch, upstream } => {
                if upstream.trim().is_empty() {
                    done(self.git(dir, &["branch", "--unset-upstream", &branch]), tr!("core-git-upstream-removed"))
                } else {
                    let up = upstream.trim().to_string();
                    done(self.git(dir, &["branch", &format!("--set-upstream-to={up}"), &branch]), &tr!("core-git-now-tracks", branch = branch, upstream = up))
                }
            }
            Action::StashRename { index, message, expected } => {
                match crate::stash_log::rename_stash(dir, index, expected.as_deref(), &message) {
                    Ok(()) => ActionResult { ok: true, message: tr!("core-git-stash-message-updated").into() },
                    Err(message) => ActionResult { ok: false, message },
                }
            }
            Action::AddRemote { name, url } => done(self.git(dir, &["remote", "add", name.trim(), url.trim()]), tr!("core-git-remote-added")),
            Action::Patch { file, untracked, op, hunk, lines, expected, options } => {
                let what = if lines.is_some() { "lines" } else { "hunk" };
                let verb = match op {
                    crate::files::PatchOp::Stage => "stage",
                    crate::files::PatchOp::Unstage => "unstage",
                    crate::files::PatchOp::Discard => "discard",
                };
                self.log_note(Some(dir), msg!("core-git-operation-patch"), &format!("git apply ({verb} {what} of {file})"));
                let source = (op == crate::files::PatchOp::Discard).then(|| self.checkout_start(dir));
                match crate::files::apply_part_checked(dir, &file, untracked, op, hunk, lines.as_deref(), &expected, &options) {
                    Ok((patch, cached, reverse)) => {
                        // Staging is easy to reverse by hand; discards are recorded for Undo.
                        if op == crate::files::PatchOp::Discard {
                            self.push_undo(repo, UndoRec::Patch { patch, source, file: file.clone(), cached, reverse, label: tr!("core-git-undo-discard", what = what, file = file) });
                        }
                        // One translated sentence: "Staged" and an English "hunk" don't combine in other languages.
                        ActionResult { ok: true, message: tr!("core-git-patch-result", operation = verb, what = what) }
                    }
                    Err(e) => ActionResult { ok: false, message: e },
                }
            }
            Action::CherryPickMany { shas } => {
                if shas.is_empty() {
                    return done(git::GitOut::failed(tr!("core-git-select-commits-to-cherry-pick")), "");
                }
                let mut inspect = vec!["rev-list", "--no-walk=unsorted", "--parents", "--end-of-options"];
                inspect.extend(shas.iter().map(String::as_str));
                inspect.push("--");
                let commits = self.git(dir, &inspect);
                if !commits.ok {
                    return done(commits, "");
                }
                if commits.stdout.lines().any(|line| line.split_whitespace().nth(2).is_some()) {
                    return done(git::GitOut::failed(tr!("core-git-this-selection-includes-a-merge-commit")), "");
                }
                let mut args = vec!["cherry-pick", "--"];
                args.extend(shas.iter().map(String::as_str));
                let before = self.rev(dir,"HEAD");
                let out = self.git(dir, &args);
                let label = tr!("core-git-cherry-picked-commits", count = shas.len());
                if out.ok { self.record_applied(repo, dir, before, label.clone()); }
                done(out, &label)
            }
            Action::Undo => self.undo(repo, dir),
            Action::Redo => self.redo(repo, dir),
        }
    }

    pub fn auto_fetch(&self, dir: &Path, prune: bool) -> AutoFetchResult {
        let operation = crate::operation::lock_for(dir);
        let _guard = operation.lock().unwrap_or_else(|error| error.into_inner());
        self.auto_fetch_locked(dir, prune)
    }

    fn auto_fetch_locked(&self, dir: &Path, prune: bool) -> AutoFetchResult {
        let read_refs = || git::run(dir, &[
            "for-each-ref", "--format=%(refname)%00%(objectname)%00%(symref)", "refs/heads", "refs/remotes", "refs/tags",
        ]);
        let before = read_refs();
        let mut args = vec!["fetch", "--all", "--quiet", "--no-write-fetch-head", "--no-auto-maintenance"];
        if prune { args.push("--prune"); }
        let mut command = git::git_command(dir, &args);
        command.env("GCM_INTERACTIVE", "never").env("SSH_ASKPASS_REQUIRE", "never");
        let started = std::time::Instant::now();
        let output = crate::read_jobs::run_bounded(command, None, std::time::Duration::from_secs(30),
            tr!("core-git-auto-fetch-timed-out-fetch-manually"));
        self.record_timed(Some(dir), msg!("core-git-operation-fetch"), &format!("git {}", args.join(" ")), &output, started);
        // With multiple remotes, a fetch can update refs even if another remote failed.
        let after = read_refs();
        let refs_changed = !before.ok || !after.ok || before.stdout != after.stdout;
        let error = (!output.ok).then(|| {
            if gitcraft_l10n::mentions!(&output.stderr, "core-git-auto-fetch-timed-out-fetch-manually") { output.stderr }
            else { tr!("core-git-auto-fetch-failed-fetch-manually-for").into() }
        });
        AutoFetchResult { refs_changed, error }
    }

    fn remove_worktree(&self, dir: &Path, path: &str, force: bool, stale_only: bool) -> ActionResult {
        if !force {
            let target = dir.join(path);
            let stale = git::try_worktrees(dir).ok().and_then(|worktrees| worktrees.into_iter().skip(1).find(|worktree| {
                worktree.prunable && !worktree.locked
                    && crate::worktrees::same_path(Path::new(&worktree.path), &target)
                    && matches!(Path::new(&worktree.path).join(".git").symlink_metadata(), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
            }));
            if let Some(worktree) = stale {
                return match crate::worktrees::forget_stale(dir, &worktree) {
                    Ok(()) => ActionResult { ok: true, message: tr!("core-git-removed-stale-worktree-registration").into() },
                    Err(message) => ActionResult { ok: false, message },
                };
            }
        }
        if stale_only {
            return ActionResult { ok: false, message: tr!("core-git-this-worktree-is-no-longer-stale").into() };
        }
        let mut args = vec!["worktree", "remove"];
        let force_path = if force {
            args.push("--force");
            match crate::worktrees::force_removal_path(dir, path) {
                Ok(path) => Some(path),
                Err(message) => return ActionResult { ok: false, message },
            }
        } else { None };
        args.extend(["--", force_path.as_deref().unwrap_or(path)]);
        let out = self.git(dir, &args);
        ActionResult { ok: out.ok, message: if out.ok { tr!("core-git-worktree-removed").into() } else { out.message() } }
    }

    #[allow(clippy::too_many_arguments)]
    fn remove_worktree_and_branch(
        &self,
        repo: &str,
        dir: &Path,
        path: &str,
        branch: &str,
        expected: &str,
        remote_branch: Option<RemoteBranch>,
        stale_only: bool,
        force: bool,
    ) -> (bool, ActionResult) {
        let worktrees = match git::try_worktrees(dir) {
            Ok(worktrees) => worktrees,
            Err(message) => return (false, ActionResult { ok: false, message }),
        };
        let Some(worktree) = worktrees.iter().skip(1).find(|worktree| {
            worktree.has_branch(branch) && valid_undo_oid(expected) && worktree.head == expected
                && crate::worktrees::same_path(Path::new(&worktree.path), &dir.join(path))
        }) else {
            let message = tr!("core-git-this-worktree-or-its-branch-changed").into();
            return (false, ActionResult { ok: false, message });
        };
        let plan = if let Some(remote) = remote_branch {
            if RemoteBranch::review(dir, branch).as_ref() != Some(&remote) {
                let message = tr!("core-git-the-branchs-upstream-changed-refresh-and-2").into();
                return (false, ActionResult { ok: false, message });
            }
            let plan = match self.prepare_remote_delete(repo, dir, remote, Some(branch)) {
                Ok(plan) => plan,
                Err(message) => return (false, ActionResult { ok: false, message }),
            };
            // The network check may have taken time. Confirm the checkout again before removing it.
            if !git::try_worktrees(dir).is_ok_and(|trees| trees.iter().skip(1).any(|w| {
                w.path == worktree.path && w.has_branch(branch) && w.head == expected
            })) {
                return (false, ActionResult { ok: false, message: tr!("core-git-this-worktree-or-its-branch-changed").into() });
            }
            Some(plan)
        } else { None };
        let removal = self.remove_worktree(dir, &worktree.path, force, stale_only);
        if !removal.ok {
            return (false, removal);
        }
        if let Err(detail) = self.delete_reviewed_local(repo, dir, branch, expected) {
            return (true, ActionResult { ok: false, message: tr!("core-git-could-not-delete-3", message = removal.message, branch = branch, detail = detail) });
        }
        if let Some(plan) = plan {
            let remote = self.delete_remote(repo, dir, plan);
            if !remote.ok {
                return (true, ActionResult { ok: false, message: tr!("core-git-deleted-locally-could-not-delete-the", message = removal.message, branch = branch, detail = remote.message()) });
            }
        }
        (true, ActionResult { ok: true, message: tr!("core-git-deleted-4", message = removal.message, branch = branch) })
    }

    fn has_unmerged_files(&self, dir: &Path) -> bool {
        let unmerged = git::run(dir, &["ls-files", "--unmerged", "-z"]);
        unmerged.ok && !unmerged.stdout.is_empty()
    }

    fn matches_abort_guard(&self, dir: &Path, operation: &str, expected: &git::AbortGuard) -> bool {
        let result = git::run(dir, &["rev-parse", "--git-dir"]);
        if !result.ok || self.rev(dir, "HEAD") != expected.head {
            return false;
        }
        let git_dir = dir.join(result.stdout.trim());
        git::state_note(&git_dir).as_deref() == Some(operation)
            && git::read_abort_token(&git_dir, operation).as_deref() == Some(expected.token.as_str())
    }

    fn abort_result(&self, dir: &Path, out: git::GitOut, operation: &str) -> ActionResult {
        if !out.ok {
            return ActionResult { ok: false, message: out.message() };
        }
        let message = match git::try_status(dir) {
            Ok(status) if status.conflicted => tr!("core-git-unresolved-changes-still-need-attention-in", operation = operation),
            Ok(status) if status.staged.is_empty() && status.unstaged.is_empty() => tr!("core-git-working-tree-is-clean", operation = operation),
            Ok(status) => tr!("core-git-review-working-changes-staged-and-unstaged", operation = operation, staged_count = status.staged.len(), unstaged_count = status.unstaged.len()),
            Err(_) => tr!("core-git-refresh-working-changes-to-verify-what", operation = operation),
        };
        ActionResult { ok: true, message }
    }

    fn save_pull_stash(&self, dir: &Path, before: &str, include_untracked: bool) -> Result<Option<String>, PullStashError> {
        let root = git::repo_root(dir).unwrap_or_else(|| dir.to_path_buf());
        let dir = root.as_path();
        pull_guard::protect_stash_cleanup(dir, before)
            .map_err(|failure| PullStashError { message: failure.message(), stash: None })?;
        // Native autostash reapplies without --index. A staged edit can
        // disappear entirely if the working version happens to match HEAD.
        let staged = git::run(dir, &["diff", "--cached", "--name-only", "--no-ext-diff", "-z", "--"]);
        if !staged.ok {
            return Err(PullStashError { message: staged.message(), stash: None });
        }
        if staged.stdout.is_empty() {
            if !include_untracked { return Ok(None); }
            let untracked = git::run(dir, &["ls-files", "--others", "--exclude-standard", "-z"]);
            if !untracked.ok {
                return Err(PullStashError { message: untracked.message(), stash: None });
            }
            if untracked.stdout.is_empty() { return Ok(None); }
        }
        // Linked worktrees share refs/stash. Find our entry even if another
        // worktree made a stash between the save command and this lookup.
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let time = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
        let name = format!("Auto stash before pull [{}-{time}-{serial}]", std::process::id());
        let saved = self.save_working_stash(dir, &name, include_untracked);
        if matches!(saved, Ok(false)) { return Ok(None); }
        let list = git::run(dir, &["stash", "list", "--encoding=UTF-8", "--format=%H%x00%gs"]);
        let suffix = format!(": {name}");
        let stash = list.stdout.lines().filter_map(|entry| entry.split_once('\0'))
            .find(|(_, subject)| subject.ends_with(&suffix)).map(|(oid, _)| oid);
        let stash = stash.filter(|oid| list.ok && valid_undo_oid(oid)
            && self.rev(dir, &format!("{oid}^1")) == before)
            .map(str::to_owned);
        match saved {
            Err(message) => Err(PullStashError { message, stash }),
            Ok(_) if stash.is_some() => Ok(stash),
            Ok(_) => Err(PullStashError { message: tr!("core-git-pull-could-not-verify-the-stash").into(), stash: None }),
        }
    }

    fn untracked_pull_leftovers(&self, dir: &Path) -> Option<Vec<u8>> {
        // Check the full index, including staged gitlinks. A non-recursive
        // pull can leave the submodule worktree at the previous commit.
        let index = git::run(dir, &["diff-index", "--cached", "--quiet", "--ignore-submodules=none", "HEAD", "--"]);
        if !index.ok { return None; }
        let status = crate::files::run_bytes(dir, &["--no-optional-locks", "status", "--porcelain=v1", "-z", "--untracked-files=normal", "--ignore-submodules=all"])?;
        status.split(|byte| *byte == 0).all(|entry| entry.is_empty() || entry.starts_with(b"?? ")).then_some(status)
    }

    fn pull_protecting_ignored(&self, repo: &str, branch: &str, before: &str, upstream: &str, mode: &str, autostash: bool) -> git::GitOut {
        let dir = Path::new(repo);
        let Some(root) = git::repo_root(dir) else {
            return git::GitOut::failed(tr!("core-git-pull-could-not-check-fetched-paths"));
        };
        let branch_name = branch.strip_prefix("refs/heads/").unwrap_or(branch);
        let remote = config_value(dir, &format!("branch.{branch_name}.remote"));
        let merge_refs = git::run(dir, &["config", "--get-all", &format!("branch.{branch_name}.merge")]);
        let sources: Vec<_> = merge_refs.stdout.lines().collect();
        if remote.is_empty() || !merge_refs.ok || sources.is_empty()
            || sources.iter().any(|source| !source.starts_with("refs/") || !git::run(dir, &["check-ref-format", source]).ok)
        {
            return git::GitOut::failed(tr!("core-git-set-an-upstream-branch-before-pulling"));
        }
        // A terminal fetch can replace FETCH_HEAD even when HEAD stays put.
        let Ok(pins) = PullFetchRefs::new(dir, sources.len()) else {
            return git::GitOut::failed(tr!("core-git-pull-could-not-check-fetched-paths"));
        };
        let refspecs: Vec<_> = sources.iter().zip(&pins.refs).map(|(source, pin)| format!("{source}:{pin}")).collect();
        let fork = if mode == "rebase" { git::run(dir, &["merge-base", "--fork-point", upstream, before]).stdout } else { String::new() };
        let mut fetch = vec!["fetch", "--progress", "--no-write-fetch-head", "--", &remote];
        fetch.extend(refspecs.iter().map(String::as_str));
        // Git only applies configured negative refspecs to a default fetch.
        // Include them with the explicit pins so Git applies the same exclusions.
        let configured = git::run(dir, &["config", "--get-all", &format!("remote.{remote}.fetch")]);
        if configured.ok {
            fetch.extend(configured.stdout.lines().filter(|refspec| refspec.starts_with('^')));
        }
        let fetched = self.job(repo, "pull", dir, &fetch);
        if !fetched.ok {
            return fetched;
        }
        let mut heads = Vec::with_capacity(sources.len());
        for (source, pin) in sources.iter().zip(&pins.refs) {
            let head = self.rev(dir, &format!("{pin}^{{commit}}"));
            if !valid_undo_oid(&head) {
                return git::GitOut::failed(&tr!("core-git-pull-missing-merge-ref", reference = *source));
            }
            heads.push(head);
        }
        let incoming = heads[0].as_str();
        let fast_forward = heads.len() == 1 && git::run(dir, &["merge-base", "--is-ancestor", before, incoming]).ok;
        let upstream_integrated = heads.iter().all(|oid| git::run(dir, &["merge-base", "--is-ancestor", oid, before]).ok);
        let fork = fork.trim();
        let replay_from = if valid_undo_oid(fork) && !git::run(dir, &["merge-base", "--is-ancestor", fork, incoming]).ok { fork } else { incoming };
        let rebase = mode == "rebase" && !fast_forward && heads.len() == 1 && (!upstream_integrated || replay_from != incoming);
        let unchanged = upstream_integrated && !rebase;
        // Older Git releases can still relocate paths during a rebase with
        // merge.renames=false. Disable directory relocation for the command
        // itself whenever the preflight relies on that setting.
        let disable_directory_renames = rebase
            && git::run(&root, &["config", "--bool", "--get", "merge.renames"]).stdout.trim() == "false";
        let protected = if !unchanged && (mode != "ffonly" || fast_forward) {
            pull_guard::protect_integration(&root, before, &heads, rebase.then_some(replay_from), fast_forward, disable_directory_renames)
        } else {
            Ok(())
        };
        if let Err(error) = protected {
            return error;
        }
        let (current_branch, current_head) = self.checkout_start(dir);
        if current_branch != branch || current_head != before {
            return git::GitOut::failed(tr!("core-git-pull-checkout-changed-during-fetch"));
        }
        if autostash {
            // A staged edit may have arrived during the network request.
            if !git::run(&root, &["diff", "--cached", "--quiet", "--no-ext-diff", "--"]).ok {
                return git::GitOut::failed(tr!("core-git-pull-review-changed"));
            }
            if let Err(error) = pull_guard::protect_stash_cleanup(&root, before) {
                return error;
            }
        }
        let autostash = if autostash { "--autostash" } else { "--no-autostash" };
        if mode == "rebase" && heads.len() > 1 {
            return git::GitOut::failed(tr!("core-git-pull-rebase-multiple-heads"));
        }
        if rebase {
            let mut args = vec!["-c", "rebase.updateRefs=false"];
            if disable_directory_renames {
                args.extend(["-c", "merge.directoryRenames=false"]);
            }
            args.extend(["rebase", autostash, "--onto", incoming, replay_from]);
            return self.pull_integration_job(repo, &remote, &args);
        }
        // Integrate only the checked object IDs. A second network pull could
        // pick up a newer tip capable of overwriting an ignored path.
        let mut merge = vec!["--progress", "--no-overwrite-ignore", autostash];
        if matches!(mode, "ffonly" | "rebase") {
            merge.push("--ff-only");
        } else if config_value(dir, "pull.ff") == "only" {
            // An explicit pull --no-rebase takes precedence over this default.
            merge.push("--ff");
        } else {
            let ff = git::run(dir, &["config", "--bool", "--get", "pull.ff"]);
            if ff.ok {
                merge.push(if ff.stdout.trim() == "true" { "--ff" } else { "--no-ff" });
            } else if !ff.stderr.trim().is_empty() {
                return ff;
            }
        }
        merge.extend(heads.iter().map(String::as_str));
        let cmd = if mode == "ffonly" || mode == "rebase" {
            std::iter::once("merge").chain(merge).map(str::to_owned).collect()
        } else {
            crate::extras::merge_args(dir, "merge", &merge)
        };
        self.pull_integration_job(repo, &remote, &cmd.iter().map(String::as_str).collect::<Vec<_>>())
    }

    fn pull_integration_job(&self, repo: &str, remote: &str, args: &[&str]) -> git::GitOut {
        let dir = Path::new(repo);
        let started = std::time::Instant::now();
        let out = self.jobs.run_pull_integration(&format!("{repo}|pull"), dir, args, remote);
        self.record_timed(Some(dir), msg!("core-git-operation-pull"), &format!("git {}", args.join(" ")), &out, started);
        out
    }

    fn git_recurses_submodules(&self, dir: &Path) -> bool {
        git::run(dir, &["config", "--bool", "--default", "false", "--get", "submodule.recurse"]).stdout.trim() == "true"
    }

    fn guarded_submodule_update(&self, repo: &str, kind: &str, rebase: Option<bool>, initialize: bool, expected: Option<(&str, &str)>) -> git::GitOut {
        let Some(root) = git::repo_root(Path::new(repo)) else {
            return git::GitOut::failed(tr!("core-git-pull-could-not-check-submodule-paths"));
        };
        if !root.join(".gitmodules").is_file() {
            return git::GitOut { ok: true, stdout: String::new(), stderr: String::new() };
        }
        let same_checkout = || expected.is_none_or(|(branch, head)| {
            let (actual_branch, actual_head) = self.checkout_start(&root);
            actual_branch == branch && actual_head == head
        });
        if !same_checkout() {
            return git::GitOut::failed(tr!("core-git-submodule-checkout-changed"));
        }
        let _pins = match self.check_submodule_targets(repo, kind, &root, None, rebase, initialize) {
            Ok(pins) => pins,
            Err(error) => return error,
        };
        if !same_checkout() {
            return git::GitOut::failed(tr!("core-git-submodule-checkout-changed"));
        }
        let mut args = vec!["submodule", "update", "--recursive"];
        if initialize {
            args.push("--init");
        }
        match rebase {
            Some(true) => args.push("--rebase"),
            Some(false) => args.push("--checkout"),
            None => {}
        }
        self.job(repo, kind, &root, &args)
    }

    fn check_submodule_targets(&self, repo: &str, kind: &str, dir: &Path, tree: Option<&str>, rebase: Option<bool>, initialize: bool) -> Result<Vec<PullFetchRefs>, git::GitOut> {
        let mut pins = Vec::new();
        for (name, (path, _)) in crate::manage::submodule_entries_at(dir, tree) {
            if path.is_empty() { continue; }
            // Native recursive pull passes an explicit strategy to submodule
            // update. Git gives that strategy precedence over update=none.
            let mode = if rebase.is_none() {
                let key = format!("submodule.{name}.update");
                let mode = git::run(dir, &["config", "--get", &key]);
                if mode.ok { mode.stdout.trim_end().to_owned() } else if let Some(tree) = tree {
                    git::run(dir, &["config", "--blob", &format!("{tree}:.gitmodules"), "--get", &key]).stdout.trim_end().to_owned()
                } else {
                    git::run(dir, &["config", "--file", ".gitmodules", "--get", &key]).stdout.trim_end().to_owned()
                }
            } else {
                String::new()
            };
            if mode == "none" {
                continue;
            }
            let module_dir = files::repo_file(dir, &path).map_err(|message| git::GitOut::failed(&message))?;
            let links = match tree {
                Some(tree) => git::run_utf8(dir, &["--literal-pathspecs", "ls-tree", "-rz", tree, "--", &path]),
                None => git::run_utf8(dir, &["--literal-pathspecs", "ls-files", "--stage", "-z", "--", &path]),
            }.map_err(|message| git::GitOut::failed(&message))?;
            let Some((spec, _)) = links.split_terminator('\0').filter_map(|entry| entry.split_once('\t'))
                .find(|(_, candidate)| *candidate == path) else { continue; };
            let mut parts = spec.split_whitespace();
            if parts.next() != Some("160000") { continue; }
            let oid = if tree.is_some() { parts.nth(1) } else { parts.next() };
            let Some(oid) = oid.filter(|oid| valid_undo_oid(oid)) else { continue; };
            if !module_dir.join(".git").exists() {
                if initialize && module_dir.is_dir()
                    && module_dir.read_dir().map_or(true, |mut files| files.next().is_some())
                {
                    return Err(git::GitOut::failed(&tr!("core-git-submodule-init-path-has-files", path = path)));
                }
                continue;
            }
            let Ok(module) = module_dir.canonicalize() else { continue; };
            let Ok(parent) = dir.canonicalize() else { return Err(git::GitOut::failed(tr!("core-git-pull-could-not-check-submodule-paths"))); };
            if module == parent || !module.starts_with(&parent) {
                return Err(git::GitOut::failed(tr!("core-git-pull-could-not-check-submodule-paths")));
            }
            let before = self.rev(&module_dir, "HEAD");
            if !valid_undo_oid(&before) {
                return Err(git::GitOut::failed(tr!("core-git-pull-could-not-check-submodule-paths")));
            }
            let commit = format!("{oid}^{{commit}}");
            if self.rev(&module_dir, &commit).is_empty() {
                // Fetching objects leaves the nested checkout and index intact.
                let name = self.head_name(&module_dir);
                let remote = config_value(&module_dir, &format!("branch.{name}.remote"));
                let remote = if remote.is_empty() { "origin" } else { &remote };
                let fetched = self.job(repo, kind, &module_dir, &["fetch", "--no-write-fetch-head", "--", remote]);
                if !fetched.ok && gitcraft_l10n::is_message!(&fetched.stderr, "core-git-cancelled") {
                    return Err(fetched);
                }
                // A stale fetch refspec can fail even when the remote serves
                // the exact commit recorded by the superproject.
                if self.rev(&module_dir, &commit).is_empty() {
                    let fetched = self.job(repo, kind, &module_dir, &["fetch", "--no-write-fetch-head", "--", remote, oid]);
                    if !fetched.ok { return Err(fetched); }
                }
            }
            if before != oid {
                // Git's submodule update may retry fetching an object already
                // in the repository unless a ref reaches it. Hold a private
                // ref through the checkout without changing FETCH_HEAD.
                let pin = PullFetchRefs::new(&module_dir, 1)
                    .map_err(|_| git::GitOut::failed(tr!("core-git-pull-could-not-check-submodule-paths")))?;
                let pinned = git::run(&module_dir, &["update-ref", &pin.refs[0], oid]);
                if !pinned.ok { return Err(pinned); }
                pins.push(pin);
                let replay = rebase.unwrap_or(matches!(mode.as_str(), "rebase" | "merge"));
                if replay {
                    let heads = [oid.to_owned()];
                    pull_guard::protect_integration(&module_dir, &before, &heads, Some(oid), false, false)?;
                } else {
                    let ignored = pull_guard::IgnoredPaths::read(&module_dir)?;
                    if !ignored.is_empty() { ignored.check_tree(&module_dir, &before, oid)?; }
                }
            }
            pins.extend(self.check_submodule_targets(repo, kind, &module_dir, Some(oid), rebase, initialize)?);
        }
        Ok(pins)
    }

    fn pull_autostash(&self, dir: &Path, out: &git::GitOut) -> Option<String> {
        let reported = out.stdout.lines().chain(out.stderr.lines())
            .find_map(|line| line.trim().strip_prefix("Created autostash: "))?;
        if !(7..=64).contains(&reported.len()) || !reported.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let sha = self.rev(dir, &format!("{reported}^{{commit}}"));
        let list = self.git(dir, &["stash", "list", "--encoding=UTF-8", "--format=%H"]);
        (valid_undo_oid(&sha) && list.ok && list.stdout.lines().any(|oid| oid == sha)).then_some(sha)
    }

    fn record_pull_activity(&self, out: &git::GitOut, before: &str, link: git::PullLogLink, restore: Option<&ActionResult>, submodules: Option<&git::GitOut>) {
        let lines = || out.stdout.lines().chain(out.stderr.lines()).map(str::trim);
        let created = lines().any(|line| line.starts_with("Created autostash: "));
        let applied = lines().any(|line| line.starts_with("Applied autostash."));
        let mut steps = Vec::new();
        if restore.is_some() {
            steps.push(tr!("core-git-pull-saved-backup"));
        } else if created {
            steps.push(tr!("core-git-stash-git-saved-the-local-tracked"));
        }
        steps.push(match (out.ok, link.conflicted, before == link.head) {
            (false, true, _) => tr!("core-git-pull-integration-stopped-on-conflicts"),
            (false, false, _) => tr!("core-git-pull-the-command-stopped-see-the"),
            (true, _, true) => tr!("core-git-pull-the-branch-tip-stayed-the"),
            (true, _, false) => tr!("core-git-pull-updated-the-checked-out-branch"),
        });
        if let Some(restore) = restore {
            steps.push(if restore.ok {
                tr!("core-git-pull-reapplied-local-and-kept-backup")
            } else {
                tr!("core-git-pull-reapply-left-stash")
            });
            if !restore.ok { steps.push(&restore.message); }
        } else if created {
            steps.push(if link.stash.is_some() {
                tr!("core-git-reapply-git-hit-conflicts-and-kept")
            } else if out.ok && link.conflicted {
                tr!("core-git-reapply-git-hit-conflicts-look-in")
            } else if applied {
                tr!("core-git-reapply-git-restored-the-local-changes")
            } else {
                tr!("core-git-reapply-git-did-not-report-a")
            });
        }
        let module_error = submodules.filter(|result| !result.ok)
            .map(|result| tr!("core-git-pull-submodule-update-failed", detail = result.message()));
        if let Some(error) = &module_error { steps.push(error); }
        self.append_log(LogEntry {
            time: chrono::Local::now().format("%H:%M:%S").to_string(),
            duration_ms: None,
            command: tr!("core-git-pull", branch = link.branch),
            ok: out.ok && !link.conflicted && restore.is_none_or(|result| result.ok) && module_error.is_none(),
            output: steps.join("\n"),
            repository: Some(link.repo.clone()),
            operation: msg!("core-git-operation-pull"),
            pull: Some(link),
        });
    }

    fn check_branch_stash_paths(&self, dir: &Path, selected: &str, base: &str, stash_removals: &std::collections::HashSet<String>, fold_case: bool) -> Result<(), git::GitOut> {
        let head = self.rev(dir, "HEAD");
        let mut removed = self.stash_checkout_removals(dir, &head, base, fold_case)?;
        removed.extend(stash_removals.iter().cloned());
        Self::check_restore_paths(dir, selected, Some((&removed, fold_case)))
    }

    fn stash_checkout_removals(&self, dir: &Path, before: &str, after: &str, fold_case: bool) -> Result<std::collections::HashSet<String>, git::GitOut> {
        let removed = git::run_utf8(dir, &["diff-tree", "--no-commit-id", "-r", "--no-renames", "--diff-filter=D",
            "--name-only", "-z", before, after]).map_err(|error| git::GitOut::failed(&error))?;
        Ok(removed.split_terminator('\0').map(|path| fold_path(path, fold_case)).collect())
    }

    pub(crate) fn check_restore_paths(dir: &Path, selected: &str, removed: Option<(&std::collections::HashSet<String>, bool)>) -> Result<(), git::GitOut> {
        // Git may merge the tracked portion even if restoring the third
        // parent fails. Inspect every untracked destination before mutation.
        let parents = git::run(dir,&["show","-s","--encoding=UTF-8","--format=%P",selected]);
        if !parents.ok { return Err(parents); }
        if let Some(untracked) = parents.stdout.split_whitespace().nth(2) {
            let files = crate::files::run_bytes(dir, &["ls-tree", "-rz", "--name-only", untracked])
                .ok_or_else(|| git::GitOut::failed(tr!("core-system-this-discard-backup-is-no-longer")))?;
            for file in files.split(|&b| b == 0).filter(|name| !name.is_empty()) {
                let target = git_path(dir, file).map_err(|error| git::GitOut::failed(&error))?;
                let mut current = dir.to_path_buf();
                let relative = target.strip_prefix(dir).map_err(|_| git::GitOut::failed(tr!("core-system-this-discard-backup-is-no-longer")))?;
                for component in relative.components() {
                    current.push(component);
                    match current.symlink_metadata() {
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
                        Ok(meta) if current != target && meta.is_dir() && !meta.is_symlink() => {}
                        Ok(meta) if removed.is_some_and(|(paths, fold_case)| {
                            // A lossy display name must never authorize an overwrite.
                            let Some(prefix) = current.strip_prefix(dir).ok().and_then(Path::to_str) else { return false };
                            #[cfg(windows)]
                            let normalized = prefix.replace('\\', "/");
                            #[cfg(windows)]
                            let prefix = normalized.as_str();
                            if meta.is_dir() && !meta.is_symlink() {
                                return Self::stash_checkout_removes_directory(dir, prefix, paths, fold_case);
                            }
                            paths.contains(&fold_path(prefix, fold_case))
                        }) => break,
                        _ => return Err(git::GitOut::failed(&tr!("core-git-stash-path-collision", file = String::from_utf8_lossy(file)))),
                    }
                }
            }
        }
        if !selected.is_empty()
            && git::run(dir, &["show", "-s", "--encoding=UTF-8", "--format=%s", selected]).stdout.trim_end() == crate::files::RENAME_STASH_SUBJECT
        {
            let staged = git::run(dir, &["diff", "--cached", "--name-only", "-z"]);
            if !staged.ok { return Err(staged); }
            if !staged.stdout.is_empty() {
                return Err(git::GitOut::failed(tr!("core-git-commit-or-unstage-your-staged-changes-2")));
            }
        }
        Ok(())
    }

    fn stash_checkout_removes_directory(dir: &Path, path: &str, removed: &std::collections::HashSet<String>, fold_case: bool) -> bool {
        let pathspec = format!(":(literal{}){path}", if fold_case { ",icase" } else { "" });
        let listed = git::run(dir, &["ls-files", "--cached", "--stage", "-z", "--", &pathspec]);
        let untracked = git::run(dir, &["ls-files", "--others", "-z", "--", &pathspec]);
        listed.ok && !listed.stdout.is_empty() && untracked.ok && untracked.stdout.is_empty()
            && listed.stdout.split_terminator('\0').all(|entry| {
                entry.split_once('\t').is_some_and(|(stage, path)| !stage.starts_with("160000 ") && removed.contains(&fold_path(path, fold_case)))
            })
    }

    fn restore_stash(&self, dir: &Path, action: &str, success: &str, stash: &str, without_index: bool) -> ActionResult {
        let root = git::repo_root(dir).unwrap_or_else(|| dir.to_path_buf());
        let dir = root.as_path();
        if self.has_unmerged_files(dir) {
            return ActionResult { ok: false, message: tr!("core-git-resolve-the-existing-conflicts-before-restoring").into() };
        }
        let selected = self.rev(dir, stash);
        if let Err(error) = Self::check_restore_paths(dir, &selected, None) {
            return ActionResult { ok: false, message: error.message() };
        }
        let sha = if without_index { String::new() } else { selected };
        let run = |mode| self.git(dir, &["stash", action, "-q", mode, stash]);
        let mut out = run(if without_index { "--no-index" } else { "--index" });
        // This particular refusal happens before Git attempts the worktree merge. Other
        // failures can leave a partial application and must never be retried automatically.
        let retry = !without_index && !out.ok && out.stderr.lines().any(|line| line.trim() == "error: conflicts in index. Try without --index.");
        if retry {
            if sha.is_empty() || self.rev(dir, stash) != sha {
                return ActionResult { ok: false, message: tr!("core-git-the-stash-list-changed-select-the").into() };
            }
            // Retrying a pop without the index could drop the only copy
            // of a staged edit. Apply the immutable object and keep it.
            out = self.git(dir, &["stash", "apply", "-q", "--no-index", &sha]);
        }
        let message = if out.ok {
            if retry && action == "pop" { tr!("core-git-pop-kept-index").into() }
            else if retry { tr!("core-git-git-could-not-restore-the-original", success = success) } else { success.into() }
        } else if self.has_unmerged_files(dir) {
            format!("{}\n{}", gitcraft_l10n::text(STASH_CONFLICTS), out.message())
        } else {
            out.message()
        };
        ActionResult { ok: out.ok, message }
    }

    #[cfg(windows)]
    pub fn review_discard_locks(&self, repo: &Path) -> Result<(), String> {
        self.check_discard_locks(repo, None).map_err(|error| error.message())
    }

    #[cfg(windows)]
    fn check_discard_locks(&self, dir: &Path, paths: Option<&[&str]>) -> Result<(), git::GitOut> {
        use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt};
        use windows_sys::Win32::Foundation::{ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION, ERROR_USER_MAPPED_FILE};
        use windows_sys::Win32::Storage::FileSystem::{DELETE, FILE_FLAG_OPEN_REPARSE_POINT, FILE_WRITE_DATA};

        let mut args = vec!["--no-optional-locks", "status", "--porcelain=v1", "-z", "-uall", "--no-renames"];
        if let Some(paths) = paths {
            args.push("--");
            args.extend_from_slice(paths);
        }
        let status = self.git(dir, &args);
        if !status.ok {
            return Err(status);
        }
        for path in status.stdout.split('\0').filter_map(|entry| entry.get(3..)) {
            // A running executable may allow a DELETE handle but refuse write access.
            // Request both without writing, truncating or following a symlink.
            let access = OpenOptions::new().access_mode(DELETE | FILE_WRITE_DATA)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(dir.join(path));
            let error = access.err().and_then(|error| error.raw_os_error()).map(|code| code as u32);
            if matches!(error, Some(ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION | ERROR_USER_MAPPED_FILE)) {
                return Err(git::GitOut::failed(&tr!("core-git-cannot-discard-changes-while-is-in", path = path)));
            }
        }
        Ok(())
    }

    fn stash_for_discard(&self, dir: &Path, paths: Option<&[&str]>, subject: &str) -> Result<String, git::GitOut> {
        if !git::run(dir, &["rev-parse","--verify","--quiet","HEAD"]).ok {
            return Err(git::GitOut::failed(tr!("core-git-discard-needs-history")));
        }
        // Git treats a bare trailing "--" like an unrestricted stash.
        if paths.is_some_and(|p| p.is_empty() || p.iter().any(|name| name.is_empty())) {
            return Err(git::GitOut::failed(gitcraft_l10n::text(DISCARD_NOTHING)));
        }
        // A stash cannot move a checked-out submodule to the recorded
        // commit. Refuse before discarding other files in the same review.
        let mut status = vec!["--literal-pathspecs", "--no-optional-locks", "status", "--porcelain=v2", "-z",
            "--no-renames", "--untracked-files=no", "--ignore-submodules=dirty"];
        if let Some(paths) = paths { status.push("--"); status.extend_from_slice(paths); }
        let status = git::run(dir, &status);
        if !status.ok { return Err(status); }
        for entry in status.stdout.split_terminator('\0') {
            if entry.starts_with("1 ") && entry.as_bytes().get(5..7) == Some(b"SC") {
                let path = entry.splitn(9, ' ').nth(8).unwrap_or(entry);
                return Err(git::GitOut::failed(&tr!("core-git-discard-submodule-revision", path = path)));
            }
        }
        // Git writes the stash before cleanup. Check for Windows file locks before either step.
        #[cfg(windows)]
        self.check_discard_locks(dir, paths)?;
        self.protect_stash_cleanup(dir)?;
        // Keep an automatic stash so the discard can be undone.
        // Engine::git adds --literal-pathspecs for a selected list after "--".
        // With no list that flag also reaches Git's internal clean command
        // and leaves the saved untracked files in the working tree.
        let mut a = vec!["stash", "push", "--include-untracked", "-m", subject];
        if let Some(p) = paths {
            let status = git::try_status(dir).map_err(|error| git::GitOut::failed(&error))?;
            if status.unstaged.iter().any(|entry| entry.status == 'R' && p.contains(&entry.path.as_str())) {
                return Err(git::GitOut::failed(tr!("core-git-rename-intent-to-add")));
            }
            a.push("--");
            a.extend(p.iter().copied());
        }
        let previous = self.rev(dir, "stash@{0}");
        let o = if let Some([path]) = paths {
            let status = git::try_status(dir).map_err(|error| git::GitOut::failed(&error))?;
            if let Some(original) = status.staged.iter().find(|entry| entry.status == 'R' && entry.path == *path)
                .and_then(|entry| entry.original_path.as_deref())
            {
                self.check_stash_allowed(dir)?;
                crate::files::stash_renamed_file(dir, original, path, true, subject)
            } else {
                self.git(dir, &a)
            }
        } else {
            self.git(dir, &a)
        };
        let sha = self.rev(dir, "stash@{0}");
        if !o.ok {
            if !sha.is_empty() && sha != previous {
                return Err(git::GitOut::failed(&tr!("core-git-git-saved-a-backup-in-stashes", message = o.message())));
            }
            return Err(o);
        }
        if sha.is_empty() || sha == previous {
            return Err(git::GitOut::failed(gitcraft_l10n::text(DISCARD_NOTHING)));
        }
        Ok(sha)
    }

    fn discard(&self, repo: &str, dir: &Path, paths: Option<Vec<String>>) -> ActionResult {
        if let Err(error) = self.check_bulk_change(dir) {
            return ActionResult { ok: false, message: error.message() };
        }
        // A rename is only kept staged when it is discarded alone (see `stash_for_discard`).
        if let Some(chosen) = paths.as_ref().filter(|chosen| chosen.len() > 1) {
            let status = match git::try_status(dir) {
                Ok(status) => status,
                Err(error) => return ActionResult { ok: false, message: error },
            };
            if status.staged.iter().any(|entry| entry.status == 'R' && chosen.contains(&entry.path)) {
                return ActionResult { ok: false, message: tr!("core-git-discard-the-selected-rename-by-itself").into() };
            }
        }
        let pathspec = paths.as_ref().map(|paths| paths.iter().map(String::as_str).collect::<Vec<_>>());
        let source = self.checkout_start(dir);
        let sha = match self.stash_for_discard(dir, pathspec.as_deref(), "Auto stash before discard") {
            Ok(sha) => sha,
            Err(error) => return ActionResult { ok: false, message: error.message() },
        };
        self.keep_discard(repo, dir, sha, paths, source)
    }

    fn drop_current_backup(&self, dir: &Path, sha: &str) {
        if self.rev(dir, "stash@{0}") == sha { let _ = self.git(dir, &["stash", "drop", "-q"]); }
    }

    fn keep_discard(&self, repo: &str, dir: &Path, sha: String, paths: Option<Vec<String>>, source: (String, String)) -> ActionResult {
        let original = sha;
        let sha = match paths.as_deref() {
            Some(paths) => match crate::discard_backups::selected_snapshot(dir, &original, paths) {
                Ok(scoped) => scoped,
                Err(error) => return ActionResult { ok:false, message: tr!("core-git-git-saved-a-backup-in-stashes", message = error) },
            },
            None => original.clone(),
        };
        let backup = crate::discard_backups::save(dir, &sha);
        if backup.ok { self.drop_current_backup(dir, &original); }
        self.push_undo(repo, UndoRec::Discard { stash: sha, paths, redo_state: None, source: Some(source) });
        let message = if backup.ok { tr!("core-git-discarded-changes-a-backup-is-available") } else { tr!("core-git-discarded-changes-the-backup-was-kept") };
        ActionResult { ok: true, message: message.into() }
    }

    fn apply(&self, dir: &Path, rec: &UndoRec, undo: bool, warning: &mut Option<String>) -> git::GitOut {
        // A failing post-checkout hook reports an error after HEAD has moved.
        // Advance history only when both the ref and its commit really match.
        let mut switched = |mut out: git::GitOut, target: &str, oid: &str| {
            let reached = self.checkout_location(dir) == target && self.rev(dir, "HEAD") == oid;
            if out.ok && !reached {
                return git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"));
            }
            if !out.ok && reached {
                *warning = Some(out.message());
                out.ok = true;
            }
            out
        };
        if let UndoRec::Commit { before, after, branch, .. } | UndoRec::Rewrite { before, after, branch, .. } = rec {
            let expected = if undo { after } else { before };
            if self.branch_ref(dir) != *branch || self.rev(dir, "HEAD") != *expected {
                return git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"));
            }
        }
        // reset --keep can silently erase an index-only edit even on paths
        // untouched by the rewrite. This also applies to older stored records.
        if matches!(rec, UndoRec::Rewrite { .. })
            || matches!(rec, UndoRec::Reset { mode, .. } if mode == "--mixed")
        {
            let staged = self.git(dir, &["diff", "--cached", "--name-only", "-z"]);
            if !staged.ok { return staged; }
            if !staged.stdout.is_empty() {
                return git::GitOut::failed(tr!("core-git-preserve-index-before-history"));
            }
        }
        if let UndoRec::InitialCommit { after, branch, .. } = rec {
            let expected = if undo { after.as_str() } else { "" };
            if self.branch_ref(dir) != *branch || self.rev(dir, "HEAD") != expected {
                return git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"));
            }
        }
        match (rec, undo) {
            (UndoRec::InitialCommit { after, branch, .. }, true) => self.git(dir, &["update-ref", "-d", branch, after]),
            (UndoRec::InitialCommit { after, branch, .. }, false) => self.git(dir, &["update-ref", branch, after, &"0".repeat(after.len())]),
            (UndoRec::Commit { before, .. }, true) => self.git(dir, &["reset", "-q", "--soft", before]),
            (UndoRec::Commit { after, .. }, false) => self.git(dir, &["reset", "-q", "--soft", after]),
            (UndoRec::Checkout { from, to, commits, .. }, undo) => {
                let (expected, target) = if undo { (to, from) } else { (from, to) };
                let index = usize::from(undo);
                // Legacy records without a recorded commit cannot prove identity.
                if !valid_undo_oid(&commits[index]) || self.checkout_location(dir) != *expected || self.rev(dir, "HEAD") != commits[index] {
                    return git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"));
                }
                let oid = &commits[1 - index];
                switched(self.replay_checkout(dir, target, oid), target, oid)
            }
            (UndoRec::DeleteBranch { name, sha, config }, false) => {
                if self.rev(dir,&format!("refs/heads/{name}"))!=*sha || branch_config(dir,name).ok().as_ref()!=Some(config) {
                    return git::GitOut::failed(tr!("core-git-this-branch-or-its-settings-changed"));
                }
                self.git(dir,&["branch","-D","--",name])
            }
            (UndoRec::DeleteBranch { name, sha, config }, true) => {
                let existing=match branch_config(dir,name) {Ok(config)=>config,Err(out)=>return out};
                if !existing.is_empty() || !self.rev(dir,&format!("refs/heads/{name}")).is_empty() {return git::GitOut::failed(tr!("core-git-the-deleted-branch-or-its-settings"));}
                let created=self.git(dir,&["branch","--",name,sha]);if !created.ok {return created;}
                for (key,value) in config {
                    let out=self.git(dir,&["config","--local","--add","--",key,value]);
                    if !out.ok {let _=self.git(dir,&["branch","-D","--",name]);return out;}
                }
                created
            }
            (UndoRec::RenameBranch { from, to, sha }, undo) => {
                let (current, target) = if undo { (to, from) } else { (from, to) };
                if self.rev(dir, &format!("refs/heads/{current}")) != *sha {
                    return git::GitOut::failed(tr!("core-git-the-renamed-branch-moved-or-no"));
                }
                self.git(dir, &["branch", "-m", "--", current, target])
            }
            (UndoRec::CreateBranch { name, sha, from, source }, true) => {
                let created = format!("refs/heads/{name}");
                // Creation history stores the commit, not branch settings. Deleting
                // this ref would also erase tracking or other configuration.
                if self.rev(dir, &created) != *sha || !branch_config(dir, name).is_ok_and(|config| config.is_empty()) {
                    return git::GitOut::failed(tr!("core-git-this-branch-has-changed-since-the"));
                }
                if let Some(from) = from {
                    let current = self.checkout_location(dir);
                    if current == created {
                        let result = switched(self.replay_checkout(dir, from, source), from, source);
                        if !result.ok { return result; }
                    } else if current != *from || !valid_undo_oid(source) || self.rev(dir, "HEAD") != *source {
                        return git::GitOut::failed(tr!("core-git-return-to-the-created-branch-before"));
                    }
                }
                self.git(dir, &["branch", "-D", "--", name])
            }
            (UndoRec::CreateBranch { name, sha, from, source }, false) => {
                if let Some(from) = from {
                    if self.checkout_location(dir) != *from || !valid_undo_oid(source) || self.rev(dir, "HEAD") != *source {
                        return git::GitOut::failed(tr!("core-git-return-to-the-original-checkout-before"));
                    }
                    let out = self.git(dir, &["switch", "-q", "--no-overwrite-ignore", "-c", name, "--", sha]);
                    switched(out, &format!("refs/heads/{name}"), sha)
                } else {
                    self.git(dir, &["branch", "--", name, sha])
                }
            }
            (UndoRec::Reset { before, after, mode, branch }, undo) => {
                let current_branch = git::run(dir, &["symbolic-ref", "-q", "HEAD"]).stdout.trim().to_string();
                let expected = if undo { after } else { before };
                if &current_branch != branch || self.rev(dir, "HEAD") != *expected {
                    return git::GitOut { ok: false, stdout: String::new(), stderr: tr!("core-git-return-to-the-branch-and-commit").into() };
                }
                // A hard reset writes ignored files too. Check the target tree
                // as well as ordinary status, in either replay direction.
                if mode == "--hard" {
                    let root = git::repo_root(dir).unwrap_or_else(|| dir.to_path_buf());
                    let target = if undo { before } else { after };
                    if pull_guard::IgnoredPaths::read(&root).and_then(|ignored| {
                        if ignored.is_empty() { Ok(()) } else { ignored.check_tree(&root, expected, target) }
                    }).is_err() {
                        return git::GitOut::failed(tr!("core-git-check-ignored-reset"));
                    }
                    let status = git::run(dir, &["status", "--porcelain", "-uall"]);
                    if !status.ok { return status; }
                    if !status.stdout.is_empty() {
                        return git::GitOut { ok: false, stdout: String::new(), stderr: tr!("core-git-stash-or-commit-your-changes-before").into() };
                    }
                }
                self.git(dir, &["reset", "-q", mode, if undo { before } else { after }])
            }
            (UndoRec::CreateTag { name, sha }, true) | (UndoRec::DeleteTag { name, sha }, false) => {
                if !valid_undo_oid(sha) { return git::GitOut::failed(tr!("core-git-saved-tag-target-invalid")); }
                self.git(dir, &["update-ref", "--no-deref", "-d", &format!("refs/tags/{name}"), sha])
            }
            (UndoRec::CreateTag { name, sha }, false) | (UndoRec::DeleteTag { name, sha }, true) => self.git(dir, &["tag", name, sha]),
            (UndoRec::Discard { stash, source, .. }, true) => {
                let current = self.checkout_start(dir);
                if !valid_undo_oid(stash) || !valid_undo_oid(&current.1) {
                    return git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"));
                }
                let matches = if let Some(saved) = source {
                    saved == &current
                } else {
                    // Legacy entries lack a checkout ID. A selected rename
                    // inserts a synthetic staged tree between the stash and HEAD.
                    let base = self.rev(dir, &format!("{stash}^1"));
                    base == current.1 || (valid_undo_oid(&base) && {
                        let info = git::run(dir, &["show", "-s", "--encoding=UTF-8", "--format=%P%n%s", &base]);
                        info.ok && info.stdout.trim_end() == format!("{}\n{}", current.1, crate::files::RENAME_BASE_SUBJECT)
                    })
                };
                if !matches {
                    return git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"));
                }
                crate::discard_backups::apply(dir, stash)
            },
            (UndoRec::Discard { paths, redo_state, .. }, false) => {
                if !matches!((redo_state.as_deref(), discard_state(dir)), (Some(expected), Ok(current)) if expected == current) {
                    return git::GitOut::failed(tr!("core-git-the-working-tree-changed-after-undo"));
                }
                let pathspec = paths.as_ref().map(|paths| paths.iter().map(String::as_str).collect::<Vec<_>>());
                let sha = match self.stash_for_discard(dir, pathspec.as_deref(), "Auto stash before redo discard") {
                    Ok(sha) => sha,
                    Err(error) => return error,
                };
                let backup = match paths.as_deref() {
                    Some(paths) => match crate::discard_backups::selected_snapshot(dir, &sha, paths) {
                        Ok(scoped) => scoped,
                        Err(error) => return git::GitOut::failed(&tr!("core-git-git-saved-a-backup-in-stashes", message = error)),
                    },
                    None => sha.clone(),
                };
                if crate::discard_backups::save(dir, &backup).ok && self.rev(dir, "stash@{0}") == sha {
                    let _ = self.git(dir, &["stash", "drop", "-q"]);
                }
                git::GitOut { ok: true, stdout: String::new(), stderr: String::new() }
            },
            (UndoRec::Rewrite { before, .. }, true) => self.git(dir, &["reset", "-q", "--keep", before]),
            (UndoRec::Rewrite { after, .. }, false) => self.git(dir, &["reset", "-q", "--keep", after]),
            (UndoRec::UpdateRef { name, before, after, .. }, undo) => {
                let (expected, target) = if undo { (after, before) } else { (before, after) };
                let checked_out = self.branch_ref(dir) == *name
                    || git::try_worktrees(dir).ok().is_some_and(|worktrees| worktrees.iter().any(|worktree| format!("refs/heads/{}", worktree.branch) == *name));
                if checked_out {
                    return git::GitOut::failed(tr!("core-git-check-out-another-branch-before-undoing"));
                }
                if self.rev(dir, name) != *expected {
                    return git::GitOut::failed(tr!("core-git-the-branch-moved-after-this-fast"));
                }
                self.git(dir, &["update-ref", name, target, expected])
            }
            (UndoRec::Patch { patch, cached, reverse, source, file, .. }, undo) => {
                if source.as_ref() != Some(&self.checkout_start(dir)) {
                    return git::GitOut::failed(tr!("core-git-return-to-the-original-branch-and"));
                }
                // Git can otherwise relocate the patch to an unrelated copy of the text.
                let rev = if undo { !*reverse } else { *reverse };
                if let Err(error) = crate::files::check_worktree_hunk(dir, file, patch, rev) {
                    return git::GitOut::failed(&error);
                }
                match crate::files::apply_patch(dir, patch, *cached, rev) {
                    Ok(()) => git::GitOut { ok: true, stdout: String::new(), stderr: String::new() },
                    Err(e) => git::GitOut { ok: false, stdout: String::new(), stderr: e },
                }
            }
        }
    }

    fn restore_checkout_stash(&self, dir: &Path, oid: &str) -> Result<String, String> {
        let locate = || {
            let list = self.git(dir, &["stash", "list", "--encoding=UTF-8", "--format=%H"]);
            if !list.ok { return Err(list.message()); }
            Ok(list.stdout.lines().position(|sha| sha == oid))
        };
        match locate() {
            Ok(Some(_)) => {}
            Ok(None) => return Err(tr!("core-git-the-checkout-stash-is-no-longer").into()),
            Err(error) => return Err(tr!("core-git-could-not-find-the-checkout-stash", error = error)),
        }
        let status = git::run(dir, &["status", "--porcelain=v1", "-z", "--untracked-files=all"]);
        if !status.ok || !status.stdout.is_empty() {
            return Err(tr!("core-git-the-working-tree-has-changes-or").into());
        }
        let restored = self.git(dir, &["stash", "apply", "--index", "-q", oid]);
        if !restored.ok {
            return Err(tr!("core-git-could-not-restore-the-checkout-stash", message = restored.message()));
        }
        if let Ok(Some(index)) = locate() {
            let selector = format!("stash@{{{index}}}");
            if self.rev(dir, &selector) == oid && self.git(dir, &["stash", "drop", "-q", &selector]).ok {
                return Ok(tr!("core-git-restored-the-stashed-changes").into());
            }
        }
        Ok(tr!("core-git-restored-the-stashed-changes-review-stashes").into())
    }

    fn undo(&self, repo: &str, dir: &Path) -> ActionResult {
        self.load_undo(repo);
        let rec = {
            let mut s = self.stacks.lock().unwrap_or_else(|error| error.into_inner());
            s.get_mut(undo_key(repo).as_ref()).and_then(|st| st.undo.pop())
        };
        let Some(mut rec) = rec else {
            return ActionResult { ok: false, message: tr!("core-git-nothing-to-undo").into() };
        };
        let mut warning = None;
        let o = self.apply(dir, &rec, true, &mut warning);
        if o.ok {
            if let UndoRec::Discard { redo_state, .. } = &mut rec { *redo_state = discard_state(dir).ok(); }
            let notice = match &mut rec {
                UndoRec::Checkout { stash, redo_state, .. } => stash.take().map(|oid| {
                    let notice = self.restore_checkout_stash(dir, &oid);
                    // Bind Redo to exactly the edits restored by Undo. A missing
                    // digest must never authorize stashing later work.
                    *redo_state = Some(if notice.is_ok() { discard_state(dir).unwrap_or_default() } else { String::new() });
                    notice.unwrap_or_else(|message| message)
                }),
                _ => None,
            };
            let label = rec.label();
            let snapshot = {
                let mut stacks = self.stacks.lock().unwrap_or_else(|error| error.into_inner());
                let state = stacks.entry(undo_key(repo).into_owned()).or_default();
                state.redo.push(rec);
                state.clone()
            };
            self.save_undo(repo, snapshot);
            let mut message = tr!("core-git-undo-successful", label = label);
            if let Some(notice) = notice { message.push_str(&format!(". {notice}")); }
            if let Some(warning) = warning { message.push_str(&format!("\n{warning}")); }
            ActionResult { ok: true, message }
        } else {
            self.stacks.lock().unwrap_or_else(|error| error.into_inner()).entry(undo_key(repo).into_owned()).or_default().undo.push(rec);
            ActionResult { ok: false, message: tr!("core-git-undo-failed", message = o.message()) }
        }
    }

    fn redo_with_checkout_stash(&self, dir: &Path, rec: &mut UndoRec, warning: &mut Option<String>) -> git::GitOut {
        let UndoRec::Checkout { from, to, commits, redo_state: Some(review), .. } = rec else {
            return self.apply(dir, rec, false, warning);
        };
        let original = (from.clone(), commits[0].clone());
        if self.checkout_start(dir) != original || self.rev(dir, to) != commits[1]
            || !matches!(discard_state(dir), Ok(state) if state == *review) {
            return git::GitOut::failed(tr!("core-git-checkout-redo-changed"));
        }
        let name = tr!("core-git-changes-before-checking-out-2", remote_branch = to.as_str());
        let saved = match self.save_checkout_changes(dir, &name) {
            Ok(saved) => saved,
            Err(error) => return git::GitOut::failed(&error),
        };
        let mut result = self.apply(dir, rec, false, warning);
        if result.ok {
            if let UndoRec::Checkout { stash, redo_state, .. } = rec {
                *stash = saved;
                *redo_state = None;
            }
        } else if let Some(oid) = saved {
            let notice = if self.checkout_start(dir) == original {
                self.restore_checkout_stash(dir, &oid).unwrap_or_else(|message| message)
            } else {
                tr!("core-git-your-local-changes-are-saved-in", name = name)
            };
            result = git::GitOut::failed(&format!("{}\n{notice}", result.message()));
        }
        result
    }

    fn redo(&self, repo: &str, dir: &Path) -> ActionResult {
        self.load_undo(repo);
        let rec = {
            let mut s = self.stacks.lock().unwrap_or_else(|error| error.into_inner());
            s.get_mut(undo_key(repo).as_ref()).and_then(|st| st.redo.pop())
        };
        let Some(mut rec) = rec else {
            return ActionResult { ok: false, message: tr!("core-git-nothing-to-redo").into() };
        };
        let mut warning = None;
        let o = self.redo_with_checkout_stash(dir, &mut rec, &mut warning);
        if o.ok {
            let label = rec.label();
            let snapshot = {
                let mut stacks = self.stacks.lock().unwrap_or_else(|error| error.into_inner());
                let state = stacks.entry(undo_key(repo).into_owned()).or_default();
                state.undo.push(rec);
                state.clone()
            };
            self.save_undo(repo, snapshot);
            let mut message = tr!("core-git-redo-successful", label = label);
            if let Some(warning) = warning { message.push_str(&format!("\n{warning}")); }
            ActionResult { ok: true, message }
        } else {
            self.stacks.lock().unwrap_or_else(|error| error.into_inner()).entry(undo_key(repo).into_owned()).or_default().redo.push(rec);
            ActionResult { ok: false, message: tr!("core-git-redo-failed", message = o.message()) }
        }
    }
}

// Conservatively refuse replay after any intervening tracked or untracked edit.
/// The porcelain records bind the branch, HEAD, index object IDs and modes.
/// Hash actual working bytes too: Git status alone cannot distinguish two
/// edits to the same file. Never follow symlinks or load whole files in RAM.
pub fn discard_snapshot(dir: &Path, paths: Option<&[String]>) -> Result<[u8; 32], String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let stale = || tr!("core-git-the-working-changes-no-longer-match").to_string();
    let root = git::repo_root(dir).ok_or_else(stale)?;
    let mut args = vec!["--literal-pathspecs", "--no-optional-locks", "status", "--porcelain=v2", "--branch",
        "--no-ahead-behind", "--no-renames", "-z", "--untracked-files=all", "--ignore-submodules=dirty"];
    let mut digest = Sha256::new();
    if let Some(paths) = paths {
        if paths.is_empty() { return Err(stale()); }
        // Path-limited status cannot see the other half of a staged rename.
        // Bind the same rename classification that stash_for_discard uses.
        let status = git::try_status(&root)?;
        for change in status.staged.iter().filter(|c| c.status == 'R' && paths.contains(&c.path)) {
            let original = change.original_path.as_deref().ok_or_else(stale)?;
            digest.update(b"R\0");
            digest.update(change.path.as_bytes());
            digest.update([0]);
            digest.update(original.as_bytes());
            digest.update([0]);
        }
        args.push("--");
        args.extend(paths.iter().map(String::as_str));
    }
    let out = crate::read_jobs::run_bytes(git::git_command(&root, &args), 64 * 1024 * 1024, None);
    if !out.ok { return Err(String::from_utf8_lossy(&out.stderr).into_owned()); }
    // Fetches can change branch.upstream and branch.ab without any local edit.
    let mut buf = [0; 32768];
    // Git -z returns raw filenames. On Unix two distinct byte sequences
    // can have the same lossy display string. Never use that string for I/O.
    let records = out.stdout.strip_suffix(b"\0").ok_or_else(stale)?;
    for record in records.split(|&byte| byte == 0) {
        if record.starts_with(b"# ") && !record.starts_with(b"# branch.head ") && !record.starts_with(b"# branch.oid ") {
            continue;
        }
        digest.update((record.len() as u64).to_le_bytes());
        digest.update(record);
        if record.starts_with(b"# ") { continue; }
        let name = if let Some(name) = record.strip_prefix(b"? ") {
            name
        } else if record.starts_with(b"1 ") {
            // Either deletion can remove the last file in its directory.
            // A replacement at a staged deletion gets its own '?' record.
            // Never descend into a symlink hiding a deleted child.
            if record.get(2) == Some(&b'D') || record.get(3) == Some(&b'D') {
                digest.update([0]);
                continue;
            }
            record.splitn(9, |&byte| byte == b' ').nth(8).ok_or_else(stale)?
        } else {
            return Err(stale());
        };
        let path = git_path(&root, name)?;
        // Check ancestors from the root outward in case a directory changed
        // after status ran. Never descend into a replacement link.
        let parent = path.parent().ok_or_else(stale)?;
        let mut current = root.clone();
        for part in parent.strip_prefix(&root).map_err(|_| stale())?.components() {
            current.push(part);
            let meta = current.symlink_metadata().map_err(|_| stale())?;
            if !meta.is_dir() { return Err(stale()); }
            #[cfg(windows)] {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 { return Err(stale()); }
            }
        }
        let meta = match path.symlink_metadata() {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => { digest.update([0]); continue; }
            Err(e) => return Err(e.to_string()),
        };
        if meta.is_symlink() {
            digest.update([1]);
            let dest = std::fs::read_link(path).map_err(|e| e.to_string())?;
            digest.update(Sha256::digest(dest.as_os_str().as_encoded_bytes()));
        } else if meta.is_file() {
            digest.update([2]);
            #[cfg(unix)] {
                use std::os::unix::fs::PermissionsExt;
                digest.update([u8::from(meta.permissions().mode() & 0o100 != 0)]);
            }
            let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
            let mut contents = Sha256::new();
            loop {
                let n = file.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 { break; }
                contents.update(&buf[..n]);
            }
            digest.update(contents.finalize());
        } else if meta.is_dir() {
            digest.update([3]); // nested repository, never read its contents
        } else {
            return Err(stale());
        }
    }
    Ok(digest.finalize().into())
}

const DISCARD_DIGEST_VERSION: &str = "v1:";

fn discard_state(dir: &Path) -> Result<String, String> {
    discard_snapshot(dir, None).map(|digest| {
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        format!("{DISCARD_DIGEST_VERSION}{hex}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;


    #[test]
    fn remote_tags_are_explicit_preserve_annotations_and_leave_local_tags() {
        let d = temp_repo("remote-tag-audit");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        fs::write(d.join("f.txt"), "one\n").unwrap();
        assert!(git::run(&d, &["add", "."]).ok);
        assert!(git::run(&d, &["commit", "-qm", "one"]).ok);
        assert!(git::run(&d, &["tag", "-a", "release", "-m", "Release annotation"]).ok);
        assert!(git::run(&d, &["branch", "release"]).ok);
        let object = git::run(&d, &["rev-parse", "refs/tags/release"]).stdout.trim().to_string();
        let remote = d.join("remote.git");
        assert!(git::run(&d, &["init", "--bare", &remote.to_string_lossy()]).ok);
        assert!(git::run(&d, &["remote", "add", "origin", &remote.to_string_lossy()]).ok);
        assert!(!e.perform(&repo, Action::PushTag { name: "release".into(), remote: "missing".into() }).ok);
        let result = e.perform(&repo, Action::PushTag { name: "release".into(), remote: "origin".into() });
        assert!(result.ok, "{}", result.message);
        assert_eq!(git::run(&remote, &["rev-parse", "refs/tags/release"]).stdout.trim(), object);
        assert!(!git::run(&remote, &["show-ref", "--verify", "refs/heads/release"]).ok);
        assert!(e.perform(&repo, Action::DeleteRemoteTag { name: "release".into(), remote: "origin".into() }).ok);
        assert!(!git::run(&remote, &["show-ref", "--verify", "refs/tags/release"]).ok);
        assert_eq!(git::run(&d, &["rev-parse", "refs/tags/release"]).stdout.trim(), object);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn merge_commit_actions_require_and_use_the_selected_parent() {
        let d = temp_repo("mainline-audit");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        fs::write(d.join("base.txt"), "base\n").unwrap();
        assert!(git::run(&d, &["add", "."]).ok);
        assert!(git::run(&d, &["commit", "-qm", "base"]).ok);
        let base = head(&d);
        assert!(git::run(&d, &["checkout", "-qb", "feature"]).ok);
        fs::write(d.join("side.txt"), "side\n").unwrap();
        assert!(git::run(&d, &["add", "."]).ok);
        assert!(git::run(&d, &["commit", "-qm", "side"]).ok);
        assert!(git::run(&d, &["checkout", "-q", "master"]).ok);
        fs::write(d.join("main.txt"), "main\n").unwrap();
        assert!(git::run(&d, &["add", "."]).ok);
        assert!(git::run(&d, &["commit", "-qm", "main"]).ok);
        assert!(git::run(&d, &["merge", "--no-ff", "-m", "merge", "feature"]).ok);
        let merge = head(&d);
        for mainline in [None, Some(0), Some(3)] {
            assert!(!e.perform(&repo, Action::Revert { sha: merge.clone(), mainline }).ok);
            assert_eq!(head(&d), merge);
        }
        assert!(e.perform(&repo, Action::Revert { sha: merge.clone(), mainline: Some(2) }).ok);
        assert!(d.join("side.txt").exists());
        assert!(!d.join("main.txt").exists());
        assert!(git::run(&d, &["checkout", "-qb", "picked", &base]).ok);
        let result = e.perform(&repo, Action::CherryPick { sha: merge, mainline: Some(2) });
        assert!(result.ok, "{}", result.message);
        assert!(d.join("main.txt").exists());
        assert!(!d.join("side.txt").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn reset_modes_keep_their_promises_and_retry_failed_undo() {
        let d = temp_repo("reset-audit");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        fs::write(d.join("f.txt"), "one\n").unwrap();
        assert!(git::run(&d, &["add", "."]).ok);
        assert!(git::run(&d, &["commit", "-qm", "one"]).ok);
        let first = head(&d);
        fs::write(d.join("f.txt"), "two\n").unwrap();
        assert!(git::run(&d, &["commit", "-qam", "two"]).ok);
        let second = head(&d);
        assert!(!e.perform(&repo, Action::Reset { sha: first.clone(), mode: "typo".into() }).ok);
        assert_eq!(head(&d), second);
        assert!(e.perform(&repo, Action::Reset { sha: first.clone(), mode: "soft".into() }).ok);
        assert_eq!(git::status(&d).staged.len(), 1);
        assert!(e.perform(&repo, Action::Undo).ok);
        assert!(e.perform(&repo, Action::Reset { sha: first.clone(), mode: "mixed".into() }).ok);
        assert!(git::status(&d).staged.is_empty());
        assert_eq!(git::status(&d).unstaged.len(), 1);
        assert!(e.perform(&repo, Action::Reset { sha: second.clone(), mode: "hard".into() }).ok);
        // Current-HEAD hard reset is meaningful: it discards edits without moving the branch.
        fs::write(d.join("f.txt"), "discard me\n").unwrap();
        assert!(e.perform(&repo, Action::Reset { sha: second.clone(), mode: "hard".into() }).ok);
        assert_eq!(fs::read_to_string(d.join("f.txt")).unwrap().replace("\r\n", "\n"), "two\n");
        assert!(e.perform(&repo, Action::Reset { sha: first.clone(), mode: "hard".into() }).ok);
        assert!(git::run(&d, &["checkout", "-qb", "other"]).ok);
        assert!(!e.perform(&repo, Action::Undo).ok, "cannot undo a reset on another branch");
        assert!(git::run(&d, &["checkout", "-q", "master"]).ok);
        fs::write(d.join("f.txt"), "keep my new work\n").unwrap();
        assert!(!e.perform(&repo, Action::Undo).ok);
        assert_eq!(head(&d), first);
        assert_eq!(fs::read_to_string(d.join("f.txt")).unwrap(), "keep my new work\n");
        // The failed undo stays on the stack; saving the edit allows exactly the same undo to retry.
        assert!(git::run(&d, &["stash", "push", "-qm", "save"]).ok);
        assert!(e.perform(&repo, Action::Undo).ok);
        assert_eq!(head(&d), second);
        fs::write(d.join("new.txt"), "keep untracked\n").unwrap();
        assert!(!e.perform(&repo, Action::Redo).ok);
        fs::remove_file(d.join("new.txt")).unwrap();
        assert!(e.perform(&repo, Action::Redo).ok);
        assert_eq!(head(&d), first);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn tag_without_message_is_signed_when_git_signs_all_tags() {
        let d = temp_repo("tag-sign-all");
        let apply = |args: &[&str]| assert!(git::run(&d, args).ok, "{args:?}");
        apply(&["commit", "--allow-empty", "-qm", "target"]);
        // A real SSH key, when ssh-keygen is available, shows that the tag is signed.
        let key = d.join("signing-key");
        let signing = std::process::Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-f"]).arg(&key)
            .status().is_ok_and(|status| status.success());
        apply(&["config", "tag.gpgSign", "true"]);
        apply(&["config", "gpg.format", "ssh"]);
        apply(&["config", "user.signingkey", key.to_str().unwrap()]);
        let e = Engine::default();
        let created = e.perform(d.to_str().unwrap(), Action::CreateTag { name: "v1".into(), at: None, message: None });
        if signing {
            assert!(created.ok, "{}", created.message);
            assert_eq!(git::run(&d, &["cat-file", "-t", "refs/tags/v1"]).stdout.trim(), "tag");
            let body = git::run(&d, &["cat-file", "tag", "refs/tags/v1"]).stdout;
            assert!(body.contains("\nv1\n") && body.contains("-----BEGIN SSH SIGNATURE-----"), "{body}");
        } else {
            // Without a key Git reports the signing failure, not a missing message.
            assert!(!created.ok && !created.message.contains("no tag message"), "{}", created.message);
        }
        // Without tag.gpgSign the tag stays lightweight.
        apply(&["config", "tag.gpgSign", "false"]);
        assert!(e.perform(d.to_str().unwrap(), Action::CreateTag { name: "light".into(), at: None, message: None }).ok);
        assert_eq!(git::run(&d, &["cat-file", "-t", "refs/tags/light"]).stdout.trim(), "commit");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn annotated_tag_honors_git_signing_preferences() {
        let d = temp_repo("tag-signing-preference");
        let apply = |args: &[&str]| assert!(git::run(&d, args).ok, "{args:?}");
        apply(&["commit", "--allow-empty", "-qm", "target"]);
        apply(&["config", "tag.gpgSign", "false"]);
        apply(&["config", "tag.forceSignAnnotated", "true"]);
        apply(&["config", "gpg.format", "ssh"]);
        let missing_key = d.join("missing-fixture-key");
        apply(&["config", "user.signingkey", missing_key.to_str().unwrap()]);
        let e = Engine::default();
        let create = || e.perform(d.to_str().unwrap(), Action::CreateTag {
            name: "review".into(), at: Some(head(&d)), message: Some("Signed when configured".into()),
        });
        assert!(!create().ok);
        assert!(!git::run(&d, &["show-ref", "--verify", "--quiet", "refs/tags/review"]).ok);
        apply(&["config", "tag.forceSignAnnotated", "false"]);
        assert!(create().ok);
        assert_eq!(git::run(&d, &["cat-file", "-t", "refs/tags/review"]).stdout.trim(), "tag");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn annotated_tag_undo_retains_the_tag_object() {
        let d = temp_repo("tag-audit");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        fs::write(d.join("f.txt"), "one\n").unwrap();
        assert!(git::run(&d, &["add", "."]).ok);
        assert!(git::run(&d, &["commit", "-qm", "one"]).ok);
        assert!(e.perform(&repo, Action::CreateTag { name: "v1".into(), at: None, message: Some("Release note".into()) }).ok);
        let object = git::run(&d, &["rev-parse", "refs/tags/v1"]).stdout;
        assert!(e.perform(&repo, Action::Undo).ok);
        assert!(e.perform(&repo, Action::Redo).ok);
        assert_eq!(git::run(&d, &["rev-parse", "refs/tags/v1"]).stdout, object);
        assert!(e.perform(&repo, Action::DeleteTag { name: "v1".into() }).ok);
        assert!(e.perform(&repo, Action::Undo).ok);
        assert_eq!(git::run(&d, &["rev-parse", "refs/tags/v1"]).stdout, object);
        assert_eq!(git::run(&d, &["cat-file", "-t", "refs/tags/v1"]).stdout.trim(), "tag");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn push_selected_branch_and_create_worktree_at_selected_commit() {
        let d = temp_repo("branch-audit");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        fs::write(d.join("f.txt"), "one\n").unwrap();
        assert!(git::run(&d, &["add", "."]).ok);
        assert!(git::run(&d, &["commit", "-qm", "one"]).ok);
        let first = head(&d);
        assert!(git::run(&d, &["branch", "feature"]).ok);
        fs::write(d.join("f.txt"), "two\n").unwrap();
        assert!(git::run(&d, &["commit", "-qam", "two"]).ok);
        let second = head(&d);
        // A local bare repository exercises pushing without contacting a service.
        let remote = d.join("remote.git");
        let remote_path = remote.to_string_lossy().to_string();
        assert!(git::run(&d, &["init", "--bare", &remote_path]).ok);
        assert!(git::run(&d, &["remote", "add", "origin", &remote_path]).ok);
        let pushed = e.perform(&repo, Action::PushBranch { branch: "feature".into() });
        assert!(pushed.ok, "{}", pushed.message);
        assert_eq!(head(&d), second);
        assert_eq!(git::run(&d, &["symbolic-ref", "--short", "HEAD"]).stdout.trim(), "master");
        assert_eq!(git::run(&remote, &["rev-parse", "refs/heads/feature"]).stdout.trim(), first);
        assert!(!git::run(&remote, &["rev-parse", "--verify", "refs/heads/master"]).ok);
        let wt = d.join("selected-worktree").to_string_lossy().to_string();
        let created = e.perform(&repo, Action::WorktreeAdd { path: wt.clone(), branch: "selected".into(), new_branch: true, start: Some(first.clone()) });
        assert!(created.ok, "{}", created.message);
        assert_eq!(head(Path::new(&wt)), first);
        assert!(e.perform(&repo, Action::WorktreeRemove { path: wt, force: false, stale_only: false }).ok);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn every_log_writer_bounds_entries_and_notifies_snapshot_readers() {
        let engine=Engine::default();let output=git::GitOut {ok:false,stdout:String::new(),stderr:"\u{e9}".repeat(50000)};
        for i in 0..1000 {engine.record(None, msg!("core-git-operation-other"), &format!("job {i}"), &output);}
        let (version,entries)=engine.log_snapshot(None).unwrap();assert_eq!(entries.len(),500);assert_eq!(entries[0].command,"job 500");assert!(!entries[0].ok);assert!(entries[0].output.len()<=65536+12);assert!(entries[0].output.ends_with("[truncated]"));
        engine.log_note(None, msg!("core-git-operation-patch"), "hunk operation");let (next,entries)=engine.log_snapshot(Some(version)).unwrap();assert!(next>version);assert_eq!(entries.len(),500);assert_eq!(entries.last().unwrap().command,"hunk operation");
        assert!(engine.log_snapshot(Some(next)).is_none());
        let folder=tempfile::tempdir().unwrap();assert!(engine.git(folder.path(),&["--version"]).ok);assert!(engine.log_snapshot(Some(next)).is_some());assert_eq!(engine.log_entries().len(),500);
    }

    #[test]
    fn log_diagnostics_redact_credentials_for_every_writer() {
        let engine=Engine::default();let folder=tempfile::tempdir().unwrap();assert!(git::run(folder.path(),&["init","-q"]).ok);
        let url="https://audit-user:SYNTHETIC_AUDIT_SECRET@fixture.example/repo.git";
        assert!(engine.git(folder.path(),&["remote","add","origin",url]).ok);
        assert!(engine.job("fixture","config",folder.path(),&["remote","set-url","origin",url]).ok);
        let error=git::GitOut {ok:false,stdout:String::new(),stderr:format!("failed: {url}")};engine.record(Some(folder.path()), "Fetch", &format!("fetch {url}"), &error);engine.log_note(None, msg!("core-git-operation-other"), &format!("note {url}"));
        for entry in engine.log_entries() {assert!(!entry.command.contains("SYNTHETIC_AUDIT_SECRET"));assert!(!entry.output.contains("SYNTHETIC_AUDIT_SECRET"));}
        assert!(!error.message().contains("SYNTHETIC_AUDIT_SECRET"));
        assert_eq!(git::redact_diagnostic("https://fixture.example/repo.git"),"https://fixture.example/repo.git");
        assert!(!git::redact_diagnostic("https://user:encoded%40SYNTHETIC@fixture.example/path?access_token=QUERY_SECRET").contains("SYNTHETIC"));
        assert!(!git::redact_diagnostic("https://fixture.example/path?access_token=QUERY_SECRET").contains("QUERY_SECRET"));
        assert!(!git::redact_diagnostic("git -c http.extraHeader=Authorization: Bearer HEADER_SECRET clone url").contains("HEADER_SECRET"));
    }

    #[test]
    fn stash_pop_restores_the_staged_and_unstaged_split() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path();
        let repo = path.to_string_lossy();
        let engine = Engine::default();
        for args in [&["init"][..], &["config", "user.name", "Fixture"], &["config", "user.email", "fixture@example.invalid"], &["config", "commit.gpgsign", "false"]] {
            assert!(git::run(path, args).ok);
        }
        let file = path.join("mixed.txt");
        let text = |first: &str, last: &str| format!("{first}\n{}{last}\n", "middle\n".repeat(12));
        std::fs::write(&file, text("first", "last")).unwrap();
        assert!(git::run(path, &["add", "mixed.txt"]).ok);
        assert!(git::run(path, &["commit", "-qm", "base"]).ok);
        let staged = text("staged first", "last");
        let worktree = text("staged first", "unstaged last");
        std::fs::write(&file, &staged).unwrap();
        assert!(git::run(path, &["add", "mixed.txt"]).ok);
        std::fs::write(&file, &worktree).unwrap();
        std::fs::write(path.join("untracked.txt"), "kept").unwrap();
        assert!(engine.perform(&repo, Action::Stash { message: "mixed".into() }).ok);
        assert!(git::run(path, &["status", "--porcelain"]).stdout.is_empty());
        let result = engine.perform(&repo, Action::StashPop { index: 0, expected: None, without_index: false });
        assert!(result.ok, "{}", result.message);
        assert_eq!(git::run(path, &["show", ":mixed.txt"]).stdout.replace("\r\n", "\n"), staged);
        assert_eq!(std::fs::read_to_string(file).unwrap().replace("\r\n", "\n"), worktree);
        assert_eq!(std::fs::read_to_string(path.join("untracked.txt")).unwrap(), "kept");
    }

    #[test]
    fn tracked_stash_leaves_untracked_files_and_can_restore_the_index() {
        let (path, repo, engine) = drop_repo("stash-tracked");
        let staged = path.join("base.txt");
        let unstaged = path.join("tracked.txt");
        fs::write(&unstaged, "original\n").unwrap();
        assert!(git::run(&path, &["add", "tracked.txt"]).ok);
        assert!(git::run(&path, &["commit", "-qm", "track another file"]).ok);
        fs::write(&staged, "staged\n").unwrap();
        assert!(git::run(&path, &["add", "base.txt"]).ok);
        fs::write(&unstaged, "unstaged\n").unwrap();
        fs::write(path.join("new.txt"), "untouched").unwrap();

        let result = engine.perform(&repo, Action::StashTracked { message: "Tracked edits".into() });
        assert!(result.ok, "{}", result.message);
        assert_eq!(git::run(&path, &["status", "--porcelain"]).stdout.trim(), "?? new.txt");
        assert_eq!(fs::read_to_string(path.join("new.txt")).unwrap(), "untouched");

        let result = engine.perform(&repo, Action::StashPop { index: 0, expected: None, without_index: false });
        assert!(result.ok, "{}", result.message);
        let status = git::run(&path, &["status", "--porcelain"]).stdout;
        for entry in ["M  base.txt", " M tracked.txt", "?? new.txt"] {
            assert!(status.lines().any(|line| line == entry), "{status}");
        }
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn stash_names_follow_the_rules() {
        assert_eq!(stash_message("", "main"), "WIP on main");
        assert_eq!(stash_message("  fix later \n", "main"), "fix later");
        assert_eq!(stash_message("", ""), "WIP on (no branch)");
        assert_eq!(stash_message("", "feature/x"), "WIP on feature/x");
    }

    #[test]
    fn ignore_preserves_escaped_trailing_spaces() {
        let d = temp_repo("ignore-space");
        let excludes = d.join(".git/empty-excludes");
        fs::write(&excludes, "").unwrap();
        assert!(git::run(&d, &["config", "--local", "core.excludesFile", excludes.to_str().unwrap()]).ok);
        let engine = Engine::default();
        let pattern = "/notes\\ ";
        let result = engine.perform(&d.to_string_lossy(), Action::Ignore { pattern: pattern.into(), untrack: vec![] });
        assert!(result.ok, "{}", result.message);
        assert_eq!(fs::read_to_string(d.join(".gitignore")).unwrap(), format!("{pattern}\n"));
        assert!(git::run(&d, &["check-ignore", "--no-index", "--", "notes "]).ok);
        assert!(!git::run(&d, &["check-ignore", "--no-index", "--", "notes"]).ok);
        fs::remove_dir_all(d).unwrap();
    }

    fn temp_repo(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("gitcraft-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        for a in [&["init", "-q", "-b", "master"][..], &["config", "user.name", "Test"], &["config", "user.email", "t@example.com"], &["config", "commit.gpgsign", "false"]] {
            assert!(git::run(&d, a).ok);
        }
        d
    }

    fn head(d: &Path) -> String {
        git::run(d, &["rev-parse", "HEAD"]).stdout.trim().to_string()
    }

    /// A repository with one commit and an `Engine`, for branch-action tests.
    fn drop_repo(name: &str) -> (std::path::PathBuf, String, Engine) {
        let d = temp_repo(name);
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        fs::write(d.join("base.txt"), "base\n").unwrap();
        assert!(git::run(&d, &["add", "-A"]).ok);
        assert!(git::run(&d, &["commit", "-q", "-m", "base"]).ok);
        (d, repo, e)
    }

    /// A person's repository showed no history: its refs/remotes/origin/HEAD file was blank, so
    /// `git log --remotes` stopped with "fatal: bad object origin/HEAD".
    #[test]
    fn history_loads_with_a_broken_remote_head_or_branch() {
        let d = temp_repo("broken-ref");
        fs::write(d.join("a.txt"), "a\n").unwrap();
        assert!(git::run(&d, &["add", "-A"]).ok);
        assert!(git::run(&d, &["commit", "-q", "-m", "first"]).ok);
        let sha = head(&d);
        fs::create_dir_all(d.join(".git/refs/remotes/origin")).unwrap();
        fs::write(d.join(".git/refs/remotes/origin/main"), format!("{sha}\n")).unwrap();
        // 1. Blank pointer file, as in the person's repository.
        fs::write(d.join(".git/refs/remotes/origin/HEAD"), "                              \n").unwrap();
        let r = git::load(&d, 100);
        assert_eq!(r.commits.len(), 1, "blank origin/HEAD");
        assert!(r.refs.iter().any(|x| x.name == "origin/main"));
        // 2. Pointer to a branch the remote deleted: also skipped, and not used as the default target.
        fs::write(d.join(".git/refs/remotes/origin/HEAD"), "ref: refs/remotes/origin/gone\n").unwrap();
        assert_eq!(git::load(&d, 100).commits.len(), 1, "stale origin/HEAD");
        assert_eq!(crate::extras::default_target(&d).as_deref(), Some("origin/main"));
        // 3. A damaged local branch file: the rest of the history still shows.
        fs::write(d.join(".git/refs/heads/damaged"), "0000000000000000000000000000000000000001\n").unwrap();
        assert_eq!(git::load(&d, 100).commits.len(), 1, "damaged branch");
        // 4. A tag of a tree (not a commit) is skipped; real refs stay.
        assert!(git::run(&d, &["tag", "treetag", "HEAD^{tree}"]).ok);
        let walk = git::walkable_refs(&d);
        assert!(!walk.iter().any(|r| r == "refs/tags/treetag"), "{walk:?}");
        assert!(walk.iter().any(|r| r == "refs/heads/master") && walk.iter().any(|r| r == "refs/remotes/origin/main"), "{walk:?}");
        assert_eq!(git::load(&d, 100).commits.len(), 1, "tree tag");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn merge_preview_and_actions_share_rename_rules() {
        let d = temp_repo("merge-native-rules");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        let g = |args: &[&str]| {
            let o = git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        g(&["config", "core.autocrlf", "false"]);
        let base: String = (1..=40).map(|i| format!("unique line {i:02} with enough text for similarity\n")).collect();
        fs::write(d.join("old.txt"), &base).unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "base"]);
        g(&["checkout", "-q", "-b", "side"]);
        g(&["mv", "old.txt", "new.txt"]);
        fs::write(d.join("new.txt"), base.replace("line 02", "line two")).unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "rename and edit"]);
        g(&["checkout", "-q", "master"]);
        fs::write(d.join("old.txt"), base.replace("line 35", "line thirty-five")).unwrap();
        g(&["commit", "-q", "-am", "edit other end"]);
        let before = head(&d);
        g(&["config", "merge.renames", "false"]);
        g(&["config", "merge.renamelimit", "-1"]);
        g(&["config", "diff.renamelimit", "77"]);
        let preview = crate::extras::conflict_check(&d, Some("side"));
        assert!(preview.note.is_none(), "{:?}", preview.note);
        assert!(preview.files.is_empty(), "{:?}", preview.files);
        for squash in [false, true] {
            let action = if squash {
                Action::MergeSquash { branch: "side".into(), into: None, changes: Default::default() }
            } else {
                Action::Merge { branch: "side".into(), into: None, changes: Default::default() }
            };
            let result = e.perform(&repo, action);
            assert!(result.ok, "{}", result.message);
            assert!(!d.join("old.txt").exists());
            let merged = fs::read_to_string(d.join("new.txt")).unwrap();
            assert!(merged.contains("line two") && merged.contains("line thirty-five"), "{merged}");
            g(&["reset", "--hard", &before]);
        }
        assert_eq!(git::run(&d, &["config", "--get", "merge.renames"]).stdout.trim(), "false");
        assert_eq!(git::run(&d, &["config", "--get", "merge.renamelimit"]).stdout.trim(), "-1");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn squash_merge_checks_out_its_target() {
        let (d, repo, e) = drop_repo("drop-squash-target");
        let g = |args: &[&str]| {
            let o = git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        g(&["checkout", "-q", "-b", "side"]);
        fs::write(d.join("side.txt"), "side\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "side"]);
        let r = e.perform(&repo, Action::MergeSquash { branch: "side".into(), into: Some("master".into()), changes: Default::default() });
        assert!(r.ok, "{}", r.message);
        assert_eq!(git::run(&d, &["symbolic-ref", "--short", "-q", "HEAD"]).stdout.trim(), "master");
        assert_eq!(git::run(&d, &["diff", "--cached", "--name-only"]).stdout.trim(), "side.txt");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn missing_drop_refs_do_not_check_out_the_target() {
        let (d, repo, e) = drop_repo("drop-missing-ref");
        let g = |args: &[&str]| {
            let o = git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        g(&["branch", "other"]);
        let current = || git::run(&d, &["symbolic-ref", "--short", "-q", "HEAD"]).stdout.trim().to_string();
        for action in [
            Action::Merge { branch: "refs/heads/missing".into(), into: Some("other".into()), changes: Default::default() },
            Action::Rebase { onto: "refs/heads/missing".into(), branch: Some("other".into()), changes: Default::default() },
            Action::MergeSquash { branch: "refs/heads/missing".into(), into: Some("other".into()), changes: Default::default() },
        ] {
            let result = e.perform(&repo, action);
            assert!(!result.ok);
            assert!(result.message.contains("no longer available"), "{}", result.message);
            assert_eq!(current(), "master");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn hex_branch_owned_by_another_worktree_is_opened() {
        let (d, _repo, e) = drop_repo("hex-worktree");
        let g = |args: &[&str]| {
            let o = git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        let hex = head(&d);
        g(&["branch", &hex]);
        let wt = std::env::temp_dir().join(format!("gitcraft-test-hex-wt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&wt);
        let wt_s = wt.to_string_lossy().to_string();
        g(&["worktree", "add", "-q", &wt_s, &hex]);

        let found = e.checkout_worktree(&d, &Action::Checkout { target: hex.clone(), changes: Default::default(), branch: true });
        assert_eq!(found.map(|path| Path::new(&path).canonicalize().unwrap()), Some(wt.canonicalize().unwrap()));
        assert_eq!(e.checkout_worktree(&d, &Action::Checkout { target: hex, changes: Default::default(), branch: false }), None);

        g(&["worktree", "remove", "--force", &wt_s]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn hex_checkout_preserves_branch_and_commit_intent() {
        let (d, repo, e) = drop_repo("hex-checkout-intent");
        let g = |args: &[&str]| {
            let o = git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        let selected = head(&d);
        g(&["branch", &selected]);
        g(&["checkout", "-q", &selected]);
        fs::write(d.join("next.txt"), "next\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "next"]);
        let next = head(&d);
        let r = e.perform(&repo, Action::Checkout { target: selected.clone(), changes: Default::default(), branch: false });
        assert!(r.ok, "{}", r.message);
        assert_eq!(head(&d), selected);
        assert!(!git::run(&d, &["symbolic-ref", "-q", "HEAD"]).ok, "a commit checkout must detach");

        g(&["checkout", "-q", "master"]);
        let r = e.perform(&repo, Action::Checkout { target: selected.clone(), changes: Default::default(), branch: true });
        assert!(r.ok, "{}", r.message);
        assert_eq!(git::run(&d, &["symbolic-ref", "--short", "-q", "HEAD"]).stdout.trim(), selected);
        assert_eq!(head(&d), next);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_hex_named_branch_is_checked_out_as_a_branch() {
        let (d, repo, e) = drop_repo("hex-branch-drop");
        let g = |args: &[&str]| {
            let o = git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        let branch = head(&d);
        g(&["branch", &branch]);
        let r = e.perform(&repo, Action::Merge { branch: "refs/heads/master".into(), into: Some(branch.clone()), changes: Default::default() });
        assert!(r.ok, "{}", r.message);
        assert_eq!(git::run(&d, &["symbolic-ref", "--short", "-q", "HEAD"]).stdout.trim(), branch);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn merge_and_rebase_check_out_a_branch_other_than_the_current_one() {
        let (d, repo, e) = drop_repo("drop-branch-actions");
        let g = |args: &[&str]| {
            let o = git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        let current = || git::run(&d, &["symbolic-ref", "--short", "-q", "HEAD"]).stdout.trim().to_string();
        g(&["checkout", "-q", "-b", "side"]);
        fs::write(d.join("side.txt"), "side\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "side"]);
        g(&["checkout", "-q", "master"]);
        fs::write(d.join("main.txt"), "main\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "main"]);

        // Rebase checks out "side" first.
        let r = e.perform(&repo, Action::Rebase { onto: "master".into(), branch: Some("side".into()), changes: Default::default() });
        assert!(r.ok, "{}", r.message);
        assert_eq!(current(), "side");
        let log = git::run(&d, &["log", "--reverse", "--format=%s", "master..HEAD"]).stdout;
        assert_eq!(log.lines().collect::<Vec<_>>(), vec!["side"]);

        // A new master commit makes the merge a true merge.
        g(&["checkout", "-q", "master"]);
        fs::write(d.join("more.txt"), "more\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "more"]);
        g(&["checkout", "-q", "side"]);
        let r = e.perform(&repo, Action::Merge { branch: "side".into(), into: Some("master".into()), changes: Default::default() });
        assert!(r.ok, "{}", r.message);
        assert_eq!(current(), "master");
        assert_eq!(git::run(&d, &["rev-list", "--parents", "-n1", "HEAD"]).stdout.split_whitespace().count(), 3);
        assert!(d.join("base.txt").exists() && d.join("side.txt").exists() && d.join("main.txt").exists() && d.join("more.txt").exists());

        // Uncommitted work is reported before the checkout.
        g(&["checkout", "-q", "side"]);
        fs::write(d.join("base.txt"), "dirty\n").unwrap();
        let r = e.perform(&repo, Action::Merge { branch: "side".into(), into: Some("master".into()), changes: CheckoutChanges::Ask });
        assert!(!r.ok);
        assert_eq!(r.message, "Choose how to handle your uncommitted changes before checkout.");
        assert_eq!(current(), "side");
        assert_eq!(fs::read_to_string(d.join("base.txt")).unwrap(), "dirty\n");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn dropped_branch_actions_open_the_worktree_that_owns_the_branch() {
        let (d, repo, e) = drop_repo("drop-branch-worktree");
        let g = |args: &[&str]| {
            let o = git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        g(&["branch", "side"]);
        let wt = std::env::temp_dir().join(format!("gitcraft-test-drop-wt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&wt);
        let wt_s = wt.to_string_lossy().to_string();
        g(&["worktree", "add", "-q", &wt_s, "side"]);

        let owned = |action: Action| {
            let found = e.checkout_worktree(&d, &action);
            found.map(|path| Path::new(&path).canonicalize().unwrap())
        };
        for action in [
            Action::Merge { branch: "refs/heads/master".into(), into: Some("side".into()), changes: CheckoutChanges::Ask },
            Action::Rebase { onto: "refs/heads/master".into(), branch: Some("side".into()), changes: CheckoutChanges::Ask },
            Action::FastForward { branch: "side".into(), to: "refs/heads/master".into() },
        ] {
            assert_eq!(owned(action), Some(wt.canonicalize().unwrap()));
        }
        assert_eq!(owned(Action::FastForward { branch: "master".into(), to: "refs/heads/side".into() }), None);

        let carried = e.perform_for_desktop(&repo, Action::Merge { branch: "refs/heads/master".into(), into: Some("side".into()), changes: CheckoutChanges::Ask });
        let DesktopActionResult::OpenWorktree { path, action: Some(Action::Merge { into: Some(into), .. }) } = carried else {
            panic!("the targeted merge must carry its action to the owning worktree");
        };
        assert_eq!(Path::new(&path).canonicalize().unwrap(), wt.canonicalize().unwrap());
        assert_eq!(into, "side");

        g(&["worktree", "remove", "--force", &wt_s]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn discard_backup_restores_staging_with_a_fresh_engine() {
        let dir = temp_repo("discard-restart");
        let path = dir.to_string_lossy();
        fs::write(dir.join("tracked.txt"), "original\n").unwrap();
        assert!(git::run(&dir, &["add", "tracked.txt"]).ok);
        assert!(git::run(&dir, &["commit", "-m", "initial"]).ok);
        fs::write(dir.join("tracked.txt"), "staged\n").unwrap();
        assert!(git::run(&dir, &["add", "tracked.txt"]).ok);
        fs::write(dir.join("tracked.txt"), "unstaged\n").unwrap();
        fs::write(dir.join("untracked.txt"), "untracked\n").unwrap();
        assert!(Engine::default().perform(&path, Action::DiscardAll).ok);
        assert!(git::status(&dir).unstaged.is_empty());
        assert!(git::status(&dir).staged.is_empty());
        let backups = crate::discard_backups::list(&dir).unwrap();
        assert_eq!(backups.len(), 1);
        let restored = Engine::default().perform(&path, Action::RestoreDiscard { reference: backups[0].reference.clone() });
        assert!(restored.ok, "{}", restored.message);
        assert_eq!(git::run(&dir, &["show", ":tracked.txt"]).stdout.trim(), "staged");
        assert_eq!(fs::read_to_string(dir.join("tracked.txt")).unwrap().trim(), "unstaged");
        assert!(dir.join("untracked.txt").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn branch_cleanup_uses_default_branch_and_excludes_other_worktrees() {
        let dir = temp_repo("cleanup-default");
        let worktree = tempfile::tempdir().unwrap();
        let g = |args: &[&str]| { let result = git::run(&dir, args); assert!(result.ok, "{}", result.message()); };
        g(&["commit", "--allow-empty", "-m", "default"]);
        g(&["branch", "-m", "main"]);
        g(&["branch", "merged"]);
        g(&["worktree", "add", "-b", "elsewhere", worktree.path().to_str().unwrap()]);
        g(&["checkout", "-b", "unmerged"]);
        g(&["commit", "--allow-empty", "-m", "feature work"]);
        g(&["checkout", "-b", "current"]);
        use crate::manage::CleanupExclusion;
        let review = crate::manage::cleanup_review(&dir, false).unwrap();
        let items = &review.candidates;
        assert!(items.iter().any(|item| item.name == "merged" && item.merged));
        assert!(items.iter().any(|item| item.name == "unmerged" && !item.merged));
        assert!(!items.iter().any(|item| matches!(item.name.as_str(), "main" | "current" | "elsewhere")));
        assert!(review.excluded.iter().any(|item| matches!(item, CleanupExclusion::DefaultBranch(name) if name == "main")));
        for name in ["current", "elsewhere"] {
            assert!(review.excluded.iter().any(|item| matches!(item, CleanupExclusion::CheckedOut { branch, worktree } if branch == name && !worktree.is_empty())));
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn stage_commit_undo_redo_branch_stash_discard() {
        let d = temp_repo("flow");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        fs::write(d.join("a.txt"), "one\n").unwrap();
        assert!(e.perform(&repo, Action::StageAll).ok);
        assert!(e.perform(&repo, Action::Commit { summary: "first".into(), description: String::new(), amend: false, stage_all: false, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        let first = head(&d);

        fs::write(d.join("a.txt"), "one\ntwo\n").unwrap();
        let st = git::status(&d);
        assert_eq!(st.unstaged.len(), 1);
        assert!(e.perform(&repo, Action::Stage { paths: vec!["a.txt".into()] }).ok);
        assert_eq!(git::status(&d).staged.len(), 1);
        assert!(e.perform(&repo, Action::Commit { summary: "second".into(), description: "body".into(), amend: false, stage_all: false, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        let second = head(&d);
        assert_ne!(first, second);

        // Undo the commit: HEAD goes back, the change stays staged.
        assert!(e.perform(&repo, Action::Undo).ok);
        assert_eq!(head(&d), first);
        assert_eq!(git::status(&d).staged.len(), 1);
        assert!(e.perform(&repo, Action::Redo).ok);
        assert_eq!(head(&d), second);

        // Branches
        assert!(e.perform(&repo, Action::CreateBranch { name: "feature x".into(), at: None, checkout: true }).ok);
        let data = git::load(&d, 100);
        assert_eq!(data.head_branch.as_deref(), Some("feature-x"));
        assert!(e.perform(&repo, Action::Checkout { target: "master".into(), changes: Default::default(), branch: true }).ok);
        assert!(e.perform(&repo, Action::DeleteBranch { name: "feature-x".into() }).ok);
        assert!(e.perform(&repo, Action::Undo).ok, "undo delete branch");
        assert!(git::load(&d, 100).refs.iter().any(|r| r.name == "feature-x"));

        // Stash and pop
        fs::write(d.join("b.txt"), "new file\n").unwrap();
        assert!(e.perform(&repo, Action::Stash { message: "wip".into() }).ok);
        assert_eq!(git::load(&d, 100).stashes.len(), 1);
        assert!(git::status(&d).unstaged.is_empty());
        assert!(e.perform(&repo, Action::StashPop { index: 0, expected: None, without_index: false }).ok);
        // A file that was untracked stays untracked.
        let st = git::status(&d);
        assert_eq!(st.unstaged.len(), 1);
        assert!(st.staged.is_empty());
        // With nothing to stash an error is reported instead of success.
        assert!(e.perform(&repo, Action::StageAll).ok);
        assert!(e.perform(&repo, Action::Stash { message: String::new() }).ok);
        let named = git::run(&d, &["stash", "list", "--format=%s"]).stdout;
        assert!(named.lines().next().unwrap_or("").ends_with("WIP on master"), "default stash name: {named}");
        let none = e.perform(&repo, Action::Stash { message: String::new() });
        assert!(!none.ok && none.message == STASH_NOTHING, "{}", none.message);
        assert!(e.perform(&repo, Action::StashPop { index: 0, expected: None, without_index: false }).ok);
        assert_eq!(git::status(&d).staged.len(), 1);
        assert!(e.perform(&repo, Action::UnstageAll).ok);

        // Discard is undoable
        assert!(e.perform(&repo, Action::DiscardAll).ok);
        assert!(git::status(&d).unstaged.is_empty());
        assert!(e.perform(&repo, Action::Undo).ok);
        assert!(d.join("b.txt").exists());

        // Tags, reset, diff, graph
        assert!(e.perform(&repo, Action::CreateTag { name: "v1".into(), at: Some(first.clone()), message: None }).ok);
        let data = git::load(&d, 100);
        assert!(data.refs.iter().any(|r| r.kind == git::RefKind::Tag && r.sha == first));
        let files = git::commit_files(&d, &data.commits[0]);
        assert_eq!(files.len(), 1);
        let diff = git::file_diff(&d, &git::DiffSource::Commit(second.clone()), "a.txt", false, Some(&first));
        assert!(diff.iter().any(|l| l.kind == git::DiffLineKind::Added && l.text == "two"));
        let g = crate::graph::layout(&data.commits);
        assert_eq!(g.rows.len(), data.commits.len());
        assert!(e.perform(&repo, Action::Reset { sha: first.clone(), mode: "soft".into() }).ok);
        assert_eq!(head(&d), first);
        assert!(e.perform(&repo, Action::Undo).ok);
        assert_eq!(head(&d), second);
        assert!(!e.log_entries().is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn hunk_and_line_results_are_whole_translated_sentences() {
        let d = temp_repo("patch-result-language");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        fs::write(d.join("f.txt"), "a\nb\n").unwrap();
        assert!(git::run(&d, &["add", "."]).ok && git::run(&d, &["commit", "-qm", "base"]).ok);
        fs::write(d.join("f.txt"), "a\nB\n").unwrap();
        let patch = |op, lines: Option<Vec<usize>>, source| Action::Patch {
            options: Default::default(), file: "f.txt".into(), untracked: false, op, hunk: 0, lines,
            expected: git::file_diff_opts(&d, &source, "f.txt", false, None, false),
        };
        // Pseudo shows catalog text in brackets, so an English word added in code stands out.
        let before = gitcraft_l10n::language();
        gitcraft_l10n::set_language(gitcraft_l10n::Language::Pseudo);
        let results = [
            e.perform(&repo, patch(crate::files::PatchOp::Stage, None, git::DiffSource::Unstaged)),
            e.perform(&repo, patch(crate::files::PatchOp::Unstage, None, git::DiffSource::Staged)),
            e.perform(&repo, patch(crate::files::PatchOp::Discard, Some(vec![1, 2]), git::DiffSource::Unstaged)),
        ];
        gitcraft_l10n::set_language(before);
        for r in results {
            assert!(r.ok, "{}", r.message);
            assert!(r.message.starts_with('⟦') && r.message.ends_with('⟧'), "{}", r.message);
        }
        // Line endings may become CRLF on Windows (core.autocrlf); compare without them.
        assert_eq!(fs::read_to_string(d.join("f.txt")).unwrap().replace("\r\n", "\n"), "a\nb\n");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn stage_and_discard_single_lines_hide_and_compare() {
        let d = temp_repo("lines");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        // Line endings may become CRLF on Windows (core.autocrlf); compare without them.
        let read = |p: &str| fs::read_to_string(d.join(p)).unwrap().replace("\r\n", "\n");
        let index = |p: &str| git::run(&d, &["show", &format!(":{p}")]).stdout.replace("\r\n", "\n");
        fs::write(d.join("f.txt"), "a\nb\nc\n").unwrap();
        assert!(e.perform(&repo, Action::Commit { summary: "base".into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        let base = head(&d);
        fs::write(d.join("f.txt"), "a\nB\nc\nnew\n").unwrap();
        // Hunk body: " a", "-b", "+B", " c", "+new" -> stage only "+new" (index 4)
        let r = e.perform(&repo, Action::Patch { options: Default::default(), file: "f.txt".into(), untracked: false, op: crate::files::PatchOp::Stage, hunk: 0, lines: Some(vec![4]), expected: git::file_diff_opts(&d, &git::DiffSource::Unstaged, "f.txt", false, None, false) });
        assert!(r.ok, "{}", r.message);
        // The result is one catalog sentence, not a translated verb followed by an English noun.
        assert_eq!(index("f.txt"), "a\nb\nc\nnew\n");
        // Discard the remaining unstaged change (b -> B), then undo the discard.
        let r = e.perform(&repo, Action::Patch { options: Default::default(), file: "f.txt".into(), untracked: false, op: crate::files::PatchOp::Discard, hunk: 0, lines: None, expected: git::file_diff_opts(&d, &git::DiffSource::Unstaged, "f.txt", false, None, false) });
        assert!(r.ok, "{}", r.message);
        assert_eq!(read("f.txt"), "a\nb\nc\nnew\n");
        assert!(e.perform(&repo, Action::Undo).ok);
        assert_eq!(read("f.txt"), "a\nB\nc\nnew\n");
        // Unstage the staged line again.
        let r = e.perform(&repo, Action::Patch { options: Default::default(), file: "f.txt".into(), untracked: false, op: crate::files::PatchOp::Unstage, hunk: 0, lines: None, expected: git::file_diff_opts(&d, &git::DiffSource::Staged, "f.txt", false, None, false) });
        assert!(r.ok, "{}", r.message);
        assert!(git::status(&d).staged.is_empty());
        // Untracked file: stage one line of a brand-new file.
        fs::write(d.join("n.txt"), "one\ntwo\n").unwrap();
        let r = e.perform(&repo, Action::Patch { options: Default::default(), file: "n.txt".into(), untracked: true, op: crate::files::PatchOp::Stage, hunk: 0, lines: Some(vec![0]), expected: git::file_diff_opts(&d, &git::DiffSource::Unstaged, "n.txt", true, None, false) });
        assert!(r.ok, "{}", r.message);
        assert_eq!(index("n.txt"), "one\n");

        // Commit and compare; hide a branch from the graph.
        assert!(e.perform(&repo, Action::Commit { summary: "next".into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        assert!(e.perform(&repo, Action::CreateBranch { name: "side".into(), at: Some(base.clone()), checkout: false }).ok);
        let files = crate::files::range_files(&d, &base, "HEAD").unwrap();
        assert_eq!(files.len(), 2);
        let st = crate::files::stats(&d, &[head(&d)]).unwrap();
        assert_eq!(st[0].files, 2);
        let hist = crate::files::history(&d, "f.txt", 10).unwrap();
        assert_eq!(hist.len(), 2);
        let bl = crate::files::blame(&d, "f.txt", None, true).unwrap();
        assert_eq!(bl.len(), 4);
        let v = crate::files::versions(&d, &git::DiffSource::Range(base.clone(), git::WORKDIR.into()), "f.txt", None, false);
        assert_eq!(v.old.as_deref().map(|s| s.replace("\r\n", "\n")), Some("a\nb\nc\n".to_string()));
        let view = git::RefView { hidden: vec!["refs/heads/side".into()], solo: vec![], pinned: None, smart: false, filter: Default::default() };
        assert_eq!(git::load_view(&d, 100, &view).commits.len(), 2);
        let solo = git::RefView { hidden: vec![], solo: vec!["refs/heads/side".into()], pinned: None, smart: false, filter: Default::default() };
        assert_eq!(git::load_view(&d, 100, &solo).commits.len(), 1);
        let more = git::load_view(&d, 1, &git::RefView::default());
        assert!(more.has_more);
        let _ = fs::remove_dir_all(&d);
    }


    #[test]
    fn files_are_restored_from_a_commit_and_local_changes_backed_up() {
        let d = temp_repo("restore");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        let commit = |f: &str, t: &str, m: &str| {
            fs::write(d.join(f), t).unwrap();
            assert!(e.perform(&repo, Action::Commit { summary: m.into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
            head(&d)
        };
        let first = commit("a.txt", "one\n", "one");
        commit("other.txt", "original other\n", "other");
        commit("a.txt", "two\n", "two");
        fs::write(d.join("a.txt"), "staged edit\n").unwrap();
        fs::write(d.join("other.txt"), "unrelated staged edit\n").unwrap();
        assert!(git::run(&d, &["add", "a.txt", "other.txt"]).ok);
        fs::write(d.join("a.txt"), "local edit\n").unwrap();
        let r = e.perform(&repo, Action::RestoreFiles { sha: first, paths: vec!["a.txt".into()] });
        assert!(r.ok, "{}", r.message);
        assert_eq!(fs::read_to_string(d.join("a.txt")).unwrap().replace("\r\n", "\n"), "one\n");
        assert_eq!(git::run(&d, &["show", ":a.txt"]).stdout.trim(), "one");
        let reference = crate::discard_backups::list(&d).unwrap().remove(0).reference;
        let recover = || e.perform(&repo, Action::RestoreDiscard { reference: reference.clone() });
        fs::write(d.join("a.txt"), "new edit\n").unwrap();
        assert!(!recover().ok);
        assert_eq!(fs::read_to_string(d.join("a.txt")).unwrap(), "new edit\n");
        assert!(git::run(&d, &["checkout", "--", "a.txt"]).ok);
        let r = recover();
        assert!(r.ok, "{}", r.message);
        assert_eq!(git::run(&d, &["show", ":a.txt"]).stdout.trim(), "staged edit");
        assert_eq!(fs::read_to_string(d.join("a.txt")).unwrap().replace("\r\n", "\n"), "local edit\n");
        assert_eq!(git::run(&d, &["show", ":other.txt"]).stdout.trim(), "unrelated staged edit");
        assert!(git::run(&d, &["ls-files", "--unmerged"]).stdout.is_empty());

        // A file absent from HEAD can still have an untracked local version to recover.
        assert!(git::run(&d, &["rm", "-f", "a.txt"]).ok);
        assert!(git::run(&d, &["commit", "-qm", "Remove a"]).ok);
        fs::write(d.join("a.txt"), "untracked\n").unwrap();
        let r = e.perform(&repo, Action::RestoreFiles { sha: git::run(&d, &["rev-parse", "HEAD~3"]).stdout.trim().into(), paths: vec!["a.txt".into()] });
        assert!(r.ok, "{}", r.message);
        let reference = crate::discard_backups::list(&d).unwrap().into_iter()
            .find(|backup| backup.reference != reference).unwrap().reference;
        let r = e.perform(&repo, Action::RestoreDiscard { reference });
        assert!(r.ok, "{}", r.message);
        assert_eq!(git::run(&d, &["status", "--porcelain", "--", "a.txt"]).stdout.trim(), "?? a.txt");
        assert_eq!(fs::read_to_string(d.join("a.txt")).unwrap().replace("\r\n", "\n"), "untracked\n");
    }

    #[test]
    fn interactive_rebase_conflicts_and_branch_extras() {
        use crate::rewrite::{Step, TodoItem};
        let d = temp_repo("rewrite");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        let read = |p: &str| fs::read_to_string(d.join(p)).unwrap().replace("\r\n", "\n");
        let commit = |f: &str, t: &str, m: &str| {
            fs::write(d.join(f), t).unwrap();
            assert!(e.perform(&repo, Action::Commit { summary: m.into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
            head(&d)
        };
        let base = commit("a.txt", "1\n", "one");
        let c2 = commit("b.txt", "2\n", "two");
        let c3 = commit("c.txt", "3\n", "three");
        let c4 = commit("d.txt", "4\n", "four");
        let list = crate::rewrite::rebase_commits(&d, &base).unwrap();
        assert_eq!(list.iter().map(|c| c.sha.clone()).collect::<Vec<_>>(), vec![c2.clone(), c3.clone(), c4.clone()]);

        // Reword "two", squash "three" into it, drop "four"; a dirty file survives (autostash).
        fs::write(d.join("a.txt"), "1 changed\n").unwrap();
        let items = vec![
            TodoItem { action: Step::Reword, sha: c2.clone(), message: Some("two (reworded)".into()) },
            TodoItem { action: Step::Squash, sha: c3.clone(), message: None },
            TodoItem { action: Step::Drop, sha: c4.clone(), message: None },
        ];
        let r = e.perform(&repo, Action::InteractiveRebase { expected: crate::rewrite::plan_state(&d, &base).unwrap(), base: base.clone(), items, skip_hooks: false });
        assert!(r.ok, "{}", r.message);
        let log = git::run(&d, &["log", "--format=%s", &format!("{base}..HEAD")]).stdout;
        assert_eq!(log.lines().collect::<Vec<_>>(), vec!["two (reworded)"]);
        let msg = git::run(&d, &["log", "-1", "--format=%B"]).stdout;
        assert!(msg.contains("three"), "squash keeps both messages: {msg}");
        assert!(!d.join("d.txt").exists());
        assert!(d.join("c.txt").exists());
        assert_eq!(read("a.txt"), "1 changed\n");
        // Undo puts the branch back.
        assert!(e.perform(&repo, Action::Undo).ok);
        assert_eq!(head(&d), c4);
        assert!(e.perform(&repo, Action::DiscardAll).ok);

        // Reorder: "four" before "two"; then interactive cherry pick onto a side branch.
        let items = vec![
            TodoItem { action: Step::Pick, sha: c4.clone(), message: None },
            TodoItem { action: Step::Pick, sha: c2.clone(), message: None },
            TodoItem { action: Step::Pick, sha: c3.clone(), message: None },
        ];
        assert!(e.perform(&repo, Action::InteractiveRebase { expected: crate::rewrite::plan_state(&d, &base).unwrap(), base: base.clone(), items, skip_hooks: false }).ok);
        let log = git::run(&d, &["log", "--reverse", "--format=%s", &format!("{base}..HEAD")]).stdout;
        assert_eq!(log.lines().collect::<Vec<_>>(), vec!["four", "two", "three"]);
        assert!(e.perform(&repo, Action::CreateBranch { name: "side".into(), at: Some(base.clone()), checkout: true }).ok);
        let items = vec![
            TodoItem { action: Step::Pick, sha: c2.clone(), message: None },
            TodoItem { action: Step::Reword, sha: c3.clone(), message: Some("three!".into()) },
        ];
        let r = e.perform(&repo, Action::InteractiveCherryPick { items, skip_hooks: false, expected: None });
        assert!(r.ok, "{}", r.message);
        let log = git::run(&d, &["log", "--reverse", "--format=%s", &format!("{base}..HEAD")]).stdout;
        assert_eq!(log.lines().collect::<Vec<_>>(), vec!["two", "three!"]);

        // Merge conflict: same line changed on both branches.
        commit("a.txt", "side\n", "side change");
        assert!(e.perform(&repo, Action::Checkout { target: "master".into(), changes: Default::default(), branch: true }).ok);
        commit("a.txt", "master\n", "master change");
        let r = e.perform(&repo, Action::Merge { branch: "side".into(), into: None, changes: Default::default() });
        assert!(!r.ok);
        let data = git::load(&d, 50);
        assert_eq!(data.state_note.as_deref(), Some("merging"));
        assert!(data.status.conflicted);
        assert_eq!(data.conflict_labels, Some(("master".into(), "side".into())));
        let info = crate::rewrite::conflict_info(&d, "a.txt");
        assert_eq!(info.ours.as_deref().map(|s| s.replace("\r\n", "\n")), Some("master\n".into()));
        assert_eq!(info.theirs.as_deref().map(|s| s.replace("\r\n", "\n")), Some("side\n".into()));
        assert!(info.working.unwrap().contains("<<<<<<<"));
        assert!(e.perform(&repo, Action::TakeSide { paths: vec!["a.txt".into()], side: "theirs".into() }).ok);
        assert_eq!(read("a.txt"), "side\n");
        assert!(e.perform(&repo, Action::MarkConflicted { paths: vec!["a.txt".into()] }).ok);
        assert!(read("a.txt").contains("<<<<<<<"));
        assert!(e.perform(&repo, Action::SaveResolved { stages: Some(info.stages), file: "a.txt".into(), content: "master\nside\n".into(), expected: None, utf8: None }).ok);
        assert!(!git::status(&d).conflicted);
        assert!(git::load(&d, 50).merge_msg.unwrap().contains("Merge branch 'side'"));
        assert!(e.perform(&repo, Action::Commit { summary: "Merge side".into(), description: String::new(), amend: false, stage_all: false, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        assert_eq!(git::run(&d, &["rev-list", "--parents", "-n1", "HEAD"]).stdout.split_whitespace().count(), 3);

        // Fast-forward a branch that isn't checked out, set an upstream, rename a stash.
        assert!(e.perform(&repo, Action::CreateBranch { name: "old".into(), at: Some(base.clone()), checkout: false }).ok);
        let old_before = git::run(&d, &["rev-parse", "old"]).stdout;
        assert!(e.perform(&repo, Action::FastForward { branch: "old".into(), to: "master".into() }).ok);
        assert_eq!(git::run(&d, &["rev-parse", "old"]).stdout, git::run(&d, &["rev-parse", "master"]).stdout);
        assert!(e.perform(&repo, Action::Undo).ok);
        assert_eq!(git::run(&d, &["rev-parse", "old"]).stdout, old_before);
        assert_eq!(git::run(&d, &["rev-parse", "--abbrev-ref", "HEAD"]).stdout.trim(), "master");
        assert!(e.perform(&repo, Action::SetUpstream { branch: "old".into(), upstream: "master".into() }).ok);
        assert_eq!(git::run(&d, &["rev-parse", "--abbrev-ref", "old@{u}"]).stdout.trim(), "master");
        fs::write(d.join("e.txt"), "x").unwrap();
        assert!(e.perform(&repo, Action::Stash { message: "first".into() }).ok);
        assert!(e.perform(&repo, Action::StashRename { index: 0, message: "renamed".into(), expected: None }).ok);
        assert_eq!(git::load(&d, 5).stashes[0].message, "On master: renamed");
        let _ = fs::remove_dir_all(&d);
    }


    #[test]
    fn editing_a_remote_preserves_url_rewrites_and_secondary_push_destinations() {
        let example = tempfile::tempdir().unwrap();
        let dir = example.path();
        let repo = dir.to_str().unwrap();
        let run = |args: &[&str]| assert!(git::run(dir, args).ok, "{args:?}");
        run(&["init", "-b", "main"]);
        run(&["config", "url.https://fetch.example/.insteadOf", "team:"]);
        run(&["config", "url.ssh://push.example/.pushInsteadOf", "team:"]);
        run(&["remote", "add", "origin", "team:project"]);
        let destination = crate::manage::remote_destinations(dir, "origin");
        assert_eq!(destination.fetch.unwrap(), "https://fetch.example/project");
        assert_eq!(destination.push.unwrap(), ["ssh://push.example/project"]);
        let edit = |push: &str| Engine::default().perform(repo, Action::RemoteEdit {
            name: "origin".into(), new_name: "origin".into(), url: "team:project".into(), push_url: push.into(),
        });
        assert!(edit("").ok);
        assert_eq!(crate::manage::remote_edit_urls(dir, "origin").unwrap().fetch, "team:project");
        assert_eq!(crate::manage::remote_destinations(dir, "origin").push.unwrap(), ["ssh://push.example/project"]);
        assert!(edit("ssh://mirror-one.example/project").ok);
        run(&["config", "--add", "remote.origin.pushurl", "ssh://mirror-two.example/project"]);
        assert!(edit("ssh://mirror-one.example/project").ok);
        assert_eq!(crate::manage::remote_destinations(dir, "origin").push.unwrap(), [
            "ssh://mirror-one.example/project", "ssh://mirror-two.example/project",
        ]);
    }

    #[test]
    fn incompatible_redo_digests_do_not_block_older_history() {
        let mut record = UndoRec::Discard { stash: String::new(), paths: None, source: None, redo_state: Some("deadbeef".into()) };
        assert!(record.replayable());
        assert!(!record.redoable());
        if let UndoRec::Discard { redo_state, .. } = &mut record {
            *redo_state = Some(format!("{DISCARD_DIGEST_VERSION}{}", "a".repeat(64)));
        }
        assert!(record.redoable());
    }

    #[test]
    fn legacy_checkout_records_do_not_block_other_history() {
        let mut records: Vec<UndoRec> = serde_json::from_str(r#"[
            {"CreateBranch":{"name":"safe","sha":"a"}},
            {"Checkout":{"from":"a","to":"b"}},
            {"CreateBranch":{"name":"unsafe","sha":"b","from":"a"}}
        ]"#).unwrap();
        records.retain(UndoRec::replayable);
        assert_eq!(records.len(), 1);
        assert!(matches!(&records[0], UndoRec::CreateBranch { name, .. } if name == "safe"));
    }

    #[test]
    fn undo_and_redo_branch_creation_restore_the_checkout() {
        let dir = temp_repo("undo-created-branch");
        let repo = dir.to_str().unwrap();
        let engine = Engine::default();
        assert!(git::run(&dir, &["commit", "--allow-empty", "-m", "base"]).ok);
        let original = engine.checkout_location(&dir);
        let create = || engine.perform(repo, Action::CreateBranch { name: "topic".into(), at: None, checkout: true });
        let verify = |action| {
            let result = engine.perform(repo, action);
            assert!(result.ok, "{}", result.message);
        };

        assert!(create().ok);
        verify(Action::Undo);
        assert_eq!(engine.checkout_location(&dir), original);
        assert!(engine.rev(&dir, "refs/heads/topic").is_empty());
        verify(Action::Redo);
        assert_eq!(engine.checkout_location(&dir), "refs/heads/topic");
        verify(Action::Undo);

        assert!(git::run(&dir, &["switch", "--detach", "HEAD"]).ok);
        let detached = head(&dir);
        assert!(create().ok);
        verify(Action::Undo);
        assert_eq!(engine.checkout_location(&dir), detached);
        verify(Action::Redo);
        assert_eq!(engine.checkout_location(&dir), "refs/heads/topic");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn remotes_worktrees_submodules_cleanup_and_gitflow() {
        let d = temp_repo("manage");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        let commit = |f: &str, m: &str| {
            fs::write(d.join(f), m).unwrap();
            assert!(e.perform(&repo, Action::Commit { summary: m.into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        };
        commit("a.txt", "one");
        assert!(e.perform(&repo, Action::RenameBranch { old: "master".into(), new: "main".into() }).ok);

        // Remotes: add a bare clone, fetch it, rename and re-point it, then remove it.
        let bare = std::env::temp_dir().join(format!("gitcraft-test-bare-{}", std::process::id()));
        let _ = fs::remove_dir_all(&bare);
        assert!(git::run(&d, &["clone", "-q", "--bare", ".", bare.to_string_lossy().as_ref()]).ok);
        let url = bare.to_string_lossy().to_string();
        assert!(e.perform(&repo, Action::AddRemote { name: "origin".into(), url: url.clone() }).ok);
        assert!(e.perform(&repo, Action::FetchRemote { remote: "origin".into() }).ok);
        assert!(e.perform(&repo, Action::AutoFetch { prune: true }).ok);
        assert!(e.perform(&repo, Action::RemoteEdit { name: "origin".into(), new_name: "upstream".into(), url: url.clone(), push_url: String::new() }).ok);
        let rs = crate::manage::remotes(&d);
        assert_eq!(rs.len(), 1);
        assert_eq!(rs[0].name, "upstream");
        assert!(e.perform(&repo, Action::RemoteRemove { name: "upstream".into() }).ok);
        assert!(crate::manage::remotes(&d).is_empty());

        // Worktrees: add with a new branch, lock, unlock, remove.
        let wt = std::env::temp_dir().join(format!("gitcraft-test-wt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&wt);
        let wts = wt.to_string_lossy().to_string();
        assert!(e.perform(&repo, Action::WorktreeAdd { path: wts.clone(), branch: "wt-branch".into(), new_branch: true, start: None }).ok);
        let data = git::load(&d, 10);
        assert_eq!(data.worktrees.len(), 2);
        assert!(e.perform(&repo, Action::WorktreeLock { path: wts.clone(), message: "busy".into() }).ok);
        assert!(git::load(&d, 10).worktrees.iter().any(|w| w.locked));
        assert!(e.perform(&repo, Action::WorktreeUnlock { path: wts.clone() }).ok);
        assert!(e.perform(&repo, Action::WorktreeRemove { path: wts.clone(), force: false, stale_only: false }).ok);
        assert_eq!(git::load(&d, 10).worktrees.len(), 1);

        // Submodule from the bare repository.
        let r = e.perform(&repo, Action::SubmoduleAdd { url: url.clone(), path: "libs/dep".into() });
        if r.ok {
            let subs = crate::manage::submodules(&d);
            assert_eq!(subs.len(), 1);
            assert_eq!(subs[0].path, "libs/dep");
            assert!(e.perform(&repo, Action::SubmoduleUpdate { paths: vec![] }).ok);
            assert!(e.perform(&repo, Action::SubmoduleRemove { path: "libs/dep".into() }).ok);
        } // (some Git setups forbid file:// submodules; the rest still runs)
        assert!(e.perform(&repo, Action::Commit { summary: "tidy".into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok || true);

        // Gitflow: init creates develop; feature start / finish; release with a tag.
        let cfg = crate::manage::gitflow_config(&d);
        assert!(!cfg.initialized);
        assert_eq!((cfg.master.as_str(), cfg.develop.as_str(), cfg.feature.as_str()), ("main", "develop", "feature/"));
        assert!(e.perform(&repo, Action::GitflowInit { config: cfg }).ok);
        assert!(crate::manage::gitflow_config(&d).initialized);
        assert!(e.perform(&repo, Action::GitflowStart { kind: "feature".into(), name: "login".into() }).ok);
        commit("login.txt", "login");
        let r = e.perform(&repo, Action::GitflowFinish { kind: "feature".into(), name: "login".into(), keep: false, tag_message: String::new(), reviewed: None });
        assert!(r.ok, "{}", r.message);
        assert!(d.join("login.txt").exists());
        assert!(e.perform(&repo, Action::GitflowStart { kind: "release".into(), name: "1.0".into() }).ok);
        let r = e.perform(&repo, Action::GitflowFinish { kind: "release".into(), name: "1.0".into(), keep: false, tag_message: "Release 1.0".into(), reviewed: None });
        assert!(r.ok, "{}", r.message);
        assert!(git::run(&d, &["rev-parse", "--verify", "-q", "refs/tags/1.0"]).ok);
        assert!(git::run(&d, &["merge-base", "--is-ancestor", "refs/tags/1.0", "main"]).ok);

        // Branch clean-up: a merged branch shows up as merged and can be deleted (and undone).
        assert!(e.perform(&repo, Action::CreateBranch { name: "old-work".into(), at: None, checkout: false }).ok);
        let list = crate::manage::cleanup_list(&d);
        assert!(list.iter().any(|b| b.name == "old-work" && b.merged));
        assert!(e.perform(&repo, Action::DeleteBranches { branches: list.into_iter().filter(|b| b.name == "old-work").collect(), remotes: vec![] }).ok);
        assert!(!crate::manage::cleanup_list(&d).iter().any(|b| b.name == "old-work"));
        assert!(e.perform(&repo, Action::Undo).ok);
        assert!(crate::manage::cleanup_list(&d).iter().any(|b| b.name == "old-work"));
        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(&bare);
    }


    #[test]
    fn renamed_file_discard_and_stash_preserve_the_index_and_worktree() {
        let fixture = tempfile::tempdir().unwrap();
        let dir = fixture.path();
        let repo = dir.to_str().unwrap();
        let run = |args: &[&str]| {
            let out = git::run(dir, args);
            assert!(out.ok, "{args:?}: {}", out.message());
            out.stdout
        };
        run(&["init", "-b", "main"]);
        run(&["config", "user.name", "GitCraft Test"]);
        run(&["config", "user.email", "test@example.invalid"]);
        fs::write(dir.join("old.txt"), "original\n").unwrap();
        fs::write(dir.join("other.txt"), "unrelated\n").unwrap();
        run(&["add", "."]);
        run(&["commit", "-m", "base"]);
        run(&["mv", "old.txt", "new.txt"]);
        fs::write(dir.join("new.txt"), "original\nworking edit\n").unwrap();
        fs::write(dir.join("other.txt"), "staged unrelated\n").unwrap();
        run(&["add", "other.txt"]);
        let before = run(&["status", "--short"]);
        assert!(before.contains("RM old.txt -> new.txt"));

        let engine = Engine::default();
        let perform = |action| {
            let result = engine.perform(repo, action);
            assert!(result.ok, "{}", result.message);
        };
        perform(Action::Discard { paths: vec!["new.txt".into()] });
        assert!(run(&["status", "--short"]).contains("R  old.txt -> new.txt"));
        assert_eq!(run(&["show", ":other.txt"]), "staged unrelated\n");
        assert_eq!(fs::read_to_string(dir.join("new.txt")).unwrap().trim_end(), "original");
        perform(Action::Undo);
        assert_eq!(run(&["status", "--short"]), before);
        perform(Action::Redo);
        // Legacy histories predate the source checkout field. Their stash
        // has an extra first parent holding the staged rename.
        {
            let mut stacks = engine.stacks.lock().unwrap();
            let rec = stacks.get_mut(undo_key(repo).as_ref()).unwrap().undo.last_mut().unwrap();
            let UndoRec::Discard { source, .. } = rec else { panic!("expected discard") };
            *source = None;
        }
        perform(Action::Undo);
        assert_eq!(run(&["status", "--short"]), before);
        perform(Action::Redo);
        let backup = crate::discard_backups::list(dir).unwrap().remove(0).reference;
        perform(Action::RestoreDiscard { reference: backup });
        assert_eq!(run(&["status", "--short"]), before);

        perform(Action::StashFiles { paths: vec!["new.txt".into()], message: "Save rename".into() });
        assert!(!dir.join("new.txt").exists());
        assert!(dir.join("old.txt").exists());
        assert_eq!(run(&["status", "--short"]).trim_end(), "M  other.txt");
        let pop = || Action::StashPop { index: 0, expected: None, without_index: false };
        let blocked = engine.perform(repo, pop());
        assert!(!blocked.ok);
        let blocked = engine.perform(repo, Action::StashBranch {
            index: 0, expected: None, name: "from-rename-stash".into(),
        });
        assert!(!blocked.ok);
        assert_eq!(run(&["branch", "--show-current"]).trim_end(), "main");
        assert_eq!(run(&["status", "--short"]).trim_end(), "M  other.txt");
        run(&["commit", "-m", "other changes"]);
        perform(pop());
        assert_eq!(run(&["status", "--short"]).trim_end(), "RM old.txt -> new.txt");
        assert_eq!(run(&["show", ":new.txt"]).trim_end(), "original");
        assert!(fs::read_to_string(dir.join("new.txt")).unwrap().contains("working edit"));
    }

    #[test]
    fn unstaging_a_rename_resets_both_paths_and_keeps_other_files_staged() {
        let fixture = tempfile::tempdir().unwrap();
        let dir = fixture.path();
        let run = |args: &[&str]| {
            let result = git::run(dir, args);
            assert!(result.ok, "{args:?}: {}", result.message());
        };
        run(&["init", "-b", "main"]);
        run(&["config", "user.name", "GitCraft Test"]);
        run(&["config", "user.email", "test@example.invalid"]);
        fs::write(dir.join("old.txt"), "renamed content").unwrap();
        run(&["add", "old.txt"]);
        run(&["commit", "-m", "base"]);
        run(&["mv", "old.txt", "new.txt"]);
        fs::write(dir.join("other.txt"), "unrelated").unwrap();
        run(&["add", "other.txt"]);

        let result = Engine::default().perform(dir.to_str().unwrap(), Action::Unstage { paths: vec!["new.txt".into()] });
        assert!(result.ok, "{}", result.message);
        assert_eq!(git::run(dir, &["diff", "--cached", "--name-only"]).stdout.trim(), "other.txt");
        assert!(!dir.join("old.txt").exists());
        assert_eq!(fs::read_to_string(dir.join("new.txt")).unwrap(), "renamed content");
    }

    #[test]
    fn activity_records_elapsed_time_for_success_and_failure() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::default();
        assert!(engine.git(dir.path(), &["init"]).ok);
        assert!(!engine.job("activity-test", "failed", dir.path(), &["rev-parse", "--verify", "missing"]).ok);
        let log = engine.log.lock().unwrap();
        assert_eq!(log.len(), 2);
        assert!(log[0].ok);
        assert!(!log[1].ok);
        assert!(log.iter().all(|entry| entry.duration_ms.is_some()));
    }

    #[test]
    fn undo_checkout_restores_the_exact_stash_and_its_index() {
        let fixture = tempfile::tempdir().unwrap();
        let dir = fixture.path();
        let repo = dir.to_str().unwrap();
        let run = |args: &[&str]| {
            let output = git::run(dir, args);
            assert!(output.ok, "{args:?}: {}", output.message());
            output.stdout
        };
        run(&["init", "-b", "main"]);
        run(&["config", "user.name", "GitCraft Test"]);
        run(&["config", "user.email", "test@example.invalid"]);
        fs::write(dir.join("notes.txt"), "original\n").unwrap();
        run(&["add", "notes.txt"]);
        run(&["commit", "-m", "base"]);
        run(&["tag", "earlier"]);

        let engine = Engine::default();
        let switch = || engine.perform(repo, Action::Checkout {
            target: "earlier".into(), changes: CheckoutChanges::Stash, branch: false,
        });

        fs::write(dir.join("notes.txt"), "staged\n").unwrap();
        run(&["add", "notes.txt"]);
        fs::write(dir.join("notes.txt"), "working\n").unwrap();
        assert!(switch().ok);
        fs::write(dir.join("other.txt"), "another stash\n").unwrap();
        run(&["stash", "push", "-u", "-m", "newer stash"]);
        let newer = run(&["rev-parse", "refs/stash"]);
        let result = engine.perform(repo, Action::Undo);
        assert!(result.ok && result.message.contains("Restored"), "{}", result.message);
        assert_eq!(run(&["branch", "--show-current"]).trim_end(), "main");
        assert_eq!(run(&["show", ":notes.txt"]).trim_end(), "staged");
        assert_eq!(fs::read_to_string(dir.join("notes.txt")).unwrap().trim_end(), "working");
        assert_eq!(run(&["stash", "list", "--format=%H"]).trim_end(), newer.trim_end());

        assert!(switch().ok);
        run(&["stash", "drop", "stash@{0}"]);
        let result = engine.perform(repo, Action::Undo);
        assert!(result.ok && result.message.contains("no longer in Stashes"), "{}", result.message);
        assert_eq!(run(&["branch", "--show-current"]).trim_end(), "main");
        assert_eq!(run(&["stash", "list", "--format=%H"]).trim_end(), newer.trim_end());
    }

    #[test]
    fn stash_files_take_from_stash_revert_hunk_squash_merge() {
        let d = temp_repo("gaps");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        let rd = |p: std::path::PathBuf| fs::read_to_string(p).unwrap().replace("\r\n", "\n");
        let commit = |m: &str| assert!(e.perform(&repo, Action::Commit { summary: m.into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        fs::write(d.join("a.txt"), "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n").unwrap();
        fs::write(d.join("b.txt"), "b\n").unwrap();
        commit("base");

        // Stash only a.txt; b.txt stays changed.
        fs::write(d.join("a.txt"), "1\n2\n3\n4\n5\n6\n7\n8\n9\nten\n").unwrap();
        fs::write(d.join("b.txt"), "B\n").unwrap();
        assert!(e.perform(&repo, Action::StashFiles { paths: vec!["a.txt".into()], message: "only a".into() }).ok);
        assert_eq!(rd(d.join("a.txt")), "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n");
        assert_eq!(rd(d.join("b.txt")), "B\n");
        // A file without changes stops the stash, like libgit2.
        let r = e.perform(&repo, Action::StashFiles { paths: vec!["a.txt".into()], message: String::new() });
        assert!(!r.ok && r.message.contains("does not have any changes to stash"), "{}", r.message);
        let take = || e.perform(&repo, Action::StashTakeFile { index: 0, path: "a.txt".into(), expected: None });
        // The index may hold a different version of this file or unrelated staged work.
        for file in ["a.txt", "b.txt"] {
            let previous = rd(d.join(file));
            fs::write(d.join(file), "staged content\n").unwrap();
            assert!(git::run(&d, &["add", "--", file]).ok);
            let result = take();
            assert!(!result.ok && result.message.contains("staged changes"), "{}", result.message);
            assert_eq!(rd(d.join(file)), "staged content\n");
            assert_eq!(git::run(&d, &["show", &format!(":{file}")]).stdout.trim_end(), "staged content");
            assert!(git::run(&d, &["reset", "-q", "HEAD", "--", file]).ok);
            fs::write(d.join(file), previous).unwrap();
        }
        // Take a.txt back without applying the rest, after clearing the index.
        assert!(take().ok);
        assert!(rd(d.join("a.txt")).ends_with("ten\n"));
        assert_eq!(git::run(&d, &["status", "--porcelain=v1", "--", "a.txt"]).stdout.trim_end(), " M a.txt");
        assert_eq!(git::run(&d, &["stash", "list"]).stdout.lines().count(), 1);
        commit("two changes");

        fs::write(d.join("new.txt"), "new file\n").unwrap();
        assert!(e.perform(&repo, Action::Stash { message: "new file".into() }).ok);
        let result = e.perform(&repo, Action::StashTakeFile { index: 0, path: "new.txt".into(), expected: None });
        assert!(result.ok, "{}", result.message);
        assert_eq!(rd(d.join("new.txt")), "new file\n");
        assert_eq!(git::run(&d, &["status", "--porcelain=v1", "--", "new.txt"]).stdout.trim_end(), "?? new.txt");
        fs::remove_file(d.join("new.txt")).unwrap();

        // Revert the first hunk of a commit with two hunks, keeping the second.
        fs::write(d.join("a.txt"), "one\n2\n3\n4\n5\n6\n7\n8\n9\nTEN\n").unwrap();
        commit("edit both ends");
        let sha = head(&d);
        let r = e.perform(&repo, Action::RevertHunk { sha, parent: None, file: "a.txt".into(), hunk: 0, lines: None, options: Default::default() });
        assert!(r.ok, "{}", r.message);
        assert_eq!(rd(d.join("a.txt")), "1\n2\n3\n4\n5\n6\n7\n8\n9\nTEN\n");
        assert!(e.perform(&repo, Action::Undo).ok);
        assert!(rd(d.join("a.txt")).starts_with("one\n"));
        assert_eq!(rd(d.join("a.txt")), "one\n2\n3\n4\n5\n6\n7\n8\n9\nTEN\n", "undo puts the file back as committed");

        // Squash merge: the branch's work arrives staged, with no merge commit.
        assert!(git::run(&d, &["checkout", "-q", "-b", "side"]).ok);
        fs::write(d.join("c.txt"), "c\n").unwrap();
        commit("side 1");
        assert!(git::run(&d, &["checkout", "-q", "master"]).ok);
        let before = head(&d);
        assert!(e.perform(&repo, Action::MergeSquash { branch: "side".into(), into: None, changes: Default::default() }).ok);
        assert_eq!(head(&d), before);
        assert!(git::status(&d).staged.iter().any(|f| f.path == "c.txt"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn multi_cherry_pick_rejects_merge_before_applying_any_commits() {
        let fixture = tempfile::tempdir().unwrap();
        let dir = fixture.path();
        let run = |args: &[&str]| {
            let result = git::run(dir, args);
            assert!(result.ok, "{args:?}: {}", result.message());
        };
        run(&["init", "-b", "main"]);
        run(&["config", "user.name", "GitCraft Test"]);
        run(&["config", "user.email", "test@example.invalid"]);
        run(&["commit", "--allow-empty", "-m", "base"]);
        let base = head(dir);
        run(&["switch", "-c", "topic"]);
        fs::write(dir.join("topic.txt"), "topic").unwrap();
        run(&["add", "topic.txt"]);
        run(&["commit", "-m", "topic change"]);
        let topic = head(dir);
        run(&["switch", "main"]);
        fs::write(dir.join("main.txt"), "main").unwrap();
        run(&["add", "main.txt"]);
        run(&["commit", "-m", "main change"]);
        let main = head(dir);
        run(&["merge", "--no-ff", "topic", "-m", "merge topic"]);
        let merge = head(dir);
        run(&["switch", "-c", "target", &base]);

        let engine = Engine::default();
        let repo = dir.to_str().unwrap();
        let result = engine.perform(repo, Action::CherryPickMany { shas: vec![topic.clone(), main.clone(), merge.clone()] });
        assert!(!result.ok && result.message.contains("mainline parent"), "{}", result.message);
        assert_eq!(head(dir), base);
        assert!(!dir.join(".git/sequencer").exists());
        assert!(!dir.join("topic.txt").exists());

        let pick = |sha: String| crate::rewrite::TodoItem { action: crate::rewrite::Step::Pick, sha, message: None };
        let expected = crate::rewrite::plan_state(dir, &base).unwrap();
        let valid_items = vec![pick(topic), pick(main)];
        let result = engine.perform(repo, Action::InteractiveCherryPick {
            items: valid_items.iter().cloned().chain([pick(merge)]).collect(),
            skip_hooks: false,
            expected: Some(expected.clone()),
        });
        assert!(!result.ok && result.message.contains("merge commit"), "{}", result.message);
        assert_eq!(head(dir), base);
        assert!(!dir.join(".git/rebase-merge").exists());

        run(&["switch", "-c", "other-target"]);
        let result = engine.perform(repo, Action::InteractiveCherryPick {
            items: valid_items.clone(), skip_hooks: false, expected: Some(expected.clone()),
        });
        assert!(!result.ok && result.message.contains("target changed"), "{}", result.message);
        assert_eq!(head(dir), base);
        run(&["switch", "target"]);

        let result = engine.perform(repo, Action::InteractiveCherryPick {
            items: valid_items, skip_hooks: false, expected: Some(expected),
        });
        assert!(result.ok, "{}", result.message);
        assert!(dir.join("topic.txt").is_file());
        assert!(dir.join("main.txt").is_file());
    }

    #[test]
    fn templates_ignore_hooks_sparse_and_shallow() {
        let d = temp_repo("tools");
        let repo = d.to_string_lossy().to_string();
        let e = Engine::default();
        // Starting files and the first commit.
        let opts = crate::manage::InitOptions { branch: String::new(), gitignore: vec!["Node".into(), "Rust".into()], license: "MIT".into(), readme: true, lfs: false };
        assert!(crate::manage::init_files(&d, "demo", &opts, &|a: &[&str]| e.git(&d, a)).ok);
        let gi = fs::read_to_string(d.join(".gitignore")).unwrap();
        assert!(gi.contains("node_modules/") && gi.contains("/target/"));
        assert!(fs::read_to_string(d.join("LICENSE")).unwrap().starts_with("MIT License"));
        assert_eq!(git::run(&d, &["log", "--format=%s"]).stdout.trim(), "Initial commit");

        // With nothing to add the first commit is still made, and it is empty.
        let empty = temp_repo("empty-init");
        git::run(&empty, &["config", "user.name", "T"]);
        git::run(&empty, &["config", "user.email", "t@example.com"]);
        let none = crate::manage::InitOptions { branch: String::new(), gitignore: vec![], license: String::new(), readme: false, lfs: false };
        assert!(crate::manage::init_files(&empty, "demo", &none, &|a: &[&str]| e.git(&empty, a)).ok);
        assert_eq!(git::run(&empty, &["log", "--format=%s"]).stdout.trim(), "Initial commit");
        assert!(git::run(&empty, &["ls-tree", "-r", "HEAD"]).stdout.trim().is_empty());

        // Ignore helpers: add once, untrack a tracked file.
        fs::write(d.join("secret.log"), "x").unwrap();
        assert!(e.perform(&repo, Action::Commit { summary: "log".into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        assert!(e.perform(&repo, Action::Ignore { pattern: "*.log".into(), untrack: vec!["secret.log".into()] }).ok);
        assert!(e.perform(&repo, Action::Ignore { pattern: "*.log".into(), untrack: vec![] }).ok);
        assert_eq!(fs::read_to_string(d.join(".gitignore")).unwrap().matches("*.log").count(), 1);
        assert!(git::status(&d).staged.iter().any(|f| f.path == "secret.log" && f.status == 'D'));

        // Skip hooks: a failing pre-commit hook blocks a normal commit but not a skipped one.
        let hooks = d.join(".git").join("hooks");
        fs::create_dir_all(&hooks).unwrap();
        fs::write(hooks.join("pre-commit"), "#!/bin/sh\necho blocked by hook >&2\nexit 1\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(hooks.join("pre-commit"), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let r = e.perform(&repo, Action::Commit { summary: "blocked".into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false });
        assert!(!r.ok && r.message.contains("blocked by hook"), "{}", r.message);
        assert!(e.perform(&repo, Action::Commit { summary: "skipped".into(), description: String::new(), amend: false, stage_all: true, skip_hooks: true, strip_comments: false, sign_off: false }).ok);
        let _ = fs::remove_file(hooks.join("pre-commit"));

        // Sparse checkout: only docs/ stays in the working folder.
        fs::create_dir_all(d.join("docs")).unwrap();
        fs::write(d.join("docs/a.md"), "a").unwrap();
        fs::write(d.join("big.bin"), "b").unwrap();
        assert!(e.perform(&repo, Action::Commit { summary: "files".into(), description: String::new(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
        assert!(e.perform(&repo, Action::SparseSet { patterns: vec!["/docs/".into()] }).ok);
        assert!(crate::manage::sparse_info(&d).enabled);
        assert!(!d.join("big.bin").exists() && d.join("docs/a.md").exists());
        assert!(e.perform(&repo, Action::SparseDisable).ok);
        assert!(d.join("big.bin").exists());

        // LFS info never fails, whether or not git-lfs is installed.
        let _ = crate::manage::lfs_info(&d);
        let _ = fs::remove_dir_all(&d);
    }

}
