# Messages from files, worktrees, updates, launching tools, terminals and settings (the back end).
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## discard_backups.rs

core-system-could-not-identify-the-discarded-changes = Could not identify the discarded changes.
core-system-choose-a-gitcraft-discard-backup = Choose a GitCraft discard backup.
core-system-this-discard-backup-is-no-longer = This discard backup is no longer available.
core-system-could-not-read-the-files-in = Could not read the files in this restore backup.
core-system-there-are-no-files-in-this = There are no files in this restore backup.
core-system-the-files-have-changed-since-the = The files have changed since the restore. Save those changes before recovering this backup.
core-system-an-untracked-file-would-be-overwritten = An untracked file would be overwritten. Move it before recovering this backup.
core-system-could-not-reset-the-working-files =
    { $message }
    Could not reset the working files after recovery failed: { $detail }
    The backup is still available.

## external.rs

core-system-could-not-start = Could not start { $program }: { $error }
core-system-choose-an-editor-executable = Choose an editor executable.
core-system-the-executable-was-not-found-browse = The executable was not found. Browse to its full path or use a command on PATH.
core-system-this-editor-has-no-launcher-on = This editor has no launcher on this platform.
core-system-via-launch-services-use-open-sample = { $app } via Launch Services. Use Open sample to verify.
core-system-the-launcher-was-not-found-on = The { $cmd } launcher was not found on PATH. Choose a custom executable if the editor is installed.
core-system-could-not-create-a-temporary-folder = Could not create a temporary folder: { $error }
core-system-could-not-write-the-sample-file = Could not write the sample file: { $error }
core-system-the-temporary-folder-path-is-not = The temporary folder path is not valid UTF-8.
core-system-choose-the-editor-executable-in-preferences = Choose the editor executable in Preferences > External Tools.
core-system-choose-a-supported-editor-in-preferences = Choose a supported editor in Preferences > External Tools.
core-system-editor-launcher-wasnt-found = Editor launcher { $cmd } wasn't found.
core-system-editor-launcher-wasnt-found-choose-its = Editor launcher { $cmd } wasn't found. Choose its executable in Preferences > External Tools.
core-system-could-not-open = Could not open { $app }: { $stderr }
core-system-choose-the-terminal-executable-in-preferences = Choose the terminal executable in Preferences > External Tools.
core-system-choose-a-supported-terminal-in-preferences = Choose a supported terminal in Preferences > External Tools.
core-system-no-terminal-launcher-found-choose-one = No terminal launcher found. Choose one in Preferences > External Tools.
core-system-git-bash-wasnt-found-next-to = Git Bash wasn't found next to the configured Git executable.
core-system-custom-flags-contain-an-unclosed-quote = Custom flags contain an unclosed quote.

## extras.rs

