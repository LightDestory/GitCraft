//! What the menus and buttons ask for: prompts for branch and tag names, ref visibility,
//! bisect, history filters, remotes, worktrees, submodules, Gitflow, patches and links.

use super::App;
use super::dialogs::{Body, Dialog, Field, FieldKind, Values};
use super::prefs_ui::Target;
use super::repo::{HistoryMode, HistoryTarget, Selection};
use super::widgets::Kind;
use gitcraft_core::actions::{Action, RemoteBranch};
use gitcraft_core::git::{HistoryFilter, RefKind};
use gitcraft_core::worktrees::{self, CreationCheck, RemovalState};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use crate::app::theme::text;

/// Bounded preview built from the very same selection the confirmation will dispatch.
fn discard_preview(action: &Action) -> Option<String> {
    use gitcraft_core::{files::PatchOp,git::DiffLineKind};
    fn list(items: impl Iterator<Item=String>) -> String {
        let mut preview=String::new();
        for (i,item) in items.enumerate() {
            if i>=40 || preview.len()+item.len()>8192 {
                preview.push_str(tr!("commands-discard-preview-limited"));
                break;
            }
            preview.push_str(&item);
            preview.push('\n');
        }
        preview
    }
    match action {
        Action::Discard {paths} | Action::DiscardSelected {paths, ..} => Some(list(paths.iter().map(|path|format!("{path:?}")))),
        Action::DiscardReviewed { status, .. } => Some(list(status.staged.iter().chain(&status.unstaged).map(|entry| {
            match &entry.original_path {
                Some(old) => format!("{} {:?} {} {:?}", entry.status, old, '\u{2192}', entry.path),
                None => format!("{} {:?}", entry.status, entry.path),
            }
        }))),
        Action::Patch {op:PatchOp::Discard,hunk,lines,expected,file,..}=>{
            let body=expected.split(|l| l.kind==DiffLineKind::Hunk).nth(*hunk+1)?;
            let selection=lines.as_ref().map(|lines|lines.iter().copied().collect::<std::collections::HashSet<_>>());
            let changes=list(body.iter().enumerate().filter_map(|(index,line)|{
                if selection.as_ref().is_some_and(|s|!s.contains(&index)){return None;}
                let sign=match line.kind {
                    DiffLineKind::Added=>'-',
                    DiffLineKind::Removed=>'+',
                    _=>return None
                };
                Some(format!("{sign} {}",line.text))
            }));
            // Reverse application includes the Git header, even for a partial hunk.
            let file = format!("{file:?}");
            let metadata = expected.iter().take_while(|l| l.kind != DiffLineKind::Hunk)
                .find(|l| l.kind == DiffLineKind::Meta);
            Some(if let Some(mode) = metadata {
                tr!("commands-discard-inverse-with-mode", file = file, mode = &mode.text, changes = changes)
            } else {
                tr!("commands-discard-inverse-preview", file = file, changes = changes)
            })
        }
        _=>None,
    }
}

#[test]
fn discard_preview_lists_both_quoted_rename_paths() {
    use gitcraft_core::git::{FileChange, WorkStatus};
    let status = WorkStatus {
        staged: vec![FileChange { status: 'R', original_path: Some("old\n.txt".into()), path: "new.txt".into() }],
        unstaged: vec![FileChange { status: 'M', original_path: None, path: "plain.txt".into() }],
        ..Default::default()
    };
    let preview = discard_preview(&Action::DiscardReviewed { head: String::new(), branch: String::new(), status, snapshot: [0; 32] }).unwrap();
    assert_eq!(preview, "R \"old\\n.txt\" \u{2192} \"new.txt\"\nM \"plain.txt\"\n");
}

#[test]
fn discard_preview_includes_the_mode_reversed_with_the_patch() {
    let expected = gitcraft_core::git::parse_diff("old mode 100644\nnew mode 100755\n@@ -1 +1 @@\n-old\n+new\n");
    let action = Action::Patch { file: "script".into(), untracked: false, op: gitcraft_core::files::PatchOp::Discard,
        hunk: 0, lines: Some(vec![0]), expected, options: Default::default() };
    let preview = discard_preview(&action).unwrap();
    assert!(preview.contains("100644") && preview.contains("100755") && preview.contains("+ old"));
    assert!(!preview.contains("- new"));
}

#[test]
fn discard_preview_reverses_only_selected_lines() {
    let expected=gitcraft_core::git::parse_diff("@@ -1 +1 @@\n-first\n+new\n@@ -9 +9 @@\n-old\n+changed\n");
    let action=Action::Patch{file:"test.txt".into(),untracked:false,op:gitcraft_core::files::PatchOp::Discard,hunk:1,lines:Some(vec![0]),expected,options:Default::default()};
    let text=discard_preview(&action).unwrap();
    assert!(text.contains("+ old") && !text.contains("- changed") && !text.contains("first"));
}

fn s(v: &Values, key: &str) -> String {
    v.text(key).trim().to_owned()
}

struct WorktreeForm {
    folder: String,
    branch: String,
    new_branch: bool,
    start: Option<String>,
}

fn tag_context(path: &str, target: &str) -> Result<(String, String), String> {
    let dir = Path::new(path);
    let revision = gitcraft_core::git::run(dir, &["rev-parse", "--verify", "--end-of-options", &format!("{target}^{{commit}}")]);
    if !revision.ok {
        return Err(tr!("commands-select-a-commit-before-creating-a").into());
    }
    let commit = gitcraft_core::session::commit_details(path, revision.stdout.trim())?;
    let keys = ["tag.gpgsign", "tag.forcesignannotated", "gpg.format", "user.signingkey"].map(str::to_owned);
    let config = gitcraft_core::prefs::config_get(Some(dir), "", &keys);
    let on = |key: &str| config.get(key).is_some_and(|value| value == "true");
    let configured = |key: &str| config.get(key).map(String::as_str).filter(|value| !value.is_empty());
    let signing = if on("tag.gpgsign") {
        tr!("commands-git-signs-all-tags")
    } else if on("tag.forcesignannotated") {
        tr!("commands-git-signs-annotated-tags")
    } else {
        tr!("commands-git-tag-signing-is-off")
    };
    let signing = if on("tag.gpgsign") || on("tag.forcesignannotated") {
        let format = configured("gpg.format").unwrap_or("openpgp");
        let key = configured("user.signingkey").unwrap_or(tr!("commands-gits-default-key"));
        format!("{signing} · {format} · {key}")
    } else {
        signing.to_owned()
    };
    let note = tr!("commands-commit-signing-on-open", sha = commit.sha, summary = commit.summary, signing = signing);
    Ok((commit.sha, note))
}

fn read_upstream_comparison(dir: &Path, name: String) -> Result<super::repo::UpstreamComparison, String> {
    use gitcraft_core::git;
    let full = format!("refs/heads/{name}");
    let details = git::run(dir, &["for-each-ref", "--count=1",
        "--format=%(refname)%00%(objectname)%00%(upstream)%00%(upstream:short)%00%(upstream:remotename)", "--", &full]);
    if !details.ok {
        return Err(details.message());
    }
    let mut fields = details.stdout.trim_end_matches(['\r', '\n']).split('\0');
    if fields.next() != Some(full.as_str()) {
        return Err(tr!("commands-the-local-branch-is-no-longer", name = name));
    }
    let Some(local) = fields.next().filter(|value| !value.is_empty()) else {
        return Err(tr!("commands-the-local-branch-is-no-longer", name = name));
    };
    let Some(upstream_ref) = fields.next().filter(|value| !value.is_empty()) else {
        return Err(tr!("commands-has-no-upstream-branch-configured", name = name));
    };
    let upstream = fields.next().filter(|value| !value.is_empty()).unwrap_or(upstream_ref);
    let remote = fields.next().filter(|value| !value.is_empty() && *value != ".").map(str::to_owned);
    let tip = git::run(dir, &["rev-parse", "--verify", "--end-of-options", &format!("{upstream_ref}^{{commit}}")]);
    if !tip.ok {
        return Err(tr!("commands-the-upstream-is-missing-locally-fetch", upstream = upstream));
    }
    Ok(super::repo::UpstreamComparison {
        local: (name, local.to_owned()),
        upstream: (upstream.to_owned(), tip.stdout.trim().to_owned()),
        remote,
        fetch_note: String::new(),
    })
}

