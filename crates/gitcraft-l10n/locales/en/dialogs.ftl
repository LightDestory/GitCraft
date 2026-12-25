# Shared dialogs: clone, create, open, patches.
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## dialogs.rs

dialogs-cancel = Cancel
dialogs-close = Close
dialogs-the-file-dialog-couldnt-be-shown = The file dialog couldn't be shown. { $reason }
dialogs-is-not-a-git-repository = { $path } is not a Git repository
dialogs-open-a-git-repository = Open a Git repository
dialogs-where-to-clone-to = Where to clone to
# The label of the field for the address of the repository to clone.
dialogs-url = URL
dialogs-folder-name = Folder name
dialogs-suggested-from-the-repository-url = Suggested from the repository URL
dialogs-destination = Destination
# The grid label over the check boxes of a form, such as Clone's.
dialogs-options = Options
dialogs-browse-for-a-folder = Choose a folder on this computer
dialogs-clone-url-help = The repository's HTTPS or SSH address, as its host shows it.
dialogs-clone-folder-name-help = Leave it empty to use the repository's name.
dialogs-clone-destination-help = GitCraft creates this folder and clones the repository into it.
dialogs-clone-submodules-help = Also clone the repositories this one includes as submodules.
dialogs-clone-shallow-help = Download only recent history, for a faster clone of a large repository.
dialogs-clone-sparse-help = Check out only the folders you choose; the rest stay out of the working copy.
dialogs-initialize-submodules = Initialize submodules
dialogs-shallow-clone = Shallow clone
dialogs-commit-depth = Commit depth
dialogs-limit-history-by = Limit history by
dialogs-since-date = Since date
dialogs-depth = Depth
dialogs-how-many-commits-to-clone-from = How many commits to clone from the target branch.
dialogs-commits-older-than-this-date-will = Commits older than this date will not be cloned.
dialogs-branch-to-clone = Branch to clone
dialogs-default-branch = default branch
dialogs-the-default-branch-is-usually-main = The default branch is usually main or master, but you can specify a different one.
dialogs-any-additional-flags-for-git-clone = Any additional flags for git clone, entered exactly as on the command line.
dialogs-custom-flags = Custom flags
dialogs-blobless-clone = Blobless clone
dialogs-fetch-file-contents-as-git-needs = Fetch file contents as Git needs them.
dialogs-sparse-checkout = Sparse checkout
dialogs-one-path-per-line-only-these = One path per line. Only these paths are checked out; with none, only the files in the top folder.
dialogs-paths-to-include = Paths to include
# Placeholder in the box for the paths a sparse checkout includes, one per line. Translate only "e.g.".
dialogs-sparse-paths-example =
    e.g.
    src/
    docs/
    README.md
dialogs-loading-repositories = Loading repositories…
dialogs-connect-to-browse = Connect your { $service } account to browse repositories, or choose Clone with URL.
dialogs-no-clone-repositories = No repositories with a web clone URL are available. You can still use Clone with URL.
dialogs-repository-to-clone = Repository to clone
dialogs-private-repository-choice = { $name } (private)
dialogs-clone-with-url = Clone with URL
dialogs-clone-a-repo = Clone a Repo
dialogs-clone-a-repository = Clone a Repository
dialogs-enter-a-single-folder-name-inside = Enter a single folder name inside the selected directory.
dialogs-enter-a-valid-date-in-yyyy = Enter a valid date in 'YYYY-MM-DD' format
dialogs-date-cannot-be-in-the-future = Date cannot be in the future
dialogs-enter-a-commit-depth-of-at = Enter a commit depth of at least 1.
dialogs-clone-repository = Clone Repository
dialogs-cloning = Cloning…
dialogs-clone-finished = Clone finished
dialogs-ssh-host-key-changed-verify-the =
    SSH host key changed. Verify the new fingerprint with the server administrator before updating your SSH known_hosts file.
    { "" }
dialogs-ssh-could-not-verify-the-host =
    SSH could not verify the host. Retry in a terminal and accept its key only after confirming the fingerprint with the server administrator.
    { "" }
