# A repository tab: loading, actions and their results, file history and blame, interactive rebase and the merge tool.
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## conflict.rs

repo-base-version = Base version
repo-common-ancestor = Common ancestor
repo-copy-base-version = Copy base version
repo-the-base-file-is-empty = The base file is empty.
repo-review-this-encoding-before-saving = Review this encoding before saving
repo-some-original-bytes-could-not-be = Some original bytes could not be decoded. Choose the correct repository encoding to preserve them. Converting this output to UTF-8 saves the text shown and can replace undecodable bytes.
repo-convert-output-to-utf-8 = Convert output to UTF-8
repo-saved-conflict-markers-remain-to-resolve = Saved { $file }; conflict markers remain to resolve
repo-save-this-file-as-utf-8 = Save this file as UTF-8?
repo-the-current-encoding-cannot-preserve-all = The current encoding cannot preserve all characters. The original file is unchanged. Convert it to UTF-8 with a byte-order mark?
repo-save-as-utf-8 = Save as UTF-8
repo-loading-conflict = Loading conflict…
repo-keep-deletion = Keep deletion
repo-keep-modified-file = Keep modified file
repo-take-current = Take current ({ $branch })
repo-take-incoming = Take incoming ({ $branch })
repo-keep-current = Keep Current
repo-keep-incoming = Keep Incoming
repo-previous-conflict = Previous conflict
repo-next-conflict = Next conflict
repo-conflict-of = Conflict { $current } of { $total }
repo-next-unresolved-file = Next Unresolved File
repo-hide-base = Hide Base
repo-show-base = Show Base
repo-inspect-the-common-ancestor-from-gits = Inspect the common ancestor from Git's conflict index
repo-no-base-added-on-both-sides = No base · Added on both sides
repo-no-base-version = No base version
repo-base-preview-unavailable-for-binary-conflicts = Base preview unavailable for binary conflicts
repo-files-left =
    { $count ->
        [one] { $count } file left
       *[other] { $count } files left
    }
repo-deleted-in-modified-in = Deleted in { $deleted }, modified in { $modified }.
repo-this-is-a-binary-file-so = This is a binary file, so its lines can't be merged here. Choose which version to keep with Take current or Take incoming.
repo-conflict-boundaries-unclear = GitCraft cannot identify the conflict boundaries safely. Keep a whole version or edit the file manually and mark it resolved in the file list.
repo-this-file-has-no-conflict-markers = This file has no conflict markers. Choose which version to keep, or mark it resolved from the file list.
repo-take-all = Take all
repo-no-lines-on-this-side = (no lines on this side)
repo-take-this-line = Take this line
repo-conflict-markers-remain = conflict markers remain
# In the merge tool, how many conflicts in the file still need a choice.
repo-conflicts-left =
    { $count ->
        [one] { $count } conflict left
       *[other] { $count } conflicts left
    }
repo-edited-by-hand = edited by hand
repo-all-conflicts-decided = all conflicts decided
repo-output = Output
repo-create-conflict-chunks = Create Conflict Chunks
repo-save-output = Save Output
repo-type-in-the-output-directly = Type in the output directly
repo-auto-resolve-with-ai = Auto-resolve with AI
repo-resolving = Resolving…
repo-ask-the-ai-preferences-ai-to = Ask the AI ({ core-ai-settings }) to merge both sides; check the result before saving
# How sure the AI is about a conflict resolution it suggests. $confidence is high, medium or low.
repo-ai-confidence =
    { $confidence ->
        [high] High confidence
        [medium] Medium confidence
       *[low] Low confidence
    }
repo-the-conflict-or-your-output-changed = The conflict or your output changed. The outdated AI suggestion was not applied.
repo-the-output-was-being-saved-so = The output was being saved, so the AI suggestion was not applied. Ask again once the save finishes.
repo-the-update-is-installing-so-the-ai = GitCraft is installing an update, so the AI suggestion was not applied.
repo-ai-suggestion-is-in-the-output = AI suggestion is in the Output - review it, then Save Output

