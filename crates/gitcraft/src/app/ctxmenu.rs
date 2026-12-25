//! Right-click menus for commits, branches, tags, stashes and files, with GitCraft's
//! items in their order. Menus are built as data while a frame is drawn; the chosen item runs
//! afterwards with the whole app.

use super::App;
use super::dialogs::{Body, Dialog, fit_button_label};
use super::icons::{self, Icon};
use super::rebase::{adjacent_on_line, base_for, head_line};
use super::theme::{ACCENT, p};
use super::widgets::{self, Kind, REMOVED, Tip};
use gitcraft_core::actions::Action;
use gitcraft_core::git::{Commit, GitRef, RefKind, Stash};
use gitcraft_core::session::RepoView;
use crate::app::theme::text;

/// Work to do with the app once the frame is drawn.
pub type Later = Box<dyn FnOnce(&mut App)>;

pub enum Entry {
    /// `checked` is `Some` for an item that can be on or off, such as a column or the chosen agent.
    Item { label: String, enabled: bool, danger: bool, checked: Option<bool>, run: Later },
    Sub { label: String, enabled: bool, children: Vec<Entry> },
    Separator,
    Heading(String),
}

pub fn item(label: impl Into<String>, run: impl FnOnce(&mut App) + 'static) -> Entry {
    Entry::Item { label: label.into(), enabled: true, danger: false, checked: None, run: Box::new(run) }
}

/// An item that is on or off: a tick marks it while `on`. Don't type a ✓ into the label.
pub fn check(label: impl Into<String>, on: bool, run: impl FnOnce(&mut App) + 'static) -> Entry {
    Entry::Item { label: label.into(), enabled: true, danger: false, checked: Some(on), run: Box::new(run) }
}

pub fn danger(label: impl Into<String>, run: impl FnOnce(&mut App) + 'static) -> Entry {
    Entry::Item { label: label.into(), enabled: true, danger: true, checked: None, run: Box::new(run) }
}

pub fn off(entry: Entry, enabled: bool) -> Entry {
    match entry {
        Entry::Item { label, danger, checked, run, .. } => Entry::Item { label, enabled, danger, checked, run },
        Entry::Sub { label, children, .. } => Entry::Sub { label, enabled, children },
        other => other,
    }
}

pub fn sub(label: impl Into<String>, children: Vec<Entry>) -> Entry {
    Entry::Sub { label: label.into(), enabled: true, children }
}

pub fn act(tab: u64, action: Action) -> impl FnOnce(&mut App) {
    move |app| app.act(tab, action)
}

/// The width of the column that holds the tick of checked items.
const CHECK_COLUMN: f32 = 16.0;

/// The tick column before an item's label: an accent check icon while `on`, empty otherwise, so every
/// label in a menu with check items starts at the same x.
pub fn check_column<'a>(on: bool) -> egui::Atom<'a> {
    egui::Atom::paint(egui::Vec2::splat(CHECK_COLUMN), move |ui, args| {
        if on {
            icons::paint(ui, args.rect, Icon::Check, super::theme::size::ICON, ACCENT);
        }
    })
}

/// A row of a hand-built pop-up menu whose rows keep the tick column, drawn as [`show`] draws its items.
/// `on` is `Some` for a row that can be ticked: an option that is on or off, or with `choice` one
/// choice of a set (screen readers hear a check item or a radio item). `None` keeps the column empty.
pub fn check_row(ui: &mut egui::Ui, label: &str, on: Option<bool>, choice: bool) -> egui::Response {
    let button = egui::Button::new((check_column(on == Some(true)), egui::RichText::new(label).size(text::BODY)));
    let response = ui.add(button.frame_when_inactive(false));
    if let Some(on) = on {
        response.ctx.accesskit_node_builder(response.id, |node| {
            node.set_role(if choice { egui::accesskit::Role::MenuItemRadio } else { egui::accesskit::Role::MenuItemCheckBox });
            node.set_label(label);
            node.set_toggled(if on { egui::accesskit::Toggled::True } else { egui::accesskit::Toggled::False });
        });
    }
    response
}

/// A submenu row in a menu of [`check_row`]s, with the tick column left empty.
pub fn check_sub<R>(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui) -> R) {
    ui.menu_button((check_column(false), egui::RichText::new(label).size(text::BODY)), add);
}

/// Draw `entries` in an open menu; the chosen one goes to `later`.
pub fn show(ui: &mut egui::Ui, entries: Vec<Entry>, later: &mut Vec<Later>) {
    ui.set_min_width(220.0);
    // A level with check items keeps the tick column on every row, as native menus do.
    let column = entries.iter().any(|e| matches!(e, Entry::Item { checked: Some(_), .. }));
    let mut last_sep = true;
    let n = entries.len();
    for (i, e) in entries.into_iter().enumerate() {
        match e {
            Entry::Separator => {
                if !last_sep && i + 1 < n {
                    ui.separator();
                    last_sep = true;
                }
            }
            Entry::Heading(text) => {
                widgets::menu_heading(ui, &text);
                last_sep = false;
            }
            Entry::Item { label, enabled, danger, checked, run } => {
                let text = egui::RichText::new(&label).size(text::BODY);
                let text = if danger { text.color(REMOVED) } else { text };
                let button = if column {
                    egui::Button::new((check_column(checked == Some(true)), text))
                } else {
                    egui::Button::new(text)
                };
                let response = ui.add_enabled(enabled, button.frame_when_inactive(false));
                if let Some(on) = checked {
                    // Screen readers hear a check item and whether it is on, not a tick character.
                    response.ctx.accesskit_node_builder(response.id, |node| {
                        node.set_role(egui::accesskit::Role::MenuItemCheckBox);
                        node.set_label(label.as_str());
                        node.set_toggled(if on { egui::accesskit::Toggled::True } else { egui::accesskit::Toggled::False });
                    });
                }
                if response.clicked() {
                    later.push(run);
                    ui.close();
                }
                last_sep = false;
            }
            Entry::Sub { label, enabled, children } => {
                ui.add_enabled_ui(enabled, |ui| {
                    let text = egui::RichText::new(label).size(text::BODY);
                    if column {
                        ui.menu_button((check_column(false), text), |ui| show(ui, children, later));
                    } else {
                        ui.menu_button(text, |ui| show(ui, children, later));
                    }
                });
                last_sep = false;
            }
        }
    }
}

/// Attach a right-click menu, built only while it is open: `build` runs on every such frame.
pub fn attach(response: &egui::Response, later: &mut Vec<Later>, build: impl FnOnce() -> Vec<Entry>) {
    response.context_menu(|ui| show(ui, build(), later));
}

/// Room a row keeps free at its right end for [`attach_row`]'s "⋮" button.
pub const ROW_ACTIONS_W: f32 = 26.0;

/// A row's menu on right-click, plus a "⋮" button at its right end that opens the same menu.
/// The button shows on hover, while open, and on the highlighted row (`selected`).
pub fn attach_row(ui: &mut egui::Ui, row: &egui::Response, selected: bool, later: &mut Vec<Later>, build: impl FnOnce() -> Vec<Entry>) {
    let c = p();
    let size = ROW_ACTIONS_W - 6.0;
    let rect = egui::Rect::from_min_size(egui::pos2(row.rect.right() - ROW_ACTIONS_W, row.rect.center().y - size / 2.0), egui::Vec2::splat(size));
    let button = ui.interact(rect, row.id.with("actions"), egui::Sense::click());
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("commands-more-actions")));
    let button = button.tip(tr!("commands-more-actions"));
    let focused = button.has_focus();
    let corner = egui::CornerRadius::same(crate::app::theme::radius::SM);
    // Drawn as `widgets::icon_button` is: bare, a fill under the pointer, and the shared focus ring.
    super::widgets::focus_ring(ui, &button, rect, corner);
    if selected || focused || row.hovered() || button.hovered() || egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&button)) {
        if button.hovered() {
            ui.painter().rect_filled(rect, corner, c.white(if button.is_pointer_button_down_on() { 0.06 } else { 0.09 }));
        }
        icons::paint(ui, rect, Icon::EllipsisVertical, crate::app::theme::size::ICON, if button.hovered() || focused { c.white(1.0) } else { c.fg2 });
    }
    // Build the menu once, whichever trigger opens it.
    let build = std::cell::RefCell::new(Some(build));
    let entries = || build.borrow_mut().take().map(|build| build()).unwrap_or_default();
    row.context_menu(|ui| show(ui, entries(), later));
    let trigger = (button.clicked() || button.secondary_clicked()).then_some(egui::SetOpenCommand::Toggle);
    egui::Popup::menu(&button).open_memory(trigger).show(|ui| show(ui, entries(), later));
}

/// Which remote a remote-tracking name (origin/feature/x) belongs to; remote names can hold "/" too.
pub fn split_remote(repo: &RepoView, name: &str) -> Option<(String, String)> {
    // The longest remote name that ends at a "/" wins, so `team` never shadows `team/forks`.
    let remote = repo.data.remotes.iter().filter(|r| name.strip_prefix(r.as_str()).is_some_and(|rest| rest.starts_with('/'))).max_by_key(|r| r.len())?;
    Some((remote.clone(), name[remote.len() + 1..].to_owned()))
}

/// Whether `ancestor` is reachable from `tip` through the loaded parents, or Git's full graph.
pub fn is_loaded_ancestor(repo: &RepoView, ancestor: &str, tip: &str) -> bool {
    let parents: std::collections::HashMap<&str, &Vec<String>> = repo.data.commits.iter().map(|c| (c.sha.as_str(), &c.parents)).collect();
    let mut pending = vec![tip.to_owned()];
    let mut seen = std::collections::HashSet::new();
    while let Some(sha) = pending.pop() {
        if sha == ancestor {
            return true;
        }
        if !seen.insert(sha.clone()) {
            continue;
        }
        if let Some(ps) = parents.get(sha.as_str()) {
            pending.extend(ps.iter().cloned());
        }
    }
    !repo.path.is_empty() && gitcraft_core::git::run(std::path::Path::new(&repo.path), &["merge-base", "--is-ancestor", ancestor, tip]).ok
}

