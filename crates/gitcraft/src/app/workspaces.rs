//! The Workspaces tab: the list of workspaces, with creation, import, export and deletion,
//! and the selected workspace's repositories.

use super::dialogs::Pick;
use super::icons::{self, Icon};
use super::theme::{ACCENT, BAD, WARN, p};
use super::widgets::{self, Kind, Tip};
use super::{App, Tab, TabKind};
use egui::{CornerRadius, FontId, Layout, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use gitcraft_core::workspace::{self, WorkspaceRepo};
use std::collections::HashSet;
use crate::app::theme::text;

#[derive(Default)]
pub(super) struct PageUi {
    query: String,
    pub(super) selected: Option<String>,
    pub(super) creating: Option<Creating>,
    pub(super) editing: Option<Editing>,
    pub(super) delete: Option<String>,
}

pub(super) struct Creating {
    name: String,
    candidates: Vec<String>,
    selected: HashSet<String>,
}

pub(super) struct Editing {
    id: String,
    profile: String,
    name: String,
    original_name: String,
    color: usize,
    original_color: usize,
}

impl Editing {
    fn from_record(record: &serde_json::Value, profile: String) -> Option<Self> {
        let id = record["id"].as_str()?.to_owned();
        let name = record["name"].as_str().unwrap_or(tr!("workspaces-workspace")).to_owned();
        let color = record["color"].as_u64()
            .map(|index| index as usize % super::widgets::LANE_COLORS.len())
            .unwrap_or_else(|| {
                let current = color_of(record);
                (0..super::widgets::LANE_COLORS.len())
                    .find(|index| super::widgets::lane_color(*index) == current)
                    .unwrap_or(0)
            });
        Some(Editing {
            id,
            profile,
            original_name: name.trim().to_owned(),
            name,
            color,
            original_color: color,
        })
    }
}

#[derive(Default)]
struct Actions {
    new: bool,
    import_editor: bool,
    import_gitcraft: bool,
    refresh: bool,
    select: Option<String>,
    edit: Option<String>,
    export: Option<String>,
    remove: Option<String>,
    create: bool,
    cancel_create: bool,
    save_edit: bool,
    cancel_edit: bool,
    confirm_delete: bool,
    cancel_delete: bool,
}

/// The colour that identifies a workspace on its repository tabs.
pub(super) fn color_of(record: &serde_json::Value) -> egui::Color32 {
    if let Some(index) = record["color"].as_u64() {
        return super::widgets::lane_color(index as usize);
    }
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    record["id"].as_str().unwrap_or("").hash(&mut hasher);
    super::widgets::lane_color(hasher.finish() as usize)
}

/// The first palette colour no workspace uses yet.
pub(super) fn next_color_index(list: &[serde_json::Value]) -> usize {
    let used: Vec<_> = list.iter().map(color_of).collect();
    (0..super::widgets::LANE_COLORS.len()).find(|index| !used.contains(&super::widgets::lane_color(*index))).unwrap_or(list.len())
}

/// A new workspace id that no record in `list` uses.
pub(super) fn unique_workspace_id(list: &[serde_json::Value]) -> String {
    let mut id = format!("w{}", chrono::Local::now().timestamp_millis());
    let mut suffix = 1;
    while list.iter().any(|record| record["id"].as_str() == Some(id.as_str())) {
        id = format!("w{}-{suffix}", chrono::Local::now().timestamp_millis());
        suffix += 1;
    }
    id
}

impl App {
    pub(super) fn open_workspaces_tab(&mut self) {
        self.refresh_workspace_views();
        if let Some(tab) = self.tabs.iter().find(|tab| tab.kind == TabKind::Workspaces) {
            self.active = tab.id;
            return;
        }
        let tab = Tab { id: self.take_id(), kind: TabKind::Workspaces, title: tr!("workspaces-workspaces").into() };
        let tab_id = tab.id;
        let active = self.active;
        match self.tabs.iter_mut().find(|tab| tab.id == active && tab.kind == TabKind::Start) {
            Some(start) => *start = tab,
            None => self.tabs.push(tab),
        }
        self.active = tab_id;
        self.remember_tabs();
    }

    pub(super) fn workspaces_page(&mut self, ui: &mut Ui) {
        let mut state = std::mem::take(&mut self.workspaces_page);
        egui::Frame::new().inner_margin(egui::Margin::symmetric(26, 16)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.workspaces_body(ui, &mut state);
        });
        self.workspaces_page = state;
    }

    /// Every repository saved in a workspace, with its workspace name and colour.
    pub(super) fn workspace_memberships(&self) -> Vec<(String, String, egui::Color32)> {
        let list: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        list.iter().flat_map(|record| {
            let name = record["name"].as_str().unwrap_or(tr!("workspaces-workspace")).to_owned();
            let color = color_of(record);
            workspace::repos(record).into_iter().filter(|repo| !repo.path.is_empty()).map(move |repo| (repo.path.clone(), name.clone(), color)).collect::<Vec<_>>()
        }).collect()
    }

    pub(super) fn set_workspace_color(&mut self, id: &str, index: usize) -> bool {
        // Retry against unrelated changes just like other single-record edits.
        let mut list: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        if let Some(record) = list.iter_mut().find(|record| record["id"].as_str() == Some(id)) {
            record["color"] = serde_json::json!(index);
            return self.commit_workspace_record(id, list);
        }
        self.toast(false, tr!("workspaces-concurrent-edit"));
        false
    }

    /// Change a workspace's edited name and/or colour, keeping its repositories.
    pub(super) fn update_workspace_details(&mut self, id: &str, name: Option<&str>, color: Option<usize>) -> bool {
        let name = match name {
            Some(name) => {
                let name = name.trim();
                if name.is_empty() {
                    return false;
                }
                Some(name)
            }
            None => None,
        };
        let mut list: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        if let Some(record) = list.iter_mut().find(|record| record["id"].as_str() == Some(id)) {
            if let Some(name) = name {
                record["name"] = serde_json::json!(name);
            }
            if let Some(color) = color {
                record["color"] = serde_json::json!(color);
            }
            match self.settings.save_workspace_details(serde_json::Value::Array(list)) {
                Ok(()) => return true,
                Err(error) => self.toast(false, tr!("app-could-not-save-preferences", error = error)),
            }
        } else {
            self.toast(false, tr!("workspaces-concurrent-edit"));
        }
        false
    }

    fn save_workspace_form(&mut self, editing: &mut Option<Editing>) {
        let Some(form) = editing.as_ref() else { return };
        let name = form.name.trim();
        if name.is_empty() { return; }
        if form.profile != self.settings.profile_id() {
            *editing = None;
            return;
        }
        let name_change = (name != form.original_name).then_some(name);
        let color_change = (form.color != form.original_color).then_some(form.color);
        if name_change.is_some() || color_change.is_some() {
            let current = self.workspace_record(&form.id)
                .and_then(|record| Editing::from_record(&record, form.profile.clone()));
            if current.is_none_or(|now| {
                (name_change.is_some() && now.original_name != form.original_name)
                    || (color_change.is_some() && now.original_color != form.original_color)
            }) {
                self.toast(false, tr!("workspaces-concurrent-edit"));
                return;
            }
            if !self.update_workspace_details(&form.id, name_change, color_change) {
                return;
            }
            self.toast(true, tr!("workspaces-updated-the-workspace", name = name));
        }
        *editing = None;
    }

    fn new_workspace_form(&self) -> Creating {
        let mut candidates: Vec<String> = self.tabs.iter().filter_map(|tab| tab.path().map(str::to_owned)).collect();
        for recent in self.settings.recents() {
            if !candidates.iter().any(|known| super::same_folder(known, &recent)) {
                candidates.push(recent);
            }
        }
        Creating { name: String::new(), candidates, selected: HashSet::new() }
    }

    /// Confirm the write before reporting success. If another window changed
    /// only other records, replay this one operation once on its newer list.
    pub(super) fn commit_workspace_record(&mut self, id: &str, list: Vec<serde_json::Value>) -> bool {
        let profile = self.settings.profile_id();
        let original = self.workspace_record(id);
        let replacement = list.iter().find(|r| r["id"].as_str() == Some(id)).cloned();
        let before = self.settings.revision;
        let Err(mut error) = self.settings.save_workspace_details(serde_json::Value::Array(list)) else { return true };
        if self.settings.revision != before && profile == self.settings.profile_id()
            && self.workspace_record(id) == original
        {
            let mut latest: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
            let index = latest.iter().position(|r| r["id"].as_str() == Some(id));
            match (index, replacement) {
                (Some(i), Some(record)) => latest[i] = record,
                (None, Some(record)) => latest.push(record),
                (Some(i), None) => { latest.remove(i); }
                (None, None) => return true,
            }
            match self.settings.save_workspace_details(serde_json::Value::Array(latest)) {
                Ok(()) => return true,
                Err(e) => error = e,
            }
        }
        self.toast(false, tr!("app-could-not-save-preferences", error = error));
        false
    }

    /// Create a workspace from a name and local folders, returning its id.
    pub(super) fn create_workspace(&mut self, name: &str, paths: Vec<String>) -> Option<String> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let mut list: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        let id = unique_workspace_id(&list);
        let color = next_color_index(&list);
        let mut seen: Vec<String> = Vec::new();
        let repos: Vec<WorkspaceRepo> = paths.into_iter().filter(|path| {
            if seen.iter().any(|known| super::same_folder(known, path)) {
                false
            } else {
                seen.push(path.clone());
                true
            }
        }).map(|path| workspace::entry(&path)).collect();
        let mut record = workspace::record(&id, name, &repos);
        record["color"] = serde_json::json!(color);
        list.push(record);
        self.commit_workspace_record(&id, list).then_some(id)
    }

    fn delete_workspace(&mut self, id: &str) -> bool {
        let mut list: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        list.retain(|record| record["id"].as_str() != Some(id));
        if !self.commit_workspace_record(id, list) { return false; }
        if self.settings.value("activeWorkspace").and_then(|value| value.as_str()) == Some(id) {
            self.settings.set("activeWorkspace", serde_json::Value::Null);
        }
        self.workspace_ui.remove(id);
        self.toast(true, tr!("workspaces-deleted-the-workspace"));
        true
    }

    fn workspaces_body(&mut self, ui: &mut Ui, state: &mut PageUi) {
        let c = p();
        let workspaces: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        if state.selected.as_ref().is_some_and(|id| !workspaces.iter().any(|record| record["id"].as_str() == Some(id.as_str()))) {
            state.selected = None;
        }
        let profile = self.settings.profile_id();
        if state.editing.as_ref().is_some_and(|form| {
            form.profile != profile || !workspaces.iter().any(|record| record["id"].as_str() == Some(form.id.as_str()))
        }) {
            state.editing = None;
        }
        let mut actions = Actions::default();

        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(tr!("workspaces-workspaces-heading")).size(text::MICRO).color(c.fg3));
                ui.label(RichText::new(tr!("workspaces-workspaces")).font(crate::app::fonts::semibold(text::PAGE)).color(c.fg));
            });
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::button(ui, Kind::Default, Some(Icon::Plus), tr!("workspaces-new-workspace"), crate::app::theme::size::CONTROL, true).clicked() {
                    actions.new = true;
                }
                let import = widgets::button(ui, Kind::Default, Some(Icon::FileDown), tr!("workspaces-import"), crate::app::theme::size::CONTROL, true);
                egui::Popup::menu(&import).id(egui::Id::unique("workspaces_import")).show(|ui| {
                    if ui.button(tr!("workspaces-editor-workspace-file")).clicked() {
                        ui.close();
                        actions.import_editor = true;
                    }
                    if ui.button(tr!("workspaces-gitcraft-workspace-file")).clicked() {
                        ui.close();
                        actions.import_gitcraft = true;
                    }
                });
            });
        });
        ui.add_space(crate::app::theme::space::SM);

        let narrow = ui.available_width() < 780.0;
        let has_detail = state.creating.is_some() || state.editing.is_some() || state.delete.is_some() || state.selected.is_some();
        if narrow && has_detail {
            if widgets::link(ui, tr!("workspaces-all-workspaces"), crate::app::theme::text::SMALL).clicked() {
                state.selected = None;
                state.creating = None;
                state.editing = None;
                state.delete = None;
            }
            ui.add_space(crate::app::theme::space::SM);
            let height = ui.available_height();
            ui.allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::top_down(egui::Align::Min), |ui| {
                self.workspaces_detail_pane(ui, state, &workspaces, &mut actions);
            });
        } else {
            let height = ui.available_height();
            let list_width = if narrow { ui.available_width() } else { 270.0 };
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(list_width, height), Layout::top_down(egui::Align::Min), |ui| {
                    self.workspaces_list_pane(ui, state, &workspaces, &mut actions);
                });
                if !narrow {
                    ui.add_space(crate::app::theme::space::MD);
                    let width = ui.available_width();
                    ui.allocate_ui_with_layout(vec2(width, height), Layout::top_down(egui::Align::Min), |ui| {
                        self.workspaces_detail_pane(ui, state, &workspaces, &mut actions);
                    });
                }
            });
        }

        if actions.import_editor {
            let dialog = craft_dialogs::FileDialog::open().title(tr!("workspaces-choose-a-code-workspace-file")).filter(tr!("workspaces-editor-workspace"), &["code-workspace"]);
            self.pickers.ask(dialog, Pick::ImportEditorWorkspace);
        }
        if actions.import_gitcraft {
            self.pick_workspace_import();
        }
        if actions.refresh {
            self.refresh_workspace_views();
        }
        if let Some(id) = actions.select {
            state.selected = Some(id.clone());
            state.creating = None;
            state.editing = None;
            state.delete = None;
            self.settings.set("activeWorkspace", &id);
        }
        if let Some(id) = actions.edit
            && let Some(form) = workspaces.iter()
                .find(|record| record["id"].as_str() == Some(id.as_str()))
                .and_then(|record| Editing::from_record(record, profile.clone()))
        {
            state.selected = Some(id.clone());
            state.editing = Some(form);
            state.creating = None;
            state.delete = None;
            self.settings.set("activeWorkspace", &id);
        }
        if actions.new {
            state.creating = Some(self.new_workspace_form());
            state.editing = None;
            state.delete = None;
        }
        if actions.cancel_create {
            state.creating = None;
        }
        if actions.cancel_edit {
            state.editing = None;
        }
        if actions.save_edit {
            self.save_workspace_form(&mut state.editing);
        }
        if let Some(id) = actions.export {
            self.pick_workspace_export(&id);
        }
        if let Some(id) = actions.remove {
            state.delete = Some(id);
            state.creating = None;
            state.editing = None;
        }
        if actions.cancel_delete {
            state.delete = None;
        }
        if actions.create
            && let Some(form) = state.creating.take() {
                let name = form.name.trim().to_owned();
                let paths = form.candidates.iter().filter(|path| form.selected.contains(*path)).cloned().collect();
                if let Some(id) = self.create_workspace(&name, paths) {
                    self.select_workspace(&id);
                    state.selected = Some(id.clone());
                    self.toast(true, tr!("workspaces-created-the-workspace", name = name));
                } else {
                    state.creating = Some(form);
                }
            }
        if actions.confirm_delete && let Some(id) = state.delete.take() {
            self.confirm_workspace_removal(state, &id);
        }
    }

    fn confirm_workspace_removal(&mut self, state: &mut PageUi, id: &str) {
        let selected = state.selected.as_deref() == Some(id);
        let profile = self.settings.profile_id();
        if !self.delete_workspace(id) {
            if self.settings.profile_id() == profile && self.workspace_record(id).is_some() {
                state.delete = Some(id.to_owned());
            }
            return;
        }
        if selected {
            // The save may have retried against a newer list from another window.
            state.selected = self.settings.value("workspaces").and_then(|list| list.as_array())
                .and_then(|list| list.iter().find_map(|record| record["id"].as_str()))
                .map(str::to_owned);
            self.settings.set("activeWorkspace", &state.selected);
        }
    }

    fn workspaces_list_pane(&mut self, ui: &mut Ui, state: &mut PageUi, workspaces: &[serde_json::Value], actions: &mut Actions) {
        let c = p();
        let width = (ui.available_width() - 40.0).max(80.0);
        ui.horizontal(|ui| {
            widgets::field(ui, &mut state.query, tr!("workspaces-search-workspaces"), width, crate::app::theme::size::CONTROL, crate::app::theme::text::BODY);
            if widgets::button_labeled(ui, Kind::Default, Some(Icon::RotateCcw), "", tr!("repo-refresh"), crate::app::theme::size::CONTROL, true)
                .tip(tr!("repo-read-branch-and-working-copy-status"))
                .clicked()
            {
                actions.refresh = true;
            }
        });
        ui.add_space(crate::app::theme::space::SM);
        let needle = state.query.trim().to_lowercase();
        let shown: Vec<&serde_json::Value> = workspaces.iter()
            .filter(|record| needle.is_empty() || record["name"].as_str().unwrap_or("").to_lowercase().contains(&needle))
            .collect();
        if shown.is_empty() {
            ui.add_space(crate::app::theme::space::SM);
            let message = if workspaces.is_empty() {
                tr!("workspaces-no-workspaces-yet-create-one-to")
            } else {
                tr!("workspaces-no-workspaces-match-this-search")
            };
            ui.label(RichText::new(message).size(text::SMALL).color(c.fg3));
            return;
        }
        let height = (ui.available_height() - 4.0).max(100.0);
        egui::ScrollArea::vertical().id_salt("workspace_list").max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            for record in shown {
                let Some(id) = record["id"].as_str() else { continue };
                let name = record["name"].as_str().unwrap_or(tr!("workspaces-workspace"));
                let repos = workspace::repos(record);
                let missing = repos.iter().filter(|repo| !repo.is_local()).count();
                let selected = state.selected.as_deref() == Some(id);
                let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
                response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
                let hovered = response.hovered() || ui.rect_contains_pointer(rect);
                if selected {
                    ui.painter().rect_filled(rect, CornerRadius::same(crate::app::theme::radius::MD), c.selrow);
                    ui.painter().rect_filled(Rect::from_min_size(rect.min, vec2(3.0, rect.height())), CornerRadius::ZERO, ACCENT);
                } else if hovered {
                    ui.painter().rect_filled(rect, CornerRadius::same(crate::app::theme::radius::MD), c.hoverrow);
                }
                widgets::focus_ring(ui, &response, rect.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
                let glyph = Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), vec2(14.0, 14.0));
                icons::paint(ui, glyph, Icon::Layers, 14.0, color_of(record));
                let room = (rect.width() - 96.0).max(60.0);
                let name_galley = widgets::fit(ui, name, super::fonts::semibold(text::ROW), c.fg, room);
                ui.painter().galley(pos2(rect.left() + 34.0, rect.center().y - 8.0 - name_galley.size().y / 2.0), name_galley, c.fg);
                let detail = if missing > 0 { tr!("workspaces-repository-count-missing", count = repos.len(), missing = missing) } else { tr!("workspaces-repository-count", count = repos.len()) };
                let detail_galley = widgets::fit(ui, &detail, FontId::proportional(text::CAPTION), if missing > 0 { WARN } else { c.fg3 }, room);
                ui.painter().galley(pos2(rect.left() + 34.0, rect.center().y + 8.0 - detail_galley.size().y / 2.0), detail_galley, if missing > 0 { WARN } else { c.fg3 });
                // Always there for the keyboard; drawn while the row is hovered or selected.
                {
                    let shown = hovered || selected;
                    let mut right = rect.right() - 8.0;
                    for (icon, tip, what) in [
                        (Icon::Trash2, tr!("workspaces-delete-workspace"), 2_u8),
                        (Icon::Upload, tr!("workspaces-export-workspace"), 1),
                        (Icon::Pencil, tr!("workspaces-edit-workspace"), 0),
                    ] {
                        let area = Rect::from_center_size(pos2(right - 11.0, rect.center().y), vec2(24.0, 24.0));
                        let hit = super::widgets::icon_button_at(ui, area, ui.scope_id().with(("workspace_list_action", id, what)), icon, tip, shown);
                        if hit.clicked() {
                            match what {
                                0 => actions.edit = Some(id.to_owned()),
                                1 => actions.export = Some(id.to_owned()),
                                _ => actions.remove = Some(id.to_owned()),
                            }
                        }
                        right -= 24.0;
                    }
                }
                if response.clicked() {
                    actions.select = Some(id.to_owned());
                }
                ui.add_space(2.0);
            }
        });
    }

    fn workspaces_detail_pane(&mut self, ui: &mut Ui, state: &mut PageUi, workspaces: &[serde_json::Value], actions: &mut Actions) {
        let c = p();
        if let Some(form) = &mut state.editing {
            self.workspace_edit_form(ui, form, actions);
            return;
        }
        if let Some(form) = &mut state.creating {
            self.workspace_create_form(ui, form, actions);
            return;
        }
        if let Some(id) = state.delete.clone() {
            let name = workspaces.iter().find(|record| record["id"].as_str() == Some(id.as_str()))
                .and_then(|record| record["name"].as_str()).unwrap_or(tr!("workspaces-this-workspace")).to_owned();
            widgets::callout(Some(BAD)).inner_margin(crate::app::theme::space::LG as i8).show(ui, |ui| {
                    ui.set_width(ui.available_width().min(560.0));
                    ui.label(RichText::new(tr!("workspaces-delete-the-workspace", name = name)).font(crate::app::fonts::semibold(text::TITLE)).color(c.fg));
                    ui.add_space(crate::app::theme::space::XS);
                    ui.label(RichText::new(tr!("workspaces-its-repositories-stay-on-disk-only")).size(text::SMALL).color(c.fg3));
                    ui.add_space(crate::app::theme::space::SM);
                    // Actions on the right, Cancel first and the delete last, as in a dialog footer.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, Kind::Danger, None, tr!("workspaces-delete-workspace"), crate::app::theme::size::CONTROL, true).clicked() {
                            actions.confirm_delete = true;
                        }
                        if widgets::button(ui, Kind::Default, None, tr!("workspaces-cancel"), crate::app::theme::size::CONTROL, true).clicked() {
                            actions.cancel_delete = true;
                        }
                    });
                });
            return;
        }
        let Some(id) = state.selected.clone() else {
            ui.add_space(crate::app::theme::space::XL);
            ui.label(RichText::new(tr!("workspaces-select-a-workspace-to-see-its")).size(text::ROW).color(c.fg3));
            return;
        };
        if self.workspace_detail(ui, &id)
            && let Some(form) = workspaces.iter()
                .find(|record| record["id"].as_str() == Some(id.as_str()))
                .and_then(|record| Editing::from_record(record, self.settings.profile_id()))
        {
            state.editing = Some(form);
        }
    }

    fn workspace_edit_form(&mut self, ui: &mut Ui, form: &mut Editing, actions: &mut Actions) {
        let c = p();
        egui::Frame::new().fill(c.white(0.03)).stroke(Stroke::new(1.0, c.white(0.08)))
            .corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(crate::app::theme::space::LG as i8).show(ui, |ui| {
                ui.set_width(ui.available_width().min(620.0));
                ui.label(RichText::new(tr!("workspaces-edit-workspace")).font(crate::app::fonts::semibold(text::TITLE)).color(c.fg));
                ui.add_space(crate::app::theme::space::SM);
                widgets::field(ui, &mut form.name, tr!("workspaces-workspace-name"), ui.available_width().min(380.0), crate::app::theme::size::CONTROL, crate::app::theme::text::BODY);
                ui.add_space(crate::app::theme::space::SM);
                ui.label(RichText::new(tr!("repo-workspace-colour")).size(text::CAPTION).color(c.fg2));
                ui.add_space(crate::app::theme::space::XS);
                ui.horizontal(|ui| {
                    let (preview, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                    icons::paint(ui, preview, Icon::Layers, 16.0, super::widgets::lane_color(form.color));
                    ui.add_space(2.0);
                    for index in 0..super::widgets::LANE_COLORS.len() {
                        let color = super::widgets::lane_color(index);
                        let (rect, hit) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                        let label = tr!("repo-colour", number = index + 1);
                        hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, form.color == index, &label));
                        widgets::focus_ring(ui, &hit, rect, CornerRadius::same(crate::app::theme::radius::LG));
                        let hit = hit.tip(label);
                        ui.painter().circle_filled(rect.center(), 7.0, color);
                        if form.color == index {
                            ui.painter().circle_stroke(rect.center(), 9.5, Stroke::new(1.5, c.white(0.9)));
                        }
                        if hit.clicked() {
                            form.color = index;
                        }
                    }
                });
                ui.add_space(crate::app::theme::space::SM);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, Kind::Primary, None, tr!("workspaces-save-changes"), crate::app::theme::size::CONTROL, !form.name.trim().is_empty()).clicked() {
                        actions.save_edit = true;
                    }
                    if widgets::button(ui, Kind::Default, None, tr!("workspaces-cancel"), crate::app::theme::size::CONTROL, true).clicked() {
                        actions.cancel_edit = true;
                    }
                });
            });
    }

    fn workspace_create_form(&mut self, ui: &mut Ui, form: &mut Creating, actions: &mut Actions) {
        let c = p();
        egui::Frame::new().fill(c.white(0.03)).stroke(Stroke::new(1.0, c.white(0.08)))
            .corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(crate::app::theme::space::LG as i8).show(ui, |ui| {
                ui.set_width(ui.available_width().min(620.0));
                ui.label(RichText::new(tr!("workspaces-new-workspace")).font(crate::app::fonts::semibold(text::TITLE)).color(c.fg));
                ui.add_space(crate::app::theme::space::SM);
                widgets::field(ui, &mut form.name, tr!("workspaces-workspace-name"), ui.available_width().min(380.0), crate::app::theme::size::CONTROL, crate::app::theme::text::BODY);
                ui.add_space(crate::app::theme::space::SM);
                if form.candidates.is_empty() {
                    ui.label(RichText::new(tr!("workspaces-open-or-clone-some-repositories-first")).size(text::SMALL).color(c.fg3));
                } else {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr!("workspaces-repositories")).size(text::CAPTION).color(c.fg2));
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::button(ui, widgets::Kind::Default, None, tr!("workspaces-clear"), crate::app::theme::size::CONTROL_XS, true).clicked() {
                                form.selected.clear();
                            }
                            if widgets::button(ui, widgets::Kind::Default, None, tr!("workspaces-select-all"), crate::app::theme::size::CONTROL_XS, true).clicked() {
                                form.selected.extend(form.candidates.iter().cloned());
                            }
                        });
                    });
                    let height = (ui.available_height() - 120.0).clamp(80.0, 220.0);
                    egui::ScrollArea::vertical().id_salt("workspace_create_repos").max_height(height).auto_shrink([false, true]).show(ui, |ui| {
                        for path in &form.candidates {
                            ui.horizontal(|ui| {
                                let mut on = form.selected.contains(path);
                                if widgets::checkbox(ui, &mut on, &super::folder_name(path), crate::app::theme::text::SMALL).clicked() {
                                    if on {
                                        form.selected.insert(path.clone());
                                    } else {
                                        form.selected.remove(path);
                                    }
                                }
                                ui.add(egui::Label::new(RichText::new(path).size(text::MICRO).color(c.fg3)).truncate());
                            });
                        }
                    });
                }
                ui.add_space(crate::app::theme::space::SM);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, Kind::Primary, None, tr!("workspaces-create-workspace"), crate::app::theme::size::CONTROL, !form.name.trim().is_empty()).clicked() {
                        actions.create = true;
                    }
                    if widgets::button(ui, Kind::Default, None, tr!("workspaces-cancel"), crate::app::theme::size::CONTROL, true).clicked() {
                        actions.cancel_create = true;
                    }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::StartOptions;

    #[test]
    fn creating_a_workspace_stores_each_repository_remote() {
        let base = tempfile::tempdir().unwrap();
        let dir = base.path().join("project");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(gitcraft_core::git::run(&dir, &["init", "-b", "main"]).ok);
        assert!(gitcraft_core::git::run(&dir, &["remote", "add", "origin", "https://example.test/team/project.git"]).ok);
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        let path = dir.to_string_lossy().into_owned();
        let id = app.create_workspace("Alpha", vec![path.clone(), path]).unwrap();
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        let record = workspaces.iter().find(|record| record["id"].as_str() == Some(id.as_str())).unwrap();
        assert_eq!(record["name"], "Alpha");
        let repos = workspace::repos(record);
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].remote, "https://example.test/team/project.git");
    }

    #[test]
    fn workspace_colours_are_stored_and_editable() {
        let list = vec![
            serde_json::json!({"id": "a", "color": 0}),
            serde_json::json!({"id": "b", "color": 2}),
        ];
        assert_eq!(next_color_index(&list), 1);
        assert_eq!(color_of(&list[0]), super::super::widgets::lane_color(0));
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [], "color": 0}]));
        assert!(!app.set_workspace_color("missing", 4));
        assert!(app.set_workspace_color("a", 4));
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(color_of(&workspaces[0]), super::super::widgets::lane_color(4));
    }

    #[test]
    fn deleting_the_last_survivor_does_not_reselect_a_workspace_removed_elsewhere() {
        use crate::settings::Store;
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut other = Store::open_at(file.clone());
        other.set("workspaces", json!([{"id":"a"},{"id":"b"}]));
        other.set("activeWorkspace", "b");
        other.flush().unwrap();
        let mut app = App::new(&cc, StartOptions::default(), Store::open_at(file.clone()));
        let mut state = PageUi { selected: Some("b".into()), ..PageUi::default() };
        other.set("workspaces", json!([{"id":"b"}]));
        other.flush().unwrap();
        app.confirm_workspace_removal(&mut state, "b");
        app.settings.flush().unwrap();
        assert_eq!(state.selected, None);
        let disk = Store::open_at(file);
        assert_eq!(disk.value("workspaces"), Some(&json!([])));
        assert_eq!(disk.value("activeWorkspace"), Some(&json!(null)));
    }

    #[test]
    fn workspace_operations_replay_only_when_their_record_is_unchanged() {
        use crate::settings::Store;
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut other = Store::open_at(file.clone());
        other.set("workspaces", json!([{"id":"a","name":"A"},{"id":"b","name":"B"}]));
        other.flush().unwrap();
        let mut app = App::new(&cc, StartOptions::default(), Store::open_at(file.clone()));
        other.set("workspaces", json!([{"id":"a","name":"New"},{"id":"b","name":"B"}]));
        other.flush().unwrap();
        assert!(app.set_workspace_color("b", 2));
        assert_eq!(Store::open_at(file.clone()).value("workspaces").unwrap()[1]["color"], 2);
        assert!(app.delete_workspace("b"));
        let mut disk = Store::open_at(file.clone());
        assert_eq!(disk.value("workspaces").unwrap(), &json!([{"id":"a","name":"New"}]));
        disk.set("workspaces", json!([{"id":"a","name":"Newer"}]));
        disk.flush().unwrap();
        let mut state = PageUi { selected: Some("a".into()), ..PageUi::default() };
        app.confirm_workspace_removal(&mut state, "a");
        assert_eq!(state.delete.as_deref(), Some("a"));
        assert_eq!(Store::open_at(file).value("workspaces").unwrap()[0]["name"], "Newer");
    }

    #[test]
    fn workspace_edit_cannot_overwrite_a_newer_list_or_another_profile() {
        use crate::settings::Store;
        use serde_json::json;

        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        for scenario in ["membership", "deletion", "switch", "queued", "reloaded"] {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("settings.json");
            let mut writer = Store::open_at(file.clone());
            writer.set_root("profiles", json!([{"id":"a"}, {"id":"b"}]));
            writer.set_root("activeProfile", "a");
            let original = json!([{"id":"shared", "name":"Alpha", "repos":["/one"]}]);
            writer.set("workspaces", &original);
            writer.flush().unwrap();
            let mut editor = App::new(&ctx, StartOptions::default(), Store::open_at(file.clone()));
            let latest = match scenario {
                "deletion" => json!([]),
                "queued" => {
                    editor.settings.set("workspaces", json!([{"id":"shared", "name":"Alpha", "repos":["/queued"]}]));
                    editor.settings.set("theme", "light");
                    json!([])
                }
                "reloaded" => json!([{"id":"shared", "name":"Newer", "repos":["/one"]}]),
                "switch" => {
                    writer.set_root("activeProfile", "b");
                    original.clone()
                }
                _ => json!([{"id":"shared", "name":"Alpha", "repos":["/one", "/two"]}]),
            };
            writer.set("workspaces", &latest);
            writer.flush().unwrap();
            let mut draft = Editing::from_record(&original[0], editor.settings.profile_id());
            draft.as_mut().unwrap().name = "Renamed".into();
            draft.as_mut().unwrap().color = 3;
            if scenario == "reloaded" {
                editor.settings = Store::open_at(file.clone());
            }
            editor.save_workspace_form(&mut draft);
            assert_eq!(draft.as_ref().unwrap().name, "Renamed");
            assert_eq!(draft.as_ref().unwrap().color, 3);
            editor.settings.flush().unwrap();
            let reopened = Store::open_at(file);
            assert_eq!(reopened.value("workspaces"), Some(&latest), "{scenario}");
            if scenario == "queued" {
                assert_eq!(reopened.string("theme", ""), "light");
            }
            if scenario == "membership" {
                editor.save_workspace_form(&mut draft);
                assert!(draft.is_none());
                let saved = Store::open_at(dir.path().join("settings.json"));
                let record = &saved.value("workspaces").unwrap()[0];
                assert_eq!(record["name"], "Renamed");
                assert_eq!(record["repos"], latest[0]["repos"]);
            }
        }
    }

    #[test]
    fn editing_a_workspace_changes_its_name_and_colour_only() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([
            {"id": "a", "name": "Alpha", "repos": ["/alpha"], "color": 0},
            {"id": "b", "name": "Beta", "repos": ["/beta"], "color": 1},
        ]));
        app.update_workspace_details("a", Some("  Renamed  "), Some(6));
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(workspaces[0]["name"], "Renamed");
        assert_eq!(color_of(&workspaces[0]), super::super::widgets::lane_color(6));
        assert_eq!(workspace::paths(&workspaces[0]), ["/alpha"]);
        assert_eq!(workspaces[1]["name"], "Beta");
        // An empty name is refused and leaves the workspace as it was.
        app.update_workspace_details("a", Some("   "), Some(2));
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(workspaces[0]["name"], "Renamed");
        assert_eq!(color_of(&workspaces[0]), super::super::widgets::lane_color(6));
    }

    #[test]
    fn selecting_another_workspace_or_switching_profile_closes_the_edit_form() {
        let ctx_egui = egui::Context::default();
        let ctx = eframe::CreationContext::_new_kittest(ctx_egui.clone());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([
            {"id": "a", "name": "Alpha", "repos": [], "color": 0},
            {"id": "b", "name": "Beta", "repos": [], "color": 1},
        ]));
        app.workspaces_page.selected = Some("a".into());
        let alpha = app.workspace_record("a").unwrap();
        app.workspaces_page.editing = Editing::from_record(&alpha, app.settings.profile_id());
        app.select_workspace("a");
        assert!(app.workspaces_page.editing.is_some());
        app.select_workspace("b");
        assert!(app.workspaces_page.editing.is_none());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [], "color": 0}]));
        let alpha = app.workspace_record("a").unwrap();
        app.workspaces_page.editing = Editing::from_record(&alpha, app.settings.profile_id());
        app.settings.set("keepGitconfigUpdated", false);
        app.settings.set_root("profiles", serde_json::json!([
            {"id": "p1", "name": "One", "icon": 0, "settings": {"keepGitconfigUpdated": false}},
            {"id": "p2", "name": "Two", "icon": 1, "settings": {"keepGitconfigUpdated": false}},
        ]));
        app.settings.set_root("activeProfile", "p1");
        app.switch_profile(1);
        assert!(app.workspaces_page.editing.is_none());
        // Another window switching to a copied profile also closes the draft on reload.
        app.settings.set_root("activeProfile", "p1");
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [], "color": 0}]));
        let alpha = app.workspace_record("a").unwrap();
        app.workspaces_page.editing = Editing::from_record(&alpha, "p1".into());
        app.settings.set_root("activeProfile", "p2");
        let mut output = ctx_egui.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0))),
            ..Default::default()
        }, |ui| app.workspaces_page(ui));
        output.textures_delta.clear();
        assert!(app.workspaces_page.editing.is_none());
    }

    #[test]
    fn reopening_a_closed_workspaces_tab_reuses_the_open_one() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.open_workspaces_tab();
        let first = app.active;
        app.close_tab(first);
        app.open_workspaces_tab();
        let second = app.active;
        assert_ne!(first, second);
        app.reopen_tab();
        assert_eq!(app.active, second);
        assert_eq!(app.tabs.iter().filter(|tab| tab.kind == TabKind::Workspaces).count(), 1);
    }

    #[test]
    fn deleting_a_workspace_keeps_the_repositories_and_clears_its_selection() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([
            {"id": "a", "name": "Alpha", "repos": ["/alpha"]},
            {"id": "b", "name": "Beta", "repos": ["/beta"]},
        ]));
        app.settings.set("activeWorkspace", "a");
        app.select_workspace("a");
        assert_eq!(app.workspaces_page.selected.as_deref(), Some("a"));
        app.delete_workspace("a");
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(workspaces.len(), 1);
        assert_eq!(workspaces[0]["id"], "b");
        assert_eq!(app.settings.value("activeWorkspace"), Some(&serde_json::Value::Null));
    }

    #[test]
    fn double_clicking_a_repository_opens_it() {
        let base = tempfile::tempdir().unwrap();
        let dir = base.path().join("project");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(gitcraft_core::git::run(&dir, &["init", "-b", "main"]).ok);
        // macOS /var and Windows extended paths are the same folder under another spelling.
        let dir = dir.canonicalize().unwrap();
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [
            {"path": dir.to_string_lossy(), "name": "project"},
        ]}]));
        app.select_workspace("a");
        let render = |app: &mut App, events, time| ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0))),
            time: Some(time),
            events,
            ..Default::default()
        }, |ui| app.workspaces_page(ui));
        render(&mut app, vec![], 1.0).textures_delta.clear();
        let mut output = render(&mut app, vec![], 1.0);
        let pos = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "project" => Some(text.visual_bounding_rect().center()),
            _ => None,
        }).expect("the repository row is shown");
        output.textures_delta.clear();
        let click = |pos, time| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0))),
            time: Some(time),
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE },
                egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE },
            ],
            ..Default::default()
        };
        ctx.run_ui(click(pos, 1.0), |ui| app.workspaces_page(ui)).textures_delta.clear();
        ctx.run_ui(click(pos, 1.1), |ui| app.workspaces_page(ui)).textures_delta.clear();
        let mut waited = 0;
        let mut opened = false;
        while waited < 200 {
            for message in app.inbox.take() {
                app.handle(message);
            }
            if app.tabs.iter().any(|tab| tab.path().is_some_and(|path| crate::app::same_folder(path, &dir.to_string_lossy()))) {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            waited += 1;
        }
        assert!(opened, "double-clicking the repository should open its tab");
    }

    #[test]
    fn selecting_a_workspace_shows_its_repositories_in_the_page() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": ["/alpha", "/beta"]}]));
        app.open_workspaces_tab();
        let render = |app: &mut App| ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0))),
            ..Default::default()
        }, |ui| app.workspaces_page(ui));
        render(&mut app).textures_delta.clear();
        let mut output = render(&mut app);
        let texts = |output: &egui::FullOutput| -> Vec<String> {
            output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            }).collect()
        };
        let first = texts(&output);
        output.textures_delta.clear();
        assert!(first.iter().any(|text| text == "Alpha"));
        assert!(first.iter().any(|text| text.starts_with("2 repositories")));
        assert!(first.iter().any(|text| text == "New workspace"));
        assert!(first.iter().any(|text| text.contains("Select a workspace")));

        app.select_workspace("a");
        render(&mut app).textures_delta.clear();
        let mut output = render(&mut app);
        let selected = texts(&output);
        output.textures_delta.clear();
        assert!(selected.iter().any(|text| text == "alpha"));
        assert!(selected.iter().any(|text| text == "beta"));
        assert!(selected.iter().any(|text| text == "Add repositories"));
        assert!(selected.iter().any(|text| text == "Edit workspace"));

        let record = app.workspace_record("a").unwrap();
        app.workspaces_page.editing = Editing::from_record(&record, app.settings.profile_id());
        render(&mut app).textures_delta.clear();
        let mut output = render(&mut app);
        let editing = texts(&output);
        output.textures_delta.clear();
        assert!(editing.iter().any(|text| text == "Edit workspace"));
        assert!(editing.iter().any(|text| text == "Save changes"));
        assert!(editing.iter().any(|text| text == "Workspace colour"));
    }
}