core-system-this-file-has-no-changes-to = This file has no changes to export.
core-system-there-are-no-uncommitted-changes-to = There are no uncommitted changes to put in a patch (new files must be staged first).
core-system-merge-commits-cannot-be-exported-as = Merge commits cannot be exported as mailbox patches. Choose the individual commits instead.
core-system-the-patch-series-exceeds-the-64 = The patch series exceeds the 64 MB export limit. Select fewer commits.
core-system-the-patch-contains-a-path-that = The patch contains a path that is not valid UTF-8.
core-system-git-could-not-list-all-paths = Git could not list all paths in the patch.
core-system-git-could-not-identify-both-paths = Git could not identify both paths in a renamed file.
core-system-no-paths-found-in-the-patch = No paths found in the patch.
core-system-could-not-open-the-git-commit = Could not open the Git commit template: { $error }
core-system-git-commit-templates-must-be-text = Git commit templates must be text under 64 KB.
core-system-the-git-commit-template-is-not = The Git commit template is not UTF-8.
core-system-select-a-regular-file = Select a regular file
core-system-could-not-read-the-patch-for = Could not read the patch for review: { $error }
core-system-the-temporary-patch-path-contains-unsupported = The temporary patch path contains unsupported characters.
core-system-could-not-read-the-patch-preview = Could not read the patch preview: { $error }
core-system-the-file-summary-is-unavailable-for = The file summary is unavailable for this mailbox. Git will decode the messages when you import them.
core-system-the-patch-file-changed-after-you = The patch file changed after you reviewed it. Open the preview again before applying.
core-system-could-not-read-the-patch-file = Could not read the patch file: { $error }
core-system-the-patch-filename-contains-unsupported-characte = The patch filename contains unsupported characters.
core-system-finish-or-abort-the-current-git = Finish or abort the current Git operation before importing a mailbox patch.
core-system-saved-checkout-missing = The saved folder is no longer a Git checkout. Locate the repository or clone it again.
core-system-the-saved-path-is-a-file = The saved path is a file. Choose the repository folder.
core-system-the-repository-folder-could-not-be = The repository folder could not be found.
core-system-could-not-open-the-repository-folder = Could not open the repository folder. { $error }
core-system-enter-each-range-as-base-tip = Enter each range as base..tip, using two commit IDs, branches, or tags.
core-system-git-could-not-resolve-to-a = Git could not resolve { $reference } to a commit.
core-system-conflict-prevention-is-off-while-is = Conflict prevention is off while { $head } is checked out.
core-system-no-branch-matches-this-repositorys-base = No branch matches this repository's base branches.
core-system-no-target-branch-to-compare-with = No target branch to compare with.
core-system-git-could-not-resolve-both-commits = Git could not resolve both commits for the preview.
core-system-git-reported-a-merge-conflict-without = Git reported a merge conflict without naming a file.

## files.rs

core-system-the-displayed-diff-has-changed-refresh = The displayed diff has changed. Refresh it and select the change again.
core-system-partial-staging-requires-utf-8-text = Partial staging requires UTF-8 text. Stage the whole file to preserve its original encoding.
core-system-that-change-is-no-longer-there = That change is no longer there. The file changed; try again.
core-system-invalid-hunk-header = Invalid hunk header
core-system-invalid-old-hunk-range = Invalid old hunk range
core-system-invalid-new-hunk-range = Invalid new hunk range
core-system-hunk-at-line-did-not-apply = hunk at line { $start } did not apply
core-system-hunk-range-overflow = Hunk range overflow
core-system-the-temporary-index-path-is-not = The temporary index path is not valid UTF-8.
core-system-the-original-path-already-exists-move = The original path already exists. Move it before stashing the rename.
core-system-could-not-open-a-temporary-rename = Could not open a temporary rename patch.
core-system-there-are-no-unstaged-changes-to = There are no unstaged changes to discard.
core-system-the-rename-or-its-working-file = The rename or its working file changed. Refresh and try again.
core-system-git-kept-the-snapshot-in-stashes = Git kept the snapshot in Stashes before cleanup failed. { $message }
core-system-there-are-no-untracked-files-to = There are no untracked files to stash.
core-system-could-not-read-all-untracked-paths = Could not read all untracked paths safely.
core-system-an-untracked-file-overlaps-a-staged = An untracked file overlaps a staged deletion. Commit or unstage that deletion first.
core-system-the-displayed-diff-changed-refresh-it = The displayed diff changed. Refresh it and select the change again.
core-system-the-selected-hunk-is-unavailable = The selected hunk is unavailable.
core-system-the-selected-change-overlaps-staged-changes = The selected change overlaps staged changes. Stash the file or unstage the overlapping changes first.
core-system-no-changed-lines-were-selected = No changed lines were selected.
core-system-the-selection-was-saved-to-the = The selection was saved to the stash. Git could not remove it from the working folder: { $error }
core-system-the-file-is-too-large-for = The file is too large for format preview.
# A text encoding. BOM is the byte order mark.
core-system-utf-8-with-bom = UTF-8 with BOM
core-system-no-line-endings = No line endings
core-system-git-could-not-verify-the-file = Git could not verify the file’s working-tree-encoding attribute.
core-system-git-specifies-a-working-tree-encoding = Git specifies a working-tree encoding for this file. Review .gitattributes before converting it to UTF-8.
core-system-the-file-changed-outside-this-editor = The file changed outside this editor. Your draft was kept; reopen the file and compare before saving.
core-system-file-has-no-parent-directory = File has no parent directory
core-system-file-has-no-name = File has no name
core-system-the-file-resolves-outside-this-repository = The file resolves outside this repository and cannot be saved here.
core-system-the-file-resolves-into-the-repositorys = The file resolves into the repository's Git metadata and cannot be saved here.
core-system-the-resolved-path-is-not-valid = The resolved path is not valid UTF-8 and its attributes cannot be verified.
core-system-could-not-verify-the-git-lfs = Could not verify the Git LFS lock for { $file }: { $error }
core-system-lock-with-git-lfs-before-editing = Lock { $file } with Git LFS before editing it.
core-system-the-output-format-or-destination-changed = The output format or destination changed after preview. Review the file format again before saving.
# Shown after the code ENCODING_DECODE_LOSS, which stays in English.
core-system-existing-bytes-cannot-be-decoded = Existing bytes cannot be decoded with this encoding. Choose the correct repository encoding or explicitly convert the reviewed text to UTF-8; the original file was kept.
core-system-reload-the-file-history-to-continue = Reload the file history to continue.
core-system-this-history-position-is-invalid = This history position is invalid.
core-system-choose-a-commit-to-blame = Choose a commit to blame.
core-system-could-not-read-this-file-for = Could not read this file for blame
core-system-this-file-exceeds-the-2-mb = This file exceeds the 2 MB blame limit. Open it in an external editor.
core-system-this-file-exceeds-the-100-000 = This file exceeds the 100,000 line blame limit.
core-system-is-not-a-file-in-this = "{ $file }" is not a file in this repository
core-system-could-not-read-this-file-it = Could not read this file. It may have been moved or removed.
core-system-this-file-is-too-large-to = This file is too large to copy.
core-system-this-is-a-binary-file-so = This is a binary file, so it can't be copied as text.

