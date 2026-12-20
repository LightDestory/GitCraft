//! Preferences, profiles and workspaces, and the bell's notifications.

use super::App;
use super::icons::{self, Icon};
use super::theme::{WARN, p};
use super::widgets::Tip;
use super::widgets;
use std::collections::HashMap;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum NoticeFilter {
    #[default]
    All,
    Read,
    Unread,
}

impl NoticeFilter {
    fn label(self) -> &'static str {
        match self {
            Self::All => tr!("prefs-all"),
            Self::Read => tr!("prefs-read"),
            Self::Unread => tr!("prefs-unread"),
        }
    }

    fn matches(self, read: bool) -> bool {
        match self {
            Self::All => true,
            Self::Read => read,
            Self::Unread => !read,
        }
    }

    fn empty_message(self) -> &'static str {
        match self {
            Self::All => tr!("prefs-you-have-no-notifications"),
            Self::Read => tr!("prefs-you-have-no-read-notifications"),
            Self::Unread => tr!("prefs-you-have-no-unread-notifications"),
        }
    }

    fn includes(self, notice: &super::Notice, enabled: impl FnOnce(super::NoticeCategory) -> bool) -> bool {
        self.matches(notice.read) && enabled(notice.category)
    }

    fn mark_all(self, notices: &mut [super::Notice], read: bool, enabled: impl Fn(super::NoticeCategory) -> bool) {
        for notice in notices.iter_mut().filter(|notice| self.includes(notice, &enabled)) {
            notice.read = read;
        }
    }
}

impl App {
    /// Tell the backend the preferences that change how it works: the Git program, SSH, logging,
    /// encodings, the services and AI. Runs when the preferences changed.
    pub(crate) fn sync_backend(&mut self) {
        if self.synced == self.settings.revision {
            return;
        }
        self.synced = self.settings.revision;
        self.invalidate_stale_issues();
        let s = &self.settings;
        let encodings: serde_json::Map<String, serde_json::Value> = s
            .get::<serde_json::Map<String, serde_json::Value>>("repoPrefs")
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(path, p)| p.get("encoding").and_then(|e| e.as_str()).filter(|e| !e.is_empty()).map(|e| (path, serde_json::Value::String(e.to_owned()))))
            .collect();
        let runtime = serde_json::json!({
            "gitPath": s.string("gitPath", ""),
            "sshUseAgent": s.flag("sshUseAgent", true),
            "sshPrivateKey": s.string("sshPrivateKey", ""),
            "extendedLog": s.flag("extendedLog", false),
            "encodings": encodings,
        });
        if let Ok(r) = serde_json::from_value(runtime) {
            gitcraft_core::prefs::set_runtime(r);
        }
        gitcraft_core::hosting::set_config(self.hosting_config());
        gitcraft_core::ai::set_config(self.ai_config());
    }

    pub(super) fn hosting_config(&self) -> gitcraft_core::hosting::Config {
        let s = &self.settings;
        let mut integrations = s.get::<serde_json::Value>("integrations").unwrap_or_else(|| serde_json::json!({}));
        if integrations.get("gitlabHost").and_then(|v| v.as_str()).is_none_or(str::is_empty) {
            integrations["gitlabHost"] = serde_json::Value::String(s.string("gitlabHost", ""));
        }
        serde_json::from_value(integrations).unwrap_or_default()
    }

    pub(crate) fn set_theme(&mut self, id: &str) {
        self.settings.set("theme", id);
        super::theme::choose(super::theme::Theme::from_id(id), &self.ctx);
    }

    pub(crate) fn repo_management(&mut self) {
        self.repo_management_dialog();
    }
}

/// Profile fields for the boolean Git signing settings a switch installs.
const SIGNING_FIELDS: [(&str, &str); 2] = [("signCommits", "commit.gpgsign"), ("signTags", "tag.gpgSign")];
/// Profile fields for the signing key and format. An empty format is Git's default, OpenPGP.
const SIGNING_TEXT_FIELDS: [(&str, &str); 2] = [("signingKey", "user.signingkey"), ("signingFormat", "gpg.format")];

/// The global Git settings a profile keeps, as Git reports them.
fn global_profile_config() -> HashMap<String, String> {
    gitcraft_core::prefs::config_get(None, "global", &gitcraft_core::accounts::PROFILE_KEYS.map(str::to_owned))
}

/// Record the global Git author and signing choices in a profile.
fn capture_git_profile(profile: &mut serde_json::Value, config: &HashMap<String, String>) {
    profile["gitName"] = serde_json::json!(config.get("user.name").cloned().unwrap_or_default());
    profile["gitEmail"] = serde_json::json!(config.get("user.email").cloned().unwrap_or_default());
    for (field, key) in SIGNING_FIELDS {
        profile[field] = serde_json::json!(config.get(key).is_some_and(|v| v == "true"));
    }
    for (field, key) in SIGNING_TEXT_FIELDS {
        profile[field] = serde_json::json!(config.get(key).cloned().unwrap_or_default());
    }
}

impl App {
    fn profiles(&self) -> Vec<serde_json::Value> {
        self.settings.get_root("profiles").unwrap_or_default()
    }

