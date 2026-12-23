//! Repository fixtures for history, file safety and conflict regressions.

use crate::{actions::{Action, Engine}, git};
use std::path::Path;

mod branch_deletion;
mod push_destinations;
mod tag_messages;
mod gitflow_guards;
mod submodule_paths;
mod sparse_paths;

#[test]
fn auto_fetch_shows_remote_main_while_another_branch_is_checked_out() {
    let author = fixture("gitcraft-remote-author-");
    let remote = tempfile::tempdir().unwrap();
    let workspace = tempfile::tempdir().unwrap();
    let local = workspace.path().join("clone");
    let checked = |dir: &Path, args: &[&str]| {
        let result = git::run(dir, args);
        assert!(result.ok, "{}", result.message());
    };
    checked(remote.path(), &["init", "--bare", "-qb", "main"]);
    checked(author.path(), &["remote", "add", "origin", remote.path().to_str().unwrap()]);
    checked(author.path(), &["push", "-q", "origin", "main"]);
    checked(workspace.path(), &["clone", "-q", remote.path().to_str().unwrap(), "clone"]);
    checked(&local, &["checkout", "-qb", "skylar"]);
    let original = head(&local);
    let engine = Engine::default();
    assert!(!engine.auto_fetch(&local, false).refs_changed, "an unchanged fetch needs no graph read");

    checked(author.path(), &["commit", "-qm", "Remote main update", "--allow-empty"]);
    checked(author.path(), &["push", "-q", "origin", "main"]);
    let updated = head(author.path());
    let fetched = engine.auto_fetch(&local, false);
    assert!(fetched.refs_changed && fetched.error.is_none());
    let data = git::load_view_checked(&local, 100, &git::RefView::default()).unwrap();
    assert_eq!(data.head_branch.as_deref(), Some("skylar"));
    assert_eq!(data.head_sha, original);
    assert!(data.commits.iter().any(|commit| commit.sha == updated));
    assert!(data.refs.iter().any(|r| r.full == "refs/remotes/origin/main" && r.sha == updated));
    assert!(data.refs.iter().any(|r| r.full == "refs/heads/main" && r.sha == original));
    assert!(!engine.auto_fetch(&local, false).refs_changed);

    let path = local.to_string_lossy();
    let fetched = engine.perform(&path, Action::FetchRemote { remote: "origin".into() });
    assert!(fetched.ok && fetched.message.contains("already up to date"), "{}", fetched.message);
    checked(author.path(), &["commit", "-qm", "Next upstream update", "--allow-empty"]);
    checked(author.path(), &["push", "-q", "origin", "main"]);
    let fetched = engine.perform(&path, Action::FetchRemote { remote: "origin".into() });
    assert!(fetched.ok && fetched.message.contains("1 branch updated"), "{}", fetched.message);
    let pulled = engine.perform(&path, Action::PullBranch { branch: "main".into() });
    assert!(pulled.ok, "{}", pulled.message);
    assert_eq!(git::run(&local, &["rev-parse", "refs/heads/main"]).stdout.trim(), head(author.path()));
    assert_eq!(git::run(&local, &["branch", "--show-current"]).stdout.trim(), "skylar");
    assert_eq!(head(&local), original);

    let missing_remote = workspace.path().join("missing.git");
    checked(&local, &["remote", "add", "broken", missing_remote.to_str().unwrap()]);
    checked(author.path(), &["commit", "-qm", "Another remote update", "--allow-empty"]);
    checked(author.path(), &["push", "-q", "origin", "main"]);
    let fetched = engine.auto_fetch(&local, false);
    assert!(fetched.refs_changed && fetched.error.is_some(), "a failed remote must not hide updates from the other remote");
    let data = git::load_view_checked(&local, 100, &git::RefView::default()).unwrap();
    assert!(data.commits.iter().any(|commit| commit.sha == head(author.path())));
    assert_eq!(data.head_branch.as_deref(), Some("skylar"));
    assert_eq!(data.head_sha, original);
}

#[test]
fn feature_bisect_reports_first_bad_and_restores_branch() {
    let fixture = fixture("gitcraft-bisect-");
    let dir = fixture.path();
    let good = head(dir);
    for label in ["first bad", "second bad", "latest bad"] {
        assert!(git::run(dir, &["commit", "-qm", label, "--allow-empty"]).ok);
    }
    let bad = head(dir);
    let repo = dir.to_string_lossy();
    let engine = Engine::default();
    let start = engine.perform(&repo, Action::Bisect { mode: "start".into(), commit: Some(bad.clone()), good: Some(good) });
    assert!(start.ok, "{}", start.message);
    for _ in 0..4 {
        if git::bisect_progress(&dir.join(".git")).unwrap().first_bad.is_some() { break; }
        let result = engine.perform(&repo, Action::Bisect { mode: "bad".into(), commit: Some(head(dir)), good: None });
        assert!(result.ok, "{}", result.message);
    }
    let first = git::bisect_progress(&dir.join(".git")).unwrap().first_bad.unwrap_or_else(|| {
        let log = git::run(dir, &["bisect", "log"]);
        panic!("GitCraft did not recognize the completed bisect:\n{}", log.stdout);
    });
    assert_eq!(git::run(dir, &["log", "-1", "--format=%s", &first]).stdout.trim(), "first bad");
    assert!(engine.perform(&repo, Action::Bisect { mode: "reset".into(), commit: None, good: None }).ok);
    assert_eq!(head(dir), bad);
    assert!(git::bisect_progress(&dir.join(".git")).is_none());
}

#[test]
fn feature_cleanup_finds_squash_and_gone_upstream() {
    let fixture = fixture("gitcraft-cleanup-squash-");
    let dir = fixture.path();
    let g = |args: &[&str]| { let output = git::run(dir, args); assert!(output.ok, "{}", output.message()); };
    g(&["checkout", "-qb", "topic"]);
    for (file, body) in [("first.txt", "first\n"), ("second.txt", "second\n")] {
        std::fs::write(dir.join(file), body).unwrap();
        g(&["add", file]);
        g(&["commit", "-qm", file]);
    }
    g(&["checkout", "-q", "main"]);
    g(&["merge", "--squash", "topic"]); g(&["commit", "-qm", "combined"]);
    g(&["remote", "add", "origin", "https://example.invalid/fixture.git"]);
    g(&["config", "branch.topic.remote", "origin"]);
    g(&["config", "branch.topic.merge", "refs/heads/topic"]);
    let rows = crate::manage::review_cleanup(dir, true);
    let topic = rows.iter().find(|branch| branch.name == "topic").unwrap();
    assert!(!topic.merged);
    assert!(topic.patch_equivalent && topic.upstream_gone, "{topic:?}");
}

#[test]
fn feature_lfs_preflight_reads_target_tree_without_switching() {
    let fixture = fixture("gitcraft-lfs-checkout-preflight-");
    let dir = fixture.path();
    let original = head(dir);
    let g = |args: &[&str]| { let output = git::run(dir, args); assert!(output.ok, "{}", output.message()); };
    g(&["checkout", "-qb", "large-files"]);
    std::fs::create_dir(dir.join("nested")).unwrap();
    std::fs::write(dir.join("nested/file.large"), "version https://git-lfs.github.com/spec/v1\noid sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nsize 1\n").unwrap();
    g(&["add", "nested/file.large"]);
    std::fs::write(dir.join("nested/.gitattributes"), "*.large filter=lfs\n").unwrap();
    g(&["add", "nested/.gitattributes"]);
    g(&["commit", "-qm", "LFS attributes"]);
    g(&["checkout", "-q", "main"]);
    assert!(!crate::manage::tree_uses_lfs(dir, "HEAD").unwrap());
    assert!(crate::manage::tree_uses_lfs(dir, "large-files").unwrap());
    assert_eq!(head(dir), original);
    assert!(!dir.join("nested/file.large").exists());
    assert!(git::status(dir).staged.is_empty());
}

#[test]
fn feature_undo_and_redo_survive_engine_restart() {
    let fixture = fixture("gitcraft-undo-reopen-");
    let dir = fixture.path();
    let repo = dir.to_string_lossy();
    assert!(git::run(dir, &["checkout", "-qb", "topic"]).ok);
    assert!(git::run(dir, &["commit", "-qm", "topic", "--allow-empty"]).ok);
    let topic = head(dir);
    assert!(git::run(dir, &["checkout", "-q", "main"]).ok);
    assert!(Engine::default().perform(&repo, Action::DeleteBranch { name: "topic".into() }).ok);
    let pins = git::run(dir, &["for-each-ref", "--format=%(objectname)", "refs/gitcraft/undo/"]);
    assert!(pins.stdout.lines().any(|sha| sha == topic));
    let undo = Engine::default().perform(&repo, Action::Undo);
    assert!(undo.ok, "{}", undo.message);
    assert_eq!(git::run(dir, &["rev-parse", "refs/heads/topic"]).stdout.trim(), topic);
    let redo = Engine::default().perform(&repo, Action::Redo);
    assert!(redo.ok, "{}", redo.message);
    assert!(!git::run(dir, &["show-ref", "--verify", "refs/heads/topic"]).ok);
}

#[test]
fn feature_stash_modes_keep_the_live_index_and_unselected_work() {
    let fixture = fixture("gitcraft-selective-stash-");
    let dir = fixture.path();
    let repo = dir.to_string_lossy();
    let engine = Engine::default();
    std::fs::write(dir.join("file.txt"), "base\ntracked edit\n").unwrap();
    std::fs::write(dir.join("staged.txt"), "staged\n").unwrap();
    assert!(git::run(dir, &["add", "--", "staged.txt"]).ok);
    std::fs::write(dir.join("untracked.txt"), "untracked\n").unwrap();
    let before = git::run(dir, &["write-tree"]).stdout;
    let result = engine.perform(&repo, Action::StashUntracked { message: "Untracked".into() });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(dir, &["write-tree"]).stdout, before);
    assert!(!dir.join("untracked.txt").exists());
    assert!(git::run(dir, &["show", "stash@{0}^3:untracked.txt"]).ok);
    assert!(!git::run(dir, &["show", "stash@{0}:staged.txt"]).ok);
    assert_eq!(std::fs::read_to_string(dir.join("file.txt")).unwrap(), "base\ntracked edit\n");

    let expected = git::file_diff_opts(dir, &git::DiffSource::Unstaged, "file.txt", false, None, false);
    let result = engine.perform(&repo, Action::StashHunk { options: Default::default(), file: "file.txt".into(), hunk: 0, lines: None, expected });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(dir, &["write-tree"]).stdout, before);
    assert_eq!(std::fs::read_to_string(dir.join("file.txt")).unwrap(), "base\n");
    assert_eq!(git::run(dir, &["show", "stash@{0}:file.txt"]).stdout, "base\ntracked edit\n");
    assert!(git::run(dir, &["stash", "apply", "--index", "stash@{0}"]).ok);
    assert_eq!(git::run(dir, &["write-tree"]).stdout, before);

    let result = engine.perform(&repo, Action::StashKeepIndex { message: "Keep staged".into() });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(dir, &["write-tree"]).stdout, before);
    assert_eq!(std::fs::read_to_string(dir.join("file.txt")).unwrap(), "base\n");
}

/// The hunk view's line actions (its buttons and its right-click menu) change only the lines
/// they name: not the rest of the hunk, not the file's other hunks and not other files, staged
/// or not.
#[test]
fn single_line_patches_leave_other_lines_hunks_and_files_alone() {
    use crate::files::PatchOp;
    let fixture = fixture("gitcraft-single-line-patches-");
    let dir = fixture.path();
    let repo = dir.to_string_lossy();
    let engine = Engine::default();
    let numbered = |lines: &[&str]| lines.iter().map(|line| format!("{line}\n")).collect::<String>();
    let base: Vec<String> = (1..=20).map(|n| format!("l{n}")).collect();
    let base: Vec<&str> = base.iter().map(String::as_str).collect();
    std::fs::write(dir.join("f.txt"), numbered(&base)).unwrap();
    std::fs::write(dir.join("other.txt"), "other\n").unwrap();
    std::fs::write(dir.join("staged.txt"), "staged\n").unwrap();
    assert!(git::run(dir, &["add", "."]).ok);
    assert!(git::run(dir, &["commit", "-qm", "lines"]).ok);
    // Two hunks in f.txt: l2 -> L2 with x added after it, and l19 -> L19.
    let mut work = base.clone();
    work[1] = "L2";
    work.insert(2, "x");
    work[19] = "L19";
    std::fs::write(dir.join("f.txt"), numbered(&work)).unwrap();
    std::fs::write(dir.join("other.txt"), "other edit\n").unwrap();
    std::fs::write(dir.join("staged.txt"), "staged edit\n").unwrap();
    assert!(git::run(dir, &["add", "staged.txt"]).ok);
    let read = |file: &str| std::fs::read_to_string(dir.join(file)).unwrap();
    let index = |file: &str| git::run(dir, &["show", &format!(":{file}")]).stdout;
    let diff = |source: &git::DiffSource| git::file_diff_opts(dir, source, "f.txt", false, None, false);
    // The hunk lines the actions below name.
    let body = |lines: &[git::DiffLine], hunk: usize| -> Vec<String> {
        let mut hunks = lines.split(|line| line.kind == git::DiffLineKind::Hunk).skip(1);
        hunks.nth(hunk).unwrap().iter().map(|line| line.text.clone()).collect()
    };
    let unstaged = diff(&git::DiffSource::Unstaged);
    assert_eq!(body(&unstaged, 0)[..4], ["l1", "l2", "L2", "x"]);
    assert_eq!(body(&unstaged, 1)[3..5], ["l19", "L19"]);
    let untouched = |work_f: &str, index_f: &str| {
        assert_eq!(read("f.txt"), work_f);
        assert_eq!(index("f.txt"), index_f);
        assert_eq!(read("other.txt"), "other edit\n");
        assert_eq!(index("other.txt"), "other\n");
        assert_eq!(read("staged.txt"), "staged edit\n");
        assert_eq!(index("staged.txt"), "staged edit\n");
    };

    // Stage only the added "x".
    let result = engine.perform(&repo, Action::Patch { options: Default::default(), file: "f.txt".into(), untracked: false, op: PatchOp::Stage, hunk: 0, lines: Some(vec![3]), expected: unstaged });
    assert!(result.ok, "{}", result.message);
    let mut staged_x = base.clone();
    staged_x.insert(2, "x");
    untouched(&numbered(&work), &numbered(&staged_x));

    // Unstage it again: the index is as before.
    let staged = diff(&git::DiffSource::Staged);
    assert_eq!(body(&staged, 0)[2], "x");
    let result = engine.perform(&repo, Action::Patch { options: Default::default(), file: "f.txt".into(), untracked: false, op: PatchOp::Unstage, hunk: 0, lines: Some(vec![2]), expected: staged });
    assert!(result.ok, "{}", result.message);
    untouched(&numbered(&work), &numbered(&base));

    // Discard the second hunk's change only.
    let result = engine.perform(&repo, Action::Patch { options: Default::default(), file: "f.txt".into(), untracked: false, op: PatchOp::Discard, hunk: 1, lines: Some(vec![3, 4]), expected: diff(&git::DiffSource::Unstaged) });
    assert!(result.ok, "{}", result.message);
    let mut discarded = work.clone();
    discarded[19] = "l19";
    untouched(&numbered(&discarded), &numbered(&base));

    // Stash only "x": the worktree keeps L2, the stash holds x, the index is unchanged.
    let result = engine.perform(&repo, Action::StashHunk { options: Default::default(), file: "f.txt".into(), hunk: 0, lines: Some(vec![3]), expected: diff(&git::DiffSource::Unstaged) });
    assert!(result.ok, "{}", result.message);
    let mut stashed = discarded.clone();
    stashed.remove(2);
    untouched(&numbered(&stashed), &numbered(&base));
    assert!(git::run(dir, &["show", "stash@{0}:f.txt"]).stdout.contains("\nx\n"));
}

/// The diff options change what a file's diff shows, and parts of a diff made with them apply to
/// exactly the lines shown. A diff that leaves whitespace changes out can't be applied in parts.
#[test]
fn diff_options_shape_the_diff_and_its_patches() {
    use crate::files::PatchOp;
    use git::{DiffAlgorithm, DiffLineKind, DiffOptions, DiffSource, Whitespace};
    let fixture = fixture("gitcraft-diff-options-");
    let dir = fixture.path();
    let repo = dir.to_string_lossy();
    let engine = Engine::default();
    let base: String = (1..=14).map(|n| format!("line {n}\n")).collect();
    std::fs::write(dir.join("f.txt"), &base).unwrap();
    assert!(git::run(dir, &["add", "f.txt"]).ok);
    assert!(git::run(dir, &["commit", "-qm", "lines"]).ok);
    // Line 3 indented, line 7 with a trailing space, line 11 really changed.
    let work = base.replace("line 3\n", "    line 3\n").replace("line 7\n", "line 7 \n").replace("line 11\n", "line ten\n");
    std::fs::write(dir.join("f.txt"), &work).unwrap();
    let diff = |options: &DiffOptions| git::file_diff_with(dir, &DiffSource::Unstaged, "f.txt", false, None, options);
    let changed = |options: &DiffOptions| diff(options).iter().filter(|line| line.kind == DiffLineKind::Added).map(|line| line.text.clone()).collect::<Vec<_>>();
    let exact = DiffOptions::default();
    assert_eq!(changed(&exact), ["    line 3", "line 7 ", "line ten"]);
    assert_eq!(changed(&DiffOptions { whitespace: Whitespace::LineEnd, ..exact }), ["    line 3", "line ten"]);
    assert_eq!(changed(&DiffOptions { whitespace: Whitespace::Amount, ..exact }), ["    line 3", "line ten"], "-b keeps added indentation, as Git does");
    assert_eq!(changed(&DiffOptions { whitespace: Whitespace::All, ..exact }), ["line ten"]);
    for algorithm in [DiffAlgorithm::Myers, DiffAlgorithm::Minimal, DiffAlgorithm::Patience, DiffAlgorithm::Histogram] {
        assert_eq!(changed(&DiffOptions { algorithm, ..exact }), changed(&exact), "{algorithm:?}");
    }
    // One line of context: three hunks of three body lines and the change; ten lines: one hunk.
    let hunks = |options: &DiffOptions| diff(options).iter().filter(|line| line.kind == DiffLineKind::Hunk).count();
    let context = |lines: u32| DiffOptions { context: lines, ..exact };
    assert_eq!(hunks(&context(1)), 3);
    assert_eq!(hunks(&context(10)), 1);
    assert_eq!(diff(&context(0)), diff(&context(1)), "a patch of picked lines needs a line of context");
    assert_eq!(diff(&context(1000)), diff(&context(DiffOptions::MAX_CONTEXT)));

    // Stage the second of three hunks made with one line of context: only line 7 changes.
    let one = context(1);
    let result = engine.perform(&repo, Action::Patch { file: "f.txt".into(), untracked: false, op: PatchOp::Stage, hunk: 1, lines: None, expected: diff(&one), options: one });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(dir, &["show", ":f.txt"]).stdout, base.replace("line 7\n", "line 7 \n"));
    // The same hunk number of a diff made otherwise is refused, not applied to other lines.
    let result = engine.perform(&repo, Action::Patch { file: "f.txt".into(), untracked: false, op: PatchOp::Stage, hunk: 1, lines: None, expected: diff(&one), options: exact });
    assert!(!result.ok);
    // A diff that leaves whitespace out is refused for staging, stashing and reverting parts.
    let all = DiffOptions { whitespace: Whitespace::All, ..exact };
    let result = engine.perform(&repo, Action::Patch { file: "f.txt".into(), untracked: false, op: PatchOp::Stage, hunk: 0, lines: None, expected: diff(&all), options: all });
    assert!(!result.ok);
    assert_eq!(result.message, tr!("core-git-show-whitespace-changes-to-change-parts"));
    let result = engine.perform(&repo, Action::StashHunk { file: "f.txt".into(), hunk: 0, lines: None, expected: diff(&all), options: all });
    assert!(!result.ok);
    assert_eq!(git::run(dir, &["show", ":f.txt"]).stdout, base.replace("line 7\n", "line 7 \n"));
    assert_eq!(std::fs::read_to_string(dir.join("f.txt")).unwrap(), work);
}

/// Actions written before the diff options existed still read, with the default options.
#[test]
fn patch_actions_without_options_use_the_default_diff() {
    let action: Action = serde_json::from_value(serde_json::json!({ "type": "patch", "file": "f.txt", "untracked": false, "op": "stage", "hunk": 0, "lines": null, "expected": [] })).unwrap();
    assert!(matches!(action, Action::Patch { options, .. } if options == git::DiffOptions::default()));
}

#[test]
fn feature_rebase_fixup_exec_and_edit() {
    use crate::rewrite::{self, Step, TodoItem};
    let fixture = fixture("gitcraft-rebase-workflow-");
    let dir = fixture.path();
    let repo = dir.to_string_lossy();
    let base = head(dir);
    std::fs::write(dir.join("second.txt"), "second\n").unwrap();
    assert!(git::run(dir, &["add", "second.txt"]).ok);
    assert!(git::run(dir, &["commit", "-qm", "second"]).ok);
    let second = head(dir);
    std::fs::write(dir.join("fixup.txt"), "fixup\n").unwrap();
    assert!(git::run(dir, &["add", "fixup.txt"]).ok);
    let engine = Engine::default();
    let result = engine.perform(&repo, Action::CreateFixup { target: second.clone() });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(dir, &["log", "-1", "--format=%s"]).stdout.trim(), "fixup! second");
    let fixup = head(dir);
    let items = vec![
        TodoItem { action: Step::Pick, sha: second.clone(), message: None },
        TodoItem { action: Step::Fixup, sha: fixup.clone(), message: None },
        TodoItem { action: Step::Exec, sha: fixup, message: Some("test -f fixup.txt".into()) },
    ];
    let result = engine.perform(&repo, Action::InteractiveRebase { expected: rewrite::plan_state(dir, &base).unwrap(), base: base.clone(), items, skip_hooks: false });
    assert!(result.ok && !rewrite::edit_stop(dir), "{}", result.message);
    assert_eq!(git::run(dir, &["log", "-1", "--format=%s"]).stdout.trim(), "second");
    assert_eq!(git::run(dir, &["rev-list", "--count", "HEAD"]).stdout.trim(), "2");

    let items = vec![TodoItem { action: Step::Edit, sha: head(dir), message: None }];
    let result = engine.perform(&repo, Action::InteractiveRebase { expected: rewrite::plan_state(dir, &base).unwrap(), base, items, skip_hooks: false });
    assert!(result.ok && rewrite::edit_stop(dir), "{}", result.message);
    assert!(git::run(dir, &["commit", "--amend", "-qm", "edited"]).ok);
    assert!(engine.perform(&repo, Action::ContinueRebase).ok);
    assert_eq!(git::run(dir, &["log", "-1", "--format=%s"]).stdout.trim(), "edited");
    assert!(!rewrite::edit_stop(dir));
}

#[test]
fn feature_git_lfs_distinguishes_lock_ownership_and_reads_attributes() {
    let locks = crate::manage::parse_lfs_locks(r#"{
        "ours":[{"id":"1","path":"mine.large","owner":{"name":"Fixture"}}],
        "theirs":[{"id":"2","path":"theirs.large","owner":{"name":"Another user"}}]
    }"#).unwrap();
    assert_eq!(locks.len(), 2);
    assert!(locks[0].ours);
    assert!(!locks[1].ours);
    assert!(crate::manage::parse_lfs_locks("{}").is_err());
    let fixture = fixture("gitcraft-lfs-lockable-");
    let dir = fixture.path();
    std::fs::create_dir(dir.join("nested")).unwrap();
    std::fs::write(dir.join("nested/.gitattributes"), "*.large filter=lfs lockable\n*.small filter=lfs -lockable\n").unwrap();
    assert!(crate::manage::lfs_lockable(dir, "nested/ours.large").unwrap());
    assert!(!crate::manage::lfs_lockable(dir, "ours.large").unwrap());
    assert!(!crate::manage::lfs_lockable(dir, "nested/ours.small").unwrap());
}

#[cfg(windows)]
#[test]
fn feature_wsl_paths_preserve_distro_and_linux_filename() {
    use crate::git::wsl_location;
    assert_eq!(wsl_location(Path::new(r"\\wsl$\Ubuntu\home\a b\repo")), Some(("Ubuntu", "/home/a b/repo".to_owned())));
    assert_eq!(wsl_location(Path::new(r"\\?\UNC\wsl.localhost\Debian\home\repo")), Some(("Debian", "/home/repo".to_owned())));
    assert!(wsl_location(Path::new(r"\\work\Ubuntu\repo")).is_none());
}

mod hunk_guards;
mod conflict_choices;
mod patch_roundtrip;
mod decoded_text;
mod ignore_choices;
mod lfs_rules;
mod reference_targets;

fn fixture(label: &str) -> tempfile::TempDir {
    let folder = tempfile::Builder::new().prefix(label).tempdir().unwrap();
    for args in [vec!["init", "-q", "-b", "main"], vec!["config", "core.autocrlf", "false"], vec!["config", "user.name", "Test"], vec!["config", "user.email", "test@example.com"], vec!["config", "commit.gpgsign", "false"]] {
        assert!(git::run(folder.path(), &args).ok);
    }
    std::fs::write(folder.path().join("file.txt"), "base\n").unwrap();
    assert!(git::run(folder.path(), &["add", "file.txt"]).ok);
    assert!(git::run(folder.path(), &["commit", "-qm", "base"]).ok);
    folder
}

#[test]
fn historical_tree_reads_one_directory_at_the_selected_commit() {
    use crate::session::{TreeKind, commit_directory};
    let folder = fixture("gitcraft-commit-tree-");
    let dir = folder.path();
    let base = head(dir);
    std::fs::create_dir_all(dir.join("folder space/deeper")).unwrap();
    std::fs::write(dir.join("folder space/deeper/notes.txt"), "historical\n").unwrap();
    assert!(git::run(dir, &["add", "--", "folder space"]).ok);
    assert!(git::run(dir, &["update-index", "--add", "--cacheinfo", &format!("160000,{base},dependency")]).ok);
    assert!(git::run(dir, &["commit", "-qm", "Add tree"]).ok);
    let historical = head(dir);
    std::fs::write(dir.join("folder space/deeper/notes.txt"), "working tree\n").unwrap();
    let repo = dir.to_str().unwrap();
    let root = commit_directory(repo, &historical, "").unwrap();
    assert_eq!(root.iter().map(|e| (e.name.as_str(), &e.kind)).collect::<Vec<_>>(),
        [("folder space", &TreeKind::Directory), ("dependency", &TreeKind::Submodule), ("file.txt", &TreeKind::File)]);
    assert_eq!(root[1].oid, base);
    assert_eq!(commit_directory(repo, &historical, "folder space").unwrap()[0].name, "deeper");
    assert_eq!(commit_directory(repo, &historical, "folder space/deeper").unwrap()[0].name, "notes.txt");
    assert!(commit_directory(repo, &base, "folder space").is_err());
    assert!(commit_directory(repo, "--help", "").is_err());
    assert_eq!(std::fs::read_to_string(dir.join("folder space/deeper/notes.txt")).unwrap(), "working tree\n");
}

#[test]
fn historical_tree_reads_a_listing_larger_than_eight_mebibytes() {
    use std::fmt::Write;

    let folder = fixture("gitcraft-large-commit-tree-");
    let dir = folder.path();
    let blob = git::run(dir, &["rev-parse", "HEAD:file.txt"]).stdout.trim().to_owned();
    let suffix = "x".repeat(192);
    let count = 36_000;
    let mut listing = String::new();
    for i in 0..count {
        write!(listing, "100644 blob {blob}\t{i:05}-{suffix}\0").unwrap();
    }
    assert!(listing.len() > 8 * 1024 * 1024);
    let tree = crate::read_jobs::run(git::git_command(dir, &["mktree", "-z"]), 1024, Some(listing.into_bytes()));
    assert!(tree.ok, "{}", tree.message());
    let commit = git::run(dir, &["commit-tree", tree.stdout.trim(), "-m", "Wide directory"]);
    assert!(commit.ok, "{}", commit.message());
    let entries = crate::session::commit_directory(dir.to_str().unwrap(), commit.stdout.trim(), "").unwrap();
    assert_eq!(entries.len(), count);
    assert_eq!(entries[count - 1].name, format!("{:05}-{suffix}", count - 1));
}

#[test]
fn normalized_worktree_diff_keeps_raw_bytes_and_stages_selected_lines() {
    let folder = fixture("gitcraft-eol-diff-");
    let dir = folder.path();
    let file = dir.join("file.txt");
    std::fs::write(&file, "first\nold one\nmiddle\nold two\nlast\n").unwrap();
    assert!(git::run(dir, &["commit", "-qam", "LF index"]).ok);
    assert!(git::run(dir, &["config", "core.autocrlf", "true"]).ok);
    let working = "first\r\nnew one\r\nmiddle\r\nnew two\r\nlast\r\n";
    std::fs::write(&file, working).unwrap();
    let versions = crate::files::versions(dir, &git::DiffSource::Unstaged, "file.txt", None, false);
    assert!(versions.normalize_worktree_crlf);
    assert_eq!(versions.new.as_deref(), Some(working));
    let expected = git::file_diff(dir, &git::DiffSource::Unstaged, "file.txt", false, None);
    assert!(crate::files::apply_part_checked(dir, "file.txt", false, crate::files::PatchOp::Stage, 0, Some(&[1, 2]), &expected, &git::DiffOptions::default()).is_ok());
    assert_eq!(git::run(dir, &["show", ":file.txt"]).stdout, "first\nnew one\nmiddle\nold two\nlast\n");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), working);

    std::fs::write(dir.join(".gitattributes"), "file.txt -text\n").unwrap();
    assert!(!crate::files::versions(dir, &git::DiffSource::Unstaged, "file.txt", None, false).normalize_worktree_crlf);
    assert!(git::run(dir, &["config", "core.autocrlf", "false"]).ok);
    std::fs::write(dir.join(".gitattributes"), "file.txt text eol=lf\n").unwrap();
    assert!(crate::files::versions(dir, &git::DiffSource::Unstaged, "file.txt", None, false).normalize_worktree_crlf);
}

#[test]
fn reviewed_discard_refuses_an_unreviewed_path_and_still_supports_undo() {
    let folder = fixture("gitcraft-reviewed-discard-");
    let dir = folder.path();
    let repo = dir.to_str().unwrap();
    let tracked = dir.join("file.txt");
    let untracked = dir.join("new.txt");
    std::fs::write(&tracked, "edited\n").unwrap();
    let reviewed = || Action::DiscardReviewed {
        head: head(dir), branch: "refs/heads/main".into(), status: git::try_status(dir).unwrap(), snapshot: crate::actions::discard_snapshot(dir, None).unwrap(),
    };
    let stale = reviewed();
    std::fs::write(&untracked, "new\n").unwrap();
    let engine = Engine::default();
    let result = engine.perform(repo, stale);
    assert!(!result.ok);
    assert!(result.message.contains("no longer match"));
    assert_eq!(std::fs::read_to_string(&tracked).unwrap(), "edited\n");
    assert_eq!(std::fs::read_to_string(&untracked).unwrap(), "new\n");
    let result = engine.perform(repo, reviewed());
    assert!(result.ok, "{}", result.message);
    assert!(!untracked.exists());
    assert!(engine.perform(repo, Action::Undo).ok);
    assert_eq!(std::fs::read_to_string(&tracked).unwrap(), "edited\n");
    assert_eq!(std::fs::read_to_string(&untracked).unwrap(), "new\n");
}
fn head(path: &Path) -> String { git::run(path, &["rev-parse", "HEAD"]).stdout.trim().to_owned() }

#[test]
fn issue_file_patch_preserves_index_and_working_versions() {
    let fixture = fixture("gitcraft-file-issue-");
    let dir = fixture.path();
    let index = dir.join("file.txt");
    std::fs::write(&index, "staged version\n").unwrap();
    assert!(git::run(dir, &["add", "--", "file.txt"]).ok);
    std::fs::write(&index, "working version\n").unwrap();
    let staged = crate::extras::make_file_patch(dir, "file.txt", true, false).unwrap();
    let working = crate::extras::make_file_patch(dir, "file.txt", false, false).unwrap();
    assert!(String::from_utf8_lossy(&staged).contains("+staged version"));
    assert!(String::from_utf8_lossy(&working).contains("+working version"));
    std::fs::write(dir.join("new.txt"), "untracked content\n").unwrap();
    let added = crate::extras::make_file_patch(dir, "new.txt", false, true).unwrap();
    assert!(String::from_utf8_lossy(&added).contains("+untracked content"));
    let result = Engine::default().perform(&dir.to_string_lossy(), Action::DeleteWorkingFile { file: "file.txt".into() });
    assert!(result.ok, "{}", result.message);
    assert!(!index.exists());
    assert_eq!(git::run(dir, &["show", ":file.txt"]).stdout, "staged version\n");
}

#[test]
fn issue_rename_and_mode_information_survives_git_parsing() {
    let fixture = fixture("gitcraft-rename-issue-");
    let dir = fixture.path();
    assert!(git::run(dir, &["mv", "--", "file.txt", "renamed.txt"]).ok);
    let status = git::try_status(dir).unwrap();
    assert_eq!(status.staged[0].original_path.as_deref(), Some("file.txt"));
    let versions = crate::files::versions(dir, &git::DiffSource::Staged, "renamed.txt", None, false);
    assert_eq!(versions.original_path.as_deref(), Some("file.txt"));
    let lines = git::parse_diff("diff --git a/file.txt b/file.txt\nold mode 100644\nnew mode 100755\n");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "File mode changed from 100644 to 100755");
}

#[cfg(windows)]
#[test]
fn issue_linked_worktree_undo_uses_either_path_separator() {
    let fixture = fixture("gitcraft-undo-issue-");
    let temp = tempfile::tempdir().unwrap();
    let worktree = temp.path().join("worktree");
    let path = worktree.to_string_lossy();
    assert!(git::run(fixture.path(), &["worktree", "add", "-qb", "linked", &path]).ok);
    let engine = Engine::default();
    let forward_slashes = path.replace('\\', "/");
    assert!(engine.perform(&forward_slashes, Action::CreateBranch { name: "undo-me".into(), at: None, checkout: false }).ok);
    assert!(engine.undo_info(&path).undo.is_some());
    assert!(engine.perform(&path, Action::Undo).ok);
    assert!(!git::run(&worktree, &["show-ref", "--verify", "refs/heads/undo-me"]).ok);
}