## git.rs

core-system-git-version-check-timed-out = Git version check timed out.
core-system-git-could-not-start-requirement = GitCraft requires Git 2.38 or newer. Git could not start. Check Preferences > Experimental > Git Executable.
core-system-git-is-too-old = GitCraft requires Git 2.38 or newer. The configured executable reports Git { $version }.
core-system-git-reported-no-version = GitCraft requires Git 2.38 or newer. The configured executable did not report a Git version.
core-system-history-filters-must-be-at-most = History filters must be at most 4,096 bytes and cannot contain NUL characters.
core-system-enter-dates-in-yyyy-mm-dd = Enter dates in YYYY-MM-DD format.
core-system-the-end-date-must-be-on = The end date must be on or after the start date.
core-system-choose-a-supported-content-search-mode = Choose a supported content search mode.
core-system-enter-a-repository-relative-path-using = Enter a repository-relative path using forward slashes.
core-system-a-git-read-stopped-unexpectedly = a Git read stopped unexpectedly
core-system-git-status-read-stopped-unexpectedly = Git status read stopped unexpectedly
# Shown above a diff. $old and $new are Git file modes such as 100644 and 100755.
core-system-file-mode-changed = File mode changed from { $old } to { $new }
core-system-partial-changes-and-text-patch-export = Partial changes and text patch export require UTF-8 patch contents. Stage the whole file to preserve its original bytes, or explicitly convert it to UTF-8 first.
core-system-large-diff-use-the-virtualized-comparison = Large diff: use the virtualized comparison or full-file actions.
core-system-binary-file = Binary file
core-system-history-changed-reload-the-repository-to = History changed; reload the repository to continue.

## jobs.rs

core-system-could-not-create-a-cancellable-git = Could not create a cancellable Git job: { $error }
core-system-could-not-start-git = Could not start git: { $error }

## lfs_preview.rs

