# The commit graph and its columns, filters and labels.
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## graph.rs

graph-filter-branches-and-tags = Filter branches and tags
graph-no-matching-branches-or-tags = No matching branches or tags.
graph-check-out = Check Out
graph-check-out-detached = Check Out Detached
graph-check-out-2 = Check out { $name }
graph-preset-name = Preset name
graph-save-graph-preset = Save graph preset
graph-save-preset = Save Preset
graph-a-graph-preset-already-uses-that = A graph preset already uses that name.
graph-the-checked-out-commit-is-outside = The checked-out commit is outside the loaded history.
graph-go-to-checked-out-commit = Go to Checked-out Commit
# Read by screen readers for the column resize handles; the names match the column titles.
graph-column-width =
    { $column ->
        [refs] Branch / Tag column width
        [graph] Graph column width
        [message] Commit Description column width
        [author] Author column width
        [date] Commit Date / Time column width
        [sha] Sha column width
       *[changes] Changes column width
    }
graph-drag-or-use-the-left-and = Drag, or use the Left and Right arrow keys, to resize. Double-click or press Delete to reset.
# A column heading above the commit graph, in capitals where the language has them.
graph-column-branch-tag = BRANCH / TAG
graph-go-to-the-pinned-branch = Go to the pinned branch
# A column heading above the commit graph.
graph-column-commit-message = COMMIT MESSAGE
graph-column-settings = Column settings
graph-columns = Columns
graph-author = Author
graph-branch-tag = Branch / Tag
graph-changes = Changes
graph-commit-date-time = Commit Date / Time
graph-commit-description = Commit Description
graph-graph = Graph
graph-sha = Sha
graph-reset-column-widths = Reset column widths
graph-reset-columns-to-default-layout = Reset columns to default layout
graph-reset-columns-to-compact-layout = Reset columns to compact layout
graph-customize-this-repository = Customize this repository
graph-smart-branch-visibility-2 = Smart Branch Visibility
graph-save-current-layout = Save current layout…
graph-use-profile-defaults = Use profile defaults
graph-repository-graph-presets = Repository graph presets
graph-lazy-load-commits = Lazy Load Commits in Graph
graph-show-commit-description-in-graph = Show commit description in graph
graph-hidden-branches-tags = Hidden Branches / Tags
graph-show = Show { $name }
graph-show-all = Show all
# A column heading above the commit graph.
graph-column-author = AUTHOR
# A column heading above the commit graph.
graph-column-commit-date-time = COMMIT DATE / TIME
# A column heading above the commit graph: the commit ID.
graph-column-sha = SHA
# A column heading above the commit graph: lines added and removed.
graph-column-changes = CHANGES
graph-clear-filters = Clear filters
graph-edit = Edit
graph-committer-dates-through-utc = Committer dates { $from } through { $through } UTC
graph-committer-date-from-utc = Committer date from { $from } UTC
graph-committer-date-through-utc = Committer date through { $through } UTC
graph-filtered-history = Filtered history
graph-filtered-history-2 = Filtered history · { $detail }
graph-soloing-branches =
    { $count ->
        [one] Soloing { $count } branch: { $names }
       *[other] Soloing { $count } branches: { $names }
    }
graph-stop-soloing = Stop soloing
graph-first-bad-commit = First bad commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect in progress · { $count } marked · testing { $sha }
graph-reset-bisect = Reset bisect
graph-bisect-good = Good
graph-bisect-bad = Bad
graph-bisect-skip = Skip
graph-bisect-mark-the-checked-out-commit-good = Mark the checked-out commit as good
graph-bisect-mark-the-checked-out-commit-bad = Mark the checked-out commit as bad
graph-bisect-skip-the-checked-out-commit = Skip the checked-out commit, which can't be tested
graph-no-commits-yet-make-the-first = No commits yet — make the first one on the right.
# Placeholder in the summary box of the uncommitted changes row. WIP means work in progress.
graph-wip-hint = // WIP
# The accessible name of the uncommitted changes row at the top of the graph.
graph-working-changes-row = Working changes
graph-could-not-load-history-retry = Could not load history. Retry
graph-load-more-commits = Load more commits
graph-loading-more-commits = Loading more commits…
graph-browse-branches-and-tags-on-this = Browse branches and tags on this commit
graph-search-branches-and-tags-on-this = Search branches and tags on this commit
graph-remote-branch = Remote branch: { $name }
graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } uncommitted change in the worktree at { $path }. Click to open it.
       *[other] { $count } uncommitted changes in the worktree at { $path }. Click to open it.
    }
