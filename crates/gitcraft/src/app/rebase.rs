//! Planning history edits: interactive rebase and cherry pick, and the one-click versions the
//! right-click menus offer (reword, drop, squash, move).

use super::widgets::Tip;
use super::App;
use super::dialogs::{Body, Dialog, Field, FieldKind};
use super::widgets::Kind;
use gitcraft_core::actions::Action;
use gitcraft_core::git::Commit;
use gitcraft_core::rewrite::{PlanState, Step, TodoItem};
use gitcraft_core::session::RepoView;
use crate::app::theme::text;

#[derive(Clone, Debug, PartialEq)]
pub struct RebaseItem {
    pub action: Step,
    pub command: String,
    pub sha: String,
    pub author: String,
    pub email: String,
    pub summary: String,
    /// The full message (summary and body); edited for reword.
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanMode {
    Rebase,
    Cherry,
}

#[derive(Clone, Debug)]
pub struct RebasePlan {
    pub expected: Option<PlanState>,
    pub mode: PlanMode,
    /// The commit (or `--root`) the rebase replays onto; unused for cherry pick.
    pub base: String,
    pub onto: String,
    /// Newest first, as shown.
    pub items: Vec<RebaseItem>,
    pub original: Vec<RebaseItem>,
    /// The row with keyboard focus.
    pub focus: usize,
    pub editing: Option<usize>,
    pub skip_hooks: bool,
}

pub fn to_item(c: &Commit) -> RebaseItem {
    RebaseItem {
        action: Step::Pick,
        command: String::new(),
        sha: c.sha.clone(),
        author: c.author.clone(),
        email: c.email.clone(),
        summary: c.summary.clone(),
        message: if c.body.is_empty() { c.summary.clone() } else { format!("{}\n\n{}", c.summary, c.body) },
    }
}

/// Commits on the checked-out branch's first-parent line, newest first, up to the first merge.
pub fn head_line(repo: &RepoView) -> Vec<String> {
    let by: std::collections::HashMap<&str, &Commit> = repo.data.commits.iter().map(|c| (c.sha.as_str(), c)).collect();
    let mut out = Vec::new();
    let mut c = by.get(repo.data.head_sha.as_str()).copied();
    while let Some(commit) = c {
        out.push(commit.sha.clone());
        if commit.parents.len() != 1 {
            break;
        }
        c = by.get(commit.parents[0].as_str()).copied();
    }
    out
}

/// What a rebase that rewrites `sha` and everything after it replays onto.
/// True when there are at least two `shas`, all on the checked-out branch's first-parent `line`, with no other commit between them.
pub fn adjacent_on_line(line: &[String], shas: &[String]) -> bool {
    let mut at: Vec<usize> = shas.iter().filter_map(|s| line.iter().position(|l| l == s)).collect();
    at.sort_unstable();
    at.dedup();
    shas.len() > 1 && at.len() == shas.len() && at.windows(2).all(|w| w[1] == w[0] + 1)
}

pub fn base_for(repo: &RepoView, sha: &str) -> String {
    repo.data.commits.iter().find(|c| c.sha == sha).and_then(|c| c.parents.first().cloned()).unwrap_or_else(|| "--root".into())
}

/// The shown plan (newest first) in Git's order (oldest first).
pub fn todo(items: &[RebaseItem]) -> Vec<TodoItem> {
    items
        .iter()
        .rev()
        .flat_map(|item| {
            let mut out = vec![TodoItem { action: item.action.clone(), sha: item.sha.clone(), message: (item.action == Step::Reword).then(|| item.message.clone()) }];
            if item.action != Step::Drop && !item.command.trim().is_empty() {
                out.push(TodoItem { action: Step::Exec, sha: item.sha.clone(), message: Some(item.command.trim().to_owned()) });
            }
            out
        })
        .collect()
}

/// Move `fixup!` and `squash!` commits under the commit they name.
pub fn autosquash(items: &[RebaseItem]) -> Vec<RebaseItem> {
    let mut ordered: Vec<RebaseItem> = Vec::new();
    let mut targets: std::collections::HashMap<String, String> = Default::default();
    for item in items.iter().rev() {
        // A commit marked Drop stays where it is, whatever its subject says.
        if item.action == Step::Drop {
            ordered.push(item.clone());
            continue;
        }
        let marker = ["fixup! ", "squash! "].iter().find_map(|p| item.summary.strip_prefix(p).map(|rest| (*p, rest)));
        let Some((kind, mut subject)) = marker else {
            ordered.push(item.clone());
            continue;
        };
        while let Some(rest) = subject.strip_prefix("fixup! ").or_else(|| subject.strip_prefix("squash! ")) {
            subject = rest;
        }
        let hexish = (4..=64).contains(&subject.len()) && subject.bytes().all(|b| b.is_ascii_hexdigit());
        let eligible: Vec<usize> = ordered.iter().enumerate().filter(|(_, c)| c.action != Step::Drop && !targets.contains_key(&c.sha)).map(|(i, _)| i).collect();
        let target = eligible
            .iter()
            .copied()
            .find(|i| ordered[*i].summary == subject || (hexish && ordered[*i].sha.starts_with(&subject.to_lowercase())))
            .or_else(|| eligible.iter().copied().find(|i| ordered[*i].summary.starts_with(subject)));
        let Some(t) = target else {
            ordered.push(item.clone());
            continue;
        };
        let target_sha = ordered[t].sha.clone();
        let mut position = t + 1;
        while position < ordered.len() && targets.get(&ordered[position].sha) == Some(&target_sha) {
            position += 1;
        }
        targets.insert(item.sha.clone(), target_sha);
        let mut moved = item.clone();
        moved.action = if kind == "fixup! " { Step::Fixup } else { Step::Squash };
        ordered.insert(position, moved);
    }
    ordered.reverse();
    ordered
}

/// A quick edit: what to do with the plan's items (None = nothing).
type Edit = Box<dyn FnOnce(Vec<RebaseItem>) -> Option<Vec<RebaseItem>> + Send>;

impl App {
    /// Open the Interactive Rebase panel for the commits after `base` (newest first).
    pub(crate) fn open_rebase(&mut self, tab: u64, base: &str, onto: &str, autosquash_items: bool) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let (base, onto) = (base.to_owned(), onto.to_owned());
        self.spawn(move || {
            let result = gitcraft_core::session::rebase_plan(&path, &base).map(|(expected, commits)| {
                let original: Vec<RebaseItem> = commits.iter().map(to_item).rev().collect();
                let items = if autosquash_items { autosquash(&original) } else { original.clone() };
                RebasePlan { expected: Some(expected), mode: PlanMode::Rebase, base, onto, items, original, focus: 0, editing: None, skip_hooks: false }
            });
            super::Msg::Plan { tab, result }
        });
    }

