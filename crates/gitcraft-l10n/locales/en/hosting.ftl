# Pull requests, issues, reviews and the Launchpad.
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## hosting.rs

hosting-check-permissions-or-reconnect = Check permissions or reconnect
hosting-connection-check-failed = Connection check failed
hosting-some-results-are-unavailable = Some results are unavailable
hosting-results-unavailable = Results unavailable
hosting-changes-requested = Changes requested
hosting-review-needed = Review needed
hosting-checks-blocked = Checks blocked
hosting-merge-blocked = Merge blocked
hosting-ready = Ready
hosting-drafts = Drafts
hosting-status-unavailable = Status unavailable
hosting-unknown-repository = Unknown repository
hosting-reviewer-unavailable = Reviewer unavailable
hosting-no-reviewers-requested = No reviewers requested
hosting-pull-request-stack = Pull request stack · #{ $number }
hosting-dependents = Dependents
hosting-parent = Parent
hosting-review-base-change = Review Base Change…
hosting-close = Close
hosting-the-pull-request-changed-refresh-launchpad = The pull request changed. Refresh Launchpad and review its stack again.
hosting-change-the-base-of-pull-request = Change the base of pull request #{ $number }?
hosting-source-current-base-new-base =
    { $title }

    Source · { $source }
    { $source_sha }

    Current base · { $current_base }
    { $current_base_sha }

    New base · { $requested_base }
    { $requested_base_sha }
hosting-change-base = Change Base
hosting-pull-request-base-updated = Pull request base updated.
hosting-github-accepted-the-base-update-launchpad = GitHub accepted the base update. Launchpad is refreshing the current branch tips.
hosting-saved-views = Saved Views
hosting-save-current-view = Save Current View…
hosting-rename = Rename { $name }
hosting-delete = Delete { $name }
hosting-delete-the-saved-launchpad-view = Delete the saved Launchpad view “{ $name }”?
hosting-delete-saved-view = Delete saved view
hosting-delete-view = Delete View
hosting-rename-view = Rename View
hosting-save-view = Save View
hosting-view-name = View name
hosting-a-saved-view-already-uses-this = A saved view already uses this name.
hosting-this-saved-view-is-no-longer = This saved view is no longer available.
hosting-use-up-to-48-characters-on = Use up to 48 characters on a single line.
hosting-merged = Merged #{ $number }
hosting-its-pull-request-was-merged-click = Its pull request was merged. Click to open it.
hosting-this-repositorys-remote-is-outside-the = This repository's remote is outside the configured hosting services.
hosting-loading = Loading…
# A section heading in the left panel for GitLab, in capitals where the language has them.
hosting-merge-requests-heading = MERGE REQUESTS
# A section heading in the left panel.
hosting-pull-requests-heading = PULL REQUESTS
hosting-start-a-pull-request = Start a pull request
hosting-closed = Closed
hosting-created-by-me = Created by me
hosting-merged-2 = Merged
hosting-open = Open
hosting-review-requested = Review requested
# Tooltip on a pull request in the left panel: its source and target branches, then who opened it.
hosting-pull-request-tip =
    { $source } → { $target }
    by { $author }