#[test]
fn issue_stash_branch_restores_the_selected_stash_from_its_base() {
    let fixture = fixture("gitcraft-stash-issue-");
    let dir = fixture.path();
    std::fs::write(dir.join("file.txt"), "stashed edit\n").unwrap();
    assert!(git::run(dir, &["stash", "push", "-qm", "edit"]).ok);
    let stash = git::run(dir, &["rev-parse", "stash@{0}"]).stdout.trim().to_owned();
    std::fs::write(dir.join("file.txt"), "conflicting edit\n").unwrap();
    assert!(git::run(dir, &["commit", "-qam", "conflicting edit"]).ok);
    let result = Engine::default().perform(&dir.to_string_lossy(), Action::StashBranch { index: 1, expected: Some(stash.clone()), name: "recovered".into() });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(dir, &["branch", "--show-current"]).stdout.trim(), "recovered");
    assert_eq!(std::fs::read_to_string(dir.join("file.txt")).unwrap(), "stashed edit\n");
    assert_eq!(git::run(dir, &["rev-parse", "refs/stash"]).stdout.trim(), stash);
}

#[test]
fn stash_branch_applies_a_tracked_deletion_before_restoring_the_untracked_directory() {
    let fixture = fixture("gitcraft-stash-deleted-path-");
    let dir = fixture.path();
    let git = |args: &[&str]| {
        let out = git::run(dir, args);
        assert!(out.ok, "{args:?}: {}", out.message());
        out.stdout.trim().to_owned()
    };
    std::fs::write(dir.join("cache"), "tracked file\n").unwrap();
    git(&["add", "cache"]);
    git(&["commit", "-qm", "track cache"]);
    let base = head(dir);
    git(&["rm", "cache"]);
    std::fs::create_dir(dir.join("cache")).unwrap();
    std::fs::write(dir.join("cache/file"), "local cache\n").unwrap();
    git(&["stash", "push", "--include-untracked", "-m", "replace cache"]);
    let stash = git(&["rev-parse", "refs/stash"]);
    git(&["rm", "cache"]);
    git(&["commit", "-qm", "remove cache"]);

    let result = Engine::default().perform(dir.to_str().unwrap(), Action::StashBranch { index: 0, expected: Some(stash.clone()), name: "recovered".into() });
    assert!(result.ok, "{}", result.message);
    assert_eq!(head(dir), base);
    assert!(git(&["diff", "--cached", "--name-status"]).contains("D\tcache"));
    assert_eq!(std::fs::read_to_string(dir.join("cache/file")).unwrap(), "local cache\n");
    assert_eq!(git(&["rev-parse", "refs/stash"]), stash);
}

#[test]
fn desktop_checkout_opens_the_existing_worktree_and_can_still_detach() {
    use crate::actions::{CheckoutChanges, DesktopActionResult};
    let fixture = fixture("gitcraft-worktree-checkout-");
    let other = tempfile::tempdir().unwrap();
    let dir = fixture.path();
    let linked = other.path().join("linked checkout");
    let linked_path = linked.to_str().unwrap();
    let run = |args: &[&str]| {
        let out = git::run(dir, args);
        assert!(out.ok, "{}", out.message());
        out.stdout
    };
    let target = head(dir);
    run(&["worktree", "add", "-q", "-b", "parity/linked", linked_path, &target]);
    run(&["commit", "-qm", "Advance main", "--allow-empty"]);
    let main = head(dir);
    run(&["remote", "add", "origin", linked_path]);
    run(&["update-ref", "refs/remotes/origin/parity/linked", &main]);
    run(&["branch", "--set-upstream-to", "origin/parity/linked", "parity/linked"]);
    std::fs::write(dir.join("file.txt"), "source edit\n").unwrap();
    run(&["add", "file.txt"]);
    std::fs::write(linked.join("file.txt"), "linked edit\n").unwrap();

    let engine = Engine::default();
    let repo = dir.to_str().unwrap();
    let to_worktree = [
        Action::Checkout { target: "parity/linked".into(), changes: CheckoutChanges::Ask, branch: true },
        Action::CheckoutRemote { remote_branch: "origin/parity/linked".into(), stash_if_needed: false, changes: CheckoutChanges::Ask },
    ];
    for action in to_worktree {
        let DesktopActionResult::OpenWorktree { path, action } = engine.perform_for_desktop(repo, action) else {
            panic!("Checkout should open the existing worktree");
        };
        assert!(action.is_none(), "ordinary checkout only navigates");
        assert_eq!(Path::new(&path).canonicalize().unwrap(), linked.canonicalize().unwrap());
    }
    assert_eq!(run(&["symbolic-ref", "--short", "HEAD"]).trim(), "main");
    assert_eq!(run(&["show", ":file.txt"]).trim(), "source edit");
    assert_eq!(std::fs::read_to_string(linked.join("file.txt")).unwrap(), "linked edit\n");
    assert_eq!(head(&linked), target);
    assert!(run(&["stash", "list"]).is_empty());

    run(&["restore", "--source=HEAD", "--staged", "--worktree", "--", "file.txt"]);
    let DesktopActionResult::Performed(result) = engine.perform_for_desktop(repo, Action::Checkout {
        target: target.clone(), changes: CheckoutChanges::Ask, branch: false,
    }) else { panic!("A commit ID should check out a detached HEAD"); };
    assert!(result.ok, "{}", result.message);
    assert_eq!(head(dir), target);
    assert!(!git::run(dir, &["symbolic-ref", "--quiet", "HEAD"]).ok);
    assert_eq!(git::run(&linked, &["symbolic-ref", "--short", "HEAD"]).stdout.trim(), "parity/linked");
}

#[test]
fn discard_without_new_changes_preserves_an_existing_stash() {
    let folder = fixture("gitcraft-discard-stash-"); let path = folder.path();
    std::fs::write(path.join("file.txt"), "saved work\n").unwrap();
    assert!(git::run(path, &["stash", "push", "-qm", "keep this stash"]).ok);
    let saved = git::run(path, &["rev-parse", "stash@{0}"]).stdout;
    let engine = Engine::default();
    assert!(!engine.perform(&path.to_string_lossy(), Action::DiscardAll).ok);
    assert_eq!(git::run(path, &["rev-parse", "stash@{0}"]).stdout, saved);
    assert!(engine.undo_info(&path.to_string_lossy()).undo.is_none());
}

#[test]
fn removes_only_the_selected_stale_worktree_and_keeps_its_files() {
    let repo = fixture("gitcraft-stale-worktree-");
    let dir = repo.path();
    let workspace = tempfile::tempdir().unwrap();
    let stale = workspace.path().join("stale worktree");
    let other = workspace.path().join("other stale worktree");
    let run = |args: &[&str]| {
        let result = git::run(dir, args);
        assert!(result.ok, "{}", result.message());
    };
    for (branch, worktree) in [("stale", &stale), ("other", &other)] {
        run(&["worktree", "add", "-qb", branch, worktree.to_str().unwrap()]);
        std::fs::remove_file(worktree.join(".git")).unwrap();
    }
    std::fs::write(stale.join("keep.txt"), b"local work").unwrap();
    let worktree_path = || git::try_worktrees(dir).unwrap().into_iter().find(|tree| tree.branch == "stale").unwrap();
    let selected = worktree_path();
    assert!(selected.prunable);
    assert!(!git::run(dir, &["worktree", "remove", "--", &selected.path]).ok);

    let engine = Engine::default();
    let forced = engine.perform(&dir.to_string_lossy(), Action::WorktreeRemove {
        path: selected.path.clone(), force: true, stale_only: false,
    });
    assert!(!forced.ok && stale.join("keep.txt").is_file());
    let result = engine.perform_for_desktop(&dir.to_string_lossy(), Action::WorktreeRemoveAndBranch {
        path: selected.path, branch: "stale".into(), expected: selected.head, remote_branch: None, stale_only: true, force: false,
    });
    let crate::actions::DesktopActionResult::WorktreeRemoved(result) = result else {
        panic!("the desktop must be told the worktree was removed");
    };
    assert!(result.ok, "{}", result.message);
    assert_eq!(std::fs::read(stale.join("keep.txt")).unwrap(), b"local work");
    let remaining = git::try_worktrees(dir).unwrap();
    assert!(!remaining.iter().any(|tree| tree.branch == "stale"));
    assert!(remaining.iter().any(|tree| tree.branch == "other" && tree.prunable));
    assert!(!git::run(dir, &["show-ref", "--verify", "refs/heads/stale"]).ok);
    assert!(engine.perform(&dir.to_string_lossy(), Action::Undo).ok);
    assert!(git::run(dir, &["show-ref", "--verify", "refs/heads/stale"]).ok);
}

#[test]
fn refused_worktree_removal_keeps_both_branches() {
    let repo = fixture("gitcraft-dirty-worktree-");
    let dir = repo.path();
    let workspace = tempfile::tempdir().unwrap();
    let worktree = workspace.path().join("dirty");
    let remote = workspace.path().join("remote.git");
    let run = |args: &[&str]| {
        let result = git::run(dir, args);
        assert!(result.ok, "{}", result.message());
    };
    run(&["init", "--bare", "-q", remote.to_str().unwrap()]);
    run(&["remote", "add", "origin", remote.to_str().unwrap()]);
    run(&["worktree", "add", "-qb", "topic", worktree.to_str().unwrap()]);
    run(&["push", "-qu", "origin", "main", "topic"]);
    run(&["--git-dir", remote.to_str().unwrap(), "symbolic-ref", "HEAD", "refs/heads/main"]);
    std::fs::write(worktree.join("keep.txt"), b"local work").unwrap();

    let engine = Engine::default();
    let remove = || Action::WorktreeRemoveAndBranch {
        path: worktree.to_str().unwrap().to_owned(), branch: "topic".into(), expected: head(dir), remote_branch: crate::actions::RemoteBranch::review(dir, "topic"), stale_only: false, force: false,
    };
    let result = engine.perform(&dir.to_string_lossy(), remove());
    assert!(!result.ok);
    assert!(result.message.contains("untracked"), "{}", result.message);
    run(&["show-ref", "--verify", "refs/heads/topic"]);
    assert!(git::run(&remote, &["show-ref", "--verify", "refs/heads/topic"]).ok);
    assert_eq!(std::fs::read(worktree.join("keep.txt")).unwrap(), b"local work");
    let force = remove().force_worktree_retry(&result).expect("dirty removal should offer a force confirmation");
    assert!(force.force_worktree_retry(&result).is_none());

    let result = engine.perform(&dir.to_string_lossy(), Action::WorktreeRemove {
        path: worktree.to_str().unwrap().into(), force: false, stale_only: true,
    });
    assert!(!result.ok && worktree.is_dir(), "a stale-only confirmation must preserve a connected folder");
    let result = engine.perform(&dir.to_string_lossy(), force);
    assert!(result.ok, "{}", result.message);
    assert!(!worktree.exists());
    assert!(!git::run(dir, &["show-ref", "--verify", "refs/heads/topic"]).ok);
    assert!(!git::run(&remote, &["show-ref", "--verify", "refs/heads/topic"]).ok);
}

#[cfg(windows)]
#[test]
fn discard_with_a_locked_file_preserves_changes_and_retries() {
    use std::{fs, os::windows::fs::OpenOptionsExt};
    use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

    let folder = fixture("gitcraft-discard-locked-");
    let dir = folder.path();
    let repo = dir.to_string_lossy();
    fs::write(dir.join("file.txt"), "staged change\n").unwrap();
    assert!(git::run(dir, &["add", "file.txt"]).ok);
    fs::write(dir.join("file.txt"), "working change\n").unwrap();
    let locked_path = dir.join("running.exe");
    fs::write(&locked_path, b"untracked change").unwrap();
    let lock = fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(&locked_path).unwrap();
    let status = || git::run(dir, &["status", "--porcelain=v1"]).stdout;
    let before = status();
    let engine = Engine::default();
    let preview = engine.review_discard_locks(dir).unwrap_err();
    assert!(preview.contains("running.exe") && preview.contains("in use"), "{preview}");
    assert!(git::run(dir, &["stash", "list"]).stdout.is_empty());
    assert_eq!(status(), before);
    let result = engine.perform(&repo, Action::DiscardAll);
    assert!(!result.ok);
    assert!(git::run(dir, &["stash", "list"]).stdout.is_empty(), "a rejected discard must leave no stash");
    assert!(result.message.contains("running.exe") && result.message.contains("in use"), "{}", result.message);
    assert_eq!(status(), before);
    assert!(engine.undo_info(&repo).undo.is_none());

    drop(lock);
    assert!(engine.review_discard_locks(dir).is_ok());
    let result = engine.perform(&repo, Action::DiscardAll);
    assert!(result.ok, "{}", result.message);
    assert!(status().is_empty());
    let result = engine.perform(&repo, Action::Undo);
    assert!(result.ok, "{}", result.message);
    assert_eq!(status(), before);
    assert_eq!(fs::read(locked_path).unwrap(), b"untracked change");
}

#[test]
fn commit_identity_reads_the_worktree_author_and_signing_config() {
    let repo = fixture("gitcraft-commit-identity-");
    let dir = repo.path();
    let previous = git::run(dir, &["show", "-s", "--format=%an <%ae>", "HEAD"]);
    assert!(previous.ok);
    for (key, value) in [
        ("user.name", "Local Test Author"),
        ("user.email", "author@example.test"),
        ("gpg.format", "ssh"),
        ("user.signingkey", "local-key.pub"),
        ("commit.gpgsign", "yes"),
    ] {
        assert!(git::run(dir, &["config", "--local", key, value]).ok);
    }
    let identity = crate::accounts::commit_identity(dir);
    assert_eq!(identity.author.as_deref(), Some("Local Test Author <author@example.test>"));
    assert_eq!(identity.previous_author.as_deref(), Some(previous.stdout.trim()));
    assert_eq!(identity.signing_key, "local-key.pub");
    assert_eq!(identity.signing_format, "ssh");
    assert!(identity.sign_commits);
}

#[test]
fn editor_saves_refuse_newer_disk_contents_and_deletions() {
    let folder = fixture("gitcraft-editor-version-"); let path = folder.path();
    let before = std::fs::read(path.join("file.txt")).unwrap();
    let token = crate::files::content_token(Some(&before));
    std::fs::write(path.join("file.txt"), "external change\n").unwrap();
    assert!(crate::files::save_checked_mode(path, "file.txt", "stale draft", Some(&token), false).is_err());
    assert_eq!(std::fs::read_to_string(path.join("file.txt")).unwrap(), "external change\n");
    std::fs::remove_file(path.join("file.txt")).unwrap();
    assert!(crate::files::save_checked_mode(path, "file.txt", "stale draft", Some(&token), false).is_err());
    assert!(!path.join("file.txt").exists());
}

#[test]
fn rename_previews_keep_the_original_side_and_rename_patch() {
    let folder = fixture("gitcraft-rename-preview-"); let path = folder.path();
    let parent = head(path);
    assert!(git::run(path, &["mv", "file.txt", "renamed.txt"]).ok);
    assert!(git::run(path, &["config", "diff.renames", "false"]).ok);
    assert!(git::diff_text(path, &git::DiffSource::Staged, "renamed.txt", None, false).contains("rename from file.txt"));
    let staged = crate::files::versions(path, &git::DiffSource::Staged, "renamed.txt", None, false);
    assert_eq!(staged.old.unwrap().replace("\r\n", "\n"), "base\n");
    assert!(git::run(path, &["commit", "-qm", "rename"]).ok);
    let source = git::DiffSource::Commit(head(path));
    let versions = crate::files::versions(path, &source, "renamed.txt", Some(&parent), false);
    assert_eq!(versions.old.unwrap().replace("\r\n", "\n"), "base\n");
    assert!(git::diff_text(path, &source, "renamed.txt", Some(&parent), false).contains("rename from file.txt"));
}

#[test]
fn corrupt_status_is_an_error_instead_of_a_clean_snapshot() {
    let folder = fixture("gitcraft-status-error-"); let path = folder.path();
    std::fs::write(path.join(".git/index"), b"bad-index").unwrap();
    assert!(git::try_status(path).is_err());
    assert!(git::load_view_checked(path, 10, &Default::default()).is_err());
}

#[test]
fn partially_created_composed_commits_remain_undoable() {
    let folder = fixture("gitcraft-compose-failure-"); let path = folder.path();
    let before = head(path);
    std::fs::write(path.join("one.txt"), "first\n").unwrap();
    std::fs::write(path.join("two.txt"), "second\n").unwrap();
    let hook = path.join(".git/hooks/pre-commit");
    std::fs::write(&hook, "#!/bin/sh\nif git diff --cached --name-only | grep -q two.txt; then exit 1; fi\n").unwrap();
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let engine = Engine::default(); let repo = path.to_string_lossy();
    let commits = ["one.txt", "two.txt"].map(|file| crate::ai::ComposedCommit { summary: file.into(), description: String::new(), files: vec![file.into()] }).to_vec();
    assert!(!engine.perform(&repo, Action::ComposeCommits { commits, source: None }).ok);
    assert_ne!(head(path), before);
    assert!(engine.undo_info(&repo).undo.is_some());
    assert!(engine.perform(&repo, Action::Undo).ok);
    assert_eq!(head(path), before);
    assert!(path.join("one.txt").exists() && path.join("two.txt").exists());
}

#[test]
fn recomposing_uses_committed_bytes_and_refuses_a_changed_index() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    assert!(git::run(dir, &["init", "-q", "-b", "main"]).ok);
    for (key, value) in [("user.name", "Test"), ("user.email", "test@example.com"), ("core.autocrlf", "false")] {
        assert!(git::run(dir, &["config", key, value]).ok);
    }
    std::fs::write(dir.join("one.txt"), b"before\n").unwrap();
    assert!(git::run(dir, &["add", "."]).ok);
    assert!(git::run(dir, &["commit", "-qm", "Base"]).ok);
    let base = head(dir);
    std::fs::write(dir.join("one.txt"), b"after\n").unwrap();
    std::fs::write(dir.join("two.txt"), b"added\n").unwrap();
    assert!(git::run(dir, &["add", "."]).ok);
    assert!(git::run(dir, &["commit", "-qm", "Original changes"]).ok);
    let original = head(dir);
    assert!(git::run(dir, &["reset", "--soft", &base]).ok);
    std::fs::write(dir.join("one.txt"), b"after\r\n").unwrap();
    std::fs::write(dir.join("two.txt"), b"added\r\n").unwrap();

    let engine = Engine::default();
    let repo = dir.to_string_lossy();
    let recompose = || {
        let commits = ["one.txt", "two.txt"].map(|file| crate::ai::ComposedCommit {
            summary: file.into(), description: String::new(), files: vec![file.into()],
        }).to_vec();
        let source = crate::actions::RecomposeSource { base: base.clone(), original: original.clone() };
        engine.perform(&repo, Action::ComposeCommits { commits, source: Some(source) })
    };
    assert!(git::run(dir, &["add", "one.txt"]).ok);
    assert!(!recompose().ok);
    assert_eq!(head(dir), base);
    assert!(git::run(dir, &["restore", "--staged", "--source", &original, "--", "one.txt"]).ok);

    let result = recompose();
    assert!(result.ok, "{}", result.message);
    assert!(!git::run(dir, &["diff", "--quiet", "HEAD~1", &original, "--", "two.txt"]).ok);
    assert!(git::run(dir, &["diff", "--quiet", "HEAD", &original, "--"]).ok);
    assert_eq!(std::fs::read(dir.join("one.txt")).unwrap(), b"after\r\n");
}

#[test]
fn initial_composition_separates_staged_files_and_supports_undo_redo() {
    let folder = fixture("gitcraft-initial-compose-"); let path = folder.path();
    assert!(git::run(path, &["rm", "-q", "file.txt"]).ok);
    assert!(git::run(path, &["update-ref", "-d", "refs/heads/main"]).ok);
    for name in ["one.txt", "two.txt"] { std::fs::write(path.join(name), name).unwrap(); }
    assert!(git::run(path, &["add", "."]).ok);
    let commits = ["one.txt", "two.txt"].map(|file| crate::ai::ComposedCommit { summary: file.into(), description: String::new(), files: vec![file.into()] }).to_vec();
    let engine = Engine::default(); let repo = path.to_string_lossy();
    let result = engine.perform(&repo, Action::ComposeCommits { commits, source: None });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(path, &["ls-tree", "--name-only", "HEAD~1"]).stdout.trim(), "one.txt");
    let after = head(path);
    assert!(engine.perform(&repo, Action::Undo).ok);
    assert!(!git::run(path, &["rev-parse", "--verify", "HEAD"]).ok);
    assert!(path.join("one.txt").exists() && path.join("two.txt").exists());
    assert!(engine.perform(&repo, Action::Redo).ok);
    assert_eq!(head(path), after);
}

#[test]
fn backend_mutations_wait_for_the_checkout_operation_lock() {
    use std::sync::mpsc;
    let folder = fixture("gitcraft-operation-queue-"); let path = folder.path();
    std::fs::write(path.join("file.txt"), "changed\n").unwrap();
    let operation = crate::operation::lock_for(path);
    let guard = operation.lock().unwrap();
    let repo = path.to_string_lossy().to_string();
    let (tx, rx) = mpsc::channel();
    let worker = std::thread::spawn(move || { tx.send(Engine::default().perform(&repo, Action::StageAll)).unwrap(); });
    assert!(rx.recv_timeout(std::time::Duration::from_millis(100)).is_err());
    drop(guard);
    assert!(rx.recv_timeout(std::time::Duration::from_secs(15)).unwrap().ok);
    worker.join().unwrap();
}

#[test]
fn large_ref_lists_are_drained_without_a_pipe_deadlock() {
    let folder = fixture("gitcraft-many-refs-"); let path = folder.path();
    let sha = head(path);
    let refs = path.join(".git/refs/tags"); std::fs::create_dir_all(&refs).unwrap();
    for i in 0..3000 { std::fs::write(refs.join(format!("tag-{i:05}")), format!("{sha}\n")).unwrap(); }
    assert_eq!(git::walkable_refs(path).len(), 3001);
}

#[test]
fn undo_and_redo_refuse_unrelated_branches_and_external_commits() {
    let folder = fixture("gitcraft-undo-"); let path = folder.path(); let repo = path.to_string_lossy(); let engine = Engine::default();
    let original = head(path);
    std::fs::write(path.join("file.txt"), "app commit\n").unwrap();
    assert!(engine.perform(&repo, Action::Commit { summary: "app".into(), description: "".into(), amend: false, stage_all: true, skip_hooks: false, strip_comments: false, sign_off: false }).ok);
    let app_commit = head(path);
    assert!(git::run(path, &["checkout", "-qb", "other"]).ok);
    assert!(git::run(path, &["commit", "--allow-empty", "-qm", "external"]).ok);
    let other = head(path);
    assert!(!engine.perform(&repo, Action::Undo).ok);
    assert_eq!(head(path), other);
    assert!(git::run(path, &["checkout", "-q", "main"]).ok);
    assert!(engine.perform(&repo, Action::Undo).ok);
    assert_eq!(head(path), original);
    assert!(engine.perform(&repo, Action::Redo).ok);
    assert_eq!(head(path), app_commit);
    assert!(git::run(path, &["commit", "--allow-empty", "-qm", "external on main"]).ok);
    let external = head(path);
    assert!(!engine.perform(&repo, Action::Undo).ok);
    assert_eq!(head(path), external);
}

#[test]
fn stashed_file_refuses_dirty_worktree_and_index_but_applies_to_clean_file() {
    let folder = fixture("gitcraft-stash-safety-"); let path = folder.path(); let repo = path.to_string_lossy(); let engine = Engine::default();
    std::fs::write(path.join("file.txt"), "stashed\n").unwrap();
    assert!(git::run(path, &["stash", "push", "-qm", "saved"]).ok);
    std::fs::write(path.join("file.txt"), "new work\n").unwrap();
    let apply = || engine.perform(&repo, Action::StashTakeFile { index: 0, path: "file.txt".into(), expected: None });
    assert!(!apply().ok);
    assert_eq!(std::fs::read_to_string(path.join("file.txt")).unwrap(), "new work\n");
    assert!(git::run(path, &["add", "file.txt"]).ok);
    assert!(!apply().ok);
    assert!(git::run(path, &["commit", "-qm", "save newer work"]).ok);
    assert!(apply().ok);
    assert_eq!(std::fs::read_to_string(path.join("file.txt")).unwrap().replace("\r\n", "\n"), "stashed\n");
}

#[test]
fn clearing_or_matching_push_url_removes_an_old_override() {
    let folder = fixture("gitcraft-remote-edit-"); let path = folder.path(); let repo = path.to_string_lossy(); let engine = Engine::default();
    let fetch = "https://example.test/new.git";
    assert!(git::run(path, &["remote", "add", "origin", fetch]).ok);
    for replacement in ["", fetch] {
        assert!(git::run(path, &["remote", "set-url", "--push", "origin", "https://example.test/old.git"]).ok);
        let result = engine.perform(&repo, Action::RemoteEdit { name: "origin".into(), new_name: "origin".into(), url: fetch.into(), push_url: replacement.into() });
        assert!(result.ok, "{}", result.message);
        assert_eq!(git::run(path, &["remote", "get-url", "--push", "origin"]).stdout.trim(), fetch);
    }
}

#[test]
fn interactive_reword_supports_apostrophes_in_repository_paths() {
    let folder = fixture("gitcraft-O'Connor-"); let path = folder.path();
    let result = crate::rewrite::interactive_rebase(path, "--root", &[crate::rewrite::TodoItem { action: crate::rewrite::Step::Reword, sha: head(path), message: Some("updated".into()) }], false);
    assert!(result.ok, "{}", result.message());
    assert_eq!(git::run(path, &["log", "-1", "--format=%s"]).stdout.trim(), "updated");
}

#[test]
fn conflict_reader_and_resolution_round_trip_the_repository_encoding() {
    let folder = fixture("gitcraft-conflict-encoding-"); let path = folder.path();
    let original = crate::prefs::runtime();
    let mut settings = original.clone();
    settings.encodings.insert(path.to_string_lossy().into_owned(), "windows-1252".into());
    crate::prefs::set_runtime(settings);
    std::fs::write(path.join("file.txt"), b"<<<<<<< HEAD\ncaf\xe9\n=======\nother\n>>>>>>> incoming\n").unwrap();
    let info = crate::rewrite::conflict_info(path, "file.txt");
    let readable = info.working.as_deref().is_some_and(|text| text.contains("café"));
    let save = crate::files::save_checked_mode(path, "file.txt", "café\n", None, false);
    let bytes = std::fs::read(path.join("file.txt")).unwrap();
    crate::prefs::set_runtime(original);
    assert!(readable);
    assert!(save.is_ok());
    assert_eq!(bytes, b"caf\xe9\n");
}

#[test]
fn discard_redo_preserves_scope_and_refuses_intervening_edits() {
    let f = fixture("gitcraft-discard-redo-"); let d=f.path(); let path=d.to_string_lossy(); let e=Engine::default();
    std::fs::write(d.join("file.txt"), "selected\n").unwrap();
    std::fs::write(d.join("unrelated.txt"), "untracked\n").unwrap();
    assert!(e.perform(&path,Action::Discard { paths:vec!["file.txt".into()] }).ok);
    for _ in 0..2 {
        assert!(e.perform(&path,Action::Undo).ok);
        assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap(),"selected\n");
        assert!(e.perform(&path,Action::Redo).ok);
        assert_eq!(std::fs::read_to_string(d.join("unrelated.txt")).unwrap(),"untracked\n");
    }
    assert!(e.perform(&path,Action::Undo).ok);
    std::fs::write(d.join("file.txt"), "new edit\n").unwrap();
    assert!(!e.perform(&path,Action::Redo).ok);
    assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap(),"new edit\n");
}

#[test]
fn stale_hunks_and_user_prefixes_cannot_target_another_change() {
    let f=fixture("gitcraft-hunk-revision-"); let d=f.path();
    std::fs::create_dir(d.join("dir")).unwrap();
    std::fs::write(d.join("dir/file.txt"),"base\n").unwrap();
    assert!(git::run(d,&["add","."]).ok); assert!(git::run(d,&["commit","-qm","nested"]).ok);
    assert!(git::run(d,&["config","diff.noprefix","true"]).ok);
    std::fs::write(d.join("dir/file.txt"),"change\n").unwrap();
    let shown=git::file_diff_opts(d,&git::DiffSource::Unstaged,"dir/file.txt",false,None,false);
    std::fs::write(d.join("dir/file.txt"),"different\n").unwrap();
    assert!(crate::files::apply_part_checked(d,"dir/file.txt",false,crate::files::PatchOp::Discard,0,None,&shown, &git::DiffOptions::default()).is_err());
    assert_eq!(std::fs::read_to_string(d.join("dir/file.txt")).unwrap(),"different\n");
    let current=git::file_diff_opts(d,&git::DiffSource::Unstaged,"dir/file.txt",false,None,false);
    crate::files::apply_part_checked(d,"dir/file.txt",false,crate::files::PatchOp::Stage,0,None,&current, &git::DiffOptions::default()).unwrap();
    assert_eq!(git::run(d,&["diff","--cached","--name-only"]).stdout.trim(),"dir/file.txt");
    crate::files::apply_part(d,"dir/file.txt",false,crate::files::PatchOp::Unstage,0,None).unwrap();
    assert!(git::run(d,&["diff","--cached","--name-only"]).stdout.trim().is_empty());
    crate::files::apply_part(d,"dir/file.txt",false,crate::files::PatchOp::Discard,0,None).unwrap();
    assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap(),"base\n");
}

#[test]
fn unborn_unstage_keeps_newer_working_bytes_and_deleted_files() {
    let f=tempfile::tempdir().unwrap();let d=f.path();assert!(git::run(d,&["init","-q"]).ok);
    std::fs::write(d.join("new.txt"),"v1\n").unwrap();assert!(git::run(d,&["add","."]).ok);
    std::fs::write(d.join("new.txt"),"v2\n").unwrap();let e=Engine::default();
    assert!(e.perform(&d.to_string_lossy(),Action::Unstage {paths:vec!["new.txt".into()]}).ok);
    assert_eq!(std::fs::read_to_string(d.join("new.txt")).unwrap(),"v2\n");
    assert!(git::run(d,&["add","."]).ok);std::fs::remove_file(d.join("new.txt")).unwrap();
    assert!(e.perform(&d.to_string_lossy(),Action::UnstageAll).ok);
    assert!(git::run(d,&["ls-files"]).stdout.is_empty());assert!(!d.join("new.txt").exists());
}

#[test]
fn stash_actions_follow_the_selected_object_after_an_external_push() {
    let f=fixture("gitcraft-stash-object-");let d=f.path();
    std::fs::write(d.join("file.txt"),"older\n").unwrap();assert!(git::run(d,&["stash","push","-qm","older"]).ok);
    let expected=git::run(d,&["rev-parse","stash@{0}"]).stdout.trim().to_owned();
    std::fs::write(d.join("file.txt"),"newer\n").unwrap();assert!(git::run(d,&["stash","push","-qm","newer"]).ok);
    let newer=git::run(d,&["rev-parse","stash@{0}"]).stdout;
    let e=Engine::default();assert!(e.perform(&d.to_string_lossy(),Action::StashDrop {index:0,expected:Some(expected.clone())}).ok);
    assert_eq!(git::run(d,&["rev-parse","stash@{0}"]).stdout,newer);
    assert!(!e.perform(&d.to_string_lossy(),Action::StashDrop {index:0,expected:Some(expected)}).ok);
}

#[test]
fn initialization_refuses_existing_files_and_commits() {
    let f=fixture("gitcraft-init-existing-");let d=f.path();let old=head(d);
    let opts=crate::manage::InitOptions {readme:true,..Default::default()};
    assert!(!crate::manage::init_files(d,"existing",&opts,&|a|git::run(d,a)).ok);
    assert_eq!(head(d),old);assert!(!d.join("README.md").exists());
    let empty=tempfile::tempdir().unwrap();let d=empty.path();assert!(git::run(d,&["init","-q"]).ok);
    std::fs::write(d.join("README.md"),"keep me").unwrap();
    assert!(!crate::manage::init_files(d,"existing",&opts,&|a|git::run(d,a)).ok);
    assert_eq!(std::fs::read_to_string(d.join("README.md")).unwrap(),"keep me");
}

#[test]
fn legacy_encoders_refuse_lossy_substitution() {
    assert!(crate::prefs::encode("emoji 😀",encoding_rs::WINDOWS_1252,false).is_err());
    assert_eq!(crate::prefs::encode("café",encoding_rs::WINDOWS_1252,false).unwrap(),vec![99,97,102,233]);
}

#[test]
fn pr_creation_uses_the_push_repository_and_renamed_upstream() {
    let f=fixture("gitcraft-pr-destination-");let d=f.path();
    for args in [vec!["remote","add","origin","https://github.com/base/project.git"],vec!["remote","add","work","https://github.com/me/fork.git"],vec!["config","branch.main.remote","work"],vec!["config","branch.main.merge","refs/heads/published-feature"]] {assert!(git::run(d,&args).ok);}
    let (repo,branch)=crate::hosting::pull_request_destination(d,"main","").unwrap();
    assert_eq!(repo.path,"me/fork");assert_eq!(branch,"published-feature");
}

#[test]
fn patch_import_preserves_preexisting_resolution_and_merge_export_is_explicit() {
    let f=fixture("gitcraft-patch-session-");let d=f.path();let root=head(d);
    std::fs::create_dir(d.join(".git/rebase-apply")).unwrap();
    std::fs::write(d.join("file.txt"),"resolved\n").unwrap();assert!(git::run(d,&["add","file.txt"]).ok);
    let index=git::run(d,&["show",":file.txt"]).stdout;
    let patch=d.join("import.patch");std::fs::write(&patch,"From deadbeef Mon Sep 17 00:00:00 2001\n").unwrap();
    assert!(!crate::extras::apply_patch_file(d,&patch,&|_|panic!("must not start am")).ok);
    assert_eq!(git::run(d,&["show",":file.txt"]).stdout,index);assert!(d.join(".git/rebase-apply").exists());
    std::fs::remove_dir(d.join(".git/rebase-apply")).unwrap();assert!(git::run(d,&["reset","--hard","HEAD"]).ok);
    assert!(git::run(d,&["checkout","-qb","side"]).ok);std::fs::write(d.join("side.txt"),"side").unwrap();assert!(git::run(d,&["add","side.txt"]).ok);assert!(git::run(d,&["commit","-qm","side"]).ok);
    assert!(git::run(d,&["checkout","main"]).ok);assert!(git::run(d,&["merge","--no-ff","-m","merge","side"]).ok);
    assert!(crate::extras::make_patch(d,&[head(d)]).unwrap_err().contains("Merge commits"));
    assert!(String::from_utf8(crate::extras::make_patch(d,&[root]).unwrap()).unwrap().contains("Subject: [PATCH] base"));
}

