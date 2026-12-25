//! The left panel: local and remote branches, worktrees, Gitflow, LFS, stashes, patches, pull
//! requests, issues, teams (conflict check), tags and submodules; and the strip of icons it
//! shrinks to while a file is open.

use super::widgets::Tip;
use super::App;
use super::ctxmenu::{self, BranchDrag, Entry, Later, item};
use super::icons::{self, Icon};
use super::repo::{DiffTarget, RepoTab, Selection};
use super::theme::{ACCENT, GOOD, WARN, p};
use super::widgets::{self, Kind};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use gitcraft_core::actions::Action;
use gitcraft_core::git::{DiffSource, GitRef, RefKind};
use gitcraft_core::session::RepoView;
use crate::app::theme::text;

/// What the side sections read besides the repository itself.
#[derive(Default)]
pub struct SideData {
    request: Option<SideRequest>,
    pub gitflow: Option<gitcraft_core::manage::GitflowConfig>,
    pub lfs: Option<gitcraft_core::manage::LfsInfo>,
    pub locks: Option<Result<Vec<gitcraft_core::manage::LfsLock>, String>>,
    /// A lock list is being read: no second request meanwhile.
    pub locks_loading: bool,
    pub submodules: Option<Vec<gitcraft_core::manage::Submodule>>,
    conflicts: Option<(gitcraft_core::extras::ConflictCheck, i64)>,
    pub issue_base: Option<String>,
    /// Each configured remote's fetch and push URLs, for its row icon.
    pub remotes: Vec<gitcraft_core::manage::Remote>,
}

impl SideData {
    fn conflict_count(&self) -> usize {
        self.conflicts.as_ref().map_or(0, |(check, _)| check.files.len())
    }
}

#[derive(Clone, PartialEq, Eq)]
struct SideRequest {
    generation: u64,
    detect: bool,
    base: Vec<String>,
    excluded: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum SidebarSection {
    Local, Remote, Worktrees, Gitflow, Lfs, Stashes, Patches, PullRequests, Issues, Teams, Tags, Submodules,
}

impl SidebarSection {
    const DEFAULTS: [Self; 12] = [
        Self::Local, Self::Remote, Self::Worktrees, Self::Gitflow, Self::Lfs, Self::Stashes,
        Self::Patches, Self::PullRequests, Self::Issues, Self::Teams, Self::Tags, Self::Submodules,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Local => tr!("panels-local-branches"),
            Self::Remote => tr!("panels-remotes"),
            Self::Worktrees => tr!("panels-worktrees"),
            Self::Gitflow => "Gitflow",
            Self::Lfs => "LFS",
            Self::Stashes => tr!("panels-stashes"),
            Self::Patches => tr!("panels-patches"),
            Self::PullRequests => tr!("panels-pull-requests"),
            Self::Issues => tr!("panels-issues"),
            Self::Teams => tr!("panels-teams-and-conflict-prevention"),
            Self::Tags => tr!("panels-tags"),
            Self::Submodules => tr!("panels-submodules"),
        }
    }

