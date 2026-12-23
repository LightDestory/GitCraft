# Messages from Git operations (the back end).
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## actions.rs

core-git-the-branch-commit-or-push-destination = The branch, commit or push destination changed while checking the remote.
core-git-force-push-requires-a-local-branch = Force push requires a local branch.
core-git-the-current-branch-is-no-longer = The current branch is no longer available.
core-git-set-a-single-push-destination-for = Set a single push destination for this branch before forcing a push.
core-git-this-push-mapping-requires-an-explicit = This push mapping requires an explicit destination before force push.
core-git-the-push-destination-could-not-be = The push destination could not be resolved.
core-git-force-push-requires-a-branch-destination = Force push requires a branch destination.
core-git-force-push-requires-one-explicitly-reviewed = Force push requires one explicitly reviewed push URL.
# $kind is the reference type: branch or tag.
core-git-enter-a-name =
    { $kind ->
        [branch] Enter a branch name.
       *[tag] Enter a tag name.
    }
core-git-unknown-git-reference-type = Unknown Git reference type.
# $kind is the reference type: branch or tag.
core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Enter a valid branch name. Git reserves leading dashes and some characters.
       *[tag] Enter a valid tag name. Git reserves leading dashes and some characters.
    }
core-git-no-local-changes-to-save = No local changes to save
core-git-there-are-no-changes-to-discard = There are no changes to discard.
core-git-resolve-the-conflicts-in-working-changes = Resolve the conflicts in Working Changes. The stash was kept.
core-git-pulled-successfully-but-reapplying-your-local = Pulled successfully, but reapplying your local changes caused conflicts.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-checkout-and-restore-stashed-changes = checkout { $to } and restore stashed changes
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-checkout = checkout { $to }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-create-branch = create branch { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-delete-branch = delete branch { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-rename-branch = rename { $from } to { $to }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-create-tag = create tag { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-reset = reset
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-delete-tag = delete tag { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-discard-changes = discard changes
core-git-undo-history-exceeds-the-storage-limit = Undo history exceeds the storage limit.
core-git-undo-history-is-not-a-regular-file = Undo history is not a regular file.
core-git-invalid-undo-storage-path = Invalid undo storage path.
core-git-operation-branch = Branch
core-git-operation-checkout = Checkout
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Configuration
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Inspect
core-git-operation-merge = Merge
core-git-operation-other = Other
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Remote
core-git-operation-repository-setup = Repository setup
core-git-operation-revert = Revert
# A kind of Git operation, as the Activity Log filters them.
core-git-operation-stage = Stage
core-git-operation-stash = Stash
core-git-operation-submodule = Submodule
core-git-operation-tag = Tag
core-git-operation-undo = Undo
core-git-operation-working-changes = Working changes
core-git-operation-worktree = Worktree
core-git-save-undo-history = Save undo history
# The result of a Git operation that was stopped before it finished.
core-git-cancelled = Cancelled
core-git-finish-or-abort-the-current-merge = Finish or abort the current merge, rebase or replay before stashing. Its conflict state was kept.
core-git-choose-how-to-handle-your-uncommitted = Choose how to handle your uncommitted changes before checkout.
core-git-could-not-save-local-changes-in =
    Could not save local changes in a stash.

    { $message }
core-git-could-not-verify-the-stash-git = Could not verify the stash Git created. Review Stashes before switching.
core-git-your-local-changes-are-saved-in = Your local changes are saved in the stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } is no longer available. Refresh the repository and try again.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; review and commit the staged changes
core-git-merged = Merged { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = The checkout target is unavailable. Refresh the repository and try again.
core-git-already-checked-out = Already checked out { $target }
core-git-changes-before-checking-out = Changes before checking out { $target }
core-git-checked-out = Checked out { $target }
core-git-local-changes-block-this-checkout =
    Local changes block this checkout.

    { $message }
core-git-that-remote-branch-is-no-longer = That remote branch is no longer available. Refresh the repository and try again.
core-git-local-branch-does-not-track-create = Local branch '{ $local }' does not track '{ $remote_branch }'. Create a differently named local branch from the selected remote commit, or explicitly change its upstream before checking it out.
core-git-changes-before-checking-out-2 = Changes before checking out { $remote_branch }
core-git-the-local-branch-changed-during-checkout = The local branch changed during checkout. Refresh and try again.
core-git-the-local-branch-is-checked-out =
    { $error }

    The local branch { $local } is checked out.
core-git-the-local-branch-changed-during-the = The local branch changed during the fast-forward. Refresh and review its current state.
core-git-checked-out-and-fast-forwarded-it = Checked out { $local } and fast-forwarded it to { $remote_branch }
core-git-fast-forwarded-to = Fast-forwarded { $local } to { $remote_branch }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-fast-forward = fast-forward { $branch }
core-git-checked-out-2 = Checked out { $local }
core-git-is-already-up-to-date-with = { $local } is already up to date with { $remote_branch }.
core-git-is-ahead-of = { $local } is ahead of { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } has diverged from { $remote_branch }. Merge or rebase to combine them.
core-git-checked-out-3 = Checked out { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } changed during checkout, so { $local } was not linked to it. Check it out again to link it.
core-git-could-not-be-linked-to = { $message } { $local } could not be linked to { $remote_branch }: { $detail }
core-git-linked-to = Linked { $local } to { $remote_branch }. { $message }
core-git-keep-one-commit = Keep at least one commit when rewriting the entire branch.
core-git-empty-pick = This cherry-pick has no changes left to commit. Choose Skip to move on.
core-git-revert-side = Revert of { $subject }
core-git-pick-paused = Cherry-pick paused. Resolve the conflicts and continue, or skip this commit.
core-git-choose-a-parent-of-this-merge = Choose a parent of this merge commit (1–{ $count }).
core-git-cherry-picked-commit = Cherry picked commit
core-git-reverted-commit = Reverted commit
core-git-the-selected-stash-no-longer-exists = The selected stash no longer exists. Refresh the stash list and try again.
core-git-staged = Staged
core-git-unstaged = Unstaged
core-git-staged-all-changes = Staged all changes
core-git-unstaged-all-changes = Unstaged all changes
core-git-the-file-has-no-containing-folder = The file has no containing folder.
core-git-only-regular-files-inside-the-current = Only regular files inside the current working directory can be deleted.
core-git-this-file-is-no-longer-in = This file is no longer in the working changes. Refresh before deleting it.
core-git-could-not-delete = Could not delete { $file }: { $error }
core-git-deleted-from-the-working-directory = Deleted { $file } from the working directory
core-git-the-working-changes-no-longer-match = The working changes no longer match this preview. Review them again before discarding.
core-git-restored-discarded-changes = Restored discarded changes
core-git-resolve-and-stage-every-conflicted-file = Resolve and stage every conflicted file before committing. Commit All cannot resolve conflicts automatically.
core-git-type-a-commit-summary-first = Type a commit summary first
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-amend-commit = amend commit
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-commit = commit
core-git-amended-previous-commit = Amended previous commit
core-git-committed = Committed
core-git-the-pull-request-has-an-invalid = The pull request has an invalid source commit.
core-git-the-pull-request-changed-during-checkout = The pull request changed during checkout. Refresh it and try again.
core-git-checked-out-the-pull-requests-source = Checked out the pull request's source commit
core-git-created-branch-but-could-not-check =
    Created branch { $name }, but could not check it out.

    { $message }
core-git-created-and-checked-out = Created and checked out { $name }
core-git-created-branch = Created branch { $name }
core-git-the-local-branch-is-protected-or = The local branch is protected or no longer matches the merged commit.
core-git-deleted = Deleted { $name }
core-git-the-remote-branch-is-no-longer = The remote branch is no longer configured.
core-git-the-remote-branch-name-is-invalid = The remote branch name is invalid.
core-git-deleted-2 = Deleted { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = The branch's upstream changed. Refresh and try again.
core-git-the-branchs-upstream-configuration-has-several = The branch's upstream configuration has several entries. Fix it before deleting the remote branch.
core-git-the-branchs-upstream-isnt-a-remote = The branch's upstream isn't a remote branch.
core-git-pushes-to-several-or-no-addresses = { $remote } pushes to several or no addresses. Delete { $remote_branch } separately.
core-git-could-not-check-s-default-branch = Could not check { $remote }'s default branch, so nothing was deleted: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } doesn't report a default branch, so nothing was deleted. Delete { $remote_branch } separately.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } is the remote's default branch. Delete { $name } only, or change the default branch on the hosting service first.
core-git-deleted-locally-could-not-delete = Deleted { $name } locally. Could not delete { $remote_branch }: { $message }
core-git-deleted-and = Deleted { $name } and { $remote_branch }
core-git-renamed-to = Renamed { $old } to { $new }
core-git-created-tag = Created tag { $name }
core-git-deleted-tag = Deleted tag { $name }
core-git-choose-a-valid-tag-name = Choose a valid tag name.
core-git-the-selected-remote-no-longer-exists = The selected remote no longer exists.
core-git-local-tag-no-longer-exists = Local tag { $name } no longer exists.
# After pushing a tag or deleting it from a remote. $action is push or delete.
core-git-pushed-tag =
    { $action ->
        [delete] Deleted tag { $name } from { $remote }
       *[push] Pushed tag { $name } to { $remote }
    }
core-git-fetched-all-remotes = Fetched all remotes
core-git-check-out-a-local-branch-before = Check out a local branch before pulling.
core-git-set-an-upstream-branch-before-pulling = Set an upstream branch before pulling.
core-git-pulled-fast-forward-only = Pulled (fast-forward only)
core-git-pulled-rebase = Pulled (rebase)
core-git-pulled = Pulled
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-pull-local-branch = pull (local branch)
core-git-review-the-branch-and-destination-again = Review the branch and destination again before forcing a push.
core-git-the-branch-commit-push-destination-or = The branch, commit, push destination or remote tip changed after confirmation. Review the push again.
core-git-pushed-the-reviewed-commit = Pushed the reviewed commit
core-git-push-is-not-available-when-in = Push is not available when in a detached HEAD state
core-git-this-repository-has-no-remote-to = This repository has no remote to push to. Add one first.
core-git-pushed-2 = Pushed { $branch }
core-git-force-pushed = Force pushed { $name }
core-git-local-branch-no-longer-exists = Local branch { $branch } no longer exists.
core-git-choose-a-server-remote-for-this = Choose a server remote for this branch before pushing.
core-git-the-branch-upstream-must-point-to = The branch upstream must point to a remote branch.
core-git-the-branch-no-longer-exists = The branch no longer exists.
core-git-the-branchs-upstream-changed-during-the = The branch's upstream changed during the fetch. Try again.
core-git-the-branch-or-its-upstream-no = The branch or its upstream no longer exists.
core-git-is-up-to-date-with = { $branch } is up to date with { $ref_name }
core-git-stashed-changes = Stashed changes
core-git-finish-or-abort-the-current-git = Finish or abort the current Git operation before stashing a hunk.
core-git-stashed-the-selected-changes = Stashed the selected changes
core-git-popped-stash = Popped stash
core-git-applied-stash = Applied stash
core-git-created-from-stash = Created { $name } from stash
core-git-stash-branch-kept-copy = A backup remains in Stashes.
core-git-resolve-the-unmerged-files-before-deleting = Resolve the unmerged files before deleting the stash.
core-git-deleted-stash = Deleted stash
core-git-choose-a-soft-mixed-or-hard = Choose a soft, mixed, or hard reset.
core-git-reset-branch = Reset branch
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-rebase-onto = rebase onto { $ref_name }
core-git-rebased-onto = Rebased onto { $ref_name }
core-git-the-git-operation-changed-review-the = The Git operation changed. Review the current state before aborting.
core-git-merge-aborted = Merge aborted
core-git-unsupported-recovery-command = Unsupported recovery command.
core-git-git-operation-updated = Git operation updated
core-git-rebase-aborted = Rebase aborted
core-git-rebase-paused-amend-or-split-the = Rebase paused. Amend or split the commit, then choose Continue Rebase.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-rebase = rebase
core-git-rebase-continued = Rebase continued
core-git-skipped-commit = Skipped commit
core-git-remote-refs-changed = Remote refs changed
core-git-reset-the-current-bisect-before-starting = Reset the current bisect before starting another.
core-git-no-bisect-is-in-progress = No bisect is in progress.
core-git-finish-the-current-git-operation-and = Finish the current Git operation and commit or stash tracked changes first.
core-git-choose-a-commit-for-this-bisect = Choose a commit for this bisect step.
core-git-git-could-not-resolve-the-selected = Git could not resolve the selected commit.
core-git-choose-a-known-good-ancestor-of = Choose a known-good ancestor of the bad commit.
core-git-the-first-bad-commit-is-known = The first bad commit is known. Reset this bisect to finish.
core-git-unknown-bisect-action = Unknown bisect action.
core-git-bisect-reset = Bisect reset
core-git-bisect-updated = Bisect updated
core-git-repository-maintenance-completed = Repository maintenance completed
core-git-commit-graph-updated = Commit graph updated
core-git-choose-a-supported-maintenance-task = Choose a supported maintenance task.
core-git-choose-an-existing-remote = Choose an existing remote.
core-git-this-fetch-option-is-no-longer = This fetch option is no longer available for the selected remote.
core-git-fetched-repository-history = Fetched repository history
core-git-fetched = Fetched { $remote }: { $changes }
# Part of the result of a fetch, in a list after "Fetched origin:". $change is updated, added or deleted.
core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } branch updated
               *[other] { $count } branches updated
            }
        [added]
            { $count ->
                [one] { $count } branch added
               *[other] { $count } branches added
            }
       *[deleted]
            { $count ->
                [one] { $count } branch deleted
               *[other] { $count } branches deleted
            }
    }
core-git-fetched-remote-branches-already-up-to = Fetched { $remote }: remote branches already up to date
core-git-fetched-2 = Fetched { $remote }
core-git-remote-updated = Remote updated
core-git-removed-remote = Removed remote { $name }
core-git-worktree-created-at = Worktree created at { $path }
core-git-worktree-locked = Worktree locked
core-git-worktree-unlocked = Worktree unlocked
core-git-submodule-added = Submodule added
core-git-submodules-updated = Submodules updated
core-git-updated-the-submodule-url = Updated the submodule URL
core-git-the-submodule-has-local-work-commit = The submodule has local work. Commit, stash, or back it up before removing it.
core-git-the-submodule-folder-contains-local-files = The submodule folder contains local files. Back them up before removing it.
core-git-removed-submodule = Removed submodule { $path }
core-git-its-upstream-changed = { $branch } (its upstream changed)
core-git-deleted-branches =
    { $count ->
        [one] Deleted { $count } branch
       *[other] Deleted { $count } branches
    }
core-git-could-not-delete-2 = Could not delete: { $failed }
core-git-opening-in-the-diff-tool = Opening { $file } in the diff tool
core-git-opening-in-the-merge-tool = Opening { $file } in the merge tool
core-git-the-branch-changed-while-recompose-was = The branch changed while Recompose was open. Review the changes again.
core-git-the-staged-files-changed-while-recompose = The staged files changed while Recompose was open. Review the changes again.
core-git-the-proposed-commits-no-longer-cover = The proposed commits no longer cover the files to recompose.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-partially-composed-commits = partially composed commits
core-git-commit-of-completed-commits-remain-and = Commit { $number } of { $total }: { $message }. Completed commits remain and can be undone.
core-git-the-recomposed-tree-differs-from-the = The recomposed tree differs from the original
# An Undo label: "Undo Successful: 3 composed commits".
core-git-composed-commits =
    { $count ->
        [one] { $count } composed commit
       *[other] { $count } composed commits
    }
core-git-created-commits =
    { $count ->
        [one] Created { $count } commit
       *[other] Created { $count } commits
    }
core-git-stash-the-selected-rename-by-itself = Stash the selected rename by itself.
core-git-discard-the-selected-rename-by-itself = Discard the selected rename by itself.
core-git-stashed-rename-to = Stashed rename to { $destination }
core-git-stashed-1-file = Stashed 1 file
core-git-cannot-stash-changes-one-of-the = cannot stash changes - one of the files does not have any changes to stash.
core-git-stashed-files =
    { $count ->
        [one] Stashed { $count } file
       *[other] Stashed { $count } files
    }
core-git-commit-or-unstage-your-staged-changes = Commit or unstage your staged changes before applying a stashed file.
core-git-stash-or-commit-the-current-changes = Stash or commit the current changes to { $path } before applying its stashed version.
core-git-took-from-the-stash = Took { $path } from the stash
core-git-that-change-could-not-be-found = That change could not be found in the commit.
core-git-could-not-revert-the-hunk-has = Could not revert the hunk: { $error } ({ $file } has changed since that commit)
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-revert-hunk-in = revert hunk in { $file }
core-git-reverted-the-change-in-it-is = Reverted the change in { $file }; it is now an uncommitted change
core-git-the-hunk-could-not-be-reverted = The hunk could not be reverted because { $file } has changed since: { $error }
core-git-patch-applied = Patch applied
core-git-git-lfs-enabled-for-this-repository = Git LFS enabled for this repository
core-git-lfs-now-tracks = LFS now tracks { $pattern }
core-git-lfs-no-longer-tracks = LFS no longer tracks { $pattern }
core-git-lfs-files-downloaded = LFS files downloaded
core-git-download-lfs-object = Download LFS object
core-git-lfs-object-downloaded-to-the-local = LFS object downloaded to the local cache
core-git-restore-lfs-file = Restore LFS file
core-git-restored-the-lfs-working-file = Restored the LFS working file
core-git-cache-cleanup-requires-a-remote-that = Cache cleanup requires a remote that supports Git LFS batch verification.
core-git-the-lfs-cache-changed-preview-cleanup = The LFS cache changed. Preview cleanup again before pruning.
core-git-git-lfs-cache-cleaned-up = Git LFS cache cleaned up
core-git-locked = Locked { $path }
core-git-unlocked = Unlocked { $path }
core-git-rule-added-untrack-failed = Added { $pattern } to .gitignore, but Git could not stop tracking the selection. { $error }
core-git-ignore-extension-selected = Ignoring new files matching { $pattern }. Stopped tracking only { $file }.
core-git-ignore-rule-present = The rule { $pattern } is already in .gitignore.
core-git-added-to-gitignore = Added { $pattern } to .gitignore
core-git-sparse-checkout-updated = Sparse checkout updated
core-git-sparse-checkout-turned-off = Sparse checkout turned off
core-git-gitflow-has-been-initialized = Gitflow has been initialized
# $kind is the Gitflow branch type: feature, release or hotfix.
core-git-started =
    { $kind ->
        [feature] Started feature '{ $name }'
        [release] Started release '{ $name }'
       *[hotfix] Started hotfix '{ $name }'
    }
core-git-a-branch-or-tag-changed-after = A branch or tag changed after review. Open the Gitflow finish preview again.
# $kind is the Gitflow branch type: feature, release or hotfix.
core-git-finished =
    { $kind ->
        [feature] Finished feature '{ $name }'
        [release] Finished release '{ $name }'
       *[hotfix] Finished hotfix '{ $name }'
    }
core-git-choose-a-commit-on-the-checked = Choose a commit on the checked-out branch to fix up.
core-git-finish-the-current-git-operation-before = Finish the current Git operation before creating a fixup commit.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-fixup-commit = fixup commit
core-git-created-fixup-commit-from-staged-changes = Created fixup commit from staged changes
core-git-the-branch-tip-or-base-changed = The branch, tip, or base changed after this plan was prepared. Reopen the planner and review the current history.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-interactive-rebase = interactive rebase
core-git-rebase-complete = Rebase complete
core-git-the-rebase-paused-check-conflicts-or = The rebase paused. Check conflicts or the Git activity log, then continue, skip, or abort the rebase.
core-git-the-cherry-pick-target-changed-review = The cherry-pick target changed. Review the selected commits again.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-interactive-cherry-pick = interactive cherry pick
core-git-cherry-pick-complete = Cherry pick complete
core-git-choose-the-files-to-restore = Choose the files to restore.
core-git-none-of-these-files-exist-in = None of these files exist in that commit.
core-git-the-changes-were-kept-in-stashes = The changes were kept in Stashes. Could not save the restore backup: { $message }
core-git-restored-files-from =
    { $count ->
        [one] Restored { $count } file from { $commit }
       *[other] Restored { $count } files from { $commit }
    }
core-git-choose-current-or-incoming-conflict-contents = Choose current or incoming conflict contents.
core-git-is-no-longer-an-unresolved-file = { $path } is no longer an unresolved file. Refresh its changes first.
core-git-could-not-back-up = Could not back up { $path }: { $error }
core-git-could-not-restore-original-contents-are =
    { $message }
    Could not restore { $path }: { $error }. Original contents are retained at { $recovery }
core-git-incoming-patch = Incoming patch
core-git-review-conflict-again = The conflict or working file changed. Your draft is still open. Review the latest versions before choosing a side.
core-git-submodule-side-staged = Staged the selected submodule commit. The submodule working folder is unchanged.
core-git-took-current = Took current
core-git-took-incoming = Took incoming
core-git-marked-resolved = Marked resolved
core-git-marked-conflicted = Marked conflicted
# Shown after the code ENCODING_DECODE_LOSS, which stays in English.
core-git-conflict-content-cannot-be-decoded = Conflict content contains undecodable bytes. Choose its repository encoding or explicitly convert the reviewed output to UTF-8.
core-git-saved-and-resolved = Saved and resolved { $file }
core-git-the-branch-or-target-no-longer = The branch or target no longer exists. Refresh the repository and try again.
core-git-fast-forwarded-to-2 = Fast-forwarded { $ref_name } to { $target }
core-git-open-the-worktree-that-has-checked = Open the worktree that has { $ref_name } checked out before fast-forwarding it.
core-git-cannot-be-fast-forwarded-to = { $ref_name } cannot be fast-forwarded to { $target }.
core-git-upstream-removed = Upstream removed
core-git-now-tracks = { $branch } now tracks { $upstream }
core-git-stash-message-updated = Stash message updated
core-git-remote-added = Remote added
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case. $what is lines or hunk.
core-git-undo-discard =
    { $what ->
        [lines] discard lines in { $file }
       *[hunk] discard hunk in { $file }
    }
core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Staged lines
               *[hunk] Staged hunk
            }
        [unstage]
            { $what ->
                [lines] Unstaged lines
               *[hunk] Unstaged hunk
            }
       *[discard]
            { $what ->
                [lines] Discarded lines
               *[hunk] Discarded hunk
            }
    }
