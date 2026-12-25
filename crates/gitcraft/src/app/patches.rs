//! Patch files: save commits or uncommitted changes as a .patch, and apply one.

use super::{App, Msg};
use super::dialogs::{Body, Dialog, Field, FieldKind, Pick};
use super::widgets::Kind;
use gitcraft_core::actions::Action;
use gitcraft_core::extras::{PatchPreview, preview_patch_file};
use std::path::Path;
use crate::app::theme::text;
use crate::app::widgets::Tip as _;

/// A file name for a patch from a commit summary.
pub fn patch_name(summary: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in summary.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            dash = false;
        } else if !dash {
            out.push('-');
            dash = true;
        }
    }
    let trimmed: String = out.trim_matches('-').chars().take(52).collect();
    // Windows can't create files named after its devices, even with an extension (`aux.patch`).
    let reserved = matches!(trimmed.as_str(), "con" | "prn" | "aux" | "nul")
        || (trimmed.len() == 4 && (trimmed.starts_with("com") || trimmed.starts_with("lpt")) && trimmed.ends_with(|c: char| ('1'..='9').contains(&c)));
    if trimmed.is_empty() {
        "changes.patch".to_owned()
    } else if reserved {
        format!("patch-{trimmed}.patch")
    } else {
        format!("{trimmed}.patch")
    }
}

/// Write `bytes` to `file`, replacing an existing file only once the new one is completely written.
fn write_replacing(file: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let file = if file.parent().is_some_and(|d| d.as_os_str().is_empty()) { std::path::Path::new(".").join(file) } else { file.to_path_buf() };
    gitcraft_core::files::write_replacing(&file, bytes).map_err(|e| tr!("dialogs-could-not-save-the-patch", error = e))
}

impl App {
    /// Ask where to save the commits `shas` (none: the uncommitted changes) as a patch.
    pub(crate) fn save_patch(&mut self, tab: u64, shas: Vec<String>, name: &str) {
        let dialog = craft_dialogs::FileDialog::save().title(tr!("dialogs-save-patch")).file_name(name).filter(tr!("dialogs-patch"), &["patch", "diff"]);
        self.pickers.ask(dialog, Pick::SavePatch(tab, shas));
    }