    fn focus(self) -> Option<FocusSection> {
        match self {
            Self::Local => Some(FocusSection::Local),
            Self::Remote => Some(FocusSection::Remote),
            Self::Worktrees => Some(FocusSection::Worktrees),
            _ => None,
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct SidebarLayout {
    order: Vec<SidebarSection>,
    hidden: Vec<SidebarSection>,
}

impl SidebarLayout {
    fn read(settings: &crate::settings::Store) -> Self {
        let mut saved: Self = settings.get("sidebarSectionLayout").unwrap_or_default();
        let mut order = Vec::with_capacity(SidebarSection::DEFAULTS.len());
        for section in saved.order.into_iter().chain(SidebarSection::DEFAULTS) {
            if !order.contains(&section) {
                order.push(section);
            }
        }
        saved.order = order;
        saved
    }

    fn visible(self, required: impl Fn(SidebarSection) -> bool) -> Vec<SidebarSection> {
        self.order.into_iter().filter(|section| !self.hidden.contains(section) || required(*section)).collect()
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum FocusSection {
    Local,
    Remote,
    Worktrees,
}

impl FocusSection {
    fn key(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Remote => "remote",
            Self::Worktrees => "worktrees",
        }
    }
}

// Section keys are stable across languages. A colon separates a remote name (which
// can contain slashes) from a folder path, since Git ref names cannot contain it.
struct SidebarExpansion<'a> {
    saved: Option<&'a serde_json::Map<String, serde_json::Value>>,
    filtering: bool,
    focus: Option<FocusSection>,
    conflicts: bool,
    change: Option<(String, Option<bool>)>,
}

impl<'a> SidebarExpansion<'a> {
    fn read(settings: &'a crate::settings::Store, path: &str, filtering: bool, focus: Option<FocusSection>, conflicts: bool) -> Self {
        let saved = settings.sidebar_expansion(path);
        Self { saved, filtering, focus, conflicts, change: None }
    }

    fn section(&self, key: &str) -> bool {
        if let Some(section) = self.focus {
            return section.key() == key;
        }
        self.filtering || self.saved.and_then(|s| s.get(key)?.as_bool()).unwrap_or(key == "teams" && self.conflicts)
    }

    fn toggle_section(&mut self, key: &str) {
        if !self.filtering && self.focus.is_none() {
            self.change = Some((key.to_owned(), Some(!self.section(key))));
        }
    }

    fn expanded(&self, key: &str) -> bool {
        self.filtering || self.saved.and_then(|s| s.get(key)?.as_bool()).unwrap_or(true)
    }

    fn toggle_tree(&mut self, key: &str) {
        if !self.filtering {
            // Remotes and folders default to expanded. Keep only collapsed ones.
            self.change = Some((key.to_owned(), self.expanded(key).then_some(false)));
        }
    }

    fn save(self, profile: &str, path: String, later: &mut Vec<Later>) {
        if let Some((key, value)) = self.change {
            let profile = profile.to_owned();
            later.push(Box::new(move |app| app.settings.set_sidebar_expansion(profile, path, key, value)));
        }
    }
}

fn section_contents(ui: &mut Ui, scope: FocusSection, focus: Option<FocusSection>, height: f32, add: impl FnOnce(&mut Ui)) {
    if focus == Some(scope) {
        egui::ScrollArea::vertical().id_salt(("focused-sidebar", scope)).max_height(height).auto_shrink([false, true]).show(ui, add);
    } else {
        add(ui);
    }
}

impl App {
    fn visible_sidebar_sections(&self, tab: Option<u64>, repo: Option<&RepoTab>) -> Vec<SidebarSection> {
        let hosted = tab.and_then(|tab| self.hosted.get(&tab));
        SidebarLayout::read(&self.settings).visible(|section| match section {
            SidebarSection::Teams => repo.is_some_and(|repo| repo.side.conflict_count() > 0),
            SidebarSection::PullRequests => hosted.is_some_and(|hosted| hosted.prs.error.is_some()),
            SidebarSection::Issues => hosted.is_some_and(|hosted| hosted.issues.error.is_some()),
            _ => false,
        })
    }

    pub(super) fn sidebar_layout_dialog(&mut self) {
        use super::dialogs::{Body, Dialog};
        self.dialog = Some(Dialog::new(tr!("panels-sidebar-sections"), Body::Custom(Box::new(|app, ui| {
            let mut layout = SidebarLayout::read(&app.settings);
            let mut changed = false;
            let mut reorder = None;
            ui.label(egui::RichText::new(tr!("panels-choose-which-sections-appear-and-set")).size(text::SMALL).color(p().fg2));
            ui.add_space(crate::app::theme::space::SM);
            for (index, section) in layout.order.iter().copied().enumerate() {
                ui.horizontal(|ui| {
                    let mut visible = !layout.hidden.contains(&section);
                    if widgets::checkbox(ui, &mut visible, section.label(), crate::app::theme::text::BODY).clicked() {
                        if visible { layout.hidden.retain(|entry| *entry != section); }
                        else { layout.hidden.push(section); }
                        changed = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (icon, next, direction) in [
                            (Icon::ArrowDown, (index + 1 < layout.order.len()).then_some(index + 1), "down"),
                            (Icon::ArrowUp, index.checked_sub(1), "up"),
                        ] {
                            let label = tr!("panels-move-section", section = section.label(), direction = direction);
                            if ui.add_enabled_ui(next.is_some(), |ui| widgets::icon_button(ui, icon, 13.0, &label)).inner.clicked() {
                                reorder = next.map(|next| (index, next));
                            }
                        }
                    });
                });
                ui.add_space(crate::app::theme::space::XS);
            }
            if let Some((index, next)) = reorder {
                layout.order.swap(index, next);
                changed = true;
            }
            ui.add_space(crate::app::theme::space::SM);
            if widgets::small(ui, Kind::Default, tr!("panels-reset-to-default")).clicked() {
                layout = SidebarLayout::default();
                changed = true;
            }
            if changed {
                app.settings.set("sidebarSectionLayout", layout);
            }
            false
        }))).width(450.0).cancel_label(tr!("panels-done")));
    }

    /// Read the side sections' data again after the repository changed.
    pub(crate) fn want_side(&mut self, tab: u64) {
        let detect = self.settings.flag("conflictDetection", true);
        let Some(r) = self.repo(tab) else { return };
        if r.view.is_none() {
            return;
        }
        let generation = r.generation;
        let path = r.path.clone();
        let detect = detect && self.repo_pref(&path, "conflictDetection").and_then(|v| v.as_bool()).unwrap_or(true);
        // Conflict Prevention's base branches and excluded branches for this repository, one pattern per line.
        let lines = |key: &str| -> Vec<String> { self.repo_pref(&path, key).and_then(|v| v.as_str().map(|s| s.lines().map(str::to_owned).collect())).unwrap_or_default() };
        let request = SideRequest { generation, detect, base: lines("baseBranches"), excluded: lines("excludedBranches") };
        let Some(r) = self.repo_mut(tab) else { return };
        if r.side.request.as_ref() == Some(&request) {
            return;
        }
        r.side.request = Some(request.clone());
        r.side.conflicts = None;
        self.spawn(move || {
            let dir = std::path::Path::new(&path);
            let conflicts = request.detect.then(|| {
                let check = gitcraft_core::extras::conflict_check_with(dir, &request.base, &request.excluded);
                (check, chrono::Local::now().timestamp())
            });
            let remotes = gitcraft_core::manage::remotes(dir);
            let issue_base = remotes.iter().find(|r| r.name == "origin").or_else(|| (remotes.len() == 1).then(|| &remotes[0]))
                .and_then(|remote| super::weblinks::issue_base(if remote.fetch_url.is_empty() { &remote.push_url } else { &remote.fetch_url }));
            let side = SideData {
                request: Some(request),
                issue_base,
                remotes,
                gitflow: Some(gitcraft_core::manage::gitflow_config(dir)),
                lfs: Some(gitcraft_core::manage::lfs_info(dir)),
                locks: None,
                locks_loading: false,
                submodules: Some(gitcraft_core::manage::submodules(dir)),
                conflicts,
            };
            super::Msg::Side { tab, side: Box::new(side) }
        });
    }

    pub(crate) fn side_loaded(&mut self, tab: u64, side: SideData) {
        if let Some(r) = self.repo_mut(tab)
            && side.request.as_ref().is_some_and(|request| request.generation == r.generation)
            && r.side.request == side.request
        {
            let (locks, loading) = (r.side.locks.take(), r.side.locks_loading);
            r.side = side;
            r.side.locks = locks;
            r.side.locks_loading = loading;
        }
    }

    pub(crate) fn left_panel(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, later: &mut Vec<Later>) {
        let c = p();
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, CornerRadius::ZERO, c.panel);
        let agents_on = self.settings.flag("showAgentsView", true);
        let view = self.settings.string("leftView", "list");
        // Collapse button and the List / Agents switch.
        ui.add_space(crate::app::theme::space::MD);
        ui.horizontal(|ui| {
            ui.set_height(34.0);
            ui.add_space(crate::app::theme::space::MD);
            let (b, _) = ui.allocate_exact_size(Vec2::splat(17.0), Sense::hover());
            let resp = widgets::clickable(ui, b, ui.auto_id_with("collapse_left"), egui::Role::Button, tr!("panels-collapse-panel-ctrl-j"), CornerRadius::same(super::theme::radius::LG));
            ui.painter().circle_filled(b.center(), 8.5, if resp.hovered() { c.white(1.0) } else { c.white(0.85) });
            icons::paint(ui, b, Icon::ChevronLeft, 13.0, c.panel);
            if resp.tip(tr!("panels-collapse-panel-ctrl-j")).clicked() {
                later.push(Box::new(|app| app.settings.set("showLeft", false)));
            }
            ui.add_space(crate::app::theme::space::SM);
            let w = ui.available_width() - 11.0;
            let parts: Vec<(&str, Icon, &str)> = if agents_on { vec![("list", Icon::List, tr!("panels-list")), ("agents", Icon::Bot, tr!("panels-agents"))] } else { vec![("list", Icon::List, tr!("panels-list"))] };
            let items: Vec<(Option<Icon>, &str)> = parts.iter().map(|(_, icon, label)| (Some(*icon), *label)).collect();
            let selected = parts.iter().position(|(id, ..)| view == *id).filter(|_| agents_on).unwrap_or(0);
            if let Some(i) = widgets::segmented(ui, ui.scope_id().with("leftview"), Some(w), super::theme::size::CONTROL_SM, &items, selected) {
                let id = parts[i].0.to_string();
                later.push(Box::new(move |app| app.settings.set("leftView", id)));
            }
        });
        if view == "agents" && agents_on {
            return self.agents_view(ui, tab, r, later);
        }
        let Some(v) = r.view.as_ref() else {
            ui.add_space(20.0);
            ui.label(egui::RichText::new(tr!("panels-loading")).size(text::SMALL).color(c.fg3));
            return;
        };
        let path = v.path.clone();
        let remote_urls: std::collections::HashMap<String, String> = r.side.remotes.iter().map(|rem| {
            let url = if rem.fetch_url.is_empty() { rem.push_url.clone() } else { rem.fetch_url.clone() };
            (rem.name.clone(), url)
        }).collect();
        let avatars_on = !self.settings.flag("authorInitials", false);
        let gitlab_host = gitcraft_core::hosting::config().gitlab_host;
        let hidden = self.hidden_refs(&path);
        let solo = self.solo_refs(&path);
        let viewing = if solo.is_empty() { v.data.refs.iter().filter(|r| r.kind != RefKind::Tag && !hidden.contains(&r.full)).count() } else { solo.len() };
        ui.add_space(crate::app::theme::space::SM);
        ui.horizontal(|ui| {
            ui.add_space(crate::app::theme::space::LG);
            ui.label(egui::RichText::new(tr!("panels-viewing")).size(text::BODY).color(c.fg));
            ui.label(egui::RichText::new(viewing.to_string()).font(crate::app::fonts::semibold(text::BODY)).color(c.link));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(crate::app::theme::space::SM);
                if widgets::icon_button(ui, Icon::Settings2, 14.0, tr!("panels-customize-sidebar-sections")).clicked() {
                    later.push(Box::new(App::sidebar_layout_dialog));
                }
            });
        });
        ui.add_space(crate::app::theme::space::SM);
        // Filter (Ctrl+Alt+F).
        let filter_id = ui.scope_id().with(("left_filter", tab));
        let mut filter: String = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.add_space(crate::app::theme::space::SM);
            let w = ui.available_width() - 9.0;
            let (fr, _) = ui.allocate_exact_size(vec2(w, super::theme::size::CONTROL_SM), Sense::hover());
            let id = ui.scope_id().with(("left_filter_edit", tab));
            let focused = ui.memory(|m| m.has_focus(id));
            super::widgets::paint_field_frame(ui.painter(), fr, focused, ui.rect_contains_pointer(fr));
            icons::paint(ui, Rect::from_min_size(pos2(fr.right() - 19.0, fr.center().y - 7.0), Vec2::splat(14.0)), Icon::Search, 14.0, c.white(0.7));
            let resp = ui.put(
                Rect::from_min_max(fr.min + vec2(5.0, 0.0), pos2(fr.right() - 22.0, fr.bottom())),
                egui::TextEdit::singleline(&mut filter).id(id).frame(egui::Frame::NONE).font(FontId::proportional(text::SMALL)).hint_text(egui::RichText::new(tr!("panels-filter-ctrl-alt-f")).color(c.fg3)).align(Align2::LEFT_CENTER),
            );
            if self.focus_left_filter.get() {
                resp.request_focus();
                self.focus_left_filter.set(false);
            }
            if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                filter.clear();
                resp.surrender_focus();
            }
        });
        ui.data_mut(|d| d.insert_temp(filter_id, filter.clone()));
        ui.add_space(crate::app::theme::space::MD);
        let f = filter.trim().to_lowercase();
        let matches = |n: &str| f.is_empty() || n.to_lowercase().contains(&f);
        let focus_id = ui.scope_id().with(("left_focus", tab));
        let selection_id = ui.scope_id().with(("left_selection", tab));
        let mut selected_row: Option<egui::Id> = ui.data(|data| data.get_temp(selection_id));
        let sections = self.visible_sidebar_sections(Some(tab), Some(r));
        let focus: Option<FocusSection> = ui.data(|d| d.get_temp(focus_id))
            .filter(|focus| sections.iter().any(|section| section.focus() == Some(*focus)));
        let mut next_focus = focus;
        let conflict_count = r.side.conflict_count();
        let mut expansion = SidebarExpansion::read(&self.settings, &path, !f.is_empty(), focus, conflict_count > 0);
        let mut toggled = None;
        let locals: Vec<&GitRef> = v.data.refs.iter().filter(|r| r.kind == RefKind::Local && matches(&r.name)).collect();
        let remotes: Vec<&GitRef> = v.data.refs.iter().filter(|r| r.kind == RefKind::Remote && matches(&r.name)).collect();
        let mut tags: Vec<&GitRef> = v.data.refs.iter().filter(|r| r.kind == RefKind::Tag && matches(&r.name)).collect();
        tags.sort_by(|a, b| natural_cmp(&b.name, &a.name));
        let stashes: Vec<_> = v.data.stashes.iter().filter(|s| matches(&s.message)).collect();
        let worktrees: Vec<_> = v.data.worktrees.iter().filter(|w| matches(&w.path) || matches(&w.branch)).collect();
        let mut by_remote: Vec<(String, Vec<&GitRef>)> = Vec::new();
        for rr in &remotes {
            let (name, _) = ctxmenu::split_remote(v, &rr.name).unwrap_or_else(|| (rr.name.split('/').next().unwrap_or("").to_owned(), String::new()));
            match by_remote.iter_mut().find(|(n, _)| *n == name) {
                Some((_, list)) => list.push(rr),
                None => by_remote.push((name, vec![rr])),
            }
        }
        if f.is_empty() {
            for rem in &v.data.remotes {
                if !by_remote.iter().any(|(n, _)| n == rem) {
                    by_remote.push((rem.clone(), Vec::new()));
                }
            }
        }
        let mut select_sha: Option<String> = None;
        let header_count = sections.iter().filter(|section| match section {
            SidebarSection::Gitflow => r.side.gitflow.as_ref().is_some_and(|g| g.initialized),
            SidebarSection::Lfs => r.side.lfs.as_ref().is_some_and(|l| l.available && (l.enabled || !l.patterns.is_empty())),
            SidebarSection::Stashes => !v.data.stashes.is_empty(),
            SidebarSection::Tags => !tags.is_empty(),
            SidebarSection::Submodules => !v.data.submodules.is_empty(),
            _ => true,
        }).count();
        let focus_height = (ui.available_height() - header_count as f32 * 30.0 - 20.0).max(64.0);
        egui::ScrollArea::vertical().id_salt(("left", tab, focus)).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let head = v.data.head_branch.clone();
            for sidebar in sections {
                match sidebar {
                    SidebarSection::Local => {
                        let local_full: Vec<GitRef> = locals.iter().map(|r| (*r).clone()).collect();
                        let resp = section_inner(ui, tr!("panels-local-heading"), Icon::Laptop, Some(locals.len()), expansion.section("local"), None, Some((Icon::Brush, tr!("panels-clean-up-local-branches"))), &mut |_| later.push(Box::new(move |app| app.cleanup_dialog(tab))), Some(focus == Some(FocusSection::Local)));
                        if resp.2 {
                            next_focus = (focus != Some(FocusSection::Local)).then_some(FocusSection::Local);
                        }
                        if resp.0 {
                            toggled = Some("local");
                        }
                        self.hide_all_menu(&resp.1, tab, v, &local_full, "local", later);
                        if expansion.section("local") {
                            let tree = BranchFolder::from_refs(locals.iter().map(|r| (r.name.as_str(), *r)));
                            section_contents(ui, FocusSection::Local, focus, focus_height, |ui| {
                                ui.push_id("local_branches", |ui| {
                                    tree.draw(ui, 1, &mut expansion, &mut String::from("local:"), &mut |ui, depth, label, branch| {
                                        self.branch_row(ui, tab, v, branch, depth, label, &hidden, &solo, head.as_deref(), later, &mut select_sha, &mut selected_row);
                                    });
                                });
                            });
                            ui.add_space(crate::app::theme::space::XS);
                        }
                    }
                    SidebarSection::Remote => {
                        let remote_full: Vec<GitRef> = by_remote.iter().flat_map(|(_, l)| l.iter().map(|r| (*r).clone())).collect();
                        let resp = section_inner(ui, tr!("panels-remote-heading"), Icon::Cloud, Some(remotes.len()), expansion.section("remote"), None, Some((Icon::Plus, tr!("panels-add-a-remote"))), &mut |_| later.push(Box::new(move |app| app.add_remote(tab))), Some(focus == Some(FocusSection::Remote)));
                        if resp.2 {
                            next_focus = (focus != Some(FocusSection::Remote)).then_some(FocusSection::Remote);
                        }
                        if resp.0 {
                            toggled = Some("remote");
                        }
                        self.hide_all_menu(&resp.1, tab, v, &remote_full, "remote", later);
                        if expansion.section("remote") {
                            section_contents(ui, FocusSection::Remote, focus, focus_height, |ui| for (rem, refs) in &by_remote {
                                let mut key = format!("remote:{rem}");
                                let open = expansion.expanded(&key);
                                let remote_url = remote_urls.get(rem).map(String::as_str).unwrap_or("");
                                let parsed = gitcraft_core::hosting::parse_remote(remote_url, &gitlab_host);
                                let icon = match parsed.as_ref().map(|r| &r.provider) {
                                    Some(gitcraft_core::hosting::Provider::Github) => Icon::Github,
                                    Some(gitcraft_core::hosting::Provider::Gitlab) => Icon::Gitlab,
                                    _ => Icon::Cloud,
                                };
                                let picture = if avatars_on { parsed.as_ref().and_then(|remote| super::avatars::repository_texture(ui.ctx(), remote)) } else { None };
                                let rr = remote_row(ui, 1, open, rem, icon, picture.as_ref());
                                if rr.clicked() {
                                    expansion.toggle_tree(&key);
                                }
                                let (rem2, refs2): (String, Vec<GitRef>) = (rem.clone(), refs.iter().map(|r| (*r).clone()).collect());
                                ctxmenu::attach_row(ui, &rr, false, later, || {
                                    let mut items = vec![
                                        item(tr!("panels-fetch", remote = rem2), ctxmenu::act(tab, Action::FetchRemote { remote: rem2.clone() })),
                                        {
                                            let r = rem2.clone();
                                            item(tr!("panels-remote-details-for", remote = rem2), move |app| app.open_remote_details(tab, r))
                                        },
                                        {
                                            let r = rem2.clone();
                                            item(tr!("panels-open-remote", remote = rem2), move |app| app.open_web_link(tab, &r, &super::weblinks::Target::Repo))
                                        },
                                        Entry::Separator,
                                    ];
                                    items.extend(self.hide_all_entries(tab, v, &refs2, (tr!("panels-hide-all-remote-branches", remote = rem2), tr!("panels-show-all-remote-branches", remote = rem2))));
                                    items.push(Entry::Separator);
                                    let r = rem2.clone();
                                    items.push(ctxmenu::danger(tr!("panels-remove", remote = rem2), move |app| app.remove_remote(tab, &r)));
                                    items
                                });
                                if open {
                                    let prefix = format!("{rem}/");
                                    let tree = BranchFolder::from_refs(refs.iter().map(|r| (r.name.strip_prefix(&prefix).unwrap_or(&r.name), *r)));
                                    ui.push_id(("remote_branches", rem), |ui| {
                                        key.push(':');
                                        tree.draw(ui, 2, &mut expansion, &mut key, &mut |ui, depth, label, branch| {
                                            self.branch_row(ui, tab, v, branch, depth, label, &hidden, &solo, head.as_deref(), later, &mut select_sha, &mut selected_row);
                                        });
                                    });
                                }
                            });
                            ui.add_space(crate::app::theme::space::XS);
                        }
                    }
                    SidebarSection::Worktrees => {
                        let resp = section_inner(ui, tr!("panels-worktrees-heading"), Icon::Network, Some(worktrees.len()), expansion.section("worktrees"), None, Some((Icon::Plus, tr!("panels-add-a-new-worktree"))), &mut |_| later.push(Box::new(move |app| app.add_worktree(tab, None))), Some(focus == Some(FocusSection::Worktrees)));
                        if resp.2 {
                            next_focus = (focus != Some(FocusSection::Worktrees)).then_some(FocusSection::Worktrees);
                        }
                        if resp.0 {
                            toggled = Some("worktrees");
                        }
                        if expansion.section("worktrees") {
                            let main = v.data.worktrees.first().map(|w| w.path.clone());
                            section_contents(ui, FocusSection::Worktrees, focus, focus_height, |ui| for w in &worktrees {
                                let is_main = Some(&w.path) == main.as_ref();
                                let label = if w.branch.is_empty() { w.path.clone() } else { w.branch.clone() };
                                let note = if is_main { tr!("panels-main-worktree").to_owned() } else { w.path.clone() };
                                let id = egui::Id::unique(("worktree", &w.path));
                                let selected = selected_row == Some(id);
                                let rr = selectable_row(ui, 1, if is_main { Icon::Check } else { Icon::Folder }, &label, Some(&note), false, is_main.then_some(GOOD), selected).tip(&w.path);
                                if rr.clicked() {
                                    selected_row = Some(id);
                                }
                                if rr.double_clicked() {
                                    let p2 = w.path.clone();
                                    later.push(Box::new(move |app| app.open_repo(&p2)));
                                }
                                let (wp, locked, wb) = (w.path.clone(), w.locked, w.branch.clone());
                                ctxmenu::attach_row(ui, &rr, is_main || selected, later, || {
                                    let p1 = wp.clone();
                                    let mut items = vec![item(tr!("panels-open-worktree"), move |app| app.open_repo(&p1))];
                                    if !is_main {
                                        let p2 = wp.clone();
                                        items.push(if locked { item(tr!("panels-unlock-worktree"), ctxmenu::act(tab, Action::WorktreeUnlock { path: p2 })) } else { item(tr!("panels-lock-worktree"), move |app| app.lock_worktree(tab, &p2)) });
                                        items.push(Entry::Separator);
                                        let p3 = wp.clone();
                                        items.push(ctxmenu::off(ctxmenu::danger(tr!("panels-remove-worktree"), move |app| app.remove_worktree(tab, &p3)), !locked));
                                        if !wb.is_empty() {
                                            let (p4, b4) = (wp.clone(), wb.clone());
                                            items.push(ctxmenu::off(ctxmenu::danger(tr!("panels-remove-worktree-and-delete-branch"), move |app| app.remove_worktree_and_branch(tab, &p4, &b4)), !locked));
                                        }
                                    }
                                    items
                                });
                            });
                            ui.add_space(crate::app::theme::space::XS);
                        }
                    }
                    SidebarSection::Gitflow => {
                        if let Some(gf) = r.side.gitflow.as_ref().filter(|g| g.initialized) {
                            let resp = section(ui, "GITFLOW", Icon::GitFork, None, expansion.section("gitflow"), Some((Icon::Plus, tr!("panels-gitflow-settings"))), &mut |_| later.push(Box::new(move |app| app.init_gitflow(tab))));
                            if resp.0 {
                                toggled = Some("gitflow");
                            }
                            if expansion.section("gitflow") {
                                for (kind, label) in [("feature", tr!("panels-start-feature")), ("release", tr!("panels-start-release")), ("hotfix", tr!("panels-start-hotfix"))] {
                                    if action_row(ui, 1, Icon::Plus, label).clicked() {
                                        later.push(Box::new(move |app| app.start_gitflow(tab, kind)));
                                    }
                                }
                                ui.add_space(crate::app::theme::space::XS);
                                for (kind, prefix) in [("feature", gf.feature.clone()), ("release", gf.release.clone()), ("hotfix", gf.hotfix.clone())] {
                                    if prefix.is_empty() {
                                        continue;
                                    }
                                    for rr in locals.iter().filter(|r| r.name.starts_with(&prefix)) {
                                        let resp = row(ui, 1, Icon::GitFork, &rr.name, None, false, None).tip(tr!("panels-right-click-to-finish-gitflow", kind = kind));
                                        let name = rr.name[prefix.len()..].to_owned();
                                        let full = rr.name.clone();
                                        ctxmenu::attach_row(ui, &resp, false, later, || vec![item(tr!("panels-finish", branch = full), move |app| app.finish_gitflow(tab, kind, &name))]);
                                    }
                                }
                            }
                        }
                    }
                    SidebarSection::Lfs => {
                        if let Some(lfs) = r.side.lfs.as_ref().filter(|l| l.available && (l.enabled || !l.patterns.is_empty())) {
                            let resp = section(ui, "LFS", Icon::Package, Some(lfs.patterns.len()), expansion.section("lfs"), None, &mut |_| {});
                            if resp.0 {
                                toggled = Some("lfs");
                                if !expansion.section("lfs") {
                                    later.push(Box::new(move |app| app.want_lfs_locks(tab)));
                                }
                            }
                            if expansion.section("lfs") {
                                if f.is_empty() && r.side.locks.is_none() && !r.side.locks_loading {
                                    later.push(Box::new(move |app| app.want_lfs_locks(tab)));
                                }
                                for pat in &lfs.patterns {
                                    let resp = row(ui, 1, Icon::Package, pat, None, false, None);
                                    let p2 = pat.clone();
                                    ctxmenu::attach_row(ui, &resp, false, later, || vec![item(tr!("panels-stop-tracking", pattern = p2), ctxmenu::act(tab, Action::LfsUntrack { pattern: p2.clone() }))]);
                                }
                                match &r.side.locks {
                                    Some(Ok(locks)) => {
                                        for l in locks {
                                            let who = if l.ours { tr!("panels-you").to_owned() } else if l.owner.is_empty() { tr!("panels-another-user").into() } else { l.owner.clone() };
                                            let resp = row(ui, 1, Icon::Lock, &l.path, Some(&who), false, Some(WARN)).tip(tr!("panels-locked-by", owner = l.owner));
                                            let (lp, ours) = (l.path.clone(), l.ours);
                                            ctxmenu::attach_row(ui, &resp, false, later, || {
                                                if ours {
                                                    vec![item(tr!("panels-unlock", file = lp), ctxmenu::act(tab, Action::LfsUnlock { path: lp.clone(), force: false }))]
                                                } else {
                                                    let lp2 = lp.clone();
                                                    vec![ctxmenu::danger(tr!("panels-force-unlock"), move |app| app.confirm_act(tab, tr!("panels-force-unlock-this-file"), &tr!("panels-remove-the-git-lfs-lock-on", file = lp2), tr!("panels-force-unlock-2"), Action::LfsUnlock { path: lp2.clone(), force: true }))]
                                                }
                                            });
                                        }
                                    }
                                    Some(Err(_)) => note(ui, tr!("panels-could-not-verify-git-lfs-locks")),
                                    None => {}
                                }
                                if lfs.patterns.is_empty() {
                                    note(ui, tr!("panels-no-patterns-tracked-yet-right-click"));
                                }
                            }
                        }
                    }
                    SidebarSection::Stashes => {
                        if !v.data.stashes.is_empty() {
                            let resp = section(ui, tr!("panels-stashes-heading"), Icon::Archive, Some(stashes.len()), expansion.section("stashes"), None, &mut |_| {});
                            if resp.0 {
                                toggled = Some("stashes");
                            }
                            if expansion.section("stashes") {
                                for st in &stashes {
                                    let id = egui::Id::unique(("stash", &st.sha, st.index));
                                    let selected = selected_row == Some(id);
                                    let resp = selectable_row(ui, 1, Icon::Archive, st.display_message(), None, false, None, selected).tip(&st.message);
                                    if resp.clicked() {
                                        selected_row = Some(id);
                                        select_sha = Some(st.sha.clone());
                                    }
                                    if resp.double_clicked() {
                                        let (i, s) = (st.index, st.sha.clone());
                                        later.push(Box::new(move |app| app.act(tab, Action::StashApply { index: i, expected: Some(s), without_index: false })));
                                    }
                                    let st2 = (*st).clone();
                                    ctxmenu::attach_row(ui, &resp, selected, later, || self.stash_menu(tab, &st2));
                                }
                            }
                        }
                    }
                    SidebarSection::Patches => {
                        let resp = section(ui, tr!("panels-patches-heading"), Icon::CloudCog, None, expansion.section("patches"), None, &mut |_| {});
                        if resp.0 {
                            toggled = Some("patches");
                        }
                        if expansion.section("patches") {
                            if action_row(ui, 1, Icon::FileDown, tr!("panels-save-uncommitted-changes-as-a-patch")).clicked() {
                                let name = super::patches::patch_name(v.data.head_branch.as_deref().unwrap_or("changes"));
                                later.push(Box::new(move |app| app.save_patch(tab, Vec::new(), &name)));
                            }
                            if action_row(ui, 1, Icon::FileUp, tr!("panels-apply-a-patch-file")).clicked() {
                                later.push(Box::new(move |app| app.apply_patch(tab)));
                            }
                            if action_row(ui, 1, Icon::Lock, tr!("panels-share-a-private-patch")).clicked() {
                                let name = super::patches::patch_name(v.data.head_branch.as_deref().unwrap_or("changes"));
                                later.push(Box::new(move |app| app.share_private_patch(tab, Vec::new(), &name)));
                            }
                            ui.add_space(crate::app::theme::space::XS);
                        }
                    }
                    SidebarSection::PullRequests | SidebarSection::Issues => {
                        let issues = sidebar == SidebarSection::Issues;
                        let key = if issues { "issues" } else { "prs" };
                        if self.hosted_section(issues, ui, tab, r, expansion.section(key), &f, later) {
                            toggled = Some(key);
                        }
                    }
                    SidebarSection::Teams => {
                        let teams_open = expansion.section("teams");
                        let resp = section(ui, tr!("panels-teams-heading"), Icon::Users, (conflict_count > 0).then_some(conflict_count), teams_open, None, &mut |_| {});
                        if resp.0 {
                            toggled = Some("teams");
                        }
                        if teams_open {
                            match &r.side.conflicts {
                                None => {
                                    // Off for this repository, or the check hasn't finished yet.
                                    let detecting = self.settings.flag("conflictDetection", true) && self.repo_pref(&r.path, "conflictDetection").and_then(|v| v.as_bool()).unwrap_or(true);
                                    note(ui, if detecting { tr!("panels-checking-for-conflicts") } else { tr!("panels-conflict-prevention-is-off-for-this") });
                                }
                                Some((check, checked_at)) => {
                                    if !check.target.is_empty() {
                                        note(ui, &tr!("panels-merge-target", target = check.target));
                                        let date_format = self.settings.string("dateTimeFormat", "MM/DD/YYYY @ h:mm A");
                                        note(ui, &tr!("panels-last-checked", time = widgets::format_date(*checked_at, &date_format)));
                                    }
                                    if let Some(reason) = check.note.as_deref() {
                                        note(ui, reason);
                                    } else if conflict_count == 0 {
                                        note(ui, tr!("panels-no-conflicts-in-the-committed-changes"));
                                    } else {
                                        note(ui, tr!("panels-potential-conflicts-in-committed-changes-pick"));
                                        if let Some([head, target]) = &check.revisions {
                                            for file in &check.files {
                                                let resp = row(ui, 1, Icon::TriangleAlert, file, Some(tr!("panels-compare")), false, Some(WARN))
                                                    .tip(tr!("panels-compare-with", file = file, target = check.target));
                                                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("panels-compare-2", file = file)));
                                                if resp.clicked() {
                                                    let diff = DiffTarget { source: DiffSource::Range(head.clone(), target.clone()), file: file.clone(), untracked: false, parent: None };
                                                    later.push(Box::new(move |app| {
                                                        if let Some(repo) = app.repo_mut(tab) {
                                                            repo.ui.history = None;
                                                            repo.ui.pr = None;
                                                            repo.ui.issue = None;
                                                            repo.ui.conflict = None;
                                                            repo.ui.diff = Some(diff.clone());
                                                        }
                                                    }));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    SidebarSection::Tags => {
                        if !tags.is_empty() {
                            let tag_full: Vec<GitRef> = tags.iter().filter(|r| v.data.points_to_commit(r)).map(|r| (*r).clone()).collect();
                            let resp = section(ui, tr!("panels-tags-heading"), Icon::Tag, Some(tags.len()), expansion.section("tags"), None, &mut |_| {});
                            if resp.0 {
                                toggled = Some("tags");
                            }
                            if !tag_full.is_empty() {
                                self.hide_all_menu(&resp.1, tab, v, &tag_full, "tag", later);
                            }
                            if expansion.section("tags") {
                                for t in &tags {
                                    let id = egui::Id::unique(("ref", &t.full));
                                    let selected = selected_row == Some(id);
                                    use gitcraft_core::git::TagTarget;
                                    let tag = v.data.tags.get(&t.full);
                                    let target = match tag.map(|tag| tag.target) {
                                        Some(TagTarget::Tree) => Some(tr!("panels-tag-target-tree")),
                                        Some(TagTarget::Blob) => Some(tr!("panels-tag-target-file")),
                                        Some(TagTarget::Unknown) => Some(tr!("panels-tag-target-unknown")),
                                        _ => None,
                                    };
                                    let resp = selectable_row(ui, 1, Icon::Tag, &t.name, target, false, None, selected);
                                    let resp = if resp.hovered()
                                        && let Some(tag) = tag.filter(|tag| tag.object_id != t.sha)
                                        && let Some(note) = tag_annotation(ui.ctx(), &v.path, &tag.object_id)
                                    { resp.tip(note) } else { resp };
                                    if resp.clicked() {
                                        selected_row = Some(id);
                                        if v.data.points_to_commit(t) { select_sha = Some(t.sha.clone()); }
                                    }
                                    let t2 = (*t).clone();
                                    ctxmenu::attach_row(ui, &resp, selected, later, || self.branch_menu(tab, v, &t2));
                                }
                            }
                        }
                    }
                    SidebarSection::Submodules => {
                        if !v.data.submodules.is_empty() {
                            let resp = section(ui, tr!("panels-submodules-heading"), Icon::Package, Some(v.data.submodules.len()), expansion.section("submodules"), Some((Icon::Plus, tr!("panels-add-submodule"))), &mut |_| later.push(Box::new(move |app| app.add_submodule(tab))));
                            if resp.0 {
                                toggled = Some("submodules");
                            }
                            if expansion.section("submodules") {
                                let list: Vec<gitcraft_core::manage::Submodule> = r.side.submodules.clone().unwrap_or_else(|| v.data.submodules.iter().map(|p| gitcraft_core::manage::Submodule { path: p.clone(), sha: String::new(), state: "in-sync".into(), url: String::new() }).collect());
                                for s in list {
                                    let (color, tip) = match s.state.as_str() {
                                        "in-sync" => (GOOD, tr!("panels-this-submodule-is-in-sync-with")),
                                        "out-of-sync" => (WARN, tr!("panels-this-submodule-is-out-of-sync")),
                                        "uninitialized" => (crate::app::theme::p().fg3, tr!("panels-your-submodule-directory-has-not-been")),
                                        _ => (super::theme::BAD, tr!("panels-this-submodule-has-a-conflict")),
                                    };
                                    let short: String = s.sha.chars().take(7).collect();
                                    let resp = row(ui, 1, Icon::Package, &s.path, (!short.is_empty()).then_some(short.as_str()), false, Some(color)).tip(format!("{}\n{tip}", s.url));
                                    let sub_path = join_sub(&v.path, &s.path);
                                    let uninit = s.state == "uninitialized";
                                    if resp.double_clicked() && !uninit {
                                        let sp = sub_path.clone();
                                        later.push(Box::new(move |app| app.open_repo(&sp)));
                                    }
                                    let p2 = s.path.clone();
                                    ctxmenu::attach_row(ui, &resp, false, later, || {
                                        let sp = sub_path.clone();
                                        let (p3, p4) = (p2.clone(), p2.clone());
                                        vec![
                                            {
                                                let path = p2.clone();
                                                item(tr!("panels-inspect-submodule"), move |app| app.inspect_submodule(tab, &path))
                                            },
                                            ctxmenu::off(item(tr!("panels-open-submodule", path = p2), move |app| app.open_repo(&sp)), !uninit),
                                            item(if uninit { tr!("panels-initialize", path = p2) } else { tr!("panels-update", path = p2) }, ctxmenu::act(tab, Action::SubmoduleUpdate { paths: vec![p3] })),
                                            Entry::Separator,
                                            ctxmenu::danger(tr!("panels-delete-this-submodule"), move |app| app.confirm_act(tab, tr!("panels-remove-this-submodule"), &tr!("panels-remove-local-changes-must-be-committed", path = p4), tr!("panels-remove-2"), Action::SubmoduleRemove { path: p4.clone() })),
                                        ]
                                    });
                                }
                            }
                        }
                    }
                }
            }
            ui.add_space(crate::app::theme::space::LG);
        });
        if let Some(key) = toggled {
            next_focus = None;
            expansion.toggle_section(key);
        }
        expansion.save(self.settings.active_profile_id(), path, later);
        ui.data_mut(|d| {
            if let Some(row) = selected_row {
                d.insert_temp(selection_id, row);
            }
            if let Some(next) = next_focus {
                d.insert_temp(focus_id, next);
            } else {
                d.remove::<FocusSection>(focus_id);
            }
        });
        if let Some(sha) = select_sha {
            r.ui.select(Selection::Commit(sha.clone()));
            r.ui.reveal_center = true;
            r.ui.reveal_more = r.ui.history_filter.is_none() && solo.is_empty()
                && (v.data.refs.iter().any(|reference| reference.sha == sha && !hidden.contains(&reference.full))
                    || v.data.stashes.iter().any(|stash| stash.sha == sha));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn branch_row(&self, ui: &mut Ui, tab: u64, v: &RepoView, r: &GitRef, indent: usize, label: &str, hidden: &[String], solo: &[String], head: Option<&str>, later: &mut Vec<Later>, select: &mut Option<String>, selected_row: &mut Option<egui::Id>) {
        let c = p();
        let is_head = r.kind == RefKind::Local && Some(r.name.as_str()) == head;
        let id = egui::Id::unique(("ref", &r.full));
        let selected = *selected_row == Some(id);
        let is_hidden = hidden.contains(&r.full);
        let width = ui.available_width();
        // Branches drag onto each other, or onto branch labels in the graph, for the same actions as there (see
        // `ref_dropped`): merge, rebase, fast-forward, push or start a pull request.
        let (rect, resp) = ui.allocate_exact_size(vec2(width, super::theme::size::ROW), Sense::click_and_drag());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, selected, label));
        if resp.drag_started() {
            resp.dnd_set_drag_payload(BranchDrag::new(tab, r));
        }
        let pill = rect.shrink2(vec2(4.0, 1.0));
        let corner = CornerRadius::same(super::theme::radius::MD);
        if is_head {
            ui.painter().rect_filled(pill, corner, GOOD.gamma_multiply(0.2));
        } else {
            widgets::sidebar_row_bg(ui, rect, selected, resp.hovered());
        }
        widgets::focus_ring(ui, &resp, rect.shrink2(vec2(6.0, 3.0)), CornerRadius::same(super::theme::radius::SM));
        if resp.dnd_hover_payload::<BranchDrag>().is_some_and(|source| source.accepts(tab, r)) {
            ui.painter().rect_stroke(pill, corner, Stroke::new(2.0, ACCENT), StrokeKind::Inside);
        }
        if let Some(source) = resp.dnd_release_payload::<BranchDrag>().filter(|source| source.accepts(tab, r)) {
            let target = r.clone();
            later.push(Box::new(move |app| app.branch_dragged(tab, &source, target)));
        }
        let mut x = rect.left() + child_indent(indent);
        let icon = if is_head { Icon::Check } else if r.kind == RefKind::Local { Icon::Laptop } else { Icon::Cloud };
        icons::paint(ui, Rect::from_min_size(pos2(x, rect.center().y - 6.5), Vec2::splat(13.0)), icon, 13.0, if is_head { GOOD } else { c.fg.gamma_multiply(0.6) });
        x += 20.0;
        let mut badges: Vec<String> = Vec::new();
        if solo.contains(&r.full) {
            badges.push("solo".into());
        }
        if r.ahead > 0 {
            badges.push(format!("{}↑", r.ahead));
        }
        if r.behind > 0 {
            badges.push(format!("{}↓", r.behind));
        }
        let badges_w: f32 = badges.iter().map(|b| widgets::badge_size(ui, b) + 4.0).sum();
        // Leave the eye and menu in place even when hovering reveals the eye.
        let available = rect.right() - x - 46.0 - 12.0 - badges_w;
        let gone = r.upstream_gone.then(|| widgets::badge_galley(ui, tr!("panels-upstream-gone"), widgets::Tone::Warn));
        let compact = gone.as_ref().is_some_and(|g| compact_upstream_badge(available, g.size().x));
        let gone_w = gone.as_ref().map_or(0.0, |g| if compact { 16.0 } else { widgets::badge_width(g) });
        let font = if is_head { super::fonts::semibold(text::BODY) } else { FontId::proportional(text::BODY) };
        let g = widgets::fit(ui, label, font, if is_head { c.white(1.0) } else { c.fg }, available - gone_w);
        ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g.clone(), c.fg);
        x += g.size().x + 6.0;
        if let Some(gone) = gone {
            if compact {
                let br = Rect::from_center_size(pos2(x + gone_w / 2.0, rect.center().y), vec2(gone_w, 15.0));
                icons::paint(ui, br, Icon::TriangleAlert, 14.0, WARN);
            } else {
                widgets::paint_badge(ui.painter(), pos2(x, rect.center().y), gone, widgets::Tone::Warn);
            }
            x += gone_w + 4.0;
        }
        for b in &badges {
            let br = widgets::paint_badge(ui.painter(), pos2(x, rect.center().y), widgets::badge_galley(ui, b, widgets::Tone::Neutral), widgets::Tone::Neutral);
            x += br.width() + 4.0;
        }
        // Hide / show in the graph, kept left of the actions button.
        let eye = Rect::from_min_size(pos2(rect.right() - 46.0, rect.center().y - 8.0), Vec2::splat(16.0));
        let eye_resp = widgets::clickable(ui, eye, ui.scope_id().with(("eye", &r.full)), egui::Role::Button, if is_hidden { tr!("panels-show-in-the-graph") } else { tr!("panels-hide-in-the-graph") }, CornerRadius::same(super::theme::radius::SM));
        if is_hidden || resp.hovered() || eye_resp.hovered() {
            icons::paint(ui, eye, if is_hidden { Icon::EyeOff } else { Icon::Eye }, 13.0, if is_hidden { WARN } else if eye_resp.hovered() { c.white(1.0) } else { c.fg2 });
        }
        if eye_resp.tip(if is_hidden { tr!("panels-show-in-the-graph") } else { tr!("panels-hide-in-the-graph") }).clicked() {
            let full = r.full.clone();
            later.push(Box::new(move |app| app.toggle_ref_list(tab, "hidden", &full)));
        } else if resp.clicked() {
            *selected_row = Some(id);
            *select = Some(r.sha.clone());
        }
        let resp = if r.upstream_gone {
            resp.tip(tr!("panels-the-upstream-branch-no-longer-exists", upstream = r.upstream))
        } else { resp.tip(if is_head {
            tr!("panels-checked-out")
        } else if r.kind == RefKind::Local && super::repo::other_worktree(v, &r.name).is_some() {
            tr!("panels-double-click-to-open-its-worktree")
        } else if r.kind == RefKind::Remote {
            tr!("panels-double-click-to-check-out-and")
        } else {
            tr!("panels-double-click-to-checkout")
        }) };
        if resp.double_clicked() && !is_head {
            let target = r.clone();
            later.push(Box::new(move |app| app.checkout_ref(tab, &target)));
        }
        let r2 = r.clone();
        ctxmenu::attach_row(ui, &resp, is_head || selected, later, || self.branch_menu(tab, v, &r2));
    }

    /// "Hide all …" and "Show all …" for `refs`, with those two labels.
    fn hide_all_entries(&self, tab: u64, v: &RepoView, refs: &[GitRef], (hide, show): (String, String)) -> Vec<Entry> {
        if refs.is_empty() {
            return Vec::new();
        }
        let hidden = self.hidden_refs(&v.path);
        let hideable: Vec<String> = refs.iter().filter(|r| !(r.kind == RefKind::Local && Some(&r.name) == v.data.head_branch.as_ref())).map(|r| r.full.clone()).collect();
        let fulls: Vec<String> = refs.iter().map(|r| r.full.clone()).collect();
        let all_hidden = hideable.iter().all(|f| hidden.contains(f));
        let any_hidden = fulls.iter().any(|f| hidden.contains(f));
        vec![
            ctxmenu::off(item(hide, move |app| app.set_hidden_many(tab, hideable, true)), !all_hidden),
            ctxmenu::off(item(show, move |app| app.set_hidden_many(tab, fulls, false)), any_hidden),
        ]
    }

    fn hide_all_menu(&self, resp: &egui::Response, tab: u64, v: &RepoView, refs: &[GitRef], what: &str, later: &mut Vec<Later>) {
        if refs.is_empty() {
            return;
        }
        ctxmenu::attach(resp, later, || self.hide_all_entries(tab, v, refs, (tr!("panels-hide-all", what = what), tr!("panels-show-all", what = what))));
    }

    pub(crate) fn want_lfs_locks(&mut self, tab: u64) {
        let Some(r) = self.repo_mut(tab) else { return };
        if r.side.locks_loading {
            return;
        }
        r.side.locks_loading = true;
        let path = r.path.clone();
        self.spawn(move || super::Msg::Locks { tab, result: gitcraft_core::manage::lfs_locks(std::path::Path::new(&path)) });
    }

    /// The left panel shrunk to icons with counts.
    pub(crate) fn left_strip(&self, ui: &mut Ui, tab: Option<u64>, r: Option<&RepoTab>, later: &mut Vec<Later>) {
        let c = p();
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, CornerRadius::ZERO, c.panel);
        ui.painter().line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        let v = r.and_then(|r| r.view.as_ref());
        let locals = v.map_or(0, |v| v.data.refs.iter().filter(|r| r.kind == RefKind::Local).count());
        let items = [
            (SidebarSection::Local, Icon::Laptop, tr!("panels-local"), Some(locals)),
            (SidebarSection::Remote, Icon::Cloud, tr!("panels-remote"), Some(v.map_or(0, |v| v.data.refs.iter().filter(|r| r.kind == RefKind::Remote).count()))),
            (SidebarSection::Worktrees, Icon::Network, tr!("panels-worktrees"), Some(v.map_or(0, |v| v.data.worktrees.len()))),
            // Patch files (export and apply), the full panel's PATCHES section; it has no count.
            (SidebarSection::Patches, Icon::CloudCog, tr!("panels-patches"), None),
            // The loaded pull requests, as the full panel counts them; none before they load.
            (SidebarSection::PullRequests, Icon::GitPullRequest, tr!("panels-pull-requests-2"), tab.and_then(|t| self.hosted.get(&t)).filter(|h| h.prs.started && !h.prs.loading).map(|h| h.prs.items.len())),
            (SidebarSection::Issues, Icon::CircleDot, tr!("panels-issues"), None),
            (SidebarSection::Teams, Icon::Users, tr!("panels-teams"), None),
        ];
        let mut y = rect.top() + 9.0;
        let b = Rect::from_center_size(pos2(rect.center().x, y + 8.5), Vec2::splat(17.0));
        let resp = widgets::clickable(ui, b, ui.scope_id().with("strip_expand"), egui::Role::Button, tr!("panels-expand-panel-ctrl-j"), CornerRadius::same(super::theme::radius::LG));
        ui.painter().circle_filled(b.center(), 8.5, if resp.hovered() { c.white(1.0) } else { c.white(0.85) });
        icons::paint(ui, b, Icon::ChevronsRight, 12.0, c.panel);
        let mut expand = resp.tip(tr!("panels-expand-panel-ctrl-j")).clicked();
        y += 17.0 + 8.0 + 3.0;
        for section in self.visible_sidebar_sections(tab, r) {
            let Some((_, icon, label, n)) = items.iter().copied().find(|item| item.0 == section) else { continue };
            let h = if n.is_some() { 32.0 } else { 23.0 };
            let ir = Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), h));
            let resp = ui.interact(ir, ui.scope_id().with(("strip", label)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
            widgets::focus_ring(ui, &resp, ir.shrink(2.0), CornerRadius::same(super::theme::radius::SM));
            let ink = if resp.hovered() { c.white(1.0) } else { c.white(0.7) };
            icons::paint(ui, Rect::from_center_size(pos2(ir.center().x, y + 4.0 + 7.5), Vec2::splat(15.0)), icon, 15.0, ink);
            if let Some(n) = n {
                ui.painter().text(pos2(ir.center().x, y + 4.0 + 15.0 + 6.0), Align2::CENTER_CENTER, n.to_string(), FontId::proportional(9.5), c.fg2);
            }
            if resp.tip(label).clicked() {
                expand = true;
            }
            y += h + 3.0;
        }
        if expand {
            later.push(Box::new(|app| {
                if app.settings.flag("showLeft", true) {
                    app.left_peek = true;
                } else {
                    app.settings.set("showLeft", true);
                }
            }));
        }
    }
}