    pub(crate) fn plan_ready(&mut self, tab: u64, result: Result<RebasePlan, String>) {
        match result {
            Ok(plan) if plan.items.is_empty() => self.toast(false, tr!("repo-there-are-no-commits-to-rebase")),
            Ok(plan) => {
                if let Some(r) = self.repo_mut(tab) {
                    r.ui.rebase = Some(plan);
                    r.ui.diff = None;
                    r.ui.history = None;
                    r.ui.conflict = None;
                }
            }
            Err(e) => self.toast(false, e),
        }
    }

    /// The Interactive Cherry Pick panel for the picked commits.
    pub(crate) fn open_cherry_pick(&mut self, tab: u64, shas: &[String]) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let (merges, regular): (Vec<_>, Vec<_>) = v.data.commits.iter()
            .filter(|commit| shas.contains(&commit.sha))
            .partition(|commit| commit.parents.len() > 1);
        if regular.len() + merges.len() != shas.len() {
            self.toast(false, tr!("repo-some-selected-commits-are-no-longer"));
            return;
        }
        let head = &v.data.head_sha;
        let onto = v.data.head_branch.clone().unwrap_or_else(|| head.chars().take(7).collect());
        let expected = PlanState {
            head: head.clone(),
            branch: v.data.head_branch.as_ref().map(|name| format!("refs/heads/{name}")).unwrap_or_default(),
            base: head.clone(),
        };
        let items: Vec<RebaseItem> = regular.into_iter().map(to_item).collect();
        let count = items.len();
        if count == 0 {
            self.show_dialog(Dialog::info(tr!("repo-no-commits-to-review"), tr!("repo-cherry-pick-a-merge-commit-individually")));
            return;
        }
        let plan = RebasePlan { expected: Some(expected), mode: PlanMode::Cherry, base: String::new(), onto, original: items.clone(), items, focus: 0, editing: None, skip_hooks: false };
        if merges.is_empty() {
            self.plan_ready(tab, Ok(plan));
        } else {
            let names = merges.iter().take(4).map(|commit| format!("{}  {}", &commit.sha[..7], commit.summary)).collect::<Vec<_>>().join("\n");
            let mut prompt = tr!("repo-merge-commits-excluded", names = names);
            if merges.len() > 4 {
                prompt = format!("{prompt}\n{}", tr!("repo-and-more", count = merges.len() - 4));
            }
            let label = tr!("repo-review-commits", count = count);
            self.show_dialog(Dialog::confirm_with(tr!("repo-review-selected-commits"), &prompt, &label, false, move |app, _| app.plan_ready(tab, Ok(plan))));
        }
    }

    pub(crate) fn run_plan(&mut self, tab: u64) {
        if self.update.installing() {
            return self.toast(false, tr!("app-wait-for-the-update-to-finish"));
        }
        let Some(r) = self.repo_mut(tab) else { return };
        let Some(plan) = r.ui.rebase.take() else { return };
        r.ui.multi.clear();
        let items = todo(&plan.items);
        let action = match plan.mode {
            PlanMode::Rebase => match plan.expected {
                Some(expected) => Action::InteractiveRebase { base: plan.base, items, expected, skip_hooks: plan.skip_hooks },
                None => return,
            },
            PlanMode::Cherry => Action::InteractiveCherryPick { items, skip_hooks: plan.skip_hooks, expected: plan.expected },
        };
        self.act(tab, action);
    }

    /// A one-click edit: read the plan, change it, and run the rebase straight away.
    fn quick(&mut self, tab: u64, base: String, edit: Edit) {
        let Some(view) = self.repo(tab).and_then(|repo| repo.view.as_ref()) else { return };
        self.quick_reviewed(tab, base, edit, view.data.head_sha.clone(), view.data.head_branch.clone());
    }

    fn quick_reviewed(&mut self, tab: u64, base: String, edit: Edit, head: String, branch: Option<String>) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        self.spawn(move || {
            let result = gitcraft_core::session::rebase_plan(&path, &base).and_then(|(expected, commits)| {
                if expected.head != head || expected.branch != branch.map(|name| format!("refs/heads/{name}")).unwrap_or_default() {
                    return Err(tr!("core-git-the-branch-tip-or-base-changed").to_string());
                }
                let items: Vec<RebaseItem> = commits.iter().map(to_item).rev().collect();
                Ok(edit(items).map(|items| Action::InteractiveRebase { base: base.clone(), items: todo(&items), expected, skip_hooks: false }))
            });
            super::Msg::QuickEdit { tab, result }
        });
    }

    pub(crate) fn quick_ready(&mut self, tab: u64, result: Result<Option<Action>, String>) {
        match result {
            Ok(Some(action)) => self.act(tab, action),
            Ok(None) => {}
            Err(e) => self.toast(false, e),
        }
    }

    fn oldest(repo: &RepoView, shas: &[String]) -> Option<String> {
        let line = head_line(repo);
        shas.iter().max_by_key(|s| line.iter().position(|l| l == *s).unwrap_or(0)).cloned()
    }

    pub(crate) fn reword_commit(&mut self, tab: u64, sha: &str) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let Some(c) = v.data.commits.iter().find(|c| c.sha == sha) else { return };
        let line = head_line(v);
        let n = line.iter().position(|l| l == sha).map_or(1, |p| p + 1);
        let message = if c.body.is_empty() { c.summary.clone() } else { format!("{}\n\n{}", c.summary, c.body) };
        let base = base_for(v, sha);
        let head = v.data.head_sha.clone();
        let branch = v.data.head_branch.clone();
        let help = tr!("repo-renaming-changes-commit-ids", newer = n - 1);
        let sha = sha.to_owned();
        let d = Dialog::new(tr!("repo-rename-commit"), Body::Form { intro: String::new(), fields: vec![Field::new("value", tr!("repo-commit-message-first-line-is-the"), FieldKind::Multiline(8)).help(&help)], grid: false })
            .width(560.0)
            .text_value("value", &message)
            .checked(|v| v.text("value").trim().is_empty().then(String::new))
            .choice(tr!("repo-rename-commit"), Kind::Primary, move |app, values| {
                let msg = values.text("value");
                app.quick_reviewed(tab, base, Box::new(move |mut items| {
                    let item = items.iter_mut().find(|i| i.sha == sha)?;
                    item.action = Step::Reword;
                    item.message = msg;
                    Some(items)
                }), head, branch);
            });
        self.dialog = Some(d);
    }

    pub(crate) fn drop_commits(&mut self, tab: u64, shas: Vec<String>) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let Some(old) = Self::oldest(v, &shas) else { return };
        let base = base_for(v, &old);
        let n = shas.len();
        let title = tr!("panels-drop-commits", count = n);
        let text = tr!("repo-drop-commits-confirm", count = n);
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        // The plan is read before asking, and what is confirmed is that plan: if the branch or HEAD moved after
        // the question, the rebase refuses (its expected state no longer matches) instead of dropping other commits.
        self.spawn(move || {
            let plan = gitcraft_core::session::rebase_plan(&path, &base);
            super::Msg::Apply(Box::new(move |app: &mut App| match plan {
                Ok((expected, commits)) => {
                    let items: Vec<RebaseItem> = commits.iter().map(to_item).rev().collect();
                    app.dialog = Some(Dialog::confirm_with(&title, &text, &title, true, move |app, _| {
                        let items: Vec<RebaseItem> = items.into_iter().map(|mut i| {
                            if shas.contains(&i.sha) {
                                i.action = Step::Drop;
                            }
                            i
                        }).collect();
                        app.act(tab, Action::InteractiveRebase { base, items: todo(&items), expected, skip_hooks: false });
                    }));
                }
                Err(e) => app.toast(false, e),
            }))
        });
    }

    /// Squash the selected commits into the oldest of them, keeping its place in the branch.
    pub(crate) fn squash_selected(&mut self, tab: u64, shas: Vec<String>) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        if !adjacent_on_line(&head_line(v), &shas) {
            return self.toast(false, tr!("repo-pick-commits-next-to-each-other"));
        }
        let Some(old) = Self::oldest(v, &shas) else { return };
        let base = base_for(v, &old);
        self.quick(tab, base, Box::new(move |items| {
            // Every selected commit must be in the plan, or the branch moved since the selection.
            if shas.iter().any(|s| !items.iter().any(|i| i.sha == *s)) {
                return None;
            }
            Some(items.into_iter().map(|mut i| {
                if i.sha != old && shas.contains(&i.sha) {
                    i.action = Step::Squash;
                }
                i
            }).collect())
        }));
    }

    /// Squash the picked commits into the commit just below the oldest of them.
    pub(crate) fn squash_commits(&mut self, tab: u64, shas: Vec<String>) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let line = head_line(v);
        let Some(old) = Self::oldest(v, &shas) else { return };
        // Squashing commits apart from each other would reorder the ones between them.
        let mut at: Vec<usize> = shas.iter().filter_map(|s| line.iter().position(|l| l == s)).collect();
        at.sort_unstable();
        if at.len() != shas.len() || at.windows(2).any(|w| w[1] != w[0] + 1) {
            return self.toast(false, tr!("repo-pick-commits-next-to-each-other-2"));
        }
        let Some(target) = line.iter().position(|l| *l == old).and_then(|p| line.get(p + 1)).cloned() else {
            return self.toast(false, tr!("repo-there-is-no-older-commit-to"));
        };
        let base = base_for(v, &target);
        self.quick(tab, base, Box::new(move |items| Some(items.into_iter().map(|mut i| {
            if shas.contains(&i.sha) {
                i.action = Step::Squash;
            }
            i
        }).collect())));
    }

    /// Move a commit one place newer (`up`) or older.
    pub(crate) fn move_commit(&mut self, tab: u64, sha: &str, up: bool) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let line = head_line(v);
        let Some(i) = line.iter().position(|l| l == sha) else { return };
        let other = if up { i.checked_sub(1).and_then(|j| line.get(j)) } else { line.get(i + 1) };
        let Some(other) = other.cloned() else { return };
        let lower = if up { sha.to_owned() } else { other.clone() };
        let base = base_for(v, &lower);
        let sha = sha.to_owned();
        self.quick(tab, base, Box::new(move |mut items| {
            let a = items.iter().position(|x| x.sha == sha)?;
            let b = items.iter().position(|x| x.sha == other)?;
            items.swap(a, b);
            Some(items)
        }));
    }
}

