//! A branch-menu push can target a fork while the branch continues to pull from upstream.
use super::{config_value, git, push_merge_ref, push_remote, valid_undo_oid, Engine, PushReview, RemoteBranch};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A configured upstream branch that has no remote-tracking branch yet, such as
/// `origin/feature` for a new local branch. Pushing can create it on the remote.
/// The window shows it for confirmation; creating it checks that every field still holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingUpstream {
    /// The local branch, without `refs/heads/`.
    pub branch: String,
    pub remote: String,
    /// The upstream branch on the remote, such as `refs/heads/feature`.
    pub merge: String,
    /// The upstream as Git shows it, such as `origin/feature`.
    pub name: String,
    /// The remote's only URL, used both to fetch and to push.
    pub url: String,
}

/// The branch's upstream when it is a single branch on the remote the branch pushes to,
/// Git has no remote-tracking branch for it, and the remote has one URL for fetching and
/// pushing. Otherwise `None`: the push goes elsewhere or to several places, the
/// configuration is unusual, or the upstream exists.
pub(super) fn missing_upstream(dir: &Path, branch: &str) -> Option<MissingUpstream> {
    let remote = config_value(dir, &format!("branch.{branch}.remote"));
    let merge = push_merge_ref(dir, branch).ok()?;
    if remote.is_empty() || remote == "." || !merge.starts_with("refs/heads/") || push_remote(dir, branch).ok()? != remote {
        return None;
    }
    if git::run(dir, &["rev-parse", "--verify", "--quiet", "--end-of-options", &format!("refs/heads/{branch}@{{upstream}}")]).ok {
        return None;
    }
    // Git pushes to every push URL. Creating the branch in only some of them, or in a
    // repository the remote doesn't fetch from, would leave a misleading upstream.
    let urls = git::run(dir, &["remote", "get-url", "--push", "--all", "--", &remote]);
    let mut lines = urls.stdout.lines();
    let (Some(url), None) = (lines.next(), lines.next()) else { return None };
    if !urls.ok || !matches_fetch_url(dir, &remote, url) {
        return None;
    }
    let name = git::run(dir, &["for-each-ref", "--format=%(upstream:short)", "--", &format!("refs/heads/{branch}")]);
    let name = name.stdout.trim();
    (!name.is_empty() && name.lines().count() == 1).then(|| MissingUpstream {
        branch: branch.to_owned(), remote, merge, name: name.to_owned(), url: url.to_owned(),
    })
}

/// The error for a push whose upstream is missing. When pushing can create it,
/// the message offers that, and the window asks before creating the branch.
pub(super) fn upstream_gone_message(dir: &Path, branch: &str, merge: &str) -> String {
    match missing_upstream(dir, branch) {
        Some(missing) => tr!("core-git-push-remote-branch-missing", upstream = missing.name),
        None => tr!("core-git-pull-upstream-gone", upstream = merge),
    }
}

pub(super) fn branch_destination<'a>(dir: &Path, branch: &str, remote: &str, merge: &'a str, source: &'a str) -> Result<&'a str, String> {
    // A separate push remote has its own branch namespace. Leave the pull configuration alone.
    if merge.is_empty() || remote != config_value(dir, &format!("branch.{branch}.remote")) {
        return Ok(source);
    }
    if !merge.starts_with("refs/heads/") {
        return Err(tr!("core-git-the-branch-upstream-must-point-to").into());
    }
    if !git::run(dir, &["rev-parse", "--verify", "--end-of-options", &format!("{branch}@{{upstream}}")]).ok {
        return Err(upstream_gone_message(dir, branch, merge));
    }
    Ok(merge)
}

impl Engine {
    /// Create the reviewed missing upstream from the local branch. The lease with an empty
    /// expected value makes the remote refuse the push if the branch exists there after all.
    pub(super) fn create_missing_upstream(&self, repo: &str, dir: &Path, reviewed: &MissingUpstream) -> git::GitOut {
        if missing_upstream(dir, &reviewed.branch).as_ref() != Some(reviewed) {
            return git::GitOut::failed(tr!("core-git-the-upstream-changed-review-push-again"));
        }
        let lease = format!("--force-with-lease={}:", reviewed.merge);
        let refspec = format!("refs/heads/{}:{}", reviewed.branch, reviewed.merge);
        self.job(repo, "push", dir, &["push", "--no-follow-tags", "--progress", &lease, "--", &reviewed.remote, &refspec])
    }

    pub(super) fn push_reviewed(&self, repo: &str, dir: &Path, review: &PushReview) -> git::GitOut {
        // Use the reviewed object and URL even if HEAD or the remote changes after validation.
        let guard = format!("--force-with-lease={}:{}", review.remote_ref, review.remote_oid);
        let refspec = format!("{}:{}", review.head, review.remote_ref);
        let started = std::time::Instant::now();
        // Some versions of Git associate a raw push URL with an existing
        // remote and advance its fetch tracking refs. This command-only
        // remote has no fetch mapping. Refresh only the checked mapping below.
        let out = self.jobs.run_reviewed_push(&format!("{repo}|push"), dir, &review.url, &guard, &refspec);
        self.record_timed(
            Some(dir),
            msg!("core-git-operation-push"),
            &format!("git push --force-with-lease {} {}:{}", review.remote, review.branch, review.remote_ref),
            &out,
            started,
        );
        if out.ok {
            refresh_tracking(dir, review);
        }
        out
    }
}

pub(super) fn matches_fetch_url(dir: &Path, remote: &str, url: &str) -> bool {
    let fetch = git::run(dir, &["remote", "get-url", "--all", "--", remote]);
    fetch.ok && fetch.stdout.lines().eq([url])
}

/// The command-only remote has no tracking ref of its own. Update only a
/// uniquely mapped tracking ref for the same fetch URL, without racing another fetch.
fn refresh_tracking(dir: &Path, review: &PushReview) {
    if !valid_undo_oid(&review.tracking_oid) || !matches_fetch_url(dir, &review.remote, &review.url) {
        return;
    }
    let out = git::run(dir, &["for-each-ref", "--format=%(refname)%00%(push)", &review.branch]);
    let Some(name) = out.stdout.lines().find_map(|line| line.strip_prefix(&review.branch)?.strip_prefix("\0refs/remotes/")) else {
        return;
    };
    let Ok(mapped) = RemoteBranch::from_tracking(dir, name, review.tracking_oid.clone()) else {
        return;
    };
    if mapped.remote != review.remote || mapped.reference != review.remote_ref {
        return;
    }
    git::run(dir, &["update-ref", "--no-deref", &mapped.tracking, &review.head, &review.tracking_oid]);
}