/// Cache by immutable tag object, since names and even the peeled
/// commit can stay the same when an annotation changes.
pub(crate) fn tag_annotation(ctx: &egui::Context, repo: &str, object: &str) -> Option<String> {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    type Notes = Mutex<HashMap<(String, String), Option<Option<String>>>>;
    static NOTES: LazyLock<Notes> = LazyLock::new(Default::default);
    let key = (repo.to_owned(), object.to_owned());
    let mut notes = NOTES.lock().unwrap_or_else(|e| e.into_inner());
    match notes.get(&key) {
        Some(Some(note)) => return note.clone(),
        Some(None) => return None,
        None => {}
    }
    notes.insert(key.clone(), None);
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let out = gitcraft_core::git::run(std::path::Path::new(&key.0), &["cat-file", "tag", &key.1]);
        let note = out.stdout.split_once("\n\n").filter(|_| out.ok)
            .map(|(_, text)| text.trim().to_owned()).filter(|text| !text.is_empty());
        NOTES.lock().unwrap_or_else(|e| e.into_inner()).insert(key, Some(note));
        ctx.request_repaint();
    });
    None
}

pub(super) fn read_tag_annotation(repo: &str, full: &str) -> Option<String> {
    let out = gitcraft_core::git::run(std::path::Path::new(repo), &["for-each-ref", "--format=%(objecttype)%00%(contents)", full]);
    out.stdout.split_once('\0').filter(|(kind, _)| *kind == "tag").map(|(_, text)| text.trim().to_owned()).filter(|text| !text.is_empty())
}