#[test]
fn orig_cleanup_keeps_preexisting_and_ignored_files_and_waits_for_completion() {
    let f=fixture("gitcraft-orig-cleanup-");let d=f.path();
    std::fs::write(d.join("preexisting.orig"),"keep").unwrap();
    std::fs::write(d.join(".gitignore"),"ignored.orig\n").unwrap();
    crate::prefs::begin_orig_cleanup(d);
    std::fs::write(d.join("ignored.orig"),"keep").unwrap();std::fs::write(d.join("new.orig"),"backup").unwrap();
    std::fs::write(d.join(".git/MERGE_HEAD"),head(d)).unwrap();
    assert!(crate::prefs::delete_orig_files(d).is_empty());assert!(d.join("new.orig").exists());
    std::fs::remove_file(d.join(".git/MERGE_HEAD")).unwrap();
    assert_eq!(crate::prefs::delete_orig_files(d),vec!["new.orig"]);
    assert!(d.join("preexisting.orig").exists());assert!(d.join("ignored.orig").exists());
}


#[test]
fn submodules_keep_custom_names_and_spaced_paths_and_refuse_dirty_removal() {
    let source=fixture("gitcraft-submodule-source-");let parent=fixture("gitcraft-submodule-parent-");let d=parent.path();
    assert!(git::run(d,&["-c","protocol.file.allow=always","submodule","add","--name","custom-name",&source.path().to_string_lossy(),"module with spaces"]).ok);
    assert!(git::run(d,&["commit","-qam","module"]).ok);
    let list=crate::manage::submodules(d);assert_eq!(list.len(),1);assert_eq!(list[0].path,"module with spaces");assert_eq!(list[0].url,source.path().to_string_lossy());
    let e=Engine::default();std::fs::write(d.join("module with spaces/untracked.txt"),"precious").unwrap();
    assert!(!e.perform(&d.to_string_lossy(),Action::SubmoduleRemove {path:"module with spaces".into()}).ok);
    assert!(d.join("module with spaces/untracked.txt").exists());
    std::fs::remove_file(d.join("module with spaces/untracked.txt")).unwrap();
    std::fs::write(d.join("module with spaces/file.txt"),"dirty").unwrap();
    assert!(!e.perform(&d.to_string_lossy(),Action::SubmoduleRemove {path:"module with spaces".into()}).ok);
    let file = "module with spaces";
    let reviewed = crate::manage::submodule_details(d, file).unwrap();
    assert_eq!(reviewed.name, "custom-name");
    assert_eq!(reviewed.recorded, reviewed.staged);
    assert_eq!(reviewed.staged, reviewed.checked_out);
    assert_eq!(reviewed.dirty, Some(true));
    assert!(reviewed.registered);

    let gitmodules = d.join(".gitmodules");
    let config = std::fs::read_to_string(&gitmodules).unwrap();
    std::fs::write(&gitmodules, format!("{config}\n# concurrent edit\n")).unwrap();
    let url = "https://example.invalid/updated-library.git";
    let action = |config_token| Action::SubmoduleSetUrl { path: file.into(), config_token, url: url.into() };
    let stale = e.perform(&d.to_string_lossy(), action(reviewed.config_token));
    assert!(!stale.ok && stale.message.contains("changed since this review"));
    let fresh = crate::manage::submodule_details(d, file).unwrap();
    let result = e.perform(&d.to_string_lossy(), action(fresh.config_token));
    assert!(result.ok, "{}", result.message);
    let after = crate::manage::submodule_details(d, file).unwrap();
    assert_eq!(after.url, url);
    assert_eq!(after.checked_out, fresh.checked_out);
    assert_eq!(after.staged, fresh.staged);
    assert_eq!(git::run(d, &["config", "--local", "--get", "submodule.custom-name.url"]).stdout.trim(), url);
    assert_eq!(git::run(&d.join(file), &["remote", "get-url", "origin"]).stdout.trim(), url);
    assert_eq!(std::fs::read_to_string(d.join(file).join("file.txt")).unwrap(), "dirty");
}

#[test]
fn replay_guards_root_skipped_rewords_and_empty_picks() {
    use crate::rewrite::{TodoItem,Step,interactive_rebase,interactive_cherry_pick,conflict_labels};
    let repo = fixture("replay-guards");
    let d = repo.path();
    let original = head(d);
    let drop = TodoItem {action:Step::Drop, sha:original.clone(), message:None};
    assert!(!interactive_rebase(d,"--root",&[drop],false).ok);
    assert_eq!(head(d),original);
    git::run(d,&["checkout","-qb","side"]);
    std::fs::write(d.join("file.txt"),"side\n").unwrap();
    git::run(d,&["commit","-qam","Topic update"]);
    let side = head(d);
    git::run(d,&["checkout","main"]);
    std::fs::write(d.join("file.txt"),"main\n").unwrap();
    git::run(d,&["commit","-qam","Keep me"]);
    let keep = head(d);
    let reword = TodoItem {action:Step::Reword,sha:side.clone(),message:Some("Never apply".into())};
    assert!(!interactive_cherry_pick(d,&[reword],false).ok);
    assert_eq!(conflict_labels(d),("main".into(),"Topic update".into()));
    let engine = Engine::default();
    let act = |action| engine.perform(&d.to_string_lossy(),action);
    let skipped = act(Action::SkipRebase);
    assert!(skipped.ok,"{}",skipped.message);
    assert_eq!(head(d),keep);
    std::fs::write(d.join("file.txt"),"side\n").unwrap();
    git::run(d,&["commit","-qam","Equivalent"]);
    let result = act(Action::CherryPick {sha:side, mainline:None});
    assert!(!result.ok && result.message.contains("Skip"),"{}", result.message);
    assert!(act(Action::Sequencer {operation:"cherry-pick".into(),command:"skip".into(),expected:None}).ok);
}

#[test]
fn replay_undo_revert_and_cherry_picks() {
    let repo = fixture("pick-undo");
    let d = repo.path();
    let engine = Engine::default();
    let act = |action| {
        let result = engine.perform(&d.to_string_lossy(),action);
        assert!(result.ok,"{}",result.message);
    };
    git::run(d,&["checkout","-qb","topic"]);
    std::fs::write(d.join("file.txt"),"change\n").unwrap();
    git::run(d,&["commit","-qam","change"]);
    let side = head(d);
    git::run(d,&["checkout","main"]);
    let original = head(d);
    act(Action::CherryPick {sha:side.clone(),mainline:None});
    let picked = head(d);
    act(Action::Revert {sha:picked.clone(),mainline:None});
    act(Action::Undo);
    assert_eq!(head(d),picked);
    act(Action::Undo);
    assert_eq!(head(d),original);
    act(Action::CherryPickMany {shas:vec![side]});
    act(Action::Undo);
    assert_eq!(head(d),original);
}

#[test]
fn replay_plan_continues_remaining_commits_after_a_conflict() {
    use crate::rewrite::{TodoItem,Step};
    let f=fixture("gitcraft-replay-plan-");let d=f.path();
    assert!(git::run(d,&["checkout","-qb","source"]).ok);
    std::fs::write(d.join("file.txt"),"source\n").unwrap();assert!(git::run(d,&["commit","-qam","first"]).ok);let first=head(d);
    std::fs::write(d.join("second.txt"),"second\n").unwrap();assert!(git::run(d,&["add","second.txt"]).ok);assert!(git::run(d,&["commit","-qm","second"]).ok);let second=head(d);
    assert!(git::run(d,&["checkout","main"]).ok);std::fs::write(d.join("file.txt"),"target\n").unwrap();assert!(git::run(d,&["commit","-qam","target"]).ok);let original=head(d);
    let plan=vec![TodoItem {action:Step::Pick,sha:first,message:None},TodoItem {action:Step::Reword,sha:second,message:Some("renamed second".into())}];
    let out=crate::rewrite::interactive_cherry_pick(d,&plan,false);assert!(!out.ok);assert!(d.join(".git/rebase-merge").exists());
    let work = std::fs::read_dir(d.join(".git")).unwrap().flatten().find(|entry| entry.file_name().to_string_lossy().starts_with("gitcraft-replay-")).unwrap().path();
    assert!(work.join("message-1").is_file());
    crate::rewrite::cleanup_replay_files(d);
    assert!(work.exists());
    std::fs::write(d.join("file.txt"),"resolved\n").unwrap();assert!(git::run(d,&["add","file.txt"]).ok);
    let out=Engine::default().perform(&d.to_string_lossy(),Action::ContinueRebase);assert!(out.ok,"{}",out.message);
    assert!(!work.exists());
    assert!(d.join("second.txt").exists());assert_eq!(git::run(d,&["log","-1","--format=%s"]).stdout.trim(),"renamed second");
    assert!(git::run(d,&["merge-base","--is-ancestor",&original,"HEAD"]).ok);
}

#[test]
fn desktop_rebase_review_records_the_original_tip_only_after_completion() {
    use crate::actions::{DesktopActionResult, RebaseReview};

    let fixture = fixture("gitcraft-rebase-review-");
    let path = fixture.path();
    let repo = path.to_string_lossy();
    let engine = Engine::default();
    assert!(git::run(path, &["switch", "-qc", "feature"]).ok);
    std::fs::write(path.join("file.txt"), "feature\n").unwrap();
    assert!(git::run(path, &["commit", "-qam", "feature"]).ok);
    let before = head(path);

    assert!(git::run(path, &["switch", "-q", "main"]).ok);
    std::fs::write(path.join("file.txt"), "main\n").unwrap();
    assert!(git::run(path, &["commit", "-qam", "main"]).ok);
    assert!(git::run(path, &["switch", "-q", "feature"]).ok);

    let rebase = || Action::Rebase { onto: "main".into(), branch: None, changes: Default::default() };
    assert!(matches!(engine.perform_for_desktop(&repo, rebase()), DesktopActionResult::Performed(result) if !result.ok));
    std::fs::write(path.join("file.txt"), "resolved\n").unwrap();
    assert!(git::run(path, &["add", "file.txt"]).ok);
    let DesktopActionResult::Rebased { result, review } = engine.perform_for_desktop(&repo, Action::ContinueRebase) else {
        panic!("the completed rebase did not yield a review");
    };
    assert!(result.ok, "{}", result.message);
    assert_eq!(review, RebaseReview { branch: "refs/heads/feature".into(), before, after: head(path) });
    assert!(matches!(engine.perform_for_desktop(&repo, rebase()), DesktopActionResult::Performed(result) if result.ok));
}

#[test]
fn rebase_refuses_a_plan_after_external_commits_or_checkout() {
    let f=fixture("gitcraft-stale-plan-");let d=f.path();let base=head(d);
    std::fs::write(d.join("file.txt"),"B\n").unwrap();assert!(git::run(d,&["commit","-qam","B"]).ok);
    let expected=crate::rewrite::plan_state(d,&base).unwrap();
    let item=crate::rewrite::TodoItem {action:crate::rewrite::Step::Pick,sha:head(d),message:None};
    std::fs::write(d.join("C.txt"),"C").unwrap();assert!(git::run(d,&["add","C.txt"]).ok);assert!(git::run(d,&["commit","-qm","C"]).ok);let current=head(d);
    let e=Engine::default();assert!(!e.perform(&d.to_string_lossy(),Action::InteractiveRebase {base:base.clone(),items:vec![item.clone()],expected:expected.clone(),skip_hooks:false}).ok);assert_eq!(head(d),current);assert!(d.join("C.txt").exists());
    assert!(git::run(d,&["checkout","-qb","other"]).ok);
    assert!(!e.perform(&d.to_string_lossy(),Action::InteractiveRebase {base,items:vec![item],expected,skip_hooks:false}).ok);assert_eq!(head(d),current);
}

#[test]
fn spaced_remotes_hooks_and_config_include_round_trip() {
    let f=fixture("gitcraft-spaced-remote-");let d=f.path();let url=d.join("remote with spaces.git").to_string_lossy().into_owned();
    assert!(git::run(d,&["remote","add","origin",&url]).ok);let r=crate::manage::remotes(d);assert_eq!(r[0].fetch_url,url);assert_eq!(r[0].push_url,url);
    std::fs::write(d.join("included.cfg"),"[custom]\nvalue = included\n").unwrap();
    assert!(git::run(d,&["config","include.path",&d.join("included.cfg").to_string_lossy()]).ok);
    let m=crate::prefs::config_get(Some(d),"local",&["custom.value".into(),"custom.missing".into()]);assert_eq!(m["custom.value"],"included");assert_eq!(m["custom.missing"],"");
    if git::run(d,&["lfs","version"]).ok {
        assert!(git::run(d,&["config","core.hooksPath","custom-hooks"]).ok);assert!(git::run(d,&["lfs","install","--local"]).ok);
        assert!(crate::manage::lfs_info(d).enabled);
    }
}

#[test]
fn finder_preserves_unicode_names_and_blame_supports_sha256() {
    let f=fixture("gitcraft-finder-name-");let d=f.path();let name="café file.txt";
    std::fs::write(d.join(name),"unicode").unwrap();assert!(git::run(d,&["add","--",name]).ok);
    assert!(crate::files::tracked_files(d).unwrap().contains(&name.to_owned()));
    let f=tempfile::tempdir().unwrap();let d=f.path();assert!(git::run(d,&["init","-q","--object-format=sha256"]).ok);
    for args in [vec!["config","user.name","SHA256 Test"],vec!["config","user.email","sha@example.test"],vec!["config","commit.gpgsign","false"]] {assert!(git::run(d,&args).ok);}
    std::fs::write(d.join("file.txt"),"one\ntwo\n").unwrap();assert!(git::run(d,&["add","."]).ok);assert!(git::run(d,&["commit","-qm","sha256"]).ok);
    let rows=crate::files::blame(d,"file.txt",None,true).unwrap();assert_eq!(rows.len(),2);assert_eq!(rows[0].sha.len(),64);assert_eq!(rows[0].author,"SHA256 Test");
}

#[test]
fn first_push_uses_the_configured_remote_and_simple_push_follows_the_upstream() {
    let f = fixture("push-dest");
    let d = f.path();
    let origin = tempfile::tempdir().unwrap();
    let fork = tempfile::tempdir().unwrap();
    for (name, remote) in [("origin",&origin),("fork",&fork)] {
        assert!(git::run(remote.path(), &["init","-q","--bare"]).ok);
        assert!(git::run(d,&["remote","add",name,&remote.path().to_string_lossy()]).ok);
    }
    let engine = Engine::default();
    let push = || engine.perform(&d.to_string_lossy(), Action::Push {force:false,lease:None,review:None});
    git::run(d,&["config","remote.pushDefault","fork"]);
    let result = push();
    assert!(result.ok,"{}",result.message);
    assert_eq!(git::run(fork.path(),&["rev-parse","refs/heads/main"]).stdout.trim(),head(d));
    git::run(d,&["branch","other"]);
    git::run(d,&["config","branch.other.pushRemote","origin"]);
    let result = engine.perform(&d.to_string_lossy(),Action::PushBranch {branch:"other".into()});
    assert!(result.ok,"{}",result.message);
    assert_eq!(git::run(origin.path(),&["rev-parse","refs/heads/other"]).stdout.trim(),head(d));
    git::run(d,&["branch","-m","local"]);
    git::run(d,&["config","push.default","simple"]);
    git::run(d,&["commit","--allow-empty","-qm","local work"]);
    let result = push();
    assert!(result.ok,"{}",result.message);
    assert_eq!(git::run(fork.path(),&["rev-parse","refs/heads/main"]).stdout.trim(),head(d));
    git::run(d,&["update-ref","-d","refs/remotes/fork/main"]);
    let result = engine.perform(&d.to_string_lossy(),Action::Pull {mode:"merge".into(),autostash:None});
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(d, &["rev-parse", "refs/remotes/fork/main"]).stdout.trim(), head(d));

    let before = head(d);
    assert!(git::run(fork.path(), &["update-ref", "refs/heads/other", &before]).ok);
    assert!(git::run(d, &["config", "--add", "branch.local.merge", "refs/heads/other"]).ok);
    assert!(git::run(d, &["commit", "--allow-empty", "-qm", "ambiguous"]).ok);
    assert!(!push().ok);
    assert!(!engine.perform(&d.to_string_lossy(), Action::PushBranch { branch: "local".into() }).ok);
    for name in ["refs/heads/main", "refs/heads/other"] {
        assert_eq!(git::run(fork.path(), &["rev-parse", name]).stdout.trim(), before);
    }
    for upstream in ["", "fork/main"] {
        let reset = engine.perform(&d.to_string_lossy(), Action::SetUpstream { branch: "local".into(), upstream: upstream.into() });
        assert!(reset.ok, "{}", reset.message);
    }
    assert_eq!(git::run(d, &["config", "--get-all", "branch.local.merge"]).stdout.trim(), "refs/heads/main");
    assert!(git::run(fork.path(), &["update-ref", "-d", "refs/heads/main"]).ok);
    let result = engine.perform(&d.to_string_lossy(), Action::Pull { mode: "merge".into(), autostash: None });
    assert!(!result.ok && result.message.contains("fork/main"),"{}",result.message);
}

#[test]
fn first_push_qualifies_a_branch_that_shares_its_name_with_a_tag() {
    let f=fixture("gitcraft-push-tag-");let remote=tempfile::tempdir().unwrap();let d=f.path();assert!(git::run(remote.path(),&["init","--bare","-q"]).ok);
    assert!(git::run(d,&["tag","main"]).ok);assert!(git::run(d,&["remote","add","origin",&remote.path().to_string_lossy()]).ok);
    let result=Engine::default().perform(&d.to_string_lossy(),Action::Push {force:false,lease:None,review:None});assert!(result.ok,"{}",result.message);
    assert_eq!(git::run(remote.path(),&["rev-parse","refs/heads/main"]).stdout.trim(),head(d));
    assert!(!git::run(remote.path(),&["show-ref","--verify","refs/tags/main"]).ok);
}

#[test]
fn cancelling_a_job_kills_its_helper_before_it_can_write() {
    use std::sync::{Arc,mpsc};use std::time::Duration;
    let f=fixture("gitcraft-cancel-helper-");let d=f.path().to_owned();let jobs=Arc::new(crate::jobs::Jobs::default());let (tx,rx)=mpsc::channel();
    jobs.set_listener(Arc::new(move |_,text,_| {if text.contains("helper-ready") {let _=tx.send(());}}));
    let runner=jobs.clone();let thread=std::thread::spawn(move || runner.run("helper",&d,&["-c","alias.audit-helper=!echo helper-ready >&2; sleep 3; echo leaked > cancelled-marker","audit-helper"]));
    rx.recv_timeout(Duration::from_secs(10)).unwrap();assert!(jobs.cancel("helper"));let result=thread.join().unwrap();assert!(!result.ok);
    std::thread::sleep(Duration::from_secs(4));assert!(!f.path().join("cancelled-marker").exists());
}


#[test]
fn gitflow_retry_finishes_after_the_develop_conflict_without_retagging() {
    let f=fixture("gitcraft-gitflow-retry-");let d=f.path();
    let cfg=crate::manage::GitflowConfig {master:"main".into(),develop:"develop".into(),feature:"feature/".into(),release:"release/".into(),hotfix:"hotfix/".into(),versiontag:"v".into(),initialized:true};
    assert!(crate::manage::gitflow_init(d,&cfg,&|a|git::run(d,a)).ok);
    assert!(git::run(d,&["checkout","develop"]).ok);std::fs::write(d.join("file.txt"),"develop\n").unwrap();assert!(git::run(d,&["commit","-qam","develop"]).ok);
    assert!(git::run(d,&["checkout","-qb","release/1","main"]).ok);std::fs::write(d.join("file.txt"),"release\n").unwrap();assert!(git::run(d,&["commit","-qam","release"]).ok);
    let engine = Engine::default();
    let repo = d.to_string_lossy();
    let action = |reviewed| Action::GitflowFinish { kind: "release".into(), name: "1".into(), keep: false, tag_message: "release".into(), reviewed: Some(reviewed) };
    let initial = crate::manage::preview_gitflow_finish(d, "release", "1").unwrap();
    assert_eq!(initial.targets.iter().map(|target| target.branch.as_str()).collect::<Vec<_>>(), ["main", "develop"]);
    assert_eq!(initial.tag.as_deref(), Some("v1"));
    assert!(initial.existing_tag_commit.is_none());
    assert!(git::run(d, &["commit", "--allow-empty", "-qm", "advance release"]).ok);
    let stale = engine.perform(&repo, action(initial));
    assert!(!stale.ok && stale.message.contains("changed after review"));
    assert!(!git::run(d, &["rev-parse", "--verify", "refs/tags/v1"]).ok);
    let first = engine.perform(&repo, action(crate::manage::preview_gitflow_finish(d, "release", "1").unwrap()));
    assert!(!first.ok);
    assert!(d.join(".git/MERGE_HEAD").exists());
    let tag=git::run(d,&["rev-parse","refs/tags/v1"]).stdout;
    std::fs::write(d.join("file.txt"),"resolved\n").unwrap();assert!(git::run(d,&["add","file.txt"]).ok);assert!(git::run(d,&["commit","-qm","resolved"]).ok);
    let reviewed = crate::manage::preview_gitflow_finish(d, "release", "1").unwrap();
    let tagged = git::run(d, &["rev-parse", "refs/tags/v1^{commit}"]).stdout;
    assert_eq!(reviewed.existing_tag_commit.as_deref(), Some(tagged.trim()));
    let retry = engine.perform(&repo, action(reviewed));
    assert!(retry.ok, "{}", retry.message);
    assert_eq!(git::run(d,&["rev-parse","refs/tags/v1"]).stdout,tag);assert!(!git::run(d,&["show-ref","--verify","refs/heads/release/1"]).ok);
}

#[test]
fn untracked_stash_entries_have_their_own_preview_revision() {
    let f=fixture("gitcraft-stash-preview-");let d=f.path();std::fs::write(d.join("new.txt"),"saved untracked\n").unwrap();
    assert!(git::run(d,&["stash","push","--include-untracked","-qm","external"]).ok);
    let sha=git::run(d,&["rev-parse","stash@{0}"]).stdout.trim().to_owned();let parents=git::run(d,&["show","-s","--format=%P",&sha]).stdout.split_whitespace().map(str::to_owned).collect();
    let c=git::Commit {sha,parents,author:String::new(),email:String::new(),time:0,summary:String::new(),body:String::new()};
    let files=git::commit_file_entries(d,&c);let file=files.iter().find(|f|f.change.path=="new.txt").unwrap();assert_eq!(file.change.status,'A');
    let revision=file.storage.as_ref().unwrap();let preview=crate::files::versions(d,&git::DiffSource::Commit(revision.clone()),"new.txt",None,false);
    assert_eq!(preview.new.unwrap().replace("\r\n","\n"),"saved untracked\n");assert!(preview.old.unwrap_or_default().is_empty());
}

#[test]
fn unborn_patch_exports_working_edits_relative_to_the_empty_tree() {
    let f=tempfile::tempdir().unwrap();let d=f.path();assert!(git::run(d,&["init","-q"]).ok);
    std::fs::write(d.join("new.txt"),"v1\n").unwrap();assert!(git::run(d,&["add","new.txt"]).ok);std::fs::write(d.join("new.txt"),"v2\n").unwrap();
    let patch=String::from_utf8(crate::extras::make_patch(d,&[]).unwrap()).unwrap();assert!(patch.contains("+v2"));assert!(!patch.contains("+v1"));assert!(!git::run(d,&["rev-parse","--verify","HEAD"]).ok);
}

#[test]
fn selected_ssh_keys_are_passed_as_literal_shell_arguments() {
    let f=fixture("gitcraft-ssh-literal-");let d=f.path();
    let key="C:/keys/key$(printf EXPANDED)`echo BAD`' spaced";
    let settings=crate::prefs::RuntimeSettings {ssh_use_agent:false,ssh_private_key:key.into(),..Default::default()};
    let command=crate::prefs::ssh_command(&settings).unwrap();
    let alias=format!("alias.audit-key=!f() {{ printf '%s\\n' \"$@\"; }}; {}",command.replacen("ssh ","f ",1));
    let output=git::run(d,&["-c",&alias,"audit-key"]);assert!(output.ok,"{}",output.message());
    assert_eq!(output.stdout.lines().nth(1),Some(key));
}


#[test]
fn legacy_partial_patches_are_rejected_without_altering_file_or_index_bytes() {
    let f=fixture("gitcraft-legacy-patch-");let d=f.path();let index=git::git_cmd(d).args(["show",":file.txt"]).output().unwrap().stdout;
    let bytes=b"base\ncaf\xe9\n".to_vec();std::fs::write(d.join("file.txt"),&bytes).unwrap();
    assert!(crate::files::apply_part(d,"file.txt",false,crate::files::PatchOp::Stage,0,None).is_err());
    assert!(crate::files::apply_part(d,"file.txt",false,crate::files::PatchOp::Discard,0,None).is_err());
    let patch = crate::extras::make_patch(d, &[]).unwrap();
    assert!(patch.windows(6).any(|part| part == b"+caf\xe9\n"));
    assert_eq!(git::git_cmd(d).args(["show",":file.txt"]).output().unwrap().stdout,index);
    assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),bytes);
    assert!(git::run(d,&["add","file.txt"]).ok);
    assert_eq!(git::git_cmd(d).args(["show",":file.txt"]).output().unwrap().stdout,bytes);
    assert!(crate::files::apply_part(d,"file.txt",false,crate::files::PatchOp::Unstage,0,None).is_err());
}

#[test]
fn fork_pull_request_checkout_never_uses_a_same_named_local_branch() {
    let base=fixture("gitcraft-pr-base-");let source=fixture("gitcraft-pr-fork-");let d=base.path();let fork=source.path();
    std::fs::write(fork.join("fork.txt"),"fork only").unwrap();assert!(git::run(fork,&["add","fork.txt"]).ok);assert!(git::run(fork,&["commit","-qm","fork"]).ok);
    let expected=head(fork);let local=head(d);let e=Engine::default();
    assert!(e.perform(&d.to_string_lossy(),Action::CheckoutPullRequest {url:fork.to_string_lossy().into_owned(),reference:"refs/heads/main".into(),expected:expected.clone()}).ok);
    assert_eq!(head(d),expected);assert_eq!(git::run(d,&["rev-parse","refs/heads/main"]).stdout.trim(),local);assert!(d.join("fork.txt").exists());
    assert!(e.perform(&d.to_string_lossy(),Action::Undo).ok);assert_eq!(head(d),local);
    assert!(!e.perform(&d.to_string_lossy(),Action::CheckoutPullRequest {url:fork.to_string_lossy().into_owned(),reference:"refs/heads/main".into(),expected:local.clone()}).ok);assert_eq!(head(d),local);
}

#[test]
fn sparse_patterns_accept_root_and_nested_files() {
    let source=fixture("gitcraft-sparse-source-");let d=source.path();std::fs::create_dir(d.join("nested")).unwrap();std::fs::write(d.join("nested/only.txt"),"nested").unwrap();std::fs::write(d.join("README.md"),"readme").unwrap();
    assert!(git::run(d,&["add","."]).ok);assert!(git::run(d,&["commit","-qm","files"]).ok);
    assert!(git::run(d,&["sparse-checkout","set","--no-cone","--","/README.md","/nested/only.txt"]).ok);
    assert!(d.join("README.md").exists());assert!(d.join("nested/only.txt").exists());assert!(!d.join("file.txt").exists());
}

#[test]
fn selected_gpg_program_and_fingerprints_are_discovered_together() {
    let f=fixture("gitcraft-configured-gpg-");let d=f.path();
    let fingerprint="123456789012345678901234ABCDEF0123456789";
    let output=format!("sec:u:4096:1:ABCDEF0123456789:0:0:::::scSC:\nfpr:::::::::{fingerprint}:\nuid:::::::::Configured User:\n");
    #[cfg(windows)] let program={let p=d.join("configured-gpg.cmd");let script=format!("@echo off\r\n{}\r\nexit /b 0\r\n",output.lines().map(|l|format!("echo {l}")).collect::<Vec<_>>().join("\r\n"));std::fs::write(&p,script).unwrap();p};
    #[cfg(unix)] let program={use std::os::unix::fs::PermissionsExt;let p=d.join("configured-gpg");std::fs::write(&p,format!("#!/bin/sh\ncat <<'END'\n{output}END\n")).unwrap();std::fs::set_permissions(&p,std::fs::Permissions::from_mode(0o700)).unwrap();p};
    assert!(git::run(d,&["config","gpg.program",&program.to_string_lossy()]).ok);
    let account=crate::accounts::info(d);assert!(account.gpg);assert_eq!(account.gpg_keys.len(),1);assert_eq!(account.gpg_keys[0].fingerprint,fingerprint);assert_eq!(account.gpg_keys[0].id,"ABCDEF0123456789");
}

#[test]
fn activity_log_transfers_nothing_when_the_version_is_unchanged() {
    let e=Engine::default();let f=fixture("gitcraft-log-version-");let initial=e.log_snapshot(None).unwrap();assert!(initial.1.is_empty());assert!(e.log_snapshot(Some(initial.0)).is_none());
    assert!(e.git(f.path(),&["--version"]).ok);let updated=e.log_snapshot(Some(initial.0)).unwrap();assert_eq!(updated.1.len(),1);assert_ne!(updated.0,initial.0);assert!(e.log_snapshot(Some(updated.0)).is_none());
}


#[test]
fn commit_control_characters_remain_data_in_all_history_readers() {
    let f=fixture("gitcraft-history-framing-");let d=f.path();let base=head(d);
    let body=format!("Real body\u{1e}{}\u{1f}\u{1f}Invented Author\u{1f}invented@example.test\u{1f}1\u{1f}Invented Subject\u{1f}Invented Body","f".repeat(40));
    std::fs::write(d.join("file.txt"),"changed\n").unwrap();assert!(git::run(d,&["commit","-qam",&format!("Real\u{1f} subject\n\n{body}")]).ok);
    let history=git::load(d,100);assert_eq!(history.commits.len(),2);assert!(history.commits.iter().all(|commit| commit.sha!="f".repeat(40)));assert!(history.commits[0].body.contains(&body));
    let file_history=crate::files::history(d,"file.txt",100).unwrap();assert_eq!(file_history.len(),2);assert_eq!(file_history[0].commit.sha,head(d));assert!(file_history[0].commit.body.contains(&body));
    let plan=crate::rewrite::rebase_commits(d,&base).unwrap();assert_eq!(plan.len(),1);assert!(plan[0].body.contains(&body));
}

#[test]
fn lfs_initialization_failures_preserve_the_created_repository_and_report_recovery() {
    let f=fixture("gitcraft-lfs-init-warning-");let d=f.path();let before=head(d);
    let result=crate::manage::initialize_lfs(d,true,&|args| {assert_eq!(args,["lfs","install","--local"]);git::GitOut::failed("Existing custom pre-push hook")});
    assert_eq!(result.path,d.to_string_lossy());assert!(result.warning.unwrap().contains("Repository created, but Git LFS setup did not finish"));assert_eq!(head(d),before);
    assert!(crate::manage::initialize_lfs(d,false,&|_|panic!("not requested")).warning.is_none());
    assert!(crate::manage::initialize_lfs(d,true,&|_|git::GitOut {ok:true,stdout:String::new(),stderr:String::new()}).warning.is_none());
}

#[test]
fn explicit_utf8_conversion_preserves_unsupported_characters_in_future_saves() {
    let f=fixture("gitcraft-explicit-utf8-");let d=f.path();let bytes=b"caf\xe9\n";
    crate::prefs::set_runtime(crate::prefs::RuntimeSettings {encodings:[(d.to_string_lossy().into_owned(),"windows-1252".into())].into(),ssh_use_agent:true,..Default::default()});
    std::fs::write(d.join("file.txt"),bytes).unwrap();let token=crate::files::content_token(Some(bytes));
    assert!(crate::files::save_checked_mode(d,"file.txt","café 😀\n",Some(&token),false).is_err());assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),bytes);
    crate::files::save_checked_mode(d,"file.txt","café 😀\n",Some(&token),true).unwrap();let converted=std::fs::read(d.join("file.txt")).unwrap();assert!(converted.starts_with(&[0xef,0xbb,0xbf]));
    crate::files::save_checked_mode(d,"file.txt","café 😀 next\n",Some(&crate::files::content_token(Some(&converted))),false).unwrap();
    assert!(std::fs::read_to_string(d.join("file.txt")).unwrap().contains("😀 next"));crate::prefs::set_runtime(crate::prefs::RuntimeSettings {ssh_use_agent:true,..Default::default()});
}

#[test]
fn self_hosted_https_ports_are_distinct_from_ssh_transport_ports() {
    let https=crate::hosting::parse_remote("https://gitlab.example.test:8443/team/repo.git","https://gitlab.example.test:8443").unwrap();assert_eq!(https.host,"gitlab.example.test:8443");
    let ssh=crate::hosting::parse_remote("ssh://git@gitlab.example.test:2222/team/repo.git","https://gitlab.example.test:8443").unwrap();assert_eq!(ssh.web,"https://gitlab.example.test:8443/team/repo");
}


#[test]
fn generated_key_passphrases_use_stdin_for_empty_and_nonempty_values() {
    let folder=tempfile::tempdir().unwrap();let d=folder.path();
    #[cfg(windows)] let program={let path=d.join("fake-gpg.cmd");std::fs::write(&path,"@echo off\r\nif \"%~1\"==\"--list-secret-keys\" goto list\r\necho %* > \"%~dp0arguments.txt\"\r\nset /p synthetic=\r\n> \"%~dp0stdin.txt\" echo %synthetic%\r\nexit /b 0\r\n:list\r\necho fpr:::::::::SYNTHETIC-FINGERPRINT:\r\nexit /b 0\r\n").unwrap();path};
    #[cfg(unix)] let program={use std::os::unix::fs::PermissionsExt;let path=d.join("fake-gpg");std::fs::write(&path,"#!/bin/sh\ndir=$(dirname \"$0\")\nif [ \"$1\" = --list-secret-keys ]; then echo fpr:::::::::SYNTHETIC-FINGERPRINT:; exit 0; fi\nprintf '%s\\n' \"$@\" > \"$dir/arguments.txt\"\nIFS= read -r synthetic\nprintf '%s\\n' \"$synthetic\" > \"$dir/stdin.txt\"\n").unwrap();std::fs::set_permissions(&path,std::fs::Permissions::from_mode(0o700)).unwrap();path};
    for secret in ["","synthetic-passphrase"] {
        assert_eq!(crate::prefs::gpg_generate(&program.to_string_lossy(),"Test","fake@example.test",secret).unwrap(),"SYNTHETIC-FINGERPRINT");
        let args=std::fs::read_to_string(d.join("arguments.txt")).unwrap();assert!(args.contains("--passphrase-fd"));assert!(!args.contains("synthetic-passphrase"));
        let input=std::fs::read_to_string(d.join("stdin.txt")).unwrap();if !secret.is_empty() {assert_eq!(input.trim(),secret);}
    }
}


