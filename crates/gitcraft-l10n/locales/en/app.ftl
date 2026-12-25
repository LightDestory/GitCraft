# The window frame, menus, toolbar, tabs, Start screen, notifications and updates.
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## chrome.rs

app-connect-github-gitlab-bitbucket-and-more = Connect GitHub, GitLab, Bitbucket and more
app-open-the-launchpad = Open the Launchpad
app-ready = Ready
app-waiting-for-ai = Waiting for AI…
app-stop-ai = Stop AI
app-cancel = Cancel
app-stop-this-job = Stop this job
app-report-a-problem-or-ask-for = Report a problem or ask for help
app-support = Support
app-zoom = Zoom
app-reset-zoom = Reset zoom
# A zoom level or UI scale, such as 125%.
app-zoom-percent = { $percent }%
app-whats-new-release-notes = What's new (release notes)
app-feature-plan = Feature plan
app-keyboard-shortcuts = Keyboard shortcuts
app-activity-log = Activity log
app-install-gitcraft-and-restart = Install GitCraft { $version } and restart
app-update-to-version = Update to v{ $version }
app-checking-update = Checking for updates…
app-update-retry-when-idle = GitCraft is busy. Click the update button again when the current operation finishes.
app-update-unconfirmed = The latest release could not be confirmed. Try again before restarting.
app-downloading-update = Downloading update…
app-downloading-update-2 = Downloading update { $percent }%
app-installing-gitcraft-update = Installing GitCraft update…
app-wait-for-the-update-to-finish = Wait for the update to finish before starting another operation.
app-repositories = Repositories
app-open = Open
app-drop-a-folder-or-file-to-open-its-repository = Drop a folder or file to open its Git repository
app-drop-a-folder-or-file-to-add-to-the-workspace = Drop a folder or file to add its Git repository to the workspace
app-clone = Clone
app-create = Create
app-search-repositories = Search repositories
app-favorites = Favorites
app-recent = Recent
app-repository-management = Repository Management
app-no-recent-repositories-yet = No recent repositories yet.
app-no-repositories-match = No repositories match “{ $filter }”.
app-preparing-the-sample-project = Preparing the sample project…
app-try-the-sample-project = Try the sample project
app-connect-more-integrations = Connect More Integrations
app-connect-a-hosting-or-issue-tracking = Connect a hosting or issue tracking account to see its pull requests and issues in the left panel and Launchpad.
app-connect-integrations = Connect Integrations
app-resources = Resources
app-preparing = Preparing…
app-intro-tutorials = Intro Tutorials
app-release-notes = Release Notes
app-documentation = Documentation
app-keyboard-shortcuts-2 = Keyboard Shortcuts
app-feature-plan-2 = Feature Plan
app-about-gitcraft = About GitCraft
app-preparing-a-sample-repository = Preparing a sample repository…
app-guided-sample-workflows = Guided sample workflows
app-practice-in-a-disposable-local-repository = Practice in a disposable local repository with its own files and history. Each workflow starts with a fresh sample.
app-close = Close
app-resume-last-sample = Resume last sample
app-resolve-a-conflict = Resolve a conflict
app-recover-a-stash = Recover a stash
app-review-a-commit = Review a commit
app-review-the-merge-sample = Review the merge sample
app-the-sample-has-no-active-merge = The sample has no active merge. Review the result in the graph or start a fresh conflict from Help.
app-resolve-a-merge-conflict = Resolve a merge conflict
app-the-sample-is-paused-in-a =
    The sample is paused in a merge. Open settings.txt in the conflicted files list.

    Choose the changes to keep or edit the result directly. After resolving the file, choose Commit and Merge in the commit panel.
app-recover-changes-from-a-stash = Recover changes from a stash
app-expand-stashes-and-select-draft-release =
    Expand Stashes and select Draft release note edits to see the saved change. Open its menu and choose Pop Stash.

    The current branch edits the same line. Resolve notes.txt from the conflicted files list. Check that the recovered changes are present before removing the saved stash.
app-select-document-the-release-checks-in =
    Select Document the release checks in the graph. Open guide.md from the changed files list to review the diff.

    Turn on Include unchanged files and open checklist.md to read the version recorded in this commit.