hosting-view-on = View on { $service }
hosting-view-pull-request = View pull request
hosting-load-more-pull-requests = Load more pull requests
hosting-loading-more = Loading more…
# A section heading in the left panel.
hosting-issues-heading = ISSUES
hosting-no-matching-pull-requests = No matching pull requests.
hosting-no-matching-pull-requests-on-the = No matching pull requests on the loaded pages.
hosting-view-issue = View issue
hosting-start-an-agent-session = Start an Agent Session
hosting-create-branch-for-this-issue = Create branch for this issue
hosting-view-issue-in = View issue in { $service }
hosting-load-more-issues = Load more issues
hosting-no-open-issues = No open issues.
hosting-branch-name = Branch name
hosting-create-a-branch-for = Create a branch for { $issue }
hosting-create-and-checkout = Create and Checkout
# A section heading; the number of checks may follow in brackets.
hosting-checks = Checks
hosting-loading-checks = Loading checks…
hosting-no-checks-were-reported = No checks were reported.
hosting-refresh-checks = Refresh checks
hosting-this-branchs-remote-is-outside-the = This branch's remote is outside the configured hosting services.
hosting-close-esc = Close (Esc)
hosting-open-in-browser = Open in browser
hosting-server-default = Server default
hosting-merge-without-squashing = Merge without squashing
hosting-merge-commit = Merge commit
hosting-squash-and-merge = Squash and merge
hosting-rebase-and-merge = Rebase and merge
hosting-fast-forward = Fast-forward
hosting-rebase-with-merge-commit = Rebase with merge commit
hosting-merge = Merge
hosting-draft-pull-requests-cannot-be-merged = Draft pull requests cannot be merged.
hosting-wants-to-merge = wants to merge
# Between two branch names drawn as pills: <source branch> into <target branch>.
hosting-into-target-branch = into
# Before how long ago the pull request was updated, which is drawn after it in another color.
hosting-updated = · updated
hosting-draft = Draft
hosting-check-out-this-pull-request-s = Check out this pull request’s exact source commit in detached HEAD mode
hosting-checkout = Checkout { $source }
hosting-merge-pull-request = Merge Pull Request
hosting-server-default-strategy = server default strategy
hosting-merge-2 = Merge #{ $number }?
hosting-this-merges-into-on-the-server = This merges { $source } into { $target } on the server ({ $method }).
hosting-refresh-merge-status = Refresh merge status
hosting-delete-remote-source-branch = Delete remote source branch
hosting-delete-local-source-branch = Delete local source branch
hosting-squash-commit-message = Squash commit message
hosting-leave-blank-to-use-the-server = Leave blank to use the server default
hosting-the-hosting-service-did-not-provide = The hosting service did not provide an available merge method. Check it in the browser.
hosting-no-description = No description.
# The heading above the comments of a pull request or issue.
hosting-comments-heading = COMMENTS
hosting-leave-a-comment = Leave a comment
hosting-comment = Comment
hosting-loading-comments = Loading comments…
hosting-no-comments-yet = No comments yet.
hosting-load-more-comments = Load more comments
hosting-retry = Retry
hosting-review = Review
hosting-loading-review = Loading review…
hosting-no-reviewers-requested-2 = No reviewers requested.
hosting-requested-reviewers = Requested reviewers · { $reviewers }
hosting-comma-separated-usernames = Comma-separated usernames
hosting-request-review = Request review
hosting-review-message = Review message
hosting-approve = Approve
hosting-request-changes = Request changes
hosting-choose-a-file = Choose a file
hosting-changed-file = Changed file
hosting-select-this-line-for-an-inline = Select this line for an inline comment
hosting-showing-the-first-1-500-diff = Showing the first 1,500 diff lines. Open the pull request in your browser to review later lines.
# $side is RIGHT for the new version of the file, LEFT for the old one.
hosting-comment-on-line =
    { $side ->
        [RIGHT] Comment on line { $number } (new)
       *[other] Comment on line { $number } (old)
    }
hosting-inline-comment = Inline comment
hosting-post-inline-comment = Post inline comment
# After the author of a review comment on a line of code.
hosting-comment-line-number = · line { $line }
hosting-review-updated = Review updated.
hosting-the-repository-s-destination-remote-changed = The repository’s destination remote changed. Open the pull request again.
hosting-delete-merged-source-local = Delete { $branch } from this clone if it still matches the merged commit?
hosting-delete-merged-source-remote = Delete { $branch } from the source repository if it still matches the merged commit?
hosting-delete-branch = Delete Branch
hosting-delete-merged-branch = Delete merged branch?
hosting-the-hosting-service-did-not-return = The hosting service did not return a verified HTTPS source repository.
hosting-the-source-branch-name-is-invalid = The source branch name is invalid.
hosting-could-not-confirm-that-is-safe = Could not confirm that { $source } is safe to delete from { $repository }.
hosting-deleted-from-the-source-repository = Deleted { $name } from the source repository
hosting-issue = Issue
hosting-this-issue-is-no-longer-open = This issue is no longer open.
hosting-opened-by = opened by
hosting-this-pull-request-stacks-on-so = This pull request stacks on #{ $number } ({ $title }), so it targets { $source }.
hosting-no-template = No template
hosting-choose-a-pull-request-template = Choose a pull request template
hosting-continue = Continue
hosting-template = Template
hosting-into-branch = Into branch
hosting-title = Title
hosting-description = Description
hosting-create-as-a-draft = Create as a draft
hosting-the-branch-is-pushed-first-if = The branch is pushed first if the remote doesn't have it yet.
hosting-start-a-pull-request-from = Start a pull request from { $branch }
hosting-write-with-ai = Write with AI
hosting-create-pull-request = Create Pull Request
hosting-creating-pull-request = Creating pull request…
hosting-created = Created #{ $number }: { $title }
hosting-check-out-pull-request = Check out pull request #{ $number }?
hosting-gitcraft-will-check-out-the-pull =
    GitCraft will check out the pull request’s source commit in detached HEAD mode in:
    { $path }