core-system-could-not-read-the-selected-git = Could not read the selected Git LFS pointer. Refresh the file and try again.
core-system-the-lfs-pointer-changed-refresh-the = The LFS pointer changed. Refresh the file and review the new object ID.
core-system-git-lfs-kept-the-pointer-because = Git LFS kept the pointer because it could not cache the object. Check the LFS endpoint and download settings.
core-system-the-working-copy-no-longer-has = The working copy no longer has this pointer. Existing file content was kept.
core-system-this-pointer-uses-a-git-lfs = This pointer uses a Git LFS extension. Restore it with the repository's Git LFS configuration.
core-system-the-pointer-differs-from-the-current = The pointer differs from the current commit or staged version. Review the file before restoring it.
core-system-the-working-pointer-is-unavailable = The working pointer is unavailable.
core-system-the-working-pointer-changed-review-the = The working pointer changed. Review the file before restoring it.
core-system-git-lfs-did-not-report-a = Git LFS did not report a local cache.
core-system-download-the-git-lfs-object-before = Download the Git LFS object before replacing its working copy pointer.
core-system-the-cached-lfs-object-is-larger = The cached LFS object is larger than the reviewed size.
core-system-the-cached-lfs-object-failed-verification = The cached LFS object failed verification. The working pointer was kept.
core-system-the-working-pointer-changed-while-reading = The working pointer changed while reading the cached object.

## manage.rs

core-system-repository-scan-canceled = Repository scan canceled.
core-system-could-not-scan-this-folder = Could not scan this folder: { $error }
core-system-branch-is-required = { $branch } branch is required
# $kind is the Gitflow branch type: feature, release or hotfix.
core-system-gitflow-name-is-required =
    { $kind ->
        [feature] Feature name is required
        [release] Release name is required
       *[hotfix] Hotfix name is required
    }
core-system-unknown-gitflow-branch-type = unknown Gitflow branch type
# $kind is the Gitflow branch type: feature, release or hotfix.
core-system-gitflow-branch-required-to-start =
    { $kind ->
        [feature] The { $branch } branch is required to start a feature
        [release] The { $branch } branch is required to start a release
       *[hotfix] The { $branch } branch is required to start a hotfix
    }
core-system-unknown-gitflow-branch-type-2 = Unknown Gitflow branch type.
core-system-the-tag-is-invalid = The tag { $tag } is invalid.
core-system-tag-exists-and-does-not-point = Tag { $tag } exists and does not point to a commit.
# $kind is the Gitflow branch type: feature, release or hotfix.
core-system-gitflow-branch-required-to-finish-this =
    { $kind ->
        [feature] The branch { $branch } is required to finish this feature.
        [release] The branch { $branch } is required to finish this release.
       *[hotfix] The branch { $branch } is required to finish this hotfix.
    }
core-system-the-target-branch-is-checked-out = The target branch { $branch } is checked out in { $path }.
core-system-tag-already-exists-and-does-not = Tag { $tag } already exists and does not match this unfinished operation.
# $kind is the Gitflow branch type: feature, release or hotfix.
core-system-gitflow-nothing-to-finish =
    { $kind ->
        [feature] No feature to finish
        [release] No release to finish
       *[hotfix] No hotfix to finish
    }
core-system-branch-is-required-to-finish-feature = { $branch } branch is required to finish feature
# $kind is the Gitflow branch type: feature, release or hotfix.
core-system-gitflow-branch-required-to-finish =
    { $kind ->
        [feature] The { $branch } branch is required to finish the feature
        [release] The { $branch } branch is required to finish the release
       *[hotfix] The { $branch } branch is required to finish the hotfix
    }