app-start-practicing = Start practicing
app-close-sample-tab = Close sample tab
app-dismiss-notification = Dismiss notification
app-copy-error-message = Copy error message

## frame.rs

app-minimize = Minimize
app-restore = Restore
app-maximize = Maximize

## guard.rs

app-save-or-discard-the-changes-to = Save or discard the changes to { $file } first.
app-wait-for-the-file-to-finish = Wait for the file to finish saving.
app-save-changes-before-closing = Save changes before closing?
app-save-changes-before-leaving = Save changes before leaving?
app-your-changes-are-lost-if-you =
    { $files }

    Your changes are lost if you don't save them.
app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Save is unavailable while GitCraft installs its update. Discard these changes, or cancel and try again when the installation finishes.
app-discard = Discard
app-save = Save

## history.rs

# How long ago something happened, as short as possible: in file history, blame, agents and pull requests. $unit is year, month, week, day, hour, minute or second.
app-age-short =
    { $unit ->
        [year] { $count }y
        [month] { $count }M
        [week] { $count }w
        [day] { $count }d
        [hour] { $count }h
        [minute] { $count }m
       *[second] { $count }s
    }

## menu.rs

app-check-for-updates-checked-just-now = Check for Updates · checked just now
app-check-for-updates-checked-minutes-ago = Check for Updates · checked { $minutes }m ago
app-check-for-updates = Check for Updates
app-new-tab = New Tab
app-close-tab = Close Tab
app-reopen-closed-tab = Reopen Closed Tab
app-clone-repo = Clone Repo...
app-init-repo = Init Repo...
app-open-repo = Open Repo...
app-open-repo-in-new-window = Open Repo in New Window…
app-open-repo-management = Open Repo Management
app-manage-workspaces = Manage Workspaces…
app-open-repo-in = Open Repo in { $editor }
app-open-external-terminal = Open External Terminal
app-open-in-file-manager = Open in File Manager
app-file-history-blame = File History / Blame...
app-preferences = Preferences...
app-sign-out = Sign Out
app-exit = Exit
app-quit = Quit
app-redo = Redo
app-undo = Undo
app-show-left-panel = Show Left Panel
app-show-commit-details-panel = Show Commit Details Panel
app-commit-details-below-graph = Commit Details Below Graph
app-show-toolbar-labels = Show Toolbar Labels
app-show-menus-in-title-bar = Show Menus in Title Bar
app-show-terminal-panel = Show Terminal Panel
app-increase-zoom = Increase Zoom
app-decrease-zoom = Decrease Zoom
app-reset-zoom-2 = Reset Zoom
app-toggle-full-screen = Toggle Full Screen
app-activity-log-2 = Activity Log
app-command-palette = Command Palette
app-guided-sample-workflows-2 = Guided Sample Workflows
app-copy-diagnostics = Copy diagnostics
app-view-activity-logs = View Activity Logs
app-view-release-notes = View Release Notes
app-join-discord = Join Discord
app-file = File
app-edit = Edit
app-view = View
app-help = Help
app-diagnostics-copied = Diagnostics copied
app-about-version = Version { $version }
app-debug-build = Debug build
app-github-repository = GitHub repository
app-report-an-issue = Report an issue
app-license = License
app-about-build = Build
app-about-system = System
app-about-commit = Commit
app-about-open-commit = Open this commit on GitHub
app-about-built = Built
app-about-target = Target
app-about-compiler = Compiler
app-about-os = Operating system
app-about-architecture = Architecture
app-about-git = Git
app-about-git-executable = Git executable
app-about-git-source-path = Found on the system PATH
app-about-git-source-configured = Chosen in Preferences
app-about-language = Interface language
app-about-scale = Interface scale
app-about-settings-folder = Settings folder
app-about-open-settings-folder = Open the settings folder
app-unknown = Unknown
app-checking = Checking…
app-copy-details = Copy details
app-copy-details-tip = Copy these details as text, to paste into a bug report
app-details-copied = Details copied to the clipboard
app-a-graphical-git-client-built-with = A graphical Git client built with Rust. Every action runs the real Git command line.