hosting-check-out = Check Out
hosting-the-selected-repository-is-no-longer = The selected repository is no longer open.
hosting-open-the-pull-request-s-destination = Open the pull request’s destination repository in GitCraft before checking it out.
hosting-launchpad = Launchpad
hosting-refresh = Refresh
hosting-refreshing = Refreshing…
hosting-refresh-pull-requests = Refresh pull requests
hosting-refresh-merge-requests = Refresh merge requests
hosting-refresh-issues = Refresh issues
hosting-local-work = Local Work
hosting-all = All
hosting-issues = Issues
hosting-pull-requests = Pull Requests
hosting-search-title-repository-person-label-or = Search title, repository, person, label or number
hosting-clear = Clear
hosting-all-providers = All providers
hosting-authored-by-me = Authored by me
hosting-review-requested-from-me = Review requested from me
hosting-assigned-to-me = Assigned to me
hosting-any-role = Any role
hosting-all-workspaces = All workspaces
hosting-by-attention = By attention
hosting-by-repository = By repository
hosting-by-reviewer = By reviewer
hosting-flat-list = Flat list
hosting-comfortable = Comfortable
hosting-compact = Compact
hosting-back-to-active = Back to Active
hosting-snoozed = Snoozed ({ $count })
hosting-some-workspace-repositories-could-not-be = Some workspace repositories could not be read. Refresh to retry.
hosting-could-not-read-this-workspace-refresh = Could not read this workspace. Refresh to retry.
hosting-matching-workspace-repositories = Matching workspace repositories...
hosting-loaded-results-shown =
    { $total ->
        [one] { $shown } of { $total } loaded result
       *[other] { $shown } of { $total } loaded results
    }
hosting-connect-a-hosting-or-issue-tracking = Connect a hosting or issue tracking account to see your pull requests and issues here.
hosting-open-accounts = Open Accounts
hosting-retrying = Retrying…
hosting-retry-2 = Retry { $service }
hosting-account-settings = Account Settings
hosting-no-snoozed-items-match-this-view = No snoozed items match this view.
hosting-loading-results = Loading results…
hosting-no-loaded-results-match-these-filters = No loaded results match these filters.
hosting-some-connected-services-could-not-return = Some connected services could not return results.
hosting-no-open-issues-assigned-to-you = No open issues assigned to you.
hosting-nothing-needs-you-right-now = Nothing needs you right now.
hosting-view-pull-request-stack = View pull request stack
hosting-checks-passed = Checks passed
hosting-checks-pending = Checks pending
hosting-checks-failed = Checks failed
hosting-checks-unavailable = Checks unavailable
hosting-open-check-details = { $checks } · Open check details
hosting-issue-actions = Issue actions
hosting-pull-request-actions = Pull request actions
hosting-copy-link = Copy Link
hosting-open-in-browser-2 = Open in Browser
hosting-open-pull-request = Open Pull Request
hosting-check-out-2 = Check Out…
hosting-view-stack = View Stack
hosting-move-to-active = Move to Active
hosting-unpin = Unpin
hosting-pin = Pin
hosting-snooze-for-24-hours = Snooze for 24 hours
hosting-snooze-for-7-days = Snooze for 7 days
hosting-snooze-until-updated = Snooze until updated
hosting-pinned-pull-requests = Pinned pull requests
hosting-pinned-issues = Pinned issues
hosting-pull-requests-2 = Pull requests
hosting-pull-requests-3 = { $repository } pull requests
# A heading in the Launchpad above the issues of one repository.
hosting-repository-issues = { $repository } issues
hosting-issues-assigned-to-you = Issues assigned to you
hosting-checking-account-connections = Checking account connections…
hosting-loading-results-from-connected-services = Loading results from connected services…
hosting-looking-for-a-matching-repository = Looking for a matching repository…
hosting-load-more-results = Load more results
hosting-could-not-load-all-launchpad-results = { $service } could not load all Launchpad results.
hosting-connect-an-integration = Connect an integration
hosting-select-an-integration = Select an integration
hosting-is-in-draft = { $repository }#{ $number } is in draft
hosting-no-pull-requests = No Pull Requests

hosting-reviewed-file = Mark as reviewed
# The screen-reader description of a file already reviewed, in the changed-file list of a review.
hosting-file-reviewed = Reviewed
hosting-saved-review-count =
    { $total ->
        [one] Reviewed { $reviewed } of { $total } loaded file in this profile
       *[other] Reviewed { $reviewed } of { $total } loaded files in this profile
    }