#[test]
fn discard_redo_detects_changes_between_distinct_non_utf8_bytes() {
    let f=fixture("gitcraft-redo-legacy-");let d=f.path();let e=Engine::default();
    std::fs::write(d.join("file.txt"),b"caf\xe9\n").unwrap();assert!(e.perform(&d.to_string_lossy(),Action::Discard {paths:vec!["file.txt".into()]}).ok);assert!(e.perform(&d.to_string_lossy(),Action::Undo).ok);
    std::fs::write(d.join("file.txt"),b"caf\xe8\n").unwrap();assert!(!e.perform(&d.to_string_lossy(),Action::Redo).ok);assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),b"caf\xe8\n");
}

#[test]
fn reviewed_merge_backups_refuse_changes_while_confirmation_is_open() {
    let f=fixture("gitcraft-orig-review-");let d=f.path();crate::prefs::begin_orig_cleanup(d);
    std::fs::write(d.join("new.orig"),"old backup").unwrap();let candidates=crate::prefs::orig_cleanup_candidates(d);assert_eq!(candidates.len(),1);
    std::fs::write(d.join("new.orig"),"new backup").unwrap();assert!(crate::prefs::delete_orig_selected(d,&candidates).is_err());assert!(d.join("new.orig").exists());
    let current=crate::prefs::orig_cleanup_candidates(d);assert_eq!(crate::prefs::delete_orig_selected(d,&current).unwrap(),vec!["new.orig"]);
}


#[test]
fn escaped_exact_ignore_patterns_match_only_the_named_file_and_directory() {
    let f=fixture("gitcraft-exact-ignore-");let d=f.path();
    for name in ["[ab].txt","a.txt","b.txt"] {std::fs::write(d.join(name),"untracked").unwrap();}
    crate::manage::ignore(d,r"/\[ab\].txt").unwrap();
    assert!(git::run(d,&["check-ignore","--","[ab].txt"]).ok);assert!(!git::run(d,&["check-ignore","--","a.txt","b.txt"]).ok);
    std::fs::create_dir(d.join("[dir]")).unwrap();std::fs::write(d.join("[dir]/inside.txt"),"ignored").unwrap();
    crate::manage::ignore(d,r"/\[dir\]/").unwrap();assert!(git::run(d,&["check-ignore","--","[dir]/inside.txt"]).ok);
}

#[test]
fn conflict_prevention_supports_both_object_formats_and_reports_real_errors() {
    for format in ["sha1", "sha256"] {
        let folder = tempfile::tempdir().unwrap(); let path = folder.path();
        for args in [vec!["init", "-q", "-b", "main", if format == "sha1" { "--object-format=sha1" } else { "--object-format=sha256" }],
            vec!["config", "user.name", "Fixture"], vec!["config", "user.email", "fixture@example.invalid"], vec!["config", "commit.gpgsign", "false"]] {
            assert!(git::run(path, &args).ok);
        }
        std::fs::write(path.join("f.txt"), "base\n").unwrap();
        assert!(git::run(path, &["add", "."]).ok); assert!(git::run(path, &["commit", "-qm", "base"]).ok);
        assert!(git::run(path, &["checkout", "-qb", "side"]).ok);
        std::fs::write(path.join("f.txt"), "side\n").unwrap(); assert!(git::run(path, &["commit", "-qam", "side"]).ok);
        assert!(git::run(path, &["checkout", "-q", "main"]).ok);
        let clean = crate::extras::conflict_check(path, Some("side")); assert!(clean.files.is_empty()); assert!(clean.note.is_none());
        std::fs::write(path.join("f.txt"), "main\n").unwrap(); assert!(git::run(path, &["commit", "-qam", "main"]).ok);
        let conflicts = crate::extras::conflict_check(path, Some("side")); assert_eq!(conflicts.files, vec!["f.txt"]); assert!(conflicts.note.is_none(), "{format}: {:?}", conflicts.note);
        let [current, incoming] = conflicts.revisions.expect("checked tips");
        assert_eq!(current, git::run(path, &["rev-parse", "HEAD"]).stdout.trim());
        assert_eq!(incoming, git::run(path, &["rev-parse", "side"]).stdout.trim());
        assert_eq!(std::fs::read_to_string(path.join("f.txt")).unwrap(), "main\n");
        assert!(git::run(path, &["status", "--porcelain"]).stdout.is_empty());
        let error = crate::extras::conflict_check(path, Some("missing-branch")); assert!(error.files.is_empty()); assert!(error.note.is_some());
        assert_eq!(git::run(path, &["branch", "--show-current"]).stdout.trim(), "main");
    }
}

#[test]
fn textconv_never_enters_partial_mutations_or_working_patch_exports() {
    let folder=fixture("gitcraft-textconv-");let d=folder.path();
    std::fs::write(d.join(".gitattributes"), "file.txt diff=fixture\n").unwrap();
    assert!(git::run(d,&["config","diff.fixture.textconv","sed s/secret/public/g"]).ok);
    std::fs::write(d.join("file.txt"), "base\nsecret\n").unwrap();
    // Prove Git's configured display converter is active in this fixture.
    assert!(git::run(d,&["diff","--textconv","--","file.txt"]).stdout.contains("+public"));
    let shown=git::file_diff_opts(d,&git::DiffSource::Unstaged,"file.txt",false,None,false);
    let raw=git::diff_text_checked(d,&git::DiffSource::Unstaged,"file.txt",None,false).unwrap();
    assert!(raw.contains("+secret"));assert!(!raw.contains("+public"));
    let exported=String::from_utf8(crate::extras::make_patch(d,&[]).unwrap()).unwrap();assert!(exported.contains("+secret"));assert!(!exported.contains("+public"));
    crate::files::apply_part_checked(d,"file.txt",false,crate::files::PatchOp::Stage,0,None,&shown, &git::DiffOptions::default()).unwrap();
    assert_eq!(git::run(d,&["show",":file.txt"]).stdout,"base\nsecret\n");
    assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),b"base\nsecret\n");
    crate::files::apply_part(d,"file.txt",false,crate::files::PatchOp::Unstage,0,None).unwrap();
    assert_eq!(git::run(d,&["show",":file.txt"]).stdout,"base\n");
    crate::files::apply_part(d,"file.txt",false,crate::files::PatchOp::Discard,0,None).unwrap();
    assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),b"base\n");
    let parent=head(d);std::fs::write(d.join("file.txt"),"base\nsecret\n").unwrap();
    assert!(git::run(d,&["add","file.txt"]).ok);assert!(git::run(d,&["commit","-qm","raw bytes"]).ok);
    let committed=head(d);let range=git::diff_text_checked(d,&git::DiffSource::Range(parent.clone(),committed.clone()),"file.txt",None,false).unwrap();assert!(range.contains("+secret"));
    assert!(Engine::default().perform(&d.to_string_lossy(),Action::RevertHunk {options: Default::default(), sha:committed,parent:Some(parent),file:"file.txt".into(),hunk:0,lines:None}).ok);
    assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),b"base\n");
}

#[test]
fn first_ordinary_commit_undo_redo_preserves_index_and_working_files() {
    for clone in [false,true] {
        let folder=tempfile::tempdir().unwrap();let path=folder.path().join("work");
        if clone {
            let remote=folder.path().join("remote.git");assert!(git::run(folder.path(), &["init","--bare","-q",&remote.to_string_lossy()]).ok);
            assert!(git::run(folder.path(), &["clone","-q",&remote.to_string_lossy(),&path.to_string_lossy()]).ok);
        } else {std::fs::create_dir(&path).unwrap();assert!(git::run(&path,&["init","-q"]).ok);}
        for args in [["config","user.name","Fixture"],["config","user.email","fixture@example.invalid"],["config","commit.gpgsign","false"],["config","core.autocrlf","false"]] {assert!(git::run(&path,&args).ok);}
        std::fs::write(path.join("first.txt"),"staged\n").unwrap();assert!(git::run(&path,&["add","first.txt"]).ok);
        let engine=Engine::default();let repo=path.to_string_lossy();
        assert!(engine.perform(&repo,Action::Commit {summary:"first".into(),description:String::new(),amend:false,stage_all:false,skip_hooks:false,strip_comments:false, sign_off: false}).ok);
        let committed=head(&path);let branch=git::run(&path,&["symbolic-ref","HEAD"]).stdout.trim().to_owned();
        std::fs::write(path.join("first.txt"),"later working edit\n").unwrap();
        assert!(engine.undo_info(&repo).undo.is_some());assert!(engine.perform(&repo,Action::Undo).ok);assert!(!git::run(&path,&["rev-parse","--verify","HEAD"]).ok);
        assert_eq!(git::run(&path,&["show",":first.txt"]).stdout,"staged\n");assert_eq!(std::fs::read(path.join("first.txt")).unwrap(),b"later working edit\n");
        assert!(engine.perform(&repo,Action::Redo).ok);assert_eq!(head(&path),committed);
        assert!(git::run(&path,&["checkout","-qb","other"]).ok);assert!(!engine.perform(&repo,Action::Undo).ok);
        assert!(git::run(&path,&["symbolic-ref","HEAD",&branch]).ok);assert!(git::run(&path,&["commit","--allow-empty","-qm","intervening"]).ok);assert!(!engine.perform(&repo,Action::Undo).ok);
    }
}

#[test]
fn literal_file_hunks_never_read_or_stage_a_matching_siblings_content() {
    let folder=fixture("gitcraft-literal-hunks-");let d=folder.path();
    for name in ["[ab].txt","a.txt"] {std::fs::write(d.join(name),"base\n").unwrap();}
    assert!(git::run(d,&["add","."]).ok);assert!(git::run(d,&["commit","-qm","files"]).ok);
    std::fs::write(d.join("[ab].txt"),"base\nselected\n").unwrap();std::fs::write(d.join("a.txt"),"base\nsibling\n").unwrap();
    let raw=git::diff_text_checked(d,&git::DiffSource::Unstaged,"[ab].txt",None,false).unwrap();
    assert_eq!(raw.matches("diff --git ").count(),1);assert!(raw.contains("+selected"));assert!(!raw.contains("+sibling"));
    let multi=format!("{raw}{}",git::diff_text_checked(d,&git::DiffSource::Unstaged,"a.txt",None,false).unwrap());assert!(crate::files::partial_patch(&multi,0,None,false).is_none());
    for lines in [Some(vec![1usize]),None] {
        crate::files::apply_part(d,"[ab].txt",false,crate::files::PatchOp::Stage,0,lines.as_deref()).unwrap();
        assert_eq!(git::run(d,&["show", ":[ab].txt"]).stdout,"base\nselected\n");assert_eq!(git::run(d,&["show",":a.txt"]).stdout,"base\n");
        crate::files::apply_part(d,"[ab].txt",false,crate::files::PatchOp::Unstage,0,None).unwrap();
    }
    let engine=Engine::default();let repo=d.to_string_lossy();assert!(engine.perform(&repo,Action::Stage {paths:vec!["[ab].txt".into()]}).ok);
    assert_eq!(git::run(d,&["show",":a.txt"]).stdout,"base\n");assert!(engine.perform(&repo,Action::Unstage {paths:vec!["[ab].txt".into()]}).ok);
    crate::files::apply_part(d,"[ab].txt",false,crate::files::PatchOp::Discard,0,None).unwrap();assert_eq!(std::fs::read(d.join("[ab].txt")).unwrap(),b"base\n");assert_eq!(std::fs::read(d.join("a.txt")).unwrap(),b"base\nsibling\n");
}

#[test]
fn oversized_clipboard_sources_are_rejected_before_buffering_their_contents() {
    let folder=fixture("gitcraft-copy-bounds-");let d=folder.path();
    let large=std::fs::File::create(d.join("large.bin")).unwrap();large.set_len(64*1024*1024).unwrap();drop(large);
    assert!(crate::files::file_text(d,"large.bin",None).unwrap_err().contains("too large"));
    assert!(git::run(d,&["add","large.bin"]).ok);
    assert!(crate::files::file_text(d,"large.bin",Some(":")).unwrap_err().contains("too large"));
    assert!(git::run(d,&["commit","-qm","large blob"]).ok);
    assert!(crate::files::file_text(d,"large.bin",Some("HEAD")).unwrap_err().contains("too large"));
    assert!(crate::files::file_text(d,"missing",None).is_err());assert!(crate::files::file_text(d,"missing",Some("HEAD")).is_err());
    assert_eq!(crate::files::file_text(d,"file.txt",None).unwrap(),"base\n");
    assert_eq!(crate::files::file_text(d,"file.txt",Some(":")).unwrap(),"base\n");
    assert_eq!(crate::files::file_text(d,"file.txt",Some("HEAD")).unwrap(),"base\n");
}

#[test]
fn selected_lines_preserve_unselected_eof_newlines_on_both_sides() {
    for newline in ["\n","\r\n"] {for old_end in [false,true] {for new_end in [false,true] {
        let folder=fixture("gitcraft-eof-selection-");let d=folder.path();
        let old=format!("A{newline}B{newline}C{}",if old_end {newline} else {""});
        let new=format!("X{newline}B{newline}Y{}",if new_end {newline} else {""});
        std::fs::write(d.join("file.txt"),&old).unwrap();assert!(git::run(d,&["add","file.txt"]).ok);assert!(git::run(d,&["commit","-qm","baseline"]).ok);
        std::fs::write(d.join("file.txt"),&new).unwrap();
        let raw=git::diff_text_checked(d,&git::DiffSource::Unstaged,"file.txt",None,false).unwrap();
        let lines:Vec<_>=raw.split('\n').skip_while(|line|!line.starts_with("@@")).skip(1).enumerate().filter_map(|(i,line)|["-A","+X"].contains(&line.trim_end_matches('\r')).then_some(i)).collect();assert_eq!(lines.len(),2);
        crate::files::apply_part(d,"file.txt",false,crate::files::PatchOp::Stage,0,Some(&lines)).unwrap();
        let expected=format!("X{newline}B{newline}C{}",if old_end {newline} else {""});assert_eq!(git::run(d,&["show",":file.txt"]).stdout.as_bytes(),expected.as_bytes());
        assert!(git::run(d,&["reset","-q","HEAD","--","file.txt"]).ok);
        crate::files::apply_part(d,"file.txt",false,crate::files::PatchOp::Discard,0,Some(&lines)).unwrap();
        let expected=format!("A{newline}B{newline}Y{}",if new_end {newline} else {""});assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),expected.as_bytes());
        std::fs::write(d.join("file.txt"),&new).unwrap();assert!(git::run(d,&["add","file.txt"]).ok);
        crate::files::apply_part(d,"file.txt",false,crate::files::PatchOp::Unstage,0,Some(&lines)).unwrap();assert_eq!(git::run(d,&["show",":file.txt"]).stdout.as_bytes(),expected.as_bytes());
    }}}
}

#[test]
fn signing_booleans_normalize_and_explicit_false_overrides_includes() {
    let folder=fixture("gitcraft-signing-bool-");let d=folder.path();
    let keys=vec!["commit.gpgsign".to_owned(),"tag.gpgSign".to_owned()];
    for (value,expected) in [("true","true"),("yes","true"),("on","true"),("1","true"),("false","false"),("no","false"),("off","false"),("0","false")] {
        for key in &keys {crate::accounts::set(d,"local",key,value).unwrap();}
        let values=crate::prefs::config_get(Some(d),"local",&keys);for key in &keys {assert_eq!(values[key],expected);}
    }
    for key in &keys {crate::accounts::set(d,"local",key,"").unwrap();}
    let include=d.join("included-config");std::fs::write(&include,"[commit]\n gpgsign = yes\n[tag]\n gpgsign = on\n").unwrap();assert!(git::run(d,&["config","include.path",&include.to_string_lossy()]).ok);
    for key in &keys {assert_eq!(crate::prefs::config_get(Some(d),"local",&keys)[key],"true");crate::accounts::set(d,"local",key,"false").unwrap();assert_eq!(git::run(d,&["config","--bool",key]).stdout.trim(),"false");}
}

#[test]
fn credential_usernames_are_literal_protocol_data_not_shell_code() {
    use std::io::Write;
    let folder=tempfile::tempdir().unwrap();
    for user in ["normal@example.test","o'connor@example.test","space name","dollar$NAME","back`tick","semi;colon&pipe|name"] {
        let token="synthetic-token-privacy";let env=git::credential_env(&[("fixture.invalid".into(),user.into(),token.into())]);
        assert!(!env.iter().filter(|(key,_)|key.starts_with("GIT_CONFIG_VALUE_")).any(|(_,value)|value.contains(user)||value.contains(token)));
        let mut child=std::process::Command::new("git").current_dir(folder.path()).args(["credential","fill"])
            .env("GIT_CONFIG_NOSYSTEM","1").env("GIT_CONFIG_GLOBAL",folder.path().join("empty-config")).env("GIT_TERMINAL_PROMPT","0").envs(env)
            .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(b"protocol=https\nhost=fixture.invalid\n\n").unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success());
        let text=String::from_utf8(output.stdout).unwrap();assert!(text.lines().any(|line|line==format!("username={user}")));assert!(text.lines().any(|line|line==format!("password={token}")));
    }
    assert!(git::credential_env(&[("fixture.invalid".into(),"bad\nname".into(),"synthetic".into())]).is_empty());
}

#[test]
fn remote_checkout_requires_the_existing_local_branch_to_track_that_remote() {
    let folder=fixture("gitcraft-remote-identity-");let d=folder.path();let base=head(d);
    assert!(git::run(d,&["checkout","-qb","topic"]).ok);assert!(git::run(d,&["commit","--allow-empty","-qm","local ahead"]).ok);let local=head(d);
    for remote in ["origin","upstream"] {assert!(git::run(d,&["remote","add",remote,&format!("https://{remote}.example.invalid/repo")]).ok);}
    assert!(git::run(d,&["update-ref","refs/remotes/origin/topic",&local]).ok);assert!(git::run(d,&["update-ref","refs/remotes/upstream/topic",&base]).ok);
    assert!(git::run(d,&["branch","--set-upstream-to=origin/topic","topic"]).ok);assert!(git::run(d,&["checkout","-q","main"]).ok);
    let engine=Engine::default();let repo=d.to_string_lossy();
    let rejected=engine.perform(&repo,Action::CheckoutRemote {remote_branch:"upstream/topic".into(), stash_if_needed: false, changes: Default::default() });assert!(!rejected.ok);assert!(rejected.message.contains("does not track"));assert_eq!(head(d),base);
    assert!(git::run(d,&["branch","--unset-upstream","topic"]).ok);assert!(!engine.perform(&repo,Action::CheckoutRemote {remote_branch:"upstream/topic".into(), stash_if_needed: false, changes: Default::default() }).ok);
    assert!(git::run(d,&["branch","--set-upstream-to=upstream/topic","topic"]).ok);assert!(engine.perform(&repo,Action::CheckoutRemote {remote_branch:"upstream/topic".into(), stash_if_needed: false, changes: Default::default() }).ok);assert_eq!(head(d),local);
    assert_eq!(git::run(d,&["rev-parse","--symbolic-full-name","topic@{upstream}"]).stdout.trim(),"refs/remotes/upstream/topic");
}

#[test]
fn deleting_a_branch_and_its_remote_spares_the_default_branch_and_a_changed_upstream() {
    let folder=fixture("gitcraft-delete-both-");let d=folder.path();let bare=folder.path().join("remote.git");
    assert!(git::run(d,&["init","--bare","-q",&bare.to_string_lossy()]).ok);assert!(git::run(d,&["remote","add","origin",&bare.to_string_lossy()]).ok);
    assert!(git::run(d,&["push","-qu","origin","main"]).ok);
    // A hosted remote's HEAD names an existing branch; a fresh bare repository's may be unborn, which Git versions report differently.
    assert!(git::run(d,&["--git-dir",&bare.to_string_lossy(),"symbolic-ref","HEAD","refs/heads/main"]).ok);
    for b in ["topic","trunk","moved","fork/x"] {assert!(git::run(d,&["branch",b]).ok);assert!(git::run(d,&["push","-qu","origin",b]).ok);}
    let remote_has=|b:&str| git::run(d,&["--git-dir",&bare.to_string_lossy(),"rev-parse","--verify",&format!("refs/heads/{b}")]).ok;
    let local_has=|b:&str| git::run(d,&["rev-parse","--verify",&format!("refs/heads/{b}")]).ok;
    let engine=Engine::default();let repo=d.to_string_lossy();
    let both=|name:&str,remote:&str| engine.perform(&repo,Action::DeleteBranchAndRemote {name:name.into(),remote_branch:remote.into()});
    let r=both("topic","origin/topic");assert!(r.ok,"{}",r.message);assert!(!local_has("topic")&&!remote_has("topic"));
    assert!(!git::run(d,&["rev-parse","--verify","refs/remotes/origin/topic"]).ok);
    // The remote's own default branch is never deleted, even when the clone's origin/HEAD is stale.
    assert!(git::run(d,&["--git-dir",&bare.to_string_lossy(),"symbolic-ref","HEAD","refs/heads/trunk"]).ok);
    assert!(git::run(d,&["symbolic-ref","refs/remotes/origin/HEAD","refs/remotes/origin/main"]).ok);
    let r=both("trunk","origin/trunk");assert!(!r.ok&&r.message.contains("default branch"),"{}",r.message);assert!(local_has("trunk")&&remote_has("trunk"));
    // An upstream that changed after the menu was shown deletes nothing.
    assert!(git::run(d,&["branch","--set-upstream-to=origin/main","moved"]).ok);
    let r=both("moved","origin/moved");assert!(!r.ok&&r.message.contains("upstream changed"),"{}",r.message);assert!(local_has("moved")&&remote_has("moved"));
    // Overlapping remote names: origin's fork/x is deleted, not x on a remote named origin/fork.
    let other=folder.path().join("other.git");assert!(git::run(d,&["init","--bare","-q",&other.to_string_lossy()]).ok);
    // Newer Git refuses `remote add` for a name overlapping origin's tracking refs, so configure it directly, as an older Git or a hand edit leaves it.
    assert!(git::run(d,&["config","remote.origin/fork.url",&other.to_string_lossy()]).ok);assert!(git::run(d,&["push","-q",&other.to_string_lossy(),"main:refs/heads/x"]).ok);
    let r=both("fork/x","origin/fork/x");assert!(r.ok,"{}",r.message);assert!(!local_has("fork/x")&&!remote_has("fork/x"));
    assert!(git::run(d,&["--git-dir",&other.to_string_lossy(),"rev-parse","--verify","refs/heads/x"]).ok);
    // Several merge entries, several push addresses, or a remote without a default branch: nothing is deleted.
    for b in ["twice","pushed","headless"] {assert!(git::run(d,&["branch",b]).ok);assert!(git::run(d,&["push","-qu","origin",b]).ok);}
    assert!(git::run(d,&["config","--add","branch.twice.merge","refs/heads/topic"]).ok);
    let r=both("twice","origin/twice");assert!(!r.ok&&r.message.contains("several entries"),"{}",r.message);assert!(local_has("twice")&&remote_has("twice"));
    assert!(git::run(d,&["config","--add","remote.origin.pushurl",&bare.to_string_lossy()]).ok);assert!(git::run(d,&["config","--add","remote.origin.pushurl",&other.to_string_lossy()]).ok);
    let r=both("pushed","origin/pushed");assert!(!r.ok&&r.message.contains("several or no addresses"),"{}",r.message);assert!(local_has("pushed")&&remote_has("pushed"));
    assert!(git::run(d,&["config","--unset-all","remote.origin.pushurl"]).ok);
    let tip=git::run(d,&["rev-parse","HEAD"]).stdout.trim().to_string();assert!(git::run(d,&["--git-dir",&bare.to_string_lossy(),"update-ref","--no-deref","HEAD",&tip]).ok);
    let r=both("headless","origin/headless");assert!(!r.ok&&r.message.contains("default branch"),"{}",r.message);assert!(local_has("headless")&&remote_has("headless"));
}

#[test]
fn remote_checkout_preserves_nested_branch_under_slash_remote() {
    let folder = fixture("gitcraft-slash-remote-");
    let dir = folder.path();
    let engine = Engine::default();
    let run = |args: &[&str]| {
        let out = git::run(dir, args);
        assert!(out.ok, "{}", out.message());
        out.stdout
    };
    run(&["remote", "add", "team/alice", "."]);
    run(&["update-ref", "refs/remotes/team/alice/feature/ui", "HEAD"]);
    let checkout = || Action::CheckoutRemote { remote_branch: "team/alice/feature/ui".into(), stash_if_needed: false, changes: Default::default() };
    let result = engine.perform(&dir.to_string_lossy(), checkout());
    assert!(result.ok, "{}", result.message);
    assert_eq!(run(&["branch", "--show-current"]).trim(), "feature/ui");
    assert_eq!(run(&["config", "branch.feature/ui.remote"]).trim(), "team/alice");
    assert_eq!(run(&["config", "branch.feature/ui.merge"]).trim(), "refs/heads/feature/ui");

    run(&["switch", "-q", "main"]);
    let other = tempfile::tempdir().unwrap();
    let linked = other.path().join("linked");
    run(&["worktree", "add", "-q", linked.to_str().unwrap(), "feature/ui"]);
    // Simulate an existing overlapping configuration. Newer Git versions reject
    // creating this layout with "remote add", but still read it from config.
    run(&["config", "remote.team.url", "."]);
    let existing = engine.checkout_worktree(dir, &checkout()).unwrap();
    assert_eq!(Path::new(&existing).canonicalize().unwrap(), linked.canonicalize().unwrap());
}

#[test]
fn remote_checkout_links_an_untracked_same_named_branch_that_can_fast_forward() {
    // A branch pushed by URL has no upstream; checking out its remote branch links and fast-forwards it.
    let folder=fixture("gitcraft-remote-link-");let d=folder.path();
    assert!(git::run(d,&["remote","add","origin","https://origin.example.invalid/repo"]).ok);
    assert!(git::run(d,&["checkout","-qb","topic"]).ok);let local=head(d);
    assert!(git::run(d,&["commit","--allow-empty","-qm","remote ahead"]).ok);let remote=head(d);
    assert!(git::run(d,&["update-ref","refs/remotes/origin/topic",&remote]).ok);assert!(git::run(d,&["reset","-q","--hard",&local]).ok);
    assert!(git::run(d,&["checkout","-q","main"]).ok);assert!(!git::run(d,&["rev-parse","--verify","topic@{upstream}"]).ok);
    let result=Engine::default().perform(&d.to_string_lossy(),Action::CheckoutRemote {remote_branch:"origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(result.ok && result.message.contains("Linked topic to origin/topic"),"{}",result.message);
    assert_eq!(head(d),remote);
    assert_eq!(git::run(d,&["rev-parse","--symbolic-full-name","topic@{upstream}"]).stdout.trim(),"refs/remotes/origin/topic");
}

#[test]
fn remote_checkout_does_not_link_a_configured_busy_or_failed_same_named_branch() {
    let setup=|label: &str|{
        let folder=fixture(label);let d=folder.path();
        assert!(git::run(d,&["remote","add","origin","https://origin.example.invalid/repo"]).ok);
        assert!(git::run(d,&["branch","topic"]).ok);
        std::fs::write(d.join("file.txt"),"remote\n").unwrap();
        assert!(git::run(d,&["commit","-qam","remote ahead"]).ok);let remote=head(d);
        assert!(git::run(d,&["update-ref","refs/remotes/origin/topic",&remote]).ok);assert!(git::run(d,&["reset","-q","--hard","HEAD~1"]).ok);
        folder
    };
    let checkout=|d: &Path|Engine::default().perform(&d.to_string_lossy(),Action::CheckoutRemote {remote_branch:"origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    let merge=|d: &Path|git::run(d,&["config","--get","branch.topic.merge"]);
    // A configured remote, or a present but empty merge key, is a choice the user made.
    for (key,value) in [("branch.topic.remote","origin"),("branch.topic.merge","")] {
        let folder=setup("gitcraft-remote-link-configured-");let d=folder.path();
        assert!(git::run(d,&["config",key,value]).ok);
        let result=checkout(d);
        assert!(!result.ok && result.message.contains("does not track"),"{key}: {}",result.message);
        assert_eq!(current_branch(d),"main");
        assert_eq!(git::run(d,&["config","--get",key]).stdout.trim(),value);
    }
    // A branch checked out in another worktree is not linked.
    let folder=setup("gitcraft-remote-link-worktree-");let d=folder.path();
    let other=d.join("other-worktree");
    assert!(git::run(d,&["worktree","add","-q",&other.to_string_lossy(),"topic"]).ok);
    assert!(!checkout(d).ok);
    assert!(!merge(d).ok);
    // A checkout that fails leaves the branch unlinked.
    let folder=setup("gitcraft-remote-link-failed-");let d=folder.path();
    std::fs::write(d.join("file.txt"),"local edit\n").unwrap();
    let result=checkout(d);
    assert!(!result.ok,"{}",result.message);
    assert!(!merge(d).ok,"{}",result.message);
}

/// A fixture with `topic` tracking `origin/topic`, where the remote branch moved on by `remote_commits` commits that edit `file.txt`.
fn tracked_topic_behind(label: &str, remote_commits: usize) -> (tempfile::TempDir, String, String) {
    let folder = fixture(label); let d = folder.path();
    assert!(git::run(d, &["remote", "add", "origin", "https://origin.example.invalid/repo"]).ok);
    assert!(git::run(d, &["checkout", "-qb", "topic"]).ok);
    let local = head(d);
    assert!(git::run(d, &["update-ref", "refs/remotes/origin/topic", &local]).ok);
    assert!(git::run(d, &["branch", "--set-upstream-to=origin/topic", "topic"]).ok);
    assert!(git::run(d, &["checkout", "-qb", "scratch"]).ok);
    for number in 0..remote_commits {
        std::fs::write(d.join("file.txt"), format!("remote {number}\n")).unwrap();
        assert!(git::run(d, &["commit", "-qam", &format!("remote {number}")]).ok);
    }
    let remote = head(d);
    assert!(git::run(d, &["update-ref", "refs/remotes/origin/topic", &remote]).ok);
    assert!(git::run(d, &["checkout", "-q", "main"]).ok);
    assert!(git::run(d, &["branch", "-D", "scratch"]).ok);
    (folder, local, remote)
}

fn current_branch(path: &Path) -> String { git::run(path, &["symbolic-ref", "--short", "-q", "HEAD"]).stdout.trim().to_owned() }

#[test]
fn branch_checkout_asks_before_moving_or_stashing_local_changes() {
    use crate::actions::CheckoutChanges;

    let (folder, base, newer) = tracked_topic_behind("gitcraft-checkout-choices-", 1);
    let d = folder.path();
    assert!(git::run(d, &["branch", "newer", &newer]).ok);
    std::fs::write(d.join("added.txt"), "staged version\n").unwrap();
    assert!(git::run(d, &["add", "added.txt"]).ok);
    std::fs::write(d.join("added.txt"), "unstaged version\n").unwrap();
    std::fs::write(d.join("scratch.txt"), "untracked work\n").unwrap();
    let engine = Engine::default();
    let repo = d.to_string_lossy();
    let checkout = |target: &str, changes| engine.perform(&repo, Action::Checkout { target: target.into(), changes, branch: true });
    let ask = checkout("newer", CheckoutChanges::Ask);
    assert!(!ask.ok && ask.message.starts_with("Choose how to handle"), "{}", ask.message);
    assert_eq!(current_branch(d), "main");
    assert_eq!(head(d), base);
    assert!(git::run(d, &["stash", "list"]).stdout.is_empty());

    let carry = checkout("newer", CheckoutChanges::Carry);
    assert!(carry.ok, "{}", carry.message);
    assert_eq!(current_branch(d), "newer");
    assert_eq!(git::run(d, &["show", ":added.txt"]).stdout.trim(), "staged version");
    assert_eq!(std::fs::read_to_string(d.join("added.txt")).unwrap().trim(), "unstaged version");
    assert_eq!(std::fs::read_to_string(d.join("scratch.txt")).unwrap().trim(), "untracked work");

    std::fs::write(d.join("file.txt"), "overlapping edit\n").unwrap();
    let blocked = checkout("main", CheckoutChanges::Carry);
    assert!(!blocked.ok && blocked.message.starts_with("Local changes block this checkout."), "{}", blocked.message);
    assert_eq!(head(d), newer);
    assert!(git::run(d, &["stash", "list"]).stdout.is_empty());

    let stash = checkout("main", CheckoutChanges::Stash);
    assert!(stash.ok && stash.message.contains("saved in the stash"), "{}", stash.message);
    assert_eq!(current_branch(d), "main");
    assert_eq!(head(d), base);
    assert!(git::run(d, &["status", "--porcelain"]).stdout.is_empty());
    for (revision, content) in [("stash@{0}:file.txt", "overlapping edit"), ("stash@{0}:added.txt", "unstaged version"),
        ("stash@{0}^2:added.txt", "staged version"), ("stash@{0}^3:scratch.txt", "untracked work")] {
        assert_eq!(git::run(d, &["show", revision]).stdout.trim(), content);
    }
    let saved = git::run(d, &["rev-parse", "refs/stash"]).stdout.trim().to_owned();
    let conflict = engine.perform(&repo, Action::StashPop { index: 0, expected: Some(saved.clone()), without_index: true });
    assert!(!conflict.ok && !git::run(d, &["ls-files", "--unmerged"]).stdout.is_empty(), "{}", conflict.message);
    assert_eq!(git::run(d, &["rev-parse", "refs/stash"]).stdout.trim(), saved, "A conflicted pop must keep the checkout stash");
}

#[test]
fn branch_checkout_discards_only_after_validating_the_target_and_can_restore_edits() {
    use crate::actions::CheckoutChanges;

    let (folder, base, newer) = tracked_topic_behind("gitcraft-checkout-discard-", 1);
    let d = folder.path();
    assert!(git::run(d, &["branch", "newer", &newer]).ok);
    std::fs::write(d.join("file.txt"), "staged version\n").unwrap();
    assert!(git::run(d, &["add", "file.txt"]).ok);
    std::fs::write(d.join("file.txt"), "unstaged version\n").unwrap();
    std::fs::write(d.join("scratch.txt"), "untracked work\n").unwrap();
    let engine = Engine::default();
    let repo = d.to_string_lossy();
    let discard_and_switch = |target: &str| {
        engine.perform(&repo, Action::Checkout { target: target.into(), changes: CheckoutChanges::Discard(crate::actions::discard_snapshot(d, None).unwrap()), branch: true })
    };

    let original_status = git::run(d, &["status", "--porcelain"]).stdout;
    assert!(!discard_and_switch("missing-branch").ok);
    assert_eq!(head(d), base);
    assert_eq!(git::run(d, &["status", "--porcelain"]).stdout, original_status);
    let switched = discard_and_switch("newer");
    assert!(switched.ok, "{}", switched.message);
    assert_eq!(current_branch(d), "newer");
    assert_eq!(head(d), newer);
    assert!(git::run(d, &["status", "--porcelain"]).stdout.is_empty());
    assert!(git::run(d, &["stash", "list"]).stdout.is_empty());

    let undo_switch = engine.perform(&repo, Action::Undo);
    assert!(undo_switch.ok, "{}", undo_switch.message);
    assert_eq!(current_branch(d), "main");
    let undo_discard = engine.perform(&repo, Action::Undo);
    assert!(undo_discard.ok, "{}", undo_discard.message);
    assert_eq!(git::run(d, &["status", "--porcelain"]).stdout, original_status);
    assert_eq!(git::run(d, &["show", ":file.txt"]).stdout.trim(), "staged version");
    assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap().trim(), "unstaged version");
    assert_eq!(std::fs::read_to_string(d.join("scratch.txt")).unwrap().trim(), "untracked work");
}

#[test]
fn changing_to_a_remote_tracking_branch_can_leave_compatible_edits_in_a_stash() {
    use crate::actions::CheckoutChanges;

    let (folder, base, newer) = tracked_topic_behind("gitcraft-remote-choices-", 1);
    let d = folder.path();
    std::fs::write(d.join("scratch.txt"), "untracked work\n").unwrap();
    std::fs::write(d.join("staged.txt"), "staged work\n").unwrap();
    assert!(git::run(d, &["add", "staged.txt"]).ok);
    std::fs::write(d.join("staged.txt"), "additional working edits\n").unwrap();
    let engine = Engine::default();
    let repo = d.to_string_lossy();
    let checkout = |changes| engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes });
    let ask = checkout(CheckoutChanges::Ask);
    assert!(!ask.ok && ask.message.starts_with("Choose how to handle"), "{}", ask.message);
    assert_eq!(current_branch(d), "main");
    assert_eq!(head(d), base);
    assert!(d.join("scratch.txt").exists());
    let stashed = checkout(CheckoutChanges::Stash);
    assert!(stashed.ok && stashed.message.contains("saved in the stash"), "{}", stashed.message);
    assert_eq!(current_branch(d), "topic");
    assert_eq!(head(d), newer);
    assert!(!d.join("scratch.txt").exists());
    assert_eq!(git::run(d, &["show", "stash@{0}^3:scratch.txt"]).stdout.trim(), "untracked work");
    let saved = git::run(d, &["rev-parse", "refs/stash"]).stdout.trim().to_owned();
    let restored = engine.perform(&repo, Action::StashPop { index: 0, expected: Some(saved), without_index: false });
    assert!(restored.ok, "{}", restored.message);
    assert_eq!(std::fs::read_to_string(d.join("scratch.txt")).unwrap().trim(), "untracked work");
    assert_eq!(git::run(d, &["show", ":staged.txt"]).stdout.trim(), "staged work");
    assert_eq!(std::fs::read_to_string(d.join("staged.txt")).unwrap().trim(), "additional working edits");
    assert!(git::run(d, &["stash", "list"]).stdout.is_empty());
}

#[test]
fn double_clicking_a_newer_remote_branch_fast_forwards_the_tracking_branch() {
    let (folder, local, remote) = tracked_topic_behind("gitcraft-remote-ff-", 2); let d = folder.path();
    let engine = Engine::default(); let repo = d.to_string_lossy();
    let result = engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(result.ok, "{}", result.message); assert!(result.message.contains("fast-forwarded"), "{}", result.message);
    assert_eq!(current_branch(d), "topic"); assert_eq!(head(d), remote);
    assert_eq!(git::run(d, &["rev-parse", "refs/heads/topic"]).stdout.trim(), remote);
    assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap().replace("\r\n", "\n"), "remote 1\n");
    assert_eq!(git::run(d, &["rev-list", "--merges", "--count", "main..topic"]).stdout.trim(), "0");
    // Undo reverses the fast-forward first, then the switch.
    assert!(engine.perform(&repo, Action::Undo).ok); assert_eq!(current_branch(d), "topic"); assert_eq!(head(d), local);
    assert!(engine.perform(&repo, Action::Undo).ok); assert_eq!(current_branch(d), "main");
}