    fn ensure_default_profile(&mut self, profiles: &mut Vec<serde_json::Value>) {
        if profiles.is_empty() {
            let mut profile = serde_json::json!({
                "id": "default", "name": tr!("prefs-default-profile"), "icon": 0,
                "settings": self.settings.settings_value(),
            });
            capture_git_profile(&mut profile, &global_profile_config());
            profiles.push(profile);
            self.settings.set_root("activeProfile", "default");
        }
    }

    pub(crate) fn edit_profile_dialog(&mut self, index: usize) {
        use super::dialogs::{Dialog, Field, FieldKind};
        let profiles = self.profiles();
        let Some(profile) = profiles.get(index).cloned().or_else(|| {
            (profiles.is_empty() && index == 0).then(|| serde_json::json!({"id": "default", "name": tr!("prefs-default-profile"), "icon": 0}))
        }) else { return };
        let id = profile["id"].clone();
        let icons = (0..4).map(|i| (i.to_string(), tr!("prefs-icon", number = i + 1))).collect();
        let fields = vec![
            Field::new("icon", tr!("prefs-profile-icon"), FieldKind::Select(icons)),
            Field::new("name", tr!("prefs-profile-name-2"), FieldKind::Text),
        ];
        self.dialog = Some(Dialog::form(tr!("prefs-edit-profile-2"), fields, tr!("prefs-save"), move |app, values| {
            let mut profiles = app.profiles();
            if id == "default" {
                app.ensure_default_profile(&mut profiles);
            }
            let Some(profile) = profiles.iter_mut().find(|profile| profile["id"] == id) else {
                return app.toast(false, tr!("prefs-this-profile-is-no-longer-available"));
            };
            profile["name"] = serde_json::json!(values.text("name").trim());
            profile["icon"] = serde_json::json!(values.text("icon").parse::<u32>().unwrap_or(0));
            app.settings.set_root("profiles", profiles);
        })
        .text_value("name", profile["name"].as_str().unwrap_or(tr!("prefs-profile")))
        .text_value("icon", &profile["icon"].as_u64().unwrap_or(0).to_string())
        .checked(|v| v.text("name").trim().is_empty().then(String::new)));
    }

    /// Switch profile: keep this profile's settings, load the other's, and apply its Git identity.
    pub(crate) fn switch_profile(&mut self, index: usize) {
        let mut profiles = self.profiles();
        if profiles.is_empty() {
            return self.toast(false, tr!("prefs-add-a-profile-in-preferences-profiles"));
        }
        let active = self.settings.active_profile_index();
        if index == active || index >= profiles.len() {
            return;
        }
        let current = self.settings.settings_value();
        let identity = global_profile_config();
        if let Some(p) = profiles.get_mut(active) {
            p["settings"] = current.clone();
            capture_git_profile(p, &identity);
        }
        let target = profiles[index].clone();
        let mut next = target.get("settings").cloned().filter(|v| v.is_object()).unwrap_or_else(|| serde_json::json!({}));
        next["recents"] = current.get("recents").cloned().unwrap_or_else(|| serde_json::json!([]));
        // A profile that never saved the choice goes by the one on screen now, not by a default of "on".
        let keep = next.get("keepGitconfigUpdated").and_then(|v| v.as_bool()).or_else(|| current.get("keepGitconfigUpdated").and_then(|v| v.as_bool())).unwrap_or(true);
        let author = std::cell::RefCell::new(gitcraft_core::accounts::AuthorChange::default());
        let install = || {
            // Validate the outgoing snapshot again under the same lock used by
            // Preferences. Never replace an author or signing choice edited since the picker read it.
            if global_profile_config() != identity {
                return Err(tr!("prefs-profile-changed-retry").into());
            }
            let mut change = author.borrow_mut();
            change.install(target["gitName"].as_str().unwrap_or(""), target["gitEmail"].as_str().unwrap_or(""))?;
            // Profiles saved before signing was recorded leave the current choice in place.
            for (field, key) in SIGNING_FIELDS {
                if let Some(on) = target.get(field).and_then(serde_json::Value::as_bool) {
                    change.install_flag(key, on, identity.get(key).is_some_and(|v| v == "true"))?;
                }
            }
            for (field, key) in SIGNING_TEXT_FIELDS {
                if let Some(value) = target.get(field).and_then(serde_json::Value::as_str) {
                    change.install_text(key, value.trim(), identity.get(key).map_or("", String::as_str))?;
                }
            }
            Ok(())
        };
        let rollback = || author.borrow_mut().rollback();
        if let Err(e) = self.settings.commit_profile_switch(profiles, target["id"].clone(), next, keep, install, rollback) {
            return self.toast(false, tr!("prefs-could-not-switch-profile", error = e));
        }
        self.workspaces_page.editing = None;
        self.sync_backend();
        self.launchpad.reset_view();
        self.reset_launchpad();
        let theme = self.settings.theme();
        super::theme::choose(super::theme::Theme::from_id(&theme), &self.ctx);
        self.sync_vs_theme();
        self.ctx.set_zoom_factor(self.settings.zoom());
        self.prefs_data.account = None;
        self.prefs_data.config.clear();
        self.invalidate_commit_identities();
        self.reload_all();
        self.toast(true, tr!("prefs-switched-to-profile", name = target["name"].as_str().unwrap_or("")));
    }