fn submodule_dialog(tab: u64, file: String, details: gitcraft_core::manage::SubmoduleDetails) -> Dialog {
    let safe_url = gitcraft_core::git::redact_diagnostic(&details.url);
    let status = if details.conflicted {
        tr!("commands-unresolved-gitlink-conflict")
    } else {
        match (details.checked_out.as_ref(), details.dirty) {
            (None, _) => tr!("commands-no-checkout"),
            (Some(_), Some(true)) => tr!("commands-checkout-has-local-changes"),
            (Some(_), Some(false)) => tr!("commands-checkout-is-clean"),
            (Some(_), None) => tr!("commands-checkout-status-unavailable"),
        }
    };
    let intro = tr!("commands-path-configured-url-recorded-in-parent", file = file, url = safe_url, recorded = details.recorded.as_deref().unwrap_or("—"), staged = details.staged.as_deref().unwrap_or("—"), checked_out = details.checked_out.as_deref().unwrap_or("—"), status = status);
    let original = details.url.clone();
    Dialog::new(tr!("commands-submodule-details"), Body::Form {
        intro,
        fields: vec![Field::new("url", tr!("commands-new-remote-url"), FieldKind::Text).placeholder(tr!("commands-leave-empty-to-inspect-only"))],
        grid: false,
    }).width(580.0).cancel_label(tr!("commands-close"))
        .choice(tr!("commands-review-url-change"), Kind::Primary, move |app, values| {
            let url = s(values, "url");
            let destination = gitcraft_core::git::redact_diagnostic(&url);
            let sync = if details.registered {
                tr!("commands-git-will-also-synchronize-the-remote")
            } else {
                tr!("commands-git-will-use-the-new-url")
            };
            let body = tr!("commands-gitmodules-submodule-url-current-new-the", name = details.name, url = safe_url, new_url = destination, sync = sync);
            let action = Action::SubmoduleSetUrl { path: file, config_token: details.config_token, url };
            app.dialog = Some(Dialog::confirm_with(tr!("commands-review-submodule-url-change"), &body, tr!("commands-update-url"), false, move |app, _| app.act(tab, action)).width(580.0));
        })
        .checked(move |values| {
            let url = s(values, "url");
            if url.is_empty() || url == original { return Some(String::new()); }
            gitcraft_core::manage::validate_submodule_url(&url).err()
        })
}

fn history_filter_from_fields(values: &Values) -> HistoryFilter {
    HistoryFilter {
        author: Some(s(values, "author")),
        path: Some(s(values, "path")),
        text: Some(values.text("text")),
        mode: Some(s(values, "mode")),
        from_date: Some(s(values, "from")),
        through_date: Some(s(values, "through")),
    }
}

impl App {
    pub(super) fn review_discard(&mut self, tab: u64, selected: Option<Vec<String>>, ready: impl FnOnce(&mut App, [u8; 32], Option<Vec<String>>) + Send + 'static) {
        self.review_work(tab, selected, true, ready);
    }

    pub(super) fn review_work(&mut self, tab: u64, selected: Option<Vec<String>>, discard: bool, ready: impl FnOnce(&mut App, [u8; 32], Option<Vec<String>>) + Send + 'static) {
        let Some(repo) = self.repo(tab) else { return };
        let path = repo.root().to_owned();
        let expected = repo.view.as_ref().map(|view| (view.data.head_sha.clone(),
            view.data.head_branch.as_ref().map(|name| format!("refs/heads/{name}")).unwrap_or_default()));
        let dialog = if discard {
            Dialog::new(tr!("panels-review-discard"), Body::Text(tr!("panels-checking-discard").into()))
        } else {
            Dialog::new(tr!("panels-review-changes"), Body::Text(tr!("panels-checking-work").into()))
        };
        let token = dialog.token;
        self.dialog = Some(dialog);
        #[cfg(windows)]
        let engine = self.engine.clone();
        self.spawn(move || {
            let dir = Path::new(&path);
            let review = || {
                #[cfg(windows)]
                if discard && selected.is_none() { engine.review_discard_locks(dir)?; }
                let snapshot = gitcraft_core::actions::discard_snapshot(dir, selected.as_deref())?;
                if !discard {
                    let head = gitcraft_core::git::run(dir, &["rev-parse", "--verify", "HEAD"]);
                    let branch = gitcraft_core::git::run(dir, &["symbolic-ref", "-q", "HEAD"]);
                    if !expected.as_ref().is_some_and(|(sha, name)| head.stdout.trim() == sha && branch.stdout.trim() == name) {
                        return Err(tr!("core-git-review-changed").to_string());
                    }
                }
                Ok(snapshot)
            };
            let result = review();
            super::Msg::Apply(Box::new(move |app| {
                if !app.dialog.as_ref().is_some_and(|dialog| dialog.token == token) { return; }
                app.dialog = None;
                if !app.repo(tab).is_some_and(|r| r.root() == path) { return; }
                match result {
                    Ok(snapshot) => ready(app, snapshot, selected),
                    Err(message) if discard && selected.is_none() => {
                        app.dialog = Some(Dialog::confirm_with(
                            tr!("panels-cannot-preview-discard"), &message, tr!("panels-check-again"), false,
                            move |app, _| app.confirm_discard_all(tab),
                        ).cancel_label(tr!("panels-close")));
                    }
                    Err(message) => app.toast(false, message),
                }
            }))
        });
    }

    pub(super) fn confirm_delete_files(&mut self, tab: u64, files: Vec<String>, title: &str, text: &str, confirm: &str) {
        let (title, text, confirm) = (title.to_owned(), text.to_owned(), confirm.to_owned());
        self.review_work(tab, Some(files), false, move |app, snapshot, files| {
            if let Some(files) = files {
                app.confirm_act(tab, &title, &text, &confirm, Action::DeleteReviewedFiles { files, snapshot });
            }
        });
    }

    pub(crate) fn confirm_act(&mut self, tab: u64, title: &str, text: &str, confirm: &str, action: Action) {
        if let Action::DeleteWorkingFile { file } = action {
            self.confirm_delete_files(tab, vec![file], title, text, confirm);
            return;
        }
        if matches!(action, Action::Reset { .. }) {
            let (title, text, confirm) = (title.to_owned(), text.to_owned(), confirm.to_owned());
            self.review_work(tab, None, false, move |app, snapshot, _| {
                app.confirm_act(tab, &title, &text, &confirm, Action::Reviewed { snapshot, action: Box::new(action) });
            });
            return;
        }
        if let Action::Discard { paths } = action {
            let (title, text, confirm) = (title.to_owned(), text.to_owned(), confirm.to_owned());
            self.review_discard(tab, Some(paths), move |app, snapshot, selected| {
                if let Some(paths) = selected {
                    app.confirm_act(tab, &title, &text, &confirm, Action::DiscardSelected { paths, snapshot });
                }
            });
            return;
        }
        let preview = discard_preview(&action).map(|items| tr!("commands-discard-review-details", prompt=text, items=items));
        self.dialog = Some(Dialog::confirm_with(title, preview.as_deref().unwrap_or(text), confirm, true, move |app, _| app.act(tab, action)));
    }

    pub(crate) fn copy(&mut self, text: &str) {
        self.ctx.copy_text(text.to_owned());
        self.toast(true, tr!("commands-copied-to-clipboard"));
    }

    /// A failure also goes to the bell's list.
    pub(super) fn notice_enabled(&self, category: super::NoticeCategory) -> bool {
        category.preference().is_none_or(|key| self.settings.flag(key, true))
    }

    pub(super) fn notify(&mut self, text: &str, repository: Option<(String, String)>, action: Option<&'static str>, category: super::NoticeCategory) {
        if !self.notice_enabled(category) {
            return;
        }
        let title = action.zip(repository.as_ref()).map(|(action, (_, name))| tr!("app-action-in-repository", action = action, repository = name));
        self.notices.push(super::Notice { text: text.to_owned(), repository, action, at: chrono::Local::now().timestamp(), read: false, category });
        if self.notices.len() > 100 {
            self.notices.remove(0);
        }
        if self.settings.flag("desktopNotifications", false) && !self.ctx.input(|i| i.focused) {
            super::platform::desktop_notification(title.as_deref().unwrap_or("GitCraft"), text);
        }
    }