## mod.rs

app-could-not-save-preferences = Could not save preferences: { $error }

## screen.rs

app-rebased = Rebased { $branch }
app-rebased-detached-head = Rebased detached HEAD
app-dismiss-rebase-result = Dismiss rebase result
app-compare = Compare
app-compare-the-tips-before-and-after = Compare the tips before and after the rebase
app-history-filters-could-not-be-applied = History filters could not be applied
app-this-repository-could-not-be-opened = This repository could not be opened
app-clear-history-filters = Clear history filters
app-try-again = Try again
app-locate-folder = Locate folder…
app-locate-the-repository-folder = Locate the repository folder
app-loading-repository = Loading repository…

## settings.rs

app-default-profile = Default Profile

## tabs.rs

app-repositories-start-screen = Repositories (start screen)
app-launchpad = Launchpad
app-workspaces = Workspaces
app-new-tab-2 = New tab ({ $shortcut })
app-preferences-2 = Preferences
app-notifications = Notifications
# The title of a notification about a failed Git operation. $action is the operation, such as "Pushing…".
app-action-in-repository = { $action } in { $repository }
app-notifications-unread = Notifications ({ $badge } unread)
app-tabs-list = Tabs list
app-tabs-list-2 = Tabs list ({ $shortcut })
app-close-2 = Close { $title }
# A line in a repository tab's tooltip. $names lists the workspaces the repository belongs to.
app-tab-workspaces =
    { $count ->
        [one] Workspace: { $names }
       *[other] Workspaces: { $names }
    }
app-close-tab-2 = Close tab
app-close-other-tabs = Close other tabs
app-close-tabs-to-the-right = Close tabs to the right
app-rename-tab = Rename tab
app-move-tab-left = Move Tab Left
app-move-tab-right = Move Tab Right
app-drag-to-resize-the-tab-escape = Drag to resize the { $title } tab. Escape cancels. Double-click to fit the title.
app-tab-name = Tab name
app-rename = Rename
app-open-tabs = Open Tabs
app-closed-recently = Closed Recently
# The heading of the profile menu in the tab bar.
app-profiles-heading = PROFILES
# A badge after the name of the profile in use, in the profile menu.
app-profile-in-use-badge = In Use
# The accessible name of the profile button at the right end of the tab bar.
app-profile-menu = Profile menu
app-manage-profiles = Manage profiles...
app-accounts = Accounts...

## theme.rs

app-follow-system = Follow system
app-dark = Dark
app-light = Light
app-dark-high-contrast = Dark (High Contrast)
app-light-high-contrast = Light (High Contrast)

## toolbar.rs