fn reset_menu(tab: u64, repo: &RepoView, sha: &str) -> Entry {
    let head = repo.data.head_branch.clone().unwrap_or_else(|| "HEAD".into());
    let (s1, s2, s3) = (sha.to_owned(), sha.to_owned(), sha.to_owned());
    let head2 = head.clone();
    sub(
        tr!("commands-reset-to-this-commit", branch = head),
        vec![
            item(tr!("commands-soft-keep-all-changes"), act(tab, Action::Reset { sha: s1, mode: "soft".into() })),
            item(tr!("commands-mixed-keep-working-copy-but-reset"), act(tab, Action::Reset { sha: s2, mode: "mixed".into() })),
            danger(tr!("commands-hard-discard-all-changes"), move |app| {
                app.confirm_act(
                    tab,
                    &tr!("commands-reset-to-this-commit-2", branch = head2),
                    tr!("commands-hard-reset-throws-away-all-uncommitted"),
                    tr!("commands-reset-hard"),
                    Action::Reset { sha: s3, mode: "hard".into() },
                )
            }),
        ],
    )
}

/// Branch drags share a payload across sidebar rows and graph labels.
#[derive(Clone)]
pub(super) struct BranchDrag {
    tab: u64,
    reference: GitRef,
}

impl BranchDrag {
    pub(super) fn new(tab: u64, reference: &GitRef) -> Self {
        Self { tab, reference: reference.clone() }
    }

    pub(super) fn name(&self) -> &str {
        &self.reference.name
    }

    pub(super) fn accepts(&self, tab: u64, target: &GitRef) -> bool {
        self.tab == tab && self.reference.full != target.full && target.kind != RefKind::Tag
    }
}

fn ref_is_current(view: &RepoView, reference: &GitRef) -> bool {
    view.data.refs.iter().any(|current| current.full == reference.full && current.sha == reference.sha)
}

/// Actions offered when one branch is dropped on another.
fn dropped_actions(v: &RepoView, source: &GitRef, target: &GitRef, head: Option<&str>) -> Vec<(String, Action)> {
    let is_head = |r: &GitRef| r.kind == RefKind::Local && head == Some(r.name.as_str());
    let (s, t) = (&source.name, &target.name);
    let mut choices: Vec<(String, Action)> = Vec::new();
    // The branch behind moves to the one ahead, whichever side of the drop it is on.
    if target.kind == RefKind::Local && target.sha != source.sha && is_loaded_ancestor(v, &target.sha, &source.sha) {
        choices.push((tr!("commands-fast-forward-to", branch = t, to = s), Action::FastForward { branch: t.clone(), to: source.full.clone() }));
    }
    if source.kind == RefKind::Local && target.sha != source.sha && is_loaded_ancestor(v, &source.sha, &target.sha) {
        choices.push((tr!("commands-fast-forward-to", branch = s, to = t), Action::FastForward { branch: s.clone(), to: target.full.clone() }));
    }
    // Merge and rebase check out the branch they act on; a remote branch can only be merged from or rebased onto.
    if target.kind == RefKind::Local {
        choices.push((tr!("commands-merge-into-2", branch = s, into = t), Action::Merge { branch: source.full.clone(), into: Some(t.clone()), changes: gitcraft_core::actions::CheckoutChanges::Ask }));
    }
    if source.kind == RefKind::Local {
        choices.push((tr!("commands-rebase-onto", branch = s, onto = t), Action::Rebase { onto: target.full.clone(), branch: Some(s.clone()), changes: gitcraft_core::actions::CheckoutChanges::Ask }));
    }
    if source.kind == RefKind::Local && !is_head(target) {
        choices.push((tr!("commands-merge-into-2", branch = t, into = s), Action::Merge { branch: target.full.clone(), into: Some(s.clone()), changes: gitcraft_core::actions::CheckoutChanges::Ask }));
    }
    if source.kind == RefKind::Local && target.kind == RefKind::Remote {
        choices.push((tr!("commands-push-2", branch = s), Action::PushBranch { branch: s.clone() }));
    }
    choices
}

/// One line under a dropped branch's action saying what it does.
fn drop_detail(v: &RepoView, action: &Action, worktree: Option<&str>) -> String {
    let (mut detail, branch, checkout) = match action {
        Action::FastForward { branch, to } => (tr!("commands-move-to-without-a-merge-commit", branch = short_ref(branch), to = short_ref(to)), Some(branch), false),
        Action::Merge { branch, into: Some(into), .. } => (tr!("commands-merge-into-git-fast-forwards-when", branch = short_ref(branch), into = short_ref(into)), Some(into), true),
        Action::Rebase { onto, branch: Some(branch), .. } => (tr!("commands-replay-s-commits-on-top-of", branch = short_ref(branch), onto = short_ref(onto)), Some(branch), true),
        Action::PushBranch { branch } => (tr!("commands-send-to-its-configured-push-destination", branch = short_ref(branch)), None, false),
        _ => (String::new(), None, false),
    };
    if let Some(branch) = branch {
        if let Some(worktree) = worktree {
            detail.push_str(&tr!("commands-runs-in", worktree = worktree));
        } else if checkout && super::repo::other_worktree(v, branch).is_none() && v.data.head_branch.as_ref() != Some(branch) {
            detail.push_str(&tr!("commands-checks-out-in-this-worktree", branch = branch));
        } else if v.data.head_branch.as_ref() == Some(branch) {
            detail.push_str(tr!("commands-updates-the-current-worktree"));
        }
    }
    detail
}

fn branch_drop_dialog(title: &str, mut actions: Vec<(String, String, Later)>) -> Dialog {
    let direction = title.to_owned();
    let draw = move |app: &mut App, ui: &mut egui::Ui| -> bool {
        ui.add(egui::Label::new(egui::RichText::new(&direction).font(crate::app::fonts::semibold(text::BODY))).truncate()).tip(&direction);
        ui.add_space(crate::app::theme::space::SM);
        let selected = actions.iter().enumerate().position(|(index, (label, detail, _))| {
            if index > 0 {
                ui.add_space(crate::app::theme::space::SM);
            }
            let display = fit_button_label(ui, label, ui.available_width());
            let pressed = widgets::button_labeled(ui, Kind::Default, None, &display, label, crate::app::theme::size::CONTROL, true)
                .tip(format!("{label}\n{detail}"))
                .clicked();
            ui.add_space(crate::app::theme::space::XS);
            ui.add(egui::Label::new(egui::RichText::new(detail).size(text::CAPTION).color(p().fg3)).wrap());
            pressed
        });
        if let Some(index) = selected {
            (actions.remove(index).2)(app);
        }
        selected.is_some()
    };
    Dialog::new(tr!("commands-branch-actions"), Body::Custom(Box::new(draw))).width(520.0)
}

/// A ref name without its `refs/…` prefix, for messages.
pub(crate) fn short_ref(name: &str) -> &str {
    name.strip_prefix("refs/heads/").or_else(|| name.strip_prefix("refs/remotes/")).or_else(|| name.strip_prefix("refs/tags/")).unwrap_or(name)
}

impl App {
    fn per_repo(&self, key: &str, path: &str) -> Vec<String> {
        self.settings.get::<std::collections::HashMap<String, Vec<String>>>(key).and_then(|m| m.get(path).cloned()).unwrap_or_default()
    }

    pub(crate) fn hidden_refs(&self, path: &str) -> Vec<String> {
        self.per_repo("hidden", path)
    }

    pub(crate) fn solo_refs(&self, path: &str) -> Vec<String> {
        self.per_repo("solo", path)
    }

    /// A branch label was dropped on another in the graph: offer what can be done with the two.
    pub(super) fn branch_pair(&mut self, tab: u64, source: &str, target: &str) {
        let pair = self.repo(tab).and_then(|r| r.view.as_ref()).and_then(|v| {
            let source = v.data.refs.iter().find(|reference| reference.full == source)?;
            let target = v.data.refs.iter().find(|reference| reference.full == target)?;
            Some((source.clone(), target.clone()))
        });
        if let Some((source, target)) = pair {
            self.ref_dropped(tab, source, target);
        } else {
            self.toast(false, tr!("commands-one-of-the-selected-refs-is"));
        }
    }

    pub(super) fn branch_dragged(&mut self, tab: u64, source: &BranchDrag, target: GitRef) {
        if source.accepts(tab, &target) {
            self.ref_dropped(tab, source.reference.clone(), target);
        }
    }

    fn ref_dropped(&mut self, tab: u64, source: GitRef, target: GitRef) {
        if source.full == target.full { return }
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        if !ref_is_current(v, &source) || !ref_is_current(v, &target) {
            return self.toast(false, tr!("commands-one-of-the-selected-branches-changed"));
        }
        let (s, t) = (source.name.clone(), target.name.clone());
        let choices = dropped_actions(v, &source, &target, v.data.head_branch.as_deref());
        let pull_request = source.kind == RefKind::Local && target.kind != RefKind::Tag;
        if choices.is_empty() && !pull_request {
            return self.toast(false, tr!("commands-check-out-or-first-to-merge", target = t, source = s));
        }
        let mut actions: Vec<(String, String, Later)> = choices.into_iter().map(|(label, action)| {
            let target = match &action {
                Action::FastForward { branch, .. } | Action::Rebase { branch: Some(branch), .. } => Some(branch),
                Action::Merge { into: Some(branch), .. } => Some(branch),
                _ => None,
            };
            let worktree = target.filter(|branch| super::repo::other_worktree(v, branch).is_some())
                .and_then(|_| self.engine.checkout_worktree(std::path::Path::new(&v.path), &action));
            let detail = drop_detail(v, &action, worktree.as_deref());
            (label, detail, Box::new(move |app: &mut App| app.act(tab, action)) as Later)
        }).collect();
        if pull_request {
            // Into the target's own branch name (a remote branch's name without its remote).
            let into = if target.kind == RefKind::Remote { split_remote(v, &t).map_or(t.clone(), |(_, b)| b) } else { t.clone() };
            let source = s.clone();
            let label = tr!("commands-start-a-pull-request-from-into", source = source, into = into);
            let detail = tr!("commands-open-the-pull-request-form-with").into();
            actions.push((label, detail, Box::new(move |app| app.start_pull_request_into(tab, &source, Some(into)))));
        }
        self.dialog = Some(branch_drop_dialog(&format!("{s} → {t}"), actions));
    }