## history.rs

repo-file-history = File History
repo-close-esc = Close (Esc)
repo-apply-gits-blame-ignore-lists-including = Apply Git's blame ignore lists, including .git-blame-ignore-revs when present
repo-ignore-revisions = Ignore revisions
repo-blame = Blame
repo-history = History
repo-could-not-load-file-history = Could not load file history: { $error }
repo-retry = Retry
repo-loading-history = Loading history…
repo-no-commits-touch-this-file = No commits touch this file.
repo-working-folder-current = Working folder (current)
repo-copied-from = Copied from
repo-renamed-from = Renamed from
repo-path-then = Path then: { $path }
repo-double-click-to-view-on-the = Double-click to view on the graph
repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Double-click to view on the graph
repo-load-older-history = Load older history
repo-loading-older-history = Loading older history…
repo-retry-older-history = Retry older history
repo-view-on-graph = View on graph
repo-loading-blame = Loading blame…
repo-loading-file-history = Loading file history...
repo-select-a-revision-from-this-files = Select a revision from this file's loaded history to view its blame.
repo-this-commit-is-outside-the-loaded = This commit is outside the loaded graph or its current filters. File History is still open.
repo-loading = Loading…
repo-this-file-exceeds-the-preview-limit = This file exceeds the preview limit. Open it in an external editor to inspect it.
repo-binary-file = Binary file
# Above blame, before a link to copy the file text. $count is how many lines the file has.
repo-blame-line-count =
    { $count ->
        [one] { $count } line
       *[other] { $count } lines
    }
repo-copy-file-text = Copy file text
repo-you = You
# In blame, in place of the age of a line that is not committed yet.
repo-blame-uncommitted = uncommitted
repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Click to view on the graph
repo-not-committed-yet = Not committed yet
repo-blame-revision-actions = Blame revision actions
repo-view-previous-revision = View previous revision
repo-no-previous-revision = No previous revision
repo-view-originating-commit = View originating commit
repo-copy-commit-sha = Copy commit SHA

## local_work.rs

repo-detached = Detached { $sha }
repo-no-remote = No remote
repo-last-fetch-failed = Last fetch failed
repo-auto-fetch-off = Auto-fetch off
repo-fetch-pending = Fetch pending
repo-fetch-overdue = Fetch overdue
repo-fetched-recently = Fetched recently
repo-local-work = Local Work
repo-reviews = Reviews
repo-open-a-repository-to-see-its = Open a repository to see its working changes, worktrees, and fetch status.
repo-open-a-repository = Open a repository
repo-filter-repositories-or-branches = Filter repositories or branches
repo-no-open-repositories-match-this-filter = No open repositories match this filter.
repo-open-a-git-repository = Open a Git repository
repo-merge-in-progress = Merge in progress
repo-rebase-in-progress = Rebase in progress
repo-cherry-pick-in-progress = Cherry-pick in progress
repo-revert-in-progress = Revert in progress
repo-git-operation-in-progress = Git operation in progress
repo-repository-unavailable = Repository unavailable
repo-repository-unavailable-showing-last-known-detail = Repository unavailable. Showing last known details.
repo-working-tree-clean = Working tree clean
# How many changes are staged and not staged in a repository.
repo-staged-and-unstaged = { $staged } staged · { $unstaged } unstaged
repo-linked-worktrees =
    { $count ->
        [one] { $count } linked worktree
       *[other] { $count } linked worktrees
    }
repo-last-successful-fetch = Last successful fetch { $time }
repo-repository-details-pending = Repository details pending
repo-open-working-changes = Open Working Changes
repo-open-working-changes-for = Open Working Changes for { $repository }

## rebase.rs