core-system-a-default-branch-could-not-be = A default branch could not be determined. Branch cleanup needs a default branch to compare against.
core-system-git-returned-an-incomplete-branch-record = Git returned an incomplete branch record.
core-system-could-not-inspect-gitmodules = Could not inspect .gitmodules: { $error }
core-system-gitmodules-must-be-a-regular-file = .gitmodules must be a regular file.
core-system-could-not-read-gitmodules = Could not read .gitmodules: { $error }
core-system-gitmodules-exceeds-the-1-mib-review = .gitmodules exceeds the 1 MiB review limit.
core-system-the-path-is-no-longer-listed = The path is no longer listed in .gitmodules.
core-system-more-than-one-submodule-uses-this = More than one submodule uses this path in .gitmodules.
core-system-enter-a-remote-url-or-path = Enter a remote URL or path without control characters.
core-system-could-not-resolve-repository-folder = Could not resolve repository folder: { $error }
core-system-resolve-the-linked-submodule-folder-before = Resolve the linked submodule folder before updating its URL.
core-system-gitmodules-changed-since-this-review-open = .gitmodules changed since this review. Open the submodule details again.
# "git lfs install" is a command; keep it as is.
core-system-this-revision-uses-git-lfs = This revision uses Git LFS. Install Git LFS, run git lfs install, then retry checkout.
core-system-lfs-rule-unavailable = GitCraft cannot identify a single .gitattributes rule for { $pattern }. Refresh the patterns or edit the source file directly.
core-system-lfs-rule-still-present = Git LFS still lists { $pattern }. Check its source .gitattributes file.
core-system-git-lfs-version-check-timed-out = Git LFS version check timed out.
core-system-could-not-check-the-target-tree = Could not check the target tree for Git LFS attributes.
core-system-could-not-read-the-target-trees = Could not read the target tree's Git LFS attributes.
core-system-git-lfs-configuration-check-timed-out = Git LFS configuration check timed out.
core-system-git-lfs-did-not-report-its = Git LFS did not report its cache location.
core-system-cache-cleanup-is-unavailable-for-a = Cache cleanup is unavailable for a custom or shared Git LFS storage directory.
core-system-git-lfs-returned-an-unrecognized-cache = Git LFS returned an unrecognized cache candidate. Update Git LFS and try again.
core-system-a-git-lfs-cache-object-points = A Git LFS cache object points outside its expected location.
core-system-git-lfs-returned-incomplete-cache-details = Git LFS returned incomplete cache details. Update Git LFS and try again.
core-system-git-returned-incomplete-lockable-attributes = Git returned incomplete lockable attributes.
core-system-the-git-lfs-lock-server-did = The Git LFS lock server did not respond.
core-system-the-git-lfs-server-did-not = The Git LFS server did not return verified lock ownership.
core-system-missing-git-lfs-lock-id = Missing Git LFS lock ID.
core-system-missing-git-lfs-lock-path = Missing Git LFS lock path.
core-system-ignore-overridden = Added { $pattern } to .gitignore, but Git still reports the path as visible. Check for exceptions in nested .gitignore files.
core-system-an-ignore-rule-must-be-a = An ignore rule must be a single text line.
core-system-could-not-read-gitignore-its-contents = Could not read .gitignore; its contents were kept: { $error }
core-system-this-gitignore-contains-binary-or-unsupported = This .gitignore contains binary or unsupported encoded data. Its contents were kept.
core-system-choose-an-empty-folder-for-a = Choose an empty folder for a new repository. Existing files were not changed.
core-system-repository-created-but-git-lfs-setup = Repository created, but Git LFS setup did not finish: { $message }. Check Git LFS installation and the existing pre-push hook, then retry Initialize LFS in repository preferences.

## prefs.rs

# Shown after the code ENCODING_UNREPRESENTABLE, which stays in English.
core-system-text-cannot-be-saved-as = This text cannot be saved as { $encoding }. Save as UTF-8 to preserve all characters.
core-system-set-your-name-and-email-profiles = Set your name and email (Profiles or Accounts) first.
core-system-a-gpg-passphrase-cannot-contain-line = A GPG passphrase cannot contain line breaks.
core-system-the-key-was-created-but-could = The key was created but could not be found afterwards.
core-system-no-public-key-found-for = No public key found for { $key }
core-system-the-backup-files-or-git-operation = The backup files or Git operation changed. Review the candidates again before deleting them.