/// Fixup and Edit have no status colour of their own; these two sit apart from the others.
const FIXUP: egui::Color32 = egui::Color32::from_rgb(0xb1, 0x7b, 0xcb);
const EDIT: egui::Color32 = egui::Color32::from_rgb(0x17, 0x8b, 0x8f);

const STEPS: [(Step, &str, &str, egui::Color32); 6] = [
    (Step::Pick, msg!("repo-pick"), "P", crate::app::theme::GOOD),
    (Step::Reword, msg!("repo-reword"), "R", crate::app::theme::ACCENT),
    (Step::Squash, msg!("repo-squash"), "S", crate::app::theme::WARN),
    (Step::Fixup, msg!("repo-fixup"), "F", FIXUP),
    (Step::Edit, msg!("repo-edit"), "E", EDIT),
    (Step::Drop, msg!("repo-drop"), "D", crate::app::theme::BAD),
];

impl App {
    /// Interactive Rebase or Cherry Pick in the centre, newest commit at the top.
    pub(crate) fn rebase_view(&self, ui: &mut egui::Ui, tab: u64, r: &mut super::repo::RepoTab, later: &mut Vec<super::ctxmenu::Later>) {
        use super::icons::{self, Icon};
        use super::theme::p;
        use super::widgets;
        use egui::{Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};
        let c = p();
        let avatar_source = r.view.as_ref().and_then(|v| v.data.avatar_source.as_ref());
        let Some(plan) = r.ui.rebase.as_mut() else { return };
        let cherry = plan.mode == PlanMode::Cherry;
        let steps: Vec<(Step, &str, &str, egui::Color32)> = STEPS.iter().filter(|s| !(cherry && s.0 == Step::Edit)).cloned().collect();
        let n = plan.items.len();
        let mut close = false;
        let mut set_action: Option<(usize, Step)> = None;
        let mut moves: Option<(usize, isize)> = None;
        let mut drop_to: Option<(usize, usize)> = None;
        // Keys, unless a text field has them.
        let typing = ui.ctx().egui_wants_keyboard_input();
        if !typing && !super::dialog_open(ui.ctx()) && plan.editing.is_none() {
            ui.input(|i| {
                for (step, _, key, _) in &steps {
                    let k = egui::Key::from_name(key).expect("letters are keys");
                    if i.key_pressed(k) && i.modifiers.is_none() {
                        set_action = Some((plan.focus, step.clone()));
                    }
                }
                let dir = if i.key_pressed(egui::Key::ArrowUp) { -1 } else if i.key_pressed(egui::Key::ArrowDown) { 1 } else { 0 };
                if dir != 0 {
                    if i.modifiers.command || i.modifiers.alt {
                        moves = Some((plan.focus, dir));
                    } else {
                        plan.focus = (plan.focus as isize + dir).clamp(0, n.saturating_sub(1) as isize) as usize;
                    }
                }
                if i.key_pressed(egui::Key::Escape) {
                    close = true;
                }
            });
        }
        let w = ui.available_width();
        let (bar, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, c.toolbar.gamma_multiply(0.6));
        ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        let title = ui.painter().text(pos2(bar.left() + 12.0, bar.center().y), Align2::LEFT_CENTER, if cherry { tr!("repo-interactive-cherry-pick") } else { tr!("repo-interactive-rebase") }, super::fonts::semibold(text::BODY), c.white(1.0));
        let detail = if cherry {
            tr!("repo-cherry-picking-commits-onto", count = n, onto = plan.onto)
        } else if plan.onto == "--root" {
            tr!("repo-rebasing-commits-onto-root", count = n)
        } else {
            tr!("repo-rebasing-commits-onto", count = n, onto = plan.onto)
        };
        let g = widgets::fit(ui, &detail, FontId::proportional(text::ROW), c.fg2, bar.right() - title.right() - 50.0);
        ui.painter().galley(pos2(title.right() + 8.0, bar.center().y - g.size().y / 2.0), g, c.fg2);
        let xr = Rect::from_min_size(pos2(bar.right() - 32.0, bar.center().y - 12.0), Vec2::splat(24.0));
        let xresp = widgets::icon_button_at(ui, xr, ui.scope_id().with("rebase_close"), Icon::X, tr!("repo-cancel-esc"), true);
        if xresp.clicked() {
            close = true;
        }
        egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
            ui.set_width(w - 24.0);
            ui.add(egui::Label::new(egui::RichText::new(tr!("repo-newest-at-the-top-drag-rows")).size(text::CAPTION).color(c.fg3)).wrap());
            if plan.items.iter().any(|i| i.action == Step::Reword) {
                widgets::checkbox(ui, &mut plan.skip_hooks, tr!("repo-skip-checks-that-git-allows-rewording"), crate::app::theme::text::CAPTION);
            }
        });
        let (line, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
        ui.painter().rect_filled(line, CornerRadius::ZERO, c.white(0.05));
        let footer_h = 44.0;
        let list_h = (ui.available_height() - footer_h).max(60.0);
        let drag_id = ui.scope_id().with("rebase_drag");
        let dragging: Option<usize> = ui.data(|d| d.get_temp(drag_id));
        let mut new_drag = dragging;
        egui::ScrollArea::vertical().id_salt(("rebase", tab)).max_height(list_h).min_scrolled_height(list_h).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            // While a message is edited, the order stays put, so the message stays with its commit.
            let locked = plan.editing.is_some();
            for i in 0..n {
                let it = plan.items[i].clone();
                let selected = plan.focus == i;
                let dropped = it.action == Step::Drop;
                let editing = plan.editing == Some(i);
                let extra = if !cherry && !dropped && selected { 30.0 } else if !cherry && !dropped && !it.command.trim().is_empty() { 22.0 } else { 0.0 } + if editing { 130.0 } else { 0.0 };
                let (row, resp) = ui.allocate_exact_size(vec2(w, 34.0 + extra), Sense::click_and_drag());
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, selected, &it.summary));
                ui.painter().rect_filled(row, CornerRadius::ZERO, if selected { c.selrow } else if resp.hovered() { c.hoverrow } else { egui::Color32::TRANSPARENT });
                widgets::focus_ring(ui, &resp, row.shrink(3.0), CornerRadius::same(crate::app::theme::radius::SM));
                ui.painter().line_segment([row.left_bottom(), row.right_bottom()], Stroke::new(1.0, c.white(0.05)));
                if resp.clicked() {
                    plan.focus = i;
                }
                if resp.drag_started() && !locked {
                    new_drag = Some(i);
                }
                if let Some(from) = dragging
                    && from != i
                    && ui.rect_contains_pointer(row)
                {
                    ui.painter().line_segment([row.left_top(), row.right_top()], Stroke::new(2.0, super::theme::ACCENT));
                    if ui.input(|inp| inp.pointer.any_released()) {
                        drop_to = Some((from, i));
                    }
                }
                let top = Rect::from_min_size(row.min, vec2(w, 34.0));
                let mut x = top.left() + 6.0;
                icons::paint(ui, Rect::from_min_size(pos2(x, top.center().y - 7.0), Vec2::splat(14.0)), Icon::GripVertical, 14.0, c.fg3);
                x += 20.0;
                let seg = Rect::from_min_size(pos2(x, top.center().y - 10.0), vec2(22.0 * steps.len() as f32, 20.0));
                ui.painter().rect_stroke(seg, CornerRadius::same(crate::app::theme::radius::SM), Stroke::new(1.0, c.white(0.1)), StrokeKind::Inside);
                for (k, (step, label, key, color)) in steps.iter().enumerate() {
                    let br = Rect::from_min_size(pos2(seg.left() + k as f32 * 22.0, seg.top()), vec2(22.0, 20.0));
                    let on = it.action == *step;
                    let step_label = format!("{} ({key})", gitcraft_l10n::text(label));
                    let b = ui.interact(br, ui.scope_id().with(("step", i, k)), Sense::click());
                    b.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &step_label));
                    let corner = CornerRadius::same(crate::app::theme::radius::SM);
                    widgets::focus_ring(ui, &b, br, corner);
                    let b = b.tip(step_label);
                    // A status tint with the letter in the full colour, as the guide asks of status colours.
                    if on {
                        ui.painter().rect(br.shrink(1.0), corner, color.gamma_multiply(0.22), Stroke::new(1.0, color.gamma_multiply(0.7)), StrokeKind::Inside);
                    } else if b.hovered() {
                        ui.painter().rect_filled(br.shrink(1.0), corner, c.white(0.05));
                    }
                    ui.painter().text(br.center(), Align2::CENTER_CENTER, *key, super::fonts::bold(text::CAPTION), if on { *color } else if b.hovered() { c.fg } else { c.fg3 });
                    if b.clicked() {
                        plan.focus = i;
                        set_action = Some((i, step.clone()));
                    }
                }
                x = seg.right() + crate::app::theme::space::SM;
                let (_, slabel, _, scolor) = STEPS.iter().find(|s| s.0 == it.action).cloned().unwrap_or(STEPS[0].clone());
                ui.painter().text(pos2(x, top.center().y), Align2::LEFT_CENTER, gitcraft_l10n::text(slabel), super::fonts::semibold(text::CAPTION), scolor);
                // The step names share a column as wide as the longest translated name.
                let step_column = STEPS.iter().map(|s| ui.painter().layout_no_wrap(gitcraft_l10n::text(s.1).to_owned(), super::fonts::semibold(text::CAPTION), scolor).size().x).fold(0.0, f32::max);
                x += step_column + crate::app::theme::space::SM;
                widgets::paint_avatar_source(ui, pos2(x + 10.0, top.center().y), 20.0, &it.author, &it.email, avatar_source, &it.sha);
                x += 28.0;
                let arrows_w = 40.0;
                let sha: String = it.sha.chars().take(6).collect();
                let shag = ui.painter().layout_no_wrap(sha, FontId::monospace(text::CODE_SM), c.fg3);
                let sha_x = top.right() - 12.0 - arrows_w - shag.size().x;
                let shown = if it.action == Step::Reword { it.message.lines().next().unwrap_or("").to_owned() } else { it.summary.clone() };
                let g = widgets::fit(ui, &shown, FontId::proportional(text::BODY), if dropped { c.fg3 } else { c.white(0.9) }, sha_x - x - 8.0);
                let gw = g.size().x;
                ui.painter().galley(pos2(x, top.center().y - g.size().y / 2.0), g, c.fg);
                if dropped {
                    ui.painter().line_segment([pos2(x, top.center().y), pos2(x + gw, top.center().y)], Stroke::new(1.0, c.fg3));
                }
                ui.painter().galley(pos2(sha_x, top.center().y - shag.size().y / 2.0), shag, c.fg3);
                for (k, (icon, dir, tip)) in [(Icon::ArrowUp, -1isize, tr!("repo-move-up-ctrl")), (Icon::ArrowDown, 1, tr!("repo-move-down-ctrl"))].into_iter().enumerate() {
                    let ar = Rect::from_min_size(pos2(top.right() - 12.0 - arrows_w + k as f32 * 20.0, top.center().y - 10.0), Vec2::splat(20.0));
                    let tip = if locked { tr!("repo-finish-editing-the-message-first") } else { tip };
                    let a = ui.add_enabled_ui(!locked, |ui| widgets::icon_button_at(ui, ar, ui.scope_id().with(("mv", i, k)), icon, tip, true)).inner;
                    if a.clicked() {
                        moves = Some((i, dir));
                    }
                }
                let mut y = top.bottom();
                if !cherry && !dropped && selected {
                    let rr = Rect::from_min_size(pos2(row.left() + 38.0, y), vec2(w - 50.0, 26.0));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rr).layout(egui::Layout::left_to_right(egui::Align::Center)));
                    child.label(egui::RichText::new(tr!("repo-run-after-this-commit")).size(text::CAPTION).color(c.fg3));
                    let fw = child.available_width();
                    widgets::field(&mut child, &mut plan.items[i].command, tr!("repo-optional-shell-command"), fw, crate::app::theme::size::CONTROL_SM, crate::app::theme::text::SMALL);
                    y += 30.0;
                } else if !cherry && !dropped && !it.command.trim().is_empty() {
                    ui.painter().text(pos2(row.left() + 38.0, y + 9.0), Align2::LEFT_CENTER, tr!("repo-run", command = it.command), FontId::monospace(text::CODE_SM), c.fg3);
                    y += 22.0;
                }
                if editing {
                    let er = Rect::from_min_size(pos2(row.left() + 38.0, y), vec2(w - 50.0, 124.0));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(er).layout(egui::Layout::top_down(egui::Align::Min)));
                    // The draft belongs to the commit being edited, not to its row, so reordering or reopening can't
                    // carry its text to another commit.
                    let draft_id = child.scope_id().with(("reword_draft", it.sha.clone()));
                    let mut draft: String = child.data(|d| d.get_temp(draft_id)).unwrap_or_else(|| it.message.clone());