#[derive(Default)]
struct BranchFolder<'a> {
    children: std::collections::BTreeMap<&'a str, BranchFolder<'a>>,
    branches: Vec<(&'a str, &'a GitRef)>,
}

impl<'a> BranchFolder<'a> {
    fn from_refs(refs: impl IntoIterator<Item = (&'a str, &'a GitRef)>) -> Self {
        let mut root = Self::default();
        for (path, branch) in refs {
            let mut parts = path.rsplitn(2, '/');
            let leaf = parts.next().unwrap_or(path);
            let mut folder = &mut root;
            for segment in parts.flat_map(|prefix| prefix.split('/')) {
                folder = folder.children.entry(segment).or_default();
            }
            folder.branches.push((leaf, branch));
        }
        root
    }

    fn draw(&self, ui: &mut Ui, indent: usize, expansion: &mut SidebarExpansion<'_>, key: &mut String, leaf: &mut impl FnMut(&mut Ui, usize, &str, &GitRef)) {
        let prefix = key.len();
        for (&name, folder) in &self.children {
            ui.push_id(name, |ui| {
                key.push_str(name);
                let open = expansion.expanded(key);
                let icon = if open { Icon::ChevronDown } else { Icon::ChevronRight };
                if row(ui, indent, icon, name, None, false, None).clicked() {
                    expansion.toggle_tree(key);
                }
                if open {
                    key.push('/');
                    folder.draw(ui, indent + 1, expansion, key, leaf);
                }
                key.truncate(prefix);
            });
        }
        for (name, branch) in &self.branches {
            leaf(ui, indent, name, branch);
        }
    }
}