repo-there-are-no-commits-to-rebase = There are no commits to rebase.
repo-some-selected-commits-are-no-longer = Some selected commits are no longer in the graph. Select them again.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick a merge commit individually to choose the parent to compare it with.
repo-no-commits-to-review = No commits to review
repo-and-more = And { $count } more.
# $names is a list of commits, one per line.
repo-merge-commits-excluded =
    Merge commits need an individual cherry-pick to choose a parent. Review the other selected commits?

    Excluded from the plan
    { $names }
repo-review-commits =
    { $count ->
        [one] Review { $count } Commit
       *[other] Review { $count } Commits
    }
repo-review-selected-commits = Review selected commits
# $newer is how many newer commits get new IDs too.
repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Renaming changes this commit's ID. Review the message before saving. You can undo this with Undo.
        [one] Renaming changes this commit's ID and the IDs of { $newer } newer commit. Review the message before saving. You can undo this with Undo.
       *[other] Renaming changes this commit's ID and the IDs of { $newer } newer commits. Review the message before saving. You can undo this with Undo.
    }
repo-commit-message-first-line-is-the = Commit message (first line is the summary)
repo-rename-commit = Rename commit
repo-drop-commits-confirm =
    { $count ->
        [one] Are you sure you want to drop { $count } commit?
       *[other] Are you sure you want to drop { $count } commits?
    }
repo-pick-commits-next-to-each-other = Pick commits next to each other on the checked-out branch to squash them.
repo-pick-commits-next-to-each-other-2 = Pick commits next to each other to squash them.
repo-there-is-no-older-commit-to = There is no older commit to squash into.
repo-pick = Pick
repo-reword = Reword
repo-squash = Squash
repo-fixup = Fixup
repo-edit = Edit
repo-drop = Drop
repo-interactive-cherry-pick = Interactive Cherry Pick
repo-interactive-rebase = Interactive Rebase
repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } commit onto { $onto }
       *[other] Cherry picking { $count } commits onto { $onto }
    }
repo-rebasing-commits-onto =
    { $count ->
        [one] Rebasing { $count } commit onto { $onto }
       *[other] Rebasing { $count } commits onto { $onto }
    }
repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasing { $count } commit onto the start of history
       *[other] Rebasing { $count } commits onto the start of history
    }
repo-cancel-esc = Cancel (Esc)
repo-newest-at-the-top-drag-rows = Newest at the top. Drag rows or use Ctrl+↑ ↓ to reorder. Squash combines messages, Fixup keeps the earlier message, and Edit pauses for changes.
repo-skip-checks-that-git-allows-rewording = Skip checks that Git allows rewording to bypass
repo-move-down-ctrl = Move down (Ctrl+↓)
repo-move-up-ctrl = Move up (Ctrl+↑)
repo-finish-editing-the-message-first = Finish editing the message first
repo-run-after-this-commit = Run after this commit
repo-optional-shell-command = Optional shell command
repo-run = Run { $command }
repo-update-message = Update Message
repo-cancel = Cancel
repo-start-cherry-pick = Start Cherry Pick
repo-start-rebase = Start Rebase
repo-cancel-cherry-pick = Cancel Cherry Pick
repo-cancel-rebase = Cancel Rebase
repo-reset = Reset
repo-autosquash = Autosquash
repo-commits-kept =
    { $total ->
        [one] { $kept } of { $total } commit kept
       *[other] { $kept } of { $total } commits kept
    }
repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } of { $total } commit kept · the first commit will be picked because it has no earlier commit to combine with
       *[other] { $kept } of { $total } commits kept · the first commit will be picked because it has no earlier commit to combine with
    }

## repo.rs

