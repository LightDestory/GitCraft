//! The workspace dashboard: repositories, their status and multi-repository actions.

use super::dialogs::{Body, Dialog, Field, FieldKind, Pick};
use super::App;
use super::icons::{self, Icon};
use super::manage::{CheckedRepository, RepositoryReads};
use super::theme::{ACCENT, BAD, GOOD, WARN, p};
use super::widgets::{self, Kind, Tip};
use egui::{Align, CornerRadius, FontId, Layout, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use gitcraft_core::hosting_api::HostedRepo;
use gitcraft_core::workspace::{self, WorkspaceRepo};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use crate::app::theme::text;

#[derive(Clone, Copy, PartialEq, Default)]
enum Filter {
    #[default]
    All,
    Changes,
    Behind,
    Missing,
}

impl Filter {
    fn label(self) -> &'static str {
        match self {
            Filter::All => tr!("repo-all"),
            Filter::Changes => tr!("repo-changes"),
            Filter::Behind => tr!("repo-behind"),
            Filter::Missing => tr!("repo-missing"),
        }
    }
}

/// What an open workspace tab keeps between frames.
#[derive(Default)]
pub(super) struct WorkspaceUi {
    query: String,
    filter: Filter,
    reads: Arc<Mutex<RepositoryReads>>,
}

impl WorkspaceUi {
    fn refresh(&self) {
        self.reads.lock().unwrap_or_else(|error| error.into_inner()).refresh();
    }
}

/// The hosting repositories being chosen for a workspace.
pub(super) struct HostedPicker {
    workspace: String,
    query: String,
    services: Vec<HostedService>,
    selected: HashSet<String>,
    /// Repositories whose protocol differs from `default_ssh`, by repository key.
    protocols: HashMap<String, bool>,
    /// Whether the next added repository uses SSH unless it has its own choice.
    default_ssh: bool,
    /// Whether the added repositories are cloned right away.
    clone_after: bool,
    /// Counts openings, so a reply for an earlier picker is dropped.
    request: u64,
}

struct HostedService {
    id: String,
    label: String,
    connected: bool,
    loading: bool,
    repos: Vec<HostedRepo>,
    error: Option<String>,
}

fn repo_key(service: &str, repo: &HostedRepo) -> String {
    let identity = if !repo.full_name.is_empty() {
        repo.full_name.clone()
    } else if !repo.https_url.is_empty() {
        repo.https_url.clone()
    } else {
        repo.ssh_url.clone()
    };
    format!("{service}:{identity}")
}

fn uses_ssh(protocols: &HashMap<String, bool>, default_ssh: bool, service: &str, repo: &HostedRepo) -> bool {
    protocols.get(&repo_key(service, repo)).copied().unwrap_or(default_ssh)
}

fn remote_for(picker: &HostedPicker, service: &str, repo: &HostedRepo) -> String {
    if uses_ssh(&picker.protocols, picker.default_ssh, service, repo) && !repo.ssh_url.is_empty() {
        repo.ssh_url.clone()
    } else if !repo.https_url.is_empty() {
        repo.https_url.clone()
    } else {
        repo.ssh_url.clone()
    }
}

fn selected_remote_repos(picker: &HostedPicker) -> Vec<WorkspaceRepo> {
    let mut selected = Vec::new();
    for service in picker.services.iter().filter(|service| service.connected && !service.loading && service.error.is_none()) {
        for repo in &service.repos {
            if !picker.selected.contains(&repo_key(&service.id, repo)) {
                continue;
            }
            let remote = remote_for(picker, &service.id, repo);
            let name = if repo.name.is_empty() { workspace::name_from_remote(&remote) } else { repo.name.clone() };
            selected.push(WorkspaceRepo { path: String::new(), remote, name });
        }
    }
    selected
}

fn service_icon(id: &str) -> Icon {
    if id.starts_with("github") { Icon::Github }
    else if id.starts_with("gitlab") { Icon::Gitlab }
    else { Icon::Cloud }
}

#[derive(Clone, Default)]
struct Status {
    branch: Option<String>,
    changes: usize,
    conflicted: bool,
    ahead: u32,
    behind: u32,
    unavailable: Option<String>,
    fresh: bool,
}

enum RowAction {
    Open(String),
    Fetch(String),
    Pull(String),
    Folder(String),
    Remove(String),
    Clone(String),
    Locate(String),
}

/// Distinct local clones can have the same origin. Keep the old path
/// through the folder picker and any asynchronous clone result.
fn repo_identity(repo: &WorkspaceRepo) -> String {
    if repo.path.is_empty() { repo.remote.clone() } else { repo.path.clone() }
}

pub(super) fn repo_matches(repo: &WorkspaceRepo, identity: &str) -> bool {
    if repo.path.is_empty() {
        !repo.remote.is_empty() && workspace::same_remote(&repo.remote, identity)
    } else {
        super::same_folder(&repo.path, identity)
    }
}

impl App {
    pub(super) fn workspace_record(&self, id: &str) -> Option<serde_json::Value> {
        let list: Vec<serde_json::Value> = self.settings.get("workspaces")?;
        list.into_iter().find(|record| record["id"].as_str() == Some(id))
    }

    fn update_workspace(&mut self, id: &str, then: impl FnOnce(&mut Vec<WorkspaceRepo>)) -> bool {
        let mut list: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        let Some(index) = list.iter().position(|record| record["id"].as_str() == Some(id)) else {
            self.toast(false, tr!("workspaces-concurrent-edit"));
            return false;
        };
        let name = list[index]["name"].as_str().unwrap_or(tr!("repo-workspace")).to_owned();
        let color = list[index].get("color").cloned().filter(|value| !value.is_null());
        let mut repos = workspace::repos(&list[index]);
        let original = repos.clone();
        then(&mut repos);
        if repos == original {
            if let Err(error) = self.settings.verify_workspace_details(id, &list[index]) {
                self.toast(false, error);
                return false;
            }
            return true;
        }
        let record = &mut list[index];
        *record = workspace::record(id, &name, &repos);
        if let Some(color) = color {
            record["color"] = color;
        }
        if !self.commit_workspace_record(id, list) { return false; }
        *self.workspace_revision.entry(id.to_owned()).or_default() += 1;
        self.workspace_members_changed(id);
        true
    }

    /// Link a workspace entry to a folder. A clone result does not replace a newer Locate choice.
    fn workspace_link(&mut self, id: &str, identity: &str, path: &str, overwrite: bool) -> bool {
        let mut linked = false;
        self.update_workspace(id, |repos| {
            if let Some(repo) = repos.iter_mut().find(|repo| repo_matches(repo, identity))
                && (overwrite || repo.path.is_empty() || !repo.is_local() || super::same_folder(&repo.path, path))
            {
                repo.path = path.to_owned();
                linked = true;
            }
        }) && linked
    }

    fn workspace_remove(&mut self, id: &str, identity: &str) -> bool {
        let mut removed = false;
        self.update_workspace(id, |repos| {
            let index = repos.iter().position(|repo| !repo.path.is_empty() && super::same_folder(&repo.path, identity))
                .or_else(|| repos.iter().position(|repo| repo.path.is_empty() && repo_matches(repo, identity)));
            if let Some(index) = index {
                repos.remove(index);
                removed = true;
            }
        }) && removed
    }

    pub(super) fn workspace_add(&mut self, id: &str, added: Vec<WorkspaceRepo>) -> bool {
        self.workspace_add_count(id, added).is_some()
    }

    /// Add repositories to a workspace, returning how many entries were added or updated.
    fn workspace_add_count(&mut self, id: &str, added: Vec<WorkspaceRepo>) -> Option<usize> {
        let mut added_count = 0;
        self.update_workspace(id, |repos| {
            for repo in added {
                let known = repos.iter_mut().find(|known| {
                    (!known.remote.is_empty() && !repo.remote.is_empty() && workspace::same_remote(&known.remote, &repo.remote))
                        || (!known.path.is_empty() && !repo.path.is_empty() && super::same_folder(&known.path, &repo.path))
                });
                match known {
                    Some(known) => {
                        let mut changed = false;
                        if !known.is_local() && !repo.path.is_empty() && known.path != repo.path {
                            known.path = repo.path;
                            changed = true;
                        }
                        if known.remote.is_empty() && !repo.remote.is_empty() {
                            known.remote = repo.remote;
                            changed = true;
                        }
                        if changed {
                            added_count += 1;
                        }
                    }
                    None => {
                        repos.push(repo);
                        added_count += 1;
                    }
                }
            }
        }).then_some(added_count)
    }

    /// Folders or files were dropped on the Workspaces tab: add their repositories to `id`.
    pub(super) fn workspace_dropped(&mut self, id: &str, entries: Vec<WorkspaceRepo>, failed: Vec<String>) {
        for path in failed {
            self.toast(false, tr!("dialogs-is-not-a-git-repository", path = path));
        }
        if entries.is_empty() || self.workspace_record(id).is_none() {
            return;
        }
        let count = entries.len();
        match self.workspace_add_count(id, entries) {
            Some(added) if added > 0 => self.toast(true, tr!("repo-added-repositories-to-workspace", count = added)),
            Some(_) => self.toast(true, tr!("repo-repositories-already-in-the-workspace", count = count)),
            None => {}
        }
    }