core-git-select-commits-to-cherry-pick = Select commits to cherry-pick.
core-git-this-selection-includes-a-merge-commit = This selection includes a merge commit. Cherry-pick it individually to choose its mainline parent.
core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry picked { $count } commit
       *[other] Cherry picked { $count } commits
    }
core-git-auto-fetch-timed-out-fetch-manually = Auto-fetch timed out. Fetch manually to retry.
core-git-auto-fetch-failed-fetch-manually-for = Auto-fetch failed. Fetch manually for more information.
core-git-removed-stale-worktree-registration = Removed stale worktree registration.
core-git-this-worktree-is-no-longer-stale = This worktree is no longer stale or its Git link changed. Refresh and review the removal again.
core-git-worktree-removed = Worktree removed.
core-git-this-worktree-or-its-branch-changed = This worktree or its branch changed. Refresh and review the removal again.
core-git-the-branchs-upstream-changed-refresh-and-2 = The branch's upstream changed. Refresh and review the removal again.
core-git-could-not-delete-3 = { $message } Could not delete { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Deleted { $branch } locally. Could not delete the remote branch: { $detail }
core-git-deleted-4 = { $message } Deleted { $branch }.
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-unresolved-changes-still-need-attention-in = { $operation }. Unresolved changes still need attention in Working Changes.
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-working-tree-is-clean = { $operation }. Working tree is clean.
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-review-working-changes-staged-and-unstaged = { $operation }. Review Working Changes. { $staged_count } staged and { $unstaged_count } unstaged entries remain.
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-refresh-working-changes-to-verify-what = { $operation }. Refresh Working Changes to verify what remains.
core-git-stash-git-saved-the-local-tracked = Stash · Git saved the local tracked changes temporarily.
core-git-pull-integration-stopped-on-conflicts = Pull · Integration stopped on conflicts.
core-git-pull-the-command-stopped-see-the = Pull · The command stopped. See the Git output below.
core-git-pull-the-branch-tip-stayed-the = Pull · The branch tip stayed the same.
core-git-pull-updated-the-checked-out-branch = Pull · Updated the checked-out branch.
core-git-reapply-git-hit-conflicts-and-kept = Reapply · Git hit conflicts and kept a copy in Stashes.
core-git-reapply-git-hit-conflicts-look-in = Reapply · Git hit conflicts. Look in Stashes for the retained copy.
core-git-reapply-git-restored-the-local-changes = Reapply · Git restored the local changes.
core-git-reapply-git-did-not-report-a = Reapply · Git did not report a completed restore.
core-git-pull = Pull · { $branch }
core-git-pop-kept-index = Applied the working changes and kept the stash because Git could not restore the staged changes.
core-git-pull-review-changed = The branch, commit, upstream or staging area changed. Review the checkout and pull again.
core-git-rebase-pull-needs-clean-checkout = Commit or stash your changes before pulling with rebase.
core-git-preparing-pull = Preparing to pull.
core-git-preparing-stash-and-pull = Preparing to stash local changes and pull.
core-git-pull-submodule-update-failed = Submodule update failed. { $detail }
core-git-pull-could-not-verify-the-stash = Could not verify the stash Git created. Review Stashes before trying to pull again.
core-git-pull-could-not-check-fetched-paths = Could not check whether the incoming changes would overwrite ignored files. The pull stopped before integrating the changes.
core-git-pull-could-not-check-submodule-paths = Could not verify whether the submodule updates would overwrite ignored files. The update stopped before changing their checkouts.
core-git-submodule-init-path-has-files = The submodule folder { $path } already contains local files. Move them somewhere safe before initializing the submodule.
core-git-submodule-checkout-changed = The checked-out branch or commit changed before submodules could be updated. Review the current checkout and try again.
core-git-ignored-path-collision = This operation would overwrite the ignored local path { $file }. Move it somewhere safe before trying again.
core-git-pull-could-not-check-rebase-directory-rename = A directory rename during the rebase could overwrite the ignored local path { $file }. Move it somewhere safe before trying again.
core-git-pull-rebase-multiple-heads = A rebase pull needs one upstream branch. Review this branch's upstream settings before trying again.
core-git-pull-checkout-changed-during-fetch = The checked-out branch or commit changed during the fetch. Refresh the repository and try again.
core-git-pull-stashed-checkout-changed = The checked-out branch or commit changed before the pull. Your local changes are saved in Stashes.
core-git-pull-could-not-reapply-stash-safely = The branch or working changes changed during the pull, or a Git operation still needs attention.
core-git-pull-local-changes-kept-in-stash =
    Your local changes are saved in Stashes. Use Review Stash in Activity Log to open them.

    { $detail }
core-git-pull-saved-backup = Stash · Saved a backup of local changes.
core-git-pull-reapplied-local-and-kept-backup = Reapply · Restored the local changes and kept a copy in Stashes.
core-git-pull-reapply-left-stash = Reapply · Kept the saved changes in Stashes for review.
core-git-commit-or-unstage-your-staged-changes-2 = Commit or unstage your staged changes before restoring this stashed rename.
core-git-stash-path-collision = Move or rename { $file } before restoring this stash. Its untracked file would overwrite an existing path.
core-git-discard-submodule-revision = Discard cannot change the checked-out revision in submodule { $path }. Update the submodule or discard the other files separately.
core-git-discard-needs-history = Discard requires an initial commit so GitCraft can back up your files. Create a commit first.
core-git-resolve-the-existing-conflicts-before-restoring = Resolve the existing conflicts before restoring another stash.
core-git-the-stash-list-changed-select-the = The stash list changed. Select the stash again before restoring it.
core-git-git-could-not-restore-the-original = { $success }. Git could not restore the original staging state.
core-git-cannot-discard-changes-while-is-in = Cannot discard changes while "{ $path }" is in use. Close the program using it, then try again.
core-git-git-saved-a-backup-in-stashes =
    Git saved a backup in Stashes before cleanup failed. Some changes may already have been removed.
    { $message }
core-git-discarded-changes-a-backup-is-available = Discarded changes. A backup is available under Actions.
core-git-discarded-changes-the-backup-was-kept = Discarded changes. The backup was kept in Stashes.
core-git-return-to-the-original-branch-and = Return to the original branch and commit before undoing or redoing this action; the repository has changed.
core-git-this-branch-or-its-settings-changed = This branch or its settings changed after Undo; refusing to delete it.
core-git-the-deleted-branch-or-its-settings = The deleted branch or its settings were recreated externally. Refusing to overwrite them.
core-git-the-renamed-branch-moved-or-no = The renamed branch moved or no longer exists.
core-git-this-branch-has-changed-since-the = This branch has changed since the recorded action; refusing to delete its new commits.
core-git-return-to-the-created-branch-before = Return to the created branch before undoing its creation.
core-git-return-to-the-original-checkout-before = Return to the original checkout before redoing branch creation.
core-git-return-to-the-branch-and-commit = Return to the branch and commit where this reset was performed before undoing or redoing it.
core-git-stash-or-commit-your-changes-before = Stash or commit your changes before undoing or redoing a hard reset.
core-git-the-working-tree-changed-after-undo = The working tree changed after Undo. Discard the intended files again instead of redoing this action.
core-git-check-out-another-branch-before-undoing = Check out another branch before undoing or redoing this fast-forward.
core-git-the-branch-moved-after-this-fast = The branch moved after this fast-forward; refusing to undo or redo it.
core-git-the-checkout-stash-is-no-longer = The checkout stash is no longer in Stashes.
core-git-could-not-find-the-checkout-stash = Could not find the checkout stash: { $error }
core-git-the-working-tree-has-changes-or = The working tree has changes or could not be checked. The stash was kept.
core-git-could-not-restore-the-checkout-stash = Could not restore the checkout stash. It was kept. { $message }
core-git-restored-the-stashed-changes = Restored the stashed changes.
core-git-restored-the-stashed-changes-review-stashes = Restored the stashed changes. Review Stashes for the saved copy.
core-git-nothing-to-undo = Nothing to undo
core-git-undo-successful = Undo Successful: { $label }
core-git-undo-failed = Undo Failed: { $message }
core-git-nothing-to-redo = Nothing to redo
core-git-redo-successful = Redo Successful: { $label }
core-git-redo-failed = Redo Failed: { $message }
core-git-cannot-safely-verify-a-non-utf = Cannot safely verify a non-UTF-8 file name for Redo.
core-git-saved-tag-target-invalid = The saved tag target is invalid. The tag was not changed.
core-git-persistent-undo-unavailable = Could not load persistent Undo at { $path }: { $error }. The existing files are preserved. Fix the storage and restart GitCraft before saving history.
# Shown when staging, discarding, stashing or reverting part of a diff that leaves whitespace changes out.
core-git-show-whitespace-changes-to-change-parts = Show all whitespace changes to stage, discard, stash or revert part of this diff.
core-git-rename-intent-to-add = This rename uses intent-to-add. Stage the rename before stashing it, or undo intent-to-add before discarding both paths.
core-git-selected-stash-index-changed = The staging area changed while saving the stash. Review the selected files and the saved copy in Stashes.
core-git-stashed-file-missing = This file no longer matches the selected stash entry. Refresh the file list and try again.
core-git-checkout-redo-changed = The checkout or your local changes changed after Undo. Review the changes and switch branches again.
core-git-select-paths-first = Select at least one file.
core-git-resolution-saved-not-staged = Saved { $file } to the working tree, but GitCraft could not stage the resolution. Review the working file and the index. { $message }

core-git-push-reset-upstreams = This branch has several upstream branches. Remove the existing upstream configuration, then set one upstream and push again.
core-git-push-remote-branch-missing = The remote branch { $upstream } doesn't exist yet. Push again to create it, or use Set Upstream to choose a different branch.
core-git-the-upstream-changed-review-push-again = The branch's upstream changed. Push again to review it.
core-git-pull-upstream-gone = The upstream branch { $upstream } is missing. Fetch to refresh the remote branches or use Set Upstream to choose a different branch.
core-git-pull-missing-merge-ref = The pull could not fetch { $reference }. Check the remote’s fetch refspecs and the branch’s upstream settings.
core-git-stage-all-unmerged = Resolve the conflicts before staging all files. You can still stage individual files.
core-git-finish-before-bulk-change = Finish or abort the current Git operation before discarding or unstaging changes.
core-git-check-ignored-reset = Cannot safely reset over ignored files. Check ignored paths in the target commit before retrying.
core-git-preserve-index-before-history = Stash or commit staged changes before undoing or redoing this operation. Your staged changes were kept.

core-git-cleanup-review-changed = { $branch } changed after review. Review the branches again before deleting them.
core-git-remote-delete-changed = The tip or destination of { $branch } changed. Fetch and review the branch again before deleting it.
core-git-remote-delete-default = { $branch } is the remote’s default branch. Change the default branch on the hosting service before deleting it.
core-git-ambiguous-remote-source = The fetch rules do not identify one source branch. Check the remote’s fetch settings before deleting this branch.
core-git-compose-pending = Finish or abort the current Git operation before composing commits.
core-git-compose-preserve-index = The plan would lose staged changes. Commit or stash partially staged and excluded files before composing commits.
core-git-review-changed = The branch, commit or files changed. Review the operation again before continuing.
core-git-reviewed-files-deleted = Deleted the selected files.
core-git-remote-edit-multiple-urls = { $remote } has multiple fetch or push URLs. Use Git to edit these addresses so you can review every destination.
core-git-autostash-conflicts = Git finished updating the branch, but restoring local changes left conflicts. Resolve them before continuing and check the stash list for your backup.
core-git-squash-already-merged = This branch has already been merged. The staged files were left unchanged.
core-git-ignored-restore-check = Could not verify that restoring these files will preserve ignored files.
core-git-submodule-config-dirty = Stage or stash changes to .gitmodules before removing a submodule.