repo-failed-at = { $name } failed at { $time }.
repo-last-succeeded-at = { $name } last succeeded at { $time }.
repo-fetch = Fetch { $remote }
repo-fetch-all = Fetch all
repo-no-matching-fetch-recorded-in-this = No matching fetch recorded in this GitCraft session.
repo-create-branch = Create branch
repo-rename-branch = Rename branch
repo-delete-branch = Delete branch
repo-checkout = Checkout
repo-set-upstream = Set upstream
repo-fetch-2 = Fetch
repo-pull = Pull
repo-push = Push
repo-merge = Merge
repo-abort-merge = Abort merge
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Pop stash
repo-apply-stash = Apply stash
repo-create-branch-from-stash = Create branch from stash
repo-discard-changes = Discard changes
repo-delete-file = Delete file
repo-download-lfs-object = Download LFS object
repo-restore-lfs-working-file = Restore LFS working file
repo-update-submodule-url = Update submodule URL
repo-git-operation = Git operation
repo-staging = Staging…
repo-staging-all-changes = Staging all changes…
repo-unstaging = Unstaging…
repo-unstaging-all-changes = Unstaging all changes…
repo-updating = Updating…
repo-fetching = Fetching…
repo-fetching-history = Fetching history…
repo-pulling = Pulling…
repo-pushing = Pushing…
repo-pushing-tag = Pushing tag…
repo-deleting-remote-tag = Deleting remote tag…
repo-committing = Committing…
repo-checking-out = Checking out…
repo-checking-out-remote-branch = Checking out remote branch…
repo-merging = Merging…
repo-rebasing = Rebasing…
repo-downloading-lfs-object = Downloading LFS object…
repo-restoring-lfs-working-file = Restoring LFS working file…
repo-stashing = Stashing…
repo-working = Working…
repo-the-repository-read-stopped-unexpectedly = The repository read stopped unexpectedly.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft stopped receiving file change events from the system, so changes made outside it may not show until you refresh: { $error }
repo-changes-made-outside-gitcraft-wont-show = Changes made outside GitCraft won't show until you refresh: { $error }
repo-the-repository-is-no-longer-open = The repository is no longer open.
repo-choose-what-to-do-with-your = Choose what to do with your uncommitted changes before checking out { $target }.
repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Bring changes: carry compatible edits over and keep staged files staged.
repo-checkout-stash-and-commit =
    { "" }

    Stash: save staged, unstaged, and untracked work in a named stash.

    Commit first: stay on the current branch and open the commit panel.
repo-checkout-discard-details =
    { "" }

    Discard: clear uncommitted changes after confirming.
repo-local-changes-block-checkout = Local changes block checkout
repo-switch-with-uncommitted-changes = Switch with uncommitted changes?
repo-bring-changes = Bring changes
repo-stash-and-continue = Stash and continue
repo-stash-and-switch = Stash and switch
repo-commit-first = Commit first
repo-discard-and-switch = Discard and switch
repo-discard-changes-and-switch = Discard changes and switch?
repo-staged-unstaged-and-untracked-changes-will = Staged, unstaged, and untracked changes will be discarded before checking out { $target }. GitCraft keeps a recovery backup.
repo-pull-integrates-changes-from-your-configured = { " " }Pull integrates changes from your configured upstream and may ask you to stash local edits first.
repo-the-remote-branch-has-commits-you =
    The remote branch has commits you don't have. Fetch { $remote } to review the latest references.{ $pull }

    Force Push sends { $branch } to { $remote }/{ $destination }, replacing the reviewed remote tip. Git refuses the update if the remote changes again.
repo-push-rejected = Push rejected
repo-create-remote-branch = Create remote branch
repo-remote-branch-doesnt-exist-create-it = The remote branch { $upstream } doesn't exist yet. Create it from { $branch } and keep it as the upstream?
repo-create-and-push = Create and Push
repo-fetch-remote = Fetch Remote
repo-force-push = Force Push
repo-no-remote-to-push-to = No remote to push to
repo-this-repository-has-no-remote-to = This repository has no remote to push to. Would you like to add one? Connect an existing URL or create a repository on a connected hosting account.
repo-add-remote = Add Remote
repo-update-push-destination = Update push destination
repo-the-remote-or-push-destination-needs = The remote or push destination needs a fresh review. Fetch the remotes, check the destination and its latest commits, then retry Push to review the new state. Pull can guide you through temporarily stashing local edits if they block integration.
repo-fetch-remotes = Fetch Remotes
repo-remote-rejected-the-push = Remote rejected the push
repo-review-the-servers-reason-and-use =
    Review the server's reason and use an allowed destination or resolve the stated requirement before retrying.

    { $details }
