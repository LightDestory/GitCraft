//! Preferences, open tabs and drafts, kept in `settings.json` in the application config folder.
//! Startup migrates earlier installations before opening this store.
//!
//! The document is held as JSON and only the keys this interface knows are read or changed:
//! everything else (drafts, profiles, preferences from other versions) is written back
//! exactly as it was read.
//!
//! A repository window runs as a process of its own, with its own copy. Each window saves only
//! what it changed, merged into the file as it is on disk, and reads the file again when
//! another window wrote it, so changes made in both windows are all kept.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use gitcraft_core::settings_file::Changes;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

/// Wait this long after the first change before writing, so typing doesn't write on every key.
/// Later changes never push a waiting write back.
const SAVE_AFTER: Duration = Duration::from_millis(400);
/// After a failed write, wait this long before trying again, so a full or read-only disk
/// doesn't bring a write and a notice every frame.
const RETRY_AFTER: Duration = Duration::from_secs(10);
/// How often to look whether another window changed the file.
const CHECK_EVERY: Duration = Duration::from_secs(1);

/// The zoom steps offered by View > Increase and Decrease Zoom, the status bar and the UI Scale preference.
pub const ZOOM_FACTORS: [f32; 11] = gitcraft_core::metrics::ZOOM_FACTORS;

pub struct Store {
    /// `None` for picture-taking runs, which must neither read nor change the user's file.
    path: Option<PathBuf>,
    doc: Value,
    /// When the unwritten changes are due to be written; `None` when everything is written.
    due: Option<Instant>,
    /// After a write failed, don't try again before this time, however many changes arrive.
    retry: Option<Instant>,
    /// Bumped by every change, so others can tell the preferences moved.
    pub revision: u64,
    /// Shown once at start-up: what was recovered or could not be read.
    pub warning: Option<String>,
    // Keep the reason writes are disabled even after the startup toast.
    save_disabled: Option<String>,
    /// False in a repository window of its own, whose tabs aren't the ones to reopen.
    pub shares_tabs: bool,
    /// What this window changed and has not written yet.
    changes: Changes,
    /// When the file was last written, as this window last read or wrote it.
    seen: Option<SystemTime>,
    /// When the file was last looked at for changes from another window.
    checked: Option<Instant>,
    /// Set when another window's changes were read in; see [`Store::take_reloaded`].
    reloaded: bool,
    /// A failed/busy external reload needs another frame even when the window is idle.
    reload_pending: bool,
}