dialogs-select = Select...
dialogs-name = Name
dialogs-initialize-in = Initialize in
dialogs-full-path = Full path
dialogs-default-branch-name = Default branch name
dialogs-gitignore-template-optional = .gitignore Template (optional)
dialogs-license-optional = License (optional)
dialogs-initialize-with-lfs = Initialize with LFS
dialogs-add-a-readme = Add a README
dialogs-local-only = Local Only
dialogs-initialize-a-repo = Initialize a Repo
dialogs-initialize-a-repository = Initialize a Repository
dialogs-create-repository = Create Repository
dialogs-creating = Creating…
dialogs-remote-name = Remote name
dialogs-remote-url = Remote URL
dialogs-existing-url = Existing URL
dialogs-add-a-remote = Add a remote
dialogs-choose-a-remote-name-that-is = Choose a remote name that is unused in this repository.
dialogs-check-out-a-local-branch-before = Check out a local branch before publishing.
dialogs-attach-remote = Attach Remote
dialogs-branch-initial-push-will-be-available =
    Branch  { $reference }
    Initial push will be available after the first commit.
dialogs-local-branch-commit-destination-branch =
    Local branch  { $reference }
    Commit  { $commit }
    Destination branch  { $reference }
dialogs-service-destination-repository-visibility-local =
    Service  { $service }
    Destination  { $destination }
    Repository  { $name }
    Visibility  { $visibility }
    Local remote name  { $remote }

    { $branch }
dialogs-create-and-attach = Create and Attach
dialogs-create-and-push = Create and Push
dialogs-review-hosted-publishing = Review hosted publishing
dialogs-back = Back
dialogs-connecting-remote = Connecting remote…
dialogs-creating-repository = Creating repository…
dialogs-retry-connection-and-push = Retry Connection and Push
dialogs-repository-created-and-branch-pushed = Repository created and branch pushed
dialogs-repository-created-and-remote-attached = Repository created and remote attached
dialogs-review-publishing = Review Publishing
dialogs-repository-created = Repository created
dialogs-loading-destinations = Loading destinations…
dialogs-connect-your-account-to-create-a = Connect your { $service } account to create a repository there.
dialogs-no-destinations-are-available-for-this = No destinations are available for this connection.
dialogs-connect-account = Connect Account
dialogs-manage-connection = Manage Connection
dialogs-retry = Retry
dialogs-no-matching-entries = No matching entries.
dialogs-attach-an-existing-repository = Attach an existing repository
dialogs-repository-name = Repository name
dialogs-create-a-hosted-repository = Create a hosted repository
dialogs-workspace = Workspace
dialogs-project = Project
dialogs-owner = Owner
dialogs-select-2 = Select…
dialogs-visibility = Visibility
dialogs-description-optional = Description (optional)
dialogs-browse = Browse
dialogs-checking-destination = Checking destination...
dialogs-choose-a-parent-folder = Choose a parent folder

## patches.rs

dialogs-could-not-save-the-patch = Could not save the patch: { $error }
dialogs-patch = Patch
dialogs-save-patch = Save patch
dialogs-patch-saved-to = Patch saved to { $file }
dialogs-save-file-patch = Save file patch
dialogs-choose-a-patch-to-preview = Choose a patch to preview
dialogs-private-github-repository = Private GitHub repository
dialogs-destination-branch = Destination branch
dialogs-patch-filename = Patch filename
dialogs-choose-a-private-repository-that-you = Choose a private repository that you own or administer. The patch will be added under gitcraft-patches on the selected branch.
dialogs-share-a-private-patch = Share a private patch
dialogs-review-patch = Review patch
dialogs-checking-the-destination-and-preparing-the = Checking the destination and preparing the patch...
# The first four lines are a table: keep the values lined up in one column.
dialogs-private-patch-summary =
    GitHub account     { $account }
    Private repository { $repository }
    Branch             { $branch } ({ $commit }…)
    New file           gitcraft-patches/{ $file }

    People with access to this repository can read the patch. Upload creates a commit on the destination branch.

    { $paths ->
        [one] { $paths } affected path
       *[other] { $paths } affected paths
    } · { $bytes ->
        [one] { $bytes } byte
       *[other] { $bytes } bytes
    }
