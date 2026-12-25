//! The 50 px toolbar under the tabs: repository and branch pickers on the left, the main Git
//! buttons centred in the window, Actions and Search at the right edge.

use super::widgets::{self, Tip};
use super::App;
use super::ctxmenu::{self, Entry, Later, item};
use super::icons::{self, Icon};
use super::repo::RepoTab;
#[cfg(test)]
use super::repo;
use super::theme::p;
use egui::{Align2, CornerRadius, FontId, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use gitcraft_core::actions::Action;
use gitcraft_core::git::RefKind;
use crate::app::theme::text;

const PULL_LABELS: [(&str, &str); 4] = [("fetch", msg!("app-fetch-all")), ("ff", msg!("app-pull-fast-forward-if-possible")), ("ffonly", msg!("app-pull-fast-forward-only")), ("rebase", msg!("app-pull-rebase"))];

#[cfg(test)]
#[test]
fn headless_pull_busy_tracks_background_repositories() {
    let paths = vec!["/repo/".to_owned(), "/other".to_owned()];
    assert!(repo::pull_busy(false, &paths, "/repo"));
    assert!(!repo::pull_busy(false, &paths, "/unrelated"));
    assert!(repo::pull_busy(true, &[], "/repo"));
    assert!(!repo::pull_busy(false, &[], "/repo"));
}

fn set_repo_pull_mode(prefs: &mut serde_json::Value, path: &str, mode: String) {
    if !prefs.is_object() {
        *prefs = serde_json::json!({});
    }
    let entry = prefs.as_object_mut().expect("object").entry(path).or_insert_with(|| serde_json::json!({}));
    if !entry.is_object() {
        *entry = serde_json::json!({});
    }
    entry["pullMode"] = serde_json::Value::String(mode);
}

fn save_pull_default(settings: &mut crate::settings::Store, repo_override: Option<&str>, mode: String) {
    if let Some(path) = repo_override {
        let mut prefs: serde_json::Value = settings.get("repoPrefs").unwrap_or_else(|| serde_json::json!({}));
        set_repo_pull_mode(&mut prefs, path, mode);
        settings.set("repoPrefs", prefs);
    } else {
        settings.set("pullMode", mode);
    }
}

#[cfg(test)]
#[test]
fn headless_pull_defaults_survive_reopening_settings() {
    let folder = std::env::temp_dir().join(format!("gitcraft-pull-settings-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("settings.json");
    let mut settings = crate::settings::Store::open_at(path.clone());
    save_pull_default(&mut settings, None, "ffonly".into());
    save_pull_default(&mut settings, Some("/repo"), "rebase".into());
    settings.flush().unwrap();
    drop(settings);
    let reopened = crate::settings::Store::open_at(path);
    assert_eq!(reopened.string("pullMode", ""), "ffonly");
    assert_eq!(reopened.get::<serde_json::Value>("repoPrefs").unwrap()["/repo"]["pullMode"], "rebase");
    std::fs::remove_dir_all(folder).unwrap();
}

#[cfg(test)]
#[test]
fn headless_repo_pull_mode_handles_malformed_preferences() {
    use serde_json::json;

    for malformed in [json!(null), json!(false), json!(42), json!("bad"), json!([])] {
        let mut prefs = malformed.clone();
        set_repo_pull_mode(&mut prefs, "/repo", "fetch".into());
        assert_eq!(prefs, json!({"/repo": {"pullMode": "fetch"}}));

        let mut prefs = json!({"/repo": malformed, "/other": {"pullMode": "ff"}});
        set_repo_pull_mode(&mut prefs, "/repo", "rebase".into());
        assert_eq!(prefs, json!({"/repo": {"pullMode": "rebase"}, "/other": {"pullMode": "ff"}}));
    }
    let mut prefs = json!({"/repo": {"pullMode": "ff", "pullAutostash": true}, "/other": {"pullMode": "ffonly"}});
    set_repo_pull_mode(&mut prefs, "/repo", "fetch".into());
    assert_eq!(prefs, json!({"/repo": {"pullMode": "fetch", "pullAutostash": true}, "/other": {"pullMode": "ffonly"}}));
}

/// A toolbar button 52 px wide: a label over an icon, maybe a count badge, or a spinner while
/// its action runs.
#[allow(clippy::too_many_arguments)]
fn tb(ui: &mut Ui, rect: Rect, icon: Icon, label: &str, labels: bool, tip: &str, enabled: bool, badge: usize, spinning: bool) -> egui::Response {
    let c = p();
    let resp = ui.interact(rect, ui.scope_id().with(("tb", label)), if enabled && !spinning { Sense::click() } else { Sense::hover() });
    if resp.hovered() && enabled {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, c.white(0.05));
    }
    let fade = if enabled { 1.0 } else { 0.35 };
    let show_label = labels || spinning;
    let icon_y = if show_label { rect.center().y + 7.0 } else { rect.center().y };
    if show_label {
        let ink = c.white(0.75).gamma_multiply(fade);
        let galley = super::widgets::fit(ui, label, FontId::proportional(text::CAPTION), ink, rect.width());
        ui.painter().galley(pos2(rect.center().x - galley.size().x / 2.0, rect.center().y - 10.0 - galley.size().y / 2.0), galley, ink);
    }
    let ir = Rect::from_center_size(pos2(rect.center().x, icon_y), Vec2::splat(19.0));
    if spinning {
        let t = ui.input(|i| i.time) as f32;
        ui.painter().add(egui::Shape::line(
            (0..=24).map(|k| {
                let a = t * 6.0 + k as f32 / 24.0 * std::f32::consts::TAU * 0.75;
                pos2(ir.center().x + 8.0 * a.cos(), ir.center().y + 8.0 * a.sin())
            }).collect(),
            Stroke::new(2.0, c.white(0.9).gamma_multiply(fade)),
        ));
        ui.ctx().request_repaint();
    } else {
        icons::paint(ui, ir, icon, 19.0, c.white(0.9).gamma_multiply(fade));
    }
    if badge > 0 {
        super::widgets::paint_count(ui.painter(), pos2(ir.right() + 11.0, ir.top() - 5.0), &badge.to_string());
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled && !spinning, label));
    super::widgets::focus_ring(ui, &resp, rect.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
    if tip.is_empty() { resp.tip(label) } else { resp.tip(tip) }
}

/// The narrowest the branch menu is.
const BRANCH_MENU_WIDTH: f32 = 260.0;
/// The widest it gets: longer branch names end in an ellipsis.
const BRANCH_MENU_MAX_WIDTH: f32 = 420.0;

impl App {
    pub(crate) fn toolbar(&self, ui: &mut Ui, tab: u64, r: Option<&RepoTab>, later: &mut Vec<Later>) {
        let c = p();
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, CornerRadius::ZERO, c.toolbar);
        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        let v = r.and_then(|r| r.view.as_ref());
        let path = v.map(|v| v.path.clone());
        let labels = self.settings.flag("toolbarLabels", true);
        let pull_mode = path.as_deref().map_or_else(|| self.settings.string("pullMode", "ff"), |p| self.pull_mode(p));
        let has_repo_mode = path.as_deref().and_then(|p| self.repo_pref(p, "pullMode")).is_some();
        let detached = v.is_some_and(|v| v.data.head_branch.is_none());
        let head = v.and_then(|v| v.data.refs.iter().find(|r| r.kind == RefKind::Local && Some(&r.name) == v.data.head_branch.as_ref()));
        let has_changes = v.is_some_and(|v| !v.data.status.unstaged.is_empty() || !v.data.status.staged.is_empty());
        let spin = r.and_then(|r| r.spinning);
        let busy = r.is_some_and(|r| self.repo_pull_busy(&r.path));
        // The three parts never overlap. When the window is narrow the pickers give up room
        // first, the branch picker before the repository picker; the button group never slides
        // left over them and Actions and Search never slide left over the group.
        let group_w = 52.0 * 7.0 + 16.0 + 14.0 + 1.0 + 8.0 + 52.0;
        let right_w = 56.0 + 52.0;
        let pickers = (rect.width() - group_w - right_w - 20.0 - 18.0).max(0.0);
        let repo_w = (pickers - 130.0).clamp(80.0, 150.0);
        let branch_w = (pickers - repo_w).clamp(60.0, 130.0);
        // Left: repository and branch pickers.
        let repo_rect = Rect::from_min_size(rect.min, vec2(repo_w, rect.height()));
        let resp = ui.interact(repo_rect, ui.scope_id().with("repo_picker"), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(repo_rect, CornerRadius::ZERO, c.white(0.05));
        }
        ui.painter().text(pos2(repo_rect.left() + 17.0, rect.center().y - 9.0), Align2::LEFT_CENTER, tr!("app-toolbar-repository"), FontId::proportional(text::CAPTION), c.white(0.6));
        let name = v.map_or_else(|| "—".to_owned(), |v| v.name.clone());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        super::widgets::focus_ring(ui, &resp, repo_rect.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
        let g = super::widgets::fit(ui, &name, super::fonts::bold(15.0), c.white(0.9), repo_rect.width() - 25.0);
        ui.painter().galley(pos2(repo_rect.left() + 17.0, rect.center().y + 1.0), g, c.white(0.9));
        egui::Popup::menu(&resp).show(|ui| {
            let mut entries = vec![Entry::Heading(tr!("app-open-repositories").into())];
            for t in self.tabs.iter().filter(|t| t.path().is_some()) {
                let id = t.id;
                entries.push(item(t.title.clone(), move |app| app.activate(id)));
            }
            entries.push(Entry::Separator);
            entries.push(Entry::Heading(tr!("app-recent").into()));
            for rp in self.settings.recents().into_iter().take(8) {
                entries.push(item(rp.clone(), move |app| app.open_repo(&rp)));
            }
            entries.push(Entry::Separator);
            entries.push(item(tr!("app-open-repo"), |app| app.open_repo_dialog()));
            entries.push(item(tr!("app-clone-repo"), |app| app.clone_dialog("")));
            entries.push(item(tr!("app-init-repo"), |app| app.init_dialog()));
            ctxmenu::show(ui, entries, later);
        });
        let chev = Rect::from_min_size(pos2(repo_rect.right() + 2.0, rect.center().y - 8.0), Vec2::splat(16.0));
        icons::paint(ui, chev, Icon::ChevronRight, 16.0, c.white(0.5));
        let branch_rect = Rect::from_min_size(pos2(chev.right() + 2.0, rect.top()), vec2(branch_w, rect.height()));
        let resp = ui.interact(branch_rect, ui.scope_id().with("branch_picker"), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(branch_rect, CornerRadius::ZERO, c.white(0.05));
        }
        ui.painter().text(pos2(branch_rect.left() + 8.0, rect.center().y - 9.0), Align2::LEFT_CENTER, tr!("app-toolbar-branch"), FontId::proportional(text::CAPTION), c.white(0.6));
        let bname = v.map_or_else(|| "—".to_owned(), |v| v.data.head_branch.clone().unwrap_or_else(|| tr!("app-toolbar-detached", sha = v.data.head_sha.chars().take(6).collect::<String>())));
        let g = super::widgets::fit(ui, &bname, FontId::proportional(15.0), c.white(0.9), branch_rect.width() - 34.0);
        let gw = g.size().x;
        ui.painter().galley(pos2(branch_rect.left() + 8.0, rect.center().y + 1.0), g, c.white(0.9));
        icons::paint(ui, Rect::from_min_size(pos2(branch_rect.left() + 12.0 + gw, rect.center().y + 3.0), Vec2::splat(14.0)), Icon::ChevronDown, 14.0, c.white(0.9));
        // The checked-out branch's pull request was merged: say so beside its name.
        if let Some(head) = v.and_then(|v| v.data.head_branch.as_deref()) {
            let pill = Rect::from_min_size(pos2(branch_rect.right() + 4.0, rect.center().y - 10.0), vec2(96.0, 20.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(pill).layout(egui::Layout::left_to_right(egui::Align::Center)));
            self.merged_pill(&mut child, tab, Some(head), None, later);
        }
        let branch_tip = head.map_or_else(|| bname.clone(), |branch| {
            let mut tip = format!("{bname}\n{}", super::graph::tracking_description(branch));
            if let Some(r) = r && let Some(v) = v {
                tip.push_str(&super::graph::fetch_note(branch, v, &r.fetch_history));
            }
            tip
        });
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, v.is_some(), &branch_tip));
        super::widgets::focus_ring(ui, &resp, branch_rect.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
        let resp = resp.tip(branch_tip);
        if let Some(v) = v {
            let filter_id = resp.id.with((tab, "filter"));
            let opening = resp.clicked();
            egui::Popup::menu(&resp).show(|ui| {
                let mut filter = if opening { String::new() } else { ui.data_mut(|data| data.get_temp::<String>(filter_id)).unwrap_or_default() };
                // As wide as the longest branch row (within limits), with the field spanning the menu so its
                // edges line up with the rows below it.
                let names = v.data.refs.iter().filter(|r| r.kind == RefKind::Local).map(|r| r.name.as_str());
                let width = widgets::menu_width(ui, names.chain([tr!("app-filter-branches")]), true, BRANCH_MENU_WIDTH).min(BRANCH_MENU_MAX_WIDTH);
                ui.set_width(width);
                let field = widgets::field(ui, &mut filter, tr!("app-filter-branches"), width, super::theme::size::CONTROL_SM, crate::app::theme::text::SMALL);
                ui.add_space(crate::app::theme::space::XS);
                if opening {
                    field.request_focus();
                }
                let query = filter.trim().to_lowercase();
                ui.data_mut(|data| data.insert_temp(filter_id, filter));
                let mut entries = vec![Entry::Heading(tr!("app-checkout-a-local-branch").into())];
                let mut matches = v.data.refs.iter().filter(|r| r.kind == RefKind::Local && (query.is_empty() || r.name.to_lowercase().contains(&query))).peekable();
                if (field.has_focus() || field.lost_focus()) && ui.input(|input| input.key_pressed(egui::Key::Enter))
                    && let Some(branch) = matches.peek()
                {
                    if Some(&branch.name) != v.data.head_branch.as_ref() {
                        let target = branch.name.clone();
                        later.push(Box::new(move |app| app.act(tab, Action::Checkout { target, changes: gitcraft_core::actions::CheckoutChanges::Ask, branch: true })));
                    }
                    ui.close();
                    return;
                }
                for b in matches {
                    let is_head = Some(&b.name) == v.data.head_branch.as_ref();
                    let name = b.name.clone();
                    let label = if !is_head && super::repo::other_worktree(v, &name).is_some() {
                        tr!("app-open-worktree", name = name)
                    } else {
                        name.clone()
                    };
                    // The checked-out branch carries the tick.
                    entries.push(ctxmenu::check(label, is_head, move |app| {
                        if !is_head {
                            app.act(tab, Action::Checkout { target: name, changes: gitcraft_core::actions::CheckoutChanges::Ask, branch: true });
                        }
                    }));
                }
                if entries.len() == 1 {
                    entries.push(Entry::Heading(tr!("app-no-matching-branches").into()));
                }
                entries.push(Entry::Separator);
                entries.push(item(tr!("app-create-branch-b", menu = super::menu::MOD), move |app| app.prompt_branch(tab, None, true)));
                ctxmenu::show(ui, entries, later);
            });
        }
        // Centre: Undo, Redo, Pull, Push, Branch, Stash, Pop | Terminal.
        let picker_column = (rect.width() - gitcraft_core::metrics::TOOLBAR_CENTER_WIDTH as f32 - right_w)
            .clamp(300.0, gitcraft_core::metrics::TOOLBAR_LEFT_MAX as f32);
        let ideal = (rect.center().x - group_w / 2.0).max(rect.left() + picker_column) + 20.0;
        let min_x = branch_rect.right() + 20.0;
        let max_x = rect.right() - right_w - group_w;
        let mut x = ideal.max(min_x).min(max_x.max(min_x));
        let slot = |x: f32, w: f32| Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
        // Actions and Search stay at the right edge; where the window is too narrow for every
        // button, the ones that would run under them are cut off (their commands stay in the
        // menus and on their keys).
        let limit = rect.right() - right_w;
        let full_clip = ui.clip_rect();
        ui.set_clip_rect(full_clip.intersect(Rect::from_min_max(full_clip.min, pos2(limit, full_clip.max.y))));
        let undo = v.and_then(|v| v.undo.undo.clone());
        let redo = v.and_then(|v| v.undo.redo.clone());
        if tb(ui, slot(x, 52.0), Icon::Undo2, tr!("app-undo"), labels, &undo.as_ref().map_or(tr!("app-nothing-to-undo").into(), |u| tr!("app-undo-2", action = u)), undo.is_some(), 0, false).clicked() {
            later.push(Box::new(move |app| app.act(tab, Action::Undo)));
        }
        x += 52.0;
        if tb(ui, slot(x, 52.0), Icon::Redo2, tr!("app-redo"), labels, &redo.as_ref().map_or(tr!("app-nothing-to-redo").into(), |u| tr!("app-redo-2", action = u)), redo.is_some(), 0, false).clicked() {
            later.push(Box::new(move |app| app.act(tab, Action::Redo)));
        }
        x += 52.0;
        let pull_tip = if detached && pull_mode != "fetch" { tr!("app-pull-is-not-available-when-in") } else { PULL_LABELS.iter().find(|(m, _)| *m == pull_mode).map_or(tr!("app-pull"), |(_, l)| gitcraft_l10n::text(l)) };
        let pull_tip = r.filter(|r| r.view.as_ref().is_some_and(|v| !v.data.remotes.is_empty()))
            .map_or_else(|| pull_tip.to_owned(), |r| format!("{pull_tip}\n{}", r.fetch_history.describe(None)));
        let pulling = matches!(spin, Some("pull" | "fetch"));
        let pull_label = if spin == Some("fetch") { tr!("app-fetch") } else { tr!("app-pull") };
        if tb(ui, slot(x, 52.0), Icon::ArrowDownToLine, pull_label, labels, &pull_tip, !busy && v.is_some() && (!detached || pull_mode == "fetch"), head.map_or(0, |h| h.behind), pulling).clicked() {
            let mode = pull_mode.clone();
            later.push(Box::new(move |app| app.act(tab, if mode == "fetch" { Action::Fetch } else { Action::Pull { mode, autostash: None } })));
        }
        x += 52.0;
        let chev = Rect::from_min_size(pos2(x, rect.top()), vec2(14.0, rect.height()));
        let cresp = ui.interact(chev, ui.scope_id().with("pull_options"), if busy { Sense::hover() } else { Sense::click() });
        cresp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !busy, tr!("app-pull-options")));
        if cresp.hovered() && !busy {
            ui.painter().rect_filled(chev, CornerRadius::ZERO, c.white(0.05));
        }
        super::widgets::focus_ring(ui, &cresp, chev.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
        icons::paint(ui, Rect::from_min_size(pos2(chev.left() + 0.5, rect.top() + 13.0), Vec2::splat(13.0)), Icon::ChevronDown, 13.0, c.white(0.9).gamma_multiply(if busy { 0.35 } else { 1.0 }));
        let cresp = cresp.tip(tr!("app-pull-options"));
        egui::Popup::menu(&cresp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            let width = 240.0;
            ui.set_width(width);
            ui.add(egui::Label::new(egui::RichText::new(tr!("app-select-the-default-pull-fetch-operation")).size(text::BODY).color(c.white(0.6))).wrap());
            ui.add_space(crate::app::theme::space::XS);
            // Each row runs its operation; the tick marks the default, which the submenu below sets.
            ui.add_enabled_ui(!busy, |ui| {
                for &(m, label) in &PULL_LABELS {
                    let label = gitcraft_l10n::text(label);
                    let row = ui.add_enabled_ui(v.is_some() && (!detached || m == "fetch"), |ui| super::ctxmenu::check_row(ui, label, Some(pull_mode == m), true)).inner;
                    if row.clicked() {
                        let mode = m.to_owned();
                        later.push(Box::new(move |app| app.act(tab, if mode == "fetch" { Action::Fetch } else { Action::Pull { mode, autostash: None } })));
                        ui.close();
                    }
                }
                ui.separator();
                super::ctxmenu::check_sub(ui, tr!("app-set-as-default"), |ui| {
                    for &(m, label) in &PULL_LABELS {
                        if super::ctxmenu::check_row(ui, gitcraft_l10n::text(label), Some(pull_mode == m), true).clicked() {
                            let (m, path) = (m.to_owned(), path.clone());
                            later.push(Box::new(move |app| {
                                save_pull_default(&mut app.settings, path.as_deref().filter(|_| has_repo_mode), m);
                            }));
                            ui.close();
                        }
                    }
                });
            });
        });
        x += 16.0;
        let pushing = spin == Some("push");
        if tb(ui, slot(x, 52.0), Icon::ArrowUpFromLine, tr!("app-push"), labels, if detached { tr!("app-push-is-not-available-when-in") } else { tr!("app-push") }, v.is_some() && !detached, head.map_or(0, |h| h.ahead), pushing).clicked() {
            later.push(Box::new(move |app| app.act(tab, Action::Push { force: false, lease: None, review: None })));
        }
        x += 52.0;
        if tb(ui, slot(x, 52.0), Icon::GitBranch, tr!("app-branch"), labels, &tr!("app-create-branch-b-2", menu = super::menu::MOD), v.is_some(), 0, false).clicked() {
            later.push(Box::new(move |app| app.prompt_branch(tab, None, true)));
        }
        x += 52.0;
        let stashing = spin == Some("stash");
        if tb(ui, slot(x, 52.0), Icon::Download, tr!("app-stash"), labels, tr!("app-stash-changes"), has_changes || stashing, 0, stashing).clicked() {
            later.push(Box::new(move |app| app.act(tab, Action::Stash { message: String::new() })));
        }
        x += 52.0;
        if v.is_some() {
            let chev = Rect::from_min_size(pos2(x, rect.top()), vec2(14.0, rect.height()));
            let sresp = ui.interact(chev, ui.scope_id().with("stash_options"), Sense::click());
            sresp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("app-stash-options")));
            super::widgets::focus_ring(ui, &sresp, chev.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
            icons::paint(ui, chev, Icon::ChevronDown, 12.0, if sresp.hovered() { c.fg } else { c.fg3 });
            let untracked = v.is_some_and(|v| v.data.status.unstaged.iter().any(|f| f.status == '?'));
            let sresp = sresp.tip(tr!("app-stash-options"));
            egui::Popup::menu(&sresp).show(|ui| {
                let entries = vec![
                    ctxmenu::off(item(tr!("app-stash-with-a-title"), move |app| app.prompt_stash(tab, "stash")), has_changes),
                    ctxmenu::off(item(tr!("app-stash-and-keep-staged-changes"), move |app| app.prompt_stash(tab, "keep")), has_changes),
                    ctxmenu::off(item(tr!("app-stash-untracked-files-only"), move |app| app.prompt_stash(tab, "untracked")), untracked),
                ];
                ctxmenu::show(ui, entries, later);
            });
            x += 14.0;
        }
        let popping = spin == Some("pop");
        if tb(ui, slot(x, 52.0), Icon::Upload, tr!("app-pop"), labels, tr!("app-pop-the-latest-stash"), v.is_some_and(|v| !v.data.stashes.is_empty()) || popping, 0, popping).clicked() {
            later.push(Box::new(move |app| app.act(tab, Action::StashPop { index: 0, expected: None, without_index: false })));
        }
        x += 52.0 + 4.0;
        ui.painter().rect_filled(Rect::from_center_size(pos2(x, rect.center().y), vec2(1.0, 34.0)), CornerRadius::ZERO, c.white(0.2));
        x += 5.0;
        if tb(ui, slot(x, 52.0), Icon::SquareTerminal, tr!("app-terminal"), labels, tr!("app-toggle-the-terminal-panel-ctrl"), v.is_some(), 0, false).clicked() {
            later.push(Box::new(|app| app.settings.toggle("showTerminal", false)));
        }
        ui.set_clip_rect(full_clip);
        // Right: Actions and Search, always at the right edge.
        let actions = slot(limit, 56.0);
        let search = slot(actions.right(), 52.0);
        let aresp = tb(ui, actions, Icon::Zap, tr!("app-actions"), labels, "", v.is_some(), 0, false);
        if v.is_some() {
            egui::Popup::menu(&aresp).show(|ui| ctxmenu::show(ui, self.actions_menu(tab), later));
        }
        if tb(ui, search, Icon::Search, tr!("app-search"), labels, &tr!("app-search-commits-f", menu = super::menu::MOD), v.is_some(), 0, false).clicked() {
            later.push(Box::new(move |app| app.open_search(tab)));
        }
    }

    fn actions_menu(&self, tab: u64) -> Vec<Entry> {
        vec![
            item(tr!("app-fetch-all-remotes-l", menu = super::menu::MOD), ctxmenu::act(tab, Action::Fetch)),
            item(tr!("app-fetch-more-history"), move |app| app.fetch_more_history(tab)),
            item(tr!("app-open-in-file-manager"), move |app| app.run(&app.ctx.clone(), "repo.file_manager")),
            item(tr!("app-open-external-terminal"), move |app| app.open_terminal(tab)),
            Entry::Separator,
            item(tr!("app-add-remote"), move |app| app.add_remote(tab)),
            item(tr!("app-repository-maintenance"), move |app| app.repository_maintenance(tab)),
            item(tr!("app-compare-commit-ranges"), move |app| app.compare_ranges(tab)),
            item(tr!("app-recover-commits-from-reflog"), move |app| app.reflog_dialog(tab)),
            item(tr!("app-recover-discarded-changes"), move |app| app.recover_discarded(tab)),
            item(tr!("app-activity-log"), |app| app.log_dialog()),
            Entry::Separator,
            item(tr!("app-initialize-edit-gitflow"), move |app| app.init_gitflow(tab)),
            item(tr!("app-add-submodule"), move |app| app.add_submodule(tab)),
            item(tr!("app-add-a-new-worktree"), move |app| app.add_worktree(tab, None)),
            item(tr!("app-clean-up-local-branches"), move |app| app.cleanup_dialog(tab)),
            item(tr!("app-sparse-checkout"), move |app| app.sparse_dialog(tab)),
            Entry::Separator,
            item(tr!("app-git-lfs-enable-for-this-repository"), ctxmenu::act(tab, Action::LfsInstall)),
            item(tr!("app-git-lfs-track-a-pattern"), move |app| app.lfs_track_prompt(tab)),
            item(tr!("app-git-lfs-pull-lfs-files"), ctxmenu::act(tab, Action::LfsPull)),
            item(tr!("app-git-lfs-review-cache-cleanup"), move |app| app.review_lfs_cache(tab)),
        ]
    }

    /// Search Commits: the search box is over the graph, so a file or history shown in the
    /// centre makes way for it, unless the file has edits not saved yet.
    pub(crate) fn open_search(&mut self, tab: u64) {
        let Some(r) = self.repo_mut(tab) else { return };
        if r.diff_ui.editing && r.diff_ui.draft.is_some() {
            return self.toast(false, tr!("app-save-or-cancel-the-changes-to"));
        }
        r.ui.diff = None;
        r.ui.history = None;
        r.ui.conflict = None;
        // A pull request or issue in the centre makes way too: the search is over the graph.
        r.ui.pr = None;
        r.ui.issue = None;
        r.ui.search_open = true;
        r.ui.focus_search = true;
    }
}