#[test]
fn double_clicking_the_remote_of_the_current_branch_fast_forwards_it_in_place() {
    let (folder, local, remote) = tracked_topic_behind("gitcraft-remote-ff-current-", 1); let d = folder.path();
    assert!(git::run(d, &["checkout", "-q", "topic"]).ok); assert_eq!(head(d), local);
    let engine = Engine::default(); let repo = d.to_string_lossy();
    let result = engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(result.ok, "{}", result.message); assert_eq!(current_branch(d), "topic"); assert_eq!(head(d), remote);
    // Already level: nothing moves and nothing is recorded to undo.
    let again = engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(again.ok && again.message.contains("already up to date"), "{}", again.message); assert_eq!(head(d), remote);
    assert!(engine.perform(&repo, Action::Undo).ok); assert_eq!(head(d), local);
}

#[test]
fn a_diverged_or_ahead_tracking_branch_is_switched_to_but_never_merged_or_reset() {
    let (folder, local, remote) = tracked_topic_behind("gitcraft-remote-diverged-", 1); let d = folder.path();
    let engine = Engine::default(); let repo = d.to_string_lossy();
    assert!(git::run(d, &["checkout", "-q", "topic"]).ok); std::fs::write(d.join("other.txt"), "mine\n").unwrap();
    assert!(git::run(d, &["add", "other.txt"]).ok); assert!(git::run(d, &["commit", "-qm", "local only"]).ok); let mine = head(d);
    assert_ne!(mine, local);
    assert!(git::run(d, &["checkout", "-q", "main"]).ok);
    let diverged = engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(diverged.ok && diverged.message.contains("diverged"), "{}", diverged.message);
    assert_eq!(current_branch(d), "topic"); assert_eq!(head(d), mine); assert_ne!(head(d), remote);
    let still = engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(still.ok && still.message.contains("diverged"), "{}", still.message); assert_eq!(head(d), mine);
    // Ahead only: the remote is an ancestor of the local branch.
    assert!(git::run(d, &["update-ref", "refs/remotes/origin/topic", &local]).ok);
    let ahead = engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(ahead.ok && ahead.message.contains("ahead"), "{}", ahead.message); assert_eq!(head(d), mine);
}

#[test]
fn a_fast_forward_that_would_overwrite_local_edits_keeps_them_and_the_branch_in_place() {
    let (folder, local, _remote) = tracked_topic_behind("gitcraft-remote-ff-dirty-", 1); let d = folder.path();
    assert!(git::run(d, &["checkout", "-q", "topic"]).ok);
    std::fs::write(d.join("file.txt"), "unsaved local edit\n").unwrap();
    let engine = Engine::default(); let repo = d.to_string_lossy();
    let result = engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(!result.ok && result.message.starts_with("Local changes block this checkout."), "{}", result.message);
    assert_eq!(current_branch(d), "topic"); assert_eq!(head(d), local);
    assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap().replace("\r\n", "\n"), "unsaved local edit\n");
    // Staged, unstaged and untracked edits to unrelated paths stay in place.
    assert!(git::run(d, &["checkout", "--", "file.txt"]).ok); std::fs::write(d.join("untouched.txt"), "scratch\n").unwrap();
    std::fs::write(d.join("staged.txt"), "staged contents\n").unwrap();
    assert!(git::run(d, &["add", "staged.txt"]).ok);
    std::fs::write(d.join("staged.txt"), "working contents\n").unwrap();
    let retry = engine.perform(&repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes: Default::default() });
    assert!(retry.ok && retry.message.starts_with("Fast-forwarded"), "{}", retry.message);
    let updated = head(d);
    let undo = engine.perform(&repo, Action::Undo);
    assert!(!undo.ok && undo.message.contains("staged changes"), "{}", undo.message);
    assert_eq!(head(d), updated);
    assert_eq!(git::run(d, &["show", ":staged.txt"]).stdout.trim(), "staged contents");
    assert_eq!(std::fs::read_to_string(d.join("staged.txt")).unwrap(), "working contents\n");
    assert_eq!(std::fs::read_to_string(d.join("untouched.txt")).unwrap(), "scratch\n");
    assert!(git::run(d, &["stash", "list"]).stdout.is_empty());
}

#[test]
fn remote_checkout_can_save_blocking_edits_before_fast_forwarding() {
    let (folder, local, remote) = tracked_topic_behind("gitcraft-remote-ff-stash-", 1);
    let d = folder.path();
    assert!(git::run(d, &["switch", "--quiet", "topic"]).ok);
    std::fs::write(d.join("file.txt"), "my staged changes\n").unwrap();
    assert!(git::run(d, &["add", "file.txt"]).ok);
    std::fs::write(d.join("file.txt"), "my unstaged changes\n").unwrap();
    std::fs::write(d.join("untracked.txt"), "my untracked file\n").unwrap();
    // The repository's merge settings must not stash or reapply changes implicitly.
    assert!(git::run(d, &["config", "merge.autostash", "true"]).ok);
    let engine = Engine::default();
    let repo = d.to_string_lossy();
    let action = |stash_if_needed| Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed, changes: Default::default() };
    let blocked = engine.perform(&repo, action(false));
    assert!(!blocked.ok && blocked.message.starts_with("Local changes block this checkout."), "{}", blocked.message);
    assert_eq!(head(d), local);
    assert!(git::run(d, &["stash", "list"]).stdout.is_empty());

    let result = engine.perform(&repo, action(true));
    assert!(result.ok && result.message.contains("saved in the stash"), "{}", result.message);
    assert_eq!(head(d), remote);
    assert!(git::run(d, &["status", "--porcelain"]).stdout.is_empty());
    let stashes = git::run(d, &["stash", "list"]);
    assert_eq!(stashes.stdout.lines().count(), 1);
    assert!(stashes.stdout.contains("Changes before checking out origin/topic"));
    for (revision, contents) in [("stash@{0}:file.txt", "my unstaged changes"),
        ("stash@{0}^2:file.txt", "my staged changes"), ("stash@{0}^3:untracked.txt", "my untracked file")] {
        assert_eq!(git::run(d, &["show", revision]).stdout.trim(), contents);
    }
    assert!(engine.perform(&repo, Action::Undo).ok);
    assert_eq!(head(d), local);
    assert!(git::run(d, &["stash", "apply", "--index", "stash@{0}"]).ok);
    assert_eq!(git::run(d, &["show", ":file.txt"]).stdout.trim(), "my staged changes");
    assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap().trim(), "my unstaged changes");
    assert_eq!(std::fs::read_to_string(d.join("untracked.txt")).unwrap().trim(), "my untracked file");
}

#[test]
fn creating_a_tracking_branch_protects_an_untracked_file_on_checkout() {
    let folder = fixture("gitcraft-remote-new-dirty-");
    let d = folder.path();
    assert!(git::run(d, &["remote", "add", "origin", "https://origin.example.invalid/repo"]).ok);
    assert!(git::run(d, &["switch", "-q", "-c", "scratch"]).ok);
    std::fs::write(d.join("collision.txt"), "remote file\n").unwrap();
    assert!(git::run(d, &["add", "collision.txt"]).ok);
    assert!(git::run(d, &["commit", "-qm", "remote file"]).ok);
    let remote = head(d);
    assert!(git::run(d, &["update-ref", "refs/remotes/origin/topic", &remote]).ok);
    assert!(git::run(d, &["switch", "-q", "main"]).ok);
    std::fs::write(d.join("collision.txt"), "local untracked file\n").unwrap();
    let engine = Engine::default();
    let repo = d.to_string_lossy();
    let action = |stash_if_needed| Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed, changes: Default::default() };
    let excludes = d.join(".git/info/exclude");
    let original_excludes = std::fs::read(&excludes).unwrap_or_default();
    std::fs::write(&excludes, "collision.txt\n").unwrap();
    let ignored = engine.perform(&repo, action(true));
    assert!(!ignored.ok, "{}", ignored.message);
    assert_eq!(current_branch(d), "main");
    assert_eq!(std::fs::read_to_string(d.join("collision.txt")).unwrap(), "local untracked file\n");
    assert!(git::run(d, &["stash", "list"]).stdout.is_empty());
    std::fs::write(&excludes, original_excludes).unwrap();
    let blocked = engine.perform(&repo, action(false));
    assert!(!blocked.ok && blocked.message.starts_with("Local changes block this checkout."), "{}", blocked.message);
    assert_eq!(current_branch(d), "main");
    assert_eq!(std::fs::read_to_string(d.join("collision.txt")).unwrap(), "local untracked file\n");
    let result = engine.perform(&repo, action(true));
    assert!(result.ok && result.message.contains("saved in the stash"), "{}", result.message);
    assert_eq!(current_branch(d), "topic");
    assert_eq!(head(d), remote);
    assert_eq!(git::run(d, &["rev-parse", "--symbolic-full-name", "@{upstream}"]).stdout.trim(), "refs/remotes/origin/topic");
    assert_eq!(git::run(d, &["show", "stash@{0}^3:collision.txt"]).stdout.trim(), "local untracked file");
}

#[test]
fn rejected_push_is_forced_with_a_review_read_after_the_rejection() {
    let folder = fixture("gitcraft-rejected-force-");
    let d = folder.path();
    let bare = d.join("remote.git");
    let bare = bare.to_string_lossy();
    assert!(git::run(d, &["config", "push.default", "simple"]).ok);
    assert!(git::run(d, &["init", "--bare", "-q", &bare]).ok);
    assert!(git::run(d, &["remote", "add", "origin", &bare]).ok);
    assert!(git::run(d, &["commit", "--allow-empty", "-qm", "published"]).ok);
    assert!(git::run(d, &["push", "-qu", "origin", "main"]).ok);
    let tracking = head(d);
    assert!(git::run(d, &["commit", "--allow-empty", "-qm", "published by someone else"]).ok);
    let remote = head(d);
    assert!(git::run(d, &["push", "-q", &bare, "main"]).ok);
    assert!(git::run(d, &["update-ref", "refs/remotes/origin/main", &tracking]).ok);
    assert!(git::run(d, &["commit", "--amend", "--allow-empty", "-qm", "rewritten"]).ok);
    let rewritten = head(d);
    let engine = Engine::default();
    let repo = d.to_string_lossy();
    let result = engine.perform_for_desktop(&repo, Action::Push { force: false, lease: None, review: None });
    let crate::actions::DesktopActionResult::PushRejected { result, review } = result else {
        panic!("the desktop did not receive a force push review");
    };
    assert!(!result.ok);
    assert_eq!(review.branch, "refs/heads/main");
    assert_eq!(review.remote, "origin");
    assert_eq!(review.remote_ref, "refs/heads/main");
    assert_eq!(review.tracking_oid, tracking);
    assert_eq!(review.remote_oid, remote);
    let forced = engine.perform(&repo, Action::Push { force: true, lease: Some(true), review: Some(review) });
    assert!(forced.ok, "{}", forced.message);
    assert_eq!(git::run(d, &["--git-dir", &bare, "rev-parse", "refs/heads/main"]).stdout.trim(), rewritten);
    assert_eq!(git::run(d, &["rev-parse", "refs/remotes/origin/main"]).stdout.trim(), rewritten);
}

#[test]
fn rejected_branch_menu_push_is_forced_without_checking_the_branch_out() {
    let folder = fixture("gitcraft-rejected-branch-force-");
    let d = folder.path();
    let bare = d.join("remote.git");
    let bare = bare.to_string_lossy();
    assert!(git::run(d, &["config", "push.default", "simple"]).ok);
    assert!(git::run(d, &["init", "--bare", "-q", &bare]).ok);
    assert!(git::run(d, &["remote", "add", "origin", &bare]).ok);
    assert!(git::run(d, &["push", "-qu", "origin", "main"]).ok);
    assert!(git::run(d, &["switch", "-qc", "topic"]).ok);
    assert!(git::run(d, &["commit", "--allow-empty", "-qm", "published"]).ok);
    assert!(git::run(d, &["push", "-qu", "origin", "topic"]).ok);
    assert!(git::run(d, &["commit", "--allow-empty", "-qm", "published by someone else"]).ok);
    let remote = head(d);
    assert!(git::run(d, &["push", "-q", &bare, "topic"]).ok);
    assert!(git::run(d, &["reset", "-q", "--hard", "HEAD~1"]).ok);
    assert!(git::run(d, &["update-ref", "refs/remotes/origin/topic", "HEAD"]).ok);
    assert!(git::run(d, &["commit", "--amend", "--allow-empty", "-qm", "rewritten"]).ok);
    let rewritten = head(d);
    assert!(git::run(d, &["switch", "-q", "main"]).ok);
    let main = head(d);
    let engine = Engine::default();
    let repo = d.to_string_lossy();
    let result = engine.perform_for_desktop(&repo, Action::PushBranch { branch: "topic".into() });
    let crate::actions::DesktopActionResult::PushRejected { result, review } = result else {
        panic!("the branch menu push did not offer a force push review");
    };
    assert!(!result.ok);
    assert_eq!(review.branch, "refs/heads/topic");
    assert_eq!(review.head, rewritten);
    assert_eq!(review.remote, "origin");
    assert_eq!(review.remote_ref, "refs/heads/topic");
    assert_eq!(review.remote_oid, remote);
    // Moving the branch after the review refuses the force push.
    assert!(git::run(d, &["branch", "-f", "topic", &main]).ok);
    let stale = engine.perform(&repo, Action::ForcePushBranch { review: review.clone() });
    assert!(!stale.ok, "{}", stale.message);
    assert_eq!(git::run(d, &["--git-dir", &bare, "rev-parse", "refs/heads/topic"]).stdout.trim(), remote);
    assert!(git::run(d, &["branch", "-f", "topic", &rewritten]).ok);
    let forced = engine.perform(&repo, Action::ForcePushBranch { review });
    assert!(forced.ok, "{}", forced.message);
    assert_eq!(git::run(d, &["--git-dir", &bare, "rev-parse", "refs/heads/topic"]).stdout.trim(), rewritten);
    assert_eq!(git::run(d, &["rev-parse", "refs/remotes/origin/topic"]).stdout.trim(), rewritten);
    assert_eq!(git::run(d, &["symbolic-ref", "HEAD"]).stdout.trim(), "refs/heads/main");
    assert_eq!(head(d), main);
}

#[test]
fn reviewed_force_push_refuses_stale_branch_commit_destination_and_remote_state() {
    for lease in [true,false] {
        let folder=fixture("gitcraft-force-review-");let d=folder.path();let base=head(d);let bare=folder.path().join("remote.git");
        assert!(git::run(d,&["init","--bare","-q",&bare.to_string_lossy()]).ok);assert!(git::run(d,&["remote","add","origin",&bare.to_string_lossy()]).ok);
        assert!(git::run(d,&["push","-qu","origin","main"]).ok);assert!(git::run(d,&["branch","other"]).ok);assert!(git::run(d,&["push","-q","origin","other"]).ok);
        assert!(git::run(d,&["commit","--allow-empty","-qm","reviewed"]).ok);let tip=head(d);assert!(git::run(d,&["push","-q","origin",&format!("{tip}:refs/heads/fixture-object")]).ok);let review=crate::actions::push_review(d).unwrap();let engine=Engine::default();let repo=d.to_string_lossy();
        let action=||Action::Push {force:true,lease:Some(lease),review:Some(review.clone())};
        assert!(git::run(d,&["checkout","-q","other"]).ok);assert!(!engine.perform(&repo,action()).ok);assert_eq!(git::run(d,&["--git-dir",&bare.to_string_lossy(),"rev-parse","refs/heads/main"]).stdout.trim(),base);
        assert!(git::run(d,&["checkout","-q","main"]).ok);assert!(git::run(d,&["config","branch.main.merge","refs/heads/other"]).ok);assert!(!engine.perform(&repo,action()).ok);
        assert!(git::run(d,&["config","branch.main.merge","refs/heads/main"]).ok);
        assert!(git::run(d,&["config","remote.origin.pushurl",&format!("{}/.",bare.to_string_lossy())]).ok);assert!(!engine.perform(&repo,action()).ok);
        assert!(git::run(d,&["config","--unset-all","remote.origin.pushurl"]).ok);
        assert!(git::run(d,&["commit","--allow-empty","-qm","later"]).ok);assert!(!engine.perform(&repo,action()).ok);assert!(git::run(d,&["reset","--hard",&tip]).ok);
        assert!(git::run(d,&["--git-dir",&bare.to_string_lossy(),"update-ref","refs/heads/main",&tip]).ok);assert!(!engine.perform(&repo,action()).ok);
        assert!(git::run(d,&["--git-dir",&bare.to_string_lossy(),"update-ref","refs/heads/main",&base]).ok);
        assert!(!engine.perform(&repo,Action::Push {force:true,lease:Some(lease),review:None}).ok);
        let result=engine.perform(&repo,action());assert!(result.ok,"{}",result.message);
        assert_eq!(git::run(d,&["--git-dir",&bare.to_string_lossy(),"rev-parse","refs/heads/main"]).stdout.trim(),tip);
        assert_eq!(git::run(d,&["--git-dir",&bare.to_string_lossy(),"rev-parse","refs/heads/other"]).stdout.trim(),base);
    }
}

#[test]
fn deleted_branch_undo_restores_configuration_and_refuses_external_changes() {
    for bulk in [false,true] {
        let folder=fixture("gitcraft-deleted-config-");let d=folder.path();let tip=head(d);assert!(git::run(d,&["branch","feature"]).ok);
        let settings=[("remote","origin"),("merge","refs/heads/published"),("pushRemote","secondary"),("rebase","true"),("description","first line\nsecond line")];
        for (key,value) in settings {assert!(git::run(d,&["config",&format!("branch.feature.{key}"),value]).ok);}
        let engine=Engine::default();let repo=d.to_string_lossy();
        let action=if bulk {Action::DeleteBranches {branches:crate::manage::cleanup_list(d),remotes:vec![]}} else {Action::DeleteBranch {name:"feature".into()}};
        assert!(engine.perform(&repo,action).ok);assert!(engine.perform(&repo,Action::Undo).ok);
        assert_eq!(git::run(d,&["rev-parse","refs/heads/feature"]).stdout.trim(),tip);
        for (key,value) in settings {assert_eq!(git::run(d,&["config","--get",&format!("branch.feature.{key}")]).stdout.trim_end(),value);}
        assert!(engine.perform(&repo,Action::Redo).ok);assert!(engine.perform(&repo,Action::Undo).ok);
        assert!(git::run(d,&["config","branch.feature.description","external"]).ok);assert!(!engine.perform(&repo,Action::Redo).ok);
        assert_eq!(git::run(d,&["config","branch.feature.description"]).stdout.trim(),"external");
    }
}

#[test]
fn stash_and_commit_all_refuse_unresolved_operations_without_changing_the_index() {
    for operation in ["merge","cherry-pick","rebase"] {
        let folder=fixture("gitcraft-unmerged-guard-");let d=folder.path();
        assert!(git::run(d,&["checkout","-qb","side"]).ok);std::fs::write(d.join("file.txt"),"side\n").unwrap();assert!(git::run(d,&["commit","-qam","side"]).ok);
        assert!(git::run(d,&["checkout","-q","main"]).ok);std::fs::write(d.join("file.txt"),"main\n").unwrap();assert!(git::run(d,&["commit","-qam","main"]).ok);
        assert!(!git::run(d,&[operation,"side"]).ok);let before=head(d);let index=git::run(d,&["ls-files","--stage","-z"]).stdout;let working=std::fs::read(d.join("file.txt")).unwrap();
        let engine=Engine::default();let repo=d.to_string_lossy();
        let actions=[Action::Stash {message:"unsafe".into()},Action::Commit {summary:"unsafe".into(),description:String::new(),amend:false,stage_all:true,skip_hooks:false,strip_comments:false, sign_off: false},Action::Commit {summary:"unsafe".into(),description:String::new(),amend:false,stage_all:false,skip_hooks:false,strip_comments:false, sign_off: false}];
        for action in actions {assert!(!engine.perform(&repo,action).ok);assert_eq!(git::run(d,&["ls-files","--stage","-z"]).stdout,index);assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),working);assert_eq!(head(d),before);}
        if operation=="merge" {
            assert!(d.join(".git/MERGE_HEAD").exists());std::fs::write(d.join("file.txt"),"resolved\n").unwrap();assert!(git::run(d,&["add","file.txt"]).ok);
            assert!(!engine.perform(&repo,Action::Stash {message:"still merging".into()}).ok);
            assert!(engine.perform(&repo,Action::Commit {summary:"resolved".into(),description:String::new(),amend:false,stage_all:false,skip_hooks:false,strip_comments:false, sign_off: false}).ok);
            assert_eq!(git::run(d,&["rev-list","--parents","-n","1","HEAD"]).stdout.split_whitespace().count(),3);
        }
    }
}

#[test]
fn ordinary_commit_cleanup_honors_the_configured_comment_character() {
    for character in ["#",";"] {for strip in [false,true] {
        let folder=fixture("gitcraft-comment-cleanup-");let d=folder.path();assert!(git::run(d,&["config","core.commentChar",character]).ok);
        std::fs::write(d.join("file.txt"),"change\n").unwrap();
        let result=Engine::default().perform(&d.to_string_lossy(),Action::Commit {summary:"Subject".into(),description:format!("{character} Template comment\nKept description"),amend:false,stage_all:true,skip_hooks:false,strip_comments:strip, sign_off: false});assert!(result.ok,"{}",result.message);
        let body=git::run(d,&["log","-1","--format=%B"]).stdout;assert_eq!(body.contains("Template comment"),!strip);assert!(body.contains("Kept description"));
    }}
}

#[test]
fn ignore_appends_preserve_non_utf8_and_bom_bytes_and_fail_before_untracking() {
    let folder=fixture("gitcraft-ignore-bytes-");let d=folder.path();let original=b"# caf\xe9\r\nnode_modules/\r\n";
    std::fs::write(d.join(".gitignore"),original).unwrap();std::fs::create_dir(d.join("node_modules")).unwrap();std::fs::write(d.join("node_modules/dependency"),"data").unwrap();
    assert!(git::run(d,&["check-ignore","node_modules/dependency"]).ok);assert!(crate::manage::ignore(d,"/new.txt").unwrap());
    let after=std::fs::read(d.join(".gitignore")).unwrap();assert!(after.starts_with(original));assert!(git::run(d,&["check-ignore","node_modules/dependency"]).ok);assert!(!crate::manage::ignore(d,"/new.txt").unwrap());assert_eq!(std::fs::read(d.join(".gitignore")).unwrap(),after);
    std::fs::write(d.join(".gitignore"),b"\xef\xbb\xbf/existing\n").unwrap();assert!(!crate::manage::ignore(d,"/existing").unwrap());assert!(crate::manage::ignore(d,"/next").unwrap());assert!(std::fs::read(d.join(".gitignore")).unwrap().starts_with(b"\xef\xbb\xbf/existing\n"));
    std::fs::remove_file(d.join(".gitignore")).unwrap();std::fs::create_dir(d.join(".gitignore")).unwrap();
    assert!(!Engine::default().perform(&d.to_string_lossy(),Action::Ignore {pattern:"/file.txt".into(),untrack:vec!["file.txt".into()]}).ok);
    assert!(git::run(d,&["ls-files","--error-unmatch","file.txt"]).ok);assert!(d.join(".gitignore").is_dir());
    std::fs::remove_dir(d.join(".gitignore")).unwrap();assert!(crate::manage::ignore(d,"/created").unwrap());assert_eq!(std::fs::read(d.join(".gitignore")).unwrap(),b"/created\n");
}

#[test]
fn conflict_side_checkout_failure_does_not_stage_a_deletion() {
    let folder=fixture("gitcraft-side-filter-");let d=folder.path();assert!(git::run(d,&["checkout","-qb","side"]).ok);
    std::fs::write(d.join("file.txt"),"theirs\n").unwrap();assert!(git::run(d,&["commit","-qam","side"]).ok);assert!(git::run(d,&["checkout","-q","main"]).ok);
    std::fs::write(d.join("file.txt"),"ours\n").unwrap();assert!(git::run(d,&["commit","-qam","main"]).ok);assert!(!git::run(d,&["merge","side"]).ok);
    let index=git::run(d,&["ls-files","--stage","-z"]).stdout;let working=std::fs::read(d.join("file.txt")).unwrap();
    std::fs::write(d.join(".gitattributes"),"file.txt filter=broken\n").unwrap();assert!(git::run(d,&["config","filter.broken.smudge","false"]).ok);assert!(git::run(d,&["config","filter.broken.required","true"]).ok);
    let engine=Engine::default();let repo=d.to_string_lossy();for side in ["ours","theirs"] {assert!(!engine.perform(&repo,Action::TakeSide {paths:vec!["file.txt".into()],side:side.into()}).ok);assert_eq!(git::run(d,&["ls-files","--stage","-z"]).stdout,index);assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),working);}
    // Git itself may leave its attempted working copy after a filter failure, but the
    // original unresolved index must remain recoverable and no deletion is staged.
    std::fs::write(d.join("file.txt"),working).unwrap();std::fs::remove_file(d.join(".gitattributes")).unwrap();assert!(engine.perform(&repo,Action::TakeSide {paths:vec!["file.txt".into()],side:"ours".into()}).ok);
    assert_eq!(git::run(d,&["show",":file.txt"]).stdout,"ours\n");
}

#[test]
fn checkout_history_and_branch_creation_preserve_ignored_files() {
    let folder = fixture("gitcraft-checkout-ignore-");
    let path = folder.path();
    let collision = path.join("machine.txt");
    std::fs::write(&collision, "tracked settings\n").unwrap();
    assert!(git::run(path, &["add", "machine.txt"]).ok);
    assert!(git::run(path, &["commit", "-qm", "shared settings"]).ok);
    let tracked = head(path);
    assert!(git::run(path, &["switch", "-qc", "personal"]).ok);
    assert!(git::run(path, &["rm", "-q", "machine.txt"]).ok);
    std::fs::write(path.join(".gitignore"), "/machine.txt\n").unwrap();
    assert!(git::run(path, &["add", ".gitignore"]).ok);
    assert!(git::run(path, &["commit", "-qm", "local settings"]).ok);
    assert!(git::run(path, &["switch", "-q", "main"]).ok);

    let engine = Engine::default();
    let repo = path.to_string_lossy();
    let switched = engine.perform(&repo, Action::Checkout { target: "personal".into(), changes: Default::default(), branch: true });
    assert!(switched.ok, "{}", switched.message);
    std::fs::write(&collision, "private settings\n").unwrap();
    assert!(git::run(path, &["check-ignore", "machine.txt"]).ok);

    let undo = engine.perform(&repo, Action::Undo);
    assert!(!undo.ok, "{}", undo.message);
    assert_eq!(current_branch(path), "personal");
    assert_eq!(std::fs::read_to_string(&collision).unwrap(), "private settings\n");

    let create = engine.perform(&repo, Action::CreateBranch {
        name: "from-main".into(),
        at: Some(tracked.clone()),
        checkout: true,
    });
    assert!(!create.ok, "{}", create.message);
    assert_eq!(git::run(path, &["rev-parse", "refs/heads/from-main"]).stdout.trim(), tracked);
    assert_eq!(current_branch(path), "personal");
    assert_eq!(std::fs::read_to_string(&collision).unwrap(), "private settings\n");

    let checkout_pr = engine.perform(&repo, Action::CheckoutPullRequest {
        url: repo.to_string(),
        reference: "refs/heads/main".into(),
        expected: tracked,
    });
    assert!(!checkout_pr.ok, "{}", checkout_pr.message);
    assert_eq!(current_branch(path), "personal");
    assert_eq!(std::fs::read_to_string(&collision).unwrap(), "private settings\n");

    std::fs::remove_file(&collision).unwrap();
    assert!(engine.perform(&repo, Action::Checkout { target: "main".into(), changes: Default::default(), branch: true }).ok);
    assert!(engine.perform(&repo, Action::Undo).ok);
    std::fs::write(&collision, "private settings\n").unwrap();
    let redo = engine.perform(&repo, Action::Redo);
    assert!(!redo.ok, "{}", redo.message);
    assert_eq!(current_branch(path), "personal");
    assert_eq!(std::fs::read_to_string(&collision).unwrap(), "private settings\n");
}

#[test]
fn branch_creation_undo_uses_its_branch_ref_when_a_tag_has_the_same_name() {
    for annotated in [false,true] {for checkout in [false,true] {
        let folder=fixture("gitcraft-create-ref-");let d=folder.path();let base=head(d);let args=if annotated {vec!["tag","-a","topic","-m","tag"]} else {vec!["tag","topic"]};assert!(git::run(d,&args).ok);
        assert!(git::run(d,&["commit","--allow-empty","-qm","second"]).ok);let target=head(d);let engine=Engine::default();let repo=d.to_string_lossy();
        assert!(engine.perform(&repo,Action::CreateBranch {name:"topic".into(),at:Some(target.clone()),checkout}).ok);
        if checkout {assert_eq!(git::run(d,&["symbolic-ref","HEAD"]).stdout.trim(),"refs/heads/topic");assert!(git::run(d,&["checkout","-q","main"]).ok);}
        assert!(engine.perform(&repo,Action::Undo).ok);assert!(!git::run(d,&["show-ref","--verify","refs/heads/topic"]).ok);assert_eq!(git::run(d,&["rev-parse","refs/tags/topic^{}"]).stdout.trim(),base);
    }}
}

