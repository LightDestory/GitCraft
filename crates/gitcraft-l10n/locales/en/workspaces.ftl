# Workspaces and Repository Management.
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## manage.rs

workspaces-failed = Failed
workspaces-succeeded = Succeeded
workspaces-scan-for-repositories = Scan for repositories
workspaces-checked-folders =
    { $count ->
        [one] Checked { $count } folder
       *[other] Checked { $count } folders
    }
workspaces-close = Close
# After scanning a folder for repositories.
workspaces-repositories-found =
    { $count ->
        [one] { $count } repository found
       *[other] { $count } repositories found
    }
# After scanning: linked worktrees are shown with their main repository.
workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } linked worktree grouped
       *[other] { $count } linked worktrees grouped
    }
workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } folder could not be read
       *[other] { $count } folders could not be read
    }
workspaces-filter-discovered-repositories = Filter discovered repositories
workspaces-select-visible = Select visible
workspaces-clear-visible = Clear visible
# How many repositories are selected.
workspaces-selected-count = { $count } selected
workspaces-no-git-working-directories-found = No Git working directories found.
workspaces-no-repositories-match-the-filter = No repositories match the filter.
workspaces-already-in-favorites = Already in Favorites
workspaces-review-discovered-repositories = Review discovered repositories
workspaces-add-to-favorites = Add to Favorites
workspaces-added-to-favorites =
    { $count ->
        [one] Added { $count } repository to Favorites
       *[other] Added { $count } repositories to Favorites
    }
workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Warning: { $count } remote branch will be deleted. This cannot be undone.
       *[other] Warning: { $count } remote branches will be deleted. This cannot be undone.
    }
workspaces-older-than-days = Older than (days):
workspaces-merge-status = Merge status:
workspaces-any = Any
workspaces-merged = Merged
workspaces-not-merged = Not merged
workspaces-remote-status = Remote status:
workspaces-has-upstream = Has upstream
workspaces-doesnt-have-upstream = Doesn't have upstream
workspaces-upstream-gone = Upstream gone
workspaces-compare-patches-against-the-default-branch = Compare patches against the default branch. Equivalent patches may have different commits.
workspaces-include-squash-and-rebase-merged-changes = Include squash- and rebase-merged changes
workspaces-enter-the-age-in-whole-days = Enter the age in whole days.
workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } of { $total } eligible branch
       *[other] { $shown } of { $total } eligible branches
    }
workspaces-select-all-branches = Select all branches
# A link that shows or hides the repositories left out of a review. $action is show or hide.
workspaces-show-excluded =
    { $action ->
        [hide] Hide excluded ({ $count })
       *[show] Show excluded ({ $count })
    }
workspaces-default-branch = Default branch
workspaces-checked-out-at = Checked out at { $worktree }
workspaces-loading = Loading…
workspaces-no-branches-match-the-current-filters = No branches match the current filters
workspaces-equivalent-patch = equivalent patch
workspaces-not-merged-2 = not merged
workspaces-merged-state = merged
# A branch whose upstream branch was deleted on the remote.
workspaces-upstream-branch-gone = { $upstream } (gone)
workspaces-none = None
workspaces-upstream = Upstream
# A check box beside a branch to delete. When checked, its remote branch is deleted too.
workspaces-delete-remote-option = remote
workspaces-also-delete-remote-branch = Also delete remote branch { $upstream }
workspaces-delete-branches =
    { $count ->
        [one] Delete { $count } branch
       *[other] Delete { $count } branches
    }
workspaces-clean-up-local-branches = Clean Up Local Branches
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Turn On
workspaces-update = Update
workspaces-turn-off = Turn Off
workspaces-only-files-matching-these-patterns-stay = Only files matching these patterns stay in the working folder (one per line, .gitignore style). Everything else is still in the repository.
workspaces-favorites = Favorites
workspaces-open = Open
workspaces-recent = Recent
workspaces-search-repositories = Search repositories
workspaces-scan-folder = Scan Folder
workspaces-choose-a-folder-to-scan-for = Choose a folder to scan for Git repositories
workspaces-read-the-working-copy-and-branch = Read the working copy and branch status again
workspaces-refresh-status = Refresh status
workspaces-fetch-all = Fetch all
workspaces-fetch-all-repositories = Fetch all repositories
workspaces-pull-all = Pull all
workspaces-pull-all-repositories = Pull all repositories
workspaces-location = Location
workspaces-repository = Repository
workspaces-resize-column = Resize { $title } column
workspaces-branch = Branch
workspaces-remove-all = Remove all
# A link that fetches the { $count } repositories listed in the group.
workspaces-fetch = Fetch { $count }
workspaces-open-repositories =
    { $count ->
        [one] Open { $count } repository
       *[other] Open { $count } repositories
    }