    pub(crate) fn pinned_ref(&self, path: &str) -> Option<String> {
        self.settings.get::<std::collections::HashMap<String, String>>("pinned").and_then(|m| m.get(path).cloned())
    }

    pub(crate) fn branch_menu(&self, tab: u64, repo: &RepoView, r: &GitRef) -> Vec<Entry> {
        if r.kind == RefKind::Tag {
            return self.tag_menu(tab, repo, r);
        }
        let head = repo.data.head_branch.clone();
        let is_head = r.kind == RefKind::Local && Some(&r.name) == head.as_ref();
        let name = r.name.clone();
        let in_worktree = if r.kind == RefKind::Local && !is_head { super::repo::other_worktree(repo, &name) } else { None };
        let mut items = Vec::new();
        let full = r.full.clone();
        items.push(item(tr!("commands-branch-actions-2"), move |app| app.branch_target_picker(tab, full)));
        match r.kind {
            RefKind::Local if !is_head => {
                let label = if in_worktree.is_some() { tr!("commands-open-worktree-for", name = name) } else { tr!("commands-checkout-2", name = name) };
                items.push(item(label, act(tab, Action::Checkout { target: name.clone(), changes: gitcraft_core::actions::CheckoutChanges::Ask, branch: true })));
            }
            RefKind::Remote => items.push(item(tr!("commands-checkout-2", name = name), act(tab, Action::CheckoutRemote { remote_branch: name.clone(), stash_if_needed: false, changes: gitcraft_core::actions::CheckoutChanges::Ask }))),
            _ => {}
        }
        if let Some(head) = head.clone().filter(|_| !is_head) {
            items.push(item(tr!("commands-merge-into-2", branch = name, into = head), act(tab, Action::Merge { branch: r.full.clone(), into: None, changes: Default::default() })));
            let n2 = r.full.clone();
            items.push(item(tr!("commands-squash-merge-into", branch = name, into = head), move |app| app.act(tab, Action::MergeSquash { branch: n2, into: None, changes: Default::default() })));
            items.push(item(tr!("commands-rebase-onto", branch = head, onto = name), act(tab, Action::Rebase { onto: r.full.clone(), branch: None, changes: Default::default() })));
            let n3 = name.clone();
            let onto = r.full.clone();
            items.push(item(tr!("commands-interactive-rebase-onto", branch = head, onto = name), move |app| app.open_rebase(tab, &onto, &n3, false)));
            if r.sha != repo.data.head_sha && is_loaded_ancestor(repo, &repo.data.head_sha, &r.sha) {
                items.push(item(tr!("commands-fast-forward-to", branch = head, to = name), act(tab, Action::FastForward { branch: head.clone(), to: r.full.clone() })));
            }
        }
        items.push(Entry::Separator);
        if is_head {
            items.push(item(tr!("commands-push-3", name = name), act(tab, Action::Push { force: false, lease: None, review: None })));
        } else if r.kind == RefKind::Local && !repo.data.remotes.is_empty() {
            items.push(item(tr!("commands-push-3", name = name), act(tab, Action::PushBranch { branch: name.clone() })));
        }
        if r.kind == RefKind::Local && !r.upstream.is_empty() {
            let branch = name.clone();
            let compare = item(tr!("commands-compare-with-upstream-2", upstream = r.upstream), move |app| app.compare_branch_upstream(tab, branch));
            items.push(off(compare, !r.upstream_gone));
            let pull = item(tr!("commands-pull-fast-forward-only", name = name), act(tab, Action::PullBranch { branch: name.clone() }));
            items.push(off(pull, in_worktree.is_none()));
        }
        if r.kind == RefKind::Local {
            let n = name.clone();
            items.push(item(tr!("commands-start-a-pull-request-from", name = name), move |app| app.start_pull_request(tab, &n)));
        }
        // The branch's open pull request, from the current list the graph's pull request marks already read.
        if let Some((number, url)) = self.cached_open_prs(tab).and_then(|prs| prs.link_for_branch(repo, r)) {
            let host = url::Url::parse(&url).ok().and_then(|u| u.host_str().map(str::to_owned)).unwrap_or_else(|| tr!("commands-the-hosting-service").into());
            let open = url.clone();
            items.push(item(tr!("commands-view-pull-request-on", number = number, host = host), move |app| app.open_url(&open)));
            items.push(item(tr!("commands-copy-link-for-pull-request", number = number), move |app| app.copy(&url)));
        }
        if self.ai_on() {
            let n = name.clone();
            items.push(item(tr!("commands-explain-branch-changes-preview"), move |app| app.explain_branch(tab, &n)));
        }
        if r.kind == RefKind::Local && !is_head && !r.upstream.is_empty() && r.behind > 0 && r.ahead == 0 {
            items.push(item(tr!("commands-fast-forward-to", branch = name, to = r.upstream), act(tab, Action::FastForward { branch: name.clone(), to: r.upstream.clone() })));
        }
        if r.kind == RefKind::Local {
            let label = if r.upstream.is_empty() {
                tr!("commands-set-upstream").to_owned()
            } else if r.upstream_gone {
                tr!("commands-set-upstream-now-deleted", upstream = r.upstream)
            } else {
                tr!("commands-set-upstream-now", upstream = r.upstream)
            };
            let n = name.clone();
            items.push(item(label, move |app| app.prompt_upstream_for(tab, &n)));
        }
        let sha = r.sha.clone();
        items.push(item(tr!("commands-create-branch-here"), move |app| app.prompt_branch(tab, Some(sha), true)));
        items.push(reset_menu(tab, repo, &r.sha));
        let sha = r.sha.clone();
        items.push(item(tr!("commands-create-worktree-from", name = name), move |app| app.add_worktree(tab, Some(sha))));
        if repo.data.head_branch.is_some() && head_line(repo).contains(&r.sha) {
            let sha = r.sha.clone();
            items.push(item(tr!("commands-rename-commit"), move |app| app.reword_commit(tab, &sha)));
        }
        let sha = r.sha.clone();
        items.push(item(tr!("commands-create-tag-here"), move |app| app.prompt_tag(tab, Some(sha), false, String::new())));
        items.push(Entry::Separator);
        // A branch checked out in another worktree can't be deleted: removing that worktree is offered instead.
        if let Some(wt) = in_worktree {
            let wt = wt.path.clone();
            let n = name.clone();
            items.push(item(tr!("commands-rename", name = name), move |app| app.prompt_rename_branch(tab, &n)));
            let n = name.clone();
            items.push(danger(tr!("commands-remove-worktree-and-delete", name = name), move |app| app.remove_worktree_and_branch(tab, &wt, &n)));
        } else if r.kind == RefKind::Local {
            let n = name.clone();
            items.push(item(tr!("commands-rename", name = name), move |app| app.prompt_rename_branch(tab, &n)));
            let n = name.clone();
            items.push(off(
                danger(tr!("commands-delete", name = name), move |app| {
                    app.confirm_act(tab, &tr!("commands-delete-2", n = n), tr!("commands-the-branch-label-is-removed-you"), tr!("commands-delete-3"), Action::DeleteBranch { name: n.clone() })
                }),
                !is_head,
            ));
            // The local branch and the remote branch it tracks, in one step.
            let tracks_remote = !r.upstream_gone && repo.data.refs.iter().any(|x| x.kind == RefKind::Remote && x.name == r.upstream);
            if tracks_remote {
                let (n, up) = (name.clone(), r.upstream.clone());
                items.push(off(
                    danger(tr!("commands-delete-and", branch = name, upstream = r.upstream), move |app| {
                        app.confirm_act(
                            tab,
                            &tr!("commands-delete-and-2", branch = n, upstream = up),
                            &tr!("commands-the-local-branch-is-removed-undo", upstream = up),
                            tr!("commands-delete-both"),
                            Action::DeleteBranchAndRemote { name: n.clone(), remote_branch: up.clone() },
                        )
                    }),
                    !is_head,
                ));
            }
        } else {
            let n = name.clone();
            let expected = r.sha.clone();
            items.push(danger(tr!("commands-delete", name = name), move |app| {
                app.confirm_act(tab, &tr!("commands-delete-from-the-remote", branch = n), tr!("commands-this-removes-the-branch-on-the"), tr!("commands-delete-3"), Action::DeleteRemoteBranch { remote_branch: n.clone(), expected: expected.clone() })
            }));
        }
        items.push(Entry::Separator);
        let path = repo.path.clone();
        let hidden = self.hidden_refs(&path).contains(&r.full);
        let soloed = self.solo_refs(&path).contains(&r.full);
        let full = r.full.clone();
        items.push(off(item(if hidden { tr!("commands-show-in-the-graph") } else { tr!("commands-hide-in-the-graph") }, move |app| app.toggle_ref_list(tab, "hidden", &full)), !(is_head && !hidden)));
        let full = r.full.clone();
        items.push(item(if soloed { tr!("commands-stop-soloing-this-branch") } else { tr!("commands-solo") }, move |app| app.toggle_ref_list(tab, "solo", &full)));
        let full = r.full.clone();
        let pinned = self.pinned_ref(&path).as_deref() == Some(r.full.as_str());
        items.push(item(if pinned { tr!("commands-unpin-from-left") } else { tr!("commands-pin-to-left") }, move |app| app.toggle_pinned(tab, &full)));
        if !self.solo_refs(&path).is_empty() {
            items.push(item(tr!("commands-stop-soloing-all-branches"), move |app| app.clear_solo(tab)));
        }
        items.push(Entry::Separator);
        let n = name.clone();
        items.push(item(tr!("commands-copy-branch-name"), move |app| app.copy(&n)));
        let sha = r.sha.clone();
        items.push(item(tr!("commands-copy-commit-sha"), move |app| app.copy(&sha)));
        let on_remote = split_remote(repo, if r.kind == RefKind::Remote { &r.name } else { &r.upstream });
        if let Some((remote, branch)) = on_remote {
            items.extend(self.link_items(tab, repo, tr!("commands-copy-link-to-branch"), super::weblinks::Target::Branch(branch), Some(remote)));
        }
        items
    }