#[test]
fn reviewed_file_format_writes_exact_bytes_and_rejects_stale_input() {
    use crate::files::{LineEnding, SaveFormat, content_token, preview_save_format, save_formatted_token};
    let folder = fixture("gitcraft-format-review-");
    let dir = folder.path();
    let name = "review.txt";
    let before = b"first\r\nsecond\nthird\r";
    std::fs::write(dir.join(name), before).unwrap();
    let expected = content_token(Some(before));
    let content = std::str::from_utf8(before).unwrap();
    let format = SaveFormat { utf8_bom: true, line_ending: Some(LineEnding::Lf), ..Default::default() };
    let preview = preview_save_format(dir, name, content, Some(&expected), format).unwrap();
    assert_eq!(preview.original_lines, "1 CRLF · 1 LF · 1 CR");
    assert_eq!(preview.output_lines, "3 LF");
    assert_eq!(preview.output_encoding, "UTF-8 with BOM");
    assert_eq!(std::fs::read(dir.join(name)).unwrap(), before);
    assert!(save_formatted_token(dir, name, content, Some(&expected), format, Some("different")).is_err());
    std::fs::write(dir.join(name), "newer bytes").unwrap();
    assert!(save_formatted_token(dir, name, content, Some(&expected), format, Some(&preview.output_token)).is_err());
    assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), "newer bytes");
    std::fs::write(dir.join(name), before).unwrap();
    std::fs::write(dir.join(".gitattributes"), "review.txt working-tree-encoding=UTF-16\n").unwrap();
    assert!(preview_save_format(dir, name, content, Some(&expected), format).unwrap_err().contains("working-tree"));
    assert!(save_formatted_token(dir, name, content, Some(&expected), format, Some(&preview.output_token)).is_err());
    std::fs::write(dir.join(".gitattributes"), "review.txt -working-tree-encoding\n").unwrap();
    save_formatted_token(dir, name, content, Some(&expected), format, Some(&preview.output_token)).unwrap();
    assert_eq!(std::fs::read(dir.join(name)).unwrap(), b"\xef\xbb\xbffirst\nsecond\nthird\n");
}

#[test]
fn saves_follow_editorconfig_and_the_trim_preference() {
    use crate::files::{LineEnding, SaveFormat, content_token, preview_save_format, save_formatted_token};
    let folder = fixture("gitcraft-editorconfig-save-");
    let dir = folder.path();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::write(
        dir.join(".editorconfig"),
        "root = true\n[*.txt]\nend_of_line = crlf\ntrim_trailing_whitespace = true\ninsert_final_newline = true\n[docs/*.md]\ntrim_trailing_whitespace = false\n",
    )
    .unwrap();
    let follow = SaveFormat { editorconfig: true, ..Default::default() };
    let save = |name: &str, content: &str, format: SaveFormat| {
        let path = dir.join(name);
        let expected = std::fs::read(&path).ok().map(|bytes| content_token(Some(&bytes)));
        let preview = preview_save_format(dir, name, content, expected.as_deref(), format).unwrap();
        save_formatted_token(dir, name, content, expected.as_deref(), format, Some(&preview.output_token)).unwrap();
        std::fs::read(path).unwrap()
    };

    assert_eq!(save("a.txt", "one  \ntwo\t\nthree ", follow), b"one\r\ntwo\r\nthree\r\n", "the preview and the save agree");
    std::fs::write(dir.join("b.txt"), "old\n").unwrap();
    let chosen = SaveFormat { line_ending: Some(LineEnding::Lf), ..follow };
    assert_eq!(save("b.txt", "kept \nlf", chosen), b"kept\nlf\n", "line endings chosen for the save come first");
    assert_eq!(save("docs/c.md", "hard break  \n", SaveFormat { trim_whitespace: true, ..follow }), b"hard break  \n", "EditorConfig's false beats the preference");
    assert_eq!(save("d.rs", "x  \ny", SaveFormat { trim_whitespace: true, ..follow }), b"x\ny", "the preference where EditorConfig doesn't say");
    assert_eq!(save("e.txt", "as typed  \nno break", SaveFormat::default()), b"as typed  \nno break", "a save that doesn't follow EditorConfig writes the text as it is");
}

#[cfg(unix)]
#[test]
fn reviewed_format_follows_attributes_and_rejects_a_changed_symlink_target() {
    use crate::files::{SaveFormat, preview_save_format, save_formatted_token};
    let fixture = fixture("gitcraft-symlink-format-review-");
    let dir = fixture.path();
    let alias = dir.join("alias.txt");
    for filename in ["first.txt", "second.txt"] {
        std::fs::write(dir.join(filename), b"same\n").unwrap();
    }
    std::os::unix::fs::symlink("first.txt", &alias).unwrap();
    let format = SaveFormat { utf8_bom: true, ..Default::default() };
    let review = preview_save_format(dir, "alias.txt", "same\n", None, format).unwrap();
    std::fs::remove_file(&alias).unwrap();
    std::os::unix::fs::symlink("second.txt", &alias).unwrap();
    assert!(save_formatted_token(dir, "alias.txt", "same\n", None, format, Some(&review.output_token))
        .unwrap_err().contains("destination changed"));
    assert_eq!(std::fs::read(dir.join("second.txt")).unwrap(), b"same\n");
    std::fs::write(dir.join(".gitattributes"), "second.txt working-tree-encoding=UTF-16\n").unwrap();
    assert!(preview_save_format(dir, "alias.txt", "same\n", None, format).unwrap_err().contains("working-tree"));
}

#[test]
fn undecodable_editor_previews_keep_original_bytes_until_explicit_conversion() {
    struct Restore(crate::prefs::RuntimeSettings);impl Drop for Restore {fn drop(&mut self){crate::prefs::set_runtime(self.0.clone());}}
    let original=crate::prefs::runtime();let _restore=Restore(original.clone());
    for (encoding,bytes,loss) in [("",b"caf\xe9\n".to_vec(),true),("windows-1252",b"caf\xe9\n".to_vec(),false),("shift_jis",vec![b'x',0x82,b'\n'],true),("",b"valid utf8\n".to_vec(),false)] {
        let folder=fixture("gitcraft-decoding-loss-");let d=folder.path();let mut settings=original.clone();settings.encodings.remove(&d.to_string_lossy().to_string());if !encoding.is_empty(){settings.encodings.insert(d.to_string_lossy().into_owned(),encoding.into());}crate::prefs::set_runtime(settings);
        std::fs::write(d.join("file.txt"),&bytes).unwrap();let preview=crate::files::versions(d,&git::DiffSource::Unstaged,"file.txt",None,false);
        assert_eq!(preview.decoding_loss,loss);assert_eq!(preview.editable,!loss);let text=preview.new.unwrap()+"added\n";
        let result=crate::files::save_checked_mode(d,"file.txt",&text,preview.new_token.as_deref(),false);
        if loss {assert!(result.unwrap_err().contains("ENCODING_DECODE_LOSS"));assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),bytes);crate::files::save_checked_mode(d,"file.txt",&text,preview.new_token.as_deref(),true).unwrap();assert!(std::fs::read(d.join("file.txt")).unwrap().starts_with(&[0xef,0xbb,0xbf]));}
        else {result.unwrap();assert!(std::fs::read(d.join("file.txt")).unwrap().starts_with(&bytes));}
    }
}

#[test]
fn lossy_conflict_stages_require_explicit_conversion_even_with_valid_working_text() {
    use std::io::Write;
    let folder=fixture("gitcraft-conflict-decode-");let d=folder.path();std::fs::write(d.join("bad.txt"),b"caf\xe9\n").unwrap();let oid=git::run(d,&["hash-object","-w","--no-filters","bad.txt"]).stdout.trim().to_owned();
    let mut child=git::git_cmd(d).args(["update-index","--index-info"]).stdin(std::process::Stdio::piped()).spawn().unwrap();let input=format!("0 {}\tfile.txt\n100644 {oid} 1\tfile.txt\n100644 {oid} 2\tfile.txt\n100644 {oid} 3\tfile.txt\n","0".repeat(40));child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();assert!(child.wait().unwrap().success());
    std::fs::write(d.join("file.txt"),"valid working text\n").unwrap();let info=crate::rewrite::conflict_info(d,"file.txt");assert!(info.decoding_loss);let index=git::run(d,&["ls-files","--stage","-z"]).stdout;
    let engine=Engine::default();let result=engine.perform(&d.to_string_lossy(),Action::SaveResolved { stages: Some(info.stages.clone()),file:"file.txt".into(),content:"reviewed text\n".into(),expected:Some(info.working_token.clone()),utf8:Some(false)});assert!(!result.ok);assert_eq!(std::fs::read(d.join("file.txt")).unwrap(),b"valid working text\n");assert_eq!(git::run(d,&["ls-files","--stage","-z"]).stdout,index);
    assert!(engine.perform(&d.to_string_lossy(),Action::SaveResolved { stages: Some(info.stages.clone()),file:"file.txt".into(),content:"reviewed text\n".into(),expected:Some(info.working_token),utf8:Some(true)}).ok);
}

#[test]
fn taking_a_genuinely_deleted_conflict_side_removes_only_that_file() {
    for missing in ["ours","theirs"] {
        let folder=fixture("gitcraft-side-delete-");let d=folder.path();assert!(git::run(d,&["checkout","-qb","side"]).ok);
        if missing=="theirs" {assert!(git::run(d,&["rm","file.txt"]).ok);} else {std::fs::write(d.join("file.txt"),"theirs\n").unwrap();assert!(git::run(d,&["add","file.txt"]).ok);}assert!(git::run(d,&["commit","-qm","side"]).ok);
        assert!(git::run(d,&["checkout","-q","main"]).ok);if missing=="ours" {assert!(git::run(d,&["rm","file.txt"]).ok);} else {std::fs::write(d.join("file.txt"),"ours\n").unwrap();assert!(git::run(d,&["add","file.txt"]).ok);}assert!(git::run(d,&["commit","-qm","main"]).ok);assert!(!git::run(d,&["merge","side"]).ok);
        assert!(Engine::default().perform(&d.to_string_lossy(),Action::TakeSide {paths:vec!["file.txt".into()],side:missing.into()}).ok);assert!(!d.join("file.txt").exists());assert!(git::run(d,&["ls-files","--unmerged"]).stdout.is_empty());
    }
}

#[test]
fn dense_diff_payloads_are_bounded_and_never_applied_as_partial_patches() {
    let folder=fixture("gitcraft-dense-diff-"); let d=folder.path();
    std::fs::write(d.join("dense.txt"), "x\n".repeat(100000)).unwrap();
    let shown=git::file_diff_opts(d,&git::DiffSource::Unstaged,"dense.txt",true,None,false);
    assert_eq!(shown.len(),1); assert_eq!(shown[0].kind,git::DiffLineKind::Limit);
    assert!(serde_json::to_vec(&shown).unwrap().len()<256);
    let raw=format!("diff --git a/dense.txt b/dense.txt\n--- /dev/null\n+++ b/dense.txt\n@@ -0,0 +1,100000 @@\n{}", "+x\n".repeat(100000));
    assert!(crate::files::partial_patch(&raw,0,Some(&[0]),false).is_none());
    assert!(!git::diff_within_budget(&"x".repeat(512*1024+1)));
    assert!(!git::diff_within_budget(&"@@ -1 +1 @@\n-a\n+b\n".repeat(201)));
    assert!(git::run(d,&["add","dense.txt"]).ok);
    assert_eq!(git::file_diff_opts(d,&git::DiffSource::Staged,"dense.txt",false,None,false)[0].kind,git::DiffLineKind::Limit);
    assert_eq!(git::run(d,&["show",":dense.txt"]).stdout,"x\n".repeat(100000));
}

#[test]
fn legacy_encoded_mailbox_patch_preserves_commit_and_file_bytes() {
    let fixture = fixture("gitcraft-patch-encoding-");
    let dir = fixture.path();
    let base = head(dir);
    std::fs::write(dir.join("file.txt"), b"caf\xe9\n").unwrap();
    assert!(git::run(dir, &["commit", "-qam", "Keep legacy text"]).ok);
    let patch = crate::extras::make_patch(dir, &[head(dir)]).unwrap();
    assert!(patch.starts_with(b"From "));
    assert!(patch.windows(5).any(|part| part == b"caf\xe9\n"));
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), patch).unwrap();
    assert!(git::run(dir, &["checkout", "-q", "-b", "import", &base]).ok);
    let output = crate::extras::apply_patch_file(dir, file.path(), &|args| git::run(dir, args));
    assert!(output.ok, "{}", output.message());
    assert_eq!(git::run(dir, &["log", "-1", "--format=%s"]).stdout.trim(), "Keep legacy text");
    assert_eq!(std::fs::read(dir.join("file.txt")).unwrap(), b"caf\xe9\n");
    let missing = dir.join("missing.patch");
    assert!(!crate::extras::apply_patch_file(dir, &missing, &|_| panic!("Unreadable patch ran Git")).ok);
}

#[test]
fn default_target_prefers_configured_remote_and_preserves_slashes() {
    let fixture = fixture("gitcraft-default-target-fork-");
    let dir = fixture.path();
    let oid = head(dir);
    for input in [
        vec!["remote", "add", "origin", "https://origin.example.invalid/repo"],
        vec!["remote", "add", "team/upstream", "https://upstream.example.invalid/repo"],
        vec!["update-ref", "refs/remotes/origin/main", &oid],
        vec!["update-ref", "refs/remotes/team/upstream/release/current", &oid],
        vec!["symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/main"],
        vec!["symbolic-ref", "refs/remotes/team/upstream/HEAD", "refs/remotes/team/upstream/release/current"],
        vec!["config", "branch.main.remote", "team/upstream"],
    ] {
        let result = git::run(dir, &input);
        assert!(result.ok, "{}", result.message());
    }
    assert_eq!(crate::extras::default_branch_for(dir, "main"), Some(("team/upstream/release/current".into(), "release/current".into())));
}

#[test]
fn configured_commit_template_and_signoff_use_git_settings() {
    let fixture = fixture("gitcraft-template-signoff-");
    let dir = fixture.path();
    std::fs::write(dir.join("commit-template.txt"), "Template summary\n\nTemplate body\n# Guidance only\n").unwrap();
    assert!(git::run(dir, &["config", "commit.template", "commit-template.txt"]).ok);
    assert!(git::run(dir, &["config", "core.commentChar", "#"]).ok);
    assert_eq!(crate::extras::commit_template(dir).unwrap(), Some(("Template summary".into(), "Template body".into())));
    std::fs::write(dir.join("file.txt"), "signed off\n").unwrap();
    assert!(git::run(dir, &["add", "--", "file.txt"]).ok);
    let result = Engine::default().perform(&dir.to_string_lossy(), Action::Commit {
        summary: "Signed off".into(), description: String::new(), amend: false, stage_all: false,
        skip_hooks: false, strip_comments: false, sign_off: true,
    });
    assert!(result.ok, "{}", result.message);
    assert!(git::run(dir, &["log", "-1", "--format=%B"]).stdout.contains("Signed-off-by:"));
}

#[test]
fn history_fetch_restores_a_shallow_local_clone() {
    let source = fixture("gitcraft-history-origin-");
    for name in ["middle", "latest"] {
        assert!(git::run(source.path(), &["commit", "--allow-empty", "-qm", name]).ok);
    }
    let destination = tempfile::tempdir().unwrap();
    let remote = url::Url::from_file_path(source.path()).unwrap();
    let clone = git::run(destination.path(), &["clone", "--depth=1", "--origin", "upstream", remote.as_str(), "."]);
    assert!(clone.ok, "{}", clone.message());
    let options = crate::extras::history_fetch_info(destination.path()).unwrap();
    assert!(options.shallow);
    assert_eq!(options.remotes, ["upstream"]);
    let result = Engine::default().perform(&destination.path().to_string_lossy(), Action::FetchHistory {
        remote: "upstream".into(), mode: "unshallow".into(),
    });
    assert!(result.ok, "{}", result.message);
    let options = crate::extras::history_fetch_info(destination.path()).unwrap();
    assert!(!options.shallow);
    assert_eq!(git::run(destination.path(), &["rev-list", "--count", "HEAD"]).stdout.trim(), "3");
}

#[test]
fn lfs_patterns_include_nested_paths_and_spaces_when_lfs_is_installed() {
    let root = fixture("gitcraft-lfs-rules-");
    let dir = root.path();
    if !git::run(dir, &["lfs", "version"]).ok { return; }
    std::fs::create_dir(dir.join("nested")).unwrap();
    std::fs::write(dir.join(".gitattributes"), "*.large filter=lfs diff=lfs\n").unwrap();
    std::fs::write(dir.join("nested/.gitattributes"), "\"file with space.bin\" filter=lfs\n").unwrap();
    let patterns = crate::manage::lfs_info(dir).patterns;
    assert!(patterns.iter().any(|pattern| pattern == "*.large"), "{patterns:?}");
    assert!(patterns.iter().any(|pattern| pattern == "nested/file with space.bin"), "{patterns:?}");
}

#[test]
fn lfs_cache_prune_refuses_stale_candidates_and_unverifiable_storage() {
    let root = fixture("gitcraft-lfs-cache-");
    let dir = root.path();
    if !crate::manage::git_lfs_available(dir) { return; }
    let remote = tempfile::tempdir().unwrap();
    assert!(git::run(remote.path(), &["init", "--bare", "-q"]).ok);
    let run = |args: &[&str]| {
        let result = git::run(dir, args);
        assert!(result.ok, "{}", result.message());
    };
    run(&["remote", "add", "origin", remote.path().to_str().unwrap()]);
    run(&["push", "-q", "origin", "HEAD:refs/heads/main"]);
    // SHA-256 for "hello".
    let oid = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let object = dir.join(".git/lfs/objects/2c/f2").join(oid);
    std::fs::create_dir_all(object.parent().unwrap()).unwrap();
    std::fs::write(&object, b"hello").unwrap();
    let preview = crate::manage::preview_lfs_prune(dir).unwrap();
    assert_eq!(preview.objects, [oid]);
    assert_eq!(preview.bytes, 5);
    let prune = |preview| Engine::default().perform(&dir.to_string_lossy(), Action::LfsPrune { preview });
    let mut stale = preview.clone();
    stale.bytes += 1;
    assert!(prune(stale).message.contains("cache changed"));
    let unverified = prune(preview.clone());
    assert!(!unverified.ok, "{}", unverified.message);
    assert!(unverified.message.contains("batch verification"), "{}", unverified.message);
    assert!(object.is_file());
    assert!(dir.join("file.txt").is_file());

    run(&["config", "lfs.storage", "shared-cache"]);
    assert!(crate::manage::preview_lfs_prune(dir).unwrap_err().contains("shared"));
}

#[test]
fn history_filters_use_git_pickaxe_and_survive_paging() {
    let fixture = fixture("gitcraft-history-filter-");
    let dir = fixture.path();
    let g = |args: &[&str]| { let output = git::run(dir, args); assert!(output.ok, "{}", output.message()); };
    g(&["config", "user.name", "Jess [Fixture]"]);
    std::fs::create_dir(dir.join("project")).unwrap();
    std::fs::write(dir.join("project/test.txt"), "a target's line\n").unwrap();
    g(&["add", "--", "project"]);
    g(&["commit", "-qm", "add target"]);
    let first = head(dir);
    std::fs::write(dir.join("project/test.txt"), "a different line\n").unwrap();
    g(&["commit", "-qam", "remove target"]);
    let second = head(dir);
    std::fs::write(dir.join("file.txt"), "target outside folder\n").unwrap();
    g(&["commit", "-qam", "outside"]);
    let filter = git::HistoryFilter {
        author: Some("[fixture]".into()), path: Some("project".into()), text: Some("target".into()), mode: Some("text".into()),
        ..Default::default()
    };
    let view = git::RefView { filter: filter.clone(), ..Default::default() };
    let data = git::load_view_checked(dir, 1, &view).unwrap();
    assert!(data.has_more);
    assert_eq!(data.commits[0].sha, second);
    let (page, more) = git::history_page(dir, &data.history_revs, 1, 1, &filter).unwrap();
    assert!(!more);
    assert_eq!(page[0].sha, first);
    let regex = git::HistoryFilter { text: Some("target.*line".into()), mode: Some("regex".into()), ..filter };
    let regex_view = git::RefView { filter: regex, ..Default::default() };
    let data = git::load_view_checked(dir, 10, &regex_view).unwrap();
    assert_eq!(data.commits.iter().map(|commit| commit.sha.as_str()).collect::<Vec<_>>(), [second.as_str(), first.as_str()]);
}

#[test]
fn author_filter_does_not_fold_changed_text() {
    let root = fixture("author-case");
    let d = root.path();
    std::fs::write(d.join("file.txt"),"ExactCase ExactCase near miss\n").unwrap();
    assert!(git::run(d,&["-c","user.name=\u{a9}lodie \u{1c5}uro [Example]","commit","-qam","other author"]).ok);
    std::fs::write(d.join("file.txt"),"ExactCase\n").unwrap();
    assert!(git::run(d,&["-c","user.name=\u{c9}lodie \u{1c5}uro [Example]","commit","-qam","text"]).ok);
    for mode in ["regex","text"] {
        for (needle, count) in [("exactcase",0),("ExactCase",1)] {
            let filter = git::HistoryFilter {
                author: Some("\u{e9}lodie \u{1c5}uro [example]".into()), text: Some(needle.into()), mode: Some(mode.into()), ..Default::default()
            };
            assert_eq!(git::history_page(d,&[head(d)],0,10,&filter).unwrap().0.len(),count);
        }
    }
}