repo-open-terminal = Open Terminal
repo-local-changes-block-the-pull = Local changes block the pull
repo-confirm-protected-stash-and-pull = Save your local changes, including untracked files, then pull and try to reapply them. GitCraft keeps a copy in Stashes when it saves staged changes or untracked files, or when reapplying causes conflicts. Use Review Stash in Activity Log to open the saved copy. Review staging afterward because restored changes may be unstaged.
repo-try-stash-and-pull-when-repository-is-ready = This repository is busy. Confirm again when the current operation finishes.
repo-stash-and-pull = Stash and Pull
repo-ssh-found-a-different-key-than = SSH found a different key than the one saved for this host. Ask the server administrator to confirm the new fingerprint. Once verified, update the host's entry in your SSH known_hosts file and retry the Git command.
repo-ssh-could-not-verify-the-servers = SSH could not verify the server's identity. Check the expected fingerprint with your host or server administrator. Retry the Git command in a terminal and accept the key only if its displayed fingerprint matches.
repo-fingerprint-reported-by-ssh =
    { $instructions }

    Fingerprint reported by SSH: { $fingerprint }
repo-ssh-host-key-changed = SSH host key changed
repo-ssh-host-key-needs-verification = SSH host key needs verification
repo-working-in-repositories =
    { $count ->
        [one] Working in { $count } repository…
       *[other] Working in { $count } repositories…
    }
repo-removed-orig-backup-files =
    { $count ->
        [one] Removed { $count } .orig backup file
       *[other] Removed { $count } .orig backup files
    }
repo-squash-merge-into = Squash merge { $branch } into { $into }

## workspace.rs

repo-all = All
repo-changes = Changes
repo-behind = Behind
repo-missing = Missing
repo-workspace = Workspace
repo-add-from-hosting-services = Add from hosting services
repo-close = Close
repo-search-repositories = Search repositories
repo-clone-with = Clone with
repo-for-newly-added-repositories = for newly added repositories
repo-no-hosting-account-is-connected-connect = No hosting account is connected. Connect GitHub, GitLab, Bitbucket or Azure DevOps in Preferences to list its repositories.
repo-loading-repositories = Loading repositories…
repo-no-repositories = No repositories.
repo-private = Private
repo-add-count-repositories =
    { $count ->
        [one] Add { $count } repository
       *[other] Add { $count } repositories
    }
repo-clone-after-adding = Clone after adding
repo-open-integrations = Open Integrations
repo-select-at-least-one-repository = Select at least one repository
repo-added-repositories-to-workspace =
    { $count ->
        [one] Added { $count } repository to the workspace
       *[other] Added { $count } repositories to the workspace
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] This repository is already in the workspace
       *[other] These repositories are already in the workspace
    }
repo-choose-where-to-clone-the-new = Choose where to clone the new repositories
repo-this-workspace-no-longer-exists = This workspace no longer exists.
repo-change-workspace-colour = Change workspace colour
repo-workspace-colour = Workspace colour
repo-colour = Colour { $number }
repo-export = Export
repo-save-this-workspace-as-a-file = Save this workspace as a file to share or back up
repo-add-a-folder-a-remote-url = Add a folder, a remote URL or a hosted repository
repo-add-repositories = Add repositories
# Beside the repository count of a workspace. $status is conflicts, changes, behind or missing.
repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } conflict
               *[other] { $count } conflicts
            }
        [changes] { $count } with changes
        [behind] { $count } behind
       *[missing] { $count } missing
    }
