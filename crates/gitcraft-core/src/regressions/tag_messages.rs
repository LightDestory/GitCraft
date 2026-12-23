use super::{fixture, git, Action, Engine, Path};
use crate::manage;

fn run(dir: &Path, args: &[&str]) -> String {
    let out = git::run(dir, args);
    assert!(out.ok, "{args:?}: {}", out.message());
    out.stdout.trim().into()
}

/// Don't inherit settings that change the result: a contributor's tag signing would fail
/// first, and another comment character would keep the `#` lines even without the fix.
fn isolate(dir: &Path) {
    for (key, value) in [("tag.gpgSign", "false"), ("tag.forceSignAnnotated", "false"), ("core.commentChar", "#")] {
        run(dir, &["config", key, value]);
    }
}

fn tag_message(dir: &Path, tag: &str) -> String {
    run(dir, &["for-each-ref", "--format=%(contents)", &format!("refs/tags/{tag}")])
}

#[test]
fn tag_message_keeps_lines_that_start_with_the_comment_character() {
    let repo = fixture("gitcraft-tag-hash-");
    let dir = repo.path();
    isolate(dir);
    let engine = Engine::default();
    let path = dir.to_string_lossy();
    for (name, message) in [("v1", "#42 Release notes\n#43 Follow-up"), ("v2", "#123")] {
        let result = engine.perform(&path, Action::CreateTag { name: name.into(), at: None, message: Some(message.into()) });
        assert!(result.ok, "{}", result.message);
        assert_eq!(run(dir, &["cat-file", "-t", &format!("refs/tags/{name}")]), "tag");
        assert_eq!(tag_message(dir, name), message);
    }
}

#[test]
fn gitflow_release_tag_message_keeps_lines_that_start_with_the_comment_character() {
    let repo = fixture("gitcraft-flow-tag-hash-");
    let dir = repo.path();
    isolate(dir);
    assert!(manage::gitflow_init(dir, &manage::gitflow_config(dir), &|args| git::run(dir, args)).ok);
    assert!(manage::gitflow_start(dir, "release", "1", &|args| git::run(dir, args)).ok);
    run(dir, &["commit", "--allow-empty", "-qm", "release"]);
    let plan = manage::preview_gitflow_finish(dir, "release", "1").unwrap();
    let tag = plan.tag.clone().unwrap();
    let result = Engine::default().perform(
        &dir.to_string_lossy(),
        Action::GitflowFinish { kind: "release".into(), name: "1".into(), keep: false, tag_message: "#7 Release 1".into(), reviewed: Some(plan) },
    );
    assert!(result.ok, "{}", result.message);
    assert_eq!(tag_message(dir, &tag), "#7 Release 1");
}