    pub(crate) fn remove_profile(&mut self, index: usize) {
        let mut profiles = self.profiles();
        if index == self.settings.active_profile_index() || profiles.len() <= 1 {
            return self.toast(false, tr!("prefs-switch-to-another-profile-before-deleting"));
        }
        if index < profiles.len() {
            profiles.remove(index);
            self.settings.set_root("profiles", profiles);
        }
    }

    pub(crate) fn add_profile_dialog(&mut self) {
        use super::dialogs::{Dialog, Field, FieldKind};
        // A new profile starts with the signing choices in use now.
        let signing = global_profile_config();
        let icons: Vec<(String, String)> = (0..4).map(|i| (i.to_string(), tr!("prefs-icon", number = i + 1))).collect();
        let fields = vec![
            Field::new("icon", tr!("prefs-select-a-profile-icon"), FieldKind::Select(icons)),
            Field::new("name", tr!("prefs-profile-name-2"), FieldKind::Text).placeholder(tr!("prefs-new-profile")),
            Field::new("gitName", tr!("prefs-author-name"), FieldKind::Text),
            Field::new("gitEmail", tr!("prefs-author-email"), FieldKind::Text),
            Field::new("signCommits", tr!("prefs-sign-commits-by-default"), FieldKind::Check),
            Field::new("signTags", tr!("prefs-sign-tags-by-default"), FieldKind::Check),
            Field::new("copy", tr!("prefs-copy-settings-from-current-profile"), FieldKind::Check),
        ];
        let d = Dialog::form(tr!("prefs-add-profile"), fields, tr!("prefs-add-profile"), |app, v| {
            let mut profiles = app.profiles();
            app.ensure_default_profile(&mut profiles);
            let id = format!("p{}", chrono::Local::now().timestamp_millis());
            let settings = if v.flag("copy") { app.settings.settings_value() } else { serde_json::Value::Null };
            let name = if v.text("name").trim().is_empty() { tr!("prefs-profile").to_owned() } else { v.text("name").trim().to_owned() };
            profiles.push(serde_json::json!({"id": id, "name": name, "gitName": v.text("gitName").trim(), "gitEmail": v.text("gitEmail").trim(),
                "signCommits": v.flag("signCommits"), "signTags": v.flag("signTags"),
                // Git's defaults: OpenPGP, with the key chosen from the author email.
                "signingKey": "", "signingFormat": "", "icon": v.text("icon").parse::<u32>().unwrap_or(0), "settings": settings}));
            app.settings.set_root("profiles", profiles);
        })
        .width(584.0)
        .text_value("icon", "0")
        .flag_value("signCommits", signing.get("commit.gpgsign").is_some_and(|v| v == "true"))
        .flag_value("signTags", signing.get("tag.gpgSign").is_some_and(|v| v == "true"))
        .flag_value("copy", true)
        .checked(|v| v.text("name").trim().is_empty().then(String::new));
        self.dialog = Some(d);
    }

    /// Show a workspace's repositories, branch status and bulk actions without opening them.
    pub(crate) fn open_workspace_dashboard(&mut self, index: usize) {
        let ws: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
        let Some(w) = ws.get(index) else { return };
        let Some(id) = w["id"].as_str().map(str::to_owned) else { return };
        self.settings.set("activeWorkspace", id.clone());
        self.select_workspace(&id);
    }

    pub(crate) fn preview_editor_workspace(&mut self, file: String) {
        use super::dialogs::{Body, Dialog};
        let dialog = Dialog::new(tr!("prefs-import-workspace-file"), Body::Text(tr!("prefs-checking-the-workspace-folders").into()));
        let token = dialog.token;
        self.show_dialog(dialog);
        self.spawn(move || {
            let result = gitcraft_core::workspace_import::read_workspace(std::path::Path::new(&file));
            super::Msg::Apply(Box::new(move |app| {
                if app.dialog.as_ref().is_some_and(|dialog| dialog.token == token) {
                    match result {
                        Ok(rows) => app.review_editor_workspace(&file, rows),
                        Err(error) => app.show_dialog(Dialog::new(tr!("prefs-import-workspace-file"), Body::Info(error)).cancel_label(tr!("prefs-close"))),
                    }
                }
            }))
        });
    }