fn modified(path: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

pub fn file() -> PathBuf {
    gitcraft_core::paths::config_dir().join("settings.json")
}

impl Store {
    pub fn open() -> Store {
        Self::open_at(file())
    }

    pub(crate) fn open_at(path: PathBuf) -> Store {
        let (doc, warning) = match gitcraft_core::settings_file::load(&path) {
            Ok(Value::Null) => (Value::Object(Map::new()), None),
            Ok(mut doc) => {
                let warning = doc.as_object_mut().and_then(|o| o.remove("recoveryWarning")).and_then(|w| w.as_str().map(str::to_owned));
                (doc, warning)
            }
            Err(e) => (Value::Object(Map::new()), Some(e)),
        };
        // A file that could not be read is left alone rather than overwritten with defaults.
        let path = if warning.as_deref().is_some_and(|w| gitcraft_l10n::mentions!(w, "core-system-could-not-read-the-existing-preferences", path, error)) { None } else { Some(path) };
        let seen = path.as_deref().and_then(modified);
        Store { save_disabled: path.is_none().then(|| warning.clone()).flatten(), path, doc, due: None, retry: None, revision: 1, warning, shares_tabs: true, changes: Changes::default(), seen, checked: None, reloaded: false, reload_pending: false }
    }

    /// Defaults only, saved nowhere.
    pub fn in_memory() -> Store {
        Store { save_disabled: None, path: None, doc: Value::Object(Map::new()), due: None, retry: None, revision: 1, warning: None, shares_tabs: true, changes: Changes::default(), seen: None, checked: None, reloaded: false, reload_pending: false }
    }

    fn settings(&self) -> Option<&Map<String, Value>> {
        self.doc.get("settings")?.as_object()
    }

    /// A preference, or `None` when it is missing or of another type.
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_value(self.value(key)?.clone()).ok()
    }

    pub(crate) fn value(&self, key: &str) -> Option<&Value> {
        self.settings()?.get(key)
    }

    pub fn set(&mut self, key: &str, value: impl Serialize) {
        let Ok(value) = serde_json::to_value(value) else { return };
        if key == "workspaces" && self.value(key) != Some(&value) && self.changes.workspace_base.is_none() {
            self.changes.workspace_base = Some((self.profile_id(), self.doc["settings"]["workspaces"].clone()));
        }
        let root = object(&mut self.doc);
        let settings = object(root.entry("settings").or_insert_with(|| Value::Object(Map::new())));
        if settings.get(key) != Some(&value) {
            if key == "ai" {
                self.changes.ai_base.get_or_insert_with(|| settings.get(key).cloned().unwrap_or(Value::Null));
            }
            settings.insert(key.to_owned(), value.clone());
            self.changes.settings.insert(key.to_owned(), Some(value));
            self.touch();
        }
    }

    /// Remove this profile's override so the application default supplies the value.
    pub fn clear(&mut self, key: &str) {
        if self.doc.get_mut("settings").and_then(Value::as_object_mut)
            .and_then(|settings| settings.remove(key)).is_some()
        {
            self.changes.settings.insert(key.to_owned(), None);
            self.touch();
        }
    }

    /// A number preference.
    pub fn num(&self, key: &str, default: f64) -> f64 {
        self.get::<f64>(key).filter(|n| n.is_finite()).unwrap_or(default)
    }

    /// A text preference.
    pub fn string(&self, key: &str, default: &str) -> String {
        self.get::<String>(key).unwrap_or_else(|| default.to_owned())
    }

    /// A key at the top of the document (beside `settings`), such as `drafts` or `profiles`.
    pub fn get_root<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_value(self.doc.get(key)?.clone()).ok()
    }

    pub fn set_root(&mut self, key: &str, value: impl Serialize) {
        let Ok(value) = serde_json::to_value(value) else { return };
        let root = object(&mut self.doc);
        if root.get(key) != Some(&value) {
            if key == "profiles" && self.changes.profiles_base.is_none() {
                self.changes.profiles_base = Some(root.get(key).and_then(Value::as_array).cloned().unwrap_or_default());
            }
            // The first explicit profile inherits preferences entered while
            // the picker still showed the implicit default.
            if key == "profiles" && self.changes.profiles_base.as_ref().is_some_and(Vec::is_empty)
                && self.changes.preference_profile.as_deref() == Some("default")
                && let Some(id) = value.as_array().and_then(|list| list.first()).and_then(|p| p["id"].as_str())
            {
                self.changes.preference_profile = Some(id.to_owned());
                if let Some((owner, _)) = &mut self.changes.workspace_base {
                    id.clone_into(owner);
                }
            }
            root.insert(key.to_owned(), value.clone());
            self.changes.sections.insert(key.to_owned(), Some(value));
            self.touch();
        }
    }

    pub fn recovery_dir(&self) -> Option<PathBuf> {
        Some(self.path.as_ref()?.parent()?.join("editor-recovery"))
    }

    pub fn flag(&self, key: &str, default: bool) -> bool {
        self.get(key).unwrap_or(default)
    }

    pub fn toggle(&mut self, key: &str, default: bool) {
        let now = !self.flag(key, default);
        self.set(key, now);
    }

    pub fn theme(&self) -> String {
        self.get("theme").unwrap_or_else(|| "system".into())
    }

    pub fn zoom(&self) -> f32 {
        self.get::<f32>("zoom").filter(|z| z.is_finite() && *z > 0.0).unwrap_or(1.0)
    }

    pub fn recents(&self) -> Vec<String> {
        self.get("recents").unwrap_or_default()
    }

    /// The alias the user gave a repository tab, if any.
    pub fn alias(&self, path: &str) -> Option<String> {
        self.get::<Map<String, Value>>("aliases")?.get(path)?.as_str().filter(|a| !a.is_empty()).map(str::to_owned)
    }

    pub fn set_alias(&mut self, path: &str, name: &str) {
        let mut aliases: Map<String, Value> = self.get("aliases").unwrap_or_default();
        let name = name.trim();
        if name.is_empty() {
            aliases.remove(path);
        } else {
            aliases.insert(path.to_owned(), Value::from(name));
        }
        self.set("aliases", aliases);
    }

    pub fn tab_width(&self, path: &str) -> Option<f32> {
        self.get::<Map<String, Value>>("tabWidths")?.get(path)?.as_f64().map(|w| w as f32)
    }

    pub fn set_tab_width(&mut self, path: &str, width: f32) {
        self.set_entry("tabWidths", path, Some(Value::from(width.round())));
    }

    /// Forget a dragged width, so the tab fits its title again.
    pub fn clear_tab_width(&mut self, path: &str) {
        self.set_entry("tabWidths", path, None);
    }

    /// Change one entry of a map preference, merged with other windows' entries when saved.
    fn set_entry(&mut self, key: &str, entry: &str, value: Option<Value>) {
        if self.value(key).and_then(|map| map.get(entry)) == value.as_ref() {
            return;
        }
        let root = object(&mut self.doc);
        let settings = object(root.entry("settings").or_insert_with(|| Value::Object(Map::new())));
        let map = object(settings.entry(key).or_insert_with(|| Value::Object(Map::new())));
        match &value {
            Some(value) => {
                map.insert(entry.to_owned(), value.clone());
            }
            None => {
                map.remove(entry);
                if map.is_empty() { settings.remove(key); }
            }
        }
        self.changes.entries.entry(key.to_owned()).or_default().insert(entry.to_owned(), value);
        self.touch();
    }

    pub(crate) fn active_profile_id(&self) -> &str {
        // Another window can delete the stored profile. Follow the same fallback as the profile picker.
        self.profiles().get(self.active_profile_index()).and_then(|profile| profile.get("id")?.as_str()).unwrap_or("default")
    }

    pub(crate) fn sidebar_expansion(&self, path: &str) -> Option<&Map<String, Value>> {
        self.doc.get("sidebarExpansion")?.get(self.active_profile_id())?.get(path)?.as_object()
    }

    // Apply just this edit to the live document. Keep the same edit for the
    // merge with other windows when we save, even if the profile changes.
    fn record_profile_edit(&mut self, insert: impl FnOnce(&mut Changes) + Clone) {
        let mut change = Changes::default();
        insert.clone()(&mut change);
        change.apply(&mut self.doc).expect("an individual sidebar or review edit has no pending switch");
        insert(&mut self.changes);
        self.touch();
    }

    pub(crate) fn set_sidebar_expansion(&mut self, profile: String, path: String, key: String, expanded: Option<bool>) {
        self.record_profile_edit(move |change| {
            change.sidebar.insert((profile, path, key), expanded);
        });
    }

    pub(crate) fn reviewed_files(&self) -> Option<&Map<String, Value>> {
        self.doc.get("reviewedFiles")?.get(self.active_profile_id())?.as_object()
    }

    pub(crate) fn set_reviewed(&mut self, profile: String, id: String, checked: bool) {
        let timestamp = checked.then(|| SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default().as_millis() as u64);
        self.record_profile_edit(move |change| {
            change.review_marks.entry(profile).or_default().insert(id, timestamp);
        });
    }

    fn profiles(&self) -> &[Value] {
        self.doc.get("profiles").and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }

    pub fn profile_names(&self) -> Vec<String> {
        self.profiles().iter().filter_map(|p| p.get("name")?.as_str().map(str::to_owned)).collect()
    }

    /// Each profile's name and mark colour index, for the profile menu. Before any profile is saved this
    /// is the one active profile, so the menu always lists the profile the window is using.
    pub fn profile_entries(&self) -> Vec<(String, usize)> {
        let saved: Vec<(String, usize)> = self.profiles().iter().filter_map(|p| {
            Some((p.get("name")?.as_str()?.to_owned(), p.get("icon").and_then(Value::as_u64).unwrap_or(0) as usize))
        }).collect();
        if saved.is_empty() { vec![self.active_profile()] } else { saved }
    }

    pub fn active_profile_index(&self) -> usize {
        let active = self.doc.get("activeProfile");
        self.profiles().iter().position(|p| p.get("id") == active).unwrap_or(0)
    }

    /// The id of the profile whose settings are active.
    pub(crate) fn profile_id(&self) -> String {
        self.doc.as_object().map(gitcraft_core::settings_file::workspace_profile).unwrap_or("default").to_owned()
    }

    /// Confirm that a workspace record still matches the persisted profile and record
    /// without rewriting it.
    pub(crate) fn verify_workspace_details(&self, id: &str, expected: &Value) -> Result<(), String> {
        let Some(path) = self.path.clone() else { return Ok(()) };
        let disk = gitcraft_core::settings_file::load_within(&path, Some(Duration::from_millis(50)))?;
        let profile = self.profile_id();
        if disk.as_object().is_none_or(|root| gitcraft_core::settings_file::workspace_profile(root) != profile) {
            return Err(tr!("workspaces-concurrent-edit").into());
        }
        let current = disk.get("settings").and_then(|settings| settings.get("workspaces"))
            .and_then(Value::as_array)
            .and_then(|list| list.iter().find(|record| record["id"].as_str() == Some(id)));
        if current != Some(expected) {
            return Err(tr!("workspaces-concurrent-edit").into());
        }
        Ok(())
    }

    /// Commit a detail edit immediately. Never leave a rejected list in the
    /// deferred queue where a later profile switch could carry it along.
    pub(crate) fn save_workspace_details(&mut self, list: Value) -> Result<(), String> {
        if let Some(error) = &self.save_disabled {
            return Err(error.clone());
        }
        let Some(path) = self.path.clone() else {
            self.set("workspaces", list);
            return Ok(());
        };
        let profile = self.profile_id();
        let mut edit = Changes {
            workspace_base: Some((profile.clone(), self.doc["settings"]["workspaces"].clone())),
            ..Changes::default()
        };
        edit.settings.insert("workspaces".into(), Some(list.clone()));
        let wait = Some(Duration::from_millis(50));
        self.flush_within(wait)?;
        let merged = gitcraft_core::settings_file::save_changes_within(&path, &edit, wait)?;
        self.adopt_saved_document(merged);
        if self.profile_id() != profile || self.value("workspaces") != Some(&list) {
            return Err(tr!("workspaces-concurrent-edit").into());
        }
        Ok(())
    }

    /// The name and icon number of the profile in use.
    pub fn active_profile(&self) -> (String, usize) {
        let profile = self.profiles().get(self.active_profile_index());
        let name = profile.and_then(|p| p.get("name")?.as_str()).unwrap_or(tr!("app-default-profile")).to_owned();
        let icon = profile.and_then(|p| p.get("icon")?.as_u64()).unwrap_or(0) as usize;
        (name, icon)
    }

    /// The repository tabs that were open last time, and which of them was in front.
    pub fn tabs(&self) -> (Vec<String>, usize) {
        let paths = self.doc.get("tabs").and_then(Value::as_array).map(|tabs| tabs.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect()).unwrap_or_default();
        let active = self.doc.get("active").and_then(Value::as_u64).unwrap_or(0) as usize;
        (paths, active)
    }

    pub fn set_tabs(&mut self, paths: Vec<String>, active: usize) {
        if !self.shares_tabs {
            return;
        }
        let root = object(&mut self.doc);
        let tabs = Value::from(paths);
        let active = Value::from(active);
        if root.get("tabs") != Some(&tabs) || root.get("active") != Some(&active) {
            root.insert("tabs".into(), tabs.clone());
            root.insert("active".into(), active.clone());
            self.changes.sections.insert("tabs".into(), Some(tabs));
            self.changes.sections.insert("active".into(), Some(active));
            self.touch();
        }
    }

    fn touch(&mut self) {
        if self.changes.preference_profile.is_none() && (!self.changes.settings.is_empty() || !self.changes.entries.is_empty()) {
            self.changes.preference_profile = Some(self.active_profile_id().to_owned());
        }
        // A stream of small changes, such as a drag, must not delay what is already waiting to be
        // written: a pending commit draft would otherwise wait for the drag to end.
        let due = Instant::now() + SAVE_AFTER;
        self.due = Some(self.due.map_or(due, |current| current.min(due)));
        self.revision += 1;
    }

    /// The whole preferences object (for profiles and backups).
    pub fn settings_value(&self) -> Value {
        self.doc.get("settings").cloned().unwrap_or_else(|| Value::Object(Map::new()))
    }

    pub(crate) fn commit_profile_switch(&mut self, profiles: Vec<Value>, id: Value, settings: Value, sync_author: bool,
        install: impl FnOnce() -> Result<(), String>, rollback: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        if sync_author && self.path.is_none() {
            return Err(tr!("prefs-profile-changed-retry").into());
        }
        let mut next = self.doc.clone();
        let wait = Some(Duration::from_millis(50));
        let expected = match self.flush_within(wait) {
            Ok(()) if self.doc == next => next.clone(),
            Ok(()) => return Err(tr!("prefs-profile-changed-retry").into()),
            Err(error) if self.due.is_none() || sync_author || error == gitcraft_core::settings_file::LOCK_BUSY => return Err(error),
            Err(error) => {
                // The picker includes local edits. Reconstruct that view from disk
                // before trying a switch without author writes. The transaction
                // rechecks the original document and only defers on permission errors.
                let Some(path) = &self.path else { return Err(error) };
                let disk = gitcraft_core::settings_file::load_within(path, wait)?;
                let mut projected = disk.clone();
                self.changes.apply(&mut projected)?;
                if projected != next {
                    return Err(tr!("prefs-profile-changed-retry").into());
                }
                disk
            }
        };
        next["profiles"] = Value::Array(profiles);
        next["activeProfile"] = id;
        next["settings"] = settings;
        if let Some(path) = &self.path {
            let seen = self.seen.take();
            self.reload_pending = true;
            if gitcraft_core::settings_file::commit_profile_switch(path, &expected, &next, sync_author, install, rollback)? {
                // Storage may have become writable since the failed flush.
                self.changes = Changes::default();
                self.due = None;
                self.retry = None;
            } else {
                // The outgoing profile in next already contains its unsaved
                // preferences. Keep shared sections and per-profile sidebar
                // and review edits, without replaying preferences on the target.
                self.changes = Changes {
                    pending_switch: Some((expected, next.clone())),
                    sidebar: std::mem::take(&mut self.changes.sidebar),
                    review_marks: std::mem::take(&mut self.changes.review_marks),
                    sections: std::mem::take(&mut self.changes.sections).into_iter()
                        .filter(|(key, _)| !matches!(key.as_str(), "profiles" | "activeProfile" | "settings"))
                        .collect(),
                    ..Changes::default()
                };
                self.touch();
                self.seen = seen;
                self.reload_pending = false;
                self.warning = Some(tr!("prefs-profile-save-pending").into());
            }
        }
        self.doc = next;
        self.revision += 1;
        Ok(())
    }

    #[cfg(test)]
    /// Replace all preferences (a profile switch): the whole object is written as it is.
    pub fn replace_settings(&mut self, value: Value) {
        object(&mut self.doc).insert("settings".into(), value.clone());
        self.changes.workspace_base = None;
        self.changes.ai_base = None;
        self.changes.preference_profile = None;
        self.changes.settings.clear();
        self.changes.entries.clear();
        self.changes.sections.insert("settings".into(), Some(value));
        self.touch();
    }

    /// Whether another window's changes were read in since the last call, so what is applied
    /// once (the theme, the zoom) can follow.
    pub fn take_reloaded(&mut self) -> bool {
        std::mem::take(&mut self.reloaded)
    }

    /// With nothing waiting to be written: read the file again if another window wrote it.
    fn reload_if_changed(&mut self) {
        self.reload_from(|path| gitcraft_core::settings_file::load_within(path, Some(Duration::from_millis(50))));
    }

    fn reload_from(&mut self, read_document: impl FnOnce(&std::path::Path) -> Result<Value, String>) {
        let Some(path) = self.path.clone() else { return };
        if self.checked.is_some_and(|t| t.elapsed() < CHECK_EVERY) {
            return;
        }
        self.checked = Some(Instant::now());
        let now = modified(&path);
        if now == self.seen {
            self.reload_pending = false;
            return;
        }
        match read_document(&path) {
            Ok(mut doc) => {
                if let Some(root) = doc.as_object_mut() {
                    root.remove("recoveryWarning");
                    if doc != self.doc {
                        self.doc = doc;
                        self.revision += 1;
                        self.reloaded = true;
                    }
                }
                // The document may already be older than a concurrent writer's new file.
                self.seen = now;
                self.reload_pending = false;
            }
            Err(_) => self.reload_pending = true,
        }
    }

    /// Once per frame: write once a waiting change is due.
    pub fn save_when_due(&mut self, ctx: &egui::Context) -> Result<(), String> {
        let now = Instant::now();
        if let Some(retry) = self.retry.filter(|retry| now < *retry) {
            ctx.request_repaint_after(retry - now);
            return Ok(());
        }
        let Some(due) = self.due else {
            self.reload_if_changed();
            if self.reload_pending { ctx.request_repaint_after(CHECK_EVERY); }
            return Ok(());
        };
        if now < due {
            ctx.request_repaint_after(due - now);
            return Ok(());
        }
        // Waiting briefly: a lock another window holds is tried again later, quietly.
        let result = match self.flush_within(Some(std::time::Duration::from_millis(50))) {
            Err(e) if e == gitcraft_core::settings_file::LOCK_BUSY => Ok(()),
            other => other,
        };
        // Still pending (a busy lock or a failed write): come back for it even if nothing else repaints.
        if let Some(next) = self.retry.or(self.due) {
            ctx.request_repaint_after(next.saturating_duration_since(Instant::now()).max(std::time::Duration::from_millis(100)));
        } else if self.reload_pending {
            ctx.request_repaint_after(CHECK_EVERY);
        }
        result
    }

    /// Flush a pending endpoint before queuing a key change. The worker checks
    /// this same snapshot again under the settings lock before making the edit.
    pub(crate) fn prepare_ai_key_change(&mut self) -> Result<(PathBuf, Value), String> {
        // The default provider can save a key before any AI preference exists.
        let expected = self.value("ai").cloned().unwrap_or_else(|| serde_json::json!({}));
        if self.value("ai").is_none() {
            self.set("ai", &expected);
        }
        self.flush_within(Some(Duration::from_millis(50)))?;
        if self.value("ai") != Some(&expected) {
            return Err(tr!("prefs-ai-concurrent-edit").into());
        }
        let path = self.path.clone().ok_or_else(|| tr!("prefs-ai-concurrent-edit").to_owned())?;
        Ok((path, expected))
    }

    fn adopt_saved_document(&mut self, mut merged: Value) {
        // The lock has been released. A fresh stat could belong to a newer
        // document, so force a read on the next idle poll.
        self.seen = None;
        self.reload_pending = true;
        // A backup restored under this save is reported once, not kept in the document.
        if let Some(warning) = merged.as_object_mut().and_then(|root| root.remove("recoveryWarning")).and_then(|w| w.as_str().map(str::to_owned)) {
            self.warning.get_or_insert(warning);
        }
        // What other windows saved meanwhile is now part of this copy too.
        if merged != self.doc {
            self.doc = merged;
            self.revision += 1;
            self.reloaded = true;
        }
    }

    /// Write what has not been written yet (before quitting or restarting), waiting a few
    /// seconds at most for another window's lock.
    pub fn flush(&mut self) -> Result<(), String> {
        self.flush_within(Some(std::time::Duration::from_secs(3)))
    }

    /// Write what has not been written yet. A failed write stays pending and is tried again
    /// a little later.
    fn flush_within(&mut self, wait: Option<std::time::Duration>) -> Result<(), String> {
        if self.due.is_none() {
            return Ok(());
        }
        let Some(path) = self.path.clone() else {
            self.changes = Changes::default();
            self.due = None;
            self.retry = None;
            return Ok(());
        };
        match gitcraft_core::settings_file::save_queued_within(&path, &self.changes, wait) {
            Ok((merged, conflict)) => {
                if let Some(Some(expected)) = self.changes.settings.get("workspaces")
                    && merged["settings"]["workspaces"] != *expected
                {
                    self.warning = Some(tr!("workspaces-concurrent-edit").into());
                }
                if let Some((_, next)) = &self.changes.pending_switch
                    && merged["activeProfile"] != next["activeProfile"]
                {
                    self.warning = Some(tr!("prefs-profile-changed-retry").into());
                }
                if let Some(owner) = &self.changes.preference_profile
                    && (!self.changes.entries.is_empty() || self.changes.settings.keys().any(|k| k != "recents"))
                    && merged.get("activeProfile").and_then(Value::as_str).is_some_and(|id| id != owner)
                {
                    self.warning = Some(tr!("prefs-profile-changed-retry").into());
                }
                if let Some(Some(expected)) = self.changes.settings.get("ai")
                    && merged.get("settings").and_then(|settings| settings.get("ai")) != Some(expected)
                {
                    self.warning = Some(tr!("prefs-ai-concurrent-edit").into());
                }
                self.changes = Changes::default();
                self.due = None;
                self.retry = None;
                self.adopt_saved_document(merged);
                conflict.map_or(Ok(()), Err)
            }
            Err(e) => {
                if e == gitcraft_core::settings_file::LOCK_BUSY {
                    // Another window's save is brief: try again soon, quietly.
                    self.due = Some(Instant::now() + Duration::from_millis(250));
                } else {
                    // A full or read-only disk: keep the changes, but wait out the cooldown
                    // however many changes arrive meanwhile.
                    self.retry = Some(Instant::now() + RETRY_AFTER);
                }
                Err(e)
            }
        }
    }
}