workspaces-no-results-found = No results found
workspaces-none-yet = None yet
workspaces-git-operation-running = Git operation running
workspaces-add-repository-to-favorites = Add repository to favorites
workspaces-remove-repository-from-favorites = Remove repository from favorites
workspaces-worktree-of = worktree of { $repository }
workspaces-fetch-repository = Fetch repository
workspaces-open-in-file-manager = Open in File Manager
workspaces-pull-repository = Pull repository
workspaces-remove-repository = Remove repository
workspaces-checked = Checked { $age }
workspaces-checking = Checking…
workspaces-the-repository-is-unavailable = The repository is unavailable.
workspaces-conflicts = Conflicts
workspaces-clean = Clean
# How many uncommitted changes a repository has.
workspaces-change-count =
    { $count ->
        [one] { $count } change
       *[other] { $count } changes
    }
workspaces-repository-management = Repository Management
workspaces-no-repositories-to-fetch = No repositories to fetch
workspaces-no-repositories-to-pull = No repositories to pull
workspaces-wait-for-the-repositories-being-pulled = Wait for the repositories being pulled or fetched to finish
workspaces-wait-for-the-current-repository-operation = Wait for the current repository operation to finish before fetching or pulling this selection
# While pulling or fetching every repository in a workspace. $action is pull or fetch.
workspaces-bulk-progress =
    { $action ->
        [pull] Pulling repositories ({ $done } of { $total } complete)…
       *[fetch] Fetching repositories ({ $done } of { $total } complete)…
    }
workspaces-skipped-the-folder-no-longer-contains = Skipped { $path }. The folder no longer contains the workspace repository.
# After pulling or fetching every repository in a workspace. $action is pull or fetch; $failed is how many failed.
workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pulled { $done } of { $total } repository
                       *[other] Pulled { $done } of { $total } repositories
                    }
               *[fetch]
                    { $total ->
                        [one] Fetched { $done } of { $total } repository
                       *[other] Fetched { $done } of { $total } repositories
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pulled { $done } of { $total } repository; { $failed } failed
                       *[other] Pulled { $done } of { $total } repositories; { $failed } failed
                    }
               *[fetch]
                    { $total ->
                        [one] Fetched { $done } of { $total } repository; { $failed } failed
                       *[other] Fetched { $done } of { $total } repositories; { $failed } failed
                    }
            }
    }
workspaces-all-repositories = All repositories
workspaces-all-operations = All operations
workspaces-any-result = Any result
workspaces-copy-summary = Copy Summary
workspaces-copy-the-time-operation-and-result = Copy the time, operation and result for each matching entry. Commands, output and repository paths are omitted.
# How many log entries the filter shows.
workspaces-entries-shown =
    { $count ->
        [one] { $shown } of { $count } entry
       *[other] { $shown } of { $count } entries
    }