    /// Make every workspace dashboard read its repositories again, e.g. when its tab is opened.
    pub(super) fn refresh_workspace_views(&mut self) {
        for state in self.workspace_ui.values() {
            state.refresh();
        }
    }

    /// Show this workspace in the Workspaces tab and make it the current one.
    pub(super) fn select_workspace(&mut self, id: &str) {
        if self.workspace_record(id).is_none() {
            return;
        }
        self.open_workspaces_tab();
        if self.workspaces_page.selected.as_deref() != Some(id) {
            self.workspaces_page.editing = None;
        }
        self.workspaces_page.selected = Some(id.to_owned());
        self.settings.set("activeWorkspace", id);
    }

    /// The selected workspace's repositories, drawn in the Workspaces tab. Returns whether
    /// the person clicked Edit workspace.
    pub(super) fn workspace_detail(&mut self, ui: &mut Ui, id: &str) -> bool {
        let mut state = self.workspace_ui.remove(id).unwrap_or_default();
        let edit = self.workspace_body(ui, id, &mut state);
        self.workspace_ui.insert(id.to_owned(), state);
        edit
    }

    /// List the repositories of the connected hosting accounts, to add them without cloning.
    pub(super) fn open_hosted_picker(&mut self, workspace: &str) {
        let services = super::prefs_ui::SERVICES.iter().filter(|service| service.hosting).map(|service| {
            let cached = self.hosted_cache.get(service.id);
            HostedService {
                id: service.id.into(),
                label: service.label.into(),
                connected: cached.is_some(),
                loading: cached.is_none(),
                repos: cached.cloned().unwrap_or_default(),
                error: None,
            }
        }).collect();
        let request = super::unique_id();
        self.hosted_request = request;
        let default_ssh = self.settings.string("workspaceCloneProtocol", "https") == "ssh";
        self.hosted_picker = Some(HostedPicker {
            workspace: workspace.to_owned(),
            query: String::new(),
            services,
            selected: HashSet::new(),
            protocols: HashMap::new(),
            default_ssh,
            clone_after: true,
            request,
        });
        for service in super::prefs_ui::SERVICES.iter().filter(|service| service.hosting) {
            let id = service.id.to_owned();
            let workspace = workspace.to_owned();
            let inbox = self.inbox.clone();
            let ctx = self.ctx.clone();
            std::thread::spawn(move || {
                let (connected, result) = match gitcraft_core::hosting::has_connection(&id) {
                    Ok(true) => (true, gitcraft_core::hosting_api::repositories(&id)),
                    Ok(false) => (false, Ok(Vec::new())),
                    Err(error) => (false, Err(error)),
                };
                inbox.post(super::Msg::Apply(Box::new(move |app: &mut App| {
                    if app.hosted_request == request
                        && let Ok(repos) = &result
                    {
                        app.hosted_cache.insert(id.clone(), repos.clone());
                    }
                    let Some(picker) = app.hosted_picker.as_mut().filter(|picker| picker.workspace == workspace && picker.request == request) else { return };
                    let Some(index) = picker.services.iter().position(|service| service.id == id) else { return };
                    let keys: Option<HashSet<String>> = result.as_ref().ok().map(|repos| {
                        repos.iter().map(|repo| repo_key(&id, repo)).collect()
                    });
                    let service = &mut picker.services[index];
                    service.loading = false;
                    service.connected = connected;
                    match result {
                        Ok(repos) => service.repos = repos,
                        Err(error) => service.error = Some(error),
                    }
                    if let Some(keys) = keys {
                        let prefix = format!("{id}:");
                        picker.selected.retain(|key| !key.starts_with(&prefix) || keys.contains(key));
                    }
                })));
                ctx.request_repaint();
            });
        }
        self.show_hosted_picker_dialog();
    }

    fn show_hosted_picker_dialog(&mut self) {
        let draw = |app: &mut App, ui: &mut Ui| -> bool { app.hosted_picker_body(ui) };
        self.dialog = Some(Dialog::new(tr!("repo-add-from-hosting-services"), Body::Custom(Box::new(draw)))
            .width(760.0).resizable_height(460.0).cancel_label(tr!("repo-close")));
    }

    fn hosted_picker_body(&mut self, ui: &mut Ui) -> bool {
        let Some(mut picker) = self.hosted_picker.take() else { return true };
        let close = self.hosted_picker_ui(ui, &mut picker);
        if !close {
            self.hosted_picker = Some(picker);
        }
        close
    }