## process_tree.rs

core-system-gitcraft-is-closing = GitCraft is closing.

## read_jobs.rs

core-system-request-cancelled = Request cancelled
core-system-the-request-timed-out = The request timed out.
core-system-read-cancelled-or-timed-out = Read cancelled or timed out
core-system-git-command-timed-out-review-the = Git command timed out. Review the repository state before retrying.
core-system-git-read-cancelled-or-timed-out = Git read cancelled or timed out
core-system-git-output-exceeded-the-read-budget = Git output exceeded the read budget

## rewrite.rs

core-system-these-commits-include-a-merge-interactive = These commits include a merge. Interactive rebase over merge commits isn't supported.
core-system-could-not-locate-the-repositorys-git = Could not locate the repository's Git directory.
core-system-finish-or-abort-the-current-replay = Finish or abort the current replay before starting another plan.
core-system-each-replay-step-must-identify-a = Each replay step must identify a commit by its full hash.
core-system-a-replay-command-must-be-one = A replay command must be one nonempty line of at most 8192 bytes.
core-system-the-replay-plan-contains-a-merge = The replay plan contains a merge commit. Cherry-pick it individually to choose a parent.

## sample.rs

core-system-could-not-prepare-a-merge-conflict = Could not prepare a merge conflict. { $error }

## session.rs

core-system-the-folder-doesnt-exist = The folder { $path } doesn't exist
core-system-is-not-a-git-repository = { $path } is not a Git repository
core-system-the-selected-commit-is-no-longer = The selected commit is no longer available.
core-system-the-selected-commit-is-invalid = The selected commit is invalid.
core-system-this-repositorys-remote-isnt-on-a = This repository's remote isn't on a connected service ({ core-hosting-settings }).
core-system-enter-a-folder-name-without-parent = Enter a folder name, without parent directories.
core-system-no-available-clone-folder-name-was = No available clone folder name was found. Choose a different name or parent folder.
core-system-enter-a-repository-url-or-path = Enter a repository URL or path, without command options.
core-system-use-a-single-valid-folder-name = Use a single valid folder name inside the selected parent folder.
core-system-folder-already-exists-try = Folder { $name } already exists. Try { $available }.
core-system-lfs-required-history-downloaded = { core-system-this-revision-uses-git-lfs } The Git history was downloaded to { $folder }.
core-system-the-repository-was-cloned-but-its = The repository was cloned, but its submodules could not be initialized: { $message }
core-system-the-repository-was-cloned-but-the = The repository was cloned, but the sparse checkout could not be set: { $message }

## settings_file.rs

core-system-settings-path-has-no-parent = Settings path has no parent
core-system-invalid-preferences-were-preserved-in = Invalid preferences were preserved in { $saved }.
core-system-could-not-read-the-existing-preferences = Could not read { $path }: { $error }. The existing preferences were kept.
core-system-restored-preferences-from-the-last-readable = Restored preferences from the last readable backup.
core-system-no-readable-backup-was-available = { $warning } No readable backup was available.
core-system-preferences-must-be-a-json-object = Preferences must be a JSON object.
core-system-preferences-on-disk-are-invalid-restart = Preferences on disk are invalid. Restart to recover them before saving.
core-system-could-not-lock-the-preferences = Could not lock the preferences: { $error }

## shell.rs

core-system-failed-to-open-path = Failed to open path
core-system-failed-to-open = Failed to open: { $error }

## stash_log.rs

core-system-the-stash-message-contains-an-invalid = The stash message contains an invalid character.
core-system-git-could-not-resolve-the-stash = Git could not resolve the stash path.
core-system-this-repository-does-not-have-a = This repository does not have a file-backed stash log that GitCraft can edit safely.
core-system-could-not-lock-the-stash-list = Could not lock the stash list: { $error }
core-system-that-stash-no-longer-exists = That stash no longer exists.
core-system-the-selected-stash-moved-refresh-and = The selected stash moved. Refresh and try again.
core-system-the-stash-log-is-incomplete = The stash log is incomplete.
core-system-the-stash-log-entry-has-no = The stash log entry has no message field.
core-system-the-stash-order-changed-refresh-and = The stash order changed. Refresh and try again.