    /// A name for a branch or tag, checked by Git as it is typed.
    #[allow(clippy::too_many_arguments)]
    fn ref_prompt(&mut self, tab: u64, title: &str, label: &str, value: &str, confirm: &str, kind: &'static str, extra: Option<&str>, then: impl Fn(&mut App, &Values) + 'static) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let ref_kind = if kind == "branch" { RefKind::Local } else { RefKind::Tag };
        let names: Vec<String> = self.repo(tab).and_then(|r| r.view.as_ref()).map(|v| {
            v.data.refs.iter().filter(|r| r.kind == ref_kind).map(|r| r.name.clone()).collect()
        }).unwrap_or_default();
        let mut fields = vec![Field::new("value", label, FieldKind::Text)];
        if let Some(extra) = extra {
            fields.push(Field::new("extra", extra, FieldKind::Multiline(5)));
        }
        let cache: std::cell::RefCell<HashMap<String, Option<String>>> = Default::default();
        let mut d = Dialog::new(title, Body::Form { intro: String::new(), fields, grid: false })
            .text_value("value", value)
            .checked(move |v| {
                let name = v.text("value");
                if name.trim().is_empty() {
                    return Some(String::new());
                }
                let normalized = if kind == "branch" { name.trim().replace(' ', "-") } else { name.trim().to_owned() };
                if names.contains(&normalized) {
                    return Some(tr!("commands-name-already-exists", kind = kind, name = normalized));
                }
                let mut c = cache.borrow_mut();
                let result = c.entry(name.clone()).or_insert_with(|| gitcraft_core::actions::validate_ref_name(Path::new(&path), kind, &name).err());
                result.clone()
            })
            .retry_choice(confirm, Kind::Primary, then);
        d.stay_open = true;
        self.dialog = Some(d);
    }

    pub(crate) fn prompt_branch(&mut self, tab: u64, at: Option<String>, checkout: bool) {
        let title = if at.is_some() { tr!("commands-create-branch-here") } else { tr!("commands-create-branch-2") };
        self.ref_prompt(tab, title, tr!("commands-branch-name"), "", tr!("commands-create-branch"), "branch", None, move |app, v| app.act_from_ref_dialog(tab, Action::CreateBranch { name: s(v, "value"), at: at.clone(), checkout }));
    }

    pub(crate) fn prompt_tag(&mut self, tab: u64, at: Option<String>, annotated: bool, name: String) {
        let Some(path) = self.repo(tab).map(|repo| repo.path.clone()) else { return };
        let title = if annotated { tr!("commands-create-annotated-tag") } else { tr!("commands-create-tag-2") };
        let dialog = Dialog::new(title, Body::Text(tr!("commands-reading-the-target-commit-and-tag").into()));
        let token = dialog.token;
        self.show_dialog(dialog);
        self.spawn(move || {
            let context = tag_context(&path, at.as_deref().unwrap_or("HEAD"));
            super::Msg::Apply(Box::new(move |app| {
                if app.dialog.as_ref().is_none_or(|dialog| dialog.token != token) {
                    return;
                }
                let (sha, intro) = match context {
                    Ok(context) => context,
                    Err(error) => {
                        app.show_dialog(Dialog::new(title, Body::Info(error)).cancel_label(tr!("commands-close")));
                        return;
                    }
                };
                app.show_tag_form(tab, title, annotated, &name, sha, intro);
            }))
        });
    }

    pub(super) fn show_tag_form(&mut self, tab: u64, title: &str, annotated: bool, name: &str, sha: String, intro: String) {
        let extra = if annotated { tr!("commands-annotation-message") } else { tr!("commands-annotation-message-optional") };
        self.ref_prompt(tab, title, tr!("commands-tag-name"), name, tr!("commands-create-tag"), "tag", Some(extra), move |app, v| {
            let message = v.text("extra");
            app.act_from_ref_dialog(tab, Action::CreateTag {
                name: s(v, "value"), at: Some(sha.clone()), message: (!message.trim().is_empty()).then_some(message),
            });
        });
        if let Some(dialog) = &mut self.dialog {
            dialog.width = dialog.width.max(550.0);
            if let Body::Form { intro: text, .. } = &mut dialog.body {
                *text = intro;
            }
            if annotated {
                let valid_name = dialog.check.take();
                dialog.check = Some(Box::new(move |values| {
                    valid_name.as_ref().and_then(|check| check(values)).or_else(|| {
                        values.text("extra").trim().is_empty().then(|| tr!("commands-enter-an-annotation-message").into())
                    })
                }));
            }
        }
    }

    pub(crate) fn prompt_rename_branch(&mut self, tab: u64, old: &str) {
        let old = old.to_owned();
        self.ref_prompt(tab, &tr!("commands-rename", name = old), tr!("commands-new-branch-name"), &old.clone(), tr!("commands-rename-2"), "branch", None, move |app, v| app.act_from_ref_dialog(tab, Action::RenameBranch { old: old.clone(), new: s(v, "value") }));
    }

    pub(crate) fn prompt_stash_branch(&mut self, tab: u64, index: usize, sha: String) {
        self.ref_prompt(tab, tr!("commands-create-branch-from-stash"), tr!("commands-branch-name"), "", tr!("commands-create-branch"), "branch", None, move |app, v| {
            app.dialog = None;
            app.act(tab, Action::StashBranch { index, expected: Some(sha.clone()), name: s(v, "value") });
        });
    }

    pub(crate) fn prompt_stash(&mut self, tab: u64, mode: &'static str) {
        let title = match mode {
            "keep" => tr!("commands-stash-changes-and-keep-staged"),
            "untracked" => tr!("commands-stash-untracked-files-only-2"),
            _ => tr!("commands-stash-changes"),
        };
        let d = Dialog::prompt(title, tr!("commands-stash-title-optional"), "", tr!("commands-stash"), move |app, v| {
            let message = v.text("value").trim().to_owned();
            let action = match mode {
                "keep" => Action::StashKeepIndex { message },
                "untracked" => Action::StashUntracked { message },
                _ => Action::Stash { message },
            };
            app.act(tab, action);
        });
        let mut d = d;
        d.check = None;
        self.dialog = Some(d);
    }

    /// "Set Upstream" for the checked-out branch, when a pull found none.
    pub(crate) fn prompt_upstream(&mut self, tab: u64) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let Some(head) = v.data.head_branch.clone() else { return };
        if !v.data.refs.iter().any(|r| r.kind == RefKind::Remote) {
            return self.toast(false, tr!("commands-set-an-upstream-branch-before-pulling"));
        }
        self.dialog = Some(Dialog::confirm_with(tr!("commands-set-an-upstream-branch"), tr!("commands-choose-the-remote-branch-this-local"), tr!("commands-choose-upstream"), false, move |app, _| app.prompt_upstream_for(tab, &head)));
    }

    pub(crate) fn compare_branch_upstream(&mut self, tab: u64, name: String) {
        let Some(repo) = self.repo(tab) else { return };
        let path = repo.path.clone();
        let fetch_history = repo.fetch_history.clone();
        let token = Dialog::new(tr!("commands-compare-with-upstream"), Body::Text(tr!("commands-reading-the-local-and-upstream-branch").into()));
        let request = token.token;
        self.show_dialog(token);
        self.spawn(move || {
            let comparison = read_upstream_comparison(Path::new(&path), name).map(|mut comparison| {
                if let Some(remote) = comparison.remote.as_deref() {
                    comparison.fetch_note = fetch_history.describe(Some(remote));
                }
                comparison
            });
            super::Msg::Apply(Box::new(move |app| {
                if app.dialog.as_ref().is_none_or(|dialog| dialog.token != request) {
                    return;
                }
                match comparison {
                    Ok(comparison) => {
                        app.dialog = None;
                        if let Some(repo) = app.repo_mut(tab).filter(|repo| repo.path == path) {
                            repo.ui.compare_with_upstream(comparison);
                        }
                    }
                    Err(error) => app.show_dialog(Dialog::new(tr!("commands-compare-with-upstream"), Body::Info(error)).cancel_label(tr!("commands-close"))),
                }
            }))
        });
    }

    pub(crate) fn prompt_upstream_for(&mut self, tab: u64, branch: &str) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let Some(r) = v.data.refs.iter().find(|r| r.kind == RefKind::Local && r.name == branch) else { return };
        let mut options: Vec<_> = v.data.refs.iter().filter(|r| r.kind == RefKind::Remote)
            .map(|r| (r.full.clone(), r.name.clone())).collect();
        let guess = options.iter().find(|(_, name)| *name == r.upstream)
            .or_else(|| options.iter().find(|(_, name)| name.ends_with(&format!("/{branch}"))))
            .or_else(|| options.first()).map(|(full, _)| full.clone());
        if options.is_empty() && r.upstream.is_empty() {
            return self.toast(false, tr!("commands-fetch-a-remote-to-list-its"));
        }
        if !r.upstream.is_empty() {
            options.push((String::new(), tr!("commands-stop-tracking").into()));
        }
        let branch = branch.to_owned();
        let fields = vec![Field::new("value", tr!("commands-remote-branch-2"), FieldKind::Select(options))];
        self.dialog = Some(Dialog::new(tr!("commands-set-upstream"), Body::Form { intro: tr!("commands-choose-an-upstream-for", branch = branch), fields, grid: false })
            .text_value("value", guess.as_deref().unwrap_or_default())
            .choice(tr!("commands-set-upstream"), Kind::Primary, move |app, v| app.act(tab, Action::SetUpstream { branch, upstream: s(v, "value") })));
    }

    /// Hide or solo a ref (`key` "hidden" or "solo"), or show it again.
    pub(crate) fn toggle_ref_list(&mut self, tab: u64, key: &str, full: &str) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let mut all: HashMap<String, Vec<String>> = self.settings.get(key).unwrap_or_default();
        let list = all.entry(path).or_default();
        if let Some(i) = list.iter().position(|x| x == full) {
            list.remove(i);
        } else {
            list.push(full.to_owned());
        }
        self.settings.set(key, all);
        self.load_repo(tab);
    }

    pub(crate) fn set_hidden_many(&mut self, tab: u64, fulls: Vec<String>, hide: bool) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let mut all: HashMap<String, Vec<String>> = self.settings.get("hidden").unwrap_or_default();
        let list = all.entry(path).or_default();
        if hide {
            for f in fulls {
                if !list.contains(&f) {
                    list.push(f);
                }
            }
        } else {
            list.retain(|x| !fulls.contains(x));
        }
        self.settings.set("hidden", all);
        self.load_repo(tab);
    }

    pub(crate) fn clear_solo(&mut self, tab: u64) {
        self.clear_list(tab, "solo");
    }

    pub(crate) fn clear_list(&mut self, tab: u64, key: &str) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let mut all: HashMap<String, Vec<String>> = self.settings.get(key).unwrap_or_default();
        all.insert(path, Vec::new());
        self.settings.set(key, all);
        self.load_repo(tab);
    }

    /// Copy a repository's hidden, soloed and pinned refs to another folder (a new worktree of it).
    pub(crate) fn inherit_view(&mut self, source: &str, target: &str) {
        for key in ["hidden", "solo"] {
            let mut all: HashMap<String, Vec<String>> = self.settings.get(key).unwrap_or_default();
            if let Some(list) = all.get(source).cloned().filter(|l| !l.is_empty()) {
                all.insert(target.to_owned(), list);
                self.settings.set(key, all);
            }
        }
        let mut pinned: HashMap<String, String> = self.settings.get("pinned").unwrap_or_default();
        if let Some(p) = pinned.get(source).cloned() {
            pinned.insert(target.to_owned(), p);
            self.settings.set("pinned", pinned);
        }
    }

    pub(crate) fn toggle_pinned(&mut self, tab: u64, full: &str) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let mut all: HashMap<String, String> = self.settings.get("pinned").unwrap_or_default();
        if all.get(&path).map(String::as_str) == Some(full) {
            all.remove(&path);
        } else {
            all.insert(path, full.to_owned());
        }
        self.settings.set("pinned", all);
        self.load_repo(tab);
    }

    pub(crate) fn run_bisect(&mut self, tab: u64, mode: &str, commit: Option<String>, good: Option<String>) {
        self.act(tab, Action::Bisect { mode: mode.into(), commit, good });
        if let Some(r) = self.repo_mut(tab) {
            r.ui.select(Selection::Wip);
        }
    }

    pub(crate) fn edit_history_filter(&mut self, tab: u64) {
        let current = self.repo(tab).and_then(|r| r.ui.history_filter.clone()).unwrap_or_default();
        self.history_filter_form(tab, current);
    }

    fn history_filter_form(&mut self, tab: u64, current: HistoryFilter) {
        let Some(path) = self.repo(tab).map(|repo| repo.path.clone()) else { return; };
        let fields = vec![
            Field::new("author", tr!("commands-authors"), FieldKind::Multiline(2)).placeholder(tr!("commands-name-or-email-one-per-line")),
            Field::new("from", tr!("commands-committer-date-from-utc"), FieldKind::Text).placeholder("YYYY-MM-DD"),
            Field::new("through", tr!("commands-committer-date-through-utc"), FieldKind::Text).placeholder("YYYY-MM-DD"),
            Field::new("path", tr!("commands-file-or-folder-path"), FieldKind::Text).placeholder("src/components"),
            Field::new("text", tr!("commands-changes-containing"), FieldKind::Text),
            Field::new("mode", tr!("commands-content-search"), FieldKind::Select(vec![("text".into(), tr!("commands-added-or-removed-text").into()), ("regex".into(), tr!("commands-added-or-removed-lines-matching-a").into())])),
        ];
        let mut dialog = Dialog::new(tr!("commands-filter-commit-history"), Body::Form { intro: tr!("commands-search-the-selected-branches-across-their").into(), fields, grid: false })
            .width(510.0)
            .text_value("author", current.author.as_deref().unwrap_or_default())
            .text_value("from", current.from_date.as_deref().unwrap_or_default())
            .text_value("through", current.through_date.as_deref().unwrap_or_default())
            .text_value("path", current.path.as_deref().unwrap_or_default())
            .text_value("text", current.text.as_deref().unwrap_or_default())
            .text_value("mode", current.mode.as_deref().unwrap_or("text"))
            .choice(tr!("commands-save-filter"), Kind::Default, move |app, values| {
                let filter = history_filter_from_fields(values);
                if let Err(error) = filter.validate() {
                    app.toast(false, error);
                    return app.history_filter_form(tab, filter);
                }
                if !filter.is_active() {
                    app.toast(false, tr!("commands-enter-at-least-one-history-filter"));
                    return app.history_filter_form(tab, filter);
                }
                app.save_history_filter_prompt(tab, filter);
            });
        if !self.saved_history_filters(&path).is_empty() {
            dialog = dialog.choice(tr!("commands-saved-filters"), Kind::Default, move |app, _| app.saved_history_filter_picker(tab));
        }
        let dialog = dialog.choice(tr!("commands-apply-filters"), Kind::Primary, move |app, v| {
                let filter = history_filter_from_fields(v);
                if let Err(error) = filter.validate() {
                    app.toast(false, error);
                    return app.history_filter_form(tab, filter);
                }
                app.set_history_filter(tab, filter.is_active().then_some(filter));
            });
        self.dialog = Some(dialog);
    }

    fn saved_history_filters(&self, path: &str) -> BTreeMap<String, HistoryFilter> {
        self.repo_pref(path, "historyFilters").and_then(|value| serde_json::from_value(value).ok()).unwrap_or_default()
    }

    fn save_history_filter_prompt(&mut self, tab: u64, filter: HistoryFilter) {
        let Some(path) = self.repo(tab).map(|repo| repo.path.clone()) else { return; };
        self.dialog = Some(Dialog::prompt(tr!("commands-save-history-filter"), tr!("commands-filter-name"), "", tr!("commands-save-and-apply"), move |app, values| {
            let name = s(values, "value");
            if name.is_empty() || name.chars().count() > 80 {
                app.toast(false, tr!("commands-enter-a-filter-name-of-1"));
                return app.save_history_filter_prompt(tab, filter);
            }
            let mut saved = app.saved_history_filters(&path);
            if saved.contains_key(&name) {
                app.toast(false, tr!("commands-that-name-already-exists-choose-another"));
                return app.save_history_filter_prompt(tab, filter);
            }
            saved.insert(name, filter.clone());
            app.set_pref(&Target::Repo(path, "historyFilters".into()), serde_json::json!(saved));
            app.set_history_filter(tab, Some(filter));
        }));
    }

    fn saved_history_filter_picker(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|repo| repo.path.clone()) else { return; };
        let saved = self.saved_history_filters(&path);
        let Some(first) = saved.keys().next() else { return; };
        let options = saved.keys().map(|name| (name.clone(), name.clone())).collect();
        let field = Field::new("filter", tr!("commands-saved-filter"), FieldKind::Select(options));
        self.dialog = Some(Dialog::new(tr!("commands-saved-history-filters"), Body::Form { intro: tr!("commands-filters-are-saved-for-this-repository").into(), fields: vec![field], grid: false })
            .text_value("filter", first)
            .choice(tr!("commands-delete-saved-filter"), Kind::Danger, move |app, values| {
                let mut saved = app.saved_history_filters(&path);
                saved.remove(&values.text("filter"));
                app.set_pref(&Target::Repo(path, "historyFilters".into()), serde_json::json!(saved));
                app.edit_history_filter(tab);
            })
            .choice(tr!("commands-apply-filter"), Kind::Primary, move |app, values| {
                if let Some(filter) = saved.get(&values.text("filter")) {
                    if let Err(error) = filter.validate() { return app.toast(false, error); }
                    app.set_history_filter(tab, Some(filter.clone()));
                }
            }));
    }

    pub(crate) fn set_history_filter(&mut self, tab: u64, filter: Option<HistoryFilter>) {
        if let Some(r) = self.repo_mut(tab) {
            r.ui.history_filter = filter;
            r.ui.select(Selection::Wip);
        }
        self.load_repo(tab);
    }

    pub(crate) fn open_history(&mut self, tab: u64, file: &str, mode: HistoryMode) {
        self.open_history_at(tab, file, mode, None);
    }

    pub(crate) fn open_history_at(&mut self, tab: u64, file: &str, mode: HistoryMode, start: Option<String>) {
        if let Some(r) = self.repo_mut(tab) {
            r.ui.history = Some(HistoryTarget { file: file.to_owned(), mode, sha: start.clone(), start });
            r.ui.diff = None;
        }
    }

    pub(crate) fn add_remote(&mut self, tab: u64) {
        self.remote_dialog(tab);
    }

    pub(crate) fn open_remote_details(&mut self, tab: u64, name: String) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let title = tr!("commands-remote-details", name = name);
        let dialog = Dialog::new(&title, Body::Text(tr!("commands-reading-remote-destinations").into()));
        let token = dialog.token;
        self.show_dialog(dialog);
        self.spawn(move || {
            let destinations = gitcraft_core::manage::remote_destinations(Path::new(&path), &name);
            super::Msg::Apply(Box::new(move |app| {
                if app.dialog.as_ref().is_none_or(|dialog| dialog.token != token) {
                    return;
                }
                let Some(view) = app.repo(tab).and_then(|repo| repo.view.as_ref()) else { return };
                let mut upstreams: Vec<_> = view.data.refs.iter()
                    .filter(|branch| branch.kind == RefKind::Local && super::ctxmenu::split_remote(view, &branch.upstream).is_some_and(|(remote, _)| remote == name))
                    .map(|branch| (branch.name.clone(), branch.upstream.clone(), branch.upstream_gone, view.data.head_branch.as_deref() == Some(branch.name.as_str())))
                    .collect();
                upstreams.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.0.cmp(&b.0)));
                let body = Body::Custom(Box::new(move |_, ui| {
                    let c = super::theme::p();
                    let url = |ui: &mut egui::Ui, value: &str| {
                        let shown = gitcraft_core::git::redact_diagnostic(value);
                        ui.add(egui::Label::new(egui::RichText::new(shown).monospace().size(text::CODE)).wrap().selectable(true));
                    };
                    for (heading, result) in [
                        (tr!("commands-fetch"), destinations.fetch.as_ref().map(std::slice::from_ref)),
                        (tr!("commands-push"), destinations.push.as_deref()),
                    ] {
                        ui.label(egui::RichText::new(heading).font(crate::app::fonts::semibold(text::BODY)));
                        match result {
                            Ok(urls) => {
                                for value in urls {
                                    url(ui, value);
                                }
                            }
                            Err(error) => {
                                ui.add(egui::Label::new(egui::RichText::new(error).color(super::theme::WARN)).wrap());
                            }
                        }
                        ui.add_space(crate::app::theme::space::SM);
                    }
                    ui.add_space(crate::app::theme::space::LG);
                    ui.label(egui::RichText::new(tr!("commands-tracking-branches")).font(crate::app::fonts::semibold(text::BODY)));
                    if upstreams.is_empty() {
                        ui.label(egui::RichText::new(tr!("commands-no-local-branches-track-this-remote")).color(c.fg3));
                    }
                    for (branch, upstream, gone, current) in &upstreams {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(branch).font(crate::app::fonts::semibold(text::BODY)));
                            if *current {
                                ui.label(egui::RichText::new(tr!("commands-current")).color(c.link).size(text::CAPTION));
                            }
                            ui.label(tr!("commands-tracks"));
                            ui.label(upstream);
                            if *gone {
                                ui.colored_label(super::theme::WARN, tr!("commands-missing-locally"));
                            }
                        });
                    }
                    false
                }));
                app.show_dialog(Dialog::new(&title, body).width(620.0).cancel_label(tr!("commands-close"))
                    .choice(tr!("commands-edit-remote"), Kind::Default, move |app, _| app.edit_remote(tab, &name)));
            }))
        });
    }

    pub(crate) fn edit_remote(&mut self, tab: u64, name: &str) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let urls = match gitcraft_core::manage::remote_edit_urls(Path::new(&path), name) {
            Ok(urls) if !urls.multiple => urls,
            Ok(_) => {
                self.dialog = Some(Dialog::new(tr!("commands-edit-remote"), Body::Text(tr!("core-git-remote-edit-multiple-urls", remote = name))));
                return;
            }
            Err(message) => {
                self.dialog = Some(Dialog::new(tr!("commands-edit-remote"), Body::Text(message)));
                return;
            }
        };
        let fields = vec![Field::new("name", tr!("commands-name"), FieldKind::Text), Field::new("url", tr!("commands-fetch-url"), FieldKind::Text),
            Field::new("push", tr!("commands-push-url"), FieldKind::Text).placeholder(tr!("commands-use-gits-configured-default"))];
        let old = name.to_owned();
        let d = Dialog::form(tr!("commands-edit-remote"), fields, tr!("commands-save"), move |app, v| app.act(tab, Action::RemoteEdit { name: old, new_name: s(v, "name"), url: s(v, "url"), push_url: s(v, "push") }))
            .text_value("name", name)
            .text_value("url", &urls.fetch)
            .text_value("push", &urls.push)
            .checked(|values| (values.text("url").trim().is_empty()).then(|| tr!("commands-enter-a-fetch-url").into()));
        self.dialog = Some(d);
    }

    pub(crate) fn remove_remote(&mut self, tab: u64, name: &str) {
        self.confirm_act(tab, &tr!("commands-remove", name = name), tr!("commands-the-remote-and-its-remote-tracking"), tr!("commands-remove-2"), Action::RemoteRemove { name: name.to_owned() });
    }

    pub(crate) fn add_worktree(&mut self, tab: u64, start: Option<String>) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let sep = if v.path.contains('\\') { "\\" } else { "/" };
        let parent = v.path.rsplit_once(['/', '\\']).map_or(v.path.as_str(), |(p, _)| p).to_owned();
        let folder = format!("{parent}{sep}{}-worktree", v.name);
        self.worktree_form(tab, WorktreeForm { folder, branch: String::new(), new_branch: true, start }, None);
    }

    fn worktree_form(&mut self, tab: u64, form: WorktreeForm, error: Option<String>) {
        let new_label = match &form.start {
            Some(s) => tr!("commands-create-a-new-branch-from", start = s.chars().take(8).collect::<String>()),
            None => tr!("commands-create-this-as-a-new-branch").into(),
        };
        let fields = vec![
            Field::new("path", tr!("commands-folder-for-the-worktree"), FieldKind::Folder),
            Field::new("branch", tr!("commands-branch"), FieldKind::Text).placeholder(tr!("commands-existing-branch-or-a-new-branch")),
            Field::new("new", &new_label, FieldKind::Check),
        ];
        let mut dialog = Dialog::new(tr!("commands-add-a-new-worktree"), Body::Form { intro: tr!("commands-a-worktree-is-a-second-working").into(), fields, grid: false })
            .text_value("path", &form.folder)
            .text_value("branch", &form.branch)
            .flag_value("new", form.new_branch)
            .choice(tr!("commands-create-worktree"), Kind::Primary, move |app, values| {
                app.review_worktree_creation(tab, WorktreeForm {
                    folder: s(values, "path"),
                    branch: s(values, "branch"),
                    new_branch: values.flag("new"),
                    start: form.start,
                });
            });
        dialog.error = error;
        self.dialog = Some(dialog);
    }

    fn review_worktree_creation(&mut self, tab: u64, form: WorktreeForm) {
        let Some(repo) = self.repo(tab).map(|repo| repo.path.clone()) else { return };
        let dialog = Dialog::new(tr!("commands-add-a-new-worktree"), Body::Text(tr!("commands-checking-the-folder-and-branch").into()));
        let token = dialog.token;
        self.dialog = Some(dialog);
        self.spawn(move || {
            let review = worktrees::review_creation(Path::new(&repo), &form.folder, &form.branch, form.new_branch);
            super::Msg::Apply(Box::new(move |app| {
                if !app.finish_worktree_check(token, tab, &repo) { return }
                match review {
                    Ok(CreationCheck::Ready(path)) => app.act(tab, Action::WorktreeAdd {
                        path, branch: form.branch, new_branch: form.new_branch, start: form.start,
                    }),
                    Ok(CreationCheck::Existing { path, message, openable }) => {
                        let mut dialog = Dialog::new(tr!("commands-worktree-already-exists"), Body::Text(message))
                            .choice(tr!("commands-edit-details"), Kind::Default, move |app, _| app.worktree_form(tab, form, None));
                        if openable {
                            dialog = dialog.choice(tr!("commands-open-worktree"), Kind::Primary, move |app, _| app.open_repo(&path));
                        }
                        app.dialog = Some(dialog);
                    }
                    Err(error) => app.worktree_form(tab, form, Some(error)),
                }
            }))
        });
    }

    pub(crate) fn lock_worktree(&mut self, tab: u64, wt: &str) {
        let wt = wt.to_owned();
        let mut d = Dialog::prompt(tr!("commands-lock-worktree"), tr!("commands-message-optional"), "", tr!("commands-lock"), move |app, v| app.act(tab, Action::WorktreeLock { path: wt, message: s(v, "value") }));
        d.check = None;
        self.dialog = Some(d);
    }

    pub(crate) fn remove_worktree(&mut self, tab: u64, wt: &str) {
        self.review_worktree_removal(tab, wt, None);
    }

    /// Remove a worktree and, if chosen, the branch it had checked out: locally, or locally and on its remote.
    pub(crate) fn remove_worktree_and_branch(&mut self, tab: u64, wt: &str, branch: &str) {
        self.review_worktree_removal(tab, wt, Some(branch.to_owned()));
    }

    fn review_worktree_removal(&mut self, tab: u64, path: &str, branch: Option<String>) {
        let Some(repo) = self.repo(tab).map(|repo| repo.path.clone()) else { return };
        let path = path.to_owned();
        let dialog = Dialog::new(tr!("commands-review-worktree-removal"), Body::Text(tr!("commands-checking-the-folder-and-its-git").into()));
        let token = dialog.token;
        self.dialog = Some(dialog);
        self.spawn(move || {
            let review = worktrees::review_removal(Path::new(&repo), &path);
            let upstream = branch.as_deref().and_then(|name| RemoteBranch::review(Path::new(&repo), name));
            super::Msg::Apply(Box::new(move |app| {
                if !app.finish_worktree_check(token, tab, &repo) { return }
                match review {
                    Ok((worktree, state)) => app.confirm_worktree_removal(tab, worktree, state, branch, upstream),
                    Err(error) => app.dialog = Some(Dialog::new(tr!("commands-could-not-check-worktree"), Body::Text(error))),
                }
            }))
        });
    }

    fn finish_worktree_check(&mut self, token: u64, tab: u64, repo: &str) -> bool {
        if !self.dialog.as_ref().is_some_and(|d| d.token == token) { return false }
        self.dialog = None;
        self.repo(tab).is_some_and(|open| open.path == repo)
    }

    fn confirm_worktree_removal(&mut self, tab: u64, worktree: gitcraft_core::git::Worktree, state: RemovalState, branch: Option<String>, upstream: Option<RemoteBranch>) {
        let wt = worktree.path;
        let (intro, stale_only) = match state {
            RemovalState::Locked => {
                let message = tr!("commands-this-worktree-is-locked-unlock-it", path = wt);
                self.dialog = Some(Dialog::new(tr!("commands-worktree-is-locked"), Body::Text(message)));
                return;
            }
            RemovalState::MissingFolder => (tr!("commands-the-worktree-folder-is-missing-only", path = wt), true),
            RemovalState::MissingLink => (tr!("commands-the-git-link-is-missing-the", path = wt), true),
            RemovalState::Connected(status) => {
                let staged = status.staged.len();
                let untracked = status.unstaged.iter().filter(|file| file.status == '?').count();
                let unstaged = status.unstaged.len() - untracked;
                let dirty = staged + unstaged + untracked > 0 || status.conflicted;
                let status = if dirty {
                    let conflicts = if status.conflicted { tr!("commands-unresolved-conflicts") } else { "" };
                    tr!("commands-staged-unstaged-untracked-deleting-these-changes", staged = staged, unstaged = unstaged, untracked = untracked, conflicts = conflicts)
                } else {
                    tr!("commands-no-staged-unstaged-or-untracked-changes").into()
                };
                (format!("{wt}\n\n{status}"), false)
            }
        };
        let label = if stale_only { tr!("commands-remove-registration") } else { tr!("commands-remove-worktree") };
        let Some(branch) = branch.filter(|branch| *branch == worktree.branch) else {
            self.dialog = Some(Dialog::confirm_with(tr!("commands-remove-worktree-2"), &tr!("commands-the-branch-will-be-kept", intro = intro), label, true, move |app, _| {
                app.act_worktree_removal(tab, Action::WorktreeRemove { path: wt, force: false, stale_only });
            }));
            return;
        };
        let mut fields = vec![Field::new("local", &tr!("commands-also-delete-the-branch", branch = branch), FieldKind::Check)];
        if let Some(up) = &upstream {
            fields.push(Field::new("remote", &tr!("commands-also-delete-from-the-remote", upstream = up.name()), FieldKind::Check).when("local"));
        }
        let d = Dialog::new(tr!("commands-remove-worktree-2"), Body::Form { intro, fields, grid: false })
            .choice(label, Kind::Danger, move |app, values| {
                let action = if values.flag("local") {
                    Action::WorktreeRemoveAndBranch {
                        path: wt, branch, expected: worktree.head, stale_only, force: false,
                        remote_branch: upstream.filter(|_| values.flag("remote")),
                    }
                } else {
                    Action::WorktreeRemove { path: wt, force: false, stale_only }
                };
                app.act_worktree_removal(tab, action);
            });
        self.dialog = Some(d);
    }

    fn act_worktree_removal(&mut self, tab: u64, action: Action) {
        let target = match &action {
            Action::WorktreeRemove { path, .. } | Action::WorktreeRemoveAndBranch { path, .. } => self.tab_of(path),
            _ => None,
        };
        if target.is_some_and(|target| self.has_unsaved(Some(&[target]))) {
            self.toast(false, tr!("commands-save-or-discard-open-editor-changes"));
            return;
        }
        self.act(tab, action);
    }

    pub(super) fn offer_force_worktree_removal(
        &mut self, tab: u64, action: &Action, result: &gitcraft_core::actions::ActionResult,
    ) -> bool {
        if self.dialog.is_some() || self.repo(tab).is_none() {
            return false;
        }
        let Some(action) = action.force_worktree_retry(result) else { return false };
        let (path, branches) = match &action {
            Action::WorktreeRemove { path, .. } => (path, String::new()),
            Action::WorktreeRemoveAndBranch { path, branch, remote_branch, .. } => {
                let mut branches = tr!("commands-local-branch-will-also-be-deleted", branch = branch);
                if let Some(remote_branch) = remote_branch {
                    branches.push_str(&tr!("commands-remote-branch-will-also-be-deleted", remote_branch = remote_branch.name()));
                }
                (path, branches)
            }
            _ => return false,
        };
        let warning = tr!("commands-this-worktree-has-local-changes-force", path = path, branches = branches);
        self.dialog = Some(Dialog::confirm_with(tr!("commands-force-remove-worktree"), &warning, tr!("commands-force-remove"), true, move |app, _| {
            app.act_worktree_removal(tab, action);
        }));
        true
    }

    pub(crate) fn add_submodule(&mut self, tab: u64) {
        let fields = vec![Field::new("url", tr!("commands-remote-url"), FieldKind::Text).placeholder("https://github.com/owner/library.git"), Field::new("path", tr!("commands-path"), FieldKind::Text).placeholder("libs/library")];
        self.dialog = Some(Dialog::form(tr!("commands-add-submodule"), fields, tr!("commands-add-submodule"), move |app, v| app.act(tab, Action::SubmoduleAdd { url: s(v, "url"), path: s(v, "path") })));
    }

    pub(crate) fn inspect_submodule(&mut self, tab: u64, file: &str) {
        let Some(repo) = self.repo(tab).map(|tab| tab.path.clone()) else { return };
        let loading = Dialog::new(tr!("commands-submodule-details"), Body::Text(tr!("commands-reading-revisions-and-working-tree").into())).cancel_label(tr!("commands-close"));
        let token = loading.token;
        self.dialog = Some(loading);
        let file = file.to_owned();
        self.spawn(move || {
            let result = gitcraft_core::manage::submodule_details(Path::new(&repo), &file);
            super::Msg::Apply(Box::new(move |app| {
                if !app.dialog.as_ref().is_some_and(|dialog| dialog.token == token) {
                    return;
                }
                app.dialog = Some(match result {
                    Ok(details) => submodule_dialog(tab, file, details),
                    Err(error) => Dialog::info(tr!("commands-submodule-details"), &error),
                });
            }))
        });
    }

    pub(crate) fn init_gitflow(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let c = gitcraft_core::manage::gitflow_config(Path::new(&path));
        let title = if c.initialized { tr!("commands-update-gitflow-config") } else { tr!("commands-initialize-gitflow") };
        let fields = vec![
            Field::new("master", tr!("commands-main-master"), FieldKind::Text),
            Field::new("develop", tr!("commands-develop"), FieldKind::Text),
            Field::new("feature", tr!("commands-feature-prefix"), FieldKind::Text),
            Field::new("release", tr!("commands-release-prefix"), FieldKind::Text),
            Field::new("hotfix", tr!("commands-hotfix-prefix"), FieldKind::Text),
            Field::new("versiontag", tr!("commands-version-tag-prefix"), FieldKind::Text),
        ];
        let intro = if c.initialized { tr!("commands-changing-these-prefixes-will-cause-any") } else { "" };
        let d = Dialog::new(title, Body::Form { intro: intro.into(), fields, grid: false })
            .text_value("master", &c.master)
            .text_value("develop", &c.develop)
            .text_value("feature", &c.feature)
            .text_value("release", &c.release)
            .text_value("hotfix", &c.hotfix)
            .text_value("versiontag", &c.versiontag)
            .checked(|values| ["feature", "release", "hotfix"].iter().any(|key| values.text(key).trim().is_empty())
                .then(|| tr!("core-system-gitflow-prefix-required").into()))
            .choice(title, Kind::Primary, move |app, v| {
                let config = gitcraft_core::manage::GitflowConfig { master: s(v, "master"), develop: s(v, "develop"), feature: s(v, "feature"), release: s(v, "release"), hotfix: s(v, "hotfix"), versiontag: s(v, "versiontag"), initialized: true };
                app.act(tab, Action::GitflowInit { config });
            });
        self.dialog = Some(d);
    }

    pub(crate) fn start_gitflow(&mut self, tab: u64, kind: &'static str) {
        let field = tr!("commands-gitflow-name", kind = kind);
        let title = tr!("commands-gitflow-start", kind = kind);
        self.dialog = Some(Dialog::prompt(&title, &field, "", &title, move |app, v| app.act(tab, Action::GitflowStart { kind: kind.into(), name: s(v, "value") })));
    }

    pub(crate) fn finish_gitflow(&mut self, tab: u64, kind: &'static str, name: &str) {
        let mut fields = vec![Field::new("delete", tr!("commands-delete-branch"), FieldKind::Check)];
        if kind != "feature" {
            fields.push(Field::new("tag", tr!("commands-tag-message"), FieldKind::Text).placeholder(tr!("commands-tag-message-2")));
        }
        let name = name.to_owned();
        let d = Dialog::form(&tr!("commands-gitflow-finish-named", kind = kind, name = name), fields, tr!("commands-review-finish"), move |app, v| {
            let Some(repo) = app.repo(tab) else { return };
            let path = repo.path.clone();
            let keep = !v.flag("delete");
            let tag_message = s(v, "tag");
            app.spawn(move || {
                let reviewed = gitcraft_core::manage::review_gitflow_finish(Path::new(&path), kind, &name, keep);
                super::Msg::Apply(Box::new(move |app: &mut App| {
                    if app.active != tab || app.dialog.is_some() || app.repo(tab).is_none_or(|repo| repo.path != path) {
                        return;
                    }
                    let reviewed = match reviewed {
                        Ok(reviewed) => reviewed,
                        Err(error) => {
                            app.dialog = Some(Dialog::info(tr!("commands-gitflow-finish-unavailable"), &error));
                            return;
                        }
                    };
                    let title = tr!("commands-review-gitflow-finish", name = name);
                    let mut effects = tr!("commands-source", branch = reviewed.source.branch, sha = reviewed.source.sha);
                    for (index, target) in reviewed.targets.iter().enumerate() {
                        if index == 0 && reviewed.existing_tag_commit.is_some() {
                            effects.push_str(&tr!("commands-previously-merged-into", branch = target.branch));
                        } else {
                            effects.push_str(&tr!("commands-merge-into", branch = target.branch, sha = target.sha));
                        }
                        if index == 0 && let Some(tag) = &reviewed.tag {
                            if let Some(existing) = &reviewed.existing_tag_commit {
                                effects.push_str(&tr!("commands-reuse-tag-at", tag = tag, existing = existing));
                            } else {
                                effects.push_str(&tr!("commands-create-annotated-tag-on-the-merge", tag = tag));
                            }
                        }
                    }
                    effects.push_str(if keep { tr!("commands-keep-the-source-branch") } else { tr!("commands-delete-the-source-branch-after-the") });
                    app.dialog = Some(Dialog::confirm_with(&title, &effects, &tr!("commands-gitflow-finish", kind = kind), !keep, move |app, _| {
                        app.act(tab, Action::GitflowFinish { kind: kind.into(), name, keep, tag_message, reviewed: Some(reviewed) });
                    }));
                }))
            });
        })
        .flag_value("delete", true);
        self.dialog = Some(d);
    }

    pub(crate) fn repository_maintenance(&mut self, tab: u64) {
        let d = Dialog::new(tr!("commands-repository-maintenance"), Body::Text(tr!("commands-optimize-local-git-data-rebuild-the").into()))
            .choice(tr!("commands-run-garbage-collection"), Kind::Default, move |app, _| {
                app.dialog = Some(Dialog::confirm_with(
                    tr!("commands-run-git-garbage-collection"),
                    tr!("commands-git-may-remove-unreachable-objects-according"),
                    tr!("commands-run-maintenance"),
                    false,
                    move |app, _| app.act(tab, Action::MaintainRepository { task: "gc".into() }),
                ));
            })
            .choice(tr!("commands-write-commit-graph"), Kind::Default, move |app, _| app.act(tab, Action::MaintainRepository { task: "commitGraph".into() }))
            .choice(tr!("commands-fetch-and-prune-remotes"), Kind::Default, move |app, _| app.act(tab, Action::Fetch));
        self.dialog = Some(d);
    }

    pub(crate) fn fetch_more_history(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let info = match gitcraft_core::extras::history_fetch_info(Path::new(&path)) {
            Ok(i) => i,
            Err(e) => return self.toast(false, e),
        };
        if info.remotes.is_empty() {
            return self.toast(false, tr!("commands-add-a-remote-before-fetching-history"));
        }
        let mut options: Vec<(&str, &str)> = Vec::new();
        if info.shallow {
            options.push((tr!("commands-fetch-500-more-commits"), "deepen"));
            options.push((tr!("commands-fetch-all-history"), "unshallow"));
        }
        if !info.promisor_remotes.is_empty() {
            options.push((tr!("commands-download-filtered-objects"), "objects"));
        }
        if options.is_empty() {
            return self.toast(true, tr!("commands-this-repository-already-has-complete-history"));
        }
        let mut d = Dialog::new(tr!("commands-fetch-more-repository-history"), Body::Text(tr!("commands-choose-how-much-to-download-full").into()));
        for (label, mode) in options {
            let remotes = if mode == "objects" { info.promisor_remotes.clone() } else { info.remotes.clone() };
            d = d.choice(label, Kind::Default, move |app, _| {
                let first = remotes.first().cloned().unwrap_or_default();
                let field = Field::new("remote", tr!("commands-remote"), FieldKind::Select(remotes.iter().map(|r| (r.clone(), r.clone())).collect()));
                let d = Dialog::form(label, vec![field], tr!("commands-fetch"), move |app, v| app.act(tab, Action::FetchHistory { remote: s(v, "remote"), mode: mode.into() })).text_value("remote", &first);
                app.dialog = Some(d);
            });
        }
        self.dialog = Some(d);
    }

    pub(crate) fn recover_discarded(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let backups = match gitcraft_core::discard_backups::list(Path::new(&path)) {
            Ok(b) => b,
            Err(e) => return self.toast(false, e),
        };
        if backups.is_empty() {
            return self.toast(true, tr!("commands-no-discarded-changes-to-recover"));
        }
        let options = backups.iter().enumerate().map(|(i, b)| (b.reference.clone(), format!("{} · {}. {}", super::widgets::format_date(b.time as i64, "MM/DD/YYYY h:mm:ss A"), i + 1, b.subject))).collect();
        let first = backups[0].reference.clone();
        let d = Dialog::new(tr!("commands-recover-discarded-changes"), Body::Form { intro: tr!("commands-restores-the-files-and-staging-from").into(), fields: vec![Field::new("reference", tr!("commands-backup"), FieldKind::Select(options))], grid: false })
            .text_value("reference", &first)
            .choice(tr!("commands-restore"), Kind::Primary, move |app, v| app.act(tab, Action::RestoreDiscard { reference: s(v, "reference") }));
        self.dialog = Some(d);
    }

    pub(crate) fn compare_ranges(&mut self, tab: u64) {
        let fields = vec![Field::new("before", tr!("commands-before"), FieldKind::Text).placeholder("base..old-tip"), Field::new("after", tr!("commands-after"), FieldKind::Text).placeholder("base..new-tip")];
        let d = Dialog::new(tr!("commands-compare-commit-ranges"), Body::Form { intro: tr!("commands-compare-two-versions-of-a-series").into(), fields, grid: false }).choice(tr!("commands-compare"), Kind::Primary, move |app, v| {
            let Some(path) = app.repo(tab).map(|r| r.path.clone()) else { return };
            let (before, after) = (s(v, "before"), s(v, "after"));
            app.spawn(move || {
                let result = gitcraft_core::extras::range_diff(Path::new(&path), &before, &after).map(|text| if text.trim().is_empty() { tr!("commands-no-commits-to-compare").into() } else { text });
                super::Msg::Mono { title: tr!("commands-compare-commit-ranges-2", before = before, after = after), result }
            });
        });
        self.dialog = Some(d);
    }

    pub(crate) fn reflog_dialog(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        match gitcraft_core::extras::reflog(Path::new(&path)) {
            Ok(entries) => {
                let rows = entries.iter().map(|e| (e.message.clone(), format!("{} · {}", e.sha.chars().take(10).collect::<String>(), e.selector))).collect();
                let shas: Vec<String> = entries.iter().map(|e| e.sha.clone()).collect();
                let on_pick = std::rc::Rc::new(move |app: &mut App, i: usize| app.prompt_branch(tab, shas.get(i).cloned(), false));
                let body = Body::Pick { hint: tr!("commands-search-the-last-200-entries").into(), filter: String::new(), rows, button: tr!("commands-create-branch-here").into(), on_pick };
                self.dialog = Some(Dialog::new(tr!("commands-recover-commits-from-reflog"), body).width(740.0).cancel_label(tr!("commands-close")));
            }
            Err(e) => self.toast(false, e),
        }
    }

    pub(crate) fn lfs_track_prompt(&mut self, tab: u64) {
        self.dialog = Some(Dialog::prompt(tr!("commands-track-with-git-lfs"), tr!("commands-pattern-for-example-psd-or-assets"), "*.psd", tr!("commands-track"), move |app, v| app.act(tab, Action::LfsTrack { pattern: s(v, "value"), lockable: false })));
    }

    pub(crate) fn review_lfs_cache(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|repo| repo.path.clone()) else { return };
        let dialog = Dialog::new(tr!("commands-git-lfs-cache"), Body::Text(tr!("commands-checking-the-local-cache").into()));
        let token = dialog.token;
        self.dialog = Some(dialog);
        self.spawn(move || {
            let preview = gitcraft_core::manage::preview_lfs_prune(Path::new(&path));
            super::Msg::Apply(Box::new(move |app| app.lfs_cache_review_ready(tab, &path, token, preview)))
        });
    }

    fn lfs_cache_review_ready(&mut self, tab: u64, path: &str, token: u64, preview: Result<gitcraft_core::manage::LfsPrunePreview, String>) {
        if self.dialog.as_ref().is_none_or(|dialog| dialog.token != token) { return; }
        self.dialog = None;
        if self.repo(tab).is_none_or(|repo| repo.path != path) { return; }
        let preview = match preview {
            Ok(preview) => preview,
            Err(message) => return self.toast(false, message),
        };
        if preview.objects.is_empty() {
            self.dialog = Some(Dialog::new(tr!("commands-git-lfs-cache"), Body::Text(tr!("commands-git-lfs-found-no-cached-objects").into())).cancel_label(tr!("commands-close")));
            return;
        }
        let count = preview.objects.len();
        let size = super::diff::format_file_size(preview.bytes);
        let estimate = tr!("commands-git-lfs-found-cached-totaling-older", path = path, count = count, size = size);
        if !preview.supports_verification {
            let message = tr!("commands-has-no-git-lfs-batch-endpoint", estimate = estimate, remote = preview.remote);
            self.dialog = Some(Dialog::new(tr!("commands-git-lfs-cache"), Body::Text(message)).cancel_label(tr!("commands-close")));
            return;
        }
        let message = tr!("commands-before-clearing-the-cache-git-lfs", estimate = estimate, remote = preview.remote);
        self.dialog = Some(Dialog::new(tr!("commands-review-git-lfs-cache-cleanup-2"), Body::Text(message))
            .choice(tr!("commands-verify-and-prune"), Kind::Danger, move |app, _| app.act(tab, Action::LfsPrune { preview })));
    }

    /// After a worktree action succeeded: a new worktree opens in a tab of its own, and a removed
    /// one's tab closes.
    pub(crate) fn worktree_done(&mut self, tab: u64, action: &Action) {
        match action {
            Action::WorktreeAdd { path, .. } => {
                // Git resolves a relative folder against the repository, not against GitCraft's own folder.
                let folder = match self.repo(tab) {
                    Some(r) => Path::new(&r.path).join(path),
                    None => Path::new(path).to_path_buf(),
                };
                if folder.is_dir() {
                    let folder = folder.to_string_lossy().into_owned();
                    // The new worktree starts with the source repository's view: hidden, soloed and pinned refs.
                    if let Some(source) = self.repo(tab).map(|r| r.path.clone()) {
                        self.inherit_view(&source, &folder);
                    }
                    self.open_repo(&folder);
                }
            }
            Action::WorktreeRemove { path, .. } | Action::WorktreeRemoveAndBranch { path, .. } => {
                if let Some(t) = self.tab_of(path) {
                    self.close_tab(t);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
#[test]
fn lfs_cache_review_updates_only_its_own_dialog() {
    let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let tab = 42;
    let path = "lfs-cache-fixture";
    app.ensure_repo(tab, path);
    let preview = gitcraft_core::manage::LfsPrunePreview {
        objects: vec![], bytes: 0, remote: "origin".into(), supports_verification: true,
    };
    let loading = Dialog::new("Git LFS cache", Body::Text("Checking".into()));
    let replacement = Dialog::prompt("Other dialog", "Field", "unsaved input", "Save", |_, _| {});
    let replacement_token = replacement.token;
    app.dialog = Some(replacement);
    app.lfs_cache_review_ready(tab, path, loading.token, Ok(preview.clone()));
    assert_eq!(app.dialog.as_ref().unwrap().token, replacement_token);
    let token = loading.token;
    app.dialog = Some(loading);
    app.lfs_cache_review_ready(tab, path, token, Ok(preview));
    assert!(matches!(&app.dialog.as_ref().unwrap().body, Body::Text(text) if text.contains("no cached objects")));
}