fn join_sub(repo: &str, sub: &str) -> String {
    if cfg!(windows) { format!("{repo}\\{}", sub.replace('/', "\\")) } else { format!("{repo}/{sub}") }
}

/// Version-aware ordering (v1.10 after v1.9).
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, _) => return std::cmp::Ordering::Less,
            (_, None) => return std::cmp::Ordering::Greater,
            (Some(p), Some(q)) if p.is_ascii_digit() && q.is_ascii_digit() => {
                let mut n1 = String::new();
                while let Some(d) = x.peek().copied().filter(char::is_ascii_digit) {
                    n1.push(d);
                    x.next();
                }
                let mut n2 = String::new();
                while let Some(d) = y.peek().copied().filter(char::is_ascii_digit) {
                    n2.push(d);
                    y.next();
                }
                let (t1, t2) = (n1.trim_start_matches('0'), n2.trim_start_matches('0'));
                let o = t1.len().cmp(&t2.len()).then_with(|| t1.cmp(t2));
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
            (Some(p), Some(q)) => {
                let o = p.to_lowercase().cmp(q.to_lowercase());
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

/// A section header (30 px): chevron, icon, title, an action shown under the pointer, a count.
/// Returns whether the title was clicked, and the header's response (for its menu).
fn section(ui: &mut Ui, title: &str, icon: Icon, count: Option<usize>, open: bool, action: Option<(Icon, &str)>, on_action: &mut dyn FnMut(&mut Ui)) -> (bool, egui::Response) {
    let (clicked, response, _, _) = section_inner(ui, title, icon, count, open, None, action, on_action, None);
    (clicked, response)
}

/// An 18 px icon in a section header. It is always there for the keyboard, but drawn only while
/// the header is hovered, the icon focused or `active`, or while it is disabled (to show the wait).
#[allow(clippy::too_many_arguments)]
fn header_icon(ui: &mut Ui, rect: Rect, id: egui::Id, icon: Icon, tip: &str, header_hovered: bool, enabled: bool, active: bool) -> egui::Response {
    let c = p();
    let resp = ui.add_enabled_ui(enabled, |ui| widgets::clickable(ui, rect, id, egui::Role::Button, tip, CornerRadius::same(crate::app::theme::radius::SM))).inner;
    let hot = enabled && resp.hovered();
    if header_hovered || resp.has_focus() || active || !enabled {
        if hot || active {
            ui.painter().rect_filled(rect, CornerRadius::same(crate::app::theme::radius::SM), if active { ACCENT.gamma_multiply(0.22) } else { c.white(0.1) });
        }
        let ink = if hot || active { c.white(1.0) } else { c.white(0.7) };
        icons::paint(ui, rect, icon, 13.0, ink.gamma_multiply(if enabled { 1.0 } else { widgets::DISABLED }));
    }
    resp.tip(tip)
}

/// Draws a sidebar section header. `refresh` is the tooltip of a Refresh icon and whether its list
/// is loading; returns whether the header was clicked, its response, whether Focus was clicked and
/// whether Refresh was clicked.
#[allow(clippy::too_many_arguments)]
fn section_inner(ui: &mut Ui, title: &str, icon: Icon, count: Option<usize>, open: bool, refresh: Option<(&str, bool)>, action: Option<(Icon, &str)>, on_action: &mut dyn FnMut(&mut Ui), focus: Option<bool>) -> (bool, egui::Response, bool, bool) {
    let c = p();
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle, true, title));
    let hovered = ui.rect_contains_pointer(rect);
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, c.white(0.05));
    }
    widgets::focus_ring(ui, &resp, rect.shrink(2.0), CornerRadius::same(super::theme::radius::SM));
    let mut x = rect.left() + 8.0;
    widgets::chevron(ui, Rect::from_min_size(pos2(x, rect.center().y - 7.0), Vec2::splat(14.0)), open, 14.0, c.white(0.7));
    x += 21.0;
    icons::paint(ui, Rect::from_min_size(pos2(x, rect.center().y - 7.0), Vec2::splat(14.0)), icon, 14.0, c.white(0.75));
    x += 20.0;
    let mut right = rect.right() - 14.0;
    if let Some(n) = count {
        let g = ui.painter().layout_no_wrap(n.to_string(), FontId::proportional(text::SMALL), c.fg);
        right -= g.size().x;
        ui.painter().galley(pos2(right, rect.center().y - g.size().y / 2.0), g, c.fg);
        right -= 8.0;
    }
    let slot = |right: f32| Rect::from_min_size(pos2(right - 18.0, rect.center().y - 9.0), Vec2::splat(18.0));
    let mut refresh_clicked = false;
    if let Some((tip, loading)) = refresh {
        let tip = if loading { tr!("hosting-refreshing") } else { tip };
        refresh_clicked = header_icon(ui, slot(right), ui.scope_id().with(("section_refresh", title)), Icon::RotateCcw, tip, hovered, !loading, false).clicked();
        right -= 24.0;
    }
    let mut action_clicked = false;
    if let Some((icon, tip)) = action {
        if header_icon(ui, slot(right), ui.scope_id().with(("section_action", title)), icon, tip, hovered, true, false).clicked() {
            action_clicked = true;
            on_action(ui);
        }
        right -= 24.0;
    }
    let focus_clicked = focus.is_some_and(|focused| {
        let label = if focused { tr!("panels-restore-sidebar-sections").into() } else { tr!("panels-focus-section", section = title.to_lowercase()) };
        header_icon(ui, slot(right), ui.scope_id().with(("section-focus", title)), if focused { Icon::X } else { Icon::ScanLine }, &label, hovered, true, focused).clicked()
    });
    if focus.is_some() {
        right -= 24.0;
    }
    // The title ends with an ellipsis before the count and the actions in a narrow sidebar.
    let g = widgets::fit(ui, title, super::fonts::semibold(text::SMALL), c.fg, right - super::theme::space::XS - x);
    ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g, c.fg);
    (resp.clicked() && !action_clicked && !focus_clicked && !refresh_clicked, resp, focus_clicked, refresh_clicked)
}