    fn hosted_picker_ui(&mut self, ui: &mut Ui, picker: &mut HostedPicker) -> bool {
        let c = p();
        if self.workspace_record(&picker.workspace).is_none() {
            return true;
        }
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 100.0).max(160.0);
            widgets::field(ui, &mut picker.query, tr!("repo-search-repositories"), width, crate::app::theme::size::CONTROL, crate::app::theme::text::BODY);
            let count = picker.selected.len();
            ui.label(RichText::new(tr!("workspaces-selected-count", count = count)).size(text::SMALL).color(if count > 0 { ACCENT } else { c.fg3 }));
        });
        ui.add_space(crate::app::theme::space::SM);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr!("repo-clone-with")).size(text::CAPTION).color(c.fg3));
            if let Some(i) = widgets::segmented(ui, ui.scope_id().with("clone_protocol"), None, crate::app::theme::size::CONTROL_SM, &[(None, "HTTPS"), (None, "SSH")], usize::from(picker.default_ssh)) {
                let ssh = i == 1;
                picker.default_ssh = ssh;
                self.settings.set("workspaceCloneProtocol", if ssh { "ssh" } else { "https" });
            }
            ui.label(RichText::new(tr!("repo-for-newly-added-repositories")).size(text::CAPTION).color(c.fg3));
        });
        ui.add_space(crate::app::theme::space::SM);
        let needle = picker.query.trim().to_lowercase();
        let HostedPicker { services, selected, protocols, default_ssh, clone_after, .. } = picker;
        let default_ssh = *default_ssh;
        // Keep the Add row inside the dialog, however many repositories are listed.
        let height = (ui.available_height() - 46.0).max(140.0);
        egui::ScrollArea::vertical().max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            if services.iter().all(|service| !service.loading && !service.connected && service.error.is_none()) {
                ui.add_space(crate::app::theme::space::LG);
                ui.label(RichText::new(tr!("repo-no-hosting-account-is-connected-connect")).size(text::ROW).color(c.fg3));
                return;
            }
            for service in services.iter_mut().filter(|service| service.connected || service.loading || service.error.is_some()) {
                ui.add_space(crate::app::theme::space::SM);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    icons::paint(ui, rect, service_icon(&service.id), 14.0, c.fg2);
                    ui.label(RichText::new(&service.label).size(text::SMALL).color(c.fg2));
                });
                ui.add_space(crate::app::theme::space::XS);
                if service.loading {
                    ui.label(RichText::new(tr!("repo-loading-repositories")).size(text::SMALL).color(c.fg3));
                    continue;
                }
                if let Some(error) = &service.error {
                    ui.add(egui::Label::new(RichText::new(error).size(text::SMALL).color(WARN)).wrap());
                    continue;
                }
                let repos: Vec<&HostedRepo> = service.repos.iter().filter(|repo| {
                    needle.is_empty() || format!("{} {}", repo.full_name, repo.description).to_lowercase().contains(&needle)
                }).collect();
                if repos.is_empty() {
                    ui.label(RichText::new(tr!("repo-no-repositories")).size(text::SMALL).color(c.fg3));
                }
                for repo in repos {
                    let key = repo_key(&service.id, repo);
                    if key.is_empty() {
                        continue;
                    }
                    ui.push_id(&key, |ui| {
                        ui.horizontal(|ui| {
                            let mut on = selected.contains(&key);
                            if widgets::checkbox(ui, &mut on, "", crate::app::theme::text::SMALL).clicked() {
                                if on {
                                    selected.insert(key.clone());
                                } else {
                                    selected.remove(&key);
                                }
                            }
                            let both = !repo.https_url.is_empty() && !repo.ssh_url.is_empty();
                            let room = (ui.available_width() - if both { 100.0 } else { 0.0 } - 48.0).max(100.0);
                            ui.allocate_ui_with_layout(vec2(room, 34.0), Layout::top_down(Align::Min), |ui| {
                                ui.add(egui::Label::new(RichText::new(&repo.full_name).size(text::ROW).color(c.fg)).truncate());
                                if !repo.description.is_empty() {
                                    ui.add(egui::Label::new(RichText::new(&repo.description).size(text::CAPTION).color(c.fg3)).truncate());
                                }
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if both {
                                    let ssh = uses_ssh(protocols, default_ssh, &service.id, repo);
                                    if let Some(i) = widgets::segmented(ui, ui.scope_id().with(("protocol", &key)), None, crate::app::theme::size::CONTROL_SM, &[(None, "HTTPS"), (None, "SSH")], usize::from(ssh)) {
                                        protocols.insert(key.clone(), i == 1);
                                    }
                                }
                                if repo.private {
                                    crate::app::widgets::badge(ui, tr!("repo-private"), crate::app::widgets::Tone::Neutral);
                                }
                            });
                        });
                        ui.add_space(crate::app::theme::space::XS);
                    });
                }
            }
        });
        ui.add_space(crate::app::theme::space::SM);
        let mut add = false;
        let mut connect = false;
        let count = services.iter().filter(|service| service.connected && !service.loading && service.error.is_none()).flat_map(|service| service.repos.iter().map(move |repo| (service, repo)))
            .filter(|(service, repo)| selected.contains(&repo_key(&service.id, repo)))
            .count();
        ui.horizontal(|ui| {
            let label = match count {
                0 => tr!("repo-add-repositories").to_owned(),
                count => tr!("repo-add-count-repositories", count = count),
            };
            if widgets::button(ui, Kind::Primary, Some(Icon::Plus), &label, crate::app::theme::size::CONTROL, count > 0).clicked() {
                add = true;
            }
            widgets::checkbox(ui, clone_after, tr!("repo-clone-after-adding"), crate::app::theme::text::SMALL);
            if services.iter().all(|service| !service.loading && !service.connected && service.error.is_none())
                && widgets::button(ui, Kind::Default, Some(Icon::Plug), tr!("repo-open-integrations"), crate::app::theme::size::CONTROL, true).clicked()
            {
                connect = true;
            }
        });
        let clone_after = *clone_after;
        if connect {
            self.open_prefs(Some("integrations"));
            return true;
        }
        if add {
            let workspace = picker.workspace.clone();
            let repos = selected_remote_repos(picker);
            if repos.is_empty() {
                self.toast(false, tr!("repo-select-at-least-one-repository"));
                return false;
            }
            let count = repos.len();
            let remotes: Vec<String> = repos.iter().map(|repo| repo.remote.clone()).filter(|remote| !remote.is_empty()).collect();
            let clone_now = clone_after && !remotes.is_empty();
            if !self.workspace_add(&workspace, repos) { return false; }
            self.select_workspace(&workspace);
            self.toast(true, tr!("repo-added-repositories-to-workspace", count = count));
            if clone_now {
                self.pick_folder(tr!("repo-choose-where-to-clone-the-new"), Pick::WorkspaceClone(workspace, Some(remotes)));
            }
            return true;
        }
        false
    }

    fn workspace_body(&mut self, ui: &mut Ui, id: &str, state: &mut WorkspaceUi) -> bool {
        let c = p();
        let Some(record) = self.workspace_record(id) else {
            ui.add_space(crate::app::theme::space::XL);
            ui.label(RichText::new(tr!("repo-this-workspace-no-longer-exists")).size(text::BODY).color(c.fg3));
            return false;
        };
        let repos = workspace::repos(&record);
        let visible_paths: Vec<String> = repos.iter().filter(|repo| repo.is_local()).map(|repo| repo.path.clone()).collect();
        App::check_repository_rows(&state.reads, &self.ctx, visible_paths.iter());
        let (generation, rows) = {
            let reads = state.reads.lock().unwrap_or_else(|error| error.into_inner());
            (reads.generation, reads.rows.clone())
        };
        let statuses: HashMap<String, Status> = rows.iter().map(|(path, read)| (path.clone(), status_of(read, generation))).collect();
        let mut changes = 0;
        let mut behind = 0;
        let mut missing = 0;
        let mut conflicts = 0;
        for repo in &repos {
            if !repo.is_local() {
                missing += 1;
                continue;
            }
            if let Some(status) = statuses.get(&repo.path).filter(|status| status.fresh) {
                conflicts += usize::from(status.conflicted);
                changes += usize::from(status.changes > 0);
                behind += usize::from(status.behind > 0);
            }
        }
        let cloneable = repos.iter().filter(|repo| !repo.is_local() && !repo.remote.is_empty()).count();
        let mut export = false;
        let mut edit = false;
        let mut add = false;
        let mut clone_missing = false;
        let mut open_all = false;
        let mut run: Option<(Vec<String>, bool)> = None;
        let mut action = None;

        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(tr!("workspaces-workspace-heading")).size(text::MICRO).color(c.fg3));
                ui.horizontal(|ui| {
                    let (swatch, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    let response = widgets::clickable(ui, swatch, ui.auto_id_with(("workspace_colour", id)), egui::Role::Button, tr!("repo-change-workspace-colour"), CornerRadius::same(crate::app::theme::radius::SM));
                    let response = response.tip(tr!("repo-change-workspace-colour"));
                    icons::paint(ui, swatch, Icon::Layers, 15.0, super::workspaces::color_of(&record));
                    let current = record["color"].as_u64();
                    egui::Popup::menu(&response).id(egui::Id::unique(("workspace_color", id)))
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                        ui.label(RichText::new(tr!("repo-workspace-colour")).size(text::CAPTION).color(c.fg3));
                        ui.horizontal_wrapped(|ui| {
                            for index in 0..super::widgets::LANE_COLORS.len() {
                                let color = super::widgets::lane_color(index);
                                let (rect, hit) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                                let label = tr!("repo-colour", number = index + 1);
                                hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, current == Some(index as u64), &label));
                                widgets::focus_ring(ui, &hit, rect, CornerRadius::same(crate::app::theme::radius::LG));
                                let hit = hit.tip(label);
                                ui.painter().circle_filled(rect.center(), 7.0, color);
                                if current == Some(index as u64) {
                                    ui.painter().circle_stroke(rect.center(), 9.5, Stroke::new(1.5, c.white(0.9)));
                                }
                                if hit.clicked() && self.set_workspace_color(id, index) {
                                    ui.close();
                                }
                            }
                        });
                    });
                    ui.label(RichText::new(record["name"].as_str().unwrap_or(tr!("repo-workspace"))).font(crate::app::fonts::semibold(text::PAGE)).color(c.fg));
                });
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::button(ui, Kind::Default, Some(Icon::Upload), tr!("repo-export"), crate::app::theme::size::CONTROL, true).tip(tr!("repo-save-this-workspace-as-a-file")).clicked() {
                    export = true;
                }
                if widgets::button(ui, Kind::Default, Some(Icon::Pencil), tr!("workspaces-edit-workspace"), crate::app::theme::size::CONTROL, true).tip(tr!("workspaces-edit-the-workspace-name-and")).clicked() {
                    edit = true;
                }
                if widgets::button(ui, Kind::Primary, Some(Icon::Plus), tr!("repo-add-repositories"), crate::app::theme::size::CONTROL, true).tip(tr!("repo-add-a-folder-a-remote-url")).clicked() {
                    add = true;
                }
            });
        });
        ui.add_space(crate::app::theme::space::SM);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tr!("workspaces-repository-count", count = repos.len())).size(text::ROW).color(c.fg2));
            let mut note = |count: usize, status: &str, color| {
                if count > 0 {
                    ui.label(RichText::new("·").size(text::SMALL).color(c.fg3));
                    ui.label(RichText::new(tr!("repo-workspace-status-count", status = status, count = count)).size(text::SMALL).color(color));
                }
            };
            note(conflicts, "conflicts", BAD);
            note(changes, "changes", WARN);
            note(behind, "behind", ACCENT);
            note(missing, "missing", c.fg3);
        });
        ui.add_space(crate::app::theme::space::SM);
        ui.horizontal_wrapped(|ui| {
            let width = (ui.available_width() - 250.0).clamp(180.0, 430.0);
            widgets::field(ui, &mut state.query, tr!("repo-search-repositories"), width, crate::app::theme::size::CONTROL, crate::app::theme::text::BODY);
            let choices = [Filter::All, Filter::Changes, Filter::Behind, Filter::Missing];
            let labels: Vec<_> = choices.iter().map(|choice| choice.label()).collect();
            let items: Vec<_> = labels.iter().map(|label| (None, &**label)).collect();
            let selected = choices.iter().position(|choice| *choice == state.filter).unwrap_or(0);
            if let Some(i) = widgets::segmented(ui, ui.scope_id().with("workspace_filter"), None, crate::app::theme::size::CONTROL, &items, selected) {
                state.filter = choices[i];
            }
        });
        ui.add_space(crate::app::theme::space::SM);
        ui.horizontal_wrapped(|ui| {
            if widgets::button(ui, Kind::Default, None, tr!("repo-refresh"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("repo-read-branch-and-working-copy-status")).clicked() {
                state.reads.lock().unwrap_or_else(|error| error.into_inner()).refresh();
            }
            if widgets::button(ui, Kind::Default, Some(Icon::CloudDownload), tr!("repo-fetch-all"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("repo-fetch-every-cloned-repository")).clicked() {
                run = Some((visible_paths.clone(), false));
            }
            if widgets::button(ui, Kind::Default, Some(Icon::Download), tr!("repo-pull-all"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("repo-pull-every-cloned-repository")).clicked() {
                run = Some((visible_paths.clone(), true));
            }
            if widgets::button(ui, Kind::Default, Some(Icon::FolderOpen), tr!("repo-open-all"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("repo-open-every-cloned-repository-in-tabs")).clicked() {
                open_all = true;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if cloneable > 0 && widgets::button(ui, Kind::Default, Some(Icon::Download), tr!("repo-clone-missing"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("repo-clone-the-missing-repositories-that-have")).clicked() {
                    clone_missing = true;
                }
            });
        });
        ui.add_space(crate::app::theme::space::SM);
        let needle = state.query.trim().to_lowercase();
        let filtered: Vec<&WorkspaceRepo> = repos.iter().filter(|repo| {
            let text = format!("{} {} {}", repo.name, repo.remote, repo.path).to_lowercase();
            if !needle.is_empty() && !text.contains(&needle) {
                return false;
            }
            match state.filter {
                Filter::All => true,
                Filter::Changes => repo.is_local() && statuses.get(&repo.path).is_some_and(|status| status.fresh && (status.changes > 0 || status.conflicted)),
                Filter::Behind => repo.is_local() && statuses.get(&repo.path).is_some_and(|status| status.fresh && status.behind > 0),
                Filter::Missing => !repo.is_local(),
            }
        }).collect();
        let height = (ui.available_height() - 28.0).max(160.0);
        egui::ScrollArea::vertical().max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            if filtered.is_empty() {
                let message = if repos.is_empty() {
                    tr!("repo-this-workspace-has-no-repositories-yet")
                } else if needle.is_empty() && state.filter == Filter::All {
                    tr!("repo-no-repositories-to-show")
                } else {
                    tr!("repo-no-repositories-match-this-search-or")
                };
                ui.add_space(crate::app::theme::space::XL);
                ui.label(RichText::new(message).size(text::ROW).color(c.fg3));
                ui.add_space(crate::app::theme::space::XL);
            }
            for repo in &filtered {
                if let Some(chosen) = workspace_row(ui, repo, statuses.get(&repo.path)) {
                    action = Some(chosen);
                }
            }
        });
        ui.add_space(crate::app::theme::space::XS);
        ui.label(RichText::new(tr!("workspaces-repositories-shown", shown = filtered.len(), total = repos.len())).size(text::CAPTION).color(c.fg3));

        if export {
            self.pick_workspace_export(id);
        }
        if add {
            self.add_workspace_repos_dialog(id);
        }
        if clone_missing {
            self.pick_folder(tr!("repo-choose-where-to-clone-the-missing"), Pick::WorkspaceClone(id.to_owned(), None));
        }
        if open_all {
            for path in &visible_paths {
                self.open_repo_checked(path);
            }
        }
        match action {
            Some(RowAction::Open(path)) => self.open_repo_checked(&path),
            Some(RowAction::Fetch(path)) => run = Some((vec![path], false)),
            Some(RowAction::Pull(path)) => run = Some((vec![path], true)),
            Some(RowAction::Folder(path)) => {
                if let Err(error) = gitcraft_core::shell::open_path(Path::new(&path)) {
                    self.toast(false, error);
                }
            }
            Some(RowAction::Remove(identity)) => {
                if self.workspace_remove(id, &identity) {
                    self.toast(true, tr!("repo-removed-the-repository-from-the-workspace"));
                }
            }
            Some(RowAction::Clone(identity)) => self.pick_folder(tr!("repo-choose-where-to-clone-the-repository"), Pick::WorkspaceClone(id.to_owned(), Some(vec![identity]))),
            Some(RowAction::Locate(identity)) => self.pick_folder(tr!("repo-choose-the-repository-folder"), Pick::WorkspaceLocate(id.to_owned(), identity)),
            None => {}
        }
        if let Some((paths, pull)) = run {
            let remotes = repos.iter().map(|repo| (repo.path.clone(), repo.remote.clone())).collect();
            self.run_all(paths, pull, state.reads.clone(), remotes);
        }
        edit
    }

    pub(super) fn pick_workspace_export(&mut self, id: &str) {
        let Some(record) = self.workspace_record(id) else { return };
        let name: String = record["name"].as_str().unwrap_or("workspace").chars()
            .map(|character| if character.is_ascii_alphanumeric() { character } else { '-' }).collect();
        let name = name.trim_matches('-').to_lowercase();
        let name = if name.is_empty() { "workspace".to_owned() } else { name };
        let dialog = craft_dialogs::FileDialog::save().title(tr!("repo-export-workspace"))
            .file_name(format!("{name}.gitcraft-workspace.json")).filter(tr!("repo-gitcraft-workspace"), &["json"]);
        self.pickers.ask(dialog, Pick::WorkspaceExport(id.to_owned()));
    }

    pub(super) fn export_workspace_file(&mut self, id: &str, file: &str) {
        let Some(record) = self.workspace_record(id) else { return };
        match workspace::export_text(&record).and_then(|text| {
            std::fs::write(file, text).map_err(|error| tr!("repo-could-not-write-the-workspace", error = error))
        }) {
            Ok(()) => {
                let label = Path::new(file).file_name().and_then(|name| name.to_str()).unwrap_or(file);
                self.toast(true, tr!("repo-exported-the-workspace-to", file = label));
            }
            Err(error) => self.toast(false, error),
        }
    }

    pub(super) fn pick_workspace_import(&mut self) {
        let dialog = craft_dialogs::FileDialog::open().title(tr!("repo-choose-a-gitcraft-workspace-file"))
            .filter(tr!("repo-gitcraft-workspace"), &["json", "gitcraft-workspace"]);
        self.pickers.ask(dialog, Pick::WorkspaceImport);
    }

    pub(super) fn import_workspace_file(&mut self, file: &str) {
        let (name, repos) = match workspace::read_file(Path::new(file)) {
            Ok(imported) => imported,
            Err(error) => return self.toast(false, error),
        };
        // A file can name a folder that is another repository: keep only verified checkouts.
        let repos: Vec<WorkspaceRepo> = repos.into_iter().map(|repo| {
            if repo.path.is_empty() {
                return repo;
            }
            let Some(root) = gitcraft_core::git::repo_root(Path::new(&repo.path)) else {
                return if repo.remote.is_empty() { repo } else { WorkspaceRepo { path: String::new(), ..repo } };
            };
            let root = root.to_string_lossy().into_owned();
            let found = workspace::entry(&root);
            let matches = repo.remote.is_empty()
                || (!found.remote.is_empty() && workspace::same_remote(&found.remote, &repo.remote));
            if matches {
                WorkspaceRepo { path: root, remote: if repo.remote.is_empty() { found.remote } else { repo.remote }, name: repo.name }
            } else {
                WorkspaceRepo { path: String::new(), ..repo }
            }
        }).collect();
        let mut list: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        let base = name;
        let mut name = base.clone();
        let mut copy = 2;
        while list.iter().any(|record| record["name"].as_str() == Some(name.as_str())) {
            name = format!("{base} ({copy})");
            copy += 1;
        }
        let id = super::workspaces::unique_workspace_id(&list);
        let count = repos.len();
        let mut record = workspace::record(&id, &name, &repos);
        record["color"] = serde_json::json!(super::workspaces::next_color_index(&list));
        list.push(record);
        if !self.commit_workspace_record(&id, list) { return; }
        self.toast(true, tr!("repo-imported-repositories-into", count = count, name = name));
        self.workspaces_page.creating = None;
        self.workspaces_page.delete = None;
        self.select_workspace(&id);
    }

    pub(super) fn add_workspace_repos_dialog(&mut self, id: &str) {
        let mut candidates: Vec<String> = self.tabs.iter().filter_map(|tab| tab.path().map(str::to_owned)).collect();
        for recent in self.settings.recents() {
            if !candidates.iter().any(|known| super::same_folder(known, &recent)) {
                candidates.push(recent);
            }
        }
        let saved = self.workspace_record(id).map(|record| workspace::paths(&record)).unwrap_or_default();
        candidates.retain(|path| !saved.iter().any(|known| super::same_folder(known, path)));
        self.workspace_repos_form(id, candidates, Default::default());
    }

    fn workspace_repos_form(&mut self, id: &str, candidates: Vec<String>, draft: super::dialogs::Values) {
        let profile = self.settings.profile_id();
        let mut fields = vec![
            Field::new("url", tr!("repo-remote-url"), FieldKind::Text).placeholder("https://github.com/team/project.git"),
            Field::new("folder", tr!("repo-local-folder"), FieldKind::Folder),
        ];
        for (index, path) in candidates.iter().enumerate() {
            fields.push(Field::new(&format!("repo{index}"), path, FieldKind::Check));
        }
        let id = id.to_owned();
        let browse = id.clone();
        let checked = candidates.len();
        let body = Body::Form {
            intro: tr!("repo-add-a-local-folder-a-remote").into(),
            fields,
            grid: false,
        };
        let mut dialog = Dialog::new(tr!("repo-add-repositories"), body)
            .choice(tr!("repo-browse-hosted-repositories"), Kind::Default, move |app, _| app.open_hosted_picker(&browse))
            .choice(tr!("repo-add"), Kind::Primary, move |app, values| {
            let mut added = Vec::new();
            let url = values.text("url");
            let url = url.trim();
            if !url.is_empty() {
                if url.starts_with('-') || url.chars().any(char::is_control) {
                    return app.toast(false, tr!("repo-enter-a-repository-url-or-path"));
                }
                added.push(WorkspaceRepo { path: String::new(), remote: url.to_owned(), name: workspace::name_from_remote(url) });
            }
            let folder = values.text("folder");
            let folder = folder.trim();
            if !folder.is_empty() {
                let Some(root) = gitcraft_core::git::repo_root(Path::new(folder)) else {
                    return app.toast(false, tr!("repo-is-not-a-git-repository", folder = folder));
                };
                added.push(workspace::entry(&root.to_string_lossy()));
            }
            for (index, item) in candidates.iter().enumerate() {
                if values.flag(&format!("repo{index}")) {
                    added.push(workspace::entry(item));
                }
            }
            if added.is_empty() {
                return app.toast(false, tr!("repo-choose-a-folder-enter-a-remote"));
            }
            if app.settings.profile_id() != profile {
                return app.toast(false, tr!("workspaces-concurrent-edit"));
            }
            if app.workspace_add(&id, added) {
                app.select_workspace(&id);
            } else if app.settings.profile_id() == profile && app.workspace_record(&id).is_some() {
                // Preserve the original order so checked rows still identify the same folders.
                app.workspace_repos_form(&id, candidates, values.clone());
            }
        }).checked(move |values| {
            let empty = values.text("url").trim().is_empty() && values.text("folder").trim().is_empty()
                && !(0..checked).any(|index| values.flag(&format!("repo{index}")));
            empty.then(|| tr!("repo-choose-a-repository-to-add").to_owned())
        }).width(620.0);
        dialog.values = draft;
        self.dialog = Some(dialog);
    }

    /// Clone the given repositories, or every missing one, under `root`.
    pub(super) fn clone_workspace_repos(&mut self, id: &str, identities: Option<Vec<String>>, root: &str) {
        let Some(record) = self.workspace_record(id) else { return };
        let targets: Vec<WorkspaceRepo> = workspace::repos(&record).into_iter()
            .filter(|repo| !repo.remote.is_empty())
            .filter(|repo| match &identities {
                Some(identities) => !repo.is_local() && identities.iter().any(|identity| repo_matches(repo, identity)),
                None => !repo.is_local(),
            })
            .collect();
        if targets.is_empty() {
            let missing = workspace::repos(&record).iter().filter(|repo| !repo.is_local()).count();
            let message = if missing > 0 {
                tr!("repo-no-missing-repository-has-a-saved")
            } else {
                tr!("repo-every-repository-in-this-workspace-is")
            };
            return self.toast(false, message);
        }
        let revision = self.workspace_revision.get(id).copied().unwrap_or(0);
        let total = targets.len();
        let id = id.to_owned();
        let root = root.to_owned();
        let engine = self.engine.clone();
        self.toast(true, tr!("repo-cloning-repositories", count = total));
        self.spawn(move || {
            let mut cloned = Vec::new();
            let mut errors = Vec::new();
            for mut repo in targets {
                let identity = repo_identity(&repo);
                if let Some(remote) = identities.as_ref().and_then(|sources| sources.iter().find(|source| workspace::same_remote(source, &repo.remote))) {
                    repo.remote.clone_from(remote);
                }
                let folder = if gitcraft_core::session::valid_clone_folder(&repo.name) {
                    repo.name.clone()
                } else {
                    workspace::name_from_remote(&repo.remote)
                };
                let candidate = Path::new(&root).join(&folder);
                let linked = workspace::checkout_matches(&candidate.to_string_lossy(), &repo.remote)
                    .then(|| candidate.to_string_lossy().into_owned());
                // A free folder keeps the workspace's name; a busy one gets Git's numbered suggestion.
                let options = (!candidate.exists()).then(|| gitcraft_core::session::CloneOptions {
                    folder_name: Some(folder.clone()),
                    ..Default::default()
                });
                let result = linked.map_or_else(
                    || gitcraft_core::session::clone_repo(&engine, &repo.remote, &root, options),
                    Ok,
                );
                match result {
                    Ok(path) => cloned.push((identity, path)),
                    Err(error) => errors.push(format!("{}: {error}", repo.name)),
                }
            }
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.workspace_clones_finished(&id, revision, total, &cloned, &errors);
            }))
        });
    }

    fn workspace_clones_finished(&mut self, id: &str, revision: u64, total: usize, cloned: &[(String, String)], errors: &[String]) {
        let count = cloned.len();
        if self.workspace_revision.get(id).copied().unwrap_or(0) != revision {
            let locations = cloned.iter().map(|(_, path)| path.as_str()).collect::<Vec<_>>().join(", ");
            self.toast(false, tr!("repo-cloned-but-workspace-changed", count = count, total = total, locations = locations));
            return;
        }
        for (identity, path) in cloned {
            if !self.workspace_link(id, identity, path, false) {
                let locations = cloned.iter().map(|(_, path)| path.as_str()).collect::<Vec<_>>().join(", ");
                self.toast(false, tr!("repo-cloned-but-workspace-changed", count = count, total = total, locations = locations));
                return;
            }
        }
        if errors.is_empty() {
            self.toast(true, tr!("repo-cloned-of-total", count = count, total = total));
        } else {
            self.toast(false, tr!("repo-cloned-of-total-with-errors", count = count, total = total, errors = errors.join(" · ")));
        }
    }

    /// Point a workspace entry at an existing clone of the repository.
    pub(super) fn locate_workspace_repo(&mut self, id: &str, identity: &str, folder: &str) {
        let folder = folder.to_owned();
        let identity = identity.to_owned();
        let revision = self.workspace_revision.entry(id.to_owned()).or_default();
        *revision += 1;
        let revision = *revision;
        let id = id.to_owned();
        self.spawn(move || {
            let Some(root) = gitcraft_core::git::repo_root(Path::new(&folder)) else {
                return super::Msg::Toast(false, tr!("repo-is-not-a-git-repository", folder = folder));
            };
            let root = root.to_string_lossy().into_owned();
            let found = workspace::entry(&root);
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if app.workspace_revision.get(&id).copied() != Some(revision) {
                    return;
                }
                let saved = app.workspace_record(&id).map(|record| workspace::repos(&record)).unwrap_or_default();
                let Some(saved) = saved.into_iter().find(|repo| repo_matches(repo, &identity)) else { return };
                if !saved.remote.is_empty() && !workspace::same_remote(&saved.remote, &found.remote) {
                    return app.toast(false, tr!("repo-has-a-different-origin", folder = root, remote = found.remote));
                }
                if app.workspace_link(&id, &identity, &root, true) {
                    app.toast(true, tr!("repo-linked", name = found.name));
                }
            }))
        });
    }
}