    fn tag_menu(&self, tab: u64, repo: &RepoView, r: &GitRef) -> Vec<Entry> {
        let name = r.name.clone();
        // The tag's commit itself: a branch of the same name must not be checked out instead.
        let mut items = vec![item(tr!("commands-checkout-the-commit-at", name = name), act(tab, Action::Checkout { target: r.sha.clone(), changes: gitcraft_core::actions::CheckoutChanges::Ask, branch: false }))];
        let sha = r.sha.clone();
        items.push(item(tr!("commands-create-branch-here"), move |app| app.prompt_branch(tab, Some(sha), true)));
        if let Some(head) = repo.data.head_branch.as_deref() {
            items.push(item(tr!("commands-merge-into-2", branch = name, into = head), act(tab, Action::Merge { branch: r.full.clone(), into: None, changes: Default::default() })));
            items.push(item(tr!("commands-rebase-onto", branch = head, onto = name), act(tab, Action::Rebase { onto: r.full.clone(), branch: None, changes: Default::default() })));
            items.push(reset_menu(tab, repo, &r.sha));
        }
        let full = r.full.clone();
        let solo = self.solo_refs(&repo.path).contains(&full);
        let commit = repo.data.points_to_commit(r);
        if !commit {
            items = items.into_iter().map(|entry| off(entry, false)).collect();
        }
        items.push(off(item(if solo { tr!("commands-stop-solo") } else { tr!("commands-solo") },
            move |app| app.toggle_ref_list(tab, "solo", &full)), commit || solo));
        let (path, full, tag) = (repo.path.clone(), r.full.clone(), name.clone());
        items.push(item(tr!("commands-show-annotation"), move |app| {
            app.spawn(move || {
                let text = super::left::read_tag_annotation(&path, &full);
                super::Msg::Apply(Box::new(move |app| app.show_dialog(super::dialogs::Dialog::new(&tag, super::dialogs::Body::Text(text.unwrap_or_else(|| tr!("commands-this-tag-has-no-annotation").into()))))))
            });
        }));
        items.push(Entry::Separator);
        if !repo.data.remotes.is_empty() {
            items.push(sub(tr!("commands-push-to-remote", name = name), repo.data.remotes.iter().map(|remote| item(remote.clone(), act(tab, Action::PushTag { name: name.clone(), remote: remote.clone() }))).collect()));
            items.push(sub(
                tr!("commands-delete-from-remote", name = name),
                repo.data
                    .remotes
                    .iter()
                    .map(|remote| {
                        let (n, rem) = (name.clone(), remote.clone());
                        danger(remote.clone(), move |app| {
                            app.confirm_act(tab, &tr!("commands-delete-from", tag = n, remote = rem), tr!("commands-this-deletes-the-tag-on-the"), tr!("commands-delete-remote-tag"), Action::DeleteRemoteTag { name: n.clone(), remote: rem.clone() })
                        })
                    })
                    .collect(),
            ));
            items.push(Entry::Separator);
        }
        items.push(danger(tr!("commands-delete-locally", name = name), act(tab, Action::DeleteTag { name: name.clone() })));
        if commit {
            let hidden = self.hidden_refs(&repo.path).contains(&r.full);
            let full = r.full.clone();
            items.push(item(if hidden { tr!("commands-show-in-the-graph") } else { tr!("commands-hide-in-the-graph") }, move |app| app.toggle_ref_list(tab, "hidden", &full)));
        }
        items.push(Entry::Separator);
        let n = name.clone();
        items.push(item(tr!("commands-copy-tag-name"), move |app| app.copy(&n)));
        items.extend(self.link_items(tab, repo, tr!("commands-copy-link-to-this-tag"), super::weblinks::Target::Tag(name), None));
        items
    }

    fn commit_action(&self, tab: u64, repo: &RepoView, c: &Commit, revert: bool, enabled: bool) -> Entry {
        let label = if revert { tr!("commands-revert-commit") } else { tr!("commands-cherry-pick-commit") };
        let sha = c.sha.clone();
        if c.parents.len() < 2 {
            let action = if revert { Action::Revert { sha, mainline: None } } else { Action::CherryPick { sha, mainline: None } };
            return off(item(label, act(tab, action)), enabled);
        }
        let children = c
            .parents
            .iter()
            .enumerate()
            .map(|(i, parent)| {
                let summary = repo.data.commits.iter().find(|p| &p.sha == parent).map(|p| format!(" — {}", p.summary)).unwrap_or_default();
                let short: String = parent.chars().take(6).collect();
                let (sha, parent) = (sha.clone(), parent.clone());
                item(tr!("commands-relative-to-parent", number = i + 1, sha = short, summary = summary), move |app| {
                    let action = if revert { Action::Revert { sha, mainline: Some(i + 1) } } else { Action::CherryPick { sha, mainline: Some(i + 1) } };
                    app.confirm_act(
                        tab,
                        &tr!("commands-relative-to-parent-2", action = label, number = i + 1),
                        &if revert { tr!("commands-revert-merge-against-parent", number = i + 1, parent = parent) } else { tr!("commands-cherry-pick-merge-against-parent", number = i + 1, parent = parent) },
                        if revert { tr!("commands-revert") } else { tr!("commands-cherry-pick") },
                        action,
                    );
                })
            })
            .collect();
        off(sub(label, children), enabled)
    }