workspaces-no-activity-matches-these-filters = No activity matches these filters.
workspaces-no-git-activity-yet = No Git activity yet.
workspaces-command-duration = Command duration
workspaces-command-took-at-least-2-seconds = Command took at least 2 seconds
workspaces-open-conflict = Open Conflict
workspaces-review-stash = Review Stash
workspaces-activity-log = Activity Log
# A feature plan stage's title, without saying how far along it is.
workspaces-plan-main-window = Main window and everyday Git
workspaces-stage-1 = Stage 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Tabs, toolbar, panels, commit graph · Stage, commit, amend, discard · Branches, tags, stashes · Fetch, pull, push · Undo / redo, search, activity log
# A feature plan stage's title, without saying how far along it is.
workspaces-plan-deeper-graph-and-diffs = Deeper graph and diffs
workspaces-hunk-inline-split-diffs-line-staging = Hunk / inline / split diffs, line staging, edit and save · File history and blame · More graph columns, solo / hide branches · Compare commits, load more history, image diffs
workspaces-stage-2 = Stage 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Interactive rebase · Merge conflict tool · Reword, squash, drop
workspaces-rewriting-history-and-conflicts = Rewriting history and conflicts
workspaces-stage-3 = Stage 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotes, worktrees, submodules · Gitflow, LFS · Credential Manager, SSH, GPG · Job queue with progress
workspaces-repository-management-and-accounts = Repository management and accounts
workspaces-stage-4 = Stage 4
workspaces-command-palette-built-in-terminal-workspaces = Command palette · Built-in terminal · Workspaces, profiles, preferences · Themes
workspaces-productivity = Productivity
workspaces-stage-5 = Stage 5
workspaces-online-services-ai-and-shipping = Online services, AI and shipping
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull requests, issues, Launchpad · Cloud patches, teams · AI helpers, Agents view · Installers and updates
workspaces-stage-6 = Stage 6
workspaces-gitcraft-feature-plan = GitCraft feature plan
# A feature plan stage's status badge: the stage is shipped.
workspaces-plan-done = Done
# A feature plan stage's status badge: the stage is being built now.
workspaces-plan-in-progress = In progress
# A feature plan stage's status badge: the stage has not started yet.
workspaces-plan-planned = Planned

## workspace.rs

# A small heading above a workspace's name.
workspaces-workspace-heading = WORKSPACE
# How many repositories the filter shows.
workspaces-repositories-shown = { $shown } of { $total } shown

## workspaces.rs

workspaces-workspaces = Workspaces
workspaces-workspace = Workspace
workspaces-deleted-the-workspace = Deleted the workspace
# A small heading above the Workspaces title.
workspaces-workspaces-heading = WORKSPACES
workspaces-new-workspace = New workspace
workspaces-import = Import
workspaces-editor-workspace-file = Editor workspace file…
workspaces-gitcraft-workspace-file = GitCraft workspace file…
workspaces-all-workspaces = ← All workspaces
workspaces-choose-a-code-workspace-file = Choose a .code-workspace file
workspaces-editor-workspace = Editor workspace
workspaces-created-the-workspace = Created the { $name } workspace
workspaces-search-workspaces = Search workspaces
workspaces-no-workspaces-yet-create-one-to = No workspaces yet. Create one to group repositories.
workspaces-no-workspaces-match-this-search = No workspaces match this search.
# How many repositories a workspace has.
workspaces-repository-count =
    { $count ->
        [one] { $count } repository
       *[other] { $count } repositories
    }
# How many repositories a workspace has, and how many of their folders are missing.
workspaces-repository-count-missing =
    { $count ->
        [one] { $count } repository · { $missing } missing
       *[other] { $count } repositories · { $missing } missing
    }
workspaces-delete-workspace = Delete workspace
workspaces-export-workspace = Export workspace
workspaces-edit-workspace = Edit workspace
workspaces-edit-the-workspace-name-and = Change the workspace name and colour
workspaces-save-changes = Save changes
workspaces-concurrent-edit = The profile or workspace list changed in another window. Check the current workspace and try again.
workspaces-updated-the-workspace = Updated the { $name } workspace
workspaces-this-workspace = this workspace
workspaces-delete-the-workspace = Delete the { $name } workspace?
workspaces-its-repositories-stay-on-disk-only = Its repositories stay on disk. Only the workspace is removed.
workspaces-cancel = Cancel
workspaces-select-a-workspace-to-see-its = Select a workspace to see its repositories and actions.
workspaces-workspace-name = Workspace name
workspaces-open-or-clone-some-repositories-first = Open or clone some repositories first, or add them from the workspace dashboard.
workspaces-repositories = Repositories
workspaces-clear = Clear
workspaces-select-all = Select all
workspaces-create-workspace = Create workspace

workspaces-sparse-cone-directories = Enter one folder per line. Cone mode also keeps files in the repository root and in each folder’s parent directories.