    fn review_editor_workspace(&mut self, file: &str, rows: Vec<gitcraft_core::workspace_import::WorkspaceFolder>) {
        use gitcraft_core::workspace_import::WorkspaceFolderStatus;
        use super::dialogs::{Body, Dialog};
        use super::widgets::Kind;
        let name = std::path::Path::new(file).file_stem().and_then(|name| name.to_str()).unwrap_or(tr!("prefs-imported-workspace"));
        let selected: Vec<bool> = rows.iter().map(|row| matches!(row.status, WorkspaceFolderStatus::Repository(_))).collect();
        let state = std::rc::Rc::new(std::cell::RefCell::new((name.to_owned(), selected)));
        let check = state.clone();
        let draw = state.clone();
        let rows = std::rc::Rc::new(rows);
        let entries = rows.clone();
        let path = file.to_owned();
        let body = Body::Custom(Box::new(move |_, ui| {
            let c = super::theme::p();
            let mut data = draw.borrow_mut();
            ui.add(egui::Label::new(&path).wrap().selectable(true));
            ui.label(tr!("prefs-workspace-name"));
            let width = ui.available_width().min(390.0);
            widgets::field(ui, &mut data.0, tr!("prefs-workspace-name"), width, 28.0, 12.5);
            ui.label(egui::RichText::new(tr!("prefs-of-folders-selected", count = data.1.iter().filter(|pick| **pick).count(), total = entries.len())).size(12.0).color(c.fg3));
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                if entries.is_empty() {
                    ui.label(tr!("prefs-this-workspace-has-no-folders"));
                }
                for (index, entry) in entries.iter().enumerate() {
                    let (status, color) = match entry.status {
                        WorkspaceFolderStatus::Repository(_) => ("", c.fg2),
                        WorkspaceFolderStatus::Duplicate => (tr!("prefs-duplicate-repository"), c.fg3),
                        WorkspaceFolderStatus::Missing => (tr!("prefs-folder-is-missing"), super::theme::WARN),
                        WorkspaceFolderStatus::NotRepository => (tr!("prefs-no-git-repository"), c.fg3),
                        WorkspaceFolderStatus::NonLocal => (tr!("prefs-local-folder-required"), c.fg3),
                    };
                    let label = entry.name.as_deref().filter(|name| !name.is_empty()).unwrap_or_else(|| {
                        std::path::Path::new(&entry.path).file_name().and_then(|name| name.to_str()).unwrap_or(&entry.path)
                    });
                    ui.push_id(index, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if status.is_empty() {
                                widgets::checkbox(ui, &mut data.1[index], label, 12.5);
                            } else {
                                ui.label(egui::RichText::new(label).size(12.5).color(c.fg2));
                                ui.label(egui::RichText::new(status).size(11.5).color(color));
                            }
                        });
                        let folder = gitcraft_core::git::redact_diagnostic(&entry.path);
                        ui.add(egui::Label::new(egui::RichText::new(&folder).size(11.5).color(c.fg3)).truncate()).on_hover_text(&folder);
                        if let WorkspaceFolderStatus::Repository(root) = &entry.status
                            && let Some(root) = root.to_str()
                            && !super::same_folder(root, &entry.path)
                        {
                            ui.label(egui::RichText::new(tr!("prefs-repository-root", root = crate::plain_path(root))).size(11.5).color(c.fg3));
                        }
                        ui.separator();
                    });
                }
            });
            false
        }));
        self.show_dialog(Dialog::new(tr!("prefs-review-workspace-import"), body).width(720.0).resizable_height(420.0)
            .checked(move |_| {
                let data = check.borrow();
                (data.0.trim().is_empty() || !data.1.iter().any(|pick| *pick)).then(String::new)
            })
            .choice(tr!("prefs-import-workspace"), Kind::Primary, move |app, _| {
                let data = state.borrow();
                let repos = rows.iter().zip(&data.1).filter_map(|(row, chosen)| {
                    if let WorkspaceFolderStatus::Repository(path) = &row.status && *chosen {
                        Some(crate::plain_path(&path.to_string_lossy()))
                    } else {
                        None
                    }
                }).collect();
                if let Some(id) = app.create_workspace(data.0.trim(), repos) {
                    app.select_workspace(&id);
                }
            }));
    }

    pub(crate) fn ssh_key_dialog(&mut self, email: String) {
        use super::dialogs::{Dialog, Field, FieldKind};
        let name = format!("gitcraft_{}", chrono::Local::now().timestamp());
        let fields = vec![
            Field::new("name", tr!("prefs-key-filename"), FieldKind::Text),
            Field::new("passphrase", tr!("prefs-passphrase-optional"), FieldKind::Password),
            Field::new("agent", tr!("prefs-add-to-the-local-ssh-agent"), FieldKind::Check),
        ];
        let d = Dialog::form(tr!("prefs-generate-ssh-key"), fields, tr!("prefs-generate"), move |app, v| {
            let (name, pass, agent) = (v.text("name"), v.text("passphrase"), v.flag("agent"));
            let email = email.clone();
            app.spawn(move || {
                let r = gitcraft_core::accounts::generate_ssh_key(&email, &name, &pass, agent);
                super::Msg::Apply(Box::new(move |app: &mut App| match r {
                    Ok(key) => {
                        app.settings.set("sshUseAgent", key.agent_added);
                        app.settings.set("sshPrivateKey", key.private_path.clone());
                        app.settings.set("sshPublicKey", format!("{}.pub", key.private_path));
                        app.ctx.copy_text(key.public_key);
                        match key.agent_error {
                            Some(e) => app.toast(false, e),
                            None => app.toast(true, tr!("prefs-ssh-key-created-and-its-public")),
                        }
                        app.prefs_data.account = None;
                    }
                    Err(e) => app.toast(false, e),
                }))
            });
        })
        .text_value("name", &name)
        .flag_value("agent", true);
        self.dialog = Some(d);
    }

    /// File > Open Repo in New Window: this tab's repository, or one picked now.
    pub(crate) fn open_in_new_window(&mut self) {
        match self.active_tab().and_then(|t| t.path().map(str::to_owned)) {
            Some(path) => self.repository_window(&path),
            None => self.pick_folder(tr!("prefs-choose-a-repository-to-open-in"), super::dialogs::Pick::NewWindow),
        }
    }

    /// Start GitCraft again with only this repository, in a window of its own.
    pub(crate) fn repository_window(&mut self, path: &str) {
        if self.screenshot.is_some() {
            return;
        }
        let path = path.to_owned();
        self.spawn(move || {
            let r = (|| {
                let root = gitcraft_core::git::repo_root(std::path::Path::new(&path)).ok_or(tr!("prefs-choose-the-folder-of-an-existing"))?;
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                std::process::Command::new(exe).arg("--new-window").arg("--").arg(&root).spawn().map_err(|e| tr!("prefs-could-not-open-a-new-window", error = e))?;
                Ok::<_, String>(())
            })();
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if let Err(e) = r {
                    app.toast(false, e);
                }
            }))
        });
    }

    pub(crate) fn sign_out_all(&mut self) {
        self.spawn(move || {
            let failed = gitcraft_core::hosting::SERVICES.iter().filter(|id| gitcraft_core::hosting::save_secret_manually(&gitcraft_core::hosting::secret_name(id), "").is_err()).count();
            gitcraft_core::hosting::sync_git_credentials();
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.hosting_changed();
                if failed > 0 {
                    app.toast(false, tr!("prefs-could-not-remove-credentials-for-integration", count = failed));
                } else {
                    app.toast(true, tr!("prefs-signed-out-of-every-integration"));
                }
            }))
        });
    }

    /// Whether the bell lists the update: while it downloads and once it is ready to install.
    pub(crate) fn update_row(&self) -> bool {
        self.notice_enabled(super::NoticeCategory::Updates)
            && matches!(self.update.phase, super::updater::Phase::Downloading | super::updater::Phase::Ready | super::updater::Phase::Installing)
    }

    /// The bell's menu. It keeps its own open state, as egui holds one open popup at a time and
    /// its filter and options drop-downs open on top of it. It closes on the bell, Escape, or a
    /// click outside it and its drop-downs.
    pub(crate) fn notifications(&mut self, ui: &mut egui::Ui, bell: &egui::Response) {
        let open_id = egui::Id::NULL.with("notifications_open");
        let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        if bell.clicked() {
            open = !open;
        }
        if open {
            let mut drops = Vec::new();
            let mut close = false;
            let shown = egui::Popup::menu(bell)
                .open(true)
                .close_behavior(egui::PopupCloseBehavior::IgnoreClicks)
                .show(|ui| self.notification_menu(ui, &mut drops, &mut close));
            let menu = shown.map(|s| s.response.rect);
            let (clicked, at, escape) = ui.input(|i| (i.pointer.any_click(), i.pointer.interact_pos(), i.key_pressed(egui::Key::Escape)));
            let inside = |p: egui::Pos2| bell.rect.contains(p) || menu.is_some_and(|r| r.contains(p)) || drops.iter().any(|r: &egui::Rect| r.contains(p));
            let outside = clicked && at.is_some_and(|p| !inside(p));
            if close || outside || (escape && drops.is_empty()) {
                open = false;
            }
        }
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }

    /// The bell menu's content: notifications newest first, a filter, and mark all read or unread.
    /// `drops` gets the rectangles of its open drop-downs; `close` is set to close the menu.
    fn notification_menu(&mut self, ui: &mut egui::Ui, drops: &mut Vec<egui::Rect>, close: &mut bool) {
        use super::NoticeCategory;
        let c = p();
        ui.set_width((ui.ctx().content_rect().width() - 24.0).min(340.0));
        let filter_id = egui::Id::NULL.with("notice_filter");
        let mut filter: NoticeFilter = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr!("prefs-notifications")).font(super::fonts::semibold(13.0)).color(c.fg));
            ui.add_space(8.0);
            let pick = ui.add(egui::Button::new(egui::RichText::new(format!("{} ▾", filter.label())).size(12.5).color(c.white(0.8))).fill(egui::Color32::TRANSPARENT).stroke(egui::Stroke::new(1.0, c.white(0.15))).min_size(egui::vec2(0.0, 22.0))).tip(tr!("prefs-filter-notifications"));
            let drop = egui::Popup::menu(&pick).show(|ui| {
                for choice in [NoticeFilter::All, NoticeFilter::Read, NoticeFilter::Unread] {
                    if ui.selectable_label(choice == filter, choice.label()).clicked() {
                        filter = choice;
                    }
                }
            });
            drops.extend(drop.map(|d| d.response.rect));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let more = ui.add(egui::Button::new(egui::RichText::new("⋮").size(15.0).color(c.white(0.7))).frame_when_inactive(false).min_size(egui::vec2(22.0, 22.0))).tip(tr!("prefs-notification-options"));
                let drop = egui::Popup::menu(&more).align(egui::RectAlign::BOTTOM_END).show(|ui| {
                    let settings = &self.settings;
                    let enabled = |category: NoticeCategory| category.preference().is_none_or(|key| settings.flag(key, true));
                    let visible = || self.notices.iter().filter(|notice| filter.includes(notice, enabled));
                    let any_unread = visible().any(|notice| !notice.read);
                    let any_read = visible().any(|notice| notice.read);
                    if ui.add_enabled(any_unread, egui::Button::new(tr!("prefs-mark-all-as-read"))).clicked() {
                        filter.mark_all(&mut self.notices, true, enabled);
                    }
                    if ui.add_enabled(any_read, egui::Button::new(tr!("prefs-mark-all-as-unread"))).clicked() {
                        filter.mark_all(&mut self.notices, false, enabled);
                    }
                    if ui.button(tr!("prefs-notification-settings")).clicked() {
                        self.open_prefs(Some("notifications"));
                        *close = true;
                    }
                });
                drops.extend(drop.map(|d| d.response.rect));
            });
        });
        ui.data_mut(|d| d.insert_temp(filter_id, filter));
        ui.separator();
        // The update, above the notifications while one is downloading or ready to install.
        let update_row = self.update_row() && filter.matches(false);
        if update_row {
            let ready = self.update.phase == super::updater::Phase::Ready;
            let installing = self.update.phase == super::updater::Phase::Installing;
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), egui::Sense::hover());
                icons::paint(ui, r, Icon::TriangleAlert, 14.0, WARN);
                let text = if installing {
                    tr!("app-installing-gitcraft-update").to_owned()
                } else if ready {
                    tr!("app-update-to-version", version = self.update.version())
                } else {
                    tr!("prefs-downloading-update").to_owned()
                };
                ui.label(egui::RichText::new(text).size(12.5).color(c.white(1.0)));
                if !installing {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = if ready { tr!("prefs-restart") } else { tr!("prefs-update-now") };
                        let link = ui.add_enabled(ready, egui::Label::new(egui::RichText::new(label).size(12.5).color(c.link).underline()).sense(egui::Sense::click()));
                        if link.clicked() {
                            self.install_update();
                            *close = true;
                        }
                    });
                }
            });
            ui.separator();
        }
        let shown: Vec<usize> = (0..self.notices.len()).rev().filter(|i| {
            let notice = &self.notices[*i];
            filter.includes(notice, |category| self.notice_enabled(category))
        }).collect();
        if shown.is_empty() {
            if update_row {
                return;
            }
            ui.vertical_centered(|ui| ui.label(egui::RichText::new(filter.empty_message()).size(12.5).color(c.fg3)));
            return;
        }
        let mut remove = None;
        let mut open_repo = None;
        let mut follow = None;
        egui::ScrollArea::vertical().max_height((ui.ctx().content_rect().height() - 168.0).max(120.0)).show(ui, |ui| {
            for i in shown {
                let n = &mut self.notices[i];
                if let Some((path, name)) = &n.repository {
                    let label = tr!("app-action-in-repository", action = n.action.unwrap_or(tr!("prefs-git-operation")), repository = name);
                    if widgets::link(ui, &label, 12.5).on_hover_text(path).clicked() {
                        n.read = true;
                        open_repo = Some(path.clone());
                    }
                }
                ui.horizontal_top(|ui| {
                    if !n.read {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(7.0, 16.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.5, egui::Color32::from_rgb(0x2f, 0x81, 0xf7));
                    }
                    let text: String = if n.text.chars().count() > 240 { n.text.chars().take(239).collect::<String>() + "…" } else { n.text.clone() };
                    ui.add(egui::Label::new(egui::RichText::new(text).size(12.5).color(if n.read { c.white(0.6) } else { c.white(1.0) })).wrap());
                });
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(widgets::format_date(n.at, "MM/DD/YYYY h:mm A")).size(11.0).color(c.fg3));
                    let label = match n.category {
                        NoticeCategory::Git => Some(tr!("prefs-activity-log")),
                        NoticeCategory::Hosting => Some(tr!("prefs-launchpad")),
                        NoticeCategory::Updates => Some(tr!("prefs-check-for-updates")),
                        NoticeCategory::Other => None,
                    };
                    if let Some(label) = label && widgets::link(ui, label, 11.0).clicked() {
                        n.read = true;
                        follow = Some(n.category);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if notice_button(ui, Icon::Trash2, tr!("prefs-remove-notification")).clicked() {
                            remove = Some(i);
                        }
                        let (icon, label) = if n.read { (Icon::Undo2, tr!("prefs-mark-as-unread")) } else { (Icon::Check, tr!("prefs-mark-as-read")) };
                        if notice_button(ui, icon, label).clicked() {
                            n.read = !n.read;
                        }
                    });
                });
                ui.separator();
            }
        });
        if let Some(i) = remove {
            self.notices.remove(i);
        }
        if let Some(path) = open_repo {
            self.open_repo(&path);
            *close = true;
        }
        if let Some(category) = follow {
            match category {
                NoticeCategory::Git => self.log_dialog(),
                NoticeCategory::Hosting => self.open_launchpad(),
                NoticeCategory::Updates => self.check_for_updates(),
                NoticeCategory::Other => {}
            }
            *close = true;
        }
    }
}