    /// `selected`: the commits selected together with this one (empty unless it is part of a multi-selection).
    pub(crate) fn commit_menu(&self, tab: u64, repo: &RepoView, c: &Commit, selected: &[String]) -> Vec<Entry> {
        let head = repo.data.head_branch.clone().unwrap_or_else(|| "HEAD".into());
        let is_head = c.sha == repo.data.head_sha;
        let line = head_line(repo);
        let on_line = repo.data.head_branch.is_some() && line.contains(&c.sha);
        let refs: Vec<&GitRef> = repo.data.refs.iter().filter(|r| r.sha == c.sha && r.kind != RefKind::Tag).collect();
        let sha = c.sha.clone();
        let mut tools = Vec::new();
        match &repo.data.bisect {
            Some(b) if b.first_bad.is_none() => {
                let (a, b2, s) = (sha.clone(), sha.clone(), sha.clone());
                tools.push(sub(
                    tr!("commands-bisect"),
                    vec![
                        item(tr!("commands-mark-this-commit-good"), move |app| app.run_bisect(tab, "good", Some(a), None)),
                        item(tr!("commands-mark-this-commit-bad"), move |app| app.run_bisect(tab, "bad", Some(b2), None)),
                        item(tr!("commands-skip-this-commit"), move |app| app.run_bisect(tab, "skip", Some(s), None)),
                    ],
                ));
            }
            None => {
                let s = sha.clone();
                tools.push(item(tr!("commands-start-bisect-here-bad"), move |app| {
                    let s = s.clone();
                    app.show_dialog(super::dialogs::Dialog::prompt(tr!("commands-start-bisect"), tr!("commands-known-good-commit-branch-or-tag"), "", tr!("commands-start-bisect"), move |app, v| app.run_bisect(tab, "start", Some(s), Some(v.text("value").trim().to_owned()))));
                }));
            }
            _ => {}
        }
        let mut items = Vec::new();
        if selected.len() > 1 && selected.contains(&c.sha) {
            let shas = selected.to_vec();
            let enabled = repo.data.head_branch.is_some() && adjacent_on_line(&line, &shas);
            let cherries = shas.clone();
            items.push(off(item(tr!("commands-squash-commits", count = shas.len()), move |app| app.squash_selected(tab, shas)), enabled));
            items.push(item(tr!("commands-cherry-pick-commits", count = cherries.len()), move |app| app.open_cherry_pick(tab, &cherries)));
            items.push(Entry::Separator);
        }
        let checkout: Vec<Entry> = refs
            .iter()
            .map(|r| {
                let action = if r.kind == RefKind::Remote { Action::CheckoutRemote { remote_branch: r.name.clone(), stash_if_needed: false, changes: gitcraft_core::actions::CheckoutChanges::Ask } } else { Action::Checkout { target: r.name.clone(), changes: gitcraft_core::actions::CheckoutChanges::Ask, branch: true } };
                let label = if r.kind == RefKind::Local && super::repo::other_worktree(repo, &r.name).is_some() { tr!("commands-open-worktree-for", name = r.name) } else { r.name.clone() };
                off(item(label, act(tab, action)), !(r.kind == RefKind::Local && Some(&r.name) == repo.data.head_branch.as_ref()))
            })
            .collect();
        if !checkout.is_empty() {
            items.push(sub(tr!("commands-checkout-branch"), checkout));
        }
        items.push(item(tr!("commands-checkout-this-commit-detached-head"), act(tab, Action::Checkout { target: sha.clone(), changes: gitcraft_core::actions::CheckoutChanges::Ask, branch: false })));
        let s = sha.clone();
        let mut worktree = vec![item(tr!("commands-this-commit"), move |app| app.add_worktree(tab, Some(s)))];
        for r in &refs {
            let s = r.sha.clone();
            worktree.push(item(r.name.clone(), move |app| app.add_worktree(tab, Some(s))));
        }
        tools.push(sub(tr!("commands-create-worktree-from-2"), worktree));
        let s = sha.clone();
        items.push(item(tr!("commands-create-branch-here"), move |app| app.prompt_branch(tab, Some(s), true)));
        let s = sha.clone();
        items.push(item(tr!("commands-create-tag-here"), move |app| app.prompt_tag(tab, Some(s), false, String::new())));
        let s = sha.clone();
        items.push(item(tr!("commands-create-annotated-tag-here"), move |app| app.prompt_tag(tab, Some(s), true, String::new())));
        items.push(Entry::Separator);
        let s = sha.clone();
        items.push(item(tr!("commands-copy-commit-sha"), move |app| app.copy(&s)));
        let message = if c.body.is_empty() { c.summary.clone() } else { format!("{}\n\n{}", c.summary, c.body) };
        items.push(item(tr!("commands-copy-commit-message"), move |app| app.copy(&message)));
        items.extend(self.link_items(tab, repo, tr!("commands-copy-link-to-this-commit"), super::weblinks::Target::Commit(sha.clone()), None));
        items.push(Entry::Separator);
        items.push(self.commit_action(tab, repo, c, false, !is_head));
        items.push(reset_menu(tab, repo, &c.sha));
        let s = sha.clone();
        items.push(off(item(tr!("commands-rename-commit"), move |app| app.reword_commit(tab, &s)), on_line));
        let (s, summary) = (sha.clone(), c.summary.clone());
        items.push(off(
            item(tr!("commands-create-fixup-commit-for-this-commit"), move |app| {
                app.confirm_act(tab, tr!("commands-create-fixup-commit"), &tr!("commands-commit-the-currently-staged-changes-as", summary = summary), tr!("commands-create-fixup"), Action::CreateFixup { target: s.clone() })
            }),
            on_line && !repo.data.status.staged.is_empty(),
        ));
        items.push(self.commit_action(tab, repo, c, true, true));
        if repo.data.head_branch.is_some() && !is_head {
            items.push(item(tr!("commands-rebase-onto-this-commit", branch = head), act(tab, Action::Rebase { onto: sha.clone(), branch: None, changes: Default::default() })));
        }
        items.push(sub(tr!("commands-edit-commit-history"), self.history_items(tab, repo, c)));
        items.push(Entry::Separator);
        let (s, name) = (sha.clone(), super::patches::patch_name(&c.summary));
        let (share_sha, share_name) = (s.clone(), name.clone());
        tools.push(item(tr!("commands-create-patch-from-commit"), move |app| app.save_patch(tab, vec![s], &name)));
        tools.push(item(tr!("commands-share-a-private-patch"), move |app| app.share_private_patch(tab, vec![share_sha], &share_name)));
        if repo.data.head_branch.is_some() && !repo.data.remotes.is_empty() {
            let h = head.clone();
            items.push(item(tr!("commands-push-and-start-a-pull-request", branch = head), move |app| app.start_pull_request(tab, &h)));
        }
        if let Some(r) = refs.first().filter(|_| self.ai_on()) {
            let n = r.name.clone();
            items.push(item(tr!("commands-explain-branch-changes-preview"), move |app| app.explain_branch(tab, &n)));
        }
        let s = sha.clone();
        tools.push(item(tr!("commands-compare-commit-against-working-directory"), move |app| {
            if let Some(r) = app.repo_mut(tab) {
                r.ui.compare_with_workdir(s);
            }
        }));
        items.extend(tools);
        items.push(Entry::Separator);
        let pinned = self.pinned_ref(&repo.path);
        for r in &refs {
            let n = r.name.clone();
            items.push(item(tr!("commands-copy-branch-name-2", name = r.name), move |app| app.copy(&n)));
            let full = r.full.clone();
            let label = if pinned.as_deref() == Some(r.full.as_str()) { tr!("commands-unpin-from-left-2", name = r.name) } else { tr!("commands-pin-to-left-2", name = r.name) };
            items.push(item(label, move |app| app.toggle_pinned(tab, &full)));
            let full = r.full.clone();
            items.push(item(tr!("commands-solo-2", name = r.name), move |app| app.toggle_ref_list(tab, "solo", &full)));
        }
        items
    }

    fn history_items(&self, tab: u64, repo: &RepoView, c: &Commit) -> Vec<Entry> {
        let line = head_line(repo);
        let Some(pos) = line.iter().position(|s| *s == c.sha).filter(|_| repo.data.head_branch.is_some()) else {
            return vec![off(item(tr!("commands-select-a-commit-on-the-checked"), |_| {}), false)];
        };
        let head = repo.data.head_branch.clone().unwrap_or_default();
        let short: String = c.sha.chars().take(6).collect();
        let mut items = Vec::new();
        if pos > 0 {
            let s = c.sha.clone();
            let label = short.clone();
            items.push(item(tr!("commands-interactive-rebase-children-of", count = pos, sha = short), move |app| app.open_rebase(tab, &s, &label, false)));
        }
        let base = base_for(repo, &c.sha);
        let h = head.clone();
        items.push(item(tr!("commands-interactive-rebase-from-here", branch = head), move |app| app.open_rebase(tab, &base, &h, false)));
        // This commit and every newer one on the branch, composed again into new commits with AI.
        if let Some(parent) = c.parents.first().cloned().filter(|_| self.ai_on()) {
            let count = pos + 1;
            items.push(item(tr!("commands-recompose-commits-with-ai", count = count), move |app| app.recompose_commits(tab, parent.clone(), count)));
        }
        if pos + 1 < line.len() {
            let s = c.sha.clone();
            items.push(item(tr!("commands-squash-into-the-commit-below"), move |app| app.squash_commits(tab, vec![s])));
        }
        if line.len() > 1 || !c.parents.is_empty() {
            let s = c.sha.clone();
            items.push(danger(tr!("commands-drop-commit"), move |app| app.drop_commits(tab, vec![s])));
        }
        if pos > 0 {
            let s = c.sha.clone();
            items.push(item(tr!("commands-move-commit-up"), move |app| app.move_commit(tab, &s, true)));
        }
        if pos + 1 < line.len() {
            let s = c.sha.clone();
            items.push(item(tr!("commands-move-commit-down"), move |app| app.move_commit(tab, &s, false)));
        }
        items
    }

    pub(crate) fn stash_menu(&self, tab: u64, st: &Stash) -> Vec<Entry> {
        let (index, sha, message) = (st.index, st.sha.clone(), st.message.clone());
        let (s1, s2, s3, s4, s5) = (sha.clone(), sha.clone(), sha.clone(), sha.clone(), sha.clone());
        let m = st.display_message().to_owned();
        vec![
            item(tr!("commands-apply-stash"), act(tab, Action::StashApply { index, expected: Some(s1), without_index: false })),
            item(tr!("commands-pop-stash"), act(tab, Action::StashPop { index, expected: Some(s2), without_index: false })),
            item(tr!("commands-create-branch-from-stash-2"), move |app| app.prompt_stash_branch(tab, index, sha)),
            item(tr!("commands-edit-stash-message"), move |app| {
                app.show_dialog(super::dialogs::Dialog::prompt(tr!("commands-edit-stash-message"), tr!("commands-stash-message"), &m, tr!("commands-save"), move |app, v| {
                    app.act(tab, Action::StashRename { index, expected: Some(s3), message: v.text("value") })
                }))
            }),
            danger(tr!("commands-delete-stash"), move |app| app.confirm_act(tab, tr!("commands-delete-this-stash"), &message, tr!("commands-delete-3"), Action::StashDrop { index, expected: Some(s4) })),
            Entry::Separator,
            item(tr!("commands-copy-stash-sha"), move |app| app.copy(&s5)),
        ]
    }