/// A 24 px row in a section.
fn row(ui: &mut Ui, indent: usize, icon: Icon, label: &str, note: Option<&str>, bold: bool, icon_color: Option<Color32>) -> egui::Response {
    selectable_row(ui, indent, icon, label, note, bold, icon_color, false)
}

/// Where a sidebar row's content (its icon) starts, from the panel's left edge, at tree depth `indent`.
/// Controls placed among the rows, such as a filter, start here too so that they line up.
pub(crate) fn child_indent(indent: usize) -> f32 {
    12.0 + indent as f32 * 16.0
}

/// The room a sidebar row keeps at its right end, before any row actions.
pub(crate) const ROW_PAD: f32 = 12.0;

/// A 24 px row in a section that runs an action, such as opening a dialog. Its label is cut short
/// to fit, with the full text as its tooltip. It follows `ui.is_enabled()`.
fn action_row(ui: &mut Ui, indent: usize, icon: Icon, label: &str) -> egui::Response {
    let c = p();
    let width = ui.available_width();
    let enabled = ui.is_enabled();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, super::theme::size::ROW), if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    widgets::sidebar_row_bg(ui, rect, false, enabled && resp.hovered());
    widgets::focus_ring(ui, &resp, rect.shrink2(vec2(6.0, 3.0)), CornerRadius::same(super::theme::radius::SM));
    let fade = if enabled { 1.0 } else { widgets::DISABLED };
    let mut x = rect.left() + child_indent(indent);
    icons::paint(ui, Rect::from_min_size(pos2(x, rect.center().y - 6.5), Vec2::splat(13.0)), icon, 13.0, c.fg.gamma_multiply(0.6 * fade));
    x += 20.0;
    let ink = c.fg.gamma_multiply(fade);
    let g = widgets::fit(ui, label, FontId::proportional(text::BODY), ink, rect.right() - ROW_PAD - x);
    ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
    resp.tip(label)
}

pub(crate) fn section_action_row(ui: &mut Ui, indent: usize, icon: Icon, label: &str) -> egui::Response {
    action_row(ui, indent, icon, label)
}

/// A remote's group row: a chevron that folds its branches, its owner picture or service icon, then its name.
fn remote_row(ui: &mut Ui, indent: usize, open: bool, label: &str, icon: Icon, avatar: Option<&egui::TextureHandle>) -> egui::Response {
    let c = p();
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, super::theme::size::ROW), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle, true, label));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_expanded(open));
    widgets::sidebar_row_bg(ui, rect, false, resp.hovered());
    widgets::focus_ring(ui, &resp, rect.shrink2(vec2(6.0, 3.0)), CornerRadius::same(super::theme::radius::SM));
    let ink = c.fg.gamma_multiply(0.6);
    let mut x = rect.left() + child_indent(indent);
    widgets::chevron(ui, Rect::from_min_size(pos2(x, rect.center().y - 6.5), Vec2::splat(13.0)), open, 13.0, ink);
    x += 16.0;
    if let Some(picture) = avatar {
        super::avatars::paint(ui.painter(), picture, pos2(x + 6.5, rect.center().y), 14.0, 1.0);
    } else {
        icons::paint(ui, Rect::from_min_size(pos2(x, rect.center().y - 6.5), Vec2::splat(13.0)), icon, 13.0, ink);
    }
    x += 20.0;
    let right = rect.right() - ROW_PAD - ctxmenu::ROW_ACTIONS_W;
    let g = widgets::fit(ui, label, super::fonts::semibold(text::BODY), c.white(1.0), right - x);
    ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g, c.white(1.0));
    resp
}

#[allow(clippy::too_many_arguments)]
fn selectable_row(ui: &mut Ui, indent: usize, icon: Icon, label: &str, note: Option<&str>, bold: bool, icon_color: Option<Color32>, selected: bool) -> egui::Response {
    let c = p();
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, super::theme::size::ROW), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, selected, label));
    widgets::sidebar_row_bg(ui, rect, selected, resp.hovered());
    widgets::focus_ring(ui, &resp, rect.shrink2(vec2(6.0, 3.0)), CornerRadius::same(super::theme::radius::SM));
    let mut x = rect.left() + child_indent(indent);
    icons::paint(ui, Rect::from_min_size(pos2(x, rect.center().y - 6.5), Vec2::splat(13.0)), icon, 13.0, icon_color.unwrap_or(c.fg.gamma_multiply(0.6)));
    x += 20.0;
    // Keep the right end free for the row's actions button.
    let right = rect.right() - ROW_PAD - ctxmenu::ROW_ACTIONS_W;
    let note_w = note.map_or(0.0, |_| (rect.right() - x) * 0.4);
    let font = if bold { super::fonts::semibold(text::BODY) } else { FontId::proportional(text::BODY) };
    let g = widgets::fit(ui, label, font, if bold { c.white(1.0) } else { c.fg }, right - x - note_w - if note.is_some() { 7.0 } else { 0.0 });
    ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g.clone(), c.fg);
    if let Some(n) = note {
        let ng = widgets::fit(ui, n, FontId::proportional(text::CAPTION), c.fg3, note_w);
        ui.painter().galley(pos2(x + g.size().x + 7.0, rect.center().y - ng.size().y / 2.0), ng, c.fg3);
    }
    resp
}

fn note(ui: &mut Ui, text: &str) {
    let c = p();
    ui.horizontal(|ui| {
        ui.add_space(44.0);
        ui.add(egui::Label::new(egui::RichText::new(text).size(text::SMALL).color(c.fg3)).wrap());
    });
    ui.add_space(crate::app::theme::space::XS);
}

pub(crate) fn section_row(ui: &mut Ui, indent: usize, icon: Icon, label: &str, note_text: Option<&str>, icon_color: Option<Color32>) -> egui::Response {
    row(ui, indent, icon, label, note_text, false, icon_color)
}

/// A sidebar section header for other panels. Returns whether the header was clicked, its
/// response, and whether the Refresh icon (shown when `refresh` is given) was clicked.
#[allow(clippy::too_many_arguments)]
pub(crate) fn section_head(ui: &mut Ui, title: &str, icon: Icon, count: Option<usize>, open: bool, refresh: Option<(&str, bool)>, action: Option<(Icon, &str)>, on_action: &mut dyn FnMut(&mut Ui)) -> (bool, egui::Response, bool) {
    let (clicked, response, _, refresh_clicked) = section_inner(ui, title, icon, count, open, refresh, action, on_action, None);
    (clicked, response, refresh_clicked)
}

pub(crate) fn section_note(ui: &mut Ui, text: &str) {
    note(ui, text);
}

const BADGE_PADDING: f32 = 6.0;

fn compact_upstream_badge(available: f32, text_width: f32) -> bool {
    const MIN_BRANCH_WIDTH: f32 = 64.0;
    available - text_width - BADGE_PADDING < MIN_BRANCH_WIDTH
}

#[cfg(test)]
mod tests {
    fn sidebar_app(settings: crate::settings::Store) -> super::App {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let opts = crate::app::StartOptions { screenshot: Some(Default::default()), ..Default::default() };
        super::App::new(&cc, opts, settings)
    }

    fn toggle_sidebar(app: &mut super::App, path: &str, key: &str) {
        let mut state = super::SidebarExpansion::read(&app.settings, path, false, None, false);
        if key.contains(':') {
            state.toggle_tree(key);
        } else {
            state.toggle_section(key);
        }
        let mut later = Vec::new();
        state.save(app.settings.active_profile_id(), path.into(), &mut later);
        for action in later {
            action(app);
        }
    }