    pub(crate) fn save_patch_to(&mut self, tab: u64, shas: Vec<String>, file: String) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        self.spawn(move || {
            let result = gitcraft_core::extras::make_patch(std::path::Path::new(&path), &shas).and_then(|bytes| write_replacing(std::path::Path::new(&file), &bytes));
            match result {
                Ok(()) => super::Msg::Toast(true, tr!("dialogs-patch-saved-to", file = file)),
                Err(e) => super::Msg::Toast(false, e),
            }
        });
    }

    pub(crate) fn save_file_patch(&mut self, tab: u64, file: String, staged: bool, untracked: bool) {
        let name = patch_name(file.rsplit('/').next().unwrap_or(&file));
        let dialog = craft_dialogs::FileDialog::save().title(tr!("dialogs-save-file-patch")).file_name(name).filter(tr!("dialogs-patch"), &["patch", "diff"]);
        self.pickers.ask(dialog, Pick::SaveFilePatch(tab, file, staged, untracked));
    }

    pub(crate) fn save_file_patch_to(&mut self, tab: u64, file: String, staged: bool, untracked: bool, destination: String) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        self.spawn(move || {
            let result = gitcraft_core::extras::make_file_patch(std::path::Path::new(&path), &file, staged, untracked)
                .and_then(|bytes| write_replacing(std::path::Path::new(&destination), &bytes));
            match result {
                Ok(()) => super::Msg::Toast(true, tr!("dialogs-patch-saved-to", file = destination)),
                Err(e) => super::Msg::Toast(false, e),
            }
        });
    }

    pub(crate) fn apply_patch(&mut self, tab: u64) {
        let dialog = craft_dialogs::FileDialog::open().title(tr!("dialogs-choose-a-patch-to-preview")).filter(tr!("dialogs-patch"), &["patch", "diff"]);
        self.pickers.ask(dialog, Pick::ApplyPatch(tab));
    }

    pub(crate) fn share_private_patch(&mut self, tab: u64, shas: Vec<String>, name: &str) {
        let Some(source) = self.repo(tab).map(|repo| repo.path.clone()) else { return; };
        let fields = vec![
            Field::new("repository", tr!("dialogs-private-github-repository"), FieldKind::Text).placeholder("owner/repository"),
            Field::new("branch", tr!("dialogs-destination-branch"), FieldKind::Text),
            Field::new("file", tr!("dialogs-patch-filename"), FieldKind::Text),
        ];
        let form = Body::Form {
            intro: tr!("dialogs-choose-a-private-repository-that-you").into(),
            fields, grid: false,
        };
        self.dialog = Some(Dialog::new(tr!("dialogs-share-a-private-patch"), form).width(530.0)
            .text_value("file", name)
            .choice(tr!("dialogs-review-patch"), Kind::Primary, move |app, values| {
                let repository = values.text("repository").trim().to_owned();
                let branch = values.text("branch").trim().to_owned();
                let file = values.text("file").trim().to_owned();
                let dialog = Dialog::new(tr!("dialogs-share-a-private-patch"), Body::Text(tr!("dialogs-checking-the-destination-and-preparing-the").into()));
                let token = dialog.token;
                app.dialog = Some(dialog);
                app.spawn(move || {
                    let prepare = || -> Result<_, String> {
                        let dir = std::path::Path::new(&source);
                        let patch = gitcraft_core::extras::make_patch(dir, &shas)?;
                        let files = gitcraft_core::extras::patch_paths(dir, &patch)?;
                        let destination = gitcraft_core::hosting_api::review_private_github_patch(&repository, &branch, &file)?;
                        Ok((patch, files, destination))
                    };
                    let review = prepare();
                    Msg::Apply(Box::new(move |app| {
                        if app.dialog.as_ref().is_none_or(|dialog| dialog.token != token) { return; }
                        app.dialog = None;
                        if app.repo(tab).is_none_or(|repo| repo.path != source) { return; }
                        match review {
                            Ok((patch, files, destination)) => app.confirm_private_patch(patch, files, destination),
                            Err(error) => app.toast(false, error),
                        }
                    }))
                });
            }));
    }

    fn confirm_private_patch(&mut self, bytes: Vec<u8>, files: Vec<String>, destination: gitcraft_core::hosting_api::PrivatePatchDestination) {
        let mut summary = tr!("dialogs-private-patch-summary", account = destination.account, repository = destination.repository, branch = destination.branch, commit = &destination.head[..10], file = destination.file, paths = files.len(), bytes = bytes.len());
        summary.push('\n');
        for file in files {
            summary.push_str(&format!("  {}\n", file.escape_debug()));
        }
        let mut end = bytes.len().min(12_000);
        let truncated = end < bytes.len();
        if truncated && let Err(error) = std::str::from_utf8(&bytes[..end]) && error.error_len().is_none() {
            end = error.valid_up_to();
        }
        let excerpt = String::from_utf8_lossy(&bytes[..end]);
        summary.push_str(tr!("dialogs-patch-preview"));
        summary.push_str(&excerpt);
        if matches!(excerpt, std::borrow::Cow::Owned(_)) {
            summary.push_str(tr!("dialogs-invalid-utf-8-bytes-are-shown"));
        }
        if truncated { summary.push_str(tr!("dialogs-preview-ends-here-local-patch-export")); }
        self.dialog = Some(Dialog::new(tr!("dialogs-review-private-patch-upload"), Body::Mono(summary)).width(740.0).resizable_height(620.0)
            .choice(tr!("dialogs-upload-patch"), Kind::Primary, move |app, _| {
                let dialog = Dialog::new(tr!("dialogs-share-a-private-patch"), Body::Text(tr!("dialogs-uploading-the-reviewed-patch").into())).cancel_label(tr!("dialogs-close"));
                let token = dialog.token;
                app.dialog = Some(dialog);
                app.spawn(move || {
                    let uploaded = gitcraft_core::hosting_api::upload_private_github_patch(&destination, &bytes);
                    Msg::Apply(Box::new(move |app| {
                        let owns_dialog = app.dialog.as_ref().is_some_and(|dialog| dialog.token == token);
                        if owns_dialog { app.dialog = None; }
                        match uploaded {
                            Ok(link) if !owns_dialog => app.toast(true, tr!("dialogs-patch-uploaded-to", link = link)),
                            Ok(link) => {
                                let copy = link.clone();
                                app.dialog = Some(Dialog::new(tr!("dialogs-patch-uploaded"), Body::Text(link.clone())).cancel_label(tr!("dialogs-close"))
                                    .choice(tr!("dialogs-copy-link"), Kind::Default, move |app, _| app.copy(&copy))
                                    .choice(tr!("dialogs-open-on-github"), Kind::Primary, move |app, _| app.open_url(&link)));
                            }
                            Err(error) => app.toast(false, error),
                        }
                    }))
                });
            }));
    }

    pub(crate) fn apply_patch_file(&mut self, tab: u64, file: String) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let dialog = Dialog::new(tr!("dialogs-preview-patch"), Body::Text(tr!("dialogs-reading-the-patch-and-checking-its").into()));
        let token = dialog.token;
        self.show_dialog(dialog);
        self.spawn(move || Msg::PatchPreview { tab, token, result: preview_patch_file(Path::new(&path), Path::new(&file)), file });
    }

    pub(super) fn show_patch_preview(&mut self, tab: u64, token: u64, file: String, result: Result<PatchPreview, String>) {
        if self.dialog.as_ref().is_none_or(|dialog| dialog.token != token) || self.repo(tab).is_none() {
            return;
        }
        let preview = match result {
            Ok(preview) => preview,
            Err(error) => {
                self.show_dialog(Dialog::new(tr!("dialogs-could-not-preview-patch"), Body::Info(error)).cancel_label(tr!("dialogs-close")));
                return;
            }
        };
        let digest = preview.digest;
        let shown_name = Path::new(&file).file_name().and_then(|name| name.to_str()).unwrap_or(&file).to_owned();
        let full_path = file.clone();
        let label = if preview.mailbox { tr!("dialogs-import-commits") } else { tr!("dialogs-apply-patch") };
        let body = Body::Custom(Box::new(move |_, ui| {
            let c = super::theme::p();
            ui.add(egui::Label::new(egui::RichText::new(&shown_name).font(crate::app::fonts::semibold(text::BODY))).truncate()).tip(&full_path);
            if preview.mailbox {
                ui.label(tr!("dialogs-mailbox-patch-git-checks-each-commit"));
                ui.label(tr!("dialogs-mailbox-empty-commits"));
                if !preview.omitted_messages.is_empty() {
                    ui.colored_label(super::theme::WARN, tr!("dialogs-mailbox-message-omitted"));
                    for message in &preview.omitted_messages {
                        ui.add(egui::Label::new(egui::RichText::new(message).monospace()).wrap().selectable(true));
                    }
                }
            } else if let Some(error) = &preview.direct_error {
                ui.colored_label(super::theme::WARN, tr!("dialogs-some-changes-do-not-apply-directly"));
                ui.label(tr!("dialogs-git-can-try-a-three-way"));
                ui.add(egui::Label::new(egui::RichText::new(error).size(text::SMALL).color(c.fg2)).wrap().selectable(true));
            } else {
                ui.colored_label(super::theme::GOOD, tr!("dialogs-the-direct-apply-check-passed"));
                ui.label(tr!("dialogs-git-checks-again-when-you-apply"));
            }
            ui.add_space(crate::app::theme::space::LG);
            ui.label(egui::RichText::new(tr!("dialogs-affected-files")).font(crate::app::fonts::semibold(text::BODY)));
            ui.add(egui::Label::new(egui::RichText::new(preview.summary.trim_end()).monospace().size(text::CODE)).wrap().selectable(true));
            ui.add_space(crate::app::theme::space::LG);
            ui.label(egui::RichText::new(if preview.excerpt_truncated { tr!("dialogs-patch-excerpt-first-24-kib") } else { tr!("dialogs-patch-contents") }).font(crate::app::fonts::semibold(text::BODY)));
            ui.add(egui::Label::new(egui::RichText::new(&preview.excerpt).monospace().size(text::CODE)).wrap().selectable(true));
            false
        }));
        self.show_dialog(Dialog::new(tr!("dialogs-preview-patch"), body).width(780.0)
            .choice(tr!("dialogs-recheck"), Kind::Default, {
                let file = file.clone();
                move |app, _| app.apply_patch_file(tab, file)
            })
            .choice(label, Kind::Primary, move |app, _| app.act(tab, Action::ApplyPatchFile { file, reviewed_digest: Some(digest) })));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn patch_names_come_from_the_summary() {
        assert_eq!(super::patch_name("Fix: the login bug!"), "fix-the-login-bug.patch");
        assert_eq!(super::patch_name("!!!"), "changes.patch");
    }

    #[test]
    fn a_patch_replaces_the_old_file_only_when_written() {
        let dir = std::env::temp_dir().join(format!("gitcraft-patch-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.patch");
        std::fs::write(&file, "old").unwrap();
        super::write_replacing(&file, b"new").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "new");
        // A folder that doesn't exist: the write fails and leaves nothing behind.
        assert!(super::write_replacing(&dir.join("missing/b.patch"), b"x").is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