let width = child.available_width();
                    widgets::text_area_with_id(&mut child, draft_id.with("edit"), &mut draft, "", width, 4, false);
                    child.add_space(crate::app::theme::space::SM);
                    let mut done_editing = false;
                    child.horizontal(|ui| {
                        if widgets::button(ui, super::widgets::Kind::Primary, None, tr!("repo-update-message"), crate::app::theme::size::CONTROL_SM, !draft.trim().is_empty()).clicked() {
                            plan.items[i].message = draft.trim().to_owned();
                            plan.editing = None;
                            done_editing = true;
                        }
                        if widgets::small(ui, super::widgets::Kind::Default, tr!("repo-cancel")).clicked() {
                            plan.editing = None;
                            done_editing = true;
                        }
                    });
                    child.data_mut(|d| {
                        if done_editing {
                            d.remove_temp::<String>(draft_id);
                        } else {
                            d.insert_temp(draft_id, draft);
                        }
                    });
                }
            }
        });
        if ui.input(|i| i.pointer.any_released()) {
            new_drag = None;
        }
        ui.data_mut(|d| match new_drag {
            Some(v) => {
                d.insert_temp(drag_id, v);
            }
            None => d.remove::<usize>(drag_id),
        });
        // Apply the edits.
        if let Some((i, step)) = set_action {
            let last = i + 1 == plan.items.len();
            if i < plan.items.len() && !(cherry && matches!(step, Step::Squash | Step::Fixup) && last) {
                if step == Step::Reword {
                    plan.editing = Some(i);
                }
                plan.items[i].action = step;
            }
        }
        if let Some((i, dir)) = moves {
            let j = i as isize + dir;
            if j >= 0 && (j as usize) < plan.items.len() {
                plan.items.swap(i, j as usize);
                plan.focus = j as usize;
            }
        }
        if let Some((from, to)) = drop_to {
            let item = plan.items.remove(from);
            plan.items.insert(to, item);
            plan.focus = to;
        }
        // Footer.
        let kept = plan.items.iter().filter(|i| i.action != Step::Drop).count();
        let bottom_squash = plan.items.iter().rev().find(|i| i.action != Step::Drop).is_some_and(|i| matches!(i.action, Step::Squash | Step::Fixup));
        let (foot, _) = ui.allocate_exact_size(vec2(w, footer_h), Sense::hover());
        ui.painter().rect_filled(foot, CornerRadius::ZERO, c.panel);
        ui.painter().line_segment([foot.left_top(), foot.right_top()], Stroke::new(1.0, c.white(0.1)));
        let mut fr = ui.new_child(egui::UiBuilder::new().max_rect(foot.shrink2(vec2(12.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        fr.spacing_mut().item_spacing.x = crate::app::theme::space::SM;
        let busy = self.repo(tab).is_some_and(|t| t.running.is_some());
        if widgets::button(&mut fr, super::widgets::Kind::Success, None, if busy { tr!("repo-working") } else if cherry { tr!("repo-start-cherry-pick") } else { tr!("repo-start-rebase") }, crate::app::theme::size::CONTROL_SM, !busy && kept > 0 && plan.editing.is_none()).clicked() {
            later.push(Box::new(move |app| app.run_plan(tab)));
        }
        if widgets::small(&mut fr, super::widgets::Kind::Danger, if cherry { tr!("repo-cancel-cherry-pick") } else { tr!("repo-cancel-rebase") }).clicked() {
            close = true;
        }
        if widgets::small(&mut fr, super::widgets::Kind::Default, tr!("repo-reset")).clicked() {
            plan.items = plan.original.clone();
        }
        if !cherry {
            let can = !busy && plan.editing.is_none() && plan.items.iter().any(|i| i.summary.starts_with("fixup! ") || i.summary.starts_with("squash! "));
            if widgets::button(&mut fr, super::widgets::Kind::Default, None, tr!("repo-autosquash"), crate::app::theme::size::CONTROL_SM, can).clicked() {
                plan.items = autosquash(&plan.items);
            }
        }
        let note = if bottom_squash { tr!("repo-commits-kept-first-picked", kept = kept, total = n) } else { tr!("repo-commits-kept", kept = kept, total = n) };
        let room = fr.available_width();
        let g = widgets::fit(ui, &note, FontId::proportional(text::SMALL), c.fg3, room);
        ui.painter().galley(pos2(foot.left() + 12.0, foot.center().y - g.size().y / 2.0), g, c.fg3);
        if close {
            r.ui.rebase = None;
        } else if cherry && let Some(item) = plan.items.get(plan.focus) {
            let selection = super::repo::Selection::Commit(item.sha.clone());
            if r.ui.selection() != selection || !r.ui.multi.is_empty() {
                r.ui.select(selection);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(sha: &str, summary: &str) -> RebaseItem {
        RebaseItem { action: Step::Pick, command: String::new(), sha: sha.into(), author: String::new(), email: String::new(), summary: summary.into(), message: summary.into() }
    }

    #[test]
    fn only_adjacent_commits_on_the_branch_can_be_squashed_together() {
        let line: Vec<String> = ["d", "c", "b", "a"].map(String::from).to_vec();
        let pick = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(adjacent_on_line(&line, &pick(&["c", "b"])));
        assert!(adjacent_on_line(&line, &pick(&["b", "d", "c"])));
        assert!(adjacent_on_line(&line, &pick(&["b", "a"])));
        assert!(!adjacent_on_line(&line, &pick(&["d", "b"])));
        assert!(!adjacent_on_line(&line, &pick(&["d", "x"])));
        assert!(!adjacent_on_line(&line, &pick(&["d"])));
        assert!(!adjacent_on_line(&line, &pick(&["d", "d"])));
    }

    #[test]
    fn fixups_move_under_their_commit() {
        // Newest first.
        let items = vec![item("c", "fixup! Add login"), item("b", "Other"), item("a", "Add login")];
        let out = autosquash(&items);
        let order: Vec<&str> = out.iter().map(|i| i.sha.as_str()).collect();
        assert_eq!(order, ["b", "c", "a"]);
        assert_eq!(out[1].action, Step::Fixup);
    }

    #[test]
    fn a_dropped_fixup_stays_where_it_is() {
        let mut dropped = item("c", "fixup! Add login");
        dropped.action = Step::Drop;
        let out = autosquash(&[dropped, item("b", "Other"), item("a", "Add login")]);
        assert_eq!(out.iter().map(|i| i.sha.as_str()).collect::<Vec<_>>(), ["c", "b", "a"]);
        assert_eq!(out[0].action, Step::Drop);
    }

    #[test]
    fn todo_is_oldest_first_with_exec_lines() {
        let mut a = item("a", "A");
        a.command = "make test".into();
        let b = item("b", "B");
        let t = todo(&[b, a]);
        assert_eq!(t.iter().map(|i| i.sha.as_str()).collect::<Vec<_>>(), ["a", "a", "b"]);
        assert_eq!(t[1].action, Step::Exec);
    }
}