    #[test]
    fn child_controls_line_up_with_the_rows_icons() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.allocate_ui(egui::vec2(240.0, 100.0), |ui| {
                ui.set_width(240.0);
                super::action_row(ui, 1, super::Icon::FileDown, "Row");
            });
        });
        output.textures_delta.clear();
        let left = ctx.content_rect().left();
        // The icon is the row's first image; it starts where a child control starts.
        let icon_left = output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Mesh(m) if m.texture_id != egui::TextureId::default() => Some(m.calc_bounds().left()),
            _ => None,
        });
        if let Some(x) = icon_left {
            assert!((x - (left + super::child_indent(1))).abs() < 1.0, "icon at {x}");
        }
        assert_eq!(super::child_indent(1), 28.0);
    }

    #[test]
    fn patch_action_rows_fit_a_narrow_sidebar() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let label = "Save uncommitted changes as a patch…";
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.allocate_ui(egui::vec2(120.0, 100.0), |ui| {
                ui.set_width(120.0);
                super::action_row(ui, 1, super::Icon::FileDown, label);
            });
        });
        output.textures_delta.clear();
        let tree = output.platform_output.accesskit_update.expect("accessibility tree").nodes;
        let (_, row) = tree.iter().find(|(_, node)| node.label() == Some(label)).expect("named action row");
        assert_eq!(row.role(), egui::accesskit::Role::Button);
        let bounds = row.bounds().expect("row bounds");
        assert!(bounds.x1 - bounds.x0 <= 120.0 + 0.5, "row is {} px wide", bounds.x1 - bounds.x0);
        let texts: Vec<_> = output.shapes.iter().filter_map(|s| match &s.shape { egui::Shape::Text(t) => Some(t.clone()), _ => None }).collect();
        let shown = texts.iter().find(|t| t.galley.text().starts_with("Save")).expect("painted label");
        assert!(shown.galley.elided || shown.galley.text() != label, "label was not shortened");
        assert!(shown.pos.x + shown.galley.size().x <= bounds.x1 as f32 + 0.5, "label runs past the row");
    }

    #[test]
    fn section_refresh_is_a_named_header_button_that_waits_while_loading() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let tip = "Refresh pull requests";
        let result = std::cell::Cell::new((false, false));
        let draw = |loading: bool, events: Vec<egui::Event>| {
            let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                let (clicked, _, refresh) = super::section_head(ui, "PULL REQUESTS", super::Icon::GitPullRequest, Some(3), true, Some((tip, loading)), None, &mut |_| {});
                result.set((clicked, refresh));
            });
            output.textures_delta.clear();
            output.platform_output.accesskit_update.expect("accessibility tree").nodes
        };
        let tree = draw(false, vec![]);
        let (id, button) = tree.iter().find(|(_, node)| node.label() == Some(tip)).expect("named Refresh button");
        assert_eq!(button.role(), egui::accesskit::Role::Button);
        assert!(!button.is_disabled());
        let id = *id;

        // Activating it from the keyboard refreshes without toggling the section.
        draw(false, vec![egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Focus, target_tree: egui::accesskit::TreeId::ROOT, target_node: id, data: None,
        })]);
        draw(false, vec![egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        assert_eq!(result.get(), (false, true));

        let tree = draw(true, vec![]);
        let (_, waiting) = tree.iter().find(|(_, node)| node.label() == Some("Refreshing…")).expect("waiting Refresh button");
        assert!(waiting.is_disabled());
        assert!(!tree.iter().any(|(_, node)| node.label() == Some(tip)));
    }

    #[test]
    fn gitflow_branch_rows_follow_the_sidebar_filter() {
        use gitcraft_core::git::{GitRef, RefKind, RepoData};
        let mut app = sidebar_app(crate::settings::Store::in_memory());
        let ctx = egui::Context::default();
        let path = "/sidebar-filter";
        let mut repo = super::RepoTab::new(path);
        repo.view = Some(gitcraft_core::session::RepoView {
            path: path.into(), name: "example".into(), graph: Default::default(), history_cursor: None, undo: Default::default(),
            data: RepoData { refs: vec![GitRef {
                name: "feature/login".into(), full: "refs/heads/feature/login".into(), sha: "1".repeat(40), kind: RefKind::Local,
                upstream: String::new(), upstream_gone: false, ahead: 0, behind: 0,
            }], ..Default::default() },
        });
        repo.side.gitflow = Some(gitcraft_core::manage::GitflowConfig {
            initialized: true, feature: "feature/".into(), ..Default::default()
        });
        toggle_sidebar(&mut app, path, "gitflow");
        let mut shows_feature = |filter: &str| {
            let mut output = ctx.run_ui(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(520.0, 1600.0))), ..Default::default()
            }, |ui| {
                let id = ui.scope_id().with(("left_filter", 1u64));
                ui.data_mut(|data| data.insert_temp(id, filter.to_owned()));
                app.left_panel(ui, 1, &mut repo, &mut Vec::new());
            });
            output.textures_delta.clear();
            output.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "feature/login"))
        };
        assert!(shows_feature("LOGIN"));
        assert!(!shows_feature("zzz"));
        assert!(shows_feature(""));
    }

    #[test]
    fn sidebar_expansion_survives_restart_per_repository_and_profile() {
        use super::SidebarExpansion;
        use crate::settings::Store;

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut app = sidebar_app(Store::open_at(file.clone()));
        assert_eq!(app.settings.active_profile_id(), "default");
        app.settings.set_root("profiles", serde_json::json!([{"id":"default"}, {"id":"other"}]));
        for key in ["local", "remote", "local:feature/ui", "remote:team/origin", "remote:origin:feature/ui"] {
            toggle_sidebar(&mut app, "/a", key);
        }
        toggle_sidebar(&mut app, "/b", "tags");
        app.settings.flush().unwrap();
        app.settings = Store::open_at(file.clone());
        fn read<'a>(settings: &'a Store, path: &str) -> SidebarExpansion<'a> {
            SidebarExpansion::read(settings, path, false, None, false)
        }
        let state = read(&app.settings, "/a");
        assert!(state.section("local") && state.section("remote"));
        assert!(!state.section("tags"));
        assert!(!state.expanded("local:feature/ui"));
        assert!(!state.expanded("remote:team/origin"));
        assert!(!state.expanded("remote:origin:feature/ui"));
        assert!(state.expanded("remote:team:origin"));
        assert!(state.expanded("remote:other:feature/ui"));
        let other = read(&app.settings, "/b");
        assert!(other.section("tags"));
        assert!(!other.section("local"));
        assert!(other.expanded("local:feature/ui"));

        app.settings.set_root("activeProfile", "other");
        assert!(!read(&app.settings, "/a").section("local"));
        app.settings.set_root("activeProfile", "default");
        toggle_sidebar(&mut app, "/a", "local:feature/ui");
        toggle_sidebar(&mut app, "/a", "remote");
        app.settings.flush().unwrap();
        let settings = Store::open_at(file);
        let state = read(&settings, "/a");
        assert!(state.expanded("local:feature/ui"));
        assert!(!state.section("remote"));
        assert!(state.section("local"));
    }

    #[test]
    fn filtering_and_focus_do_not_replace_sidebar_choices() {
        use super::{FocusSection, SidebarExpansion};
        let mut settings = crate::settings::Store::in_memory();
        settings.set_root("sidebarExpansion", serde_json::json!({"default": {"/a": {"local": true, "remote:origin": false}}}));
        let mut filtered = SidebarExpansion::read(&settings, "/a", true, None, false);
        assert!(filtered.section("remote") && filtered.expanded("remote:origin"));
        filtered.toggle_section("remote");
        filtered.toggle_tree("remote:origin");
        assert!(filtered.change.is_none());

        let mut focused = SidebarExpansion::read(&settings, "/a", false, Some(FocusSection::Remote), false);
        assert!(!focused.section("local") && focused.section("remote"));
        assert!(!focused.expanded("remote:origin"));
        focused.toggle_section("local");
        assert!(focused.change.is_none());
        focused.toggle_section("remote");
        assert!(focused.change.is_none());

        let normal = SidebarExpansion::read(&settings, "/a", false, None, true);
        assert!(normal.section("local") && !normal.section("remote"));
        assert!(!normal.expanded("remote:origin"));
        assert!(normal.section("teams"));
    }

    #[test]
    fn sidebar_and_review_edits_follow_the_visible_profile_after_concurrent_deletion() {
        use super::SidebarExpansion;
        use crate::settings::Store;

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut initial = Store::open_at(file.clone());
        initial.set("integrations", serde_json::json!({"tracker":"first"}));
        initial.set_root("profiles", serde_json::json!([
            {"id":"p1", "name":"First"},
            {"id":"p2", "name":"Second", "settings":{"keepGitconfigUpdated":false, "integrations":{"tracker":"second"}}}
        ]));
        initial.set_root("activeProfile", "p1");
        initial.flush().unwrap();
        let window = || sidebar_app(Store::open_at(file.clone()));
        let mut first = window();
        let mut second = window();
        first.switch_profile(1);
        assert_eq!(first.settings.active_profile_id(), "p2");
        second.remove_profile(1);
        first.settings.flush().unwrap();

        // Edits made before the deletion reaches this window still belong to Second.
        toggle_sidebar(&mut first, "/a", "remote");
        first.settings.set_reviewed(first.settings.active_profile_id().into(), "old".into(), true);
        first.settings.set("integrations", serde_json::json!({"tracker":"late"}));
        first.settings.set("recents", serde_json::json!(["/new"]));
        second.settings.flush().unwrap();
        first.settings.flush().unwrap();

        let mut reopened = window();
        assert_eq!(reopened.settings.active_profile().0, "First");
        assert_eq!(reopened.settings.settings_value()["recents"][0], "/new");
        assert_eq!(reopened.settings.settings_value()["integrations"]["tracker"], "first");
        assert_eq!(reopened.settings.get_root::<String>("activeProfile").as_deref(), Some("p1"));
        assert!(reopened.settings.get_root::<serde_json::Value>("sidebarExpansion").is_none());
        assert!(reopened.settings.get_root::<serde_json::Value>("reviewedFiles").is_none());
        toggle_sidebar(&mut reopened, "/a", "local");
        reopened.settings.set_reviewed(reopened.settings.active_profile_id().into(), "new".into(), true);
        let check = |settings: &Store| {
            let state = SidebarExpansion::read(settings, "/a", false, None, false);
            assert!(state.section("local"));
            assert!(!state.section("remote"));
            assert_eq!(settings.active_profile_id(), "p1");
            let marks = settings.reviewed_files().unwrap();
            assert!(marks.contains_key("new") && !marks.contains_key("old"));
        };
        check(&reopened.settings);
        reopened.settings.flush().unwrap();
        check(&Store::open_at(file));
    }

    #[test]
    fn a_session_only_store_never_claims_to_install_an_author() {
        let mut store = crate::settings::Store::in_memory();
        let result = store.commit_profile_switch(vec![], serde_json::json!("b"), serde_json::json!({}), true,
            || panic!("session-only install"), || panic!("session-only rollback"));
        assert!(result.is_err());
        assert_eq!(store.active_profile_id(), "default");
    }

    #[test]
    fn read_only_switches_keep_edits_with_each_profile_until_writable() {
        use crate::settings::Store;
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut store = Store::open_at(file.clone());
        store.set_root("profiles", json!([
            {"id":"a"}, {"id":"b","settings":{"keepGitconfigUpdated":false}},
            {"id":"c","settings":{"keepGitconfigUpdated":false}},
            {"id":"synced","settings":{"keepGitconfigUpdated":true}}
        ]));
        store.set_root("activeProfile", "a");
        store.set("keepGitconfigUpdated", false);
        store.set_tab_width("/repo", 180.0);
        store.flush().unwrap();
        let mut app = sidebar_app(Store::open_at(file.clone()));
        app.settings.clear_tab_width("/repo");
        let lock = file.with_extension("json.lock");
        let permissions = std::fs::metadata(&lock).unwrap().permissions();
        let mut read_only = permissions.clone();
        read_only.set_readonly(true);
        std::fs::set_permissions(&lock, read_only).unwrap();
        // Privileged Unix test runners can bypass read-only permission bits.
        if std::fs::OpenOptions::new().write(true).open(&lock).is_ok() {
            std::fs::set_permissions(&lock, permissions).unwrap();
            return;
        }
        toggle_sidebar(&mut app, "/repo", "local");
        app.settings.set("zoom", 1.1);
        app.settings.set_root("drafts", json!({"repo":"unfinished"}));
        let synced = app.settings.commit_profile_switch(vec![], json!("synced"), json!({}), true,
            || panic!("read-only install"), || panic!("read-only rollback"));
        assert!(synced.is_err());
        assert_eq!(app.settings.active_profile_id(), "a");

        // The lock is read-only, but an external writer can still replace
        // settings.json. A stale destination must never be accepted.
        let original = std::fs::read(&file).unwrap();
        let mut changed: serde_json::Value = serde_json::from_slice(&original).unwrap();
        changed["profiles"][1]["settings"]["zoom"] = json!(1.8);
        std::fs::write(&file, serde_json::to_vec(&changed).unwrap()).unwrap();
        app.switch_profile(1);
        assert_eq!(app.settings.active_profile_id(), "a");
        std::fs::write(&file, &original).unwrap();

        app.switch_profile(1);
        assert_eq!(app.settings.active_profile_id(), "b");
        assert!(app.settings.value("zoom").is_none());
        app.settings.set("zoom", 1.2);
        toggle_sidebar(&mut app, "/repo", "remote");
        app.switch_profile(2);
        assert_eq!(app.settings.active_profile_id(), "c");
        app.settings.set("zoom", 1.3);
        assert_eq!(std::fs::read(&file).unwrap(), original);
        std::fs::set_permissions(&lock, permissions).unwrap();

        // A concurrent profile edit after the switches must not cause a
        // successful flush that drops the original profile's pending edits.
        let conflict = serde_json::to_vec(&changed).unwrap();
        std::fs::write(&file, &conflict).unwrap();
        assert!(app.settings.flush().is_err());
        let partial: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(partial["profiles"][1]["settings"]["zoom"], 1.8);
        assert_eq!(partial["drafts"]["repo"], "unfinished");
        assert_eq!(partial["activeProfile"], "a");
        assert_eq!(app.settings.active_profile_id(), "a");
        // A second flush must not replay the stale switch. A fresh switch uses
        // the committed document, including both windows' independent edits.
        app.settings.flush().unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), serde_json::to_vec_pretty(&partial).unwrap());
        app.switch_profile(2);
        app.settings.flush().unwrap();
        let saved = Store::open_at(file);
        assert_eq!(saved.active_profile_id(), "c");
        let profiles = saved.get_root::<serde_json::Value>("profiles").unwrap();
        assert_eq!(profiles[0]["settings"]["zoom"], 1.1);
        assert!(profiles[0]["settings"].get("tabWidths").is_none());
        assert_eq!(profiles[1]["settings"]["zoom"], 1.8);
        assert_eq!(saved.value("zoom"), Some(&json!(1.3)));
        assert_eq!(saved.get_root::<serde_json::Value>("drafts").unwrap()["repo"], "unfinished");
        let sidebar = saved.get_root::<serde_json::Value>("sidebarExpansion").unwrap();
        assert_eq!(sidebar["a"]["/repo"]["local"], true);
        assert_eq!(sidebar["b"]["/repo"]["remote"], true);
    }

    #[test]
    fn stale_profile_switch_without_author_sync_preserves_newer_tracker() {
        use crate::settings::Store;
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut writer = Store::open_at(file.clone());
        let profiles = |tracker: &str| json!([{"id":"a"}, {"id":"b","settings":{"keepGitconfigUpdated":false,"tracker":tracker}}]);
        writer.set_root("profiles", profiles("old"));
        writer.set_root("activeProfile", "a");
        writer.flush().unwrap();
        let mut stale = sidebar_app(Store::open_at(file.clone()));
        writer.set_root("profiles", profiles("new"));
        writer.flush().unwrap();
        stale.switch_profile(1);
        stale.settings.flush().unwrap();
        let saved = Store::open_at(file);
        assert_eq!(saved.active_profile_id(), "a");
        assert_eq!(saved.get_root::<serde_json::Value>("profiles").unwrap()[1]["settings"]["tracker"], "new");
    }

    #[test]
    fn failed_identity_install_restores_the_profile_document() {
        use crate::settings::Store;
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut store = Store::open_at(file.clone());
        store.set_root("profiles", json!([{"id":"a"}, {"id":"b"}]));
        store.set_root("activeProfile", "a");
        store.flush().unwrap();
        let profiles = store.get_root("profiles").unwrap();
        assert!(store.commit_profile_switch(profiles, json!("b"), json!({}), true, || Err("test".into()), || Ok(())).is_err());
        assert_eq!(store.active_profile_id(), "a");
        assert_eq!(Store::open_at(file).active_profile_id(), "a");
    }

    #[test]
    fn sidebar_reopen_repairs_a_retired_tracker_before_first_use() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let old = serde_json::json!({
            "profiles":[{"id":"a","settings":{"integrations":{"tracker":"current"}}}],
            "activeProfile":"b", "settings":{"integrations":{"tracker":"old"}},
            "sidebarExpansion":{"a":{"/repo":{"issues":true}}}
        });
        std::fs::write(&file, old.to_string()).unwrap();
        let saved = crate::settings::Store::open_at(file);
        assert_eq!(saved.settings_value()["integrations"]["tracker"], "current");
        assert_eq!(saved.sidebar_expansion("/repo").unwrap()["issues"], true);
    }

    #[test]
    fn stale_profile_switch_never_installs_a_deleted_git_author() {
        use crate::settings::Store;
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut writer = Store::open_at(file.clone());
        writer.set_root("profiles", json!([{"id":"a"}, {"id":"b"}]));
        writer.set_root("activeProfile", "a");
        writer.flush().unwrap();
        let mut stale = Store::open_at(file.clone());
        writer.set_root("profiles", json!([{"id":"a"}]));
        writer.flush().unwrap();
        let profiles = stale.get_root("profiles").unwrap();
        let result = stale.commit_profile_switch(profiles, json!("b"), json!({}), true, || panic!("stale author"), || panic!("stale rollback"));
        assert!(result.is_err());
        // Older writers could queue just the active id and settings.
        stale.set_root("activeProfile", "b");
        stale.replace_settings(json!({"integrations":{"tracker":"deleted"}}));
        stale.flush().unwrap();
        let saved = Store::open_at(file);
        assert_eq!(saved.get_root::<String>("activeProfile").as_deref(), Some("a"));
        assert!(saved.value("integrations").is_none());
    }

    #[test]
    fn stale_profile_rename_keeps_another_windows_new_sidebar() {
        use crate::settings::Store;
        use serde_json::json;

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut first = Store::open_at(file.clone());
        first.set_root("profiles", json!([{"id":"a"}]));
        first.flush().unwrap();
        let mut second = Store::open_at(file.clone());
        first.set_root("profiles", json!([{"id":"a"}, {"id":"b"}]));
        first.set_sidebar_expansion("b".into(), "/a".into(), "issues".into(), Some(true));
        first.flush().unwrap();
        second.set_root("profiles", json!([{"id":"a", "name":"Renamed"}]));
        second.flush().unwrap();

        let mut saved = Store::open_at(file);
        saved.set_root("activeProfile", "b");
        assert_eq!(saved.active_profile_id(), "b");
        assert_eq!(saved.sidebar_expansion("/a").unwrap()["issues"], true);
        assert_eq!(saved.get_root::<serde_json::Value>("profiles").unwrap()[0]["name"], "Renamed");
    }

    #[test]
    fn pending_sidebar_changes_merge_across_windows_and_profile_switches() {
        use super::SidebarExpansion;
        use crate::settings::Store;

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut first = Store::open_at(file.clone());
        first.set_root("profiles", serde_json::json!([{"id":"default"}, {"id":"b"}]));
        first.flush().unwrap();
        let mut second = Store::open_at(file.clone());
        let mut switcher = Store::open_at(file.clone());
        first.set_sidebar_expansion("default".into(), "/a".into(), "local".into(), Some(true));
        second.set_sidebar_expansion("default".into(), "/a".into(), "remote".into(), Some(true));
        first.flush().unwrap();
        switcher.set_root("activeProfile", "b");
        switcher.replace_settings(serde_json::json!({}));
        switcher.flush().unwrap();
        second.flush().unwrap();

        let mut saved = Store::open_at(file);
        assert!(saved.sidebar_expansion("/a").is_none());
        saved.set_root("activeProfile", "default");
        let state = SidebarExpansion::read(&saved, "/a", false, None, false);
        assert!(state.section("local") && state.section("remote"));
    }

    #[test]
    fn missing_upstream_leaves_room_for_the_branch_name() {
        use super::compact_upstream_badge;
        assert!(compact_upstream_badge(110.0, 85.0));
        assert!(!compact_upstream_badge(200.0, 85.0));
        assert!(compact_upstream_badge(200.0, 160.0));
    }

    #[test]
    fn tag_hover_follows_annotation_identity_on_the_same_commit() {
        let folder = tempfile::tempdir().unwrap();
        let d = folder.path();
        let run = |args: &[&str]| {
            let out = gitcraft_core::git::run(d, args);
            assert!(out.ok, "{}", out.message());
            out.stdout
        };
        run(&["init", "-q"]);
        run(&["config", "user.name", "Test"]);
        run(&["config", "user.email", "test@example.com"]);
        run(&["config", "commit.gpgsign", "false"]);
        run(&["commit", "--allow-empty", "-qm", "initial"]);
        let ctx = egui::Context::default();
        for message in ["first notes", "updated notes"] {
            run(&["tag", "-fa", "release", "-m", message]);
            let object = run(&["rev-parse", "refs/tags/release"]);
            let start = std::time::Instant::now();
            loop {
                if let Some(note) = super::tag_annotation(&ctx, &d.to_string_lossy(), object.trim()) {
                    assert_eq!(note, message);
                    break;
                }
                assert!(start.elapsed().as_secs() < 10, "annotation read timed out");
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
    }

    #[test]
    fn tags_sort_by_version() {
        let mut v = vec!["v1.9", "v1.10", "v1.2"];
        v.sort_by(|a, b| super::natural_cmp(b, a));
        assert_eq!(v, ["v1.10", "v1.9", "v1.2"]);
    }

    #[test]
    fn conflicts_reveal_teams_but_respect_a_saved_collapse() {
        use super::{App, RepoTab, SidebarExpansion, SidebarLayout, SidebarSection};
        use gitcraft_core::extras::ConflictCheck;

        let mut app = sidebar_app(crate::settings::Store::in_memory());
        app.settings.set("sidebarSectionLayout", SidebarLayout {
            hidden: vec![SidebarSection::Teams],
            ..Default::default()
        });
        let mut repo = RepoTab::new("/a");
        let teams = |app: &App, repo: &RepoTab| {
            let count = repo.side.conflict_count();
            let visible = app.visible_sidebar_sections(None, Some(repo)).contains(&SidebarSection::Teams);
            let expansion = SidebarExpansion::read(&app.settings, &repo.path, false, None, count > 0);
            (count, visible, expansion.section("teams"))
        };

        assert_eq!(teams(&app, &repo), (0, false, false));
        repo.side.conflicts = Some((ConflictCheck::default(), 0));
        assert_eq!(teams(&app, &repo), (0, false, false));
        repo.side.conflicts = Some((ConflictCheck { files: vec!["a".into(), "b".into()], ..Default::default() }, 0));
        assert_eq!(teams(&app, &repo), (2, true, true));
        app.settings.set_sidebar_expansion("default".into(), repo.path.clone(), "teams".into(), Some(false));
        assert_eq!(teams(&app, &repo), (2, true, false));
    }

    #[test]
    fn required_sidebar_sections_remain_visible_and_saved_order_is_preserved() {
        use super::{SidebarLayout, SidebarSection};
        let mut settings = crate::settings::Store::in_memory();
        settings.set("sidebarSectionLayout", SidebarLayout {
            order: vec![SidebarSection::Remote, SidebarSection::Remote, SidebarSection::Local],
            hidden: vec![SidebarSection::Teams, SidebarSection::Issues, SidebarSection::Patches],
        });
        let rows = SidebarLayout::read(&settings).visible(|section| section == SidebarSection::Teams);
        assert_eq!(&rows[..2], &[SidebarSection::Remote, SidebarSection::Local]);
        assert!(rows.contains(&SidebarSection::Teams));
        assert!(!rows.contains(&SidebarSection::Issues));
        assert!(!rows.contains(&SidebarSection::Patches));
        assert_eq!(rows.len(), 10);
    }
}