repo-read-branch-and-working-copy-status = Read branch and working-copy status again
repo-refresh = Refresh
repo-fetch-every-cloned-repository = Fetch every cloned repository
repo-pull-all = Pull all
repo-pull-every-cloned-repository = Pull every cloned repository
repo-open-all = Open all
repo-open-every-cloned-repository-in-tabs = Open every cloned repository in tabs
repo-clone-missing = Clone missing
repo-clone-the-missing-repositories-that-have = Clone the missing repositories that have a saved remote
repo-this-workspace-has-no-repositories-yet = This workspace has no repositories yet. Add a folder or a remote URL.
repo-no-repositories-to-show = No repositories to show.
repo-no-repositories-match-this-search-or = No repositories match this search or filter.
repo-choose-where-to-clone-the-missing = Choose where to clone the missing repositories
repo-removed-the-repository-from-the-workspace = Removed the repository from the workspace
repo-choose-where-to-clone-the-repository = Choose where to clone the repository
repo-choose-the-repository-folder = Choose the repository folder
repo-export-workspace = Export workspace
repo-gitcraft-workspace = GitCraft workspace
repo-could-not-write-the-workspace = Could not write the workspace: { $error }
repo-exported-the-workspace-to = Exported the workspace to { $file }
repo-choose-a-gitcraft-workspace-file = Choose a GitCraft workspace file
repo-imported-repositories-into =
    { $count ->
        [one] Imported { $count } repository into { $name }
       *[other] Imported { $count } repositories into { $name }
    }
repo-remote-url = Remote URL
repo-local-folder = Local folder
repo-add-a-local-folder-a-remote = Add a local folder, a remote URL to clone later, or repositories already open in GitCraft.
repo-browse-hosted-repositories = Browse Hosted Repositories…
repo-add = Add
repo-enter-a-repository-url-or-path = Enter a repository URL or path, without command options
repo-is-not-a-git-repository = { $folder } is not a Git repository
repo-choose-a-folder-enter-a-remote = Choose a folder, enter a remote, or select a repository
repo-choose-a-repository-to-add = Choose a repository to add
repo-no-missing-repository-has-a-saved = No missing repository has a saved remote. Use Locate… to link an existing folder.
repo-every-repository-in-this-workspace-is = Every repository in this workspace is already on this machine
repo-cloning-repositories =
    { $count ->
        [one] Cloning { $count } repository…
       *[other] Cloning { $count } repositories…
    }
repo-cloned-but-workspace-changed =
    { $total ->
        [one] Cloned { $count } of { $total } repository, but the workspace changed meanwhile. Clones: { $locations }
       *[other] Cloned { $count } of { $total } repositories, but the workspace changed meanwhile. Clones: { $locations }
    }
repo-cloned-of-total =
    { $total ->
        [one] Cloned { $count } of { $total } repository
       *[other] Cloned { $count } of { $total } repositories
    }
repo-cloned-of-total-with-errors =
    { $total ->
        [one] Cloned { $count } of { $total } repository. { $errors }
       *[other] Cloned { $count } of { $total } repositories. { $errors }
    }
repo-has-a-different-origin = { $folder } has a different origin ({ $remote })
repo-linked = Linked { $name }
repo-not-cloned = Not cloned
repo-folder-not-found = Folder not found
repo-checking = Checking…
repo-double-click-to-open =
    { $remote }
    { $path }
    Double-click to open
repo-double-click-to-open-2 =
    { $subtitle }
    Double-click to open
repo-open-repository = Open repository
repo-fetch-repository = Fetch repository
repo-pull-repository = Pull repository
repo-open-in-file-manager = Open in file manager
repo-remove-from-workspace = Remove from workspace
repo-clone-this-repository = Clone this repository
repo-clone = Clone
repo-use-a-folder-that-already-has = Use a folder that already has this repository
repo-locate = Locate…
repo-unavailable = Unavailable
repo-conflicts = Conflicts
repo-clean = Clean

repo-undo-pick = Undo Resolution
repo-redo-pick = Redo Resolution
repo-next-unpicked = Next Unresolved Block
repo-search-output = Find in Output
repo-confirm-output-link = Open this link from conflict output in your browser?