app-fetch-all = Fetch All
app-pull-fast-forward-if-possible = Pull (fast-forward if possible)
app-pull-fast-forward-only = Pull (fast-forward only)
app-pull-rebase = Pull (rebase)
# A small label above the repository name in the toolbar.
app-toolbar-repository = repository
app-open-repositories = Open Repositories
# A small label above the branch name in the toolbar.
app-toolbar-branch = branch
# In the toolbar in place of the branch name when no branch is checked out. $sha is a short commit SHA.
app-toolbar-detached = { $sha } (detached)
app-filter-branches = Filter branches
app-checkout-a-local-branch = Checkout a local branch
app-open-worktree = { $name } (open worktree)
app-no-matching-branches = No matching branches
app-create-branch-b = Create branch...    { $menu }+B
app-nothing-to-undo = Nothing to undo
app-undo-2 = Undo { $action }
app-nothing-to-redo = Nothing to redo
app-redo-2 = Redo { $action }
app-pull = Pull
app-pull-is-not-available-when-in = Pull is not available when in a detached HEAD state
app-fetch = Fetch
app-pull-options = Pull options
app-select-the-default-pull-fetch-operation = Select the default pull/fetch operation to execute when clicking this button
app-set-as-default = Set as default
app-push = Push
app-push-is-not-available-when-in = Push is not available when in a detached HEAD state
app-branch = Branch
app-create-branch-b-2 = Create branch ({ $menu }+B)
app-stash = Stash
app-stash-changes = Stash changes
app-stash-options = Stash options
app-stash-with-a-title = Stash with a title
app-stash-and-keep-staged-changes = Stash and keep staged changes
app-stash-untracked-files-only = Stash untracked files only
app-pop = Pop
app-pop-the-latest-stash = Pop the latest stash
app-terminal = Terminal
app-toggle-the-terminal-panel-ctrl = Toggle the terminal panel (Ctrl+`)
app-actions = Actions
app-search = Search
app-search-commits-f = Search commits ({ $menu }+F)
app-fetch-all-remotes-l = Fetch all remotes    { $menu }+L
app-fetch-more-history = Fetch more history…
app-add-remote = Add remote...
app-repository-maintenance = Repository maintenance…
app-compare-commit-ranges = Compare commit ranges…
app-recover-commits-from-reflog = Recover commits from reflog…
app-recover-discarded-changes = Recover discarded changes…
app-initialize-edit-gitflow = Initialize / edit Gitflow...
app-add-submodule = Add Submodule...
app-add-a-new-worktree = Add a new worktree...
app-clean-up-local-branches = Clean Up Local Branches...
app-sparse-checkout = Sparse Checkout...
app-git-lfs-enable-for-this-repository = Git LFS: enable for this repository
app-git-lfs-track-a-pattern = Git LFS: track a pattern...
app-git-lfs-pull-lfs-files = Git LFS: pull LFS files
app-git-lfs-review-cache-cleanup = Git LFS: review cache cleanup...
app-save-or-cancel-the-changes-to = Save or cancel the changes to this file to search commits.

## updater.rs

app-an-update-is-ready-restart-gitcraft = An update is ready. Restart GitCraft to install it.
app-gitcraft-is-the-newest-version = GitCraft { $version } is the newest version.
app-could-not-check-for-updates = Could not check for updates: { $error }
app-the-update-could-not-be-downloaded = The update could not be downloaded: { $error }
app-could-not-save-preferences-before-restarting = Could not save preferences before restarting: { $error }
app-the-update-could-not-be-installed = The update could not be installed: { $error }

## weblinks.rs

app-isnt-on-a-website-gitcraft-can = { $remote } isn't on a website GitCraft can link to.
app-on-remote = { $link } on remote: { $remote }
app-on-remote-2 = On remote: { $remote }

## widgets.rs

# A month in a date, for the MMMM token of the date formats in Preferences. $month is 1 for January through 12 for December.
app-month-name =
    { $month ->
        [1] January
        [2] February
        [3] March
        [4] April
        [5] May
        [6] June
        [7] July
        [8] August
        [9] September
        [10] October
        [11] November
       *[12] December
    }
# A short month in a date, for the MMM token. $month is 1 for January through 12 for December.
app-month-short =
    { $month ->
        [1] Jan
        [2] Feb
        [3] Mar
        [4] Apr
        [5] May
        [6] Jun
        [7] Jul
        [8] Aug
        [9] Sep
        [10] Oct
        [11] Nov
       *[12] Dec
    }
# A weekday in a date, for the dddd token. $day is 1 for Monday through 7 for Sunday.
app-weekday-name =
    { $day ->
        [1] Monday
        [2] Tuesday
        [3] Wednesday
        [4] Thursday
        [5] Friday
        [6] Saturday
       *[7] Sunday
    }
# A short weekday in a date, for the ddd token. $day is 1 for Monday through 7 for Sunday.
app-weekday-short =
    { $day ->
        [1] Mon
        [2] Tue
        [3] Wed
        [4] Thu
        [5] Fri
        [6] Sat
       *[7] Sun
    }
app-time-hours-ago =
    { $count ->
        [one] { $count } hour ago
       *[other] { $count } hours ago
    }
app-time-days-ago =
    { $count ->
        [1] yesterday
       *[other] { $count } days ago
    }
app-time-weeks-ago =
    { $count ->
        [1] a week ago
       *[other] { $count } weeks ago
    }
app-time-months-ago =
    { $count ->
        [1] a month ago
       *[other] { $count } months ago
    }
app-time-years-ago =
    { $count ->
        [1] a year ago
       *[other] { $count } years ago
    }
app-time-years-or-more-ago = { $count }+ years ago