fn status_of(read: &CheckedRepository, generation: u64) -> Status {
    Status {
        branch: read.summary.branch.clone(),
        changes: read.summary.changes,
        conflicted: read.summary.conflicted,
        ahead: read.summary.ahead,
        behind: read.summary.behind,
        unavailable: read.summary.unavailable.clone(),
        fresh: read.generation == generation,
    }
}

fn workspace_row(ui: &mut Ui, repo: &WorkspaceRepo, status: Option<&Status>) -> Option<RowAction> {
    let c = p();
    let width = ui.available_width();
    let name = if repo.name.is_empty() { workspace::name_from_remote(&repo.remote) } else { repo.name.clone() };
    let (rect, _) = ui.allocate_exact_size(vec2(width, 56.0), Sense::hover());
    let response = widgets::clickable(ui, rect, ui.auto_id_with(("workspace_row", &repo.remote, &repo.path)), egui::Role::ListItem, &name, CornerRadius::same(crate::app::theme::radius::LG));
    let hovered = response.hovered() || ui.rect_contains_pointer(rect);
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(crate::app::theme::radius::LG), c.hoverrow);
    }
    let local = repo.is_local();
    let status_text = if repo.path.is_empty() {
        Some((tr!("repo-not-cloned").to_owned(), c.fg3))
    } else if !local {
        Some((tr!("repo-folder-not-found").to_owned(), BAD))
    } else {
        match status {
            Some(status) if !status.fresh => Some((tr!("repo-checking").to_owned(), c.fg3)),
            Some(status) => Some(status_label(status)),
            None => Some((tr!("repo-checking").to_owned(), c.fg3)),
        }
    };
    let dot = match status_text.as_ref() {
        Some((_, color)) => *color,
        None => c.fg3,
    };
    ui.painter().circle_filled(pos2(rect.left() + 18.0, rect.center().y), 4.0, dot);

    let text_width = (width - 150.0 - 300.0).max(90.0);
    let name_galley = widgets::fit(ui, &name, super::fonts::semibold(text::BODY), c.fg, text_width);
    ui.painter().galley(pos2(rect.left() + 32.0, rect.top() + 11.0), name_galley, c.fg);
    let subtitle = if repo.remote.is_empty() { repo.path.clone() } else { repo.remote.clone() };
    let subtitle_galley = widgets::fit_path(ui, &subtitle, FontId::proportional(text::CAPTION), c.fg3, text_width);
    ui.painter().galley(pos2(rect.left() + 32.0, rect.top() + 32.0), subtitle_galley, c.fg3);
    let name_rect = Rect::from_min_size(pos2(rect.left() + 32.0, rect.top() + 6.0), vec2(text_width, 42.0));
    let full = if !repo.remote.is_empty() && !repo.path.is_empty() {
        tr!("repo-double-click-to-open", remote = repo.remote, path = repo.path)
    } else if local {
        tr!("repo-double-click-to-open-2", subtitle = subtitle)
    } else {
        subtitle.clone()
    };
    ui.interact(name_rect, ui.scope_id().with(("workspace_repo", &repo.remote, &repo.path)), Sense::hover()).tip(full);

    let mut action = None;
    let mut right = rect.right() - 10.0;
    // A shared control placed in the row, ending at `right` and centred on the row's line.
    let put = |ui: &mut Ui, right: f32, width: f32, add: &mut dyn FnMut(&mut Ui) -> egui::Response| {
        let area = Rect::from_min_max(pos2(right - width, rect.top()), pos2(right, rect.bottom()));
        add(&mut ui.new_child(egui::UiBuilder::new().max_rect(area).layout(Layout::right_to_left(Align::Center))))
    };
    let icon_w = crate::app::theme::size::CONTROL_SM;
    if local {
        let buttons = [
            (Icon::FolderOpen, tr!("repo-open-repository"), 0_u8),
            (Icon::CloudDownload, tr!("repo-fetch-repository"), 1),
            (Icon::Download, tr!("repo-pull-repository"), 2),
            (Icon::Folder, tr!("repo-open-in-file-manager"), 3),
            (Icon::Trash2, tr!("repo-remove-from-workspace"), 4),
        ];
        for (icon, tip, what) in buttons {
            let hit = put(ui, right, icon_w, &mut |ui| ui.push_id(("workspace_action", &repo.path, what), |ui| widgets::icon_button(ui, icon, crate::app::theme::size::ICON, tip)).inner);
            if hit.clicked() {
                action = Some(match what {
                    0 => RowAction::Open(repo.path.clone()),
                    1 => RowAction::Fetch(repo.path.clone()),
                    2 => RowAction::Pull(repo.path.clone()),
                    3 => RowAction::Folder(repo.path.clone()),
                    _ => RowAction::Remove(repo.path.clone()),
                });
            }
            right -= icon_w + crate::app::theme::space::XS;
        }
    } else {
        let identity = repo_identity(repo);
        let hit = put(ui, right, icon_w, &mut |ui| ui.push_id(("workspace_remove", &identity), |ui| widgets::icon_button(ui, Icon::Trash2, crate::app::theme::size::ICON, tr!("repo-remove-from-workspace"))).inner);
        if hit.clicked() {
            action = Some(RowAction::Remove(if repo.path.is_empty() { identity.clone() } else { repo.path.clone() }));
        }
        right -= icon_w + crate::app::theme::space::XS;
        let gap = crate::app::theme::space::SM;
        if !repo.remote.is_empty() {
            let w = widgets::button_width(ui, None, tr!("repo-clone"), crate::app::theme::size::CONTROL_SM);
            let hit = put(ui, right, w, &mut |ui| ui.push_id(("workspace_clone", &identity), |ui| widgets::small(ui, Kind::Default, tr!("repo-clone"))).inner).tip(tr!("repo-clone-this-repository"));
            if hit.clicked() {
                action = Some(RowAction::Clone(identity.clone()));
            }
            right -= w + gap;
        }
        let w = widgets::button_width(ui, None, tr!("repo-locate"), crate::app::theme::size::CONTROL_SM);
        let hit = put(ui, right, w, &mut |ui| ui.push_id(("workspace_locate", &identity), |ui| widgets::small(ui, Kind::Default, tr!("repo-locate"))).inner).tip(tr!("repo-use-a-folder-that-already-has"));
        if hit.clicked() {
            action = Some(RowAction::Locate(identity));
        }
        right -= w + gap;
    }

    if local && response.double_clicked() {
        action = Some(RowAction::Open(repo.path.clone()));
    }
    let stats = Rect::from_min_max(pos2(rect.left() + 32.0 + text_width, rect.top()), pos2(right, rect.bottom()));
    let painter = ui.painter().with_clip_rect(stats);
    let mut x = right;
    if let Some((label, color)) = &status_text {
        let galley = widgets::fit(ui, label, FontId::proportional(text::CAPTION), *color, 110.0);
        let area = Rect::from_min_size(pos2(x - galley.size().x, rect.center().y - galley.size().y / 2.0), galley.size());
        painter.galley(area.min, galley, *color);
        let tip = status.and_then(|status| status.unavailable.as_deref()).unwrap_or(label);
        ui.interact(area, ui.scope_id().with(("workspace_status", &repo.path, label)), Sense::hover()).tip(tip);
        x -= 118.0;
    }
    if local && let Some(status) = status.filter(|status| status.fresh) {
        if status.ahead > 0 || status.behind > 0 {
            let text = format!("↑{} ↓{}", status.ahead, status.behind);
            let galley = painter.layout_no_wrap(text, FontId::proportional(text::CAPTION), c.fg2);
            let width = galley.size().x;
            painter.galley(pos2(x - width, rect.center().y - galley.size().y / 2.0), galley, c.fg2);
            x -= width + 10.0;
        }
        if let Some(branch) = &status.branch {
            let galley = widgets::fit(ui, branch, FontId::proportional(text::CAPTION), c.white(0.85), 130.0);
            let chip = galley.size().x + 26.0;
            if x - chip > stats.left() {
                let area = Rect::from_min_size(pos2(x - chip, rect.center().y - 10.0), vec2(chip, 20.0));
                painter.rect_filled(area, CornerRadius::same(crate::app::theme::radius::SM), c.white(0.08));
                icons::paint(ui, Rect::from_center_size(pos2(area.left() + 11.0, area.center().y), vec2(11.0, 11.0)), Icon::GitBranch, 11.0, c.fg2);
                painter.galley(pos2(area.left() + 19.0, area.center().y - galley.size().y / 2.0), galley, c.white(0.85));
            }
        }
    }
    action
}