dialogs-patch-preview =
    { "" }
    Patch preview

    { "" }
dialogs-invalid-utf-8-bytes-are-shown =
    { "" }

    Invalid UTF-8 bytes are shown as replacement characters.
dialogs-preview-ends-here-local-patch-export =
    { "" }

    Preview ends here. Local patch export contains the full changes.
dialogs-review-private-patch-upload = Review private patch upload
dialogs-upload-patch = Upload patch
dialogs-uploading-the-reviewed-patch = Uploading the reviewed patch...
dialogs-patch-uploaded-to = Patch uploaded to { $link }
dialogs-patch-uploaded = Patch uploaded
dialogs-copy-link = Copy link
dialogs-open-on-github = Open on GitHub
dialogs-preview-patch = Preview patch
dialogs-reading-the-patch-and-checking-its = Reading the patch and checking its changes…
dialogs-could-not-preview-patch = Could not preview patch
dialogs-apply-patch = Apply Patch
dialogs-import-commits = Import Commits
dialogs-mailbox-empty-commits = Git imports messages without changes as empty commits. Remove cover letters before importing.
dialogs-mailbox-message-omitted = Git treats a line of three dashes as the start of a patch. The following text may be left out of commit messages.
dialogs-mailbox-patch-git-checks-each-commit = Mailbox patch. Git checks each commit in order as it imports the series.
dialogs-some-changes-do-not-apply-directly = Some changes do not apply directly.
dialogs-git-can-try-a-three-way = Git can try a three-way apply, which may leave conflicts to resolve.
dialogs-the-direct-apply-check-passed = The direct apply check passed.
dialogs-git-checks-again-when-you-apply = Git checks again when you apply the patch.
dialogs-affected-files = Affected files
dialogs-patch-contents = Patch contents
dialogs-patch-excerpt-first-24-kib = Patch excerpt · first 24 KiB
dialogs-recheck = Recheck
dialogs-ssh-verify-host = Verify the SSH host key
dialogs-git-username = Git username
dialogs-git-password = Git password or access token
dialogs-ssh-server-response = SSH server authentication
dialogs-ssh-remote-answer = Your answer goes to the SSH server. Never enter a private key passphrase here.
dialogs-ssh-check-fingerprint = Compare the fingerprint with a trusted source before saving this host key.
dialogs-check-request = Only respond if you started this operation and recognize the destination.
dialogs-ssh-trust = Trust Host
dialogs-send-response = Continue
dialogs-license-copyright = Copyright (C) [year] [name]
dialogs-license-apache-2-0 = Apache License 2.0
dialogs-license-artistic-2-0 = Artistic License 2.0
dialogs-license-bsd-2-clause = BSD 2-Clause "Simplified" License
dialogs-license-bsd-3-clause = BSD 3-Clause "New" or "Revised" License
dialogs-license-cc0-1-0 = Creative Commons Zero v1.0 Universal
dialogs-license-epl-1-0 = Eclipse Public License 1.0
dialogs-license-epl-2-0 = Eclipse Public License 2.0
dialogs-license-agpl-3-0 = GNU Affero General Public License v3.0
dialogs-license-gpl-2-0 = GNU General Public License v2.0
dialogs-license-gpl-3-0 = GNU General Public License v3.0
dialogs-license-lgpl-2-1 = GNU Lesser General Public License v2.1
dialogs-license-lgpl-3-0 = GNU Lesser General Public License v3.0
dialogs-license-isc = ISC License
dialogs-license-mit = MIT License
dialogs-license-mpl-2-0 = Mozilla Public License 2.0
dialogs-license-osl-3-0 = Open Software License 3.0
dialogs-license-ofl-1-1 = SIL Open Font License 1.1
dialogs-license-unlicense = The Unlicense