    /// The menu of a file in the right panel. `commit`: the commit (or stash) the file is shown from.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn file_menu(&self, tab: u64, repo: &RepoView, file: &str, staged: bool, in_commit: bool, commit: Option<&str>, storage: Option<&str>) -> Vec<Entry> {
        let f = file.to_owned();
        let mut items = Vec::new();
        if let Some(stash) = commit.and_then(|sha| repo.data.stashes.iter().find(|s| s.sha == sha)) {
            items.push(item(tr!("commands-apply-stashed-file"), act(tab, Action::StashTakeFile { index: stash.index, expected: Some(stash.sha.clone()), path: f.clone() })));
            items.push(Entry::Separator);
        }
        // A file of a commit: put the working copy back to that version.
        if in_commit
            && let Some(sha) = commit.filter(|sha| !repo.data.stashes.iter().any(|s| s.sha == *sha) && *sha != gitcraft_core::git::WORKDIR)
        {
            let (f2, sha) = (f.clone(), sha.to_owned());
            let short: String = sha.chars().take(7).collect();
            items.push(item(tr!("commands-restore-file-from-this-commit"), move |app| {
                app.confirm_act(tab, tr!("commands-restore-this-file"), &tr!("commands-replace-in-the-working-folder-with", file = f2, sha = short), tr!("commands-restore"), Action::RestoreFiles { sha: sha.clone(), paths: vec![f2.clone()] })
            }));
            items.push(Entry::Separator);
        }
        if !in_commit {
            if staged {
                let f2 = f.clone();
                items.push(item(tr!("commands-unstage"), move |app| app.act_quiet(tab, Action::Unstage { paths: vec![f2] }, true)));
            } else {
                let f2 = f.clone();
                items.push(item(tr!("commands-stage"), move |app| app.act_quiet(tab, Action::Stage { paths: vec![f2] }, true)));
                items.push(item(tr!("commands-stash-file"), act(tab, Action::StashFiles { paths: vec![f.clone()], message: String::new() })));
                let f2 = f.clone();
                let staged_rename = repo.data.status.staged.iter().any(|entry| entry.status == 'R' && entry.path == f2);
                items.push(danger(tr!("commands-discard-changes"), move |app| {
                    let prompt = if staged_rename {
                        tr!("commands-discard-unstaged-changes-to-the-rename", file = f2)
                    } else {
                        tr!("commands-discard-all-changes-to-you-can", file = f2)
                    };
                    app.confirm_act(tab, tr!("commands-discard-changes-2"), &prompt, tr!("commands-discard"), Action::Discard { paths: vec![f2.clone()] })
                }));
            }
            items.push(Entry::Separator);
        }
        let dir = file.rfind('/').map(|i| file[..=i].to_owned()).unwrap_or_default();
        let name = file.rsplit('/').next().unwrap_or(file);
        let ext = name.rfind('.').filter(|i| *i > 0).map(|i| name[i..].to_owned());
        let tracked = staged || in_commit || repo.data.status.unstaged.iter().any(|x| x.path == file && x.status != '?');
        let ignore = |pattern: String, untrack: Vec<String>| act(tab, Action::Ignore { pattern, untrack: if tracked { untrack } else { Vec::new() } });
        let mut ign = vec![item(tr!("commands-ignore-this-file"), ignore(literal_ignore_path(file), vec![f.clone()]))];
        if !dir.is_empty() {
            ign.push(item(tr!("commands-ignore-all-files-in", folder = dir), ignore(literal_ignore_path(&dir), vec![dir.clone()])));
        }
        if let Some(ext) = &ext {
            let label = if tracked {
                tr!("commands-ignore-extension-untrack-selected", extension = ext)
            } else {
                tr!("commands-ignore-all-files-with-extension", extension = ext)
            };
            ign.push(item(label, ignore(extension_ignore_pattern(ext), vec![f.clone()])));
        }
        items.push(sub(if tracked { tr!("commands-ignore-and-stop-tracking") } else { tr!("commands-ignore") }, ign));
        if let Some(ext) = &ext {
            items.push(item(tr!("commands-track-files-with-git-lfs", extension = ext), act(tab, Action::LfsTrack { pattern: lfs_extension_pattern(ext), lockable: false })));
        }
        if !in_commit {
            let untracked = !staged && !tracked;
            let patch_file = f.clone();
            items.push(item(tr!("commands-create-patch-from-file-changes"), move |app| app.save_file_patch(tab, patch_file, staged, untracked)));
            if gitcraft_core::files::repo_file(std::path::Path::new(&repo.path), file).is_ok_and(|path| path.symlink_metadata().is_ok_and(|meta| meta.is_file())) {
                let deleted = f.clone();
                items.push(danger(tr!("commands-delete-file"), move |app| {
                    app.confirm_act(tab, tr!("commands-delete-this-file"), &tr!("commands-permanently-delete-from-the-working-directory", file = deleted), tr!("commands-delete-file-2"), Action::DeleteWorkingFile { file: deleted.clone() });
                }));
            }
            let mut lfs = vec![
                item(tr!("commands-lock-file"), act(tab, Action::LfsLock { path: f.clone() })),
                item(tr!("commands-unlock-file"), act(tab, Action::LfsUnlock { path: f.clone(), force: false })),
            ];
            if let Some(ext) = &ext {
                lfs.push(item(tr!("commands-track-this-extension-and-require-a"), act(tab, Action::LfsTrack { pattern: lfs_extension_pattern(ext), lockable: true })));
            }
            items.push(sub(tr!("commands-git-lfs"), lfs));
            let tool = self.settings.string("diffTool", "");
            items.push(item(tr!("commands-open-in-external-diff-tool"), act(tab, Action::ExternalDiff { file: f.clone(), staged, tool })));
        }
        if repo.data.status.unstaged.iter().any(|x| x.path == file && x.status == 'U') {
            let tool = self.settings.string("mergeTool", "");
            items.push(item(tr!("commands-open-in-external-merge-tool"), act(tab, Action::ExternalMerge { file: f.clone(), tool })));
        }
        items.push(Entry::Separator);
        let f2 = f.clone();
        items.push(item(tr!("commands-copy-file-path"), move |app| app.copy(&f2)));
        let rev = if in_commit { storage.or(commit).map(str::to_owned) } else if staged { Some(":".to_owned()) } else { None };
        let f2 = f.clone();
        items.push(item(tr!("commands-copy-file-contents-to-clipboard"), move |app| app.copy_file_text(tab, &f2, rev)));
        let editor = super::external_tools::editor_name(&self.settings.string("externalEditor", "vscode"));
        let f2 = f.clone();
        items.push(item(tr!("commands-open-in", editor = editor), move |app| app.open_in_editor(tab, Some(&f2))));
        let f2 = f.clone();
        items.push(item(tr!("commands-open-file-in-default-program"), move |app| app.open_default(tab, &f2)));
        let f2 = f.clone();
        items.push(item(tr!("commands-open-in-file-manager"), move |app| app.reveal_file(tab, &f2)));
        items.push(Entry::Separator);
        let f2 = f.clone();
        let start = commit.map(str::to_owned);
        items.push(item(tr!("commands-file-history-2"), move |app| app.open_history_at(tab, &f2, super::repo::HistoryMode::History, start)));
        if let Some(sep) = file.rfind('/').filter(|i| *i > 0) {
            let folder = file[..sep].to_owned();
            items.push(item(tr!("commands-containing-folder-history"), move |app| {
                app.set_history_filter(tab, Some(gitcraft_core::git::HistoryFilter { path: Some(folder), ..Default::default() }));
            }));
        }
        let f2 = f.clone();
        let start = storage.or(commit).map(str::to_owned);
        items.push(item(tr!("commands-blame"), move |app| app.open_history_at(tab, &f2, super::repo::HistoryMode::Blame, start)));
        items
    }

    /// The menu for several files picked in one of the working lists.
    pub(crate) fn files_menu(&self, tab: u64, repo: &RepoView, files: &std::collections::BTreeSet<String>, staged: bool) -> Vec<Entry> {
        let paths: Vec<String> = files.iter().cloned().collect();
        let count = paths.len();
        let mut items = Vec::new();
        if staged {
            let chosen = paths.clone();
            items.push(item(tr!("commands-unstage-files", count = count), move |app| app.act_quiet(tab, Action::Unstage { paths: chosen }, true)));
        } else {
            let chosen = paths.clone();
            items.push(item(tr!("commands-stage-files", count = count), move |app| app.act_quiet(tab, Action::Stage { paths: chosen }, true)));
            items.push(item(tr!("commands-stash-files", count = count), act(tab, Action::StashFiles { paths: paths.clone(), message: String::new() })));
            let chosen = paths.clone();
            items.push(danger(tr!("commands-discard-changes-to-files", count = count), move |app| {
                let prompt = tr!("commands-discard-all-changes-to-files", count = count);
                app.confirm_act(tab, tr!("commands-discard-changes-2"), &prompt, tr!("commands-discard"), Action::Discard { paths: chosen })
            }));
            let present: Vec<String> = repo.data.status.unstaged.iter().filter(|f| f.status != 'D' && files.contains(&f.path)).map(|f| f.path.clone()).collect();
            if !present.is_empty() {
                let count = present.len();
                items.push(danger(tr!("commands-delete-files", count = count), move |app| {
                    app.confirm_delete_files(tab, present, tr!("commands-delete-these-files"), &tr!("commands-permanently-delete-files", count = count), tr!("commands-delete-files-2"));
                }));
            }
        }
        items.push(Entry::Separator);
        let text = paths.join("\n");
        items.push(item(tr!("commands-copy-file-paths"), move |app| app.copy(&text)));
        items
    }

    /// The menu of a folder in the working changes tree: ignore everything in it.
    /// `key` identifies this opening of the menu.
    pub(crate) fn folder_menu(&self, tab: u64, repo: &RepoView, dir: &str, key: egui::Id) -> Vec<Entry> {
        let folder = format!("{}/", dir.trim_end_matches('/'));
        let status = &repo.data.status;
        let listed = status.staged.iter().chain(status.unstaged.iter().filter(|f| f.status != '?')).any(|f| f.path.starts_with(&folder));
        let tracked = if listed { Some(true) } else { self.folder_in_index(&repo.path, &folder, key) };
        let label = if tracked == Some(true) { tr!("commands-ignore-and-stop-tracking") } else { tr!("commands-ignore") };
        let ignore = item(tr!("commands-ignore-all-files-in", folder = folder), act(tab, folder_ignore(&folder)));
        // Disabled until the index has answered, so the label is right by the time it can be chosen.
        vec![Entry::Sub { label: label.into(), enabled: tracked.is_some(), children: vec![ignore] }]
    }

    /// [`folder_has_tracked_files`], read once per menu opening and off the UI thread.
    /// `None` until Git has answered.
    fn folder_in_index(&self, repo: &str, folder: &str, key: egui::Id) -> Option<bool> {
        if let Some(probe) = self.ctx.data(|d| d.get_temp::<FolderProbe>(key)) {
            return probe.get().copied();
        }
        let probe = FolderProbe::default();
        self.ctx.data_mut(|d| d.insert_temp(key, probe.clone()));
        let (ctx, repo, folder) = (self.ctx.clone(), std::path::PathBuf::from(repo), folder.to_owned());
        gitcraft_core::runtime().spawn_blocking(move || {
            let _ = probe.set(folder_has_tracked_files(&repo, &folder));
            ctx.request_repaint();
        });
        None
    }
}

/// The answer of a folder menu's index read, filled in by the thread that asks Git.
pub(crate) type FolderProbe = std::sync::Arc<std::sync::OnceLock<bool>>;

/// Whether Git's index has any file inside this folder: committed or staged, changed or not.
/// The changed-files list can't tell: an unchanged committed file never shows up in it.
/// If Git can't answer, the folder counts as tracked.
fn folder_has_tracked_files(repo: &std::path::Path, folder: &str) -> bool {
    let out = gitcraft_core::git::run(repo, &["--literal-pathspecs", "ls-files", "--cached", "-z", "--", folder]);
    !out.ok || !out.stdout.is_empty()
}