fn status_label(status: &Status) -> (String, egui::Color32) {
    if status.unavailable.is_some() {
        (tr!("repo-unavailable").to_owned(), BAD)
    } else if status.conflicted {
        (tr!("repo-conflicts").to_owned(), BAD)
    } else if status.changes > 0 {
        (tr!("workspaces-change-count", count = status.changes), WARN)
    } else {
        (tr!("repo-clean").to_owned(), GOOD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{StartOptions, TabKind};

    #[test]
    fn status_labels_name_the_most_important_problem() {
        assert_eq!(status_label(&Status::default()).0, "Clean");
        assert_eq!(status_label(&Status { changes: 1, ..Default::default() }).0, "1 change");
        assert_eq!(status_label(&Status { changes: 3, ..Default::default() }).0, "3 changes");
        assert_eq!(status_label(&Status { changes: 2, conflicted: true, ..Default::default() }).0, "Conflicts");
        assert_eq!(status_label(&Status { unavailable: Some("gone".into()), ..Default::default() }).0, "Unavailable");
    }

    #[test]
    fn cloning_missing_repositories_fills_their_local_path() {
        let base = std::env::temp_dir().join(format!(
            "gitcraft-workspace-clone-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        let source = base.join("source");
        std::fs::create_dir_all(&source).unwrap();
        assert!(gitcraft_core::git::run(&source, &["init", "-b", "main"]).ok);
        assert!(gitcraft_core::git::run(&source, &["config", "user.name", "Test"]).ok);
        assert!(gitcraft_core::git::run(&source, &["config", "user.email", "test@example.test"]).ok);
        std::fs::write(source.join("README"), "hello\n").unwrap();
        assert!(gitcraft_core::git::run(&source, &["add", "README"]).ok);
        assert!(gitcraft_core::git::run(&source, &["commit", "-qm", "first"]).ok);
        let clones = base.join("clones");
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [
            {"remote": source.to_string_lossy(), "name": "project"},
        ]}]));
        app.clone_workspace_repos("a", None, &clones.to_string_lossy());
        // Clones report progress and then the final link: process every batch until it arrives.
        let mut waited = 0;
        let mut linked = false;
        while waited < 400 {
            for message in app.inbox.take() {
                app.handle(message);
            }
            let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
            if !workspace::repos(&workspaces[0])[0].path.is_empty() {
                linked = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
            waited += 1;
        }
        let expected = clones.join("project");
        if !linked {
            let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
            let path = workspace::repos(&workspaces[0])[0].path.clone();
            let toasts: Vec<String> = app.toasts.iter().map(|toast| toast.text.clone()).collect();
            panic!("the clone did not link within the timeout: expected {}, got {path:?}; toasts: {toasts:?}", expected.display());
        }
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        let repo = &workspace::repos(&workspaces[0])[0];
        assert!(crate::app::same_folder(&repo.path, &expected.to_string_lossy()));
        assert!(Path::new(&repo.path).join("README").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn the_dashboard_offers_clone_and_locate_for_a_missing_repository() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [
            {"remote": "https://example.test/team/api.git", "name": "api"},
        ]}]));
        app.select_workspace("a");
        assert!(matches!(app.active_tab().map(|tab| &tab.kind), Some(TabKind::Workspaces)));
        assert_eq!(app.workspaces_page.selected.as_deref(), Some("a"));
        let render = |app: &mut App| ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 900.0))),
            ..Default::default()
        }, |ui| { app.workspace_detail(ui, "a"); });
        render(&mut app).textures_delta.clear();
        let mut output = render(&mut app);
        let texts: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        }).collect();
        output.textures_delta.clear();
        assert!(texts.iter().any(|text| text == "1 repository"));
        assert!(texts.iter().any(|text| text == "1 missing"));
        assert!(texts.iter().any(|text| text == "Not cloned"));
        assert!(texts.iter().any(|text| text == "Clone"));
        assert!(texts.iter().any(|text| text == "Locate…"));
    }

    #[test]
    fn an_imported_workspace_keeps_remote_only_repositories() {
        let base = std::env::temp_dir().join(format!(
            "gitcraft-workspace-import-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        std::fs::create_dir_all(&base).unwrap();
        let file = base.join("Alpha.gitcraft-workspace.json");
        std::fs::write(&file, r#"{"format":"gitcraft-workspace","version":1,"name":"Alpha","repos":[{"remote":"https://example.test/team/api.git","name":"api"}]}"#).unwrap();
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.import_workspace_file(&file.to_string_lossy());
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(workspaces.len(), 1);
        assert_eq!(workspaces[0]["name"], "Alpha");
        let repos = workspace::repos(&workspaces[0]);
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].remote, "https://example.test/team/api.git");
        assert!(repos[0].path.is_empty());
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.title, "Workspaces");
        assert_eq!(tab.kind, TabKind::Workspaces);
        assert_eq!(app.workspaces_page.selected.as_deref(), workspaces[0]["id"].as_str());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn importing_a_mismatched_folder_keeps_the_remote_only() {
        let base = std::env::temp_dir().join(format!(
            "gitcraft-workspace-mismatch-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        let folder = base.join("other");
        std::fs::create_dir_all(&folder).unwrap();
        assert!(gitcraft_core::git::run(&folder, &["init", "-b", "main"]).ok);
        assert!(gitcraft_core::git::run(&folder, &["remote", "add", "origin", "https://example.test/team/other.git"]).ok);
        let file = base.join("Alpha.gitcraft-workspace.json");
        std::fs::write(&file, serde_json::json!({
            "format": "gitcraft-workspace",
            "version": 1,
            "name": "Alpha",
            "repos": [{"path": folder, "remote": "https://example.test/team/api.git", "name": "api"}],
        }).to_string()).unwrap();
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.import_workspace_file(&file.to_string_lossy());
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        let repo = &workspace::repos(&workspaces[0])[0];
        assert_eq!(repo.remote, "https://example.test/team/api.git");
        assert!(repo.path.is_empty(), "an unrelated folder must not stay linked");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_hosted_selection_becomes_remote_only_workspace_repositories() {
        let repo = HostedRepo {
            name: "api".into(),
            full_name: "team/api".into(),
            https_url: "https://example.test/team/api.git".into(),
            ssh_url: "git@example.test:team/api.git".into(),
            ..Default::default()
        };
        let picker = HostedPicker {
            workspace: "a".into(),
            query: String::new(),
            services: vec![HostedService {
                id: "github".into(),
                label: "GitHub".into(),
                connected: true,
                loading: false,
                repos: vec![repo, HostedRepo { name: "other".into(), full_name: "team/other".into(), https_url: "https://example.test/team/other.git".into(), ..Default::default() }],
                error: None,
            }],
            selected: HashSet::from(["github:team/api".to_owned()]),
            protocols: HashMap::new(),
            default_ssh: false,
            clone_after: true,
            request: 0,
        };
        let chosen = selected_remote_repos(&picker);
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[0].remote, "https://example.test/team/api.git");
        assert_eq!(chosen[0].name, "api");
        assert!(chosen[0].path.is_empty());
        let ssh = HostedPicker {
            protocols: HashMap::from([("github:team/api".to_owned(), true)]),
            default_ssh: false,
            clone_after: true,
            ..picker
        };
        assert_eq!(selected_remote_repos(&ssh)[0].remote, "git@example.test:team/api.git");
    }

    #[test]
    fn the_add_repositories_form_keeps_add_as_the_enter_choice() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": []}]));
        app.add_workspace_repos_dialog("a");
        let dialog = app.dialog.as_ref().unwrap();
        assert_eq!(dialog.choices.last().map(|choice| choice.label.as_str()), Some("Add"));
    }

    #[test]
    fn the_hosted_picker_lists_account_repositories() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": []}]));
        app.hosted_picker = Some(HostedPicker {
            workspace: "a".into(),
            query: String::new(),
            services: vec![HostedService {
                id: "github".into(),
                label: "GitHub".into(),
                connected: true,
                loading: false,
                repos: vec![HostedRepo {
                    name: "api".into(),
                    full_name: "team/api".into(),
                    description: "The API".into(),
                    https_url: "https://example.test/team/api.git".into(),
                    ssh_url: "git@example.test:team/api.git".into(),
                    ..Default::default()
                }],
                error: None,
            }],
            selected: HashSet::from(["github:team/api".to_owned()]),
            protocols: HashMap::new(),
            default_ssh: false,
            clone_after: true,
            request: 0,
        });
        let render = |app: &mut App| ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 800.0))),
            ..Default::default()
        }, |ui| { app.hosted_picker_body(ui); });
        render(&mut app).textures_delta.clear();
        let mut output = render(&mut app);
        let texts: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        }).collect();
        output.textures_delta.clear();
        assert!(texts.iter().any(|text| text == "GitHub"));
        assert!(texts.iter().any(|text| text == "team/api"));
        assert!(texts.iter().any(|text| text == "HTTPS"));
        assert!(texts.iter().any(|text| text == "SSH"));
        assert!(texts.iter().any(|text| text == "Add 1 repository"));
        assert!(app.hosted_picker.as_ref().is_some_and(|picker| picker.selected.len() == 1));
    }

    #[test]
    fn the_hosted_picker_keeps_add_visible_with_a_long_list() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": []}]));
        let repos = (0..80).map(|index| HostedRepo {
            name: format!("repo{index}"),
            full_name: format!("team/repo{index}"),
            description: "A repository with enough rows to fill the list".into(),
            https_url: format!("https://example.test/team/repo{index}.git"),
            ssh_url: format!("git@example.test:team/repo{index}.git"),
            ..Default::default()
        }).collect();
        app.hosted_picker = Some(HostedPicker {
            workspace: "a".into(),
            query: String::new(),
            services: vec![HostedService {
                id: "gitlab".into(),
                label: "GitLab".into(),
                connected: true,
                loading: false,
                repos,
                error: None,
            }],
            selected: HashSet::from(["gitlab:team/repo0".to_owned()]),
            protocols: HashMap::new(),
            default_ssh: false,
            clone_after: true,
            request: 0,
        });
        app.show_hosted_picker_dialog();
        let render = |app: &mut App| ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 520.0))),
            ..Default::default()
        }, |_| app.draw_dialog(&ctx));
        render(&mut app).textures_delta.clear();
        let mut output = render(&mut app);
        let add = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "Add 1 repository" => Some((text.visual_bounding_rect(), shape.clip_rect)),
            _ => None,
        });
        let (bounds, clip) = add.expect("the Add button must be drawn");
        assert!(clip.contains(bounds.center()), "the Add button is clipped: {bounds:?} is outside {clip:?}");
        output.textures_delta.clear();
    }

    #[test]
    fn selecting_a_workspace_reuses_the_workspaces_tab() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([
            {"id": "a", "name": "Alpha", "repos": []},
            {"id": "b", "name": "Beta", "repos": []},
        ]));
        app.select_workspace("a");
        let first = app.active;
        app.select_workspace("b");
        assert_eq!(app.active, first);
        assert_eq!(app.tabs.iter().filter(|tab| tab.kind == TabKind::Workspaces).count(), 1);
        assert_eq!(app.workspaces_page.selected.as_deref(), Some("b"));
        assert_eq!(app.active_tab().map(|tab| tab.title.as_str()), Some("Workspaces"));
    }

    #[test]
    fn duplicate_origins_are_linked_by_the_selected_old_path() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let remote = "https://github.com/example/project.git";
        app.settings.set("workspaces", serde_json::json!([{"id":"a","name":"Alpha","repos":[
            {"remote":remote,"path":"/missing/one","name":"one"}, {"remote":remote,"path":"/missing/two","name":"two"}
        ]}]));
        let rows = workspace::repos(&app.workspace_record("a").unwrap());
        assert!(app.workspace_link("a", &repo_identity(&rows[1]), "/moved", true));
        let rows = workspace::repos(&app.workspace_record("a").unwrap());
        assert_eq!(rows[0].path, "/missing/one");
        assert_eq!(rows[1].path, "/moved");
        app.workspace_clones_finished("a", 1, 2, &[
            (repo_identity(&rows[0]), "/new/one".into()), (repo_identity(&rows[1]), "/new/two".into()),
        ], &[]);
        let rows = workspace::repos(&app.workspace_record("a").unwrap());
        assert_eq!(rows[0].path, "/new/one");
        assert_eq!(rows[1].path, "/new/two");
    }

    #[test]
    fn cloning_back_into_the_saved_folder_does_not_skip_the_next_link() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("one").to_string_lossy().into_owned();
        let second = dir.path().join("two").to_string_lossy().into_owned();
        let a = "https://example.test/team/one.git";
        let b = "https://example.test/team/two.git";
        app.settings.set("workspaces", serde_json::json!([{"id":"a","name":"Alpha","repos":[
            {"remote":a,"path":first,"name":"one"}, {"remote":b,"name":"two"}
        ]}]));
        std::fs::create_dir(&first).unwrap();
        std::fs::create_dir(&second).unwrap();
        app.workspace_clones_finished("a", 0, 2, &[(first.clone(), first.clone()), (b.into(), second.clone())], &[]);
        let repos = workspace::repos(&app.workspace_record("a").unwrap());
        assert_eq!(repos[0].path, first);
        assert_eq!(repos[1].path, second);
    }

    #[test]
    fn a_slow_clone_does_not_replace_a_newer_location() {
        let remote = "https://example.test/team/project.git";
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [
            {"remote": remote, "name": "project"},
        ]}]));
        let clone_revision = app.workspace_revision.get("a").copied().unwrap_or(0);
        // A newer Locate choice must survive the clone reply.
        app.workspace_link("a", remote, "/chosen/later", true);
        app.workspace_clones_finished("a", clone_revision, 1, &[(remote.into(), "/cloned/project".into())], &[]);
        assert!(app.toasts.iter().any(|toast| toast.text.starts_with("Cloned 1 of 1 repository, but")),
            "a successful stale clone should be rejected: {:?}", app.toasts.iter().map(|t| &t.text).collect::<Vec<_>>());
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(workspace::repos(&workspaces[0])[0].path, "/chosen/later");
    }

    #[test]
    fn a_remote_only_repository_can_be_removed() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [
            {"remote": "https://example.test/team/api.git", "name": "api"},
            {"remote": "https://example.test/team/web.git", "name": "web"},
        ]}]));
        app.workspace_remove("a", "https://example.test/team/api");
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        let repos = workspace::repos(&workspaces[0]);
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].remote, "https://example.test/team/web.git");
    }

    #[test]
    fn editing_repositories_keeps_the_workspace_colour() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "color": 4, "repos": [
            {"remote": "https://example.test/team/api.git", "name": "api"},
        ]}]));
        app.workspace_remove("a", "https://example.test/team/api");
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(workspaces[0]["color"], 4);
        assert!(workspace::repos(&workspaces[0]).is_empty());
    }

    #[test]
    fn hosted_selection_keys_include_the_provider() {
        let repo = |remote: &str| HostedRepo {
            name: "api".into(),
            full_name: "team/api".into(),
            https_url: remote.into(),
            ..Default::default()
        };
        let picker = HostedPicker {
            workspace: "a".into(),
            query: String::new(),
            services: vec![
                HostedService { id: "github".into(), label: "GitHub".into(), connected: true, loading: false,
                    repos: vec![repo("https://github.test/team/api.git")], error: None },
                HostedService { id: "gitlab".into(), label: "GitLab".into(), connected: true, loading: false,
                    repos: vec![repo("https://gitlab.test/team/api.git")], error: None },
            ],
            selected: HashSet::from(["github:team/api".to_owned()]),
            protocols: HashMap::new(),
            default_ssh: false,
            clone_after: true,
            request: 0,
        };
        let chosen = selected_remote_repos(&picker);
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[0].remote, "https://github.test/team/api.git");
    }

    #[test]
    fn linking_a_clone_fills_the_remote_only_entry() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [
            {"remote": "https://example.test/team/api.git", "name": "api"},
        ]}]));
        app.workspace_link("a", "https://example.test/team/api", "/dev/api", true);
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(workspace::repos(&workspaces[0])[0].path, "/dev/api");
    }

    #[test]
    fn opening_or_reopening_the_workspaces_tab_refreshes_repository_status() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.workspace_ui.insert("a".into(), WorkspaceUi::default());
        let reads = app.workspace_ui["a"].reads.clone();
        app.open_workspaces_tab();
        assert_eq!(reads.lock().unwrap().generation, 1);
        let tab = app.active_tab().unwrap().id;
        app.close_tab(tab);
        app.open_workspaces_tab();
        assert_eq!(reads.lock().unwrap().generation, 2);
        let tab = app.active_tab().unwrap().id;
        app.new_tab();
        app.activate(tab);
        assert_eq!(reads.lock().unwrap().generation, 3);
        // Closing the active tab onto Workspaces also refreshes its repositories.
        let start = app.tabs.iter().find(|other| other.id != tab && other.kind == TabKind::Start).unwrap().id;
        app.activate(start);
        app.close_tab(start);
        assert_eq!(app.active, tab);
        assert_eq!(reads.lock().unwrap().generation, 4);
    }

    #[test]
    fn dropping_an_existing_repository_does_not_bump_the_workspace_revision() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [
            {"path": "/one", "name": "one"},
            {"remote": "https://example.test/team/api.git", "name": "api"},
        ]}]));
        app.workspace_revision.insert("a".into(), 7);
        let duplicate = WorkspaceRepo { path: "/one".into(), remote: String::new(), name: "one".into() };
        app.workspace_dropped("a", vec![duplicate], vec![]);
        assert_eq!(app.workspace_revision.get("a").copied(), Some(7));
        let linked = WorkspaceRepo { path: "/dev/api".into(), remote: "https://example.test/team/api.git".into(), name: "api".into() };
        app.workspace_dropped("a", vec![linked], vec![]);
        assert_eq!(app.workspace_revision.get("a").copied(), Some(8));
        let repos = workspace::repos(&app.workspace_record("a").unwrap());
        assert_eq!(repos[1].path, "/dev/api");
    }

    #[test]
    fn a_stale_duplicate_drop_does_not_claim_success() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut writer = crate::settings::Store::open_at(file.clone());
        writer.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": [
            {"path": "/one", "name": "one"},
        ]}]));
        writer.flush().unwrap();
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::open_at(file.clone()));
        writer.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": []}]));
        writer.flush().unwrap();
        app.toasts.clear();
        app.workspace_dropped("a", vec![WorkspaceRepo { path: "/one".into(), remote: String::new(), name: "one".into() }], vec![]);
        assert!(app.toasts.iter().any(|toast| gitcraft_l10n::is_message!(&toast.text, "workspaces-concurrent-edit")));
        assert!(!app.toasts.iter().any(|toast| gitcraft_l10n::mentions!(&toast.text, "repo-repositories-already-in-the-workspace", count)));
    }

    #[test]
    fn adding_the_same_remote_twice_keeps_one_entry() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": []}]));
        let repo = WorkspaceRepo { path: String::new(), remote: "https://example.test/team/api.git".into(), name: "api".into() };
        app.workspace_add("a", vec![repo.clone()]);
        app.workspace_add("a", vec![WorkspaceRepo { remote: "https://example.test/team/api".into(), ..repo }]);
        let workspaces: Vec<serde_json::Value> = app.settings.get("workspaces").unwrap();
        assert_eq!(workspace::repos(&workspaces[0]).len(), 1);
    }
}