## terminal.rs

core-system-the-repository-window-has-closed = The repository window has closed.
core-system-paste-at-most-256-kb-at = Paste at most 256 KB at a time into the terminal.
core-system-that-terminal-has-closed = That terminal has closed
core-system-terminal-input-is-busy-or-closed = Terminal input is busy or closed. Wait before sending more input.

## updates.rs

core-system-the-update-feed-names-an-invalid = The update feed names an invalid version.
core-system-the-newest-release-has-no-update = The newest release has no update for this platform.
core-system-the-update-feed-has-an-invalid = The update feed has an invalid download address.
core-system-the-update-feed-has-an-insecure = The update feed has an insecure download address.
core-system-the-update-signature-is-malformed = The update signature is malformed.
core-system-the-update-public-key-is-invalid = The update public key is invalid.
core-system-the-updates-signature-doesnt-match-it = The update's signature doesn't match. It was not installed.
core-system-the-update-is-signed-for-version = The update is signed for version { $signed }, not { $version }.
core-system-this-copy-was-installed-from-a = This copy was installed from a package. Install the newer DEB or RPM package from GitHub Releases.
core-system-updates-arent-available-on-this-platform = Updates aren't available on this platform.
core-system-the-update-feed-answered = The update feed answered { $status }.
core-system-the-update-feed-is-too-large = The update feed is too large.
core-system-the-update-feed-is-not-valid = The update feed is not valid.
core-system-could-not-save-the-update = Could not save the update: { $error }
core-system-the-download-answered = The download answered { $status }.
core-system-the-update-is-too-large = The update is too large.
core-system-could-not-find-gitcraft = Could not find GitCraft: { $error }
core-system-could-not-identify-this-gitcraft-process = Could not identify this GitCraft process: { $error }
core-system-could-not-schedule-the-installer = Could not schedule the installer: { $error }
core-system-this-copy-is-not-an-appimage = This copy is not an AppImage.
core-system-could-not-find-gitcrafts-application-bundle = Could not find GitCraft's application bundle.
core-system-could-not-locate-windows-powershell = Could not locate Windows PowerShell.
core-system-could-not-find-the-installed-gitcraft = Could not find the installed GitCraft.
core-system-could-not-start-gitcraft-again = Could not start GitCraft again: { $error }
core-system-the-update-is-not-an-appimage = The update is not an AppImage.
core-system-the-appimage-has-no-folder = The AppImage has no folder.
core-system-could-not-write-the-update-next = Could not write the update next to the AppImage: { $error }
core-system-could-not-replace-the-appimage = Could not replace the AppImage: { $error }
core-system-could-not-find-a-package-manager = Could not find a package manager to install the update.
core-system-could-not-find-pkexec = Could not find pkexec, which asks for administrator permission. Install the update with your package manager.
core-system-could-not-ask-for-administrator-permission = Could not ask for administrator permission: { $error }
core-system-the-package-installer-failed = The package installer failed: { $error }
core-system-the-package-installer-exited-with = The package installer exited with code { $code }.
core-system-the-application-has-no-folder = The application has no folder.
core-system-could-not-unpack-the-update-next = Could not unpack the update next to GitCraft: { $error }
core-system-could-not-unpack-the-update = Could not unpack the update: { $error }
core-system-the-update-holds-no-application = The update holds no application.
core-system-could-not-move-the-current-gitcraft = Could not move the current GitCraft aside: { $error }
core-system-could-not-install-the-update = Could not install the update: { $error }

## watch_plan.rs

core-system-cannot-watch = Cannot watch { $directory }: { $error }

## workspace.rs