/// Ignore everything in a folder and stop tracking whatever the index has inside it when the action
/// runs, which a staging queued ahead of it can change. Nothing indexed means nothing to remove.
fn folder_ignore(folder: &str) -> Action {
    Action::Ignore { pattern: literal_ignore_path(folder), untrack: vec![folder.to_owned()] }
}

/// A .gitignore pattern that matches exactly this path (special characters escaped).
pub fn literal_ignore_path(path: &str) -> String {
    ignore_pattern("/", path)
}

// LFS converts backslashes to slashes on Windows. A one-character
// bracket expression keeps each glob metacharacter literal on every OS.
fn lfs_extension_pattern(extension: &str) -> String {
    let mut pattern = String::from("*");
    for ch in extension.chars() {
        if matches!(ch, '[' | ']' | '*' | '?') {
            pattern.extend(['[', ch, ']']);
        } else {
            pattern.push(ch);
        }
    }
    pattern
}

fn extension_ignore_pattern(extension: &str) -> String {
    ignore_pattern("*", extension)
}

fn ignore_pattern(prefix: &str, literal: &str) -> String {
    let mut out = String::from(prefix);
    for ch in literal.chars() {
        if matches!(ch, '\\' | '*' | '?' | '[' | ']' | '#' | '!' | ' ') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lfs_extension_shortcuts_only_match_the_literal_extension() {
        assert_eq!(lfs_extension_pattern(".a?*"), "*.a[?][*]");
        let folder = tempfile::tempdir().unwrap();
        let d = folder.path();
        let git = |args: &[&str]| gitcraft_core::git::run(d, args);
        assert!(git(&["init", "-q"]).ok);
        if !git(&["lfs", "version"]).ok { return; }
        for lockable in [false, true] {
            let result = gitcraft_core::actions::Engine::default().perform(&d.to_string_lossy(),
                Action::LfsTrack { pattern: lfs_extension_pattern(".[ab]"), lockable });
            assert!(result.ok, "{}", result.message);
            let attrs = git(&["check-attr", "filter", "lockable", "--", "x.[ab]", "x.a", "x.b"]);
            assert!(attrs.stdout.contains("x.[ab]: filter: lfs"), "{}", attrs.stdout);
            assert_eq!(attrs.stdout.contains("x.[ab]: lockable: set"), lockable);
            assert!(attrs.stdout.contains("x.a: filter: unspecified"));
            assert!(attrs.stdout.contains("x.b: filter: unspecified"));
            std::fs::remove_file(d.join(".gitattributes")).unwrap();
        }
    }

    #[test]
    fn ignore_patterns_are_literal() {
        assert_eq!(literal_ignore_path("src/a*.rs"), "/src/a\\*.rs");
        assert_eq!(literal_ignore_path("#my notes"), "/\\#my\\ notes");
    }

    #[test]
    fn extension_ignore_preserves_exceptions_and_literal_spaces() {
        assert_eq!(extension_ignore_pattern(".a[1]?*"), "*.a\\[1\\]\\?\\*");
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path();
        let git = |args: &[&str]| gitcraft_core::git::run(dir, args);
        assert!(git(&["init", "-q"]).ok);
        std::fs::write(dir.join(".gitignore"), "*.txt\n!keep.txt\n").unwrap();
        let pattern = extension_ignore_pattern(".txt ");
        assert_eq!(pattern, "*.txt\\ ");
        gitcraft_core::manage::ignore(dir, &pattern).unwrap();
        assert!(git(&["check-ignore", "--no-index", "--", "other.txt "]).ok);
        assert!(!git(&["check-ignore", "--no-index", "--", "keep.txt"]).ok);
    }

    #[test]
    fn ignoring_a_folder_removes_what_is_staged_by_the_time_it_runs() {
        let d = std::env::temp_dir().join(format!("gitcraft-test-folder-ignore-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("my dir")).unwrap();
        std::fs::create_dir_all(d.join("obj")).unwrap();
        assert!(gitcraft_core::git::run(&d, &["init", "-q"]).ok);
        std::fs::write(d.join("my dir/out.o"), "build\n").unwrap();
        std::fs::write(d.join("obj/out.o"), "build\n").unwrap();
        let engine = gitcraft_core::actions::Engine::default();
        let run = |folder: &str| engine.perform(&d.to_string_lossy(), folder_ignore(folder));

        // Nothing in the index: the rule is written and there is nothing to remove.
        let result = run("obj/");
        assert!(result.ok, "{}", result.message);
        // Untracked when the menu was built, staged before the action ran.
        assert!(!folder_has_tracked_files(&d, "my dir/"));
        assert!(gitcraft_core::git::run(&d, &["add", "-A"]).ok);
        let result = run("my dir/");
        assert!(result.ok, "{}", result.message);
        assert!(!folder_has_tracked_files(&d, "my dir/"));
        assert!(d.join("my dir/out.o").exists());
        let rules = std::fs::read_to_string(d.join(".gitignore")).unwrap();
        assert_eq!(rules.lines().filter(|line| !line.is_empty()).collect::<Vec<_>>(), ["/obj/", "/my\\ dir/"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_folder_menu_waits_for_the_index_without_blocking() {
        let d = std::env::temp_dir().join(format!("gitcraft-test-folder-menu-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("obj")).unwrap();
        assert!(gitcraft_core::git::run(&d, &["init", "-q"]).ok);
        std::fs::write(d.join("obj/out.o"), "build\n").unwrap();
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        let mut view = RepoView {
            path: d.to_string_lossy().into_owned(), name: "repo".into(),
            data: Default::default(), graph: Default::default(), history_cursor: None, undo: Default::default(),
        };
        let menu = |view: &RepoView, key: &str| match app.folder_menu(1, view, "obj", egui::Id::unique(key)).pop() {
            Some(Entry::Sub { label, enabled, .. }) => (label, enabled),
            _ => panic!("the folder menu is one submenu"),
        };

        assert!(!menu(&view, "first").1, "nothing to choose before Git has answered");
        let started = std::time::Instant::now();
        while !menu(&view, "first").1 {
            assert!(started.elapsed() < std::time::Duration::from_secs(30), "Git never answered");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(menu(&view, "first").0, "Ignore");
        // A file the lists already show as staged settles it without asking Git.
        view.data.status.staged.push(gitcraft_core::git::FileChange { path: "obj/out.o".into(), original_path: None, status: 'A' });
        assert_eq!(menu(&view, "second"), ("Ignore and stop tracking".to_string(), true));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_folder_counts_as_tracked_when_the_index_has_an_unchanged_file_inside() {
        let d = std::env::temp_dir().join(format!("gitcraft-test-folder-tracked-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("app/bin")).unwrap();
        std::fs::create_dir_all(d.join("app/obj")).unwrap();
        let g = |args: &[&str]| {
            let o = gitcraft_core::git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        g(&["init", "-q"]);
        g(&["config", "user.name", "Test"]);
        g(&["config", "user.email", "t@example.com"]);
        std::fs::write(d.join("app/bin/keep.txt"), "keep\n").unwrap();
        std::fs::write(d.join("app/binary.txt"), "sibling\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "tracked"]);
        // Committed and unchanged: absent from the changed-files list, present in the index.
        std::fs::write(d.join("app/bin/new.txt"), "new\n").unwrap();
        std::fs::write(d.join("app/obj/out.o"), "build\n").unwrap();
        assert!(folder_has_tracked_files(&d, "app/bin/"));
        assert!(!folder_has_tracked_files(&d, "app/obj/"), "only untracked build output inside");
        assert!(!folder_has_tracked_files(&d, "app/bi/"), "a sibling with the same prefix doesn't count");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn ancestry_falls_back_to_git_when_history_is_not_loaded() {
        let d = std::env::temp_dir().join(format!("gitcraft-test-ancestry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let g = |args: &[&str]| {
            let o = gitcraft_core::git::run(&d, args);
            assert!(o.ok, "{args:?}: {}", o.message());
        };
        g(&["init", "-q", "-b", "master"]);
        g(&["config", "user.name", "Test"]);
        g(&["config", "user.email", "t@example.com"]);
        std::fs::write(d.join("a.txt"), "a\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "a"]);
        let parent = gitcraft_core::git::run(&d, &["rev-parse", "HEAD"]).stdout.trim().to_string();
        std::fs::write(d.join("b.txt"), "b\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "b"]);
        let tip = gitcraft_core::git::run(&d, &["rev-parse", "HEAD"]).stdout.trim().to_string();
        let v = RepoView { path: d.to_string_lossy().to_string(), name: String::new(), data: gitcraft_core::git::RepoData::default(), graph: Default::default(), history_cursor: None, undo: Default::default() };
        assert!(is_loaded_ancestor(&v, &parent, &tip));
        assert!(!is_loaded_ancestor(&v, &tip, &parent));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn headless_branch_drop_buttons_fit_and_scroll_in_a_compact_dialog() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let long_ref = format!("feature/{}", "long-".repeat(30));
        let labels = [
            "Fast-forward main to feature".to_owned(),
            "Merge feature into main".to_owned(),
            "Merge main into feature".to_owned(),
            "Rebase feature onto main".to_owned(),
            format!("Start a pull request from {long_ref} into main"),
        ];
        let actions = labels.iter().map(|label| {
            let run: Later = Box::new(|app| app.dialog = Some(Dialog::info("Action selected", "Fixture")));
            (label.clone(), "Description of the action.".into(), run)
        }).collect();
        app.dialog = Some(branch_drop_dialog(&format!("{long_ref} → main"), actions));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(330.0, 265.0));
        let render = |app: &mut App, events| {
            let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |_| app.draw_dialog(&ctx));
            output.textures_delta.clear();
            output.shapes
        };
        let visible = |shapes: &[egui::epaint::ClippedShape], prefix: &str| shapes.iter().find_map(|shape| {
            if let egui::Shape::Text(text) = &shape.shape
                && text.galley.text().starts_with(prefix)
                && shape.clip_rect.contains_rect(text.visual_bounding_rect())
                && screen.contains_rect(text.visual_bounding_rect())
            {
                return Some(text.visual_bounding_rect().center());
            }
            None
        });

        render(&mut app, vec![]);
        let first = render(&mut app, vec![]);
        let action = visible(&first, "Fast-forward main").expect("first action fits");
        let cancel = visible(&first, "Cancel").expect("Cancel stays visible");
        assert!(visible(&first, "Start a pull request").is_none());

        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -800.0),
            phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        };
        render(&mut app, vec![egui::Event::PointerMoved(action), wheel]);
        for _ in 0..12 {
            render(&mut app, vec![]);
        }
        let last = render(&mut app, vec![]);
        let action = visible(&last, "Start a pull request").expect("last action fits after scrolling");
        assert_eq!(visible(&last, "Cancel"), Some(cancel));

        let click = |pressed| egui::Event::PointerButton {
            pos: action, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
        };
        render(&mut app, vec![egui::Event::PointerMoved(action), click(true)]);
        render(&mut app, vec![click(false)]);
        assert_eq!(app.dialog.as_ref().unwrap().title, "Action selected");
    }

    #[test]
    fn noncommit_tags_disable_history_actions_but_keep_management() {
        use gitcraft_core::git::{RepoData, TagDetails, TagTarget};
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let tag = GitRef { name: "document".into(), full: "refs/tags/document".into(), sha: "abc1234".into(),
            kind: RefKind::Tag, upstream: String::new(), upstream_gone: false, ahead: 0, behind: 0 };
        let mut data = RepoData { head_branch: Some("main".into()), ..Default::default() };
        data.tags.insert(tag.full.clone(), TagDetails { object_id: tag.sha.clone(), target: TagTarget::Blob });
        let view = RepoView { path: "repo".into(), name: String::new(), data, graph: Default::default(),
            history_cursor: None, undo: Default::default() };
        let menu = app.tag_menu(1, &view, &tag);
        let enabled = |matches: fn(&str) -> bool| menu.iter().find_map(|entry| match entry {
            Entry::Item { label, enabled, .. } if matches(label) => Some(*enabled),
            _ => None,
        });
        assert_eq!(enabled(|s| gitcraft_l10n::mentions!(s, "commands-checkout-the-commit-at", name)), Some(false));
        assert_eq!(enabled(|s| gitcraft_l10n::is_message!(s, "commands-solo")), Some(false));
        assert_eq!(enabled(|s| gitcraft_l10n::is_message!(s, "commands-show-annotation")), Some(true));
        assert_eq!(enabled(|s| gitcraft_l10n::mentions!(s, "commands-delete-locally", name)), Some(true));
    }

    #[test]
    fn merge_descriptions_do_not_promise_a_merge_commit() {
        let action = Action::Merge { branch: "refs/heads/ff".into(), into: Some("dev".into()), changes: gitcraft_core::actions::CheckoutChanges::Ask };
        let view = RepoView {
            path: "/repo/main".into(), name: "main".into(),
            data: gitcraft_core::git::RepoData {
                worktrees: vec![gitcraft_core::git::Worktree {
                    path: "/repo/linked".into(), head: String::new(), branch: "dev".into(), detached: false, locked: false, prunable: false,
                }],
                ..Default::default()
            },
            graph: Default::default(), history_cursor: None, undo: Default::default(),
        };
        assert_eq!(drop_detail(&view, &action, Some("/repo/linked")), "Merge ff into dev. Git fast-forwards when possible. Runs in /repo/linked.");
    }

    #[test]
    fn a_branch_behind_the_one_it_is_dropped_on_can_fast_forward_to_it() {
        let commit = |sha: &str, parents: &[&str]| Commit {
            sha: sha.into(),
            parents: parents.iter().map(|parent| (*parent).into()).collect(),
            author: String::new(),
            email: String::new(),
            time: 0,
            summary: String::new(),
            body: String::new(),
        };
        let branch = |name: &str, sha: &str| GitRef {
            name: name.into(),
            full: format!("refs/heads/{name}"),
            sha: sha.into(),
            kind: RefKind::Local,
            upstream: String::new(),
            upstream_gone: false,
            ahead: 0,
            behind: 0,
        };
        let refs = vec![branch("ff", "a"), branch("dev", "c")];
        let v = RepoView {
            path: String::new(),
            name: String::new(),
            data: gitcraft_core::git::RepoData { commits: vec![commit("a", &[]), commit("b", &["a"]), commit("c", &["b"])], refs: refs.clone(), head_branch: Some("ff".into()), ..Default::default() },
            graph: Default::default(),
            history_cursor: None,
            undo: Default::default(),
        };
        let choices = dropped_actions(&v, &refs[0], &refs[1], Some("ff"));
        let labels: Vec<&str> = choices.iter().map(|(label, _)| label.as_str()).collect();
        assert!(labels.contains(&"Fast-forward ff to dev"), "{labels:?}");
        assert!(!labels.contains(&"Fast-forward dev to ff"), "{labels:?}");
        let other_head = dropped_actions(&v, &refs[0], &refs[1], Some("scratch"));
        assert!(other_head.iter().any(|(label, _)| label == "Merge dev into ff"));
        assert!(choices.iter().any(|(_, action)| matches!(action, Action::FastForward { branch, to } if branch == "ff" && to == "refs/heads/dev")));
        assert!(choices.iter().any(|(_, action)| matches!(action, Action::Merge { branch, into: Some(into), .. } if branch == "refs/heads/ff" && into == "dev")));
        assert!(choices.iter().any(|(_, action)| matches!(action, Action::Rebase { onto, branch: Some(branch), .. } if branch == "ff" && onto == "refs/heads/dev")));
        assert!(ref_is_current(&v, &refs[0]));
        assert!(!ref_is_current(&v, &branch("ff", "elsewhere")));
        assert!(!ref_is_current(&v, &branch("other", "a")));
    }

    #[test]
    fn branch_drag_stays_in_its_source_tab_when_clones_have_identical_refs() {
        let branch = |name: &str| GitRef {
            name: name.into(), full: format!("refs/heads/{name}"), sha: "same-commit".into(),
            kind: RefKind::Local, upstream: String::new(), upstream_gone: false, ahead: 0, behind: 0,
        };
        let source = branch("topic");
        let target = branch("main");
        let view = RepoView {
            path: "/clone-one".into(), name: "clone-one".into(),
            data: gitcraft_core::git::RepoData {
                refs: vec![source.clone(), target.clone()], head_branch: Some("main".into()), ..Default::default()
            },
            graph: Default::default(), history_cursor: None, undo: Default::default(),
        };
        let mut another_clone = view.clone();
        another_clone.path = "/clone-two".into();
        assert!(ref_is_current(&another_clone, &source));

        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        for (tab, view) in [(12, view), (13, another_clone)] {
            app.ensure_repo(tab, &view.path);
            app.repo_mut(tab).unwrap().view = Some(view);
        }
        let drag = BranchDrag::new(12, &source);
        app.branch_dragged(13, &drag, target.clone());
        assert!(app.dialog.is_none());
        app.branch_dragged(12, &drag, target);
        assert_eq!(app.dialog.as_ref().map(|dialog| dialog.title.as_str()), Some("Branch Actions"));
    }

    #[test]
    fn a_row_actions_button_opens_the_row_menu() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 200.0));
        let later = std::cell::RefCell::new(Vec::new());
        let row_rect = std::cell::Cell::new(egui::Rect::NOTHING);
        let clicked = std::cell::Cell::new(false);
        let dragged = std::cell::Cell::new(false);
        let ran = std::rc::Rc::new(std::cell::Cell::new(false));
        let render = |events: Vec<egui::Event>| {
            let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                ui.set_width(300.0);
                let (rect, row) = ui.allocate_exact_size(egui::vec2(300.0, 24.0), egui::Sense::click_and_drag());
                row_rect.set(rect);
                let action = ran.clone();
                attach_row(ui, &row, false, &mut later.borrow_mut(), || vec![item("Do it", move |_| action.set(true))]);
                clicked.set(clicked.get() || row.clicked());
                dragged.set(dragged.get() || row.drag_started());
            });
            output.textures_delta.clear();
            output.shapes
        };
        let menu_item = |shapes: &[egui::epaint::ClippedShape]| shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "Do it" => Some(text.visual_bounding_rect().center()),
            _ => None,
        });
        let press = |pos, button, pressed| egui::Event::PointerButton { pos, button, pressed, modifiers: egui::Modifiers::NONE };
        let click = |pos| vec![press(pos, egui::PointerButton::Primary, true), press(pos, egui::PointerButton::Primary, false)];
        let right_click = |pos| vec![press(pos, egui::PointerButton::Secondary, true), press(pos, egui::PointerButton::Secondary, false)];
        let button = || egui::pos2(row_rect.get().right() - 16.0, row_rect.get().center().y);

        render(vec![]);
        let closed = render(vec![egui::Event::PointerMoved(button())]);
        assert!(menu_item(&closed).is_none());

        render(click(button()));
        let entry = menu_item(&render(vec![])).expect("the button opens the row menu");
        assert!(!clicked.get(), "the button does not also click the row");
        render(click(entry));
        let action = later.borrow_mut().pop().expect("choosing an item queues its action");
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        action(&mut App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory()));
        assert!(ran.get(), "choosing an item from the button's menu runs it");

        let middle = row_rect.get().left_center() + egui::vec2(60.0, 0.0);
        render(right_click(middle));
        assert!(menu_item(&render(vec![])).is_some(), "a right-click on the row still opens its menu");

        // Branch rows drag with a press that lands on the button: the button clicks, it does not drag.
        render(vec![press(button(), egui::PointerButton::Primary, true)]);
        render(vec![egui::Event::PointerMoved(button() + egui::vec2(12.0, 4.0))]);
        assert!(dragged.get(), "a drag can start over the actions button");
    }
}