# How many files a commit changes, beside it in the graph.
graph-file-count =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
graph-search-commits-by-message-author-or = Search commits by message, author or sha
graph-previous-shift-enter = Previous (Shift+Enter)
graph-next-enter = Next (Enter)
graph-close-esc = Close (Esc)
graph-history-filters = History filters
# How many commits match the search in the graph. $scope is loaded while older history can still be searched, otherwise all.
graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } loaded match
               *[other] { $count } loaded matches
            }
       *[all]
            { $count ->
                [one] { $count } match
               *[other] { $count } matches
            }
    }
# The selected search result and how many commits match. $scope is loaded or all, as above.
graph-search-match-position =
    { $scope ->
        [loaded] { $position } of { $count } loaded matches
       *[all] { $position } of { $count } matches
    }
graph-searching-older-commits = Searching older commits…
graph-search-older-commits = Search older commits
graph-could-not-load-older-commits = Could not load older commits
graph-pull-request =
    { "" }
    Pull request #{ $number }
graph-tag = Tag
graph-remote-branch-2 = Remote Branch
graph-current-branch = Current Branch
graph-local-branch = Local Branch
graph-upstream-is-missing-locally-fetch-with = Upstream { $upstream } is missing locally. Fetch with pruning or set a new upstream.
graph-no-upstream-branch-configured = No upstream branch configured.
graph-up-to-date-with-upstream = Up to date with the local ref for { $upstream }.
graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit ahead of the local ref for { $upstream }.
       *[other] { $count } commits ahead of the local ref for { $upstream }.
    }
graph-behind-upstream =
    { $count ->
        [one] { $count } commit behind the local ref for { $upstream }.
       *[other] { $count } commits behind the local ref for { $upstream }.
    }
graph-ahead-and-behind-upstream = { $ahead } ahead and { $behind } behind the local ref for { $upstream }.
graph-merging-into = Merging { $incoming } into { $current }
graph-rebasing-onto = Rebasing { $incoming } onto { $current }
graph-merge-in-progress = Merge in progress
graph-rebase-in-progress = Rebase in progress
# $state is the Git operation: cherry-picking, reverting or applying-mailbox (git am).
graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick in progress
        [reverting] Revert in progress
        [applying-mailbox] Patch import in progress
       *[other] Git operation in progress
    }
# $status is one of the in-progress messages above.
graph-with-merge-conflicts = { $status } — merge conflicts detected
graph-abort-merge = Abort Merge
# $operation is the Git command: cherry-pick, revert, am (patch import) or rebase.
graph-abort-operation =
    { $operation ->
        [cherry-pick] Abort Cherry-pick
        [revert] Abort Revert
        [am] Abort Patch Import
       *[other] Abort Rebase
    }
# $operation is the Git command: cherry-pick, revert, am (patch import) or rebase.
graph-continue-operation =
    { $operation ->
        [cherry-pick] Continue Cherry-pick
        [revert] Continue Revert
        [am] Continue Patch Import
       *[other] Continue Rebase
    }
graph-recovery = Recovery
graph-skip-commit = Skip Commit
graph-git-could-not-verify-the-merge = Git could not verify the merge. Refresh the repository and try again.
graph-git-could-not-verify-the-operation = Git could not verify the operation. Refresh the repository and try again.
graph-git-will-try-to-restore-the = Git will try to restore the index and working tree from before the merge. Review Working Changes afterward, especially if the merge started with local edits.
graph-git-will-return-the-branch-to = Git will return the branch to its pre-rebase tip. Edits made during the rebase can be lost. Review Working Changes afterward for any reapplied autostash.
graph-git-will-stop-this-operation-and = Git will stop this operation and try to restore its starting state. Conflict resolutions made during the operation can be lost.
graph-the-git-operation-changed-review-the = The Git operation changed. Review the current state before aborting.