core-system-workspace = Workspace
core-system-could-not-write-the-workspace = Could not write the workspace: { $error }
core-system-the-workspace-file-is-larger-than = The workspace file is larger than 1 MiB.
core-system-could-not-read-the-workspace = Could not read the workspace: { $error }
core-system-this-is-not-a-gitcraft-workspace = This is not a GitCraft workspace file.
core-system-imported-workspace = Imported workspace

## workspace_import.rs

core-system-the-workspace-file-is-larger-than-2 = The workspace file is larger than 8 MiB.
core-system-could-not-read-the-workspace-folders = Could not read the workspace folders: { $error }
core-system-folder-path-is-missing = Folder path is missing
core-system-a-block-comment-in-the-workspace = A block comment in the workspace is incomplete.

## worktrees.rs

core-system-this-linked-worktree-is-no-longer = This linked worktree is no longer registered.
core-system-choose-a-worktree-folder-and-enter = Choose a worktree folder and enter a valid branch name.
core-system-the-folder-already-has-a-worktree = The folder { $path } already has a worktree.
core-system-is-already-checked-out-at = { $branch } is already checked out at { $path }.
core-system-the-folder-already-contains-files-choose = The folder { $path } already contains files. Choose an empty or new folder.
core-system-could-not-use = Could not use { $path }. { $error }
core-system-enter-a-valid-name-for-the = Enter a valid name for the new branch.
core-system-the-branch-already-exists-choose-the = The branch { $branch } already exists. Choose the existing branch or enter a new name.
core-system-the-worktree-is-locked-disconnected-or = The worktree is locked, disconnected, or has moved. Refresh and review it again.
core-system-could-not-remove-the-stale-worktree = Could not remove the stale worktree registration. { $error }
core-system-the-worktree-registry-is-outside-the = The worktree registry is outside the repository.
core-system-the-worktree-is-locked-or-its = The worktree is locked or its Git link has changed.
core-system-the-worktree-registration-is-ambiguous-or = The worktree registration is ambiguous or redirected.
core-system-gits-registration-for-this-folder-could = Git's registration for this folder could not be found.
core-system-the-worktree-was-reconnected-or-locked = The worktree was reconnected or locked. Refresh and try again.

## paths.rs

core-system-runtime-directory-not-private = The runtime directory { $path } must be owned by the current user and have permissions 0700.

## storage.rs

core-system-storage-directory-changed = The storage directory { $path } changed. Restart GitCraft before saving to it.
core-system-storage-entry-not-file = The storage entry { $path } is not a regular file.
core-system-storage-entry-not-owned = The storage entry { $path } must belong to the current user and must not be writable by other users.
core-system-storage-record-invalid = The storage metadata at { $path } is invalid or incompatible. Recover it before continuing.
core-system-storage-lock-not-owned = The storage lock { $path } must belong to the current user.
core-system-storage-directory-not-owned = The storage directory { $path } must belong to the current user.
core-system-migration-conflict = The migration recorded at { $path } conflicts with this profile. Restore its original locations or recover the incomplete profile manually.
core-system-migration-no-readable-preferences = The selected legacy profile has no readable preferences or backup. Recover its settings before starting GitCraft.
core-system-sample-path-not-utf8 = The data folder { $path } has characters GitCraft cannot pass to Git, so the sample project cannot be created there.

core-system-formatter-executable = Select an executable formatter using its absolute path.
core-system-formatter-input-limit = The external formatter accepts files up to 1 MiB.
core-system-formatter-failed = The external formatter failed. { $error }
core-system-formatter-invalid = The formatter returned empty or invalid UTF-8 text.
core-system-formatter-output-limit = The formatter exceeded the output limit.
core-system-duplicate-job = This Git operation is already running.

core-system-gitflow-prefix-required = Enter a prefix for each Gitflow branch type so GitCraft can list the branches and offer Finish.
core-system-gitflow-config-restore-failed = Gitflow settings could not be saved or fully restored. Check the repository configuration. { $detail }
core-system-gitflow-source-in-use = { $branch } is checked out in { $path }. Clear Delete branch or switch branches in that worktree before finishing.
core-system-unknown-license-template = Choose a valid license template.