fn notice_button(ui: &mut egui::Ui, icon: Icon, label: &str) -> egui::Response {
    let c = p();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
    icons::paint(ui, rect, icon, 13.0, if response.hovered() || response.has_focus() { c.fg } else { c.fg2 });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    response.tip(label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Notice, StartOptions};

    #[test]
    fn editing_the_default_profile_keeps_current_preferences() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("tabWidth", 256);
        app.edit_profile_dialog(0);
        let mut dialog = app.dialog.take().unwrap();
        assert_eq!(dialog.values.text("name"), "Default Profile");
        assert!(app.profiles().is_empty());
        dialog.values.0.insert("name".into(), super::super::dialogs::Value::Text("Personal".into()));
        dialog.values.0.insert("icon".into(), super::super::dialogs::Value::Text("2".into()));
        (dialog.choices.pop().unwrap().then)(&mut app, &dialog.values);
        assert_eq!(app.settings.active_profile(), ("Personal".into(), 2));
        assert_eq!(app.profiles()[0]["settings"]["tabWidth"], 256);
        assert_eq!(app.settings.num("tabWidth", 0.0), 256.0);
    }

    #[test]
    fn switching_profiles_carries_signing_settings() {
        // A switch writes the global Git configuration. Isolate it, and the
        // application folders, in a child process with its own environment.
        const CHILD: &str = "GITCRAFT_PROFILE_SIGNING_FIXTURE";
        let Some(root) = std::env::var_os(CHILD) else {
            let scratch = tempfile::Builder::new().prefix("gitcraft-profile-signing-").tempdir().unwrap();
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            for (name, _) in std::env::vars_os() {
                if name.to_string_lossy().to_ascii_uppercase().starts_with("GIT_") {
                    child.env_remove(name);
                }
            }
            for name in [CHILD, "HOME", "USERPROFILE", "LOCALAPPDATA", "APPDATA", "XDG_RUNTIME_DIR"] {
                child.env(name, scratch.path());
            }
            for name in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME"] {
                child.env(name, scratch.path().join(name));
            }
            let config = scratch.path().join("global.gitconfig");
            std::fs::write(&config, "[user]\n\tname = One\n\temail = one@example.com\n\tsigningkey = ONEKEY\n[commit]\n\tgpgsign = true\n").unwrap();
            let status = child.current_dir(scratch.path())
                .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", &config)
                .args(["--exact", "app::prefs::tests::switching_profiles_carries_signing_settings", "--nocapture"])
                .status().unwrap();
            assert!(status.success() && scratch.path().join("passed").is_file());
            return;
        };
        let root = std::path::PathBuf::from(root);
        assert!(root.file_name().unwrap().to_string_lossy().starts_with("gitcraft-profile-signing-"));
        assert_eq!(std::env::var_os("GIT_CONFIG_GLOBAL").as_deref(), Some(root.join("global.gitconfig").as_os_str()));
        let settings = gitcraft_core::paths::config_dir().join("settings.json");
        assert!(settings.starts_with(&root));
        let git = || {
            let config = global_profile_config();
            let get = |key: &str| config.get(key).cloned().unwrap_or_default();
            (get("user.name"), get("commit.gpgsign"), get("tag.gpgSign"), get("user.signingkey"), get("gpg.format"))
        };
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::open_at(settings));
        app.settings.set_root("profiles", serde_json::json!([
            {"id": "p1", "name": "One", "icon": 0, "gitName": "One", "gitEmail": "one@example.com", "settings": {}},
            {"id": "p2", "name": "Two", "icon": 1, "gitName": "Two", "gitEmail": "two@example.com",
                "signCommits": false, "signTags": true, "signingKey": "~/.ssh/two.pub", "signingFormat": "ssh", "settings": {}},
            // Saved before profiles recorded signing: switching keeps the current choice.
            {"id": "p3", "name": "Old", "icon": 2, "gitName": "Old", "gitEmail": "old@example.com", "settings": {}},
        ]));
        app.settings.set_root("activeProfile", "p1");

        app.switch_profile(1);
        assert_eq!(app.settings.active_profile_id(), "p2");
        assert_eq!(git(), ("Two".into(), "false".into(), "true".into(), "~/.ssh/two.pub".into(), "ssh".into()));
        assert_eq!((&app.profiles()[0]["signingKey"], &app.profiles()[0]["signingFormat"]), (&serde_json::json!("ONEKEY"), &serde_json::json!("")));
        assert_eq!((&app.profiles()[0]["signCommits"], &app.profiles()[0]["signTags"]), (&serde_json::json!(true), &serde_json::json!(false)));

        app.switch_profile(2);
        assert_eq!(app.settings.active_profile_id(), "p3");
        assert_eq!(git(), ("Old".into(), "false".into(), "true".into(), "~/.ssh/two.pub".into(), "ssh".into()));
        assert_eq!((&app.profiles()[1]["signCommits"], &app.profiles()[1]["signTags"]), (&serde_json::json!(false), &serde_json::json!(true)));

        app.switch_profile(0);
        assert_eq!(app.settings.active_profile_id(), "p1");
        // An empty format removes gpg.format, so Git uses OpenPGP again.
        assert_eq!(git(), ("One".into(), "true".into(), "false".into(), "ONEKEY".into(), String::new()));
        assert!(!std::fs::read_to_string(root.join("global.gitconfig")).unwrap().contains("format"));
        // Old records gain the choices in use when they are left.
        assert_eq!((&app.profiles()[2]["signCommits"], &app.profiles()[2]["signTags"]), (&serde_json::json!(false), &serde_json::json!(true)));
        assert_eq!((&app.profiles()[2]["signingKey"], &app.profiles()[2]["signingFormat"]), (&serde_json::json!("~/.ssh/two.pub"), &serde_json::json!("ssh")));
        std::fs::write(root.join("passed"), "").unwrap();
    }

    #[test]
    fn new_profiles_use_the_default_signing_format_and_key() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.add_profile_dialog();
        let mut dialog = app.dialog.take().unwrap();
        assert!(!dialog.values.0.contains_key("signingKey") && !dialog.values.0.contains_key("signingFormat"));
        dialog.values.0.insert("name".into(), super::super::dialogs::Value::Text("Work".into()));
        (dialog.choices.pop().unwrap().then)(&mut app, &dialog.values);
        let added = app.profiles().into_iter().find(|p| p["name"] == "Work").unwrap();
        assert_eq!((&added["signingKey"], &added["signingFormat"]), (&serde_json::json!(""), &serde_json::json!("")));
    }

    #[test]
    fn failure_toasts_stay_in_the_notification_inbox() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.toast(true, "success");
        app.toast(false, "operation failed");
        assert_eq!(app.notices.len(), 1);
        assert_eq!(app.notices[0].text, "operation failed");
        assert!(!app.notices[0].read);
    }

    #[test]
    fn disabling_one_notification_category_preserves_other_notices_and_error_toasts() {
        use super::super::NoticeCategory;
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("notifyGitJobs", false);
        app.toast_category("fetch failed", NoticeCategory::Git);
        app.toast_category("provider failed", NoticeCategory::Hosting);
        app.toast_category("update failed", NoticeCategory::Updates);
        assert_eq!(app.notices.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(), ["provider failed", "update failed"]);
        assert_eq!(app.toasts.len(), 3);
        app.settings.set("notifyUpdates", false);
        app.update.phase = super::super::updater::Phase::Ready;
        assert!(!app.update_row());
        assert!(app.notice_enabled(NoticeCategory::Hosting));
    }

    #[test]
    fn notification_bulk_actions_use_the_list_filter() {
        let mut notices = [
            Notice { text: "already read".into(), repository: None, action: None, at: 0, read: true, category: super::super::NoticeCategory::Other },
            Notice { text: "unread".into(), repository: None, action: None, at: 1, read: false, category: super::super::NoticeCategory::Other },
        ];
        NoticeFilter::Read.mark_all(&mut notices, true, |_| true);
        assert_eq!(notices.each_ref().map(|notice| notice.read), [true, false]);
        NoticeFilter::Unread.mark_all(&mut notices, false, |_| true);
        assert_eq!(notices.each_ref().map(|notice| notice.read), [true, false]);
        NoticeFilter::Unread.mark_all(&mut notices, true, |_| true);
        assert_eq!(notices.each_ref().map(|notice| notice.read), [true, true]);
        NoticeFilter::Read.mark_all(&mut notices, false, |_| true);
        assert_eq!(notices.each_ref().map(|notice| notice.read), [false, false]);
    }

    #[test]
    fn workspace_dashboard_shows_only_its_own_repositories() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("workspaces", serde_json::json!([
            {"id": "alpha", "name": "Alpha", "repos": [{"path": "/alpha", "remote": "https://example.test/alpha.git", "name": "alpha"}]},
            {"id": "beta", "name": "Beta", "repos": ["/beta"]},
        ]));
        app.open_workspace_dashboard(0);
        assert!(matches!(app.active_tab().map(|tab| &tab.kind), Some(crate::app::TabKind::Workspaces)));
        assert_eq!(app.workspaces_page.selected.as_deref(), Some("alpha"));
        let render = |app: &mut App| ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(930.0, 669.0))),
            ..Default::default()
        }, |ui| { app.workspace_detail(ui, "alpha"); });
        render(&mut app).textures_delta.clear();
        let mut output = render(&mut app);
        let texts: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        }).collect();
        output.textures_delta.clear();
        assert!(texts.iter().any(|text| text == "alpha"));
        assert!(!texts.iter().any(|text| text == "beta" || text == "/beta"));
    }

}