/// The object inside `value`, replacing anything that is not an object.
fn object(value: &mut Value) -> &mut Map<String, Value> {
    if !value.is_object() {
        *value = Value::Object(Map::new());
    }
    value.as_object_mut().expect("just made an object")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conflicting_draft_does_not_replay_a_committed_switch() {
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let original = json!({"activeProfile":"a","profiles":[{"id":"a"},{"id":"b"}],"settings":{}});
        let mut disk = original.clone();
        disk["drafts"] = json!({"repo":"newer"});
        std::fs::write(&path, disk.to_string()).unwrap();
        let mut store = Store::open_at(path.clone());
        let mut next = original.clone();
        next["activeProfile"] = json!("b");
        store.changes.pending_switch = Some((original, next.clone()));
        store.doc = next;
        store.set_root("drafts", json!({"repo":"mine","other":"safe"}));
        assert!(store.flush().is_err());
        assert_eq!(store.doc["drafts"], json!({"repo":"newer","other":"safe"}));
        assert!(store.changes.is_empty());
        store.set("zoom", 1.4);
        store.flush().unwrap();
        assert_eq!(Store::open_at(path).value("zoom"), Some(&json!(1.4)));
    }

    #[test]
    fn first_profile_inherits_pending_workspace_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut store = Store::open_at(path.clone());
        store.set("workspaces", serde_json::json!([{"id":"project"}]));
        store.set_root("profiles", serde_json::json!([{"id":"first"}]));
        store.set_root("activeProfile", "first");
        store.flush().unwrap();
        let saved = Store::open_at(path);
        assert_eq!(saved.value("workspaces").unwrap()[0]["id"], "project");
    }

    #[test]
    fn first_ai_key_change_can_use_the_default_provider() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open_at(dir.path().join("settings.json"));
        let (path, snapshot) = store.prepare_ai_key_change().unwrap();
        gitcraft_core::settings_file::with_current_ai(&path, &snapshot, || Ok(())).unwrap();
    }

    #[test]
    fn stale_key_edits_are_rejected_before_queueing_and_before_execution() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut first = Store::open_at(path.clone());
        let mut second = Store::open_at(path.clone());
        first.set("ai", serde_json::json!({"provider":"custom","endpoint":"https://first.test"}));
        let (file, snapshot) = first.prepare_ai_key_change().unwrap();
        gitcraft_core::settings_file::with_current_ai(&file, &snapshot, || Ok(())).unwrap();
        second.set("ai", serde_json::json!({"provider":"custom","endpoint":"https://stale.test"}));
        assert!(second.prepare_ai_key_change().is_err());
        second.set("ai", serde_json::json!({"provider":"custom","endpoint":"https://second.test"}));
        second.flush().unwrap();
        assert!(gitcraft_core::settings_file::with_current_ai(&file, &snapshot, || panic!("stale edit")).is_err());
    }

    #[test]
    fn stale_ai_changes_do_not_replace_another_windows_connections() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut first = Store::open_at(path.clone());
        let mut stale = Store::open_at(path.clone());
        let saved = serde_json::json!({"provider":"custom", "lastEndpoint":"lm_studio", "connections":{"lm_studio":{"defaultModel":"chosen"}}});
        first.set("ai", &saved);
        first.flush().unwrap();
        stale.set("ai", serde_json::json!({"provider":"custom"}));
        stale.set("ai", serde_json::json!({"provider":"ollama"}));
        stale.set("zoom", 1.5);
        stale.flush().unwrap();
        assert!(stale.warning.is_some());
        assert_eq!(stale.value("ai"), Some(&saved));
        let loaded = Store::open_at(path);
        assert_eq!(loaded.value("ai"), Some(&saved));
        assert_eq!(loaded.zoom(), 1.5);
        stale.set("ai", serde_json::json!({"provider":"codex"}));
        stale.flush().unwrap();
        assert_eq!(stale.value("ai").unwrap()["provider"], "codex");
    }

    #[test]
    fn reload_does_not_mark_an_unread_newer_version_as_seen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, br#"{"settings":{"zoom":1}}"#).unwrap();
        let mut store = Store::open_at(path.clone());
        let before = SystemTime::now() - Duration::from_secs(5);
        std::fs::write(&path, br#"{"settings":{"zoom":2}}"#).unwrap();
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(before).unwrap();
        store.seen = None;
        store.reload_from(|path| {
            let document = gitcraft_core::settings_file::load(path)?;
            // Another window publishes after the reader got its document but before the
            // Store records the read. Distinct mtimes make this race deterministic.
            gitcraft_core::settings_file::save(path, &serde_json::json!({"settings":{"zoom":3}}))?;
            std::fs::File::options().write(true).open(path).unwrap().set_modified(before + Duration::from_secs(1)).unwrap();
            Ok(document)
        });
        assert_eq!(store.zoom(), 2.0);
        store.checked = None;
        store.reload_if_changed();
        assert_eq!(store.zoom(), 3.0);
    }

    #[test]
    fn recovery_reload_is_bounded_and_retries_without_losing_the_current_document() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, br#"{"settings":{"zoom":2}}"#).unwrap();
        let mut store = Store::open_at(path.clone());
        std::fs::write(&path, b"damaged").unwrap();
        std::fs::write(path.with_extension("json.bak"), br#"{"settings":{"zoom":1.5}}"#).unwrap();
        store.seen = None;
        let held = std::fs::File::options().create(true).truncate(false).write(true).open(path.with_extension("json.lock")).unwrap();
        held.lock().unwrap();
        let started = Instant::now();
        store.reload_if_changed();
        assert!(started.elapsed() < Duration::from_secs(1));
        assert_eq!(store.zoom(), 2.0);
        assert!(store.reload_pending);
        assert_eq!(std::fs::read(&path).unwrap(), b"damaged");
        held.unlock().unwrap();
        store.checked = None;
        store.reload_if_changed();
        assert_eq!(store.zoom(), 1.5);
        assert!(!store.reload_pending);
        assert!(store.take_reloaded());
    }

    #[test]
    fn an_unrecoverable_store_cannot_flush_defaults_over_the_original() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, b"keep damaged primary").unwrap();
        std::fs::write(path.with_extension("json.bak"), b"keep damaged backup").unwrap();
        let mut store = Store::open_at(path.clone());
        assert!(store.warning.take().is_some());
        assert!(store.save_workspace_details(serde_json::json!([])).is_err());
        store.set("theme", "light");
        store.flush().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"keep damaged primary");
        assert_eq!(std::fs::read(path.with_extension("json.bak")).unwrap(), b"keep damaged backup");
    }

    #[test]
    fn unknown_keys_survive_a_change() {
        let mut store = Store::in_memory();
        store.doc = serde_json::json!({ "settings": { "zoom": 1.2, "externalEditor": "code" }, "drafts": { "/r": { "summary": "wip" } }, "profiles": [] });
        store.set("zoom", 1.5);
        store.set_tabs(vec!["/r".into()], 0);
        assert_eq!(store.doc["settings"]["externalEditor"], "code");
        assert_eq!(store.doc["drafts"]["/r"]["summary"], "wip");
        assert_eq!(store.zoom(), 1.5);
        assert_eq!(store.tabs(), (vec!["/r".to_owned()], 0));
    }

    #[test]
    fn a_change_does_not_push_a_waiting_write_back() {
        let mut store = Store::in_memory();
        store.set("zoom", 1.1);
        let due = store.due.expect("a change is waiting");
        let soon = due - Duration::from_millis(50);
        store.due = Some(soon);
        store.set("rightWidth", 400.0);
        assert_eq!(store.due, Some(soon), "a waiting write keeps its deadline");
    }

    #[test]
    fn a_failed_write_is_not_retried_before_its_cooldown() {
        let ctx = egui::Context::default();
        let mut store = Store::in_memory();
        store.set("zoom", 1.1);
        store.due = Some(Instant::now() - Duration::from_millis(1));
        store.retry = Some(Instant::now() + RETRY_AFTER);
        store.save_when_due(&ctx).unwrap();
        assert!(store.due.is_some(), "the write was tried during the cooldown");
        store.retry = Some(Instant::now() - Duration::from_millis(1));
        store.save_when_due(&ctx).unwrap();
        assert!(store.due.is_none(), "the write was not tried after the cooldown");
    }

    #[test]
    fn missing_or_wrong_values_fall_back_to_the_defaults() {
        let mut store = Store::in_memory();
        assert_eq!(store.theme(), "system");
        assert_eq!(store.zoom(), 1.0);
        assert!(store.flag("showLeft", true));
        store.doc = serde_json::json!({ "settings": { "zoom": "large", "showLeft": 3 } });
        assert_eq!(store.zoom(), 1.0);
        assert!(store.flag("showLeft", true));
    }

    #[test]
    fn setting_the_same_value_is_not_a_change() {
        let mut store = Store::in_memory();
        store.set("theme", "dark");
        store.due = None;
        store.set("theme", "dark");
        assert!(store.due.is_none());
    }

    #[test]
    fn a_failed_write_stays_pending_and_waits_before_retrying() {
        let dir = std::env::temp_dir().join(format!("gitcraft-settings-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // A folder where the file should be: the write fails.
        let path = dir.join("settings.json");
        std::fs::create_dir(&path).unwrap();
        let mut store = Store::in_memory();
        store.path = Some(path.clone());
        store.set("theme", "dark");
        assert!(store.flush().is_err());
        assert!(store.due.is_some(), "the change stays pending");
        let retry = store.retry.expect("waiting for the cooldown");
        assert!(retry >= Instant::now() + RETRY_AFTER - Duration::from_secs(1));
        std::fs::remove_dir(&path).unwrap();
        assert!(store.flush().is_ok());
        assert!(store.due.is_none());
        assert!(store.retry.is_none());
        assert!(std::fs::read_to_string(&path).unwrap().contains("dark"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_windows_keep_and_see_each_others_changes() {
        let dir = std::env::temp_dir().join(format!("gitcraft-two-windows-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let window = || {
            let mut store = Store::in_memory();
            store.path = Some(path.clone());
            store
        };
        let (mut main, mut repo) = (window(), window());
        repo.shares_tabs = false;
        main.set("zoom", 1.5);
        main.set_tabs(vec!["/a".into()], 0);
        main.set_tab_width("/a", 120.0);
        repo.set("theme", "light");
        repo.set_tabs(vec!["/b".into()], 0);
        repo.set_tab_width("/b", 140.0);
        main.flush().unwrap();
        repo.flush().unwrap();
        // The repository window wrote last and kept the main window's zoom, tabs and tab width.
        let disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(disk["settings"]["zoom"], 1.5);
        assert_eq!(disk["settings"]["theme"], "light");
        assert_eq!(disk["tabs"], serde_json::json!(["/a"]));
        assert_eq!(disk["settings"]["tabWidths"], serde_json::json!({"/a": 120.0, "/b": 140.0}));
        main.clear_tab_width("/a");
        repo.set_tab_width("/b", 150.0);
        main.flush().unwrap();
        repo.flush().unwrap();
        let disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(disk["settings"]["tabWidths"], serde_json::json!({"/b": 150.0}));
        assert_eq!(repo.zoom(), 1.5);
        // The main window reads the theme in when it next looks.
        main.checked = None;
        main.seen = None;
        main.reload_if_changed();
        assert_eq!(main.theme(), "light");
        assert!(main.take_reloaded());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