#[test]
fn history_date_and_author_filters_include_boundaries_and_survive_out_of_order_dates() {
    let root = fixture("gitcraft-history-dates-");
    let dir = root.path();
    for (name, date, message) in [
        ("Jazz [Fixture]", "2023-04-05T00:00:00Z", "start of day"),
        ("Unmatched", "2023-04-05T12:00:00Z", "different author"),
        ("Jazz [Fixture]", "2023-04-04T23:59:59Z", "old commit"),
        ("Morgan", "2023-04-05T23:59:59Z", "end of day"),
        ("Jazz [Fixture]", "2023-04-06T00:00:00Z", "following day"),
    ] {
        let mut command = git::git_command(dir, &["-c", &format!("user.name={name}"), "commit", "--allow-empty", "-qm", message]);
        command.env("GIT_AUTHOR_DATE", date).env("GIT_COMMITTER_DATE", date);
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
    let filter = git::HistoryFilter {
        author: Some("jazz [fixture]\nMorgan".into()),
        from_date: Some("2023-04-05".into()),
        through_date: Some("2023-04-05".into()),
        ..Default::default()
    };
    let data = git::load_view_checked(dir, 1, &git::RefView { filter: filter.clone(), ..Default::default() }).unwrap();
    assert!(data.has_more);
    assert_eq!(data.commits[0].summary, "end of day");
    let (page, more) = git::history_page(dir, &data.history_revs, 1, 1, &filter).unwrap();
    assert!(!more);
    assert_eq!(page[0].summary, "start of day");
    for invalid in ["2023-02-29", "2023-4-05", "2023-04-06"] {
        assert!(git::HistoryFilter { from_date: Some(invalid.into()), ..filter.clone() }.validate().is_err());
    }
}

#[test]
fn file_history_keeps_its_tip_and_follows_renames_between_pages() {
    let fixture = fixture("gitcraft-file-history-paging-");
    let dir = fixture.path();
    let base = head(dir);
    assert!(git::run(dir, &["mv", "file.txt", "renamed.txt"]).ok);
    assert!(git::run(dir, &["commit", "-qm", "rename"]).ok);
    let renamed = head(dir);
    std::fs::write(dir.join("renamed.txt"), "one\n").unwrap();
    assert!(git::run(dir, &["commit", "-qam", "one"]).ok);
    let first = crate::files::file_history_page(dir, "renamed.txt", None, 1).unwrap();
    assert_eq!(first.entries[0].commit.sha, head(dir));
    std::fs::write(dir.join("renamed.txt"), "two\n").unwrap();
    assert!(git::run(dir, &["commit", "-qam", "two"]).ok);
    let second = crate::files::file_history_page(dir, "renamed.txt", first.cursor, 1).unwrap();
    assert_eq!(second.entries[0].commit.sha, renamed);
    assert_eq!(second.entries[0].original_path.as_deref(), Some("file.txt"));
    assert_eq!(second.entries[0].path, "renamed.txt");
    let last = crate::files::file_history_page(dir, "renamed.txt", second.cursor, 1).unwrap();
    assert_eq!(last.entries[0].commit.sha, base);
    assert_eq!(last.entries[0].path, "file.txt");
    assert_eq!(last.entries[0].original_path, None);
    assert!(last.cursor.is_none());
}

#[test]
fn pull_request_templates_include_nested_templates_for_both_services() {
    let fixture = fixture("gitcraft-pr-template-selection-");
    let dir = fixture.path();
    std::fs::create_dir_all(dir.join(".github/PULL_REQUEST_TEMPLATE")).unwrap();
    std::fs::create_dir_all(dir.join(".gitlab/merge_request_templates")).unwrap();
    std::fs::write(dir.join(".github/PULL_REQUEST_TEMPLATE/Feature.md"), "Feature").unwrap();
    std::fs::write(dir.join(".gitlab/merge_request_templates/Fix.md"), "Fix").unwrap();
    let templates = crate::extras::pr_templates(dir);
    assert_eq!(templates.len(), 2);
    assert_eq!(templates[0].name, ".github/PULL_REQUEST_TEMPLATE/Feature.md");
    assert_eq!(templates[1].body, "Fix");
}

#[test]
fn range_diff_compares_patches_and_maintenance_writes_graph() {
    let fixture = fixture("gitcraft-range-maintenance-");
    let dir = fixture.path();
    let base = head(dir);
    std::fs::write(dir.join("file.txt"), "new line\n").unwrap();
    assert!(git::run(dir, &["commit", "-qam", "original subject"]).ok);
    let before = head(dir);
    assert!(git::run(dir, &["commit", "--amend", "-qm", "revised subject"]).ok);
    let after = head(dir);
    let output = crate::extras::range_diff(dir, &format!("{base}..{before}"), &format!("{base}..{after}")).unwrap();
    assert!(output.contains("original subject") && output.contains("revised subject"), "{output}");
    assert_eq!(head(dir), after);
    let graph = Engine::default().perform(&dir.to_string_lossy(), Action::MaintainRepository { task: "commitGraph".into() });
    assert!(graph.ok, "{}", graph.message);
    assert!(dir.join(".git/objects/info/commit-graph").is_file());
}

#[test]
fn blame_retains_the_prior_name_across_a_rename() {
    let example = fixture("gitcraft-blame-across-rename-");
    let dir = example.path();
    let previous = "draft résumé.txt";
    assert!(git::run(dir, &["mv", "file.txt", previous]).ok);
    let text: String = (1..=24).map(|line| format!("Line {line}\n")).collect();
    std::fs::write(dir.join(previous), &text).unwrap();
    assert!(git::run(dir, &["add", "--", previous]).ok);
    assert!(git::run(dir, &["commit", "-qm", "draft"]).ok);
    let revision = head(dir);
    assert!(git::run(dir, &["mv", previous, "ready.txt"]).ok);
    std::fs::write(dir.join("ready.txt"), format!("{text}Ready to publish\n")).unwrap();
    assert!(git::run(dir, &["commit", "-qam", "publish"]).ok);
    let rows = crate::files::blame(dir, "ready.txt", None, false).unwrap();
    let last = rows.last().unwrap();
    assert_eq!(last.sha, head(dir));
    let prior = last.previous.as_ref().unwrap();
    assert_eq!(prior.sha, revision);
    assert_eq!(prior.path, previous);
    assert_eq!(crate::files::blame(dir, &prior.path, Some(&prior.sha), false).unwrap().len(), 24);
}

#[test]
fn blame_keeps_the_prior_revision_for_repeated_porcelain_groups() {
    let repo = fixture("gitcraft-blame-repeat-");
    let dir = repo.path();
    let file = dir.join("lines.txt");
    let commit = |text: &str| {
        std::fs::write(&file, text).unwrap();
        assert!(git::run(dir, &["add", "lines.txt"]).ok);
        assert!(git::run(dir, &["commit", "-qm", "Update lines"]).ok);
        head(dir)
    };
    let before = commit("one\ntwo\nthree\nfour\nfive\n");
    let rewritten = commit("alpha\nbeta\ngamma\ndelta\nepsilon\n");
    commit("alpha\nbeta\nchanged\ndelta\nepsilon\n");
    let rows = crate::files::blame(dir, "lines.txt", Some("HEAD"), false).unwrap();
    for i in [0, 1, 3, 4] {
        let row = &rows[i];
        assert_eq!(row.sha, rewritten);
        let previous = row.previous.as_ref().unwrap();
        assert_eq!(previous.sha, before);
        assert_eq!(previous.path, "lines.txt");
    }
}

#[test]
fn blame_can_ignore_a_revision_and_respects_mailmap() {
    let fixture = fixture("gitcraft-blame-options-");
    let dir = fixture.path();
    let original = head(dir);
    std::fs::write(dir.join("file.txt"), "base  \n").unwrap();
    assert!(git::run(dir, &["commit", "-qam", "adjust whitespace"]).ok);
    let edited = head(dir);
    std::fs::write(dir.join(".git-blame-ignore-revs"), format!("{edited}\n")).unwrap();
    std::fs::write(dir.join(".mailmap"), "Canonical Tester <canonical@example.test> Test <test@example.com>\n").unwrap();
    let tracking = crate::files::blame(dir, "file.txt", None, false).unwrap();
    let ignoring = crate::files::blame(dir, "file.txt", None, true).unwrap();
    assert_eq!(tracking[0].sha, edited);
    assert_eq!(ignoring[0].sha, original);
    assert_eq!(ignoring[0].author, "Canonical Tester");
    assert_eq!(git::load_view_checked(dir, 10, &Default::default()).unwrap().commits[0].author, "Canonical Tester");
}

#[test]
fn fetching_and_pulling_apply_only_the_requested_changes() {
    let remote = fixture("gitcraft-pull-actions-remote-");
    let local = tempfile::tempdir().unwrap();
    let url = url::Url::from_file_path(remote.path()).unwrap();
    let clone = git::run(local.path(), &["clone", url.as_str(), "."]);
    assert!(clone.ok, "{}", clone.message());
    let unchanged = head(local.path());
    let engine = Engine::default();
    let path = local.path().to_string_lossy();
    for (file, mode) in [("incoming.txt", "ffonly"), ("next.txt", "ff")] {
        std::fs::write(remote.path().join(file), "from upstream\n").unwrap();
        assert!(git::run(remote.path(), &["add", file]).ok);
        assert!(git::run(remote.path(), &["commit", "-qm", file]).ok);
        if mode == "ffonly" {
            let result = engine.perform(&path, Action::Fetch);
            assert!(result.ok, "{}", result.message);
            assert_eq!(head(local.path()), unchanged);
            assert!(!local.path().join(file).exists());
        }
        let result = engine.perform(&path, Action::Pull { mode: mode.into(), autostash: None });
        assert!(result.ok, "{}", result.message);
        assert_eq!(head(local.path()), head(remote.path()));
        assert!(local.path().join(file).is_file());
    }
}

#[test]
fn stash_and_pull_keeps_colliding_untracked_files_in_the_saved_stash() {
    for (mode, local_file, incoming_file) in [
        ("ff", "collision.txt", "collision.txt"),
        ("ffonly", "collision.txt", "collision.txt"),
        ("rebase", "collision.txt", "collision.txt"),
        ("ffonly", "assets/local.txt", "assets"),
        ("ffonly", "assets", "assets/incoming.txt"),
    ] {
        let remote = fixture("gitcraft-pull-collision-remote-");
        let local = tempfile::tempdir().unwrap();
        let dir = local.path();
        let url = url::Url::from_file_path(remote.path()).unwrap();
        assert!(git::run(dir, &["clone", "-c", "core.autocrlf=false", url.as_str(), "."]).ok);
        assert!(git::run(dir, &["config", "user.name", "Test"]).ok);
        assert!(git::run(dir, &["config", "user.email", "test@example.com"]).ok);
        let old_head = head(dir);
        let incoming_path = remote.path().join(incoming_file);
        std::fs::create_dir_all(incoming_path.parent().unwrap()).unwrap();
        std::fs::write(incoming_path, "upstream\n").unwrap();
        assert!(git::run(remote.path(), &["add", incoming_file]).ok);
        assert!(git::run(remote.path(), &["commit", "-qm", "incoming"]).ok);
        let local_path = dir.join(local_file);
        std::fs::create_dir_all(local_path.parent().unwrap()).unwrap();
        std::fs::write(&local_path, "untracked local version\n").unwrap();

        let engine = Engine::default();
        let path = dir.to_str().unwrap();
        let blocked = engine.perform(path, Action::Pull { mode: mode.into(), autostash: Some(true) });
        assert!(!blocked.ok && (blocked.message.contains("untracked working tree files would be overwritten")
            || blocked.message.contains("would lose untracked files in them")
            || blocked.message.contains("would be overwritten by merge")), "{}", blocked.message);
        assert_eq!(head(dir), old_head);

        std::fs::write(dir.join("file.txt"), "local tracked edit\n").unwrap();
        let outcome = engine.perform_for_desktop(path, Action::StashAndPull { mode: mode.into(), initialize_submodules: false, review: None });
        let crate::actions::DesktopActionResult::PullIntegrated(result) = outcome else { panic!("Expected integration with a retained stash") };
        assert!(!result.ok && result.message.contains(local_file), "{mode}: {}", result.message);
        assert_eq!(head(dir), head(remote.path()));
        assert_eq!(std::fs::read_to_string(dir.join(incoming_file)).unwrap(), "upstream\n");
        assert_eq!(std::fs::read_to_string(dir.join("file.txt")).unwrap(), "base\n");
        assert!(!git::status(dir).conflicted);

        let activity = engine.log_entries().into_iter().rev().find_map(|entry| entry.pull).unwrap();
        let stash = activity.stash.unwrap();
        assert_eq!(activity.head, head(dir));
        assert_eq!(stash, git::run(dir, &["rev-parse", "refs/stash"]).stdout.trim());
        assert_eq!(git::run(dir, &["show", &format!("{stash}^3:{local_file}")]).stdout, "untracked local version\n");
        assert_eq!(git::run(dir, &["show", &format!("{stash}:file.txt")]).stdout, "local tracked edit\n");
        std::fs::write(dir.join(incoming_file), "new working edit\n").unwrap();
        let blocked = engine.perform(path, Action::StashBranch { index: 0, expected: Some(stash.clone()), name: "recovered".into() });
        assert!(!blocked.ok, "A checkout must protect the new edit to {incoming_file}");
        assert_eq!(head(dir), head(remote.path()));
        assert_eq!(std::fs::read_to_string(dir.join(incoming_file)).unwrap(), "new working edit\n");
        assert!(git::run(dir, &["restore", "--", incoming_file]).ok);
        let recovered = engine.perform(path, Action::StashBranch { index: 0, expected: Some(stash), name: "recovered".into() });
        assert!(recovered.ok, "{mode}: {}", recovered.message);
        assert_eq!(head(dir), old_head);
        assert_eq!(std::fs::read_to_string(local_path).unwrap(), "untracked local version\n");
        assert_eq!(std::fs::read_to_string(dir.join("file.txt")).unwrap(), "local tracked edit\n");
    }
}

#[test]
fn stash_and_pull_reapplies_untracked_files_and_staging_after_a_clean_integration_or_failed_fetch() {
    let remote = fixture("gitcraft-pull-restore-remote-");
    for fail_fetch in [false, true] {
        let local = tempfile::tempdir().unwrap();
        let dir = local.path();
        let git = |args: &[&str]| {
            let out = git::run(dir, args);
            assert!(out.ok, "{}", out.message());
            out.stdout.trim().to_owned()
        };
        let url = url::Url::from_file_path(remote.path()).unwrap();
        git(&["clone", "-c", "core.autocrlf=false", url.as_str(), "."]);
        git(&["config", "user.name", "Test"]);
        git(&["config", "user.email", "test@example.com"]);
        let old_head = head(dir);
        let incoming = if fail_fetch { "never-fetched.txt" } else { "incoming.txt" };
        std::fs::write(remote.path().join(incoming), "upstream\n").unwrap();
        assert!(git::run(remote.path(), &["add", incoming]).ok);
        assert!(git::run(remote.path(), &["commit", "-qm", "incoming"]).ok);
        if fail_fetch {
            let missing = url::Url::from_file_path(dir.join("missing-remote")).unwrap();
            git(&["remote", "set-url", "origin", missing.as_str()]);
        }

        std::fs::write(dir.join("previous.txt"), "older stash\n").unwrap();
        git(&["stash", "push", "--include-untracked", "-m", "previous"]);
        let previous = git(&["rev-parse", "refs/stash"]);
        std::fs::write(dir.join("file.txt"), "staged version\n").unwrap();
        git(&["add", "file.txt"]);
        std::fs::write(dir.join("file.txt"), "working version\n").unwrap();
        std::fs::write(dir.join("scratch.txt"), "untracked\n").unwrap();
        git(&["init", "-q", "nested"]);
        std::fs::write(dir.join("nested/local.txt"), "embedded repository data\n").unwrap();

        let engine = Engine::default();
        let result = engine.perform(dir.to_str().unwrap(), Action::StashAndPull { mode: "ffonly".into(), initialize_submodules: false, review: None });
        assert_eq!(result.ok, !fail_fetch, "{}", result.message);
        let expected = if fail_fetch { old_head } else { head(remote.path()) };
        assert_eq!(head(dir), expected);
        assert_eq!(git(&["show", ":file.txt"]), "staged version");
        assert_eq!(std::fs::read_to_string(dir.join("file.txt")).unwrap(), "working version\n");
        assert_eq!(std::fs::read_to_string(dir.join("scratch.txt")).unwrap(), "untracked\n");
        assert_eq!(std::fs::read_to_string(dir.join("nested/local.txt")).unwrap(), "embedded repository data\n");
        assert_eq!(git(&["rev-parse", "stash@{1}"]), previous);
        let activity = engine.log_entries().into_iter().find(|entry| entry.pull.is_some()).unwrap();
        assert_eq!(activity.ok, !fail_fetch);
        assert_eq!(activity.pull.unwrap().stash.as_deref(), Some(git(&["rev-parse", "refs/stash"]).as_str()));
    }
}

#[test]
fn stash_and_pull_refuses_to_overwrite_ignored_files_in_each_strategy() {
    for (mode, divergent) in [("ff", false), ("ffonly", false), ("rebase", false), ("ff", true), ("rebase", true)] {
        let remote = fixture("gitcraft-pull-ignored-remote-");
        let local = tempfile::tempdir().unwrap();
        let dir = local.path();
        let url = url::Url::from_file_path(remote.path()).unwrap();
        let git = |dir: &Path, args: &[&str]| {
            let out = git::run(dir, args);
            assert!(out.ok, "{args:?}: {}", out.message());
            out.stdout.trim().to_owned()
        };
        std::fs::write(remote.path().join(".gitignore"), "private\n").unwrap();
        git(remote.path(), &["add", ".gitignore"]);
        git(remote.path(), &["commit", "-qm", "ignore private files"]);
        git(dir, &["clone", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", url.as_str(), "."]);
        git(dir, &["config", "user.name", "Test"]);
        git(dir, &["config", "user.email", "test@example.com"]);
        let incoming_private = if mode == "rebase" && divergent {
            git(dir, &["config", "core.ignorecase", "yes"]);
            "PRIVATE"
        } else {
            "private"
        };
        if divergent {
            git(dir, &["commit", "--allow-empty", "-qm", "local commit"]);
        }
        let start = head(dir);
        std::fs::create_dir(dir.join("private")).unwrap();
        std::fs::write(dir.join("private/data.txt"), "ignored local data\n").unwrap();
        std::fs::write(dir.join("collision.txt"), "untracked local data\n").unwrap();
        std::fs::write(remote.path().join(incoming_private), "upstream file replacing a directory\n").unwrap();
        std::fs::write(remote.path().join("collision.txt"), "upstream change\n").unwrap();
        git(remote.path(), &["add", "-f", incoming_private, "collision.txt"]);
        git(remote.path(), &["commit", "-qm", "incoming"]);

        let engine = Engine::default();
        let action = || Action::StashAndPull { mode: mode.into(), initialize_submodules: false, review: None };
        let result = engine.perform(dir.to_str().unwrap(), action());
        assert!(!result.ok && result.message.contains("private"), "{mode}/{divergent}: {}", result.message);
        assert_eq!(head(dir), start);
        assert_eq!(std::fs::read_to_string(dir.join("private/data.txt")).unwrap(), "ignored local data\n");
        assert_eq!(std::fs::read_to_string(dir.join("collision.txt")).unwrap(), "untracked local data\n");
        assert!(!git(dir, &["stash", "show", "--include-untracked", "--name-only"]).contains("private"));

        std::fs::rename(dir.join("private"), dir.join("saved-private")).unwrap();
        // Keep a separate ignored file present while fetching the same upstream commit again.
        std::fs::write(dir.join(".git/info/exclude"), "saved-private/\n").unwrap();
        let result = engine.perform(dir.to_str().unwrap(), action());
        assert!(!result.ok && result.message.contains("collision.txt"), "{mode}/{divergent}: {}", result.message);
        assert_ne!(head(dir), start);
        assert_eq!(std::fs::read_to_string(dir.join(incoming_private)).unwrap(), "upstream file replacing a directory\n");
        assert_eq!(std::fs::read_to_string(dir.join("saved-private/data.txt")).unwrap(), "ignored local data\n");
    }
}

#[test]
fn stash_and_pull_protects_ignored_files_during_stash_cleanup() {
    let remote = fixture("gitcraft-stash-cleanup-");
    let local = tempfile::tempdir().unwrap();
    let dir = local.path();
    let git = |dir: &Path, args: &[&str]| {
        let out = git::run(dir, args);
        assert!(out.ok, "{args:?}: {}", out.message());
        out.stdout.trim().to_owned()
    };
    std::fs::write(remote.path().join("cache"), "tracked cache path\n").unwrap();
    std::fs::write(remote.path().join(".gitignore"), "cache/data\n").unwrap();
    git(remote.path(), &["add", "cache", ".gitignore"]);
    git(remote.path(), &["commit", "-qm", "track the cache path"]);
    let url = url::Url::from_file_path(remote.path()).unwrap();
    git(dir, &["clone", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", url.as_str(), "."]);
    git(dir, &["config", "user.name", "Test"]);
    git(dir, &["config", "user.email", "test@example.com"]);
    git(dir, &["rm", "cache"]);
    std::fs::create_dir(dir.join("cache")).unwrap();
    std::fs::write(dir.join("cache/data"), "ignored local data\n").unwrap();
    std::fs::write(dir.join("scratch"), "untracked local data\n").unwrap();
    let original = git(dir, &["status", "--porcelain=v1", "--ignored"]);

    let result = Engine::default().perform(dir.to_str().unwrap(), Action::StashAndPull {
        mode: "ffonly".into(), initialize_submodules: false, review: None,
    });
    assert!(!result.ok && result.message.contains("cache"), "{}", result.message);
    assert_eq!(git(dir, &["status", "--porcelain=v1", "--ignored"]), original);
    assert_eq!(std::fs::read_to_string(dir.join("cache/data")).unwrap(), "ignored local data\n");
    assert_eq!(std::fs::read_to_string(dir.join("scratch")).unwrap(), "untracked local data\n");
    assert!(git(dir, &["stash", "list"]).is_empty());
}

#[test]
fn stash_and_pull_does_not_integrate_an_upstream_excluded_by_its_fetch_refspec() {
    let remote = fixture("gitcraft-pull-excluded-upstream-");
    let local = tempfile::tempdir().unwrap();
    let dir = local.path();
    let git = |dir: &Path, args: &[&str]| {
        let out = git::run(dir, args);
        assert!(out.ok, "{args:?}: {}", out.message());
        out.stdout.trim().to_owned()
    };
    let url = url::Url::from_file_path(remote.path()).unwrap();
    git(dir, &["clone", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", url.as_str(), "."]);
    git(dir, &["config", "user.name", "Test"]);
    git(dir, &["config", "user.email", "test@example.com"]);
    let before = head(dir);
    std::fs::write(remote.path().join("incoming"), "excluded commit\n").unwrap();
    git(remote.path(), &["add", "incoming"]);
    git(remote.path(), &["commit", "-qm", "new upstream commit"]);
    git(dir, &["config", "--add", "remote.origin.fetch", "^refs/heads/ma*"]);
    std::fs::write(dir.join("scratch"), "keep local work\n").unwrap();

    let result = Engine::default().perform(dir.to_str().unwrap(), Action::StashAndPull {
        mode: "ffonly".into(), initialize_submodules: false, review: None,
    });
    assert!(!result.ok, "{}", result.message);
    assert_eq!(head(dir), before);
    assert_eq!(git(dir, &["rev-parse", "origin/main"]), before);
    assert!(!dir.join("incoming").exists());
    assert_eq!(std::fs::read_to_string(dir.join("scratch")).unwrap(), "keep local work\n");
    assert!(git(dir, &["for-each-ref", "refs/worktree/gitcraft"]).is_empty());

    git(remote.path(), &["branch", "excluded"]);
    git(dir, &["config", "--fixed-value", "--unset-all", "remote.origin.fetch", "^refs/heads/ma*"]);
    git(dir, &["config", "--add", "remote.origin.fetch", "^refs/heads/excluded"]);
    git(dir, &["config", "--add", "branch.main.merge", "refs/heads/excluded"]);
    let result = Engine::default().perform(dir.to_str().unwrap(), Action::StashAndPull {
        mode: "merge".into(), initialize_submodules: false, review: None,
    });
    assert!(!result.ok && result.message.contains("refs/heads/excluded"), "{}", result.message);
    assert_eq!(head(dir), before);
    assert!(!dir.join("incoming").exists());
    assert_eq!(std::fs::read_to_string(dir.join("scratch")).unwrap(), "keep local work\n");
    assert!(git(dir, &["for-each-ref", "refs/worktree/gitcraft"]).is_empty());
}

#[test]
fn stash_and_pull_uses_its_upstream_and_checks_the_merged_tree() {
    let remote = fixture("gitcraft-pull-merge-target-");
    let local = tempfile::tempdir().unwrap();
    let dir = local.path();
    let url = url::Url::from_file_path(remote.path()).unwrap();
    let git = |dir: &Path, args: &[&str]| {
        let out = git::run(dir, args);
        assert!(out.ok, "{args:?}: {}", out.message());
        out.stdout.trim().to_owned()
    };
    std::fs::write(remote.path().join("generated"), "old tracked file\n").unwrap();
    git(remote.path(), &["add", "generated"]);
    git(remote.path(), &["commit", "-qm", "old version"]);
    git(remote.path(), &["branch", "topic"]);
    git(dir, &["clone", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", url.as_str(), "."]);
    git(dir, &["config", "user.name", "Test"]);
    git(dir, &["config", "user.email", "test@example.com"]);
    git(dir, &["config", "pull.ff", "only"]);
    git(dir, &["rm", "generated"]);
    std::fs::write(dir.join(".gitignore"), "generated\nignored-build/\n").unwrap();
    git(dir, &["add", ".gitignore"]);
    git(dir, &["commit", "-qm", "ignore generated files"]);
    let before = head(dir);
    std::fs::write(dir.join("generated"), "keep my ignored version\n").unwrap();
    // The macOS CI filesystem rejects non-UTF-8 names at creation time.
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        std::fs::create_dir(dir.join("ignored-build")).unwrap();
        std::fs::write(dir.join("ignored-build").join(std::ffi::OsStr::from_bytes(b"cache-\xff")), "scratch data").unwrap();
    }
    std::fs::write(dir.join("scratch"), "working file\n").unwrap();
    git(dir, &["fetch", "origin", "topic"]);
    let other_fetch = git(dir, &["rev-parse", "FETCH_HEAD"]);
    std::fs::write(remote.path().join("incoming"), "upstream change\n").unwrap();
    git(remote.path(), &["add", "incoming"]);
    git(remote.path(), &["commit", "-qm", "new on main"]);

    let result = Engine::default().perform(dir.to_str().unwrap(), Action::StashAndPull { mode: "ff".into(), initialize_submodules: false, review: None });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git(dir, &["rev-parse", "HEAD^1"]), before);
    assert_eq!(git(dir, &["rev-parse", "HEAD^2"]), head(remote.path()));
    assert_eq!(git(dir, &["rev-parse", "origin/main"]), head(remote.path()));
    assert_eq!(git(dir, &["rev-parse", "FETCH_HEAD"]), other_fetch);
    assert_eq!(std::fs::read_to_string(dir.join("generated")).unwrap(), "keep my ignored version\n");
    assert_eq!(std::fs::read_to_string(dir.join("scratch")).unwrap(), "working file\n");
}

#[test]
fn stash_and_pull_protects_ignored_intermediate_and_relocated_rebase_paths_from_a_subfolder() {
    for (destination, rename_detection) in [(None, true), (Some("new"), true), (Some(""), true), (Some("new"), false)] {
        let remote = fixture("gitcraft-pull-ignored-replay-");
        let local = tempfile::tempdir().unwrap();
        let dir = local.path();
        let url = url::Url::from_file_path(remote.path()).unwrap();
        let git = |dir: &Path, args: &[&str]| {
            let out = git::run(dir, args);
            assert!(out.ok, "{args:?}: {}", out.message());
        };
        std::fs::create_dir(remote.path().join("old")).unwrap();
        std::fs::write(remote.path().join("old/tracked.txt"), "stays tracked\n").unwrap();
        std::fs::write(remote.path().join(".gitignore"), "private.txt\n").unwrap();
        git(remote.path(), &["add", ".gitignore", "old"]);
        git(remote.path(), &["commit", "-qm", "ignore the local file"]);
        git(dir, &["clone", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", url.as_str(), "."]);
        git(dir, &["config", "user.name", "Test"]);
        git(dir, &["config", "user.email", "test@example.com"]);
        git(dir, &["config", "merge.directoryRenames", "true"]);
        if !rename_detection {
            git(dir, &["config", "merge.renames", "false"]);
        }
        std::fs::write(dir.join("old/private.txt"), "historical temporary content\n").unwrap();
        git(dir, &["add", "-f", "old/private.txt"]);
        git(dir, &["commit", "-qm", "temporarily track the file"]);
        if rename_detection {
            git(dir, &["rm", "old/private.txt"]);
            git(dir, &["commit", "-qm", "remove the tracked file"]);
        }
        let before = head(dir);
        let ignored = if let Some(destination) = destination {
            let destination_file = if destination.is_empty() {
                "tracked.txt"
            } else {
                std::fs::create_dir(dir.join(destination)).unwrap();
                std::fs::create_dir(remote.path().join(destination)).unwrap();
                "new/tracked.txt"
            };
            git(remote.path(), &["mv", "old/tracked.txt", destination_file]);
            git(remote.path(), &["commit", "-qm", "rename the directory upstream"]);
            dir.join(destination).join("private.txt")
        } else {
            dir.join("old/private.txt")
        };
        std::fs::write(&ignored, "ignored local content\n").unwrap();
        std::fs::write(dir.join("scratch.txt"), "untracked local content\n").unwrap();
        let engine = Engine::default();
        if destination.is_none() {
            let result = engine.perform(dir.join("old").to_str().unwrap(), Action::StashAndPull { mode: "rebase".into(), initialize_submodules: false, review: None });
            assert!(result.ok, "An already-integrated upstream needs no replay: {}", result.message);
            git(remote.path(), &["commit", "--allow-empty", "-qm", "diverge upstream"]);
        }

        let result = engine.perform(dir.join("old").to_str().unwrap(), Action::StashAndPull { mode: "rebase".into(), initialize_submodules: false, review: None });
        if rename_detection {
            assert!(!result.ok && (result.message.contains("private.txt") || result.message.contains("new/")), "{}", result.message);
            assert_eq!(head(dir), before);
        } else {
            assert!(result.ok, "{}", result.message);
            assert_ne!(head(dir), before);
            assert_eq!(std::fs::read_to_string(dir.join("old/private.txt")).unwrap(), "historical temporary content\n");
        }
        assert_eq!(std::fs::read_to_string(ignored).unwrap(), "ignored local content\n");
        assert_eq!(std::fs::read_to_string(dir.join("scratch.txt")).unwrap(), "untracked local content\n");
    }
}

#[test]
fn stash_and_pull_rebases_a_root_file_move_with_unrelated_ignored_files() {
    let remote = fixture("gitcraft-pull-root-move-");
    let local = tempfile::tempdir().unwrap();
    let dir = local.path();
    let git = |dir: &Path, args: &[&str]| {
        let out = git::run(dir, args);
        assert!(out.ok, "{args:?}: {}", out.message());
    };
    std::fs::write(remote.path().join(".gitignore"), "cache/\n").unwrap();
    git(remote.path(), &["add", ".gitignore"]);
    git(remote.path(), &["commit", "-qm", "ignore cache"]);
    let url = url::Url::from_file_path(remote.path()).unwrap();
    git(dir, &["clone", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", url.as_str(), "."]);
    git(dir, &["config", "user.name", "Test"]);
    git(dir, &["config", "user.email", "test@example.com"]);
    std::fs::write(dir.join("local.txt"), "local commit\n").unwrap();
    git(dir, &["add", "local.txt"]);
    git(dir, &["commit", "-qm", "add local file"]);
    std::fs::create_dir(dir.join("cache")).unwrap();
    std::fs::write(dir.join("cache/local.txt"), "ignored file\n").unwrap();
    std::fs::write(dir.join("scratch"), "keep work\n").unwrap();
    std::fs::create_dir(remote.path().join("nested")).unwrap();
    git(remote.path(), &["mv", "file.txt", "nested/file.txt"]);
    git(remote.path(), &["commit", "-qm", "move a root file"]);

    let result = Engine::default().perform(dir.to_str().unwrap(), Action::StashAndPull {
        mode: "rebase".into(), initialize_submodules: false, review: None,
    });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(dir, &["rev-parse", "HEAD^"]).stdout.trim(), head(remote.path()));
    assert_eq!(std::fs::read_to_string(dir.join("cache/local.txt")).unwrap(), "ignored file\n");
    assert_eq!(std::fs::read_to_string(dir.join("nested/file.txt")).unwrap(), "base\n");
    assert_eq!(std::fs::read_to_string(dir.join("scratch")).unwrap(), "keep work\n");
}

#[test]
fn stash_and_pull_restores_local_changes_when_a_submodule_checkout_lags() {
    let source = fixture("gitcraft-pull-module-source-");
    let remote = fixture("gitcraft-pull-module-remote-");
    let local = tempfile::tempdir().unwrap();
    let dir = local.path();
    let git = |dir: &Path, args: &[&str]| {
        let out = git::run(dir, args);
        assert!(out.ok, "{args:?}: {}", out.message());
        out.stdout.trim().to_owned()
    };
    let source_url = url::Url::from_file_path(source.path()).unwrap();
    std::fs::write(source.path().join(".gitignore"), "ignored.cache\n").unwrap();
    git(source.path(), &["add", ".gitignore"]);
    git(source.path(), &["commit", "-qm", "ignore the local cache"]);
    git(remote.path(), &["-c", "protocol.file.allow=always", "submodule", "add", source_url.as_str(), "module"]);
    git(remote.path(), &["commit", "-qm", "add submodule"]);
    let module_before = head(source.path());
    let url = url::Url::from_file_path(remote.path()).unwrap();
    git(dir, &["clone", "-c", "core.autocrlf=false", url.as_str(), "."]);
    git(dir, &["config", "user.name", "Test"]);
    git(dir, &["config", "user.email", "test@example.com"]);
    git(dir, &["config", "submodule.recurse", "false"]);
    git(dir, &["config", "fetch.recurseSubmodules", "false"]);
    git(dir, &["-c", "protocol.file.allow=always", "submodule", "update", "--init"]);

    std::fs::write(source.path().join("ignored.cache"), "upstream cache\n").unwrap();
    git(source.path(), &["add", "-f", "ignored.cache"]);
    git(source.path(), &["commit", "-qm", "advance submodule"]);
    let module_after = head(source.path());
    git(remote.path(), &["-c", "protocol.file.allow=always", "submodule", "update", "--remote"]);
    git(remote.path(), &["commit", "-qam", "record new submodule revision"]);
    std::fs::write(dir.join("file.txt"), "staged change\n").unwrap();
    git(dir, &["add", "file.txt"]);
    std::fs::write(dir.join("scratch.txt"), "untracked\n").unwrap();

    let engine = Engine::default();
    let repo = dir.to_str().unwrap();
    let result = engine.perform(repo, Action::StashAndPull { mode: "ffonly".into(), initialize_submodules: false, review: None });
    assert!(result.ok, "{}", result.message);
    assert_eq!(head(dir), head(remote.path()));
    assert_eq!(head(&dir.join("module")), module_before);
    assert!(git(dir, &["ls-files", "--stage", "module"]).contains(&module_after));
    assert_eq!(git(dir, &["show", ":file.txt"]), "staged change");
    assert_eq!(std::fs::read_to_string(dir.join("scratch.txt")).unwrap(), "untracked\n");
    let module = dir.join("module");
    std::fs::write(module.join("ignored.cache"), "local cache\n").unwrap();
    git(dir, &["config", "submodule.module.update", "none"]);
    let skipped = engine.perform(repo, Action::AutoUpdateSubmodules);
    assert!(skipped.ok, "{}", skipped.message);
    assert_eq!(head(&module), module_before);
    assert!(!git::run(&module, &["cat-file", "-e", &module_after]).ok);
    git(dir, &["config", "--unset", "submodule.module.update"]);
    git(&module, &["config", "remote.origin.fetch", "refs/heads/stale:refs/remotes/origin/stale"]);
    let blocked = engine.perform(repo, Action::AutoUpdateSubmodules);
    assert!(!blocked.ok && blocked.message.contains("ignored.cache"), "{}", blocked.message);
    assert!(git::run(&module, &["cat-file", "-e", &module_after]).ok);
    assert!(git(&module, &["for-each-ref", "refs/worktree/gitcraft"]).is_empty());
    assert_eq!(head(&module), module_before);
    assert_eq!(std::fs::read_to_string(module.join("ignored.cache")).unwrap(), "local cache\n");

    std::fs::remove_file(module.join("ignored.cache")).unwrap();
    git(&module, &["config", "user.name", "Test"]);
    git(&module, &["config", "user.email", "test@example.com"]);
    git(&module, &["config", "commit.gpgsign", "false"]);
    git(&module, &["config", "core.autocrlf", "false"]);
    git(&module, &["switch", "-qc", "local-module-work"]);
    std::fs::write(module.join("local.txt"), "local commit\n").unwrap();
    git(&module, &["add", "local.txt"]);
    git(&module, &["commit", "-qm", "keep local submodule work"]);
    git(dir, &["config", "submodule.recurse", "true"]);
    git(dir, &["config", "submodule.module.update", "none"]);
    git(remote.path(), &["-c", "protocol.file.allow=always", "submodule", "add", source_url.as_str(), "new-module"]);
    git(remote.path(), &["commit", "-qm", "add another submodule"]);
    let result = engine.perform(repo, Action::StashAndPull { mode: "rebase".into(), initialize_submodules: false, review: None });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git(&module, &["rev-parse", "HEAD^"]), module_after);
    assert_eq!(std::fs::read_to_string(module.join("local.txt")).unwrap(), "local commit\n");
    assert!(git(&module, &["for-each-ref", "refs/worktree/gitcraft"]).is_empty());
    let rebased_module = head(&module);
    let new_module = dir.join("new-module");
    assert!(!new_module.join(".git").exists());

    std::fs::create_dir_all(&new_module).unwrap();
    let local_file = new_module.join("local-file.txt");
    std::fs::write(&local_file, "keep this file\n").unwrap();
    let blocked = engine.perform(repo, Action::StashAndPull { mode: "rebase".into(), initialize_submodules: true, review: None });
    assert!(!blocked.ok && blocked.message.contains("new-module"), "{}", blocked.message);
    assert_eq!(std::fs::read_to_string(&local_file).unwrap(), "keep this file\n");
    assert!(!new_module.join(".git").exists());
    std::fs::remove_file(local_file).unwrap();
    let summary = engine.log_entries().into_iter().rev().find(|entry| entry.pull.is_some()).unwrap();
    assert!(!summary.ok && summary.output.contains("new-module"), "{}", summary.output);

    // Seed the clone in Git's submodule storage without enabling file
    // transport for the application or depending on a live remote.
    git(dir, &["-c", "protocol.file.allow=always", "submodule", "update", "--init", "--", "new-module"]);
    git(dir, &["submodule", "deinit", "--", "new-module"]);
    assert!(!new_module.join(".git").exists());

    let result = engine.perform(repo, Action::StashAndPull { mode: "rebase".into(), initialize_submodules: true, review: None });
    assert!(result.ok, "{}", result.message);
    assert_eq!(head(&new_module), module_after);
    assert_eq!(head(&module), rebased_module);
}

#[test]
fn pull_rebase_autostash_restores_dirty_tracked_changes() {
    let remote = fixture("gitcraft-pull-autostash-remote-");
    let local = tempfile::tempdir().unwrap();
    let url = url::Url::from_file_path(remote.path()).unwrap();
    let clone = git::run(local.path(), &["clone", "-c", "core.autocrlf=false", url.as_str(), "."]);
    assert!(clone.ok, "{}", clone.message());
    assert!(git::run(local.path(), &["config", "user.name", "Autostash Fixture"]).ok);
    assert!(git::run(local.path(), &["config", "user.email", "autostash@example.test"]).ok);
    std::fs::write(remote.path().join("incoming.txt"), "from upstream\n").unwrap();
    assert!(git::run(remote.path(), &["add", "incoming.txt"]).ok);
    assert!(git::run(remote.path(), &["commit", "-qm", "incoming"]).ok);
    let edit = "local unstaged edit\n";
    std::fs::write(local.path().join("file.txt"), edit).unwrap();
    let engine = Engine::default();
    let result = engine.perform(&local.path().to_string_lossy(), Action::Pull { mode: "rebase".into(), autostash: Some(true) });
    assert!(result.ok, "{}", result.message);
    assert_eq!(head(local.path()), head(remote.path()));
    assert_eq!(std::fs::read_to_string(local.path().join("file.txt")).unwrap(), edit);
    let log = engine.log_entries();
    let entry = log.iter().find(|entry| entry.pull.is_some()).unwrap();
    assert!(entry.ok);
    assert!(entry.output.contains("Reapply · Git restored the local changes."), "{}", entry.output);
    assert!(entry.pull.as_ref().unwrap().stash.is_none());
}

#[test]
fn stash_restore_retries_index_refusal_and_keeps_conflicting_stash() {
    for pop in [false, true] {
        let fixture = fixture("gitcraft-stash-conflict-");
        let dir = fixture.path();
        let git = |args: &[&str]| {
            let out = git::run(dir, args);
            assert!(out.ok, "{}", out.message());
            out.stdout.trim().to_owned()
        };
        std::fs::write(dir.join("file.txt"), "from stash\n").unwrap();
        git(&["add", "file.txt"]);
        git(&["stash", "push", "-qm", "staged edit"]);
        let saved = git(&["rev-parse", "refs/stash"]);
        std::fs::write(dir.join("file.txt"), "from main\n").unwrap();
        git(&["commit", "-qam", "upstream edit"]);

        let refusal = git::run(dir, &["stash", "apply", "--index", "stash@{0}"]);
        assert!(!refusal.ok && refusal.stderr.contains("Try without --index."));
        assert!(git(&["status", "--short"]).is_empty());
        let engine = Engine::default();
        let path = dir.to_str().unwrap();
        let expected = Some(saved.clone());
        let action = if pop { Action::StashPop { index: 0, expected, without_index: false } }
            else { Action::StashApply { index: 0, expected, without_index: false } };
        let result = engine.perform_for_desktop(path, action);
        let crate::actions::DesktopActionResult::StashConflicts { result, recovery } = result else { panic!("Expected desktop recovery context") };
        assert!(result.needs_stash_resolution(), "{}", result.message);
        assert_eq!(recovery.kind, if pop { crate::actions::StashRecoveryKind::Pop } else { crate::actions::StashRecoveryKind::Apply });
        assert_eq!(recovery.stash_sha.as_deref(), Some(saved.as_str()));
        assert_eq!(recovery.paths, ["file.txt"]);
        assert_eq!(recovery.stash_paths, ["file.txt"]);
        let drop = engine.perform(path, Action::StashDrop { index: 0, expected: Some(saved.clone()) });
        assert!(!drop.ok && drop.message.contains("unmerged"));
        assert_eq!(git(&["rev-parse", "refs/stash"]), saved);
        let info = crate::rewrite::conflict_info(dir, "file.txt");
        assert_eq!(info.ours.as_deref(), Some("from main\n"));
        assert_eq!(info.theirs.as_deref(), Some("from stash\n"));
        assert_eq!(info.theirs_label, "Stashed changes");
        let saved_resolution = engine.perform(path, Action::SaveResolved { stages: Some(info.stages.clone()),
            file: "file.txt".into(), content: "from stash\n".into(), expected: Some(info.working_token), utf8: None,
        });
        assert!(saved_resolution.ok, "{}", saved_resolution.message);
        assert!(git(&["ls-files", "--unmerged"]).is_empty());
        assert_eq!(git(&["show", ":file.txt"]), "from stash");
        assert_eq!(git(&["rev-parse", "refs/stash"]), saved);
    }
}

#[test]
fn pull_autostash_conflict_advances_head_and_preserves_local_edits() {
    let remote = fixture("gitcraft-pull-stash-remote-");
    for mode in ["ff", "ffonly", "rebase"] {
        let local = tempfile::tempdir().unwrap();
        let dir = local.path();
        let url = url::Url::from_file_path(remote.path()).unwrap();
        assert!(git::run(dir, &["clone", "-c", "core.autocrlf=false", url.as_str(), "."]).ok);
        assert!(git::run(dir, &["config", "user.name", "Test"]).ok);
        assert!(git::run(dir, &["config", "user.email", "test@example.com"]).ok);
        let old_head = head(dir);
        std::fs::write(remote.path().join("file.txt"), format!("upstream {mode}\n")).unwrap();
        assert!(git::run(remote.path(), &["commit", "-qam", "upstream edit"]).ok);
        std::fs::write(dir.join("file.txt"), "local edit\n").unwrap();
        let engine = Engine::default();
        let path = dir.to_str().unwrap();
        let blocked = engine.perform(path, Action::Pull { mode: mode.into(), autostash: Some(false) });
        assert!(!blocked.ok && !blocked.needs_stash_resolution(), "{}", blocked.message);
        assert_eq!(head(dir), old_head);
        let result = engine.perform_for_desktop(path, Action::Pull { mode: mode.into(), autostash: Some(true) });
        let crate::actions::DesktopActionResult::StashConflicts { result, recovery } = result else { panic!("Expected pull recovery for {mode}") };
        assert!(result.needs_stash_resolution(), "{mode}: {}", result.message);
        assert_eq!(head(dir), head(remote.path()));
        assert!(git::status(dir).conflicted);
        assert_eq!(recovery.kind, crate::actions::StashRecoveryKind::Pull);
        let stash = git::run(dir, &["rev-parse", "refs/stash"]).stdout;
        assert_eq!(recovery.stash_sha.as_deref(), Some(stash.trim()), "{mode}");
        assert_eq!(recovery.paths, ["file.txt"]);
        assert_eq!(git::run(dir, &["show", "stash@{0}:file.txt"]).stdout.trim(), "local edit");
        let entry = engine.log_entries().into_iter().rev().find(|entry| entry.pull.is_some()).unwrap();
        assert!(entry.output.contains("Stash · Git saved") && entry.output.contains("Pull · Updated")
            && entry.output.contains("Reapply · Git hit conflicts"), "{}", entry.output);
        let activity = entry.pull.unwrap();
        assert_eq!(activity.stash.as_deref(), Some(stash.trim()));
        assert_eq!(activity.head, head(dir));
        assert!(activity.conflicted);
    }
}

#[test]
fn abort_merge_reports_what_remains_in_working_changes() {
    let repo = fixture("gitcraft-abort-status-");
    let dir = repo.path();
    let run = |args: &[&str]| assert!(git::run(dir, args).ok);
    run(&["switch", "-qc", "feature"]);
    std::fs::write(dir.join("file.txt"), "feature\n").unwrap();
    run(&["commit", "-qam", "feature"]);
    run(&["switch", "main"]);
    std::fs::write(dir.join("file.txt"), "main\n").unwrap();
    run(&["commit", "-qam", "main"]);
    std::fs::write(dir.join("keep.txt"), "untracked\n").unwrap();
    assert!(!git::run(dir, &["merge", "--no-edit", "feature"]).ok);
    let engine = Engine::default();
    let git_dir = git::run(dir, &["rev-parse", "--git-dir"]);
    let merge_head = git::read_merge_head(&dir.join(git_dir.stdout.trim())).unwrap();
    let expected_head = head(dir);
    let stale = engine.perform(dir.to_str().unwrap(), Action::AbortMerge { head: expected_head.clone(), merge_head: expected_head.clone() });
    assert!(!stale.ok);
    assert!(git::status(dir).conflicted);
    let result = engine.perform(dir.to_str().unwrap(), Action::AbortMerge { head: expected_head, merge_head });
    assert!(result.ok, "{}", result.message);
    assert!(result.message.contains("0 staged and 1 unstaged entries remain"), "{}", result.message);
    assert_eq!(std::fs::read_to_string(dir.join("keep.txt")).unwrap(), "untracked\n");
    assert!(!git::status(dir).conflicted);
}

#[test]
fn aborting_a_rebase_or_cherry_pick_requires_the_reviewed_operation() {
    for rebase in [false, true] {
        let fixture = fixture("gitcraft-reviewed-abort-");
        let dir = fixture.path();
        let run = |args: &[&str]| assert!(git::run(dir, args).ok, "{args:?}");
        run(&["switch", "-qc", "topic"]);
        std::fs::write(dir.join("file.txt"), "from topic\n").unwrap();
        run(&["commit", "-qam", "Topic edit"]);
        run(&["switch", "main"]);
        std::fs::write(dir.join("file.txt"), "from main\n").unwrap();
        run(&["commit", "-qam", "Main edit"]);
        let operation = if rebase {
            run(&["switch", "topic"]);
            assert!(!git::run(dir, &["rebase", "main"]).ok);
            "rebasing"
        } else {
            assert!(!git::run(dir, &["cherry-pick", "topic"]).ok);
            "cherry-picking"
        };
        let git_dir = git::run(dir, &["rev-parse", "--git-dir"]);
        let token = git::read_abort_token(&dir.join(git_dir.stdout.trim()), operation).unwrap();
        let current_head = head(dir);
        let action = |token: String| {
            let expected = git::AbortGuard { head: current_head.clone(), token };
            if rebase { Action::AbortRebase { expected } }
            else { Action::Sequencer { operation: "cherry-pick".into(), command: "abort".into(), expected: Some(expected) } }
        };
        let engine = Engine::default();
        let path = dir.to_str().unwrap();
        let stale = engine.perform(path, action("stale operation".into()));
        assert!(!stale.ok && stale.message.contains("operation changed"));
        assert!(git::status(dir).conflicted);
        let same = engine.perform(path, action(token));
        assert!(same.ok, "{}", same.message);
        assert!(!git::status(dir).conflicted);
    }
}

#[test]
fn typed_pull_autostash_distinguishes_an_empty_value_from_an_absent_key() {
    let fixture = fixture("gitcraft-autostash-config-");
    let dir = fixture.path();
    let keys = ["pull.autoStash".into(), "rebase.autoStash".into()];
    assert!(git::run(dir, &["config", "rebase.autoStash", "true"]).ok);
    assert!(!crate::prefs::config_get(Some(dir), "local", &keys).contains_key("pull.autoStash"));
    assert!(git::run(dir, &["config", "pull.autoStash", ""]).ok);
    let values = crate::prefs::config_get(Some(dir), "local", &keys);
    assert_eq!(values["pull.autoStash"], "false");
    assert_eq!(values["rebase.autoStash"], "true");
}

#[test]
fn staging_and_unstaging_many_long_paths_stays_within_the_command_line_limit() {
    let fixture = fixture("gitcraft-many-paths-");
    let dir = fixture.path();
    let paths: Vec<String> = (0..600).map(|n| format!("{n:04}-{}.txt", "long-name".repeat(8))).collect();
    for path in &paths {
        std::fs::write(dir.join(path), "x").unwrap();
    }
    let engine = Engine::default();
    let repo = dir.to_str().unwrap();
    let staged = engine.perform(repo, Action::Stage { paths: paths.clone() });
    assert!(staged.ok, "{}", staged.message);
    assert_eq!(git::status(dir).staged.len(), paths.len());
    let unstaged = engine.perform(repo, Action::Unstage { paths: paths.clone() });
    assert!(unstaged.ok, "{}", unstaged.message);
    assert!(git::status(dir).staged.is_empty());
}

#[test]
fn discarding_several_files_refuses_a_staged_rename_among_them_and_changes_nothing() {
    let fixture = fixture("gitcraft-discard-rename-");
    let dir = fixture.path();
    let run = |args: &[&str]| { let out = git::run(dir, args); assert!(out.ok, "{}", out.stderr); out.stdout };
    std::fs::write(dir.join("old.txt"), "one\ntwo\nthree\n").unwrap();
    std::fs::write(dir.join("other.txt"), "other\n").unwrap();
    run(&["add", "-A"]);
    run(&["commit", "-qm", "base"]);
    run(&["mv", "old.txt", "new.txt"]);
    std::fs::write(dir.join("new.txt"), "one\ntwo\nthree\nedit\n").unwrap();
    std::fs::write(dir.join("other.txt"), "changed\n").unwrap();
    let before = run(&["status", "--porcelain"]);
    let engine = Engine::default();
    let result = engine.perform(dir.to_str().unwrap(), Action::Discard { paths: vec!["new.txt".into(), "other.txt".into()] });
    assert!(!result.ok, "{}", result.message);
    assert_eq!(run(&["status", "--porcelain"]), before);
    assert!(run(&["stash", "list"]).is_empty());
}

#[test]
fn composing_from_a_folder_below_the_root_commits_the_planned_files() {
    let folder = tempfile::Builder::new().prefix("gitcraft-compose-subfolder-").tempdir().unwrap();
    let path = folder.path();
    for args in [vec!["init", "-q", "-b", "main"], vec!["config", "user.name", "Test"], vec!["config", "user.email", "test@example.com"], vec!["config", "commit.gpgsign", "false"]] {
        assert!(git::run(path, &args).ok);
    }
    std::fs::create_dir(path.join("sub")).unwrap();
    std::fs::write(path.join("sub/new.txt"), "new\n").unwrap();
    // The plan names files from the top of the working tree, however the repository was opened.
    let commits = vec![crate::ai::ComposedCommit { summary: "add".into(), description: String::new(), files: vec!["sub/new.txt".into()] }];
    let result = Engine::default().perform(&path.join("sub").to_string_lossy(), Action::ComposeCommits { commits, source: None });
    assert!(result.ok, "{}", result.message);
    assert_eq!(git::run(path, &["ls-files"]).stdout.trim(), "sub/new.txt");
}

#[test]
fn a_recompose_plan_made_from_a_subfolder_names_files_from_the_root() {
    let folder = tempfile::Builder::new().prefix("gitcraft-recompose-subfolder-").tempdir().unwrap();
    let path = folder.path();
    for args in [vec!["init", "-q", "-b", "main"], vec!["config", "user.name", "Test"], vec!["config", "user.email", "test@example.com"], vec!["config", "commit.gpgsign", "false"], vec!["config", "diff.relative", "true"], vec!["commit", "--allow-empty", "-qm", "base"]] {
        assert!(git::run(path, &args).ok);
    }
    std::fs::create_dir(path.join("sub")).unwrap();
    // A private file alone needs no AI request.
    std::fs::write(path.join("sub/.env"), "KEY=value\n").unwrap();
    assert!(git::run(path, &["add", "-A"]).ok);
    assert!(git::run(path, &["commit", "-qm", "private"]).ok);
    let commits = crate::ai::compose_tree(&path.join("sub"), "HEAD~1", "HEAD").unwrap();
    assert_eq!(commits.iter().flat_map(|commit| &commit.files).collect::<Vec<_>>(), ["sub/.env"]);
}

#[test]
fn audit_checkout_history_rejects_external_moves_and_keeps_retryable_records() {
    let folder = fixture("gitcraft-audit-history-");
    let d = folder.path();
    let repo = d.to_str().unwrap();
    let engine = Engine::default();
    let g = |args: &[&str]| assert!(git::run(d, args).ok, "{args:?}");
    g(&["branch", "topic"]);
    g(&["branch", "other"]);
    assert!(engine.perform(repo, Action::Checkout { target: "topic".into(), changes: Default::default(), branch: true }).ok);
    g(&["switch", "-q", "other"]);
    assert!(!engine.perform(repo, Action::Undo).ok);
    assert_eq!(current_branch(d), "other");
    g(&["switch", "-q", "topic"]);
    g(&["commit", "--allow-empty", "-qm", "external"]);
    let advanced = head(d);
    assert!(!engine.perform(repo, Action::Undo).ok);
    assert_eq!(head(d), advanced);
    g(&["reset", "--soft", "HEAD~"]);
    assert!(engine.perform(repo, Action::Undo).ok);
    g(&["branch", "-f", "topic", &advanced]);
    assert!(!engine.perform(repo, Action::Redo).ok);
    assert_eq!(current_branch(d), "main");
    g(&["branch", "-f", "topic", "main"]);
    assert!(engine.perform(repo, Action::Redo).ok);
    assert_eq!(current_branch(d), "topic");
}

#[test]
fn audit_discard_review_rejects_rewritten_contents_with_identical_status() {
    let folder = fixture("gitcraft-audit-review-");
    let dir = folder.path();
    let file = dir.join("file.txt");
    std::fs::write(&file, b"before\n").unwrap();
    let action = Action::DiscardReviewed {
        head: head(dir), branch: "refs/heads/main".into(), status: git::try_status(dir).unwrap(), snapshot: crate::actions::discard_snapshot(dir, None).unwrap(),
    };
    std::fs::write(&file, b"edited\n").unwrap();
    let result = Engine::default().perform(dir.to_str().unwrap(), action);
    assert!(!result.ok, "{}", result.message);
    assert_eq!(std::fs::read(file).unwrap(), b"edited\n");
}

#[test]
fn audit_checkout_discard_keeps_edits_if_a_worktree_owns_the_target() {
    let folder = fixture("gitcraft-audit-occupied-");
    let dir = folder.path();
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("linked");
    assert!(git::run(dir, &["worktree", "add", "-q", "-b", "busy", target.to_str().unwrap()]).ok);
    let file = dir.join("file.txt");
    std::fs::write(&file, b"staged\n").unwrap();
    assert!(git::run(dir, &["add", "file.txt"]).ok);
    std::fs::write(&file, b"unstaged\n").unwrap();
    let action = Action::Checkout { target: "busy".into(), branch: true, changes: crate::actions::CheckoutChanges::Discard(crate::actions::discard_snapshot(dir, None).unwrap()) };
    assert!(!Engine::default().perform(dir.to_str().unwrap(), action).ok);
    assert_eq!(git::run(dir, &["show", ":file.txt"]).stdout, "staged\n");
    assert_eq!(std::fs::read(file).unwrap(), b"unstaged\n");
    assert!(crate::discard_backups::list(dir).unwrap().is_empty());
}

#[test]
fn selected_discard_restores_only_the_selected_path() {
    let repo = fixture("discard-selection");
    let d = repo.path();
    let engine = Engine::default();
    std::fs::write(d.join("other"),"base").unwrap();
    git::run(d,&["add","other"]);
    git::run(d,&["commit","-qm","other"]);
    std::fs::write(d.join("other"),"unrelated").unwrap();
    git::run(d,&["add","other"]);
    std::fs::write(d.join("file.txt"),"selected").unwrap();
    let path = d.to_string_lossy();
    let result = engine.perform(&path,Action::Discard {paths:vec!["file.txt".into()]});
    assert!(result.ok,"{}",result.message);
    git::run(d,&["reset","-q","HEAD","--","other"]);
    let result = engine.perform(&path,Action::Undo);
    assert!(result.ok,"{}",result.message);
    assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap(),"selected");
    assert_eq!(std::fs::read_to_string(d.join("other")).unwrap(),"unrelated");
    assert!(git::run(d,&["diff","--cached","--quiet"]).ok);
}

#[test]
fn untracked_collision_blocks_every_stash_restore_before_changes() {
    let repo = fixture("stash-collision");
    let d = repo.path();
    std::fs::write(d.join("file.txt"),"pending").unwrap();
    std::fs::write(d.join("u.txt"),"stashed").unwrap();
    assert!(git::run(d,&["stash","push","-u"]).ok);
    std::fs::write(d.join("u.txt"),"local").unwrap();
    let engine = Engine::default();
    for action in [Action::StashApply {index:0, expected:None, without_index:false},
        Action::StashPop {index:0, expected:None, without_index:false},
        Action::StashBranch {index:0, expected:None, name:"recovery".into()}] {
        let result = engine.perform(&d.to_string_lossy(),action);
        assert!(!result.ok && result.message.contains("u.txt"),"{}",result.message);
        assert_eq!(git::run(d,&["branch","--show-current"]).stdout.trim(),"main");
        assert_eq!(std::fs::read_to_string(d.join("file.txt")).unwrap(),"base\n");
        assert_eq!(std::fs::read_to_string(d.join("u.txt")).unwrap(),"local");
        assert!(git::run(d,&["rev-parse","--verify","refs/stash"]).ok);
    }
}

#[test]
fn audit_empty_selected_discard_cannot_become_discard_all() {
    let folder = fixture("gitcraft-audit-empty-");
    let dir = folder.path();
    let file = dir.join("file.txt");
    std::fs::write(&file, b"keep\n").unwrap();
    let result = Engine::default().perform(dir.to_str().unwrap(), Action::Discard { paths: vec![] });
    assert!(!result.ok, "{}", result.message);
    assert_eq!(std::fs::read(file).unwrap(), b"keep\n");
}

#[test]
fn audit_checkout_confirmation_rejects_a_new_source_and_new_bytes() {
    use crate::actions::{CheckoutChanges, DesktopActionResult};
    let folder = fixture("gitcraft-audit-confirm-");
    let dir = folder.path();
    let repo = dir.to_str().unwrap();
    let engine = Engine::default();
    assert!(git::run(dir, &["branch", "topic"]).ok);
    assert!(git::run(dir, &["branch", "other"]).ok);
    let file = dir.join("scratch.txt");
    std::fs::write(&file, b"initial").unwrap();
    let checkout = |changes| Action::Checkout { target: "topic".into(), changes, branch: true };
    let DesktopActionResult::CheckoutReview { snapshot, .. } = engine.perform_for_desktop(repo, checkout(CheckoutChanges::Ask)) else {
        panic!("expected a review for the untracked file");
    };
    let confirm = || engine.perform(repo, checkout(CheckoutChanges::Discard(snapshot)));
    assert!(git::run(dir, &["switch", "-q", "other"]).ok);
    assert!(!confirm().ok);
    assert_eq!(current_branch(dir), "other");
    assert!(git::run(dir, &["switch", "-q", "main"]).ok);
    std::fs::write(&file, b"changed").unwrap();
    assert!(!confirm().ok);
    assert_eq!(std::fs::read(file).unwrap(), b"changed");
    assert!(crate::discard_backups::list(dir).unwrap().is_empty());
}

#[test]
fn audit_failed_switch_restores_the_index_worktree_and_untracked_files() {
    use crate::actions::{discard_snapshot, CheckoutChanges};
    let folder = fixture("gitcraft-audit-rollback-");
    let dir = folder.path();
    let repo = dir.to_str().unwrap();
    let engine = Engine::default();
    let g = |args: &[&str]| assert!(git::run(dir, args).ok, "{args:?}");
    g(&["switch", "-qc", "tracked"]);
    std::fs::write(dir.join("private.txt"), b"tracked\n").unwrap();
    g(&["add", "private.txt"]);
    g(&["commit", "-qm", "new file"]);
    g(&["switch", "-q", "main"]);
    std::fs::write(dir.join(".git/info/exclude"), b"/private.txt\n").unwrap();
    std::fs::write(dir.join("private.txt"), b"ignored\n").unwrap();
    std::fs::write(dir.join("file.txt"), b"stage\n").unwrap();
    g(&["add", "file.txt"]);
    std::fs::write(dir.join("file.txt"), b"working\n").unwrap();
    std::fs::write(dir.join("untracked"), b"other\n").unwrap();
    let snapshot = discard_snapshot(dir, None).unwrap();
    let result = engine.perform(repo, Action::Checkout {
        target: "tracked".into(), branch: true, changes: CheckoutChanges::Discard(snapshot),
    });
    assert!(!result.ok);
    assert_eq!(current_branch(dir), "main");
    assert_eq!(std::fs::read(dir.join("private.txt")).unwrap(), b"ignored\n");
    assert_eq!(git::run(dir, &["show", ":file.txt"]).stdout, "stage\n");
    assert_eq!(std::fs::read(dir.join("file.txt")).unwrap(), b"working\n");
    assert_eq!(std::fs::read(dir.join("untracked")).unwrap(), b"other\n");
    assert!(engine.undo_info(repo).undo.is_none());
    assert_eq!(git::run(dir, &["show", "stash@{0}:file.txt"]).stdout, "working\n");
}

#[test]
fn audit_selected_discard_checks_staged_content_and_tolerates_unrelated_changes() {
    let folder = fixture("gitcraft-audit-selected-");
    let dir = folder.path();
    let file = dir.join("file.txt");
    let paths = vec!["file.txt".to_owned()];
    let prepare = || Action::DiscardSelected {
        snapshot: crate::actions::discard_snapshot(dir, Some(&paths)).unwrap(), paths: paths.clone(),
    };
    std::fs::write(&file, b"first\n").unwrap();
    assert!(git::run(dir, &["add", "file.txt"]).ok);
    std::fs::write(&file, b"working\n").unwrap();
    let stale = prepare();
    std::fs::write(&file, b"other\n").unwrap();
    assert!(git::run(dir, &["add", "file.txt"]).ok);
    std::fs::write(&file, b"working\n").unwrap();
    let engine = Engine::default();
    assert!(!engine.perform(dir.to_str().unwrap(), stale).ok);
    assert_eq!(git::run(dir, &["show", ":file.txt"]).stdout, "other\n");
    let confirmed = prepare();
    std::fs::write(dir.join("unrelated"), b"keep").unwrap();
    assert!(engine.perform(dir.to_str().unwrap(), confirmed).ok);
    assert_eq!(std::fs::read(dir.join("unrelated")).unwrap(), b"keep");
    assert_eq!(std::fs::read(file).unwrap(), b"base\n");
}

#[test]
fn stale_conflict_editor_cannot_replace_an_external_resolution() {
    let folder = fixture("gitcraft-audit-conflict-");
    let dir = folder.path();
    let file = dir.join("file.txt");
    let g = |args: &[&str]| assert!(git::run(dir, args).ok, "{args:?}");
    g(&["switch", "-qc", "other"]);
    std::fs::write(&file, "theirs\n").unwrap();
    g(&["commit", "-qam", "other"]);
    g(&["switch", "-q", "main"]);
    std::fs::write(&file, "ours\n").unwrap();
    g(&["commit", "-qam", "main"]);
    assert!(!git::run(dir, &["merge", "other"]).ok);
    let info = crate::rewrite::conflict_info(dir, "file.txt");
    // A busy index can prevent staging even though the editor wrote the file.
    let markers = std::fs::read(&file).unwrap();
    let lock = dir.join(".git/index.lock");
    std::fs::write(&lock, b"busy").unwrap();
    let action = Action::SaveResolved { stages: Some(info.stages.clone()), file: "file.txt".into(), content: "draft\n".into(), expected: Some(info.working_token.clone()), utf8: None };
    let partial = Engine::default().perform(dir.to_str().unwrap(), action);
    std::fs::remove_file(&lock).unwrap();
    assert!(!partial.ok && gitcraft_l10n::mentions!(&partial.message, "core-git-resolution-saved-not-staged", file, message), "{}", partial.message);
    assert_eq!(std::fs::read(&file).unwrap(), b"draft\n");
    std::fs::write(&file, markers).unwrap();
    // An external tool stages its resolution, then restores the same working
    // bytes. The editor's content token is unchanged, but the conflict is gone.
    let working = std::fs::read(&file).unwrap();
    std::fs::write(&file, "external\n").unwrap();
    g(&["add", "file.txt"]);
    std::fs::write(&file, &working).unwrap();
    let action = Action::SaveResolved { stages: Some(info.stages.clone()), file: "file.txt".into(), content: "stale\n".into(), expected: Some(info.working_token), utf8: None };
    assert!(!Engine::default().perform(dir.to_str().unwrap(), action).ok);
    assert_eq!(std::fs::read(file).unwrap(), working);
    assert_eq!(git::run(dir, &["show", ":file.txt"]).stdout, "external\n");
}

#[test]
fn audit_empty_unstage_keeps_the_index() {
    let folder = fixture("gitcraft-empty-unstage-");
    let d = folder.path();
    std::fs::write(d.join("file.txt"), "selected\n").unwrap();
    assert!(git::run(d, &["add", "file.txt"]).ok);
    let out = Engine::default().perform(d.to_str().unwrap(), Action::Unstage { paths: vec![] });
    assert_eq!(git::run(d, &["show", ":file.txt"]).stdout, "selected\n");
    assert!(!out.ok);
}

#[test]
fn audit_retargeted_discard_backup_is_not_restored() {
    use crate::discard_backups;
    let folder = fixture("gitcraft-backup-identity-");
    let d = folder.path();
    for text in ["first\n", "second\n"] {
        std::fs::write(d.join("file.txt"), text).unwrap();
        assert!(git::run(d, &["stash", "push", "-q"]).ok);
    }
    let first = git::run(d, &["rev-parse", "stash@{1}"]).stdout;
    assert!(discard_backups::save(d, first.trim()).ok);
    let backup = discard_backups::list(d).unwrap().pop().unwrap();
    assert!(git::run(d, &["update-ref", &backup.reference, "stash@{0}"]).ok);
    assert!(!discard_backups::restore(d, &backup.reference).ok);
    assert_eq!(std::fs::read(d.join("file.txt")).unwrap(), b"base\n");
}

#[test]
fn audit_fetch_does_not_invalidate_a_local_discard_review() {
    let folder = fixture("gitcraft-review-upstream-");
    let d = folder.path();
    let g = |args: &[&str]| assert!(git::run(d, args).ok, "{args:?}");
    g(&["branch", "upstream"]);
    g(&["branch", "--set-upstream-to=upstream"]);
    g(&["commit", "-qm", "ahead", "--allow-empty"]);
    std::fs::write(d.join("file.txt"), "pending\n").unwrap();
    let snapshot = crate::actions::discard_snapshot(d, None).unwrap();
    g(&["branch", "-f", "upstream", "HEAD"]);
    assert_eq!(snapshot, crate::actions::discard_snapshot(d, None).unwrap());
}

#[test]
fn audit_checkout_undo_tracks_completed_switch_after_hook_error() {
    let folder = fixture("gitcraft-hook-history-");
    let dir = folder.path();
    let repo = dir.to_str().unwrap();
    let engine = Engine::default();
    assert!(git::run(dir, &["branch", "topic"]).ok);
    assert!(engine.perform(repo, Action::Checkout { target: "topic".into(), changes: Default::default(), branch: true }).ok);
    install_checkout_hook(dir, "echo hook-failed >&2\nexit 1");
    let undo = engine.perform(repo, Action::Undo);
    assert_eq!(current_branch(dir), "main");
    assert!(undo.message.contains("hook-failed"), "{}", undo.message);
    assert!(engine.undo_info(repo).redo.is_some());
    let redo = engine.perform(repo, Action::Redo);
    assert_eq!(current_branch(dir), "topic");
    assert!(redo.message.contains("hook-failed"));
    assert!(engine.undo_info(repo).undo.is_some());
}

#[test]
fn audit_discard_undo_checks_the_original_checkout_after_restart() {
    let folder = fixture("gitcraft-discard-source-");
    let d = folder.path();
    let repo = d.to_str().unwrap();
    let file = d.join("file.txt");
    std::fs::write(&file, "saved work\n").unwrap();
    assert!(Engine::default().perform(repo, Action::DiscardAll).ok);
    assert!(git::run(d, &["switch", "-qc", "elsewhere"]).ok);
    let restarted = Engine::default();
    assert!(!restarted.perform(repo, Action::Undo).ok);
    assert_eq!(std::fs::read(&file).unwrap(), b"base\n");
    assert!(git::run(d, &["switch", "-q", "main"]).ok);
    assert!(git::run(d, &["commit", "-qm", "external", "--allow-empty"]).ok);
    assert!(!restarted.perform(repo, Action::Undo).ok);
    assert!(git::run(d, &["reset", "--keep", "HEAD^"]).ok);
    assert!(restarted.perform(repo, Action::Undo).ok);
    assert_eq!(std::fs::read(&file).unwrap(), b"saved work\n");
}

#[test]
fn audit_tag_checkout_uses_peeled_commit_despite_same_named_branch() {
    let folder = fixture("gitcraft-tag-identity-");
    let d = folder.path();
    let expected = head(d);
    assert!(git::run(d, &["tag", "-a", "release", "-m", "tag"]).ok);
    assert!(git::run(d, &["commit", "-qm", "new tip", "--allow-empty"]).ok);
    assert!(git::run(d, &["branch", "release"]).ok);
    let tag = git::load(d, 10).refs.into_iter().find(|r| r.full == "refs/tags/release").unwrap();
    assert_eq!(tag.sha, expected);
    let engine = Engine::default();
    let repo = d.to_str().unwrap();
    assert!(engine.perform(repo, Action::Checkout { target: tag.sha, changes: Default::default(), branch: false }).ok);
    assert_eq!(head(d), expected);
    assert!(!git::run(d, &["symbolic-ref", "-q", "HEAD"]).ok);
    assert!(engine.perform(repo, Action::Undo).ok);
    assert_eq!(current_branch(d), "main");
}

#[test]
fn audit_repository_root_preserves_trailing_whitespace() {
    let folder = tempfile::tempdir().unwrap();
    let sibling = folder.path().join("repo");
    let selected = folder.path().join("repo\u{a0}");
    for dir in [&sibling, &selected] {
        std::fs::create_dir(dir).unwrap();
        assert!(git::run(dir, &["init", "-q", "-b", "main"]).ok);
    }
    let root = git::repo_root(&selected).unwrap();
    assert_eq!(root.canonicalize().unwrap(), selected.canonicalize().unwrap());
    let snapshot = crate::actions::discard_snapshot(&selected, None).unwrap();
    std::fs::write(sibling.join("other"), "unrelated").unwrap();
    assert_eq!(snapshot, crate::actions::discard_snapshot(&selected, None).unwrap());
    std::fs::write(selected.join("work"), "edited").unwrap();
    assert_ne!(snapshot, crate::actions::discard_snapshot(&selected, None).unwrap());
}

#[test]
fn reviewed_rename_cannot_turn_into_an_added_file_discard() {
    let folder = fixture("gitcraft-rename-review-");
    let d = folder.path();
    assert!(git::run(d, &["mv", "file.txt", "new.txt"]).ok);
    std::fs::write(d.join("new.txt"), "work\n").unwrap();
    let paths = vec!["new.txt".to_string()];
    let snapshot = crate::actions::discard_snapshot(d, Some(&paths)).unwrap();
    assert!(git::run(d, &["restore", "--source=HEAD", "--staged", "--worktree", "--", "file.txt"]).ok);
    let out = Engine::default().perform(d.to_str().unwrap(), Action::DiscardSelected { paths, snapshot });
    assert!(!out.ok);
    assert_eq!(std::fs::read(d.join("new.txt")).unwrap(), b"work\n");
    assert_eq!(git::run(d, &["show", ":new.txt"]).stdout, "base\n");
}

#[cfg(unix)]
#[test]
fn reviewed_untracked_file_checks_executable_mode() {
    use std::os::unix::fs::PermissionsExt;
    let folder = fixture("gitcraft-mode-review-");
    let d = folder.path();
    let file = d.join("build.sh");
    std::fs::write(&file, "echo hello\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    let snapshot = crate::actions::discard_snapshot(d, None).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(snapshot, crate::actions::discard_snapshot(d, None).unwrap());
}

fn install_checkout_hook(dir: &Path, script: &str) {
    let hook = dir.join(".git/hooks/post-checkout");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    assert!(git::run(dir, &["config", "core.hooksPath", ".git/hooks"]).ok);
    std::fs::write(&hook, format!("#!/bin/sh\n{script}\n")).unwrap();
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn reviewed_remote_checkout_records_a_switch_before_hook_failure() {
    let (folder, _, _) = tracked_topic_behind("gitcraft-remote-hook-", 0);
    let d = folder.path();
    let repo = d.to_str().unwrap();
    let engine = Engine::default();
    install_checkout_hook(d, "exit 1");
    std::fs::write(d.join("file.txt"), "keep\n").unwrap();
    let changes = crate::actions::CheckoutChanges::Discard(crate::actions::discard_snapshot(d, None).unwrap());
    assert!(!engine.perform(repo, Action::CheckoutRemote { remote_branch: "origin/topic".into(), stash_if_needed: false, changes }).ok);
    assert_eq!(current_branch(d), "topic");
    assert!(engine.perform(repo, Action::Undo).ok);
    assert_eq!(current_branch(d), "main");
    assert!(engine.perform(repo, Action::Undo).ok);
    assert_eq!(std::fs::read(d.join("file.txt")).unwrap(), b"keep\n");
}

#[test]
fn reviewed_checkout_replay_checks_successful_hook_destination() {
    let (folder, _, remote) = tracked_topic_behind("gitcraft-moved-replay-", 1);
    let d = folder.path();
    let repo = d.to_str().unwrap();
    let engine = Engine::default();
    assert!(engine.perform(repo, Action::Checkout { target: "topic".into(), branch: true, changes: Default::default() }).ok);
    install_checkout_hook(d, "git update-ref HEAD refs/remotes/origin/topic");
    let out = engine.perform(repo, Action::Undo);
    assert_eq!(head(d), remote);
    assert!(!out.ok);
    assert!(engine.undo_info(repo).redo.is_none());
}

#[cfg(target_os = "linux")]
#[test]
fn discard_review_distinguishes_non_utf8_paths_with_identical_display_names() {
    use std::os::unix::ffi::OsStrExt;
    let folder = fixture("gitcraft-review-bytes-");
    let dir = folder.path();
    let a = dir.join(std::ffi::OsStr::from_bytes(b"file-\xfe"));
    let b = dir.join(std::ffi::OsStr::from_bytes(b"file-\xff"));
    assert_eq!(a.to_string_lossy(), b.to_string_lossy());
    std::fs::write(&a, b"one").unwrap();
    std::fs::write(&b, b"two").unwrap();
    let snapshot = || crate::actions::discard_snapshot(dir, None).unwrap();
    let initial = snapshot();
    std::fs::write(&a, b"ONE").unwrap();
    let changed = snapshot();
    assert_ne!(initial, changed);
    std::fs::write(&b, b"TWO").unwrap();
    assert_ne!(changed, snapshot());
    let engine = Engine::default();
    let repo = dir.to_str().unwrap();
    let action = Action::DiscardReviewed {
        head: head(dir), branch: "refs/heads/main".into(), status: git::status(dir), snapshot: snapshot(),
    };
    assert!(engine.perform(repo, action).ok);
    assert!(!a.exists() && !b.exists());
    assert!(engine.perform(repo, Action::Undo).ok);
    assert_eq!(std::fs::read(a).unwrap(), b"ONE");
    assert_eq!(std::fs::read(b).unwrap(), b"TWO");
}

#[cfg(unix)]
#[test]
fn discard_review_ignores_files_beneath_a_replaced_directory() {
    let folder = fixture("gitcraft-deleted-child-");
    let dir = folder.path();
    let sub = dir.join("sub");
    std::fs::create_dir(&sub).unwrap();
    std::fs::write(sub.join("file"), "tracked").unwrap();
    assert!(git::run(dir, &["add", "sub/file"]).ok);
    assert!(git::run(dir, &["commit", "-qm", "subdirectory"]).ok);
    std::fs::remove_file(sub.join("file")).unwrap();
    std::fs::remove_dir(&sub).unwrap();
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("file");
    std::fs::write(&file, "one").unwrap();
    std::os::unix::fs::symlink(outside.path(), &sub).unwrap();
    let snapshot = || crate::actions::discard_snapshot(dir, None).unwrap();
    let before = snapshot();
    std::fs::write(file, "two").unwrap();
    assert_eq!(before, snapshot());
}

#[cfg(test)]
mod patch_edges {
    use super::*;

    use crate::files::{apply_part, PatchOp::*};
    #[test]
    fn discard_and_unstage_new_lines_leave_the_index_intact() {
        let repo = fixture("patch-new");
        let d = repo.path();
        let path = d.join("new file");
        std::fs::write(&path, "one\ntwo\nthree\n").unwrap();
        assert!(apply_part(d,"new file",true,Discard,9,None).is_err());
        assert!(git::run(d,&["ls-files","new file"]).stdout.is_empty());
        apply_part(d,"new file",true,Discard,0,Some(&[1])).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(),"one\nthree\n");
        assert!(git::run(d,&["ls-files","new file"]).stdout.is_empty());
        git::run(d,&["add","new file"]);
        apply_part(d,"new file",false,Unstage,0,Some(&[1])).unwrap();
        assert_eq!(git::run(d,&["show",":new file"]).stdout,"one\n");
    }
    #[test]
    fn partial_stage_uses_indexed_attributes() {
        let repo = fixture("patch-attributes");
        let d = repo.path();
        std::fs::write(d.join(".gitattributes"),"*.txt text eol=lf\n").unwrap();
        assert!(git::run(d,&["add",".gitattributes"]).ok);
        std::fs::remove_file(d.join(".gitattributes")).unwrap();
        std::fs::write(d.join("new.txt"),b"one\r\ntwo\r\n").unwrap();
        apply_part(d,"new.txt",true,Stage,0,Some(&[1])).unwrap();
        assert_eq!(git::run_utf8(d,&["show",":new.txt"]).unwrap(),"two\n");
    }
    #[test]
    fn unstage_hunk_keeps_the_rename() {
        let repo = fixture("patch-rename");
        let d = repo.path();
        let text = (1..=30).map(|n| format!("line {n}\n")).collect::<String>();
        std::fs::write(d.join("file.txt"),&text).unwrap();
        git::run(d,&["commit","-qam","lines"]);
        git::run(d,&["mv","file.txt","new file"]);
        let last = text.replace("line 28","last");
        std::fs::write(d.join("new file"),last.replace("line 2\n","first\n")).unwrap();
        git::run(d,&["add","new file"]);
        apply_part(d,"new file",false,Unstage,0,None).unwrap();
        assert_eq!(git::run(d,&["show",":new file"]).stdout,last);
        assert!(!git::run(d,&["show",":file.txt"]).ok);
    }
    #[test]
    fn selecting_an_append_cannot_join_lines() {
        let repo = fixture("patch-eof");
        let d = repo.path();
        std::fs::write(d.join("file.txt"),"a\nb").unwrap();
        git::run(d,&["commit","-qam","no newline"]);
        std::fs::write(d.join("file.txt"),"a\nb\nc\n").unwrap();
        let result = apply_part(d,"file.txt",false,Stage,0,Some(&[4]));
        assert_eq!(git::run(d,&["show",":file.txt"]).stdout,if result.is_ok() {"a\nb\nc\n"} else {"a\nb"});
    }
}
#[cfg(test)]
#[path = "regressions/operation_guards.rs"]
mod operation_guards;
mod reviewed_work;

mod stash_safety;
mod local_integration;
mod history_messages;
