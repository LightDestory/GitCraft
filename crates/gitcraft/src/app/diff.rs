//! A file's changes, opened over the graph: the Hunk view with staging per hunk and per line,
//! the Inline and Split comparisons of the whole file, the File view and the editor that saves
//! the working-folder copy, and before / after pictures.

use super::widgets::Tip;
use super::App;
use super::ctxmenu::Later;
use super::highlight::{self, Runs};
use super::icons::{self, Icon};
use super::repo::{DiffTarget, Loaded, RepoTab};
use super::textdiff::{self, Comparison, Hunk, Matching, RowKind};
use super::theme::{ACCENT, BAD, GOOD, p};
use super::widgets::{self, Kind, REMOVED};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use gitcraft_core::actions::Action;
use gitcraft_core::files::{FileVersions, PatchOp};
use gitcraft_core::git::{DiffAlgorithm, DiffLine, DiffLineKind, DiffOptions, DiffSource, WORKDIR, Whitespace};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};
use crate::app::theme::text;

mod clipboard;
mod collapse;
mod conflict_output;
mod cursor_history;
mod display_aids;
mod editing;
mod editor_view;
pub(super) mod find;
mod folding;
mod disk_watch;
mod links;
mod git_gutter;
mod hunk_context;
mod formatter;
mod go_to;
mod minimap;
mod outline;
mod inline_blame;
mod semantic;
mod preview_selection;
mod recovery;
mod split_view;
mod sticky;
mod stage_parts;
#[cfg(test)]
mod scale;
pub(super) mod unicode_highlight;

pub use editor_view::EditorPrefs;
use editor_view::{FileEditor, edit_comparison, editor_line_height, file_editor, split_ratio};
use preview_selection::PreviewSelection;
use stage_parts::PartMenu;

const LINE: f32 = 19.0;
const HUNK_HEAD: f32 = 28.0;
const GUTTER: f32 = 44.0;

/// A diff read for a tab.
#[derive(Default)]
#[allow(clippy::type_complexity)]
pub struct DiffCache {
    /// Which read filled this entry: a read for an entry dropped since doesn't fill a new one.
    pub generation: u64,
    /// The editor and its revision the comparison was made of (`None`: the file as read).
    pub compared_edits: Option<(u64, u64)>,
    pub versions: Option<Loaded<FileVersions>>,
    pub lines: Option<Loaded<Vec<DiffLine>>>,
    /// The options `lines` were made with, and those of a read of them in flight.
    pub lines_options: DiffOptions,
    pub lines_reading: Option<DiffOptions>,
    hunk_endings: Option<[textdiff::LineBreaks; 2]>,
    pub comparison: Option<(Matching, Comparison)>,
    pub hl: Option<(bool, Vec<Runs>, Vec<Runs>)>,
    pub(super) unicode: Option<ComparisonUnicode>,
    pub hunk_hl: Option<(bool, HashMap<(usize, usize), Runs>)>,
    /// The single comparison in flight for this entry (line matching, editor revision, dark).
    /// If typing makes it stale, the next request uses the latest text.
    pub comparing: Option<(Matching, Option<(u64, u64)>, bool)>,
    /// The hunk highlighting being worked out (dark).
    pub highlighting: Option<bool>,
    images: Option<[Option<ImageSide>; 2]>,
    /// The file's EditorConfig, read with its versions.
    pub editorconfig: gitcraft_core::editorconfig::EditorConfig,
}

impl DiffCache {
    /// Colors can be stale independently of the comparison and Unicode reports.
    pub(super) fn current_comparison(&self, matching: Matching, edits: Option<(u64, u64)>) -> Option<&Comparison> {
        let (matched, cmp) = self.comparison.as_ref()?;
        (*matched == matching && self.compared_edits == edits).then_some(cmp)
    }

    fn decoded_comparison(&self) -> bool {
        matches!(&self.versions, Some(Loaded::Ready(v)) if v.decoded_comparison)
    }

    fn limited_hunk(&self) -> bool {
        matches!(&self.lines, Some(Loaded::Ready(lines))
            if lines.first().is_some_and(|line| line.kind == DiffLineKind::Limit))
    }
}

#[test]
fn theme_refresh_preserves_the_current_comparison() {
    let matching = Matching::default();
    let cache = DiffCache {
        comparison: Some((matching, textdiff::compare("old", "new", false))),
        comparing: Some((matching, None, true)),
        ..Default::default()
    };
    assert!(cache.hl.is_none());
    assert!(cache.current_comparison(matching, None).is_some());
    assert!(cache.current_comparison(matching, Some((1, 2))).is_none());
}

/// What the open diff shows: the view, the edit in progress, picked lines.
#[derive(Default)]
pub struct DiffUi {
    pub(super) recovery: recovery::Recovery,
    pub(super) inline_blame: inline_blame::InlineBlame,
    pub(super) format_preview: Option<u64>,
    pub(super) formatting_editor: Option<u64>,
    pub(super) git_gutter: git_gutter::GitGutter,
    pub key: String,
    /// The file this view is of, which a save writes to.
    pub target: Option<DiffTarget>,
    pub file_view: bool,
    pub(super) outline: outline::Outline,
    /// File View of a Markdown file shows it rendered (Preview) instead of its text (Code).
    pub md_preview: bool,
    pub editing: bool,
    pub draft: Option<String>,
    /// A sticky line clicked in the file editor, which the next frame goes to.
    pub(super) sticky_jump: Option<usize>,
    /// A web address Ctrl+clicked in the file editor, opened after the frame.
    pub(super) follow_link: Option<String>,
    pub token: Option<String>,
    pub(super) disk_watch: disk_watch::Watch,
    /// Picked lines: hunk, line indexes, the line a Shift+click range starts from.
    pub picked: Option<(usize, Vec<usize>, usize)>,
    /// A line in the unchanged side of a patch, used after rebuilding the hunk list.
    pub(super) patch_position: Option<usize>,
    /// Unchanged lines shown around the hunks of the Hunk view.
    pub(super) hunk_context: hunk_context::HunkContext,
    pub jump: Option<f32>,
    pub allow_large: bool,
    pub saving: bool,
    pub find: find::FileFind,
    pub(super) find_original: bool,
    pub(super) search_changed: Option<bool>,
    pub(super) json_check: Option<(FileRevision, Option<String>)>,
    pub(super) cursors: editing::Cursors,
    pub(super) folds: folding::Folds,
    pub(super) editor_positions: Option<Arc<folding::Positions>>,
    pub(super) editor_cache: editor_view::EditorCache,
    pub(super) comparison_change: Option<usize>,
    /// The Split view's panes scroll on their own, while this file is open.
    pub(super) split_unsynced: bool,
    pub(super) go_to: go_to::GoToLine,
    /// Next (`true`) or Previous change, asked for from the keyboard for the next frame.
    pub(super) change_request: Option<bool>,
    /// Counts edits in the editor, so a save or a comparison knows which text it was of.
    pub edits: u64,
    /// This view of the file (a run-wide id): a save or comparison from a view closed since
    /// changes nothing here.
    pub editor: u64,
}

pub(super) type ComparisonUnicode = [Arc<unicode_highlight::Report>; 2];
type FileRevision = (u64, Option<u64>);
type FileHighlightKey = (FileRevision, bool, bool, u64);
type FileRowsKey = (FileRevision, usize, u32, u64);
const VIRTUAL_PREVIEW_THRESHOLD: usize = 512 * 1024;

// At most one background parse per cache. Results for an earlier revision are never displayed.
struct ParseCache<K, T> {
    ready: Option<(K, Arc<T>)>,
    pending: Option<(K, mpsc::Receiver<T>)>,
}

impl<K, T> Default for ParseCache<K, T> {
    fn default() -> Self {
        Self {
            ready: None,
            pending: None,
        }
    }
}

impl<K: Copy + Eq, T: Send + 'static> ParseCache<K, T> {
    fn get(
        &mut self,
        ctx: &egui::Context,
        key: K,
        file: &str,
        text: &str,
        parse: impl FnOnce(&str, &str) -> T + Send + 'static,
    ) -> Option<Arc<T>> {
        if let Some((requested, pending)) = &self.pending {
            match pending.try_recv() {
                Ok(result) => {
                    if *requested == key {
                        self.ready = Some((key, Arc::new(result)));
                    }
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some((_, value)) = self.ready.as_ref().filter(|(cached, _)| *cached == key) {
            return Some(value.clone());
        }
        self.ready = None;
        if text.len() <= VIRTUAL_PREVIEW_THRESHOLD {
            let value = Arc::new(parse(file, text));
            self.ready = Some((key, value.clone()));
            return Some(value);
        }
        if self.pending.is_none() {
            let (send, receive) = mpsc::channel();
            let (file, text, ctx) = (file.to_owned(), text.to_owned(), ctx.clone());
            self.pending = Some((key, receive));
            std::thread::spawn(move || {
                if send.send(parse(&file, &text)).is_ok() {
                    ctx.request_repaint();
                }
            });
        }
        None
    }
}

fn syntax_runs(
    cache: &mut ParseCache<FileHighlightKey, Vec<Runs>>,
    ctx: &egui::Context,
    key: FileHighlightKey,
    file: &str,
    text: &str,
) -> Option<Arc<Vec<Runs>>> {
    let (_, dark, enabled, _) = key;
    if !enabled {
        cache.ready = None;
        return None;
    }
    cache.get(ctx, key, file, text, move |file, text| highlight::whole(file, text, dark))
}

fn is_mode_change(line: &DiffLine) -> bool {
    line.kind == DiffLineKind::Meta && gitcraft_l10n::mentions!(&line.text, "core-system-file-mode-changed", old, new)
}

fn editor_id(editor: u64) -> egui::Id {
    egui::Id::NULL.with(("file_editor", editor))
}

pub fn source_label(src: &DiffSource) -> String {
    let short = |s: &str| s.chars().take(6).collect::<String>();
    match src {
        DiffSource::Unstaged => tr!("diff-unstaged").into(),
        DiffSource::Staged => tr!("diff-staged").into(),
        DiffSource::Commit(sha) => short(sha),
        DiffSource::Range(a, b) => format!("{} → {}", short(a), if b == WORKDIR { tr!("diff-working-folder").into() } else { short(b) }),
    }
}

pub(super) fn rename_paths(ui: &mut Ui, previous: &str, current: &str, later: &mut Vec<Later>) {
    let c = p();
    egui::Frame::new().fill(c.panel).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 2.0;
        for (label, path, copy_tip) in [
            (tr!("diff-previous-path"), previous, tr!("diff-copy-previous-path")),
            (tr!("diff-current-path"), current, tr!("diff-copy-current-path")),
        ] {
            ui.horizontal(|ui| {
                ui.add_sized([85.0, 20.0], egui::Label::new(egui::RichText::new(label).size(text::CAPTION).color(c.fg3)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::icon_button(ui, Icon::Copy, 13.0, copy_tip).clicked() {
                        let path = path.to_owned();
                        later.push(Box::new(move |app| app.copy(&path)));
                    }
                    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width().max(0.0), 20.0), Sense::hover());
                    let path_text = widgets::fit_path(ui, path, FontId::monospace(text::CODE), c.fg, rect.width());
                    ui.painter().galley(pos2(rect.left(), rect.center().y - path_text.size().y / 2.0), path_text, c.fg);
                    response.tip(path);
                });
            });
        }
    });
}

pub fn diff_key(t: &DiffTarget, allow_large: bool) -> String {
    format!("{:?}|{}|{}|{:?}|{}", t.source, t.file, t.untracked, t.parent, allow_large)
}

fn data_url_bytes(url: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let (_, data) = url.split_once(";base64,")?;
    base64::engine::general_purpose::STANDARD.decode(data).ok()
}

/// A size in bytes, KiB, MiB or GiB with one decimal.
pub(crate) fn format_file_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    let size = |unit: u64| format!("{:.1}", bytes as f64 / unit as f64);
    if bytes >= KIB * KIB * KIB {
        tr!("diff-size-gib", size = size(KIB * KIB * KIB))
    } else if bytes >= KIB * KIB {
        tr!("diff-size-mib", size = size(KIB * KIB))
    } else if bytes >= KIB {
        tr!("diff-size-kib", size = size(KIB))
    } else {
        tr!("diff-size-bytes", count = bytes)
    }
}

fn lfs_file_details(ui: &mut Ui, tab: u64, target: &DiffTarget, file: &FileVersions, lfs: &gitcraft_core::files::LfsFilePreview, busy: bool, later: &mut Vec<Later>) {
    let c = p();
    let (status, ink) = match lfs.cached {
        Some(true) => (tr!("diff-cached-locally"), GOOD),
        Some(false) => (tr!("diff-download-required"), super::theme::WARN),
        None => (tr!("diff-git-lfs-status-unavailable"), super::theme::WARN),
    };
    ui.add_space(crate::app::theme::space::SM);
    egui::Frame::new().fill(c.panel).corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(egui::Margin::same(11))
        .outer_margin(egui::Margin::symmetric(8, 0)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(tr!("diff-git-lfs-object")).font(crate::app::fonts::semibold(text::BODY)));
                ui.label(egui::RichText::new(format_file_size(lfs.object_size)).size(text::SMALL).color(c.fg2));
                ui.label(egui::RichText::new(status).size(text::SMALL).color(ink));
            });
            let oid = &lfs.oid[..12];
            let object = lfs.previous_oid.as_ref().map_or_else(|| tr!("diff-object", oid = oid), |old| tr!("diff-object-2", old = &old[..12], oid = oid));
            ui.add(egui::Label::new(egui::RichText::new(object).monospace().size(text::CODE_SM).color(c.fg2)).truncate()).tip(&lfs.oid);
            let message = match (lfs.cached, lfs.matching_worktree_pointer, lfs.restore_eligible) {
                (None, _, _) => tr!("diff-install-or-enable-git-lfs-to"),
                (Some(false), true, _) => tr!("diff-the-working-file-contains-a-pointer"),
                (Some(true), true, false) => tr!("diff-gitcraft-could-not-verify-this-pointer"),
                (Some(true), true, true) => tr!("diff-restore-the-working-file-to-replace"),
                (Some(false), false, _) => tr!("diff-download-this-revisions-object-to-the"),
                (Some(true), false, _) => tr!("diff-the-object-is-available-in-the"),
            };
            ui.add(egui::Label::new(egui::RichText::new(message).size(text::SMALL).color(c.fg2)).wrap());
            if lfs.cached == Some(false) && widgets::button(ui, Kind::Primary, Some(Icon::Download), tr!("diff-download-object"), crate::app::theme::size::CONTROL_SM, !busy).clicked() {
                let action = Action::LfsFetchObject { file: lfs.source_path.clone(), revision: lfs.source_revision.clone(), oid: lfs.oid.clone() };
                later.push(Box::new(move |app| app.act(tab, action)));
            }
            if lfs.restore_eligible
                && widgets::button(ui, Kind::Primary, None, tr!("diff-restore-working-file"), crate::app::theme::size::CONTROL_SM, !busy).clicked()
            {
                let action = Action::LfsCheckoutObject { file: target.file.clone(), oid: lfs.oid.clone() };
                later.push(Box::new(move |app| app.act(tab, action)));
            }
            if file.worktree_copy && !lfs.matching_worktree_pointer
                && widgets::link(ui, tr!("diff-reveal-working-file"), crate::app::theme::text::SMALL).clicked()
            {
                let path = target.file.clone();
                later.push(Box::new(move |app| app.reveal_file(tab, &path)));
            }
        });
}

fn binary_file_details(ui: &mut Ui, tab: u64, target: &DiffTarget, file: &FileVersions, allow_large: &mut bool, later: &mut Vec<Later>) {
    let c = p();
    ui.add_space(crate::app::theme::space::SM);
    egui::Frame::new().fill(c.panel).corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(egui::Margin::same(11))
        .outer_margin(egui::Margin::symmetric(8, 0)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let title = if file.too_large {
                tr!("diff-file-exceeds-the-preview-limit", limit = format_file_size(file.preview_limit as u64))
            } else {
                tr!("diff-binary-file").into()
            };
            ui.add(egui::Label::new(egui::RichText::new(title).font(crate::app::fonts::semibold(text::BODY))).wrap());
            ui.horizontal_wrapped(|ui| {
                for (label, size) in [(tr!("diff-before"), file.old_size), (tr!("diff-after"), file.new_size)] {
                    if let Some(size) = size {
                        ui.label(egui::RichText::new(format!("{label}  {}", format_file_size(size))).size(text::SMALL).color(c.fg2))
                            .tip(tr!("diff-size-bytes", count = size));
                        ui.add_space(crate::app::theme::space::SM);
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                if file.too_large && !*allow_large && widgets::button(ui, widgets::Kind::Default, None, tr!("diff-load-preview-up-to-20-mib"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                    *allow_large = true;
                }
                if file.worktree_copy && !file.lfs.as_ref().is_some_and(|info| info.matching_worktree_pointer)
                    && widgets::link(ui, tr!("diff-reveal-working-file"), crate::app::theme::text::SMALL).clicked()
                {
                    let path = target.file.clone();
                    later.push(Box::new(move |app| app.reveal_file(tab, &path)));
                }
            });
        });
}

impl App {
    pub(super) fn editor_focused(&self, ctx: &egui::Context) -> bool {
        self.repo(self.active).is_some_and(|r| {
            if let Some(file) = &r.ui.conflict {
                return *file == r.conflict_ui.file && r.conflict_ui.manual.as_ref().is_some_and(|m| m.has_editor_focus(ctx));
            }
            r.ui.diff.is_some() && (r.diff_ui.file_view || r.diff_ui.editing) && r.diff_ui.has_editor_focus(ctx)
        })
    }

    pub(super) fn file_editor_shortcut(&self, ctx: &egui::Context, key: egui::Key, mods: egui::Modifiers) -> bool {
        editing::shortcut(key, mods) && self.editor_focused(ctx)
    }

    /// Show Go to Line for the open text file. A diff switches to the file view, where lines
    /// are the file's own; the editor of an edit in progress stays.
    pub(crate) fn open_go_to_line(&mut self, tab: u64) {
        let Some(r) = self.repo_mut(tab) else { return };
        if let Some(file) = &r.ui.conflict {
            if *file == r.conflict_ui.file && let Some(manual) = &mut r.conflict_ui.manual {
                manual.go_to.show();
                return;
            }
            return self.toast(false, tr!("diff-open-a-text-file-to-go-to"));
        }
        let Some(r) = self.repo(tab) else { return };
        let text_file = r.ui.diff.as_ref().is_some_and(|target| {
            r.diff_ui.key == diff_key(target, false)
                && self.diffs.get(&(tab, diff_key(target, r.diff_ui.allow_large)))
                    .and_then(|entry| entry.versions.as_ref())
                    .is_some_and(|versions| matches!(versions, Loaded::Ready(v) if !v.binary && !v.too_large))
        });
        if !text_file {
            return self.toast(false, tr!("diff-open-a-text-file-to-go-to"));
        }
        let Some(r) = self.repo_mut(tab) else { return };
        if !r.diff_ui.file_view {
            r.diff_ui.find.source_changed();
            r.diff_ui.file_view = true;
        }
        r.diff_ui.md_preview = false;
        r.diff_ui.go_to.show();
    }

    /// Move to the next or previous change in the open diff, as its buttons do.
    pub(crate) fn request_change(&mut self, tab: u64, next: bool) {
        if let Some(r) = self.repo_mut(tab)
            && r.ui.diff.is_some()
            && !r.diff_ui.file_view
        {
            r.diff_ui.change_request = Some(next);
        }
    }

    pub(crate) fn open_file_find(&mut self, replace: bool) -> bool {
        let tab = self.active;
        if let Some(r) = self.repo_mut(tab) && let Some(file) = &r.ui.conflict {
            let cu = &mut r.conflict_ui;
            if *file != cu.file { return false; }
            if let Some(manual) = &mut cu.manual {
                if replace { manual.find.show_replace(); } else { manual.find.show(); }
                return true;
            }
            if !replace && cu.output_visible {
                cu.find.show();
                return true;
            }
            return false;
        }
        let mode = self.settings.string("diffMode", "hunk");
        let Some(r) = self.repo(tab) else { return false };
        let Some(target) = &r.ui.diff else { return false };
        if r.diff_ui.key != diff_key(target, false) || (replace && !r.diff_ui.editing) {
            return false;
        }
        let key = diff_key(target, r.diff_ui.allow_large);
        let text_file = self.diffs.get(&(tab, key))
            .filter(|entry| r.diff_ui.file_view || mode != "hunk" || entry.limited_hunk() || entry.decoded_comparison())
            .and_then(|entry| entry.versions.as_ref())
            .is_some_and(|versions| matches!(versions, Loaded::Ready(v) if !v.binary && !v.too_large));
        if text_file && let Some(r) = self.repo_mut(tab) {
            if replace {
                r.diff_ui.find.show_replace();
            } else {
                r.diff_ui.find.show();
            }
        }
        text_file
    }

    /// Read the file's versions and diff once per target.
    pub(crate) fn want_diff(&mut self, tab: u64, target: DiffTarget, allow_large: bool) {
        let key = diff_key(&target, allow_large);
        if self.diffs.contains_key(&(tab, key.clone())) {
            return;
        }
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let options = self.diff_options();
        self.diff_reads += 1;
        let generation = self.diff_reads;
        self.diffs.insert((tab, key.clone()), DiffCache { generation, versions: Some(Loaded::Loading), ..Default::default() });
        self.spawn(move || {
            let dir = std::path::Path::new(&path);
            let versions = gitcraft_core::files::versions_with_limit(dir, &target.source, &target.file, target.parent.as_deref(), target.untracked, allow_large);
            // The versions already found where a renamed file came from: the diff reuses that.
            let original = versions.original_path.as_deref().unwrap_or(&target.file);
            let lines = (!versions.too_large && !versions.binary && !versions.decoded_comparison).then(|| gitcraft_core::git::file_diff_from(dir, &target.source, &target.file, target.untracked, target.parent.as_deref(), &options, original));
            let displayed = dir.join(&target.file);
            let destination = displayed.canonicalize().unwrap_or(displayed);
            let editorconfig = Box::new(gitcraft_core::editorconfig::EditorConfig::for_path(&destination));
            super::Msg::Diff { tab, key, generation, versions: Box::new(versions), lines, options, editorconfig }
        });
    }

    /// Read a diff's lines again with other options; the file's versions read before stay.
    pub(crate) fn want_diff_lines(&mut self, tab: u64, key: String, target: DiffTarget, options: DiffOptions) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let Some(entry) = self.diffs.get_mut(&(tab, key.clone())).filter(|entry| entry.lines_reading.is_none()) else { return };
        let Some(Loaded::Ready(versions)) = &entry.versions else { return };
        if versions.too_large || versions.binary || versions.decoded_comparison {
            return;
        }
        let original = versions.original_path.clone().unwrap_or_else(|| target.file.clone());
        entry.lines_reading = Some(options);
        let generation = entry.generation;
        self.spawn(move || {
            let dir = std::path::Path::new(&path);
            let lines = gitcraft_core::git::file_diff_from(dir, &target.source, &target.file, target.untracked, target.parent.as_deref(), &options, &original);
            super::Msg::Apply(Box::new(move |app: &mut App| {
                let Some(entry) = app.diffs.get_mut(&(tab, key)).filter(|entry| entry.generation == generation && entry.lines_reading == Some(options)) else { return };
                entry.lines = Some(Loaded::Ready(lines));
                entry.lines_options = options;
                entry.lines_reading = None;
                // Highlighting is by hunk and line: work it out again for the new hunks.
                entry.hunk_hl = None;
                entry.highlighting = None;
                if let Some(repo) = app.repo_mut(tab).filter(|repo| repo.diff_ui.key == diff_key(&target, false)) {
                    repo.diff_ui.picked = None;
                }
            }))
        });
    }

    /// The diff options chosen in the diff toolbar. Before there were several, Ignore
    /// Whitespace was a switch (`ignoreWhitespace`), which still chooses until another is picked.
    pub(crate) fn diff_options(&self) -> DiffOptions {
        let whitespace = self.settings.get::<Whitespace>("diffWhitespace")
            .unwrap_or(if self.settings.flag("ignoreWhitespace", false) { Whitespace::All } else { Whitespace::Exact });
        let context = self.settings.num("diffContext", f64::from(gitcraft_core::metrics::DIFF_CONTEXT_LINES)).round()
            .clamp(f64::from(DiffOptions::MIN_CONTEXT), f64::from(DiffOptions::MAX_CONTEXT)) as u32;
        DiffOptions { whitespace, algorithm: self.settings.get("diffAlgorithm").unwrap_or_default(), context }
    }

    /// A finished read: it fills the cache entry it was started for, and nothing once that entry
    /// was dropped (the file changed) or replaced by a newer read.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn diff_loaded(&mut self, tab: u64, key: String, generation: u64, versions: FileVersions, lines: Option<Vec<DiffLine>>, options: DiffOptions, editorconfig: gitcraft_core::editorconfig::EditorConfig) {
        let Some(entry) = self.diffs.get_mut(&(tab, key.clone())).filter(|e| e.generation == generation) else { return };
        entry.editorconfig = editorconfig;
        let images = (versions.old_image.is_some() || versions.new_image.is_some()).then(|| [
            versions.old_image.as_deref().and_then(|url| ImageSide::read(&key, "old", url)),
            versions.new_image.as_deref().and_then(|url| ImageSide::read(&key, "new", url)),
        ]);
        entry.images = images;
        entry.hunk_endings = versions.old.as_deref().zip(versions.new.as_deref()).and_then(|(old,new)| {
            (!versions.normalize_worktree_crlf && old != new && old.ends_with('\n') == new.ends_with('\n')
                && old.lines().eq(new.lines())).then(|| [textdiff::LineBreaks::of(old), textdiff::LineBreaks::of(new)])
        });
        entry.versions = Some(Loaded::Ready(versions));
        entry.lines = lines.map(Loaded::Ready);
        entry.lines_options = options;
    }

    /// Compare and highlight the two texts off the UI thread. Only the active cache entry
    /// accepts the result, and callers check the completed revision before showing it.
    pub(super) fn compare_later(&mut self, tab: u64, key: String, file: String, old: String, new: String, wanted: (Matching, Option<(u64, u64)>, bool)) {
        let Some(e) = self.diffs.get_mut(&(tab, key.clone())).filter(|entry| entry.comparing.is_none()) else { return };
        e.comparing = Some(wanted);
        let colors = super::vs_themes::revision();
        let generation = e.generation;
        let refresh_only = e.current_comparison(wanted.0, wanted.1).is_some() && e.unicode.is_some();
        let old_unicode = e.unicode.as_ref().map(|reports| reports[0].clone());
        let normalize_crlf = matches!(&e.versions, Some(Loaded::Ready(v)) if v.normalize_worktree_crlf);
        self.spawn(move || {
            let (matching, edits, dark) = wanted;
            let compared = (!refresh_only).then(|| {
                let cmp = textdiff::compare_worktree(&old, &new, matching, normalize_crlf);
                let unicode = [
                    old_unicode.unwrap_or_else(|| Arc::new(unicode_highlight::Report::scan(&file, &old))),
                    Arc::new(if edits.is_none() { unicode_highlight::Report::scan(&file, &new) } else { unicode_highlight::Report::default() }),
                ];
                (cmp, unicode)
            });
            let hl_old = highlight::whole(&file, &old, dark);
            let hl_new = highlight::whole(&file, &new, dark);
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if let Some(e) = app.diffs.get_mut(&(tab, key)).filter(|e| e.generation == generation && e.comparing == Some(wanted)) {
                    if let Some((cmp, unicode)) = compared {
                        e.comparison = Some((matching, cmp));
                        e.compared_edits = edits;
                        e.unicode = Some(unicode);
                    }
                    e.hl = (colors == super::vs_themes::revision()).then_some((dark, hl_old, hl_new));
                    e.comparing = None;
                }
            }))
        });
    }

    /// Save the editor's text to the working-folder copy. Returns whether a save was started.
    pub(crate) fn save_draft(&mut self, tab: u64, utf8: bool) -> bool {
        let format = self.save_format(tab, gitcraft_core::files::SaveFormat { utf8_bom: utf8, ..Default::default() });
        self.save_draft_format(tab, format, None)
    }

    /// `format` with the whitespace and EditorConfig preferences for the open file.
    fn save_format(&self, tab: u64, format: gitcraft_core::files::SaveFormat) -> gitcraft_core::files::SaveFormat {
        let markdown = self.repo(tab).and_then(|r| r.diff_ui.target.as_ref()).is_some_and(|target| is_markdown(&target.file));
        gitcraft_core::files::SaveFormat {
            editorconfig: self.settings.flag("editorConfig", true),
            // A Markdown line break is two spaces at the end of a line.
            trim_whitespace: self.settings.flag("editorTrimWhitespace", false) && !markdown,
            ..format
        }
    }

    /// The editor preferences for a file: the user's, as its EditorConfig changes them.
    fn file_editor_prefs(&self, ctx: &egui::Context, cache: Option<&DiffCache>) -> EditorPrefs {
        let prefs = self.editor_prefs(ctx);
        match cache {
            Some(cache) if self.settings.flag("editorConfig", true) => prefs.follow(&cache.editorconfig),
            _ => prefs,
        }
    }

    fn save_draft_format(&mut self, tab: u64, format: gitcraft_core::files::SaveFormat, reviewed: Option<String>) -> bool {
        if self.update.installing() {
            return false;
        }
        let Some(r) = self.repo_mut(tab) else { return false };
        let (Some(target), Some(draft)) = (r.diff_ui.target.clone(), r.diff_ui.draft.clone()) else { return false };
        if r.diff_ui.saving {
            return false;
        }
        r.diff_ui.saving = true;
        let (path, token, editor, edits) = (r.path.clone(), r.diff_ui.token.clone(), r.diff_ui.editor, r.diff_ui.edits);
        self.spawn(move || {
            let dir = std::path::Path::new(&path);
            let operation = gitcraft_core::operation::lock_for(dir);
            let _guard = operation.lock().unwrap_or_else(|e| e.into_inner());
            // The token is of the bytes this save wrote, for the next save of edits made meanwhile.
            let saved = gitcraft_core::files::save_formatted_token(dir, &target.file, &draft, token.as_deref(), format, reviewed.as_deref())
                .map_err(|error| {
                    if reviewed.is_some() && (error.contains("ENCODING_UNREPRESENTABLE") || error.contains("ENCODING_DECODE_LOSS")) {
                        tr!("diff-the-file-no-longer-matches-the").into()
                    } else {
                        error
                    }
                });
            let (token, result) = match saved {
                Ok(token) => (Some(token), Ok(())),
                Err(error) => (None, Err(error)),
            };
            super::Msg::Saved { tab, file: target.file, editor, edits, token, result }
        });
        true
    }

    fn choose_file_format(&mut self, tab: u64, text: String, token: String) {
        use super::dialogs::{Dialog, Field, FieldKind};
        use gitcraft_core::files::{LineEnding, SaveFormat};
        let Some(repo) = self.repo_mut(tab) else { return };
        let Some(target) = &repo.diff_ui.target else { return };
        let request = super::unique_id();
        repo.diff_ui.format_preview = Some(request);
        let (path, file, editor, edits) = (repo.path.clone(), target.file.clone(), repo.diff_ui.editor, repo.diff_ui.edits);
        let fields = vec![
            Field::new("encoding", tr!("diff-encoding"), FieldKind::Select(vec![
                ("current".into(), tr!("diff-keep-current-encoding").into()),
                ("utf8".into(), tr!("diff-utf-8-with-bom").into()),
            ])),
            Field::new("endings", tr!("diff-line-endings"), FieldKind::Select(vec![
                ("current".into(), tr!("diff-keep-normal-save-behavior").into()),
                ("lf".into(), tr!("diff-convert-all-to-lf").into()),
                ("crlf".into(), tr!("diff-convert-all-to-crlf").into()),
            ])),
        ];
        self.dialog = Some(Dialog::form(tr!("diff-review-file-format"), fields, tr!("diff-preview"), move |app, values| {
            let format = app.save_format(tab, SaveFormat {
                utf8_bom: values.text("encoding") == "utf8",
                line_ending: match values.text("endings").as_str() {
                    "lf" => Some(LineEnding::Lf),
                    "crlf" => Some(LineEnding::Crlf),
                    _ => None,
                },
                ..Default::default()
            });
            app.spawn(move || {
                let preview = gitcraft_core::files::preview_save_format(std::path::Path::new(&path), &file, &text, Some(&token), format);
                super::Msg::Apply(Box::new(move |app| {
                    let current_file = file.clone();
                    let is_current = move |app: &App| app.active == tab && app.repo(tab).is_some_and(|repo| {
                        let diff = &repo.diff_ui;
                        diff.editing && diff.recovery.ready() && !diff.saving && diff.editor == editor && diff.edits == edits
                            && diff.format_preview == Some(request)
                            && diff.token.as_deref() == Some(token.as_str())
                            && repo.ui.diff.as_ref().is_some_and(|target| target.file == current_file)
                    });
                    if !is_current(app) || app.dialog.is_some() {
                        return;
                    }
                    let preview = match preview {
                        Ok(preview) => preview,
                        Err(error) => {
                            app.dialog = Some(Dialog::info(tr!("diff-file-format-preview-unavailable"), &error));
                            return;
                        }
                    };
                    let editor_endings = if app.editor_prefs(&app.ctx).crlf { "CRLF" } else { "LF" };
                    let summary = tr!(
                        "diff-file-format-summary",
                        file = file, decoder = preview.configured_encoding, editor_endings = editor_endings,
                        original_encoding = preview.original_encoding, original_lines = preview.original_lines, original_bytes = preview.original_bytes,
                        output_encoding = preview.output_encoding, output_lines = preview.output_lines, output_bytes = preview.output_bytes,
                    );
                    app.dialog = Some(Dialog::confirm_with(tr!("diff-preview-file-format"), &summary, tr!("diff-save-reviewed-format"), false, move |app, _| {
                        if !is_current(app) {
                            app.toast(false, tr!("diff-the-editor-changed-review-the-file"));
                            return;
                        }
                        if let Some(repo) = app.repo_mut(tab) {
                            repo.diff_ui.draft = Some(text);
                        }
                        app.save_draft_format(tab, format, Some(preview.output_token));
                    }));
                }))
            });
        }).text_value("encoding", "current").text_value("endings", "current"));
    }

    /// A save finished. It ends editing only if the same editor still shows that file with the
    /// text that was saved; edits made meanwhile stay, to be saved over what was written. The
    /// repository is read again either way.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn saved(&mut self, tab: u64, file: String, editor: u64, edits: u64, token: Option<String>, result: Result<(), String>) {
        let same_editor = self.repo(tab).is_some_and(|r| r.diff_ui.editor == editor && r.diff_ui.target.as_ref().is_some_and(|t| t.file == file));
        if !same_editor {
            if let Err(e) = result {
                self.toast(false, e);
            } else if self.repo(tab).is_some() {
                self.diff_changed(tab);
                self.load_repo(tab);
            }
            return;
        }
        let Some(r) = self.repo_mut(tab) else { return };
        r.diff_ui.saving = false;
        let unchanged = r.diff_ui.edits == edits;
        match result {
            Ok(()) => {
                let mut all_saved = false;
                let mut cleaned = true;
                if let Some(r) = self.repo_mut(tab) {
                    if unchanged {
                        cleaned = r.diff_ui.recovery.clear();
                        if cleaned {
                            r.diff_ui.draft = None;
                            r.diff_ui.editing = false;
                            all_saved = true;
                        } else {
                            // The file was written. Keep cleanup retryable without using the stale token.
                            r.diff_ui.token = token;
                        }
                    } else if token.is_some() {
                        r.diff_ui.token = token;
                    }
                }
                let name = file.rsplit('/').next().unwrap_or(&file).to_owned();
                self.toast(true, tr!("diff-saved", name = name));
                if !cleaned { self.toast(false, tr!("diff-recovery-cleanup")); }
                self.diff_changed(tab);
                self.load_repo(tab);
                // Edits made while saving are still unsaved: whatever waited for the save stays put.
                self.left_saved(tab, super::guard::Editor::File, all_saved);
            }
            Err(e) if unchanged && (e.contains("ENCODING_UNREPRESENTABLE") || e.contains("ENCODING_DECODE_LOSS")) => {
                let held = self.hold_for_conversion(tab, super::guard::Editor::File);
                self.dialog = Some(super::dialogs::Dialog::confirm_with(
                    tr!("diff-save-this-file-as-utf-8"),
                    tr!("diff-the-current-encoding-cannot-represent-every"),
                    tr!("diff-save-as-utf-8"),
                    false,
                    move |app, _| {
                        if !app.repo(tab).is_some_and(|r| {
                            let d = &r.diff_ui;
                            d.editor == editor && d.edits == edits && !d.saving && d.target.as_ref().is_some_and(|t| t.file == file)
                        }) { return; }
                        app.resume_after_conversion(&held);
                        app.save_draft(tab, true);
                    },
                ));
            }
            Err(e) => {
                self.left_saved(tab, super::guard::Editor::File, false);
                self.toast(false, e);
            }
        }
    }

    pub(crate) fn diff_view(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, target: &DiffTarget, later: &mut Vec<Later>) {
        let c = p();
        let key0 = diff_key(target, false);
        if r.diff_ui.key != key0 {
            // Unsaved text of another file waits for the unsaved-changes prompt (`guard`).
            if super::guard::file_dirty(&r.diff_ui) {
                return;
            }
            let file_view = r.ui.commit_tree_preview.as_ref() == Some(target);
            r.diff_ui = DiffUi { key: key0, target: Some(target.clone()), file_view, editor: super::unique_id(), ..Default::default() };
        }
        if let Some(link) = r.diff_ui.follow_link.take() {
            later.push(Box::new(move |app| app.open_url(&link)));
        }
        let key = diff_key(target, r.diff_ui.allow_large);
        let cache = self.diffs.get(&(tab, key.clone()));
        let options = self.diff_options();
        if cache.is_none() {
            let (t, large) = (target.clone(), r.diff_ui.allow_large);
            later.push(Box::new(move |app| app.want_diff(tab, t, large)));
        } else if let Some(cache) = cache
            && matches!(cache.lines, Some(Loaded::Ready(_)))
            && cache.lines_options != options
            && cache.lines_reading.is_none()
        {
            let (t, k) = (target.clone(), key.clone());
            later.push(Box::new(move |app| app.want_diff_lines(tab, k, t, options)));
        }
        let v = match cache.and_then(|c| c.versions.as_ref()) {
            Some(Loaded::Ready(v)) => Some(v),
            _ => None,
        };
        let requested_mode = self.settings.string("diffMode", "hunk");
        let limited_hunk = requested_mode == "hunk" && cache.is_some_and(DiffCache::limited_hunk);
        let decoded = cache.is_some_and(DiffCache::decoded_comparison);
        let mode = if limited_hunk || (decoded && requested_mode == "hunk") { "inline" } else { requested_mode.as_str() };
        let matching = Matching::of(&options);
        let collapse = self.settings.flag("diffCollapseUnchanged", true);
        let wrap = self.settings.flag("wordWrap", false);
        let status_list = match target.source {
            DiffSource::Unstaged => Some(&r.view.as_ref().expect("view").data.status.unstaged),
            DiffSource::Staged => Some(&r.view.as_ref().expect("view").data.status.staged),
            _ => None,
        };
        let commit_status = match &target.source {
            DiffSource::Commit(sha) => {
                let alternate_key = r.ui.merge_diff_parent.as_ref().filter(|(commit, parent)| commit == sha && target.parent.as_ref() == Some(parent));
                if let Some((_, parent)) = alternate_key {
                    match r.range_files.get(&(parent.clone(), sha.clone())) {
                        Some(Loaded::Ready(files)) => files.iter().find(|file| file.path == target.file).map(|file| file.status),
                        _ => None,
                    }
                } else {
                    match r.commit_files.get(sha) {
                        Some(Loaded::Ready(files)) => files.iter().find(|file| file.change.path == target.file).map(|file| file.change.status),
                        _ => None,
                    }
                }
            }
            _ => None,
        };
        let in_list = status_list.is_some_and(|l| l.iter().any(|f| f.path == target.file));
        let can_stage = target.source == DiffSource::Unstaged && in_list;
        let can_unstage = target.source == DiffSource::Staged && in_list;
        let status = status_list.and_then(|l| l.iter().find(|f| f.path == target.file)).map(|f| f.status).or(commit_status).unwrap_or_else(|| {
            if r.ui.commit_tree_preview.as_ref() == Some(target) { ' ' } else if target.untracked { '?' } else { 'M' }
        });
        let (dir, name) = match target.file.rfind('/') {
            Some(i) => (&target.file[..=i], &target.file[i + 1..]),
            None => ("", target.file.as_str()),
        };
        let lines = match cache.and_then(|c| c.lines.as_ref()) {
            Some(Loaded::Ready(l)) => Some(l),
            _ => None,
        };
        let added = lines.map_or(0, |l| l.iter().filter(|x| x.kind == DiffLineKind::Added).count());
        let removed = lines.map_or(0, |l| l.iter().filter(|x| x.kind == DiffLineKind::Removed).count());
        let lockable = v.is_some_and(|v| v.lockable);
        let lock = r.side.locks.as_ref().and_then(|l| l.as_ref().ok()).and_then(|l| l.iter().find(|x| x.path == target.file).cloned());
        if lockable && r.side.locks.is_none() {
            later.push(Box::new(move |app| app.want_lfs_locks(tab)));
        }
        let can_edit_locked = !lockable || lock.as_ref().is_some_and(|l| l.ours);
        let editable = v.is_some_and(|v| v.editable && !v.binary) && can_edit_locked && !self.update.installing();
        let w = ui.available_width();
        if v.is_some_and(|v| v.decoding_loss) {
            let (bar, _) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::BAR), Sense::hover());
            ui.painter().rect_filled(bar, CornerRadius::ZERO, super::theme::WARN.gamma_multiply(0.1));
            ui.painter().text(pos2(bar.left() + 12.0, bar.center().y), Align2::LEFT_CENTER, tr!("diff-some-bytes-could-not-be-decoded"), FontId::proportional(text::SMALL), super::theme::WARN);
        }
        // Path bar.
        let (bar, _) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::BAR), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, c.toolbar.gamma_multiply(0.6));
        ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        let path_icon = Rect::from_min_size(pos2(bar.left() + 12.0, bar.center().y - 7.0), Vec2::splat(14.0));
        if status == ' ' {
            icons::paint(ui, path_icon, Icon::FileText, 14.0, c.fg2);
        } else {
            widgets::status_mark(ui, path_icon, status);
        }
        let mut right = bar.right() - 8.0;
        let back = Rect::from_min_size(pos2(right - 24.0, bar.center().y - 12.0), Vec2::splat(24.0));
        let return_label = match target.source {
            DiffSource::Commit(_) => tr!("diff-back-to-commit-details-esc"),
            DiffSource::Range(..) => tr!("diff-back-to-comparison-esc"),
            _ => tr!("diff-back-to-working-changes-esc"),
        };
        let return_button = widgets::icon_button_at(ui, back, ui.scope_id().with("diff_close"), Icon::ArrowLeft, return_label, true);
        if return_button.clicked() {
            r.ui.diff = None;
        }
        right -= 30.0;
        let mut bar_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(bar.left() + 32.0, bar.top()), pos2(right, bar.bottom()))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        bar_ui.spacing_mut().item_spacing.x = crate::app::theme::space::SM;
        if can_unstage && widgets::small(&mut bar_ui, Kind::Default, tr!("diff-unstage-file")).clicked() {
            let f = target.file.clone();
            later.push(Box::new(move |app| app.act_quiet(tab, Action::Unstage { paths: vec![f] }, true)));
        }
        if can_stage && widgets::small(&mut bar_ui, Kind::Success, tr!("diff-stage-file")).clicked() {
            let f = target.file.clone();
            later.push(Box::new(move |app| app.act_quiet(tab, Action::Stage { paths: vec![f] }, true)));
        }
        let spare_metadata = w >= 320.0 || !(can_stage || can_unstage);
        if let Some(v) = v && spare_metadata {
            let encoding = if v.binary { tr!("diff-binary") } else { v.encoding.as_str() };
            bar_ui.label(egui::RichText::new(encoding).size(text::CAPTION).color(c.fg3));
        }
        // Lines removed and added: from the hunks, or from the whole-file comparison in the
        // Inline and Split views.
        let counts = if mode == "hunk" {
            lines.map(|_| (removed, added))
        } else {
            cache.and_then(|c| c.comparison.as_ref()).filter(|(matched, _)| *matched == matching).map(|(_, cmp)| (cmp.removed, cmp.added))
        };
        if let Some((removed, added)) = counts.filter(|_| !r.diff_ui.file_view && spare_metadata) {
            bar_ui.label(egui::RichText::new(format!("−{removed}")).size(text::CAPTION).color(REMOVED));
            bar_ui.label(egui::RichText::new(format!("+{added}")).size(text::CAPTION).color(GOOD));
        }
        let rest = bar_ui.available_width();
        let mut job = egui::text::LayoutJob::default();
        job.append(dir, 0.0, egui::TextFormat::simple(FontId::proportional(text::BODY), c.fg2));
        job.append(name, 0.0, egui::TextFormat::simple(FontId::proportional(text::BODY), c.white(1.0)));
        job.wrap = egui::text::TextWrapping::truncate_at_width(rest);
        let g = ui.painter().layout_job(job);
        ui.painter().galley(pos2(bar.left() + 34.0, bar.center().y - g.size().y / 2.0), g, c.fg);
        if let Some(old) = v.and_then(|v| v.original_path.as_deref()) {
            rename_paths(ui, old, &target.file, later);
        }
        let compact = w < 550.0;
        let popup_was_open = egui::Popup::is_any_open(ui.ctx());
        let toggle = |ui: &mut Ui, icon: Icon, tip: &str, on: bool| -> bool {
            widgets::icon_toggle(ui, on, icon, tip, super::theme::size::CONTROL_SM).clicked()
        };
        let (next, prev) = egui::Frame::new()
            .fill(c.toolbar)
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(crate::app::theme::space::XS, crate::app::theme::space::XS);
                let show_diff_controls = !r.diff_ui.file_view;
                let show_collapse = show_diff_controls && !r.diff_ui.editing && mode != "hunk" && !(mode == "split" && r.diff_ui.split_unsynced);
                let (next, prev) = ui.horizontal_wrapped(|ui| {
                    let tip = |id: &str, plain: &str, shortcut: fn(&str) -> String| match self.keys_of(id) {
                        Some(keys) => shortcut(&super::keys::label(&keys)),
                        None => plain.to_owned(),
                    };
                    let previous_tip = tip("repo:previousChange", tr!("diff-previous-change"), |keys| tr!("diff-previous-change-shortcut", shortcut = keys));
                    let next_tip = tip("repo:nextChange", tr!("diff-next-change"), |keys| tr!("diff-next-change-shortcut", shortcut = keys));
                    let prev = show_diff_controls && toggle(ui, Icon::ArrowUp, &previous_tip, false);
                    let next = show_diff_controls && toggle(ui, Icon::ArrowDown, &next_tip, false);
                    let views = [(None, tr!("diff-file-view")), (None, tr!("diff-diff-view"))];
                    if let Some(i) = widgets::segmented(ui, ui.scope_id().with("file_or_diff"), None, super::theme::size::CONTROL_SM, &views, usize::from(!r.diff_ui.file_view)) {
                        let file_view = i == 0;
                        if r.diff_ui.file_view != file_view {
                            r.diff_ui.find.source_changed();
                            r.diff_ui.file_view = file_view;
                        }
                    }
                    let modes = [("hunk", Icon::Rows3, tr!("diff-hunk-view")), ("inline", Icon::TextQuote, tr!("diff-inline-view")), ("split", Icon::Columns2, tr!("diff-split-view"))];
                    let modes = if decoded { &modes[1..] } else { &modes[..] };
                    let selected_mode = if decoded { mode } else { requested_mode.as_str() };
                    if compact {
                        let display = widgets::button(ui, Kind::Default, Some(Icon::Settings2), tr!("diff-display"), super::theme::size::CONTROL_SM, true).tip(tr!("diff-diff-display-settings"));
                        egui::Popup::menu(&display).show(|ui| {
                            use super::ctxmenu::{check_row, check_sub};
                            if check_row(ui, tr!("diff-word-wrap"), Some(wrap), false).clicked() {
                                later.push(Box::new(move |app| app.settings.set("wordWrap", !wrap)));
                                ui.close();
                            }
                            if show_collapse && check_row(ui, tr!("diff-collapse-unchanged-lines"), Some(collapse), false).clicked() {
                                later.push(Box::new(move |app| app.settings.set("diffCollapseUnchanged", !collapse)));
                                ui.close();
                            }
                            if show_diff_controls {
                                check_sub(ui, tr!("diff-diff-options"), |ui| diff_options_menu(ui, options, self.settings.flag("diffCharacters",false), later));
                                ui.separator();
                                for &(mode, _, label) in modes {
                                    if check_row(ui, label, Some(selected_mode == mode), true).clicked() {
                                        later.push(Box::new(move |app| app.settings.set("diffMode", mode)));
                                        ui.close();
                                    }
                                }
                                if mode == "split" && check_row(ui, tr!("diff-synchronize-scrolling"), Some(!r.diff_ui.split_unsynced), false).clicked() {
                                    r.diff_ui.split_unsynced = !r.diff_ui.split_unsynced;
                                    ui.close();
                                }
                            }
                        });
                    } else {
                        if toggle(ui, Icon::WrapText, tr!("diff-word-wrap"), wrap) {
                            later.push(Box::new(move |app| app.settings.set("wordWrap", !wrap)));
                        }
                        if show_collapse && toggle(ui, Icon::FoldVertical, tr!("diff-collapse-unchanged-lines"), collapse) {
                            later.push(Box::new(move |app| app.settings.set("diffCollapseUnchanged", !collapse)));
                        }
                        if show_diff_controls {
                            // Shown "on" while any option differs from the defaults, like the toggles beside it.
                            let changed = options != DiffOptions::default();
                            let button = widgets::icon_toggle(ui, changed, Icon::Pilcrow, tr!("diff-diff-options"), super::theme::size::CONTROL_SM);
                            egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                                .show(|ui| diff_options_menu(ui, options, self.settings.flag("diffCharacters",false), later));
                            for &(mode, icon, label) in modes {
                                if toggle(ui, icon, label, selected_mode == mode) {
                                    later.push(Box::new(move |app| app.settings.set("diffMode", mode)));
                                }
                            }
                            if mode == "split" && toggle(ui, Icon::Lock, tr!("diff-synchronize-scrolling"), !r.diff_ui.split_unsynced) {
                                r.diff_ui.split_unsynced = !r.diff_ui.split_unsynced;
                            }
                        }
                    }
                    if !show_diff_controls {
                        let markdown = is_markdown(&target.file) && v.is_some_and(|v| !v.binary && !v.too_large) && !r.diff_ui.editing;
                        if markdown && toggle(ui, Icon::FileText, if r.diff_ui.md_preview { tr!("diff-show-the-markdown-code") } else { tr!("diff-preview-the-markdown") }, r.diff_ui.md_preview) {
                            r.diff_ui.md_preview = !r.diff_ui.md_preview;
                        }
                        if v.is_some_and(|v| !v.binary && !v.too_large) && toggle(ui, Icon::Search, tr!("diff-find-in-file"), r.diff_ui.find.open) {
                            r.diff_ui.find.show();
                        }
                    }
                    (next, prev)
                }).inner;
                ui.horizontal_wrapped(|ui| {
                    if r.diff_ui.file_view && v.is_some_and(|v| !v.binary && !v.too_large)
                        && widgets::toggle_chip(ui, r.diff_ui.outline.open, None, tr!("diff-outline"), super::theme::size::CONTROL_SM).clicked()
                    {
                        r.diff_ui.outline.open = !r.diff_ui.outline.open;
                        r.diff_ui.md_preview = false;
                    }
                    if lockable {
                        let text = match (&lock, &r.side.locks) {
                            (Some(l), _) if l.ours => tr!("diff-lfs-locked-by-you").to_owned(),
                            (Some(l), _) => tr!("diff-lfs-locked-by", owner = if l.owner.is_empty() { tr!("diff-another-user") } else { &l.owner }),
                            (None, Some(Err(_))) => tr!("diff-could-not-verify-lfs-lock").into(),
                            (None, None) => tr!("diff-checking-lfs-lock").into(),
                            (None, Some(Ok(_))) => tr!("diff-lfs-read-only").into(),
                        };
                        ui.label(egui::RichText::new(text).size(text::CAPTION).color(c.fg3));
                        if lock.is_none() && matches!(r.side.locks, Some(Ok(_))) && widgets::small(ui, Kind::Default, tr!("diff-lock-file")).clicked() {
                            let f = target.file.clone();
                            later.push(Box::new(move |app| app.act(tab, Action::LfsLock { path: f })));
                        }
                    }
                    if !r.diff_ui.editing && let Some(kind) = semantic::format(&target.file)
                        && let Some(versions) = v.filter(|v| !v.binary && !v.too_large && !v.decoding_loss)
                        && let (Some(old),Some(new))=(&versions.old,&versions.new)
                        && widgets::small(ui, Kind::Default, kind.label()).clicked()
                    {
                        let input = (old.len().max(new.len()) <= semantic::MAX_INPUT)
                            .then(|| (old.clone(), new.clone()));
                        let file = target.file.clone();
                        later.push(Box::new(move |app| {
                            let dialog=super::dialogs::Dialog::new(&tr!("diff-structure-title", file = &file),super::dialogs::Body::Text(tr!("diff-comparing").into()));
                            let Some((old, new)) = input else {
                                let mut dialog = dialog;
                                dialog.body = super::dialogs::Body::Text(tr!("diff-structure-limit").into());
                                app.dialog = Some(dialog);
                                return;
                            };
                            let token = dialog.token;
                            app.dialog=Some(dialog);
                            app.spawn(move || {
                                let result = semantic::compare(kind, &file, &old, &new);
                                super::Msg::Apply(Box::new(move |app| {
                                    if let Some(d)=app.dialog.as_mut().filter(|d|d.token==token) {
                                        d.body=super::dialogs::Body::Mono(result);
                                        d.width=720.0;
                                    }
                                }))
                            });
                        }));
                    }
                    if editable && !r.diff_ui.editing {
                        let label = if target.source == DiffSource::Staged { tr!("diff-edit-in-working-directory") } else { tr!("diff-edit-this-file") };
                        if widgets::button(ui, Kind::Primary, Some(Icon::Pencil), label, super::theme::size::CONTROL_SM, true).tip(tr!("diff-edit-the-working-folder-copy-of")).clicked() {
                            r.diff_ui.token = v.and_then(|v| v.new_token.clone());
                            r.diff_ui.editor = super::unique_id();
                            r.diff_ui.cursors.clear();
                            r.diff_ui.folds.unfold_all();
                            r.diff_ui.editor_positions = None;
                            r.diff_ui.find_original = false;
                            r.diff_ui.find.source_changed();
                            r.diff_ui.editing = true;
                            r.diff_ui.file_view = true;
                        }
                    }
                    if r.diff_ui.editing && !self.update.installing() {
                        if widgets::button(ui, Kind::Success, Some(Icon::Save), tr!("diff-save-changes"), super::theme::size::CONTROL_SM, r.diff_ui.draft.is_some()).tip(tr!("diff-save-ctrl-s")).clicked() {
                            later.push(Box::new(move |app| {
                                app.save_draft(tab, false);
                            }));
                        }
                        if widgets::button(ui, Kind::Default, None, tr!("diff-cancel"), super::theme::size::CONTROL_SM, true).clicked() {
                            if r.diff_ui.draft.is_none() {
                                r.diff_ui.recovery = Default::default();
                                r.diff_ui.editing = false;
                            } else {
                                later.push(Box::new(move |app| {
                                    app.ask_unsaved(vec![tab], true, Box::new(|_| {}));
                                }));
                            }
                        }
                    }
                    // Format tools can replace the draft. Wait for the recovery decision first.
                    if r.diff_ui.editing && !self.update.installing() && r.diff_ui.recovery.ready() {
                        if !self.settings.string("formatterPath", "").is_empty()
                            && widgets::button(ui, Kind::Default, None, tr!("diff-format-buffer"), super::theme::size::CONTROL_SM, !r.diff_ui.saving && r.diff_ui.formatting_editor != Some(r.diff_ui.editor)).clicked()
                            && let Some(source) = r.diff_ui.draft.as_ref().or_else(|| v.and_then(|v| v.new.as_ref()))
                        {
                            let (source, editor, edits) = (source.clone(), r.diff_ui.editor, r.diff_ui.edits);
                            later.push(Box::new(move |app| formatter::start(app, tab, editor, edits, source)));
                        }
                        if widgets::small(ui, Kind::Default, tr!("diff-review-format")).clicked()
                            && let Some(token) = r.diff_ui.token.clone()
                            && let Some(text) = r.diff_ui.draft.clone().or_else(|| v.and_then(|v| v.new.clone()))
                        {
                            later.push(Box::new(move |app| app.choose_file_format(tab, text, token)));
                        }
                    }
                    let src = source_label(&target.source);
                    ui.label(egui::RichText::new(src).size(text::SMALL).color(c.fg3));
                    ui.add_space(crate::app::theme::space::SM);
                    if !target.untracked && !matches!(target.source, DiffSource::Staged)
                        && (r.diff_ui.file_view || mode != "hunk")
                        && v.is_some_and(|v| !v.binary && !v.too_large && v.new.is_some())
                        && widgets::toggle_chip(ui, r.diff_ui.inline_blame.enabled, None, tr!("diff-inline-blame"), super::theme::size::CONTROL_SM).clicked()
                    {
                        r.diff_ui.inline_blame.enabled = !r.diff_ui.inline_blame.enabled;
                    }
                    if !r.diff_ui.editing {
                        let historical = match &target.source {
                        DiffSource::Commit(sha) => Some(if status == 'D' { target.parent.clone().unwrap_or_else(|| format!("{sha}^")) } else { sha.clone() }),
                        DiffSource::Range(_, to) if to != WORKDIR => Some(to.clone()),
                        _ => None,
                        };
                        for (label, mode) in [(tr!("diff-blame"), super::repo::HistoryMode::Blame), (tr!("diff-history"), super::repo::HistoryMode::History)] {
                            if widgets::small(ui, Kind::Default, label).clicked() {
                                let (file, start) = (target.file.clone(), historical.clone());
                                later.push(Box::new(move |app| app.open_history_at(tab, &file, mode, start)));
                            }
                        }
                        if historical.is_some() && v.is_none_or(|versions| versions.lfs.is_none())
                            && widgets::small(ui, Kind::Default, tr!("diff-open-working-copy")).tip(tr!("diff-open-the-current-file-in-your")).clicked()
                        {
                            let file = target.file.clone();
                            later.push(Box::new(move |app| {
                                if app.repo(tab).is_some_and(|repo| std::path::Path::new(&repo.path).join(&file).is_file()) {
                                    app.open_in_editor(tab, Some(&file));
                                } else {
                                    app.toast(false, tr!("diff-this-file-does-not-exist-in"));
                                }
                            }));
                        }
                    }
                });
                (next, prev)
            }).inner;
        if r.diff_ui.editing && r.diff_ui.recovery.show(ui, &self.settings, &r.path, &target.file, &mut r.diff_ui.token, &mut r.diff_ui.draft, &mut r.diff_ui.edits) {
            return;
        }
        // F7 and Shift+F7 (or their bindings) press the buttons.
        let (next, prev) = match r.diff_ui.change_request.take().filter(|_| !r.diff_ui.file_view) {
            Some(true) => (true, prev),
            Some(false) => (next, true),
            None => (next, prev),
        };
        // Keys: Esc closes, S / U stage and unstage, Ctrl+S saves.
        let typing = ui.ctx().egui_wants_keyboard_input();
        if !super::dialog_open(ui.ctx()) && !popup_was_open && !egui::Popup::is_any_open(ui.ctx()) {
            let (mut esc, s_key, u_key, save) = ui.input(|i| (i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::S) && i.modifiers.is_none(), i.key_pressed(egui::Key::U) && i.modifiers.is_none(), i.key_pressed(egui::Key::S) && i.modifiers.command));
            if esc && r.diff_ui.go_to.is_open() {
                ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
                r.diff_ui.go_to.close();
                let id = editor_id(r.diff_ui.editor);
                let id = if r.diff_ui.editor_positions.is_some() { id.with("folded") } else { id };
                ui.memory_mut(|memory| memory.request_focus(id));
                esc = false;
            }
            if esc && r.diff_ui.find.open && (r.diff_ui.file_view || mode != "hunk") {
                ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
                r.diff_ui.find.open = false;
                if r.diff_ui.editing {
                    let id = editor_id(r.diff_ui.editor);
                    let id = if r.diff_ui.editor_positions.is_some() { id.with("folded") } else { id };
                    ui.memory_mut(|memory| memory.request_focus(id));
                }
                esc = false;
            }
            if save && r.diff_ui.editing && r.diff_ui.draft.is_some() {
                later.push(Box::new(move |app| {
                    app.save_draft(tab, false);
                }));
            }
            if !typing {
                if esc && !r.diff_ui.editing {
                    r.ui.diff = None;
                }
                if s_key && can_stage {
                    let f = target.file.clone();
                    later.push(Box::new(move |app| app.act_quiet(tab, Action::Stage { paths: vec![f] }, true)));
                }
                if u_key && can_unstage {
                    let f = target.file.clone();
                    later.push(Box::new(move |app| app.act_quiet(tab, Action::Unstage { paths: vec![f] }, true)));
                }
            }
        }
        if r.diff_ui.editing && !r.diff_ui.saving && let Some(token)=r.diff_ui.token.as_deref()
            && r.diff_ui.disk_watch.changed(ui.ctx(), &r.path, &target.file,token) {
            ui.horizontal_wrapped(|ui|{
                ui.colored_label(REMOVED,tr!("diff-external-update"));
                if let Some(draft)=&r.diff_ui.draft && widgets::small(ui, widgets::Kind::Default, tr!("diff-copy-unsaved")).clicked() {
                    ui.ctx().copy_text(draft.clone());
                }
                if r.diff_ui.draft.is_none() && widgets::small(ui, widgets::Kind::Default, tr!("diff-reload-working")).clicked() {
                    r.diff_ui.editing=false;
                    later.push(Box::new(move|app|app.diff_changed(tab)));
                }
            });
        }
        // Body.
        let note = |ui: &mut Ui, text: &str, error: bool| {
            ui.add_space(crate::app::theme::space::LG);
            ui.horizontal(|ui| {
                ui.add_space(crate::app::theme::space::LG);
                ui.add(egui::Label::new(egui::RichText::new(text).size(text::BODY).color(if error { REMOVED } else { c.fg3 })).wrap());
            });
        };
        let Some(v) = v else {
            note(ui, tr!("diff-loading"), false);
            return;
        };
        if let Some(lfs) = &v.lfs {
            lfs_file_details(ui, tab, target, v, lfs, r.running.is_some(), later);
        }
        if v.too_large {
            binary_file_details(ui, tab, target, v, &mut r.diff_ui.allow_large, later);
            return;
        }
        if !r.diff_ui.file_view
            && let Some(mode_change) = lines.and_then(|lines| lines.iter().find(|line| is_mode_change(line)))
        {
            note(ui, &mode_change.text, false);
            if lines.is_some_and(|lines| lines.iter().all(|line| line.kind == DiffLineKind::Meta)) {
                return;
            }
        }
        if !r.diff_ui.file_view && mode == "hunk" && options.exact()
            && let Some([old, new]) = cache.and_then(|entry| entry.hunk_endings)
        {
            note(ui, &tr!("diff-hunk-only-line-endings", old = old.key(), new = new.key()), false);
        }
        if let Some(images) = cache.and_then(|c| c.images.as_ref()) {
            if v.lfs.is_none() {
                binary_file_details(ui, tab, target, v, &mut r.diff_ui.allow_large, later);
            }
            return image_diff(ui, tab, &key, images);
        }
        if v.binary {
            if v.lfs.is_none() {
                binary_file_details(ui, tab, target, v, &mut r.diff_ui.allow_large, later);
            }
            return;
        }
        let dark = c.dark;
        let actions = (can_stage || can_unstage || matches!(target.source, DiffSource::Commit(_))) && options.exact() && cache.is_some_and(|c| c.lines_options == options);
        let editing = r.diff_ui.editing && can_edit_locked && !self.update.installing();
        let generation = cache.map_or(0, |entry| entry.generation);
        // The gutter refers to Git's exact patch, never an unsaved draft or a filtered patch.
        if (r.diff_ui.file_view || (editing && mode != "hunk") || (mode == "split" && r.diff_ui.split_unsynced)) && r.diff_ui.draft.is_none()
            && (can_stage || can_unstage) && options.exact() && cache.is_some_and(|c| c.lines_options == options)
            && let (Some(lines), Some(text)) = (lines, v.new.as_deref())
            && !lines.first().is_some_and(|l| l.kind == DiffLineKind::Limit)
        {
            let mixed = can_stage && r.view.as_ref().is_some_and(|view| view.data.status.staged.iter().any(|entry| entry.path == target.file));
            r.diff_ui.git_gutter.prepare(ui, generation, options, &r.path, target, mixed, lines, text);
        } else {
            r.diff_ui.git_gutter = Default::default();
        }
        if r.diff_ui.file_view && r.diff_ui.md_preview && !editing && r.diff_ui.draft.is_none() && is_markdown(&target.file) {
            let text = v.new.as_deref().or(v.old.as_deref()).unwrap_or("");
            egui::ScrollArea::vertical().id_salt(("md_preview", &key)).auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin::same(crate::app::theme::space::LG as i8)).show(ui, |ui| {
                    if let Some(link) = super::markdown::show(ui, text, "") {
                        later.push(Box::new(move |app| app.open_url(&link)));
                    }
                });
            });
            return;
        }
        if (r.diff_ui.file_view || mode != "hunk") && r.diff_ui.inline_blame.enabled {
            if r.diff_ui.draft.is_some() {
                ui.label(tr!("diff-inline-blame-paused"));
            } else if let Some(text) = v.new.as_deref() {
                r.diff_ui.inline_blame.load(ui, generation, &r.path, target, r.history_ui.ignore_revs, text);
            }
        }
        if r.diff_ui.file_view {
            let prefs = self.file_editor_prefs(ui.ctx(), cache);
            let base = v.new.as_deref().or(v.old.as_deref()).unwrap_or("");
            let revision = (generation, r.diff_ui.draft.as_ref().map(|_| r.diff_ui.edits));
            let jump = r.diff_ui.outline.show(ui, &target.file, r.diff_ui.draft.as_deref().unwrap_or(base), revision);
            if let Some(line) = jump {
                r.diff_ui.go_to.reveal(line);
                r.diff_ui.folds.reveal(line);
            }
            let file = FileEditor { file: &target.file, base,
                generation, wrap, dark, prefs: &prefs, editable: editing, changed: &[], removed: &[], old_runs: &[], jump, scroll: None, spacers: false };
            file_editor(ui, &mut r.diff_ui, file);
            if let Some(lines) = lines && r.diff_ui.draft.is_none() {
                r.diff_ui.git_gutter.dispatch(tab, target, lines, later);
            }
            return;
        }
        if mode != "hunk" {
            if limited_hunk {
                ui.label(tr!("diff-this-diff-exceeded-the-hunk-limit"));
            }
            let Some(cache) = cache else { return };
            // The comparison is of the text shown: the edit in progress (by its revision) or the
            // file as read, so an edit or Cancel compares again.
            let edits = r.diff_ui.draft.is_some().then_some((r.diff_ui.editor, r.diff_ui.edits));
            let comparison = cache.current_comparison(matching, edits);
            if cache.comparing.is_none() && (comparison.is_none() || cache.hl.as_ref().is_none_or(|h| h.0 != dark)) {
                let wanted = (matching, edits, dark);
                let old = v.old.clone().unwrap_or_default();
                let new = r.diff_ui.draft.clone().unwrap_or_else(|| v.new.clone().unwrap_or_default());
                let (t, f) = (key.clone(), target.file.clone());
                later.push(Box::new(move |app| app.compare_later(tab, t, f, old, new, wanted)));
            }
            let empty = (dark, Vec::new(), Vec::new());
            let hl = cache.hl.as_ref().filter(|h| h.0 == dark).unwrap_or(&empty);
            let comparison_id = ui.scope_id().with(("cmp", &key));
            // Lines that differ only by CRLF and LF compare as unchanged; this says what changed.
            if let Some([old, new]) = comparison.and_then(|cmp| cmp.line_endings) {
                ui.horizontal(|ui| {
                    ui.add_space(crate::app::theme::space::SM);
                    ui.add(egui::Label::new(egui::RichText::new(tr!("diff-only-the-line-endings-changed", old = old.key(), new = new.key())).color(c.fg3)).wrap());
                });
            }
            // Panes that scroll on their own are the editor's two panes, read-only unless editing.
            if editing || mode == "split" && r.diff_ui.split_unsynced {
                let prefs = self.file_editor_prefs(ui.ctx(), Some(cache));
                let file = FileEditor { file: &target.file, base: v.new.as_deref().unwrap_or(""),
                    generation, wrap, dark, prefs: &prefs, editable: editing, changed: &[], removed: &[], old_runs: &[], jump: None, scroll: None, spacers: false };
                let previous = cache.comparison.as_ref().map(|(_, cmp)| cmp);
                edit_comparison(ui, comparison_id, mode, v.old.as_deref().unwrap_or(""), comparison, previous, hl, cache.unicode.as_ref(), file, &mut r.diff_ui, (next, prev), Some((v, matching)));
                if let Some(lines) = lines && r.diff_ui.draft.is_none() {
                    r.diff_ui.git_gutter.dispatch(tab, target, lines, later);
                }
                return;
            }
            if let Some(comparison) = comparison {
                let prefs = self.file_editor_prefs(ui.ctx(), Some(cache));
                let (original, reveal) = comparison_find(ui, &mut r.diff_ui, v, comparison, matching, generation);
                let draft_revision = r.diff_ui.draft.as_ref().map(|_| (r.diff_ui.editor, r.diff_ui.edits));
                let shown = r.diff_ui.draft.as_deref().or(v.new.as_deref()).unwrap_or("");
                let search = r.diff_ui.find.hit().map(|hit| ComparisonSearch { hit, original, reveal });
                let input = ComparisonSource {
                    characters: self.settings.flag("diffCharacters",false),
                    texts: [v.old.as_deref().unwrap_or(""), shown],
                    unicode: cache.unicode.as_ref(),
                    blame: r.diff_ui.inline_blame.lines(generation, draft_revision.is_some()),
                    collapse,
                };
                let mut menu = PartMenu { target, request: None };
                let parts = lines.filter(|_| actions && draft_revision.is_none()).map(|l| (l.as_slice(), &mut menu));
                compare_view(ui, comparison_id, (generation, matching), draft_revision, comparison, &prefs, mode == "split", wrap, hl, input, next, prev, &mut r.diff_ui.jump, search, parts);
                if let (Some(request), Some(lines)) = (menu.request, lines) {
                    later.push(Box::new(hunk_action(tab, target, options, request.op, request.hunk, request.lines, lines.to_vec())));
                    r.diff_ui.picked = None;
                }
                return;
            }
            return note(ui, tr!("diff-comparing"), false);
        }
        let Some(lines) = lines else { return note(ui, tr!("diff-loading-diff"), false) };
        if lines.is_empty() {
            r.diff_ui.patch_position = None;
            return note(ui, tr!("diff-no-text-changes-to-show"), false);
        }
        // Parts of a diff apply only when it shows every change, and they are of the lines shown.
        let shown_options = cache.map_or(options, |cache| cache.lines_options);
        let actions = (can_stage || can_unstage || matches!(target.source, DiffSource::Commit(_))) && shown_options.exact();
        let hunk_hl = cache.and_then(|c| c.hunk_hl.as_ref()).filter(|h| h.0 == dark).map(|h| &h.1);
        if hunk_hl.is_none() && cache.is_some_and(|c| c.highlighting != Some(dark)) && highlight::syntax_for(&target.file).is_some() {
            // Seed multiline state from the text before each hunk, within the preview limit.
            let seed = |text: Option<&str>| text.filter(|t| t.len() <= VIRTUAL_PREVIEW_THRESHOLD).unwrap_or("").to_owned();
            let (old_seed, new_seed) = (seed(v.old.as_deref()), seed(v.new.as_deref()));
            let (l, f, k) = (lines.clone(), target.file.clone(), key.clone());
            later.push(Box::new(move |app| {
                let Some(e) = app.diffs.get_mut(&(tab, k.clone())) else { return };
                e.highlighting = Some(dark);
                let colors = super::vs_themes::revision();
                let generation = e.generation;
                app.spawn(move || {
                    let hl = hunk_highlights(&f, &l, &old_seed, &new_seed, dark);
                    super::Msg::Apply(Box::new(move |app: &mut App| {
                        if let Some(e) = app.diffs.get_mut(&(tab, k)).filter(|e| e.generation == generation && e.lines_options == shown_options && e.highlighting == Some(dark) && colors == super::vs_themes::revision()) {
                            e.hunk_hl = Some((dark, hl));
                            e.highlighting = None;
                        }
                    }))
                });
            }));
        }
        self.hunk_view(ui, tab, r, target, generation, lines, shown_options, v.old.as_deref(), v.new.as_deref(), hunk_hl, actions, wrap, next, prev, later);
    }

    #[allow(clippy::too_many_arguments)]
    fn hunk_view(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, target: &DiffTarget, generation: u64, lines: &[DiffLine], options: DiffOptions, old_text: Option<&str>, new_text: Option<&str>, hl: Option<&HashMap<(usize, usize), Runs>>, actions: bool, wrap: bool, next: bool, prev: bool, later: &mut Vec<Later>) {
        let c = p();
        let (mut pre, hunks) = textdiff::split_hunks(lines);
        // The file header already shows this note in every diff mode.
        pre.retain(|line| !is_mode_change(line));
        let characters = self.settings.flag("diffCharacters", false);
        // Unchanged lines shown on request go into the hunks as shown, above a hunk's lines or
        // after the last hunk's. `hunks` stays as Git made it, for staging and line picking.
        let context = &mut r.diff_ui.hunk_context;
        // Option changes can replace the hunks without replacing the file versions.
        let context_key = egui::Id::NULL.with((generation, options)).value();
        if context.generation() != Some(context_key) {
            context.sync(context_key, new_text.filter(|new| old_text.is_some_and(|old|
                hunk_context::aligned(old, new, lines))));
        }
        let gaps = context.text.as_ref().and_then(|text| hunk_context::gaps(hunks.iter().map(|hunk| hunk.header.as_str()), text.len()));
        let mut offsets = vec![0; hunks.len()];
        let mut shown: Vec<std::borrow::Cow<'_, Hunk>> = hunks.iter().map(std::borrow::Cow::Borrowed).collect();
        let mut tail_hidden = 0;
        if let (Some(text), Some(numbered), Some((above, tail))) = (new_text, context.text.clone(), gaps.as_ref()) {
            for (hi, gap) in above.iter().enumerate() {
                if let Some(&count) = context.above.get(&hi).filter(|&&count| count > 0 && gap.len > 0) {
                    let mut lines = hunk_context::lines(text, &numbered, gap, gap.last(count));
                    offsets[hi] = lines.len();
                    lines.extend(hunks[hi].lines.iter().cloned());
                    shown[hi] = std::borrow::Cow::Owned(Hunk { header: hunks[hi].header.clone(), lines });
                }
            }
            let tail_shown = if context.tail > 0 && tail.len > 0 && let Some(last) = shown.last_mut() {
                let lines = hunk_context::lines(text, &numbered, tail, tail.first(context.tail));
                let count = lines.len();
                last.to_mut().lines.extend(lines);
                count
            } else {
                0
            };
            tail_hidden = tail.len - tail_shown;
            // The shown lines are coloured away from the window when they change.
            let wanted = (c.dark, context.ranges(above, tail), super::vs_themes::revision());
            if !wanted.1.is_empty()
                && text.len() <= VIRTUAL_PREVIEW_THRESHOLD
                && highlight::syntax_for(&target.file).is_some()
                && context.coloured.as_ref() != Some(&wanted)
                && context.colouring.as_ref() != Some(&wanted)
            {
                context.colouring = Some(wanted.clone());
                let (file, text, ui_key) = (target.file.clone(), text.to_owned(), r.diff_ui.key.clone());
                later.push(Box::new(move |app| app.spawn(move || {
                    let runs = hunk_context::colours(&file, &text, &wanted.1, wanted.0);
                    super::Msg::Apply(Box::new(move |app: &mut App| {
                        let Some(repo) = app.repo_mut(tab) else { return };
                        let context = &mut repo.diff_ui.hunk_context;
                        if repo.diff_ui.key == ui_key && context.generation() == Some(context_key) && wanted.2 == super::vs_themes::revision() {
                            if context.colouring.as_ref() == Some(&wanted) {
                                context.colouring = None;
                            }
                            context.runs = Arc::new(runs);
                            context.coloured = Some(wanted);
                        }
                    }))
                })));
            }
        }
        let revealed_runs = context.current_runs(c.dark, super::vs_themes::revision());
        let pairs: Vec<HashMap<usize, usize>> = shown.iter().map(|h| textdiff::replacement_lines(&h.lines)).collect();
        let font = FontId::monospace(text::CODE);
        let compose_emoji = super::fonts::use_emoji_font(ui.ctx());
        let id = ui.scope_id().with(("hunks", &r.diff_ui.key));
        let wrap_width = wrap.then(|| (ui.available_width() - GUTTER * 2.0 - 30.0).max(1.0));
        let measurement = wrap_width.map(|width| {
            let key = id.with("wrapped_hunk_rows");
            let revision = id.with((generation, options, width.to_bits(), ui.pixels_per_point().to_bits(), compose_emoji, &offsets, shown.last().map(|hunk| hunk.lines.len())));
            let cached = ui.data_mut(|data| data.get_temp::<(egui::Id, Arc<Vec<Vec<f32>>>)>(key));
            cached.filter(|(old, _)| *old == revision).map(|(_, tops)| tops).unwrap_or_else(|| {
                let tops = Arc::new(shown.iter().map(|hunk| hunk_row_tops(ui, &hunk.lines, &font, width, compose_emoji)).collect::<Vec<_>>());
                ui.data_mut(|data| data.insert_temp(key, (revision, tops.clone())));
                tops
            })
        });
        // Header, measured logical rows, and the gap to the next hunk.
        let row_bottom = |hi: usize| measurement.as_ref().map_or(shown[hi].lines.len() as f32 * LINE, |tops| {
            tops[hi].last().copied().unwrap_or(0.0)
        });
        let mut tops: Vec<f32> = Vec::with_capacity(hunks.len());
        let mut y = pre.len() as f32 * 26.0;
        for hi in 0..hunks.len() {
            tops.push(y);
            y += HUNK_HEAD + row_bottom(hi) + 8.0;
        }
        // A row after the last hunk shows more of the file below it.
        let tail_top = y;
        let total = y + if tail_hidden > 0 { HUNK_HEAD + 8.0 } else { 0.0 };
        let scroll_key = id.with("hunk_scroll_position");
        let cur = ui.data_mut(|data| data.get_temp::<f32>(scroll_key)).unwrap_or(0.0);
        let mut scroll = egui::ScrollArea::both().id_salt("hunk_scroll").auto_shrink([false, false]).content_margin(0);
        // Lines that moved, worked out once for each diff.
        let moves_key = id.with(("moved_lines", options));
        let moves = ui.data_mut(|data| data.get_temp::<(u64, Arc<textdiff::Moves>)>(moves_key)).filter(|(old, _)| *old == generation).map(|(_, moves)| moves).unwrap_or_else(|| {
            let moves = Arc::new(textdiff::moved_diff_lines(lines));
            ui.data_mut(|data| data.insert_temp(moves_key, (generation, moves.clone())));
            moves
        });
        // A moved block's label was clicked last frame: where its other place is.
        let moved_jump_key = id.with("moved_jump");
        let mut go_to = None;
        if let Some(y) = ui.data_mut(|data| data.remove_temp::<f32>(moved_jump_key)) {
            scroll = scroll.vertical_scroll_offset(y);
        } else if next {
            if let Some(t) = tops.iter().find(|t| **t > cur + 4.0) {
                scroll = scroll.vertical_scroll_offset(*t);
            }
        } else if prev && let Some(t) = tops.iter().rev().find(|t| **t < cur - 8.0) {
            scroll = scroll.vertical_scroll_offset(*t);
        } else if let Some(position) = r.diff_ui.patch_position.take()
            && let Some(index) = nearest_patch_hunk(&hunks, &target.source, position)
        {
            scroll = scroll.vertical_scroll_offset(tops[index]);
        }
        let mut chosen: Option<(HunkAction, usize, Option<Vec<usize>>)> = None;
        let mut pick: Option<(usize, usize, bool)> = None;
        // More unchanged lines: above a hunk, or after the last (`None`).
        let mut expand: Option<Option<usize>> = None;
        let picked = r.diff_ui.picked.clone();
        let expected: Arc<[DiffLine]> = lines.into();
        let longest = pre.iter().chain(shown.iter().flat_map(|h| &h.lines)).map(|l| l.text.len()).max().unwrap_or(0) as f32 * 7.3 + 140.0;
        let output = ui.push_id(id, |ui| {
            scroll.show_viewport(ui, |ui, viewport| {
                let width = if wrap { ui.available_width() } else { longest.max(ui.available_width()) };
                let (_, _) = ui.allocate_exact_size(vec2(width, total.max(viewport.height())), Sense::hover());
                let origin = ui.min_rect().min;
                let painter = ui.painter().clone();
                for (i, l) in pre.iter().enumerate() {
                    painter.text(origin + vec2(12.0, i as f32 * 26.0 + 13.0), Align2::LEFT_CENTER, &l.text, FontId::proportional(text::SMALL), c.fg3);
                }
                for (hi, h) in shown.iter().enumerate() {
                    let top = tops[hi];
                    let bottom = top + HUNK_HEAD + row_bottom(hi);
                    if bottom < viewport.top() || top > viewport.bottom() {
                        continue;
                    }
                    let mine: Vec<usize> = picked.as_ref().filter(|p| p.0 == hi).map(|p| p.1.clone()).unwrap_or_default();
                    let n = mine.len();
                    let lines_arg = (n > 0).then(|| mine.clone());
                    // The header stays at the top while its hunk scrolls under it.
                    let head_y = top.max(viewport.top().min(bottom - HUNK_HEAD));
                    let head = Rect::from_min_size(origin + vec2(viewport.left(), head_y), vec2(viewport.width(), HUNK_HEAD));
                    // Lines.
                    let body_top = top + HUNK_HEAD;
                    let measured = measurement.as_ref().map(|tops| &tops[hi]);
                    let screen_top = viewport.top() - body_top;
                    let screen_bottom = viewport.bottom() - body_top;
                    let onscreen = if let Some(tops) = measured {
                        visible_rows(tops, screen_top, screen_bottom)
                    } else {
                        let start = ((screen_top / LINE).floor() as usize).min(h.lines.len());
                        let end = ((screen_bottom / LINE).ceil() as usize).min(h.lines.len());
                        start..end.max(start)
                    };
                    let row_top = |li: usize| measured.map_or(li as f32 * LINE, |tops| tops[li]);
                    // The index in Git's hunk of a shown line, or `None` for an unchanged line shown on request.
                    let original = |li: usize| li.checked_sub(offsets[hi]).filter(|&o| o < hunks[hi].lines.len());
                    for li in onscreen {
                        let l = &h.lines[li];
                        let y = row_top(li);
                        let row = Rect::from_min_size(origin + vec2(0.0, body_top + y), vec2(width, row_top(li + 1) - y));
                        let change = matches!(l.kind, DiffLineKind::Added | DiffLineKind::Removed);
                        let on = original(li).is_some_and(|o| mine.contains(&o));
                        // Lines that moved show as moved on both sides rather than as removed and added.
                        let moved = match l.kind {
                            DiffLineKind::Removed => l.old_no.and_then(|n| moves.of_old(n - 1)),
                            DiffLineKind::Added => l.new_no.and_then(|n| moves.of_new(n - 1)),
                            _ => None,
                        };
                        let bg = match l.kind {
                            _ if moved.is_some() => c.link.gamma_multiply(0.18),
                            DiffLineKind::Added => GOOD.gamma_multiply(0.2),
                            DiffLineKind::Removed => BAD.gamma_multiply(0.2),
                            _ => Color32::TRANSPARENT,
                        };
                        painter.rect_filled(row, CornerRadius::ZERO, bg);
                        // Every row opens the hunk's menu; only changed lines can be picked.
                        let resp = ui.interact(row, ui.scope_id().with(("hl", hi, li)), Sense::click());
                        super::ctxmenu::attach(&resp, later, || hunk_menu(tab, target, actions, options, &expected, hi, &hunks[hi], &mine, original(li)));
                        if on {
                            painter.rect(row, CornerRadius::ZERO, ACCENT.gamma_multiply(0.25), Stroke::new(1.0, ACCENT), StrokeKind::Inside);
                        } else if change && actions && resp.hovered() {
                            painter.rect_filled(row, CornerRadius::ZERO, c.white(0.06));
                        }
                        if resp.clicked() && change && actions && let Some(o) = original(li) {
                            pick = Some((hi, o, ui.input(|i| i.modifiers.shift)));
                        }
                        let num = |n: Option<usize>| n.map(|n| n.to_string()).unwrap_or_default();
                        painter.text(pos2(row.left() + GUTTER - 8.0, row.top() + LINE / 2.0), Align2::RIGHT_CENTER, num(l.old_no), font.clone(), c.fg3);
                        painter.text(pos2(row.left() + GUTTER * 2.0 - 8.0, row.top() + LINE / 2.0), Align2::RIGHT_CENTER, num(l.new_no), font.clone(), c.fg3);
                        painter.line_segment([pos2(row.left() + GUTTER * 2.0, row.top()), pos2(row.left() + GUTTER * 2.0, row.bottom())], Stroke::new(1.0, c.white(0.05)));
                        let sign = match l.kind {
                            DiffLineKind::Added => "+",
                            DiffLineKind::Removed => "-",
                            _ => " ",
                        };
                        painter.text(pos2(row.left() + GUTTER * 2.0 + 8.0, row.top() + LINE / 2.0), Align2::LEFT_CENTER, sign, font.clone(), c.fg3);
                        let marks: Vec<(std::ops::Range<usize>, Color32)> = pairs[hi].get(&li).and_then(|o| textdiff::changed_words(&l.text, &h.lines[*o].text, characters)).map(|m| m.into_iter().map(|r| (r, if l.kind == DiffLineKind::Added { GOOD.gamma_multiply(0.45) } else { BAD.gamma_multiply(0.45) })).collect()).unwrap_or_default();
                        let base = if l.kind == DiffLineKind::Meta { c.fg3 } else { c.white(0.85) };
                        let runs = match original(li) {
                            Some(o) => hl.and_then(|h| h.get(&(hi, o))),
                            None => l.new_no.and_then(|n| revealed_runs.as_ref()?.get(&n)),
                        };
                        let mut job = highlight::job(&l.text, runs, base, font.clone(), &marks);
                        layout_hunk_line(&mut job, wrap_width, compose_emoji);
                        let g = ui.painter().layout_job(job);
                        let text_right = row.left() + GUTTER * 2.0 + 24.0 + g.size().x;
                        let text_top = if wrap { row.top() } else { row.center().y - g.size().y / 2.0 };
                        painter.with_clip_rect(row.intersect(ui.clip_rect())).galley(
                            pos2(row.left() + GUTTER * 2.0 + 20.0, text_top), g, c.fg,
                        );
                        // The first line of a moved block says where the block went or came from.
                        let old = l.kind == DiffLineKind::Removed;
                        if let Some(moved) = moved
                            && (if old { l.old_no } else { l.new_no }) == Some(if old { moved.old } else { moved.new } + 1)
                        {
                            let (label, line) = if old {
                                (tr!("diff-moved-to-line", line = moved.new + 1), (false, moved.new + 1))
                            } else {
                                (tr!("diff-moved-from-line", line = moved.old + 1), (true, moved.old + 1))
                            };
                            let galley = painter.layout_no_wrap(label.to_string(), FontId::proportional(text::CAPTION), c.link);
                            let right = row.right().min(ui.clip_rect().right()) - 6.0;
                            let pill = Rect::from_min_size(pos2(right - galley.size().x - 10.0, row.top() + (LINE - galley.size().y - 4.0) / 2.0), galley.size() + vec2(10.0, 4.0));
                            if pill.left() < text_right {
                                let marker = Rect::from_min_size(row.min, vec2(GUTTER * 2.0, LINE));
                                let marker = marker.translate(vec2(if old { GUTTER } else { 0.0 }, 0.0));
                                let marker = Rect::from_min_size(marker.min, vec2(GUTTER, LINE));
                                let response = ui.interact(marker, ui.scope_id().with(("moved", hi, li)), Sense::click());
                                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &label));
                                widgets::focus_ring(ui, &response, marker.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
                                let response = response.tip(label);
                                super::ctxmenu::attach(&response, later, || hunk_menu(tab, target, actions, options, &expected, hi, &hunks[hi], &mine, original(li)));
                                icons::paint(ui, Rect::from_center_size(marker.center(), Vec2::splat(14.0)), if line.1 < (if old { moved.old } else { moved.new }) + 1 { Icon::ArrowUp } else { Icon::ArrowDown }, 14.0, c.link);
                                if response.clicked() { go_to = Some(line); }
                                continue;
                            }
                            let response = ui.interact(pill, ui.scope_id().with(("moved", hi, li)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &label));
                            widgets::focus_ring(ui, &response, pill, CornerRadius::same(crate::app::theme::radius::SM));
                            super::ctxmenu::attach(&response, later, || hunk_menu(tab, target, actions, options, &expected, hi, &hunks[hi], &mine, original(li)));
                            painter.rect_filled(pill, CornerRadius::same(crate::app::theme::radius::SM), if response.hovered() { c.panel2 } else { c.panel });
                            painter.galley(pill.min + vec2(5.0, 2.0), galley, c.link);
                            if response.clicked() {
                                go_to = Some(line);
                            }
                        }
                    }
                    // Header (drawn after the lines so it covers them). Its menu is the hunk's; the
                    // buttons added after it take their own clicks.
                    let head_response = ui.interact(head, ui.scope_id().with(("hunk_head", hi)), Sense::click());
                    super::ctxmenu::attach(&head_response, later, || hunk_menu(tab, target, actions, options, &expected, hi, &hunks[hi], &mine, None));
                    painter.rect_filled(head, CornerRadius::ZERO, c.panel2);
                    painter.line_segment([head.left_top(), head.right_top()], Stroke::new(1.0, c.white(0.05)));
                    painter.line_segment([head.left_bottom(), head.right_bottom()], Stroke::new(1.0, c.white(0.05)));
                    let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(head.shrink2(vec2(12.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
                    bar.spacing_mut().item_spacing.x = crate::app::theme::space::XS;
                    if actions {
                        match &target.source {
                            DiffSource::Unstaged => {
                                let stage = if n > 0 { tr!("diff-stage-lines", count = n) } else { tr!("diff-stage-hunk").into() };
                                if widgets::button(&mut bar, Kind::Success, None, &stage, crate::app::theme::size::CONTROL_XS, true).clicked() {
                                    chosen = Some((HunkAction::Patch(PatchOp::Stage), hi, lines_arg.clone()));
                                }
                                let discard = if n > 0 { tr!("diff-discard-lines", count = n) } else { tr!("diff-discard-hunk").into() };
                                if widgets::button(&mut bar, Kind::Danger, None, &discard, crate::app::theme::size::CONTROL_XS, true).clicked() {
                                    chosen = Some((HunkAction::Patch(PatchOp::Discard), hi, lines_arg.clone()));
                                }
                                if !target.untracked && widgets::button(&mut bar, Kind::Default, None, if n > 0 { tr!("diff-stash-selected-lines") } else { tr!("diff-stash-hunk") }, crate::app::theme::size::CONTROL_XS, true).clicked() {
                                    chosen = Some((HunkAction::Stash, hi, lines_arg.clone()));
                                }
                            }
                            DiffSource::Staged => {
                                let unstage = if n > 0 { tr!("diff-unstage-lines", count = n) } else { tr!("diff-unstage-hunk").into() };
                                if widgets::button(&mut bar, Kind::Default, None, &unstage, crate::app::theme::size::CONTROL_XS, true).clicked() {
                                    chosen = Some((HunkAction::Patch(PatchOp::Unstage), hi, lines_arg.clone()));
                                }
                            }
                            DiffSource::Commit(_) => {
                                let label = if n > 0 { tr!("diff-revert-lines-in-working-tree", count = n) } else { tr!("diff-revert-hunk-in-working-tree").into() };
                                if widgets::button(&mut bar, Kind::Default, None, &label, crate::app::theme::size::CONTROL_XS, true).tip(tr!("diff-apply-the-inverse-of-this-hunk")).clicked() {
                                    chosen = Some((HunkAction::Revert, hi, lines_arg.clone()));
                                }
                            }
                            _ => {}
                        }
                    }
                    let hidden = gaps.as_ref().and_then(|(above, _)| above.get(hi)).map_or(0, |gap| gap.len - offsets[hi]);
                    if hidden > 0 && widgets::icon_button(&mut bar, Icon::ArrowUpFromLine, 14.0, &tr!("diff-show-unchanged-lines-above", count = hidden.min(hunk_context::STEP))).clicked() {
                        expand = Some(Some(hi));
                    }
                    let room = bar.available_width();
                    let g = widgets::fit(ui, &h.header, FontId::monospace(text::CODE_SM), c.fg2, room);
                    painter.galley(pos2(head.left() + 12.0, head.center().y - g.size().y / 2.0), g, c.fg2);
                }
                if tail_hidden > 0 {
                    let row = Rect::from_min_size(origin + vec2(viewport.left() + 12.0, tail_top), vec2(viewport.width() - 24.0, HUNK_HEAD));
                    let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)));
                    let label = tr!("diff-show-unchanged-lines-below", count = tail_hidden.min(hunk_context::STEP));
                    if widgets::button(&mut bar, Kind::Default, Some(Icon::ArrowDownToLine), &label, crate::app::theme::size::CONTROL_XS, true).clicked() {
                        expand = Some(None);
                    }
                }
            })
        }).inner;
        match expand {
            Some(Some(hi)) => *r.diff_ui.hunk_context.above.entry(hi).or_default() += hunk_context::STEP,
            Some(None) => r.diff_ui.hunk_context.tail += hunk_context::STEP,
            None => {}
        }
        ui.data_mut(|data| data.insert_temp(scroll_key, output.state.clamped_offset().y));
        // Scroll to the moved block's other place, a few lines down from the top.
        if let Some((original, number)) = go_to {
            let place = hunks.iter().enumerate().find_map(|(hi, hunk)| {
                hunk.lines.iter().position(|line| if original { line.old_no == Some(number) && line.kind == DiffLineKind::Removed } else { line.new_no == Some(number) && line.kind == DiffLineKind::Added }).map(|li| (hi, li))
            });
            if let Some((hi, li)) = place {
                let li = li + offsets[hi];
                let row = measurement.as_ref().map_or(li as f32 * LINE, |tops| tops[hi][li]);
                ui.data_mut(|data| data.insert_temp(moved_jump_key, (tops[hi] + row - LINE * 3.0).max(0.0)));
                ui.ctx().request_repaint();
            }
        }
        // Line picking: a click picks or drops a line, Shift+click a range from the last one.
        if let Some((hi, li, shift)) = pick {
            let h: &Hunk = &hunks[hi];
            r.diff_ui.picked = match r.diff_ui.picked.take() {
                Some((ph, mut ls, anchor)) if ph == hi => {
                    if shift {
                        let (a, b) = (anchor.min(li), anchor.max(li));
                        Some((hi, (a..=b).filter(|k| matches!(h.lines[*k].kind, DiffLineKind::Added | DiffLineKind::Removed)).collect(), anchor))
                    } else {
                        if let Some(pos) = ls.iter().position(|x| *x == li) {
                            ls.remove(pos);
                        } else {
                            ls.push(li);
                        }
                        (!ls.is_empty()).then_some((hi, ls, li))
                    }
                }
                _ => Some((hi, vec![li], li)),
            };
        }
        if let Some((action, hunk, picked_lines)) = chosen {
            r.diff_ui.picked = None;
            later.push(Box::new(hunk_action(tab, target, options, action, hunk, picked_lines, expected.to_vec())));
        }
    }
}

/// What a hunk's buttons and menu do with its lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum HunkAction {
    Patch(PatchOp),
    Stash,
    Revert,
}

/// Run `action` on hunk `hunk` of the diff `expected` (the picked `lines` of it, or the whole
/// hunk). Discarding asks first. Each action checks that the diff is still `expected`.
fn hunk_action(tab: u64, target: &DiffTarget, options: DiffOptions, action: HunkAction, hunk: usize, lines: Option<Vec<usize>>, expected: Vec<DiffLine>) -> impl FnOnce(&mut App) + 'static {
    let target = target.clone();
    move |app: &mut App| {
        if let Some(r) = app.repo_mut(tab) {
            r.diff_ui.picked = None;
        }
        match action {
            HunkAction::Patch(op) => {
                let discard = op == PatchOp::Discard;
                let title = match &lines {
                    Some(picked) if discard => tr!("diff-discard-lines-confirm", count = picked.len()),
                    _ => tr!("diff-discard-this-hunk").into(),
                };
                let action = Action::Patch { options, file: target.file, untracked: target.untracked, op, hunk, lines, expected };
                if discard {
                    app.confirm_act(tab, &title, tr!("diff-these-changes-are-removed-from-the"), tr!("diff-discard"), action);
                } else {
                    app.act_quiet(tab, action, true);
                }
            }
            HunkAction::Stash => app.act(tab, Action::StashHunk { options, file: target.file, hunk, lines, expected }),
            HunkAction::Revert => {
                if let DiffSource::Commit(sha) = target.source {
                    app.act(tab, Action::RevertHunk { options, sha, parent: target.parent, file: target.file, hunk, lines });
                }
            }
        }
    }
}

fn changed(line: &DiffLine) -> bool {
    matches!(line.kind, DiffLineKind::Added | DiffLineKind::Removed)
}

/// A hunk as unified diff text: its header and its lines with their `+`, `-` or space.
fn hunk_text(hunk: &Hunk) -> String {
    let mut text = String::with_capacity(hunk.header.len() + 1 + hunk.lines.iter().map(|line| line.text.len() + 2).sum::<usize>());
    text.push_str(&hunk.header);
    for line in &hunk.lines {
        text.push('\n');
        match line.kind {
            DiffLineKind::Added => text.push('+'),
            DiffLineKind::Removed => text.push('-'),
            DiffLineKind::Context => text.push(' '),
            _ => {}
        }
        text.push_str(&line.text);
    }
    text
}

/// The right-click menu of hunk `index` in the hunk view, opened on its line `clicked` or on its
/// header. The line actions take the lines picked in this hunk, or else the clicked changed line;
/// the hunk actions take the whole hunk. `actions` is false where the diff can't be changed.
#[allow(clippy::too_many_arguments)]
fn hunk_menu(tab: u64, target: &DiffTarget, actions: bool, options: DiffOptions, expected: &Arc<[DiffLine]>, index: usize, hunk: &Hunk, picked: &[usize], clicked: Option<usize>) -> Vec<super::ctxmenu::Entry> {
    use super::ctxmenu::{Entry, danger, item};
    let chosen: Option<Vec<usize>> = if picked.is_empty() {
        clicked.filter(|&line| hunk.lines.get(line).is_some_and(changed)).map(|line| vec![line])
    } else {
        Some(picked.to_vec())
    };
    let count = chosen.as_ref().map_or(0, Vec::len);
    let run = |action: HunkAction, lines: Option<Vec<usize>>| hunk_action(tab, target, options, action, index, lines, expected.to_vec());
    let mut entries = Vec::new();
    if actions {
        match &target.source {
            DiffSource::Unstaged => {
                if let Some(lines) = &chosen {
                    entries.push(item(tr!("diff-stage-lines", count = count), run(HunkAction::Patch(PatchOp::Stage), Some(lines.clone()))));
                }
                entries.push(item(tr!("diff-stage-hunk"), run(HunkAction::Patch(PatchOp::Stage), None)));
                if !target.untracked {
                    if let Some(lines) = &chosen {
                        entries.push(item(tr!("diff-stash-lines", count = count), run(HunkAction::Stash, Some(lines.clone()))));
                    }
                    entries.push(item(tr!("diff-stash-hunk"), run(HunkAction::Stash, None)));
                }
                entries.push(Entry::Separator);
                if let Some(lines) = &chosen {
                    entries.push(danger(tr!("diff-discard-lines", count = count), run(HunkAction::Patch(PatchOp::Discard), Some(lines.clone()))));
                }
                entries.push(danger(tr!("diff-discard-hunk"), run(HunkAction::Patch(PatchOp::Discard), None)));
            }
            DiffSource::Staged => {
                if let Some(lines) = &chosen {
                    entries.push(item(tr!("diff-unstage-lines", count = count), run(HunkAction::Patch(PatchOp::Unstage), Some(lines.clone()))));
                }
                entries.push(item(tr!("diff-unstage-hunk"), run(HunkAction::Patch(PatchOp::Unstage), None)));
            }
            DiffSource::Commit(_) => {
                if let Some(lines) = &chosen {
                    entries.push(item(tr!("diff-revert-lines-in-working-tree", count = count), run(HunkAction::Revert, Some(lines.clone()))));
                }
                entries.push(item(tr!("diff-revert-hunk-in-working-tree"), run(HunkAction::Revert, None)));
            }
            DiffSource::Range(..) => {}
        }
        let changes: Vec<usize> = (0..hunk.lines.len()).filter(|&line| changed(&hunk.lines[line])).collect();
        let pickable = !matches!(target.source, DiffSource::Range(..));
        if pickable && !changes.is_empty() {
            entries.push(Entry::Separator);
            if changes.len() != picked.len() {
                let first = changes[0];
                entries.push(item(tr!("diff-select-all-changes-in-hunk"), move |app: &mut App| {
                    if let Some(r) = app.repo_mut(tab) {
                        r.diff_ui.picked = Some((index, changes, first));
                    }
                }));
            }
            if !picked.is_empty() {
                entries.push(item(tr!("diff-clear-line-selection"), move |app: &mut App| {
                    if let Some(r) = app.repo_mut(tab) {
                        r.diff_ui.picked = None;
                    }
                }));
            }
        }
    }
    entries.push(Entry::Separator);
    if let Some(mut lines) = chosen {
        lines.sort_unstable();
        let text = lines.iter().filter_map(|&line| hunk.lines.get(line)).map(|line| line.text.as_str()).collect::<Vec<_>>().join("\n");
        entries.push(item(tr!("diff-copy-lines", count = count), move |app: &mut App| app.ctx.copy_text(text)));
    }
    let text = hunk_text(hunk);
    entries.push(item(tr!("diff-copy-hunk"), move |app: &mut App| app.ctx.copy_text(text)));
    entries
}

/// The diff options: which whitespace changes show, how lines are matched and how many
/// unchanged lines surround each change. They apply to every diff view.
fn diff_options_menu(ui: &mut Ui, options: DiffOptions, mut characters:bool, later: &mut Vec<Later>) {
    use super::ctxmenu::check_row;
    ui.set_min_width(220.0);
    if check_row(ui, tr!("diff-character-marks"), Some(characters), false).clicked() {
        characters = !characters;
        later.push(Box::new(move|app|app.settings.set("diffCharacters",characters)));
    }
    ui.separator();
    widgets::menu_heading(ui, tr!("diff-whitespace"));
    for (whitespace, label) in [
        (Whitespace::Exact, tr!("diff-show-all-whitespace-changes")),
        (Whitespace::LineEnd, tr!("diff-ignore-whitespace-at-line-ends")),
        (Whitespace::Amount, tr!("diff-ignore-changes-in-indentation-and-spacing")),
        (Whitespace::BlankLines, tr!("diff-ignore-blank-lines")),
        (Whitespace::All, tr!("diff-ignore-all-whitespace")),
    ] {
        if check_row(ui, label, Some(options.whitespace == whitespace), true).clicked() {
            later.push(Box::new(move |app| app.settings.set("diffWhitespace", whitespace)));
        }
    }
    ui.separator();
    widgets::menu_heading(ui, tr!("diff-line-matching"));
    for (algorithm, label) in [
        (DiffAlgorithm::Configured, tr!("diff-algorithm-git-default")),
        (DiffAlgorithm::Myers, tr!("diff-algorithm-myers")),
        (DiffAlgorithm::Minimal, tr!("diff-algorithm-minimal")),
        (DiffAlgorithm::Patience, tr!("diff-algorithm-patience")),
        (DiffAlgorithm::Histogram, tr!("diff-algorithm-histogram")),
    ] {
        if check_row(ui, label, Some(options.algorithm == algorithm), true).clicked() {
            later.push(Box::new(move |app| app.settings.set("diffAlgorithm", algorithm)));
        }
    }
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(tr!("diff-context-lines"));
        // A drag keeps its number here and reads the diff again once, when it ends.
        let dragging = ui.scope_id().with("diff_context_drag");
        let mut context = ui.data(|data| data.get_temp::<u32>(dragging)).unwrap_or(options.context);
        let field = ui.add(egui::DragValue::new(&mut context).range(DiffOptions::MIN_CONTEXT..=DiffOptions::MAX_CONTEXT));
        if field.dragged() {
            ui.data_mut(|data| data.insert_temp(dragging, context));
        } else if field.changed() || field.drag_stopped() {
            ui.data_mut(|data| data.remove::<u32>(dragging));
            if context != options.context {
                later.push(Box::new(move |app| app.settings.set("diffContext", context)));
            }
        }
    });
    if (characters || options != DiffOptions::default()) && ui.button(tr!("diff-reset-diff-options")).clicked() {
        later.push(Box::new(|app| {
            for key in ["diffCharacters", "diffWhitespace", "diffAlgorithm", "diffContext", "ignoreWhitespace"] {
                app.settings.clear(key);
            }
        }));
    }
}

// The worktree stays fixed while staging, and HEAD stays fixed while unstaging.
fn patch_line(line: &DiffLine, source: &DiffSource) -> Option<usize> {
    if *source == DiffSource::Staged { line.old_no } else { line.new_no }
}

pub(super) fn patch_position(source: &DiffSource, expected: &[DiffLine], hunk: usize, picked: Option<&[usize]>) -> Option<usize> {
    let (_, hunks) = textdiff::split_hunks(expected);
    let lines = &hunks.get(hunk)?.lines;
    let position = picked.and_then(|indices| {
        indices.iter().filter_map(|&i| lines.get(i).and_then(|line| patch_line(line, source))).min()
    });
    position.or_else(|| lines.iter().filter(|line| matches!(line.kind, DiffLineKind::Added | DiffLineKind::Removed))
        .find_map(|line| patch_line(line, source)))
        .or_else(|| lines.iter().find_map(|line| patch_line(line, source)))
}

fn nearest_patch_hunk(hunks: &[Hunk], source: &DiffSource, position: usize) -> Option<usize> {
    hunks.iter().enumerate().filter_map(|(index, hunk)| {
        let distance = hunk.lines.iter()
            .filter_map(|line| patch_line(line, source))
            .map(|line| line.abs_diff(position))
            .min()?;
        Some((distance, index))
    }).min().map(|(_, index)| index)
}

#[cfg(test)]
mod hunk_menu_tests {
    use super::*;
    use super::super::ctxmenu::Entry;

    fn line(kind: DiffLineKind, text: &str) -> DiffLine {
        DiffLine { kind, old_no: Some(1), new_no: Some(1), text: text.into() }
    }

    fn hunk() -> Hunk {
        Hunk { header: "@@ -1,3 +1,3 @@ fn main".into(), lines: vec![
            line(DiffLineKind::Context, "a"),
            line(DiffLineKind::Removed, "b"),
            line(DiffLineKind::Added, "B"),
            line(DiffLineKind::Meta, "\\ No newline at end of file"),
        ] }
    }

    fn labels(source: DiffSource, untracked: bool, picked: &[usize], clicked: Option<usize>) -> Vec<String> {
        let target = DiffTarget { source, file: "f.txt".into(), untracked, parent: None };
        let expected: Arc<[DiffLine]> = Vec::new().into();
        hunk_menu(1, &target, true, Default::default(), &expected, 0, &hunk(), picked, clicked).into_iter().filter_map(|entry| match entry {
            Entry::Item { label, .. } => Some(label),
            _ => None,
        }).collect()
    }

    #[test]
    fn the_hunk_menu_offers_the_actions_of_each_diff_source() {
        assert_eq!(labels(DiffSource::Unstaged, false, &[], Some(1)), [
            tr!("diff-stage-lines", count = 1), tr!("diff-stage-hunk").into(),
            tr!("diff-stash-lines", count = 1), tr!("diff-stash-hunk").into(),
            tr!("diff-discard-lines", count = 1), tr!("diff-discard-hunk").into(),
            tr!("diff-select-all-changes-in-hunk").into(),
            tr!("diff-copy-lines", count = 1), tr!("diff-copy-hunk").into(),
        ]);
        // An untracked file can't be stashed line by line.
        assert!(!labels(DiffSource::Unstaged, true, &[], Some(1)).iter().any(|label| label == tr!("diff-stash-hunk")));
        assert_eq!(labels(DiffSource::Staged, false, &[], None), [
            tr!("diff-unstage-hunk").into(), tr!("diff-select-all-changes-in-hunk").into(), tr!("diff-copy-hunk").into(),
        ] as [String; 3]);
        assert_eq!(labels(DiffSource::Commit("abc".into()), false, &[], Some(2))[..2], [
            tr!("diff-revert-lines-in-working-tree", count = 1), tr!("diff-revert-hunk-in-working-tree").into(),
        ]);
        // A comparison of two points can only be copied.
        assert_eq!(labels(DiffSource::Range("a".into(), "b".into()), false, &[], None), [String::from(tr!("diff-copy-hunk"))]);
    }

    #[test]
    fn the_hunk_menu_acts_on_picked_lines_before_the_clicked_one() {
        // A context line offers only the hunk; picked lines win over the clicked line.
        let on_context = labels(DiffSource::Unstaged, false, &[], Some(0));
        assert_eq!(on_context[0], tr!("diff-stage-hunk"));
        let picked = labels(DiffSource::Unstaged, false, &[1, 2], Some(0));
        assert_eq!(picked[0], tr!("diff-stage-lines", count = 2));
        // Everything is picked already: no Select All, but Clear.
        assert!(!picked.iter().any(|label| label == tr!("diff-select-all-changes-in-hunk")));
        assert!(picked.iter().any(|label| label == tr!("diff-clear-line-selection")));
    }

    #[test]
    fn a_copied_hunk_is_unified_diff_text() {
        assert_eq!(hunk_text(&hunk()), "@@ -1,3 +1,3 @@ fn main\n a\n-b\n+B\n\\ No newline at end of file");
    }
}

#[cfg(test)]
#[test]
fn diff_options_read_the_toolbar_choices_and_the_former_switch() {
    let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    assert_eq!(app.diff_options(), DiffOptions::default());
    // Ignore Whitespace, switched on before the options existed, still applies.
    app.settings.set("ignoreWhitespace", true);
    assert_eq!(app.diff_options().whitespace, Whitespace::All);
    app.settings.set("diffWhitespace", Whitespace::LineEnd);
    app.settings.set("diffAlgorithm", DiffAlgorithm::Histogram);
    app.settings.set("diffContext", 7);
    assert_eq!(app.diff_options(), DiffOptions { whitespace: Whitespace::LineEnd, algorithm: DiffAlgorithm::Histogram, context: 7 });
    // A number out of range, saved by hand, is brought within it.
    app.settings.set("diffContext", 0);
    assert_eq!(app.diff_options().context, DiffOptions::MIN_CONTEXT);
    app.settings.set("diffContext", 100_000);
    assert_eq!(app.diff_options().context, DiffOptions::MAX_CONTEXT);
}

#[cfg(test)]
#[test]
fn partial_patch_uses_the_side_whose_lines_did_not_move() {
    let line = |kind, old_no, new_no| DiffLine { kind, old_no, new_no, text: String::new() };
    let original = vec![
        line(DiffLineKind::Hunk, None, None),
        line(DiffLineKind::Context, Some(200), Some(100)),
        line(DiffLineKind::Removed, Some(201), None),
        line(DiffLineKind::Added, None, Some(101)),
    ];
    let remaining = [
        Hunk { header: String::new(), lines: vec![line(DiffLineKind::Context, Some(198), Some(19))] },
        Hunk { header: String::new(), lines: vec![line(DiffLineKind::Context, Some(520), Some(105))] },
    ];
    let staged = patch_position(&DiffSource::Staged, &original, 0, Some(&[1])).unwrap();
    let unstaged = patch_position(&DiffSource::Unstaged, &original, 0, Some(&[2])).unwrap();
    assert_eq!((staged, unstaged), (201, 101));
    assert_eq!(nearest_patch_hunk(&remaining, &DiffSource::Staged, staged), Some(0));
    assert_eq!(nearest_patch_hunk(&remaining, &DiffSource::Unstaged, unstaged), Some(1));
}

#[cfg(test)]
#[test]
fn headless_moved_jump_respects_expanded_hunk_context() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx.clone());
    let app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let moved = "fn this_function_has_moved() {}";
    let between: String = (1..=40).map(|n| format!("line {n}\n")).collect();
    let old_text = format!("{moved}\n{between}end\n");
    let new_text = format!("{between}{moved}\nend\n");
    let line = |kind, old_no, new_no, text: &str| DiffLine { kind, old_no, new_no, text: text.into() };
    let lines = vec![
        line(DiffLineKind::Hunk, None, None, "@@ -1,2 +1 @@"),
        line(DiffLineKind::Removed, Some(1), None, moved),
        line(DiffLineKind::Context, Some(2), Some(1), "line 1"),
        line(DiffLineKind::Hunk, None, None, "@@ -41,2 +40,3 @@"),
        line(DiffLineKind::Context, Some(41), Some(40), "line 40"),
        line(DiffLineKind::Added, None, Some(41), moved),
        line(DiffLineKind::Context, Some(42), Some(42), "end"),
    ];
    let target = DiffTarget { source: DiffSource::Unstaged, file: "notes.txt".into(), untracked: false, parent: None };
    let mut repo = RepoTab::new("/fixture");
    repo.diff_ui.key = diff_key(&target, false);
    let render = |repo: &mut RepoTab, events: Vec<Event>| {
        let mut later = Vec::new();
        let mut output = ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 200.0))), events, ..Default::default() }, |ui| {
            app.hunk_view(ui, 1, repo, &target, 7, &lines, DiffOptions::default(), Some(&old_text), Some(&new_text), None, true, false, false, false, &mut later);
        });
        output.textures_delta.clear();
        assert!(later.is_empty(), "plain text needs no colouring");
        output.shapes.into_iter().filter_map(|shape| match shape.shape {
            egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.visual_bounding_rect().center())),
            _ => None,
        }).collect::<Vec<_>>()
    };
    let find = |texts: &[(String, egui::Pos2)], wanted: &str| texts.iter().find(|(text, _)| text == wanted).map(|(_, at)| *at);
    let click = |at| vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }];

    render(&mut repo, vec![]);
    repo.diff_ui.hunk_context.above.insert(1, 20);
    let texts = render(&mut repo, vec![]);
    let jump = find(&texts, &tr!("diff-moved-to-line", line = 41)).expect("source label");
    render(&mut repo, click(jump));
    assert!(repo.diff_ui.picked.is_none());
    let texts = render(&mut repo, vec![]);
    assert!(find(&texts, &tr!("diff-moved-from-line", line = 1)).is_some(), "{texts:?}");
    render(&mut repo, click(find(&texts, moved).unwrap()));
    assert_eq!(repo.diff_ui.picked.as_ref().map(|(hi, rows, _)| (*hi, rows.clone())), Some((1, vec![1])));
}

#[cfg(test)]
#[test]
fn headless_hunk_view_shows_unchanged_lines_on_request_and_still_picks_git_lines() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx.clone());
    let app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let new_text: String = (1..=60).map(|n| if n == 30 { "line thirty\n".to_owned() } else { format!("line {n}\n") }).collect();
    let line = |kind, old_no: Option<usize>, new_no: Option<usize>, text: &str| DiffLine { kind, old_no, new_no, text: text.into() };
    let mode = tr!("core-system-file-mode-changed", old = "100644", new = "100755");
    let mut lines = vec![
        line(DiffLineKind::Meta, None, None, &mode),
        line(DiffLineKind::Meta, None, None, "other metadata"),
        line(DiffLineKind::Hunk, None, None, "@@ -27,7 +27,7 @@"),
    ];
    for n in 27..30 {
        lines.push(line(DiffLineKind::Context, Some(n), Some(n), &format!("line {n}")));
    }
    lines.push(line(DiffLineKind::Removed, Some(30), None, "line 30"));
    lines.push(line(DiffLineKind::Added, None, Some(30), "line thirty"));
    for n in 31..34 {
        lines.push(line(DiffLineKind::Context, Some(n), Some(n), &format!("line {n}")));
    }
    let target = DiffTarget { source: DiffSource::Unstaged, file: "notes.txt".into(), untracked: false, parent: None };
    let old_text = new_text.replace("line thirty", "line 30");
    let mut repo = RepoTab::new("/fixture");
    repo.diff_ui.key = diff_key(&target, false);
    let render = |repo: &mut RepoTab, events: Vec<Event>| {
        let mut later = Vec::new();
        let mut output = ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 1400.0))), events, ..Default::default() }, |ui| {
            app.hunk_view(ui, 1, repo, &target, 7, &lines, DiffOptions::default(), Some(&old_text), Some(&new_text), None, true, false, false, false, &mut later);
        });
        output.textures_delta.clear();
        assert!(later.is_empty(), "plain text needs no colouring");
        output.shapes.into_iter().filter_map(|shape| match shape.shape {
            egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.visual_bounding_rect().center())),
            _ => None,
        }).collect::<Vec<_>>()
    };
    let find = |texts: &[(String, egui::Pos2)], wanted: &str| texts.iter().find(|(text, _)| text == wanted).map(|(_, at)| *at);
    let click = |at| vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }];

    let texts = render(&mut repo, vec![]);
    assert!(find(&texts, &mode).is_none(), "the file header already shows the mode change");
    assert!(find(&texts, "other metadata").is_some());
    assert!(find(&texts, "line 26").is_none() && find(&texts, "line 34").is_none(), "only Git's lines at first");
    assert!(hunk_context::aligned(&old_text, &new_text, &lines));
    assert_eq!(repo.diff_ui.hunk_context.text.as_ref().map(|t|t.len()), Some(60));
    let more = find(&texts, &tr!("diff-show-unchanged-lines-below", count = 20)).unwrap_or_else(||panic!("more after the last hunk: {texts:?}"));
    // After the last hunk, then above the hunk: the text comes from the new version.
    render(&mut repo, click(more));
    repo.diff_ui.hunk_context.above.insert(0, 20);
    let texts = render(&mut repo, vec![]);
    for shown in ["line 7", "line 26", "line 34", "line 53"] {
        assert!(find(&texts, shown).is_some(), "{shown} is shown");
    }
    assert!(find(&texts, "line 6").is_none() && find(&texts, "line 54").is_none());
    assert!(find(&texts, &tr!("diff-show-unchanged-lines-below", count = 7)).is_some(), "seven lines remain after line 53");
    assert!(find(&texts, "line 7").unwrap().y < find(&texts, "line 27").unwrap().y);
    // Old and new numbers of a shown line: the change kept the count, so they're the same.
    assert!(find(&texts, "53").is_some());
    // Picking a changed line still names its place in Git's hunk.
    render(&mut repo, click(find(&texts, "line thirty").unwrap()));
    assert_eq!(repo.diff_ui.picked.as_ref().map(|(hunk, lines, _)| (*hunk, lines.clone())), Some((0, vec![4])));
    // A shown unchanged line can't be picked.
    render(&mut repo, click(find(&texts, "line 20").unwrap()));
    assert_eq!(repo.diff_ui.picked.as_ref().map(|(_, lines, _)| lines.clone()), Some(vec![4]));
    // A new diff shows only Git's lines again.
    repo.diff_ui.hunk_context.sync(8, Some(&new_text));
    assert!(repo.diff_ui.hunk_context.above.is_empty() && repo.diff_ui.hunk_context.tail == 0);
}

#[cfg(test)]
#[test]
fn hunk_highlights_seed_multiline_comments() {
    let line = |kind: DiffLineKind, old_no: Option<usize>, new_no: Option<usize>, text: &str| DiffLine { kind, old_no, new_no, text: text.into() };
    let old = "/* start\nstill open\ncloses here */\nlet a = 1;\n";
    let new = "/* start\nstill open\ncloses here */\nlet a = 2;\n";
    let lines = vec![
        line(DiffLineKind::Hunk, None, None, "@@ -3,2 +3,2 @@"),
        line(DiffLineKind::Context, Some(3), Some(3), "closes here */"),
        line(DiffLineKind::Removed, Some(4), None, "let a = 1;"),
        line(DiffLineKind::Added, None, Some(4), "let a = 2;"),
    ];
    let hl = hunk_highlights("a.rs", &lines, old, new, true);
    let comment = Color32::from_rgb(0x6a, 0x99, 0x55);
    assert_eq!(hl[&(0, 0)].first().map(|(color, _)| *color), Some(comment), "the hunk starts inside a block comment");
    assert_ne!(hl[&(0, 1)].first().map(|(color, _)| *color), Some(comment), "the comment closes before the change");
}

/// Colours for the hunk view: old and new lines each carry their own state through a hunk, seeded
/// from the full texts so multiline constructs that start before a hunk keep their scope.
fn hunk_highlights(file: &str, lines: &[DiffLine], old_text: &str, new_text: &str, dark: bool) -> HashMap<(usize, usize), Runs> {
    let mut out = HashMap::new();
    let Some(syntax) = highlight::syntax_for(file) else { return out };
    if lines.len() > highlight::LINE_LIMIT {
        return out;
    }
    let (_, hunks) = textdiff::split_hunks(lines);
    let selected = super::vs_themes::syntax();
    let (mut old, mut new) = (highlight::Lines::new(syntax, dark, selected.as_deref()), highlight::Lines::new(syntax, dark, selected.as_deref()));
    let (mut old_cursor, mut new_cursor) = (0usize, 0usize);
    for (hi, h) in hunks.iter().enumerate() {
        let start = |side: fn(&DiffLine) -> Option<usize>| h.lines.iter().filter_map(side).min();
        if let Some(start) = start(|l| l.old_no) {
            let to = start.saturating_sub(1);
            old.advance(old_text, old_cursor, to);
            old_cursor = old_cursor.max(to);
        }
        if let Some(start) = start(|l| l.new_no) {
            let to = start.saturating_sub(1);
            new.advance(new_text, new_cursor, to);
            new_cursor = new_cursor.max(to);
        }
        for (li, l) in h.lines.iter().enumerate() {
            let runs = match l.kind {
                DiffLineKind::Added => new.line(&l.text),
                DiffLineKind::Removed => old.line(&l.text),
                DiffLineKind::Context => {
                    let _ = old.line(&l.text);
                    new.line(&l.text)
                }
                _ => continue,
            };
            out.insert((hi, li), runs);
        }
        old_cursor = h.lines.iter().filter_map(|l| l.old_no).max().map_or(old_cursor, |last| old_cursor.max(last));
        new_cursor = h.lines.iter().filter_map(|l| l.new_no).max().map_or(new_cursor, |last| new_cursor.max(last));
    }
    out
}

fn layout_hunk_line(job: &mut egui::text::LayoutJob, wrap_width: Option<f32>, compose_emoji: bool) {
    if let Some(width) = wrap_width {
        job.wrap.max_width = width;
        job.wrap.max_rows = usize::MAX;
        job.wrap.break_anywhere = true;
        job.first_row_min_height = LINE;
        for section in &mut job.sections {
            section.format.line_height = Some(LINE);
        }
    }
    super::fonts::compose_emoji(job, compose_emoji);
}

fn hunk_row_tops(ui: &Ui, lines: &[DiffLine], font: &FontId, width: f32, compose_emoji: bool) -> Vec<f32> {
    let mut tops = Vec::with_capacity(lines.len() + 1);
    tops.push(0.0);
    for line in lines {
        let mut job = egui::text::LayoutJob::simple_singleline(line.text.clone(), font.clone(), Color32::WHITE);
        layout_hunk_line(&mut job, Some(width), compose_emoji);
        let height = ui.fonts_mut(|fonts| fonts.layout_job(job).size().y).max(LINE);
        tops.push(tops.last().copied().unwrap_or(0.0) + height);
    }
    tops
}

#[cfg(test)]
#[test]
fn headless_wrapped_hunks_reserve_height_for_each_logical_diff_line() {
    let ctx = egui::Context::default();
    let lines = ["First line is deliberately wide.".repeat(12), "Second line".into()]
        .map(|text| DiffLine { kind: DiffLineKind::Added, old_no: None, new_no: None, text });
    let mut outcome = ctx.run_ui(egui::RawInput::default(), |ui| {
        let tops = hunk_row_tops(ui, &lines, &FontId::monospace(text::CODE), 120.0, false);
        assert!(tops[1] > 3.0 * LINE);
        assert_eq!(tops[2] - tops[1], LINE);
        assert_eq!(visible_rows(&tops, tops[1], tops[2]), 1..2);
    });
    outcome.textures_delta.clear();
}

/// How many screen lines `text` takes when lines break after `columns` characters (tabs count
/// as four).
fn wrapped_lines(text: &str, columns: usize) -> usize {
    let width: usize = text.chars().map(|ch| if ch == '\t' { 4 } else { 1 }).sum();
    width.div_ceil(columns.max(1)).max(1)
}

/// Where each row starts, and the total height at the end, for rows of `lines(row)` screen lines.
#[cfg(test)]
fn row_tops(rows: usize, lines: impl Fn(usize) -> usize) -> Vec<f32> {
    sized_row_tops(rows, LINE, lines)
}

fn sized_row_tops(rows: usize, height: f32, mut lines: impl FnMut(usize) -> usize) -> Vec<f32> {
    let mut tops = Vec::with_capacity(rows + 1);
    let mut y = 0.0;
    tops.push(y);
    for row in 0..rows {
        y += lines(row) as f32 * height;
        tops.push(y);
    }
    tops
}

/// The rows between `top` and `bottom`, from the row tops.
fn visible_rows(tops: &[f32], top: f32, bottom: f32) -> std::ops::Range<usize> {
    let rows = tops.len().saturating_sub(1);
    let first = tops.partition_point(|t| *t <= top).saturating_sub(1).min(rows);
    let last = (tops.partition_point(|t| *t < bottom)).min(rows);
    first..last.max(first)
}

/// The monospace character width, for wrapping.
fn char_width(ui: &Ui, font: &FontId) -> f32 {
    ui.fonts_mut(|f| f.glyph_width(font, 'M')).max(1.0)
}

/// The whole file compared, inline (one column) or split (old left, new right). With `wrap`,
/// long lines continue on the next screen lines instead of scrolling sideways.
/// The caches of a comparison, keyed by the editor and edit count of the draft it shows. A new
/// editor can reuse an edit count, so its identity is part of the key too.
fn comparison_cache_id(id: egui::Id, draft_revision: Option<(u64, u64)>) -> egui::Id {
    draft_revision.map_or(id, |(editor, edits)| id.with(("draft", editor, edits)))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn compare_view(ui: &mut Ui, id: egui::Id, revision: (u64, Matching), draft_revision: Option<(u64, u64)>, cmp: &Comparison, prefs: &EditorPrefs, split: bool, wrap: bool, hl: &(bool, Vec<Runs>, Vec<Runs>), source: ComparisonSource<'_>, next: bool, prev: bool, jump: &mut Option<f32>, search: Option<ComparisonSearch<'_>>, mut parts: Option<(&[DiffLine], &mut PartMenu<'_>)>) {
    let c = p();
    let compose_emoji = super::fonts::use_emoji_font(ui.ctx());
    let font = &prefs.font;
    let height = editor_line_height(font);
    let gutter = if prefs.numbers { GUTTER } else { 0.0 };
    let rows = if split { cmp.split.len() } else { cmp.rows.len() };
    let line_text = |old: bool, i: usize| if old { cmp.old.get(i).map(String::as_str).unwrap_or("") } else { cmp.new.get(i).map(String::as_str).unwrap_or("") };
    // Row tops, worked out again only when the width or the comparison changes.
    let cw = char_width(ui, font);
    let unicode = source.unicode;
    if unicode.is_some_and(|reports| reports.iter().any(|report| report.more)) {
        unicode_highlight::caption(ui);
    }
    let body = ui.available_rect_before_wrap();
    let (body, overview) = split_view::reserve_ruler(body);
    let full = body.width();
    let ratio = if split { split_ratio(ui, id, body) } else { 0.5 };
    let columns = |width: f32| ((width - gutter - 14.0).max(cw * 10.0) / cw).floor() as usize;
    let full_cols = columns(full);
    let left_cols = columns(full * ratio);
    let right_cols = columns(full * (1.0 - ratio));
    let cache_id = comparison_cache_id(id, draft_revision);
    // Unchanged lines fold away, except next to changes, until their fold row is clicked. A search
    // match in a fold opens it.
    let regions = if source.collapse {
        let regions_id = cache_id.with("fold_regions");
        let key = cache_id.with((revision, split));
        let cached = ui.data_mut(|d| d.get_temp::<(egui::Id, Arc<Vec<std::ops::Range<usize>>>)>(regions_id));
        cached.filter(|(old, _)| *old == key).map(|(_, regions)| regions).unwrap_or_else(|| {
            let regions = Arc::new(if split {
                collapse::regions(cmp.split.iter().map(|row| row.changed))
            } else {
                collapse::regions(cmp.rows.iter().map(|row| row.kind != RowKind::Same))
            });
            ui.data_mut(|d| d.insert_temp(regions_id, (key, regions.clone())));
            regions
        })
    } else {
        Arc::default()
    };
    let expanded_id = cache_id.with(("expanded_folds", revision, split));
    let mut expanded = ui.data_mut(|d| d.get_temp::<Vec<usize>>(expanded_id)).unwrap_or_default();
    let match_row = search.as_ref()
        .and_then(|search| comparison_line(cmp, split, search.original, search.hit.line));
    if let Some(row) = match_row
        && let Some(region) = regions.iter().find(|region| region.contains(&row))
        && !expanded.contains(&region.start)
    {
        expanded.push(region.start);
        ui.data_mut(|d| d.insert_temp(expanded_id, expanded.clone()));
    }
    let mut folds = collapse::Folds::new(regions.to_vec(), &expanded);
    // Do not hide Unicode warnings behind a collapsed unchanged block.
    if let Some(reports) = unicode {
        folds.regions.retain(|region| {
            let row = region.start;
            let lines = if split { [cmp.split[row].left, cmp.split[row].right] } else { [cmp.rows[row].old, cmp.rows[row].new] };
            !lines.into_iter().enumerate().any(|(side, line)| line.is_some_and(|line| reports[side].contains_mark(line, region.len())))
        });
    }
    let tops_id = cache_id.with("comparison_tops");
    let geometry = cache_id.with((revision, split, wrap, full_cols, left_cols, right_cols, height.to_bits(), &folds.regions));
    let cached = ui.data_mut(|d| d.get_temp::<(egui::Id, Arc<Vec<f32>>)>(tops_id));
    let tops = cached.filter(|(key, _)| *key == geometry).map(|(_, tops)| tops).unwrap_or_else(|| {
        // A fold row takes one line, and the rest of its region none.
        let folded = |r: usize| folds.row(r).map(usize::from);
        let tops = if !wrap {
            sized_row_tops(rows, height, |r| folded(r).unwrap_or(1))
        } else if split {
            sized_row_tops(rows, height, |r| {
                if let Some(lines) = folded(r) {
                    return lines;
                }
                let s = &cmp.split[r];
                let l = s.left.map_or(1, |i| wrapped_lines(line_text(true, i), left_cols));
                let rt = s.right.map_or(1, |i| wrapped_lines(line_text(false, i), right_cols));
                l.max(rt)
            })
        } else {
            sized_row_tops(rows, height, |r| {
                if let Some(lines) = folded(r) {
                    return lines;
                }
                let rw = &cmp.rows[r];
                let (no, old) = if rw.kind == RowKind::Removed { (rw.old, true) } else { (rw.new, false) };
                no.map_or(1, |i| wrapped_lines(line_text(old, i), full_cols))
            })
        };
        let tops = std::sync::Arc::new(tops);
        ui.data_mut(|d| d.insert_temp(tops_id, (geometry, tops.clone())));
        tops
    });
    let total = tops.last().copied().unwrap_or(0.0);
    let changes = if split { &cmp.split_changes } else { &cmp.changes };
    let scroll_key = id.with("comparison_scroll");
    let cur = ui.data_mut(|data| data.get_temp::<split_view::Scroll>(scroll_key)).unwrap_or_default().top;
    let overview_key = id.with("overview_jump");
    let overview_jump = ui.data_mut(|data| data.remove_temp::<f32>(overview_key));
    let mut scroll = egui::ScrollArea::both().id_salt("cmp_scroll").auto_shrink([false, false]).content_margin(0);
    let view_h = body.height();
    let scroll_mark = cur + view_h / 3.0;
    let target = if next {
        changes.get(changes.partition_point(|&row| tops[row] <= scroll_mark + 4.0))
    } else if prev {
        changes.partition_point(|&row| tops[row] < scroll_mark - 8.0).checked_sub(1).and_then(|index| changes.get(index))
    } else {
        None
    }.map(|&row| tops[row]);
    let match_top = match_row.filter(|_| search.as_ref().is_some_and(|search| search.reveal)).and_then(|row| tops.get(row)).copied();
    if let Some(t) = overview_jump.or_else(|| match_top.or(target).or(jump.take()).map(|t| (t - view_h / 3.0).max(0.0))) {
        scroll = scroll.vertical_scroll_offset(t);
    }
    let longest = cmp.longest.map(|width| width as f32 * cw + gutter + 20.0);
    let old_hl = &hl.1;
    let new_hl = &hl.2;
    let mut comparison_ui = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(body));
    comparison_ui.set_clip_rect(ui.clip_rect().intersect(body));
    // A moved block's label was clicked: the other side's line to go to (original, line).
    let mut go_to = None;
    let output = scroll.show_viewport(&mut comparison_ui, |ui, viewport| {
        let full = ui.available_width();
        let pane_widths = [viewport.width() * ratio, viewport.width() * (1.0 - ratio)];
        let extra = [0, 1].map(|side| (longest[side] - pane_widths[side]).max(0.0));
        let width = if wrap { full } else if split { full + extra[0].max(extra[1]) } else { longest[0].max(longest[1]).max(full) };
        let (_, _) = ui.allocate_exact_size(vec2(width, total.max(viewport.height())), Sense::hover());
        let origin = ui.min_rect().min;
        // Horizontal panning moves the text within each pane. Both panes and the divider
        // remain visible even when one version has a very long line.
        let split_x = origin.x + viewport.left();
        let half = viewport.width() * ratio;
        let painter = ui.painter().clone();
        let selection_revision = (revision.0, draft_revision.map(|(_, edits)| edits));
        let indices = [0, 1].map(|side| cached_file_lines(ui, cache_id.with(("comparison_index", side)), selection_revision, source.texts[side]));
        let clip = ui.clip_rect().intersect(body);
        let divider = split_x + half;
        let left_edge = (divider - 4.0).max(clip.left());
        let left = Rect::from_min_max(pos2((split_x + gutter).min(left_edge), clip.top()), pos2(left_edge, clip.bottom()));
        let right = Rect::from_min_max(pos2((divider + gutter.max(4.0)).min(clip.right()), clip.top()), clip.max);
        let whole = Rect::from_min_max(pos2((clip.left() + gutter).min(clip.right()), clip.top()), clip.max);
        let selection_color = super::vs_themes::selection().unwrap_or_else(|| ACCENT.gamma_multiply(0.27));
        let selection = [0, 1].map(|side| {
            (split || side == 1).then(|| {
                let rect = if split { [left, right][side] } else { whole };
                PreviewSelection::new(ui, cache_id.with(("comparison_selection", split, side)), rect, selection_revision, source.texts, side)
            })
        });
        let [mut original, mut modified] = selection;
        let mut draw = |painter: &egui::Painter, rect: Rect, no: Option<usize>, old: bool, kind: RowKind, pair: Option<(usize, usize)>, same_old: Option<usize>, horizontal: f32| {
            // Lines that moved show as moved on both sides rather than as removed and added.
            let moved = no.and_then(|i| match kind {
                RowKind::Removed => cmp.moved.of_old(i),
                RowKind::Added => cmp.moved.of_new(i),
                RowKind::Same => None,
            });
            let bg = match kind {
                _ if moved.is_some() => c.link.gamma_multiply(0.18),
                RowKind::Added => GOOD.gamma_multiply(0.2),
                RowKind::Removed => BAD.gamma_multiply(0.2),
                RowKind::Same => Color32::TRANSPARENT,
            };
            painter.rect_filled(rect, CornerRadius::ZERO, bg);
            let Some(i) = no else {
                painter.rect_filled(rect, CornerRadius::ZERO, c.white(0.02));
                return;
            };
            if prefs.numbers {
                painter.text(pos2(rect.left() + gutter - 8.0, rect.top() + height / 2.0), Align2::RIGHT_CENTER, (i + 1).to_string(), font.clone(), c.fg3);
            }
            let text = line_text(old, i);
            let marks = pair
                .and_then(|(o, n)| if old { textdiff::changed_words(text, line_text(false, n),source.characters) } else { textdiff::changed_words(text, line_text(true, o),source.characters) })
                .into_iter().flatten()
                .map(|r| (r, if old { BAD.gamma_multiply(0.45) } else { GOOD.gamma_multiply(0.45) }));
            let find = search.as_ref().and_then(|search| {
                if search.original == old {
                    return search.hit.mark(i, text);
                }
                // A row shown from the modified side that matched in the original: the two differ only in
                // whitespace (with Ignore Whitespace), so the match is mapped onto the text shown.
                let line = if search.original { same_old? } else { return None };
                let original = indices[0].line(source.texts[0], line)?;
                if original == text {
                    return search.hit.mark(line, text);
                }
                let (range, color) = search.hit.mark(line, original)?;
                Some((remap_ignoring_whitespace(&range, original, text)?, color))
            });
            let marks: Vec<_> = find.into_iter().chain(marks).collect();
            let runs = if !prefs.syntax { None } else if old { old_hl.get(i) } else { new_hl.get(i) };
            let mut job = highlight::job(text, runs, c.white(0.85), font.clone(), &marks);
            if wrap {
                let available = if !split { full_cols } else if old { left_cols } else { right_cols };
                job.wrap = egui::text::TextWrapping { max_width: available as f32 * cw + 0.5, break_anywhere: true, ..Default::default() };
                job.first_row_min_height = height;
                for section in &mut job.sections {
                    section.format.line_height = Some(height);
                }
            }
            super::fonts::compose_emoji(&mut job, compose_emoji);
            let g = ui.painter().layout_job(job);
            let y = if wrap { rect.top() } else { rect.center().y - g.size().y / 2.0 };
            let text_clip = Rect::from_min_max(pos2((rect.left() + gutter).min(rect.right()), rect.top()), rect.max);
            let painter = painter.with_clip_rect(text_clip.intersect(ui.clip_rect()));
            let pos = pos2(rect.left() + gutter + 8.0 - horizontal, y);
            let side = usize::from(!old);
            let select = if split && old { &mut original } else { &mut modified };
            if let Some(select) = select {
                let (side, line) = if !split && select.prefers_original()
                    && let Some(previous) = same_old
                    && indices[0].line(source.texts[0], previous) == Some(text)
                {
                    (0, previous)
                } else {
                    (side, i)
                };
                if let Some(raw) = indices[side].line(source.texts[side], line) {
                    select.line(&painter, rect, &g, pos, raw, raw.as_ptr().addr() - source.texts[side].as_ptr().addr(), side, selection_color);
                }
            }
            painter.galley(pos, g.clone(), c.fg);
            if !old && let Some(label) = source.blame.and_then(|rows| rows.get(i)) {
                inline_blame::paint(ui, &painter, label, pos.x + g.size().x, y + height / 2.0);
            }
            if let Some(reports) = unicode {
                unicode_highlight::paint(ui, id.with(("unicode", old, i)), &painter, &g, pos,
                    reports[usize::from(!old)].line(i), 0, 0..usize::MAX, prefs.syntax, unicode_highlight::ink(c.dark));
            }
            // The first line of a moved block says where the block went or came from.
            if let Some(moved) = moved
                && i == if old { moved.old } else { moved.new }
            {
                let (label, line) = if old {
                    (tr!("diff-moved-to-line", line = moved.new + 1), moved.new)
                } else {
                    (tr!("diff-moved-from-line", line = moved.old + 1), moved.old)
                };
                let galley = painter.layout_no_wrap(label.to_string(), FontId::proportional(text::CAPTION), c.link);
                let right = rect.right().min(ui.clip_rect().right()) - 6.0;
                let pill = Rect::from_min_size(pos2(right - galley.size().x - 10.0, rect.top() + (height - galley.size().y - 4.0) / 2.0), galley.size() + vec2(10.0, 4.0));
                if pill.left() < pos.x + g.size().x + 4.0 {
                    // Use the gutter as a jump target when the label would hide text or a Unicode mark.
                    let marker = Rect::from_min_size(rect.min, vec2(gutter.max(8.0), height));
                    let response = ui.interact(marker, id.with(("moved", old, i)), Sense::click());
                    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &label));
                    widgets::focus_ring(ui, &response, marker, CornerRadius::same(crate::app::theme::radius::SM));
                    let response = response.tip(label);
                    if response.clicked() { go_to = Some((!old, line)); }
                    ui.painter().vline(marker.left() + 2.0, marker.y_range(), Stroke::new(3.0, c.link));
                    return;
                }
                let response = ui.interact(pill, id.with(("moved", old, i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &label));
                widgets::focus_ring(ui, &response, pill, CornerRadius::same(crate::app::theme::radius::SM));
                painter.rect_filled(pill, CornerRadius::same(crate::app::theme::radius::SM), if response.hovered() { c.panel2 } else { c.panel });
                painter.galley(pill.min + vec2(5.0, 2.0), galley, c.link);
                if response.clicked() {
                    go_to = Some((!old, line));
                }
            }
        };
        let mut open = None;
        let mut visible = visible_rows(&tops, viewport.top(), viewport.bottom());
        while let Some(row) = visible.next() {
            let y = origin.y + tops[row];
            let h = tops[row + 1] - tops[row];
            match folds.row(row) {
                Some(false) => {
                    if let Some(region) = folds.region(row) { visible.start = region.end; }
                    continue;
                }
                Some(true) => {
                    let hidden = folds.region(row).map_or(0, |region| region.len());
                    visible.start = row + hidden.max(1);
                    let rect = Rect::from_min_size(pos2(origin.x + viewport.left(), y), vec2(viewport.width(), h));
                    let response = ui.interact(rect, id.with(("fold", row)), Sense::click());
                    let label = tr!("diff-show-hidden-unchanged-lines", count = hidden);
                    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                    painter.rect_filled(rect, CornerRadius::ZERO, if response.hovered() { c.hoverrow } else { c.panel2 });
                    widgets::focus_ring(ui, &response, rect.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
                    let icon = Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), Vec2::splat(14.0));
                    icons::paint(ui, icon, Icon::FoldVertical, 14.0, c.fg3);
                    painter.text(pos2(icon.right() + 8.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(text::SMALL), c.fg2);
                    if response.clicked() {
                        open = Some(row);
                    }
                    continue;
                }
                None => {}
            }
            if split {
                let s = &cmp.split[row];
                let lrect = Rect::from_min_size(pos2(split_x, y), vec2((half - 1.0).max(0.0), h));
                let rrect = Rect::from_min_size(pos2(split_x + half, y), vec2(viewport.width() - half, h));
                let pair = (s.changed && s.left.is_some() && s.right.is_some()).then(|| (s.left.unwrap_or(0), s.right.unwrap_or(0)));
                draw(&painter, lrect, s.left, true, if s.changed && s.left.is_some() { RowKind::Removed } else { RowKind::Same }, pair, None, viewport.left().min(extra[0]));
                draw(&painter, rrect, s.right, false, if s.changed && s.right.is_some() { RowKind::Added } else { RowKind::Same }, pair, None, viewport.left().min(extra[1]));
                painter.line_segment([pos2(split_x + half - 0.5, y), pos2(split_x + half - 0.5, y + h)], Stroke::new(1.0, c.line));
            } else {
                let rw = &cmp.rows[row];
                let rect = Rect::from_min_size(pos2(origin.x, y), vec2(width, h));
                let (no, old) = match rw.kind {
                    RowKind::Removed => (rw.old, true),
                    RowKind::Same if rw.new.is_none() => (rw.old,true),
                    _ => (rw.new, false),
                };
                let unchanged_original = (rw.kind == RowKind::Same).then_some(rw.old).flatten();
                draw(&painter, rect, no, old, rw.kind, rw.pair, unchanged_original, 0.0);
            }
        }
        for select in [original, modified].into_iter().flatten() {
            let runs = if prefs.syntax { [old_hl.as_slice(), new_hl.as_slice()] } else { [&[][..]; 2] };
            let response = select.response();
            let key = response.id.with(("parts", revision, split));
            // Pin the target on right-click. Moving over menu items must never retarget a patch.
            if let Some((lines, _)) = &parts && response.secondary_clicked() {
                let (side, range) = select.selected();
                let picked = response.interact_pointer_pos().and_then(|pos| {
                    let y = pos.y - origin.y;
                    let row = tops.partition_point(|top| *top <= y).checked_sub(1)?;
                    if row >= rows { return None; }
                    let selected = (!range.is_empty()).then(|| {
                        let line = |at| indices[side].line_of(source.texts[side], at);
                        line(range.start)..=line(range.end - 1)
                    });
                    stage_parts::pick(lines, cmp, split, row, side, selected)
                });
                ui.data_mut(|data| data.insert_temp(key, picked));
            }
            select.finish(ui, runs, c.fg, |ui| {
                if let Some((_, menu)) = &mut parts
                    && let Some(Some(pick)) = ui.data_mut(|data| data.get_temp::<Option<Arc<stage_parts::Pick>>>(key))
                {
                    menu.show(ui, &pick);
                }
            });
        }
        if let Some(row) = open {
            expanded.push(row);
            ui.data_mut(|d| d.insert_temp(expanded_id, expanded.clone()));
            ui.ctx().request_repaint();
        }
    });
    if let Some((original, line)) = go_to
        && let Some(row) = comparison_line(cmp, split, original, line)
    {
        *jump = Some(tops[row]);
        ui.ctx().request_repaint();
    }
    let current = split_view::Scroll::from_output(&output);
    ui.data_mut(|data| data.insert_temp(scroll_key, current));
    let basis = current.total.max(1.0);
    let viewport = (current.top / basis, (current.top + current.viewport) / basis);
    let target = if split {
        split_view::ruler(ui, id, overview, &cmp.split_index, viewport, geometry.with(basis.to_bits()), |row| tops[row] / basis)
    } else {
        split_view::inline_ruler(ui, id, overview, cmp, viewport, geometry.with(basis.to_bits()), |row| tops[row] / basis)
    };
    if let Some(target) = target {
        ui.data_mut(|data| data.insert_temp(overview_key, current.clamp(target * basis)));
        ui.ctx().request_repaint();
    }
    ui.advance_cursor_after_rect(body);
}

pub(super) struct ComparisonSource<'a> {
    pub(super) characters: bool,
    pub(super) blame: Option<&'a [Arc<str>]>,
    pub(super) texts: [&'a str; 2],
    pub(super) unicode: Option<&'a ComparisonUnicode>,
    /// Unchanged lines fold away, except next to changes.
    pub(super) collapse: bool,
}

/// Return the searched side and whether to scroll to the current result. Read-only
/// comparison views use the same scope regardless of their scroll synchronization.
fn comparison_find(ui: &mut Ui, d: &mut DiffUi, v: &FileVersions, comparison: &Comparison, matching: Matching, generation: u64) -> (bool, bool) {
    let both = v.old.is_some() && v.new.is_some();
    if d.find.open && both {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(crate::app::theme::space::SM);
            let previous = (d.find_original, d.search_changed);
            let h = crate::app::theme::size::CONTROL_SM;
            let sides = [(None, tr!("diff-find-in-modified")), (None, tr!("diff-find-in-original"))];
            if let Some(i) = widgets::segmented(ui, ui.scope_id().with("find_side"), None, h, &sides, usize::from(d.find_original)) {
                d.find_original = i == 1;
            }
            let changed = if d.find_original { tr!("diff-search-deletions") } else { tr!("diff-search-additions") };
            let lines = [(None, tr!("diff-search-every-line")), (None, changed), (None, tr!("diff-search-context"))];
            let which = [None, Some(true), Some(false)];
            let selected = which.iter().position(|w| *w == d.search_changed).unwrap_or(0);
            if let Some(i) = widgets::segmented(ui, ui.scope_id().with("find_lines"), None, h, &lines, selected) {
                d.search_changed = which[i];
            }
            if previous != (d.find_original, d.search_changed) {
                d.find.source_changed();
            }
        });
    }
    let original = v.new.is_none() || d.find_original && v.old.is_some();
    let text = if original { v.old.as_deref() } else { d.draft.as_deref().or(v.new.as_deref()) };
    let filter = d.search_changed.filter(|_| both).map(|wanted| {
        (comparison.split_index.changed[usize::from(!original)].as_slice(), wanted)
    });
    let revision = (generation, d.draft.as_ref().map(|_| d.edits));
    let reveal = d.find.filtered_bar(ui, text.unwrap_or(""), revision, filter, matching);
    (original, reveal)
}

pub struct ComparisonSearch<'a> {
    hit: &'a find::Match,
    original: bool,
    reveal: bool,
}

fn comparison_line(cmp: &Comparison, split: bool, original: bool, number: usize) -> Option<usize> {
    if split {
        return cmp.split_index.lines[usize::from(!original)].row(number);
    }
    cmp.rows.iter().position(|r| {
        if original && r.kind == RowKind::Same {
            return r.old == Some(number);
        }
        (if original && r.kind == RowKind::Removed { r.old } else if !original && r.kind != RowKind::Removed { r.new } else { None }) == Some(number)
    })
}

#[cfg(test)]
#[test]
fn comparison_caches_separate_editors_and_edits() {
    let id = egui::Id::unique("comparison_cache");
    assert_eq!(comparison_cache_id(id, None), id);
    assert_ne!(comparison_cache_id(id, Some((1, 7))), comparison_cache_id(id, Some((2, 7))));
    assert_ne!(comparison_cache_id(id, Some((1, 7))), comparison_cache_id(id, Some((1, 8))));
}

#[cfg(test)]
#[test]
fn headless_comparison_search_tracks_original_and_modified_line_numbers() {
    let cmp = textdiff::compare("heading\nremoved\n", "heading\nadded\nmore\n", false);
    assert_eq!(comparison_line(&cmp, false, true, 1), Some(1));
    assert_eq!(comparison_line(&cmp, false, false, 1), Some(2));
    assert_eq!(comparison_line(&cmp, true, false, 2), Some(2));
}

#[cfg(test)]
#[test]
fn headless_unchanged_lines_fold_in_inline_and_split_until_clicked() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let id = egui::Id::unique("fold_test");
    let old: String = (1..=100).map(|n| format!("line {n}\n")).collect();
    let new = old.replace("line 50\n", "line fifty\n");
    let cmp = textdiff::compare(&old, &new, false);
    let prefs = EditorPrefs { font: FontId::monospace(text::CODE), tab: 4, crlf: false, hard_tabs: false, syntax: false, numbers: true, guides: false, whitespace: Default::default(), sticky: false, minimap: false };
    let run = |split, collapse, events| {
        let mut out = ctx.run_ui(
            RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 460.0))), events, ..Default::default() },
            |ui| compare_view(ui, id, (1, Matching::default()), None, &cmp, &prefs, split, false, &(true, Vec::new(), Vec::new()), ComparisonSource { characters: false, blame: None, texts: [&old, &new], unicode: None, collapse }, false, false, &mut None, None, None),
        );
        out.textures_delta.clear();
        out.shapes.into_iter().filter_map(|shape| match shape.shape {
            egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.visual_bounding_rect().center())),
            _ => None,
        }).collect::<Vec<_>>()
    };
    let find = |texts: &[(String, egui::Pos2)], wanted: &str| texts.iter().find(|(text, _)| text == wanted).map(|(_, at)| *at);
    for split in [false, true] {
        // Lines 1-46 and 54-100 fold; three lines stay next to the change on each side.
        let texts = run(split, true, vec![]);
        let fold = find(&texts, "Show 46 unchanged lines").unwrap_or_else(|| panic!("the first fold row (split: {split})"));
        assert!(find(&texts, "Show 47 unchanged lines").is_some(), "the fold after the change");
        assert!(find(&texts, "line 1").is_none() && find(&texts, "line 46").is_none() && find(&texts, "line 54").is_none());
        for shown in ["line 47", "line 49", "line fifty", "line 51", "line 53"] {
            assert!(find(&texts, shown).is_some(), "{shown} next to the change (split: {split})");
        }
        assert!(fold.y < find(&texts, "line 47").unwrap().y);
        // Clicking the fold row shows its lines.
        let press = |pressed| Event::PointerButton { pos: fold, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        run(split, true, vec![Event::PointerMoved(fold), press(true)]);
        run(split, true, vec![press(false)]);
        let texts = run(split, true, vec![]);
        assert!(find(&texts, "line 1").is_some() && find(&texts, "Show 46 unchanged lines").is_none(), "split: {split}");
    }
    // Turned off, every line shows.
    let texts = run(false, false, vec![]);
    assert!(find(&texts, "line 1").is_some() && !texts.iter().any(|(text, _)| text.starts_with("Show ")));
}

#[cfg(test)]
#[test]
fn headless_overview_paints_both_layouts_and_navigates_at_high_dpi() {
    use egui::{Event, Key, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.5);
    let id = egui::Id::unique("comparison_overview_test");
    let text: String = (0..900).map(|i| format!("Line {i} stays the same.\n")).collect();
    let cmp = textdiff::compare(&format!("Removed\n{text}"), &format!("{text}Added\n"), false);
    let prefs = EditorPrefs { font: FontId::monospace(text::CODE), tab: 4, crlf: false, hard_tabs: false, syntax: false, numbers: true, guides: false, whitespace: Default::default(), sticky: false, minimap: false };
    let run = |split, events| {
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(710.0, 460.0))),
                events,
                ..Default::default()
            },
            |ui| compare_view(ui, id, (1, Matching::default()), None, &cmp, &prefs, split, true, &(true, Vec::new(), Vec::new()), ComparisonSource { characters: false, blame: None, texts: ["", ""], unicode: None, collapse: false }, false, false, &mut None, None, None),
        );
        out.textures_delta.clear();
        out.shapes
    };
    let key = |key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    for split in [true, false] {
        let shapes = run(split, vec![]);
        let ruler = ctx.read_response(id.with("overview_ruler")).expect("fixed overview ruler");
        let marks = |shape: &egui::epaint::ClippedShape, color, side: Option<bool>| {
            matches!(&shape.shape, egui::Shape::Rect(marker)
                if marker.fill == color
                    && ruler.rect.contains(marker.rect.center())
                    && side.is_none_or(|left| (marker.rect.center().x < ruler.rect.center().x) == left))
        };
        if split {
            assert!(shapes.iter().any(|s| marks(s, BAD, Some(true))));
            assert!(shapes.iter().any(|s| marks(s, GOOD, Some(false))));
        } else {
            assert!(shapes.iter().any(|s| marks(s, BAD, None)));
            assert!(shapes.iter().any(|s| marks(s, GOOD, None)));
        }

        let pos = pos2(ruler.rect.center().x, ruler.rect.top() + ruler.rect.height() * 0.7);
        let click = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        run(split, vec![Event::PointerMoved(pos), click(true)]);
        run(split, vec![click(false)]);
        run(split, vec![]);
        let scroll = || ctx.data_mut(|data| data.get_temp::<split_view::Scroll>(id.with("comparison_scroll"))).unwrap();
        assert!(scroll().top > scroll().total * 0.6, "ruler click, split={split}");
        run(split, vec![key(Key::End)]);
        run(split, vec![]);
        assert!((scroll().top - scroll().clamp(f32::MAX)).abs() < 1.0, "ruler End, split={split}");
        run(split, vec![key(Key::Home)]);
        run(split, vec![]);
        assert_eq!(scroll().top, 0.0, "ruler Home, split={split}");
    }
}

#[cfg(test)]
#[test]
fn headless_inline_overview_marks_moved_code_in_its_own_colour() {
    use egui::RawInput;
    let ctx = egui::Context::default();
    let id = egui::Id::unique("inline_moved_overview_test");
    let block = "fn helper(value: usize) -> usize {\n    value * 2 + 1\n}\n";
    let others = "fn one() {}\nfn two() {}\nfn three() {}\nfn four() {}\n";
    let old = format!("fn main() {{}}\n{block}{others}");
    let new = format!("fn main() {{}}\n{others}{block}");
    let cmp = textdiff::compare(&old, &new, false);
    assert!(cmp.moved.of_old(1).is_some(), "fixture has a moved block");
    let prefs = EditorPrefs { font: FontId::monospace(text::CODE), tab: 4, crlf: false, hard_tabs: false, syntax: false, numbers: true, guides: false, whitespace: Default::default(), sticky: false, minimap: false };
    let mut out = ctx.run_ui(
        RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(710.0, 460.0))), ..Default::default() },
        |ui| compare_view(ui, id, (1, Matching::default()), None, &cmp, &prefs, false, true, &(true, Vec::new(), Vec::new()), ComparisonSource { characters: false, blame: None, texts: [&old, &new], unicode: None, collapse: false }, false, false, &mut None, None, None),
    );
    out.textures_delta.clear();
    let ruler = ctx.read_response(id.with("overview_ruler")).expect("inline overview ruler");
    let marks = |color| {
        out.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(marker)
            if marker.fill == color && ruler.rect.contains(marker.rect.center())))
    };
    assert!(marks(p().link), "moved lines have their own mark");
    assert!(!marks(BAD) && !marks(GOOD), "moved lines do not show as plain removals and additions");
}

#[cfg(test)]
#[test]
fn headless_unicode_decorations_cover_original_and_modified_comparisons() {
    let ctx = egui::Context::default();
    let id = egui::Id::unique("unicode_comparison");
    let old = "café 👩🏽‍💻\noriginal a\u{200b}b\n";
    let new = "café 👩🏽‍💻\nmodified payp\u{430}l\n";
    let cmp = textdiff::compare(old, new, false);
    let data = [old, new].map(|text| Arc::new(unicode_highlight::Report::scan("fixture.txt", text)));
    let prefs = EditorPrefs { font: FontId::monospace(text::CODE), tab: 4, crlf: false, hard_tabs: false, syntax: false, numbers: true, guides: false, whitespace: Default::default(), sticky: false, minimap: false };
    let color = unicode_highlight::ink(p().dark);
    for split in [false, true] {
        let mut outcome = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 500.0))),
                ..Default::default()
            },
            |ui| compare_view(ui, id, (1, Matching::default()), None, &cmp, &prefs, split, true, &(true, Vec::new(), Vec::new()), ComparisonSource { characters: false, blame: None, texts: [old, new], unicode: Some(&data), collapse: false }, false, false, &mut None, None, None),
        );
        outcome.textures_delta.clear();
        let markers: Vec<_> = outcome.shapes.iter().filter_map(|shape| {
            if let egui::Shape::Rect(rect) = &shape.shape && rect.stroke.color == color {
                Some(rect.rect.center().x)
            } else {
                None
            }
        }).collect();
        assert_eq!(markers.len(), 2, "only the suspicious code points, split={split}");
        if split {
            assert!(markers[0] < 440.0 && markers[1] > 440.0, "{markers:?}");
        }
    }
}

#[cfg(test)]
#[test]
fn headless_read_only_split_selects_and_copies_each_source() {
    use egui::{Event, Key, Modifiers, OutputCommand, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let id = egui::Id::unique("copy_comparison");
    let old = "old first\r\ncafé 👩🏽‍💻\r\nold third\r\n";
    let new = "new first\ncafé 👩🏽‍💻\nnew third\n";
    let cmp = textdiff::compare(old, new, false);
    let prefs = EditorPrefs { font: FontId::monospace(text::CODE), tab: 4, crlf: false, hard_tabs: false, syntax: false, numbers: true, guides: false, whitespace: Default::default(), sticky: false, minimap: false };
    let run = |events| {
        let mut outcome = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 500.0))),
                events,
                ..Default::default()
            },
            |ui| compare_view(ui, id, (1, Matching::default()), None, &cmp, &prefs, true, false, &(true, Vec::new(), Vec::new()), ComparisonSource { characters: false, blame: None, texts: [old, new], unicode: None, collapse: false }, false, false, &mut None, None, None),
        );
        outcome.textures_delta.clear();
        outcome.platform_output.commands.into_iter().filter_map(|command| {
            if let OutputCommand::CopyText(text) = command { Some(text) } else { None }
        }).collect::<Vec<_>>()
    };
    run(vec![]);
    let pointer = |pos, pressed| Event::PointerButton {
        pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
    };
    let pane = |side: usize| ctx.read_response(id.with(("comparison_selection", true, side))).unwrap().rect;
    let left = pane(0);
    let from = pos2(left.left() + 2.0, left.top() + 8.0);
    let to = pos2(left.left() + 200.0, left.top() + 26.0);
    run(vec![Event::PointerMoved(from), pointer(from, true)]);
    run(vec![Event::PointerMoved(to)]);
    run(vec![pointer(to, false)]);
    assert_eq!(run(vec![Event::Copy]), ["old first\r\ncafé 👩🏽‍💻"]);

    let right = pane(1);
    let point = pos2(right.left() + 14.0, right.top() + 8.0);
    run(vec![Event::PointerMoved(point), pointer(point, true)]);
    run(vec![pointer(point, false)]);
    let select_all = Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND };
    assert_eq!(run(vec![select_all, Event::Copy]), [new]);
}

#[cfg(test)]
#[test]
fn headless_moved_blocks_are_labelled_and_jump_to_their_other_place() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let id = egui::Id::unique("moved_test");
    let block: String = (1..=4).map(|k| format!("fn moved_block_line_{k}() {{ call_something_long(); }}\n")).collect();
    let lines = |range: std::ops::RangeInclusive<usize>| range.map(|n| format!("line {n}\n")).collect::<String>();
    let old = format!("{}{block}{}", lines(1..=10), lines(11..=120));
    let new = format!("{}{block}{}", lines(1..=100), lines(101..=120));
    let cmp = textdiff::compare(&old, &new, false);
    assert_eq!(cmp.moved.of_old(10).map(|moved| (moved.new, moved.len)), Some((100, 4)));
    let prefs = EditorPrefs { font: FontId::monospace(text::CODE), tab: 4, crlf: false, hard_tabs: false, syntax: false, numbers: true, guides: false, sticky: false, whitespace: Default::default(), minimap: false };
    for split in [false, true] {
        let mut jump = None;
        let mut run = |events| {
            let mut out = ctx.run_ui(
                RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 460.0))), events, ..Default::default() },
                |ui| compare_view(ui, id.with(split), (1, Matching::default()), None, &cmp, &prefs, split, false, &(true, Vec::new(), Vec::new()), ComparisonSource { characters: false, blame: None, texts: [&old, &new], unicode: None, collapse: false }, false, false, &mut jump, None, None),
            );
            out.textures_delta.clear();
            out.shapes.into_iter().filter_map(|shape| match shape.shape {
                egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.visual_bounding_rect().center())),
                _ => None,
            }).collect::<Vec<_>>()
        };
        let find = |texts: &[(String, egui::Pos2)], wanted: &str| texts.iter().find(|(text, _)| text == wanted).map(|(_, at)| *at);
        let texts = run(vec![]);
        let label = find(&texts, "Moved to line 101").unwrap_or_else(|| panic!("the removed block's label (split: {split})"));
        assert!(find(&texts, "Moved from line 11").is_none(), "the added block is out of view (split: {split})");
        let press = |pressed| Event::PointerButton { pos: label, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        run(vec![Event::PointerMoved(label), press(true)]);
        run(vec![press(false)]);
        let mut texts = Vec::new();
        for _ in 0..90 {
            texts = run(vec![]);
        }
        assert!(find(&texts, "Moved from line 11").is_some(), "the click went to the added block (split: {split})");
        assert!(find(&texts, "line 5").is_none(), "split: {split}");
    }
}

#[cfg(test)]
#[test]
fn headless_read_only_copy_uses_the_draft_after_a_disk_view() {
    use egui::{Event, Key, Modifiers, OutputCommand, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let old = "";
    let disk: String = (0..130).map(|i| format!("{i:0<100}\n")).collect();
    let draft: String = (0..70).map(|_| "x\n").collect();
    let cmp_disk = textdiff::compare(old, &disk, false);
    let cmp_draft = textdiff::compare(old, &draft, false);
    let prefs = EditorPrefs { font: FontId::monospace(text::CODE), tab: 4, crlf: false, hard_tabs: false, syntax: false, numbers: true, guides: false, whitespace: Default::default(), sticky: false, minimap: false };
    for (n, split) in [false, true].into_iter().enumerate() {
        let id = egui::Id::unique(("draft_copy", n));
        let editor = 10 + n as u64;
        let edits = 7;
        let revision = Some((editor, edits));
        let run = |cmp: &Comparison, texts: [&str; 2], draft_revision: Option<(u64, u64)>, events: Vec<Event>| {
            let mut outcome = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 500.0))),
                    events,
                    ..Default::default()
                },
                |ui| compare_view(ui, id, (1, Matching::default()), draft_revision, cmp, &prefs, split, false, &(true, Vec::new(), Vec::new()), ComparisonSource { characters: false, blame: None, texts, unicode: None, collapse: false }, false, false, &mut None, None, None),
            );
            outcome.textures_delta.clear();
            outcome.platform_output.commands.into_iter().filter_map(|command| {
                if let OutputCommand::CopyText(text) = command { Some(text) } else { None }
            }).collect::<Vec<_>>()
        };
        // Populate the disk-text caches first, then switch to the draft as installation does.
        run(&cmp_disk, [old, &disk], None, vec![]);
        run(&cmp_draft, [old, &draft], revision, vec![]);
        let pane = ctx.read_response(comparison_cache_id(id, revision).with(("comparison_selection", split, 1))).unwrap().rect;
        let point = pos2(pane.left() + 2.0, pane.top() + 8.0);
        let pointer = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        run(&cmp_draft, [old, &draft], revision, vec![Event::PointerMoved(point), pointer(point, true)]);
        run(&cmp_draft, [old, &draft], revision, vec![pointer(point, false)]);
        let select_all = Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND };
        assert_eq!(run(&cmp_draft, [old, &draft], revision, vec![select_all, Event::Copy]), std::slice::from_ref(&draft), "split={split}");
    }
}

/// The file, read-only, with line numbers and colours.
#[derive(Default)]
struct FileLines<'a> {
    blame: Option<&'a [Arc<str>]>,
    added: &'a [bool],
    report: Option<&'a Arc<unicode_highlight::Report>>,
    git: Option<&'a mut git_gutter::GitGutter>,
    removed: &'a [bool],
    aligned: Option<&'a [Option<usize>]>,
    jump: Option<usize>,
    jump_column: Option<usize>,
    scroll: Option<f32>,
    row_height: Option<f32>,
    folds: Option<&'a mut folding::Folds>,
}

#[derive(Default)]
struct FileLineIndex {
    // A scrolling frame only needs the line index for rows inside the viewport.
    anchors: Vec<usize>,
    count: usize,
    longest: usize,
}

impl FileLineIndex {
    const STRIDE: usize = 64;

    fn new(text: &str) -> Self {
        let mut index = Self::default();
        for (number, line) in text.lines().enumerate() {
            if number % Self::STRIDE == 0 {
                index.anchors.push(line.as_ptr().addr() - text.as_ptr().addr());
            }
            index.count += 1;
            index.longest = index.longest.max(line.len());
        }
        index
    }

    fn line<'a>(&self, text: &'a str, row: usize) -> Option<&'a str> {
        let start = *self.anchors.get(row / Self::STRIDE)?;
        text[start..].lines().nth(row % Self::STRIDE)
    }

    /// The line (from 0) that holds byte `at`, counting at most one stride of lines.
    fn line_of(&self, text: &str, at: usize) -> usize {
        let anchor = self.anchors.partition_point(|start| *start <= at).saturating_sub(1);
        let start = self.anchors.get(anchor).copied().unwrap_or(0).min(text.len());
        let end = at.min(text.len()).max(start);
        anchor * Self::STRIDE + text.as_bytes()[start..end].iter().filter(|byte| **byte == b'\n').count()
    }
}

fn cached_file_lines(ui: &Ui, id: egui::Id, revision: FileRevision, text: &str) -> Arc<FileLineIndex> {
    let cached = ui.data_mut(|data| data.get_temp::<(FileRevision, Arc<FileLineIndex>)>(id));
    cached.filter(|(key, _)| *key == revision).map(|(_, index)| index).unwrap_or_else(|| {
        let index = Arc::new(FileLineIndex::new(text));
        ui.data_mut(|data| data.insert_temp(id, (revision, index.clone())));
        index
    })
}

#[allow(clippy::too_many_arguments)]
fn file_lines(ui: &mut Ui, file: &str, text: &str, wrap: bool, dark: bool, prefs: &EditorPrefs, editor: u64, revision: FileRevision, hit: Option<&find::Match>, reveal: bool, mut view: FileLines<'_>) -> split_view::Pane {
    let c = p();
    let compose_emoji = super::fonts::use_emoji_font(ui.ctx());
    let font = &prefs.font;
    let height = view.row_height.unwrap_or_else(|| editor_line_height(font));
    let git_width = view.git.as_deref().map_or(0.0, git_gutter::GitGutter::width);
    let gutter = git_width + if prefs.numbers { GUTTER } else if view.folds.as_deref().is_some_and(folding::Folds::any) { 18.0 } else { 0.0 };
    let id = ui.scope_id().with(("file_hl", file, editor));
    type CachedSyntax = Arc<Mutex<ParseCache<FileHighlightKey, Vec<Runs>>>>;
    let parsed = ui.data_mut(|data| {
        data.get_temp::<CachedSyntax>(id).unwrap_or_else(|| {
            let cache = CachedSyntax::default();
            data.insert_temp(id, cache.clone());
            cache
        })
    });
    let runs = syntax_runs(
        &mut parsed.lock().expect("syntax cache lock"), ui.ctx(),
        (revision, dark, prefs.syntax, super::vs_themes::revision()), file, text,
    );
    type CachedUnicode = Arc<Mutex<ParseCache<FileRevision, unicode_highlight::Report>>>;
    let parsed_unicode = ui.data_mut(|data| {
        data.get_temp::<CachedUnicode>(id).unwrap_or_else(|| {
            let cache = CachedUnicode::default();
            data.insert_temp(id, cache.clone());
            cache
        })
    });
    let unicode = view.report.cloned().or_else(|| parsed_unicode.lock().expect("Unicode cache lock")
        .get(ui.ctx(), revision, file, text, unicode_highlight::Report::scan));
    if unicode.as_ref().is_some_and(|report| report.more) {
        unicode_highlight::caption(ui);
    }
    let index = cached_file_lines(ui, id.with("line_index"), revision, text);
    let cw = char_width(ui, font);
    let longest = index.longest as f32 * cw + gutter + 20.0;
    let columns = ((ui.available_width() - gutter - 8.0 - 6.0).max(cw * 10.0) / cw).floor() as usize;
    let count = index.count + usize::from(view.folds.is_some() && text.ends_with('\n'));
    let fold_generation = view.folds.as_deref().map_or(0, folding::Folds::generation);
    let visible = view.folds.as_deref().filter(|folds| folds.has_collapsed()).map(|folds| {
        let key = (revision, fold_generation);
        let id = id.with("visible_lines");
        let cached = ui.data_mut(|data| data.get_temp::<((FileRevision, u64), Arc<folding::VisibleLines>)>(id));
        cached.filter(|(cached, _)| *cached == key).map(|(_, rows)| rows).unwrap_or_else(|| {
            let rows = Arc::new(folds.visible_lines(count));
            ui.data_mut(|data| data.insert_temp(id, (key, rows.clone())));
            rows
        })
    });
    let line_at = |row: usize| {
        if let Some(visible) = visible.as_ref() {
            visible.get(row)
        } else {
            view.aligned.map_or(Some(row), |alignment| alignment.get(row).copied().flatten())
        }
    };
    let rows = visible.as_ref().map_or_else(|| view.aligned.map_or(count, <[_]>::len), |rows| rows.len());
    let tops = wrap.then(|| {
        let tops_id = id.with("file_tops");
        let tops_key = (revision, columns, height.to_bits(), fold_generation);
        let cached = ui.data_mut(|d| d.get_temp::<(FileRowsKey, Arc<Vec<f32>>)>(tops_id));
        cached.filter(|(key, _)| *key == tops_key).map(|(_, tops)| tops).unwrap_or_else(|| {
            let mut lines = text.lines();
            let mut next = 0;
            let tops = Arc::new(sized_row_tops(rows, height, |row| {
                if let Some(line) = line_at(row) {
                    let text = lines.nth(line - next);
                    next = line + 1;
                    text.map_or(1, |line| wrapped_lines(line, columns))
                } else {
                    1
                }
            }));
            ui.data_mut(|data| data.insert_temp(tops_id, (tops_key, tops.clone())));
            tops
        })
    });
    let row_top = |row| {
        tops.as_ref().map_or(row as f32 * height, |tops| tops[row])
    };
    let total = row_top(rows);
    let mut scroll = egui::ScrollArea::both().id_salt(("file", file)).auto_shrink([false, false]).content_margin(0);
    if let Some(offset) = view.scroll {
        scroll = scroll.vertical_scroll_offset(offset);
    }
    let visual_row = |line| if let Some(visible) = &visible {
        visible.find(line)
    } else {
        view.aligned.map_or(Some(line), |aligned| aligned.iter().position(|candidate| *candidate == Some(line)))
    };
    let jump = view.jump.and_then(visual_row);
    if let Some(line) = jump.filter(|&line| line < rows) {
        let column = view.jump_column.map_or(0, |column| {
            view.jump.and_then(|i| index.line(text, i)).map_or(0, |text| column.min(text.chars().count()))
        });
        let offset = if wrap { column.saturating_sub(1) / columns } else { 0 };
        scroll = scroll.vertical_scroll_offset((row_top(line) + offset as f32 * height - ui.available_height() / 3.0).max(0.0));
        if !wrap && view.jump_column.is_some() {
            scroll = scroll.horizontal_scroll_offset((column as f32 * cw + gutter - ui.available_width() / 2.0).max(0.0));
        }
    }
    if reveal && let Some(hit) = hit
        && let Some(row) = visual_row(hit.line).filter(|&row| row < rows)
        && let Some(line) = index.line(text, hit.line)
    {
        let marks = hit.mark(hit.line, line);
        let columns_before = marks.map_or(0, |(range, _)| line[..range.start].chars().count());
        let offset = if wrap { columns_before / columns } else { 0 };
        scroll = scroll.vertical_scroll_offset(row_top(row) + offset as f32 * height);
        if !wrap {
            let x = columns_before as f32 * cw + gutter + 8.0;
            scroll = scroll.horizontal_scroll_offset((x - ui.available_width() / 2.0).max(0.0));
        }
    }
    let mut toggle = None;
    let mut fold_all = None;
    let output = scroll.show_viewport(ui, |ui, viewport| {
        let width = if wrap { ui.available_width() } else { longest.max(ui.available_width()) };
        let (_, _) = ui.allocate_exact_size(vec2(width, total.max(viewport.height())), Sense::hover());
        let clip = ui.clip_rect();
        let select_rect = Rect::from_min_max(pos2((clip.left() + gutter).min(clip.right()), clip.top()), clip.max);
        let selection_color = super::vs_themes::selection().unwrap_or_else(|| ACCENT.gamma_multiply(0.27));
        let mut selection = PreviewSelection::new(ui, id.with("selection"), select_rect, revision, [text, text], 1);
        let origin = ui.min_rect().min;
        let onscreen = if let Some(tops) = &tops {
            visible_rows(tops, viewport.top(), viewport.bottom())
        } else {
            let start = ((viewport.top() / height).floor() as usize).min(rows);
            let end = ((viewport.bottom() / height).ceil() as usize).min(rows);
            start..end.max(start)
        };
        for row in onscreen {
            let top = row_top(row);
            let y = origin.y + top;
            let Some(i) = line_at(row) else { continue };
            let Some(line) = index.line(text, i).or_else(|| (i == index.count && i < count).then(|| &text[text.len()..])) else { continue };
            if view.removed.get(i) == Some(&true) || view.added.get(i) == Some(&true) {
                let rect = Rect::from_min_size(pos2(origin.x, y), vec2(width, row_top(row + 1) - top));
                let color = if view.removed.get(i) == Some(&true) { BAD } else { GOOD };
                ui.painter().rect_filled(rect, 0, color.gamma_multiply(0.2));
            }
            if prefs.numbers {
                ui.painter().text(pos2(origin.x + gutter - 8.0, y + height / 2.0), Align2::RIGHT_CENTER, (i + 1).to_string(), font.clone(), c.white(0.33));
            }
            if let Some(git) = view.git.as_deref_mut() {
                git.paint(ui, id, i, pos2(origin.x, y), height);
            }
            if let Some(folds) = view.folds.as_deref() && folds.foldable(i) {
                let rect = Rect::from_min_size(pos2(origin.x + git_width, y), vec2(16.0, height));
                let response = ui.interact(rect, id.with(("fold_line", i)), Sense::click());
                let collapsed = folds.collapsed(i);
                let action = if collapsed { "unfold" } else { "fold" };
                response.widget_info(|| egui::WidgetInfo::labeled(
                    egui::Role::Button, ui.is_enabled(), tr!("diff-fold-line", action = action, line = i + 1)
                ));
                widgets::chevron(ui, rect, !collapsed, 12.0, if response.hovered() || collapsed { c.fg } else { c.fg3 });
                widgets::focus_ring(ui, &response, rect.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
                if response.clicked() {
                    toggle = Some(i);
                }
            }
            let marks = hit.and_then(|hit| hit.mark(i, line));
            let mut job = highlight::job(line, runs.as_ref().and_then(|runs| runs.get(i)), c.white(0.85), font.clone(), marks.as_slice());
            if wrap {
                job.wrap = egui::text::TextWrapping { max_width: columns as f32 * cw + 0.5, break_anywhere: true, ..Default::default() };
                for section in &mut job.sections {
                    section.format.line_height = Some(height);
                }
            }
            super::fonts::compose_emoji(&mut job, compose_emoji);
            let g = ui.painter().layout_job(job);
            let top = if wrap { y } else { y + height / 2.0 - g.size().y / 2.0 };
            let pos = pos2(origin.x + gutter + 8.0, top);
            let row_rect = Rect::from_min_max(pos2(origin.x + gutter, y), pos2(origin.x + width, y + row_top(row + 1) - row_top(row)));
            let painter = ui.painter().with_clip_rect(row_rect.intersect(ui.clip_rect()));
            selection.line(&painter, row_rect, &g, pos, line, line.as_ptr().addr() - text.as_ptr().addr(), 1, selection_color);
            ui.painter().galley(pos, g.clone(), c.fg);
            if let Some(label) = view.blame.and_then(|rows| rows.get(i)) {
                inline_blame::paint(ui, &painter, label, pos.x + g.size().x, y + height / 2.0);
            }
            if prefs.guides || prefs.whitespace != display_aids::Whitespace::None {
                display_aids::paint(&painter, &g, pos, 0..g.rows.len(), &display_aids::Aids {
                    guides: prefs.guides, whitespace: prefs.whitespace, tab: prefs.tab, color: c.line,
                });
            }
            if let Some(report) = &unicode {
                let painter = ui.painter().with_clip_rect(row_rect.intersect(ui.clip_rect()));
                unicode_highlight::paint(ui, id.with(("unicode", i)), &painter, &g, pos,
                    report.line(i), 0, 0..usize::MAX, prefs.syntax, unicode_highlight::ink(dark));
            }
        }
        let syntax = runs.as_deref().map_or(&[][..], Vec::as_slice);
        selection.finish(ui, [syntax; 2], c.fg, |ui| {
            if let Some(folds) = view.folds.as_deref().filter(|folds| folds.any()) {
                ui.separator();
                if ui.button(tr!("diff-fold-all")).clicked() {
                    fold_all = Some(true);
                    ui.close();
                }
                if ui.add_enabled(folds.has_collapsed(), egui::Button::new(tr!("diff-unfold-all"))).clicked() {
                    fold_all = Some(false);
                    ui.close();
                }
            }
        });
    });
    if let Some(folds) = view.folds {
        if let Some(row) = toggle {
            folds.toggle(row);
        }
        match fold_all {
            Some(true) => folds.fold_all(),
            Some(false) => folds.unfold_all(),
            None => {}
        }
        if toggle.is_some() || fold_all.is_some() {
            ui.ctx().request_repaint();
        }
    }
    split_view::Pane {
        scroll: split_view::Scroll::from_output(&output),
        lines: tops.map_or(split_view::LineTops::Fixed(height), split_view::LineTops::Consecutive),
        inset: 0.0,
    }
}

struct ImageSide {
    image: egui::Image<'static>,
    dimensions: Option<(u32, u32)>,
}

impl ImageSide {
    fn read(key: &str, side: &str, url: &str) -> Option<Self> {
        use std::hash::{Hash, Hasher};
        let bytes = data_url_bytes(url)?;
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut hash);
        let uri = preview_uri(key, side, hash.finish(), &bytes);
        let dimensions = image::ImageReader::new(std::io::Cursor::new(&bytes))
            .with_guessed_format().ok().and_then(|reader| reader.into_dimensions().ok());
        let image = egui::Image::from_bytes(uri, bytes).fit_to_fraction(Vec2::splat(1.0));
        Some(Self { image, dimensions })
    }

    fn dimensions_label(&self) -> Option<String> {
        self.dimensions.map(|(width, height)| format!("{width} × {height} px"))
    }
}

#[derive(Clone)]
struct ImageCompare {
    zoom_percent: Option<u16>,
    pan: Vec2,
    overlay: bool,
    opacity: u8,
}

impl Default for ImageCompare {
    fn default() -> Self {
        Self { zoom_percent: None, pan: Vec2::ZERO, overlay: false, opacity: 50 }
    }
}

fn image_diff(ui: &mut Ui, tab: u64, key: &str, images: &[Option<ImageSide>; 2]) {
    let id = ui.scope_id().with(("compare-images", tab, key));
    let mut view = ui.data_mut(|data| data.get_temp::<ImageCompare>(id)).unwrap_or_default();
    let both = images.iter().all(Option::is_some);
    view.overlay &= both;
    ui.horizontal_wrapped(|ui| {
        if both {
            let items = [(None, tr!("diff-side-by-side")), (None, tr!("diff-overlay"))];
            if let Some(i) = widgets::segmented(ui, id.with("layout"), None, crate::app::theme::size::CONTROL_SM, &items, usize::from(view.overlay)) {
                view.overlay = i == 1;
            }
            ui.add_space(crate::app::theme::space::SM);
        }
        if widgets::toggle_chip(ui, view.zoom_percent.is_none(), None, tr!("diff-fit"), crate::app::theme::size::CONTROL_SM).clicked() {
            view.zoom_percent = None;
            view.pan = Vec2::ZERO;
        }
        if widgets::button(ui, Kind::Default, None, tr!("diff-actual-size"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("diff-show-one-image-pixel-per-screen")).clicked() {
            view.zoom_percent = Some(100);
            view.pan = Vec2::ZERO;
        }
        let mut zoom = view.zoom_percent.unwrap_or(100);
        let zoom_slider = egui::Slider::new(&mut zoom, 10..=400).suffix("%").text(tr!("diff-linked-zoom")).show_value(view.zoom_percent.is_some());
        if ui.add(zoom_slider).changed() {
            view.zoom_percent = Some(zoom);
        }
        if view.overlay {
            ui.add_space(crate::app::theme::space::SM);
            ui.add(egui::Slider::new(&mut view.opacity, 0..=100).suffix("%").text(tr!("diff-after-opacity")));
        }
    });
    ui.add_space(crate::app::theme::space::SM);

    // Resolve cached textures at a bounded SVG raster size. Raster image sizes use the file
    // headers, so fit and 100% are independent of the panel width and desktop scaling.
    let textures = images.each_ref().map(|side| side.as_ref().map(|side| {
        side.image.load_for_size(ui.ctx(), Vec2::splat(1024.0 / ui.pixels_per_point()))
    }));
    let sizes = std::array::from_fn::<_, 2, _>(|index| {
        let pixels = images[index].as_ref().and_then(|side| side.dimensions);
        pixels.map(|(width, height)| vec2(width as f32, height as f32)).or_else(|| {
            textures[index].as_ref()?.as_ref().ok()?.size()
        }).unwrap_or(Vec2::ZERO)
    });
    let world = sizes[0].max(sizes[1]);
    let gap = 8.0;
    let width = ui.available_width();
    let canvas_width = if view.overlay { width } else { (width - gap) / 2.0 }.max(1.0);
    let canvas_height = (ui.available_height() - 26.0).max(1.0);
    let canvas = vec2(canvas_width, canvas_height);
    let usable = (canvas - Vec2::splat(20.0)).max(Vec2::splat(1.0));
    let fit = (usable.x / world.x.max(1.0)).min(usable.y / world.y.max(1.0));
    let scale = view.zoom_percent.map(|zoom| f32::from(zoom) / 100.0 / ui.pixels_per_point()).unwrap_or(fit);
    let pan_limit = ((world * scale - canvas) * 0.5).max(Vec2::ZERO);
    let label = |index: usize| {
        let side = if index == 0 { tr!("diff-before") } else { tr!("diff-after") };
        images[index].as_ref().and_then(ImageSide::dimensions_label)
            .map_or_else(|| side.to_owned(), |dimensions| format!("{side}  ·  {dimensions}"))
    };
    let mut rectangles = Vec::with_capacity(2);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let panels = if view.overlay { 1 } else { 2 };
        for index in 0..panels {
            ui.vertical(|ui| {
                ui.allocate_ui_with_layout(vec2(canvas_width, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let heading = if view.overlay { format!("{}     /     {}", label(0), label(1)) } else { label(index) };
                    ui.add(egui::Label::new(egui::RichText::new(&heading).size(text::SMALL).color(p().fg2)).truncate()).tip(heading);
                });
                let (rect, response) = ui.allocate_exact_size(canvas, Sense::drag());
                if pan_limit != Vec2::ZERO {
                    view.pan += response.drag_delta();
                    response.on_hover_cursor(egui::CursorIcon::Grab).tip(tr!("diff-drag-to-pan-both-images"));
                }
                rectangles.push(rect);
            });
        }
    });
    view.pan = view.pan.clamp(-pan_limit, pan_limit);
    for (index, rect) in rectangles.into_iter().enumerate() {
        let painter = ui.painter().with_clip_rect(rect);
        paint_image_backdrop(&painter, rect);
        let origin = rect.center() + view.pan - world * scale * 0.5;
        let sides: &[usize] = if view.overlay { &[0, 1] } else if index == 0 { &[0] } else { &[1] };
        for &side in sides {
            match &textures[side] {
                Some(Ok(egui::load::TexturePoll::Ready { texture })) => {
                    let opacity = if view.overlay && side == 1 { f32::from(view.opacity) / 100.0 } else { 1.0 };
                    painter.image(texture.id, Rect::from_min_size(origin, sizes[side] * scale),
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(opacity));
                }
                state => {
                    let message = match state {
                        None => tr!("diff-no-image"),
                        Some(Ok(_)) => tr!("diff-loading-image"),
                        Some(Err(_)) => tr!("diff-could-not-preview-this-image"),
                    };
                    painter.text(rect.center(), Align2::CENTER_CENTER, message, FontId::proportional(text::SMALL), p().fg3);
                }
            }
        }
        painter.rect_stroke(rect, CornerRadius::same(crate::app::theme::radius::SM), Stroke::new(1.0, p().white(0.1)), StrokeKind::Inside);
    }
    ui.data_mut(|data| data.insert_temp(id, view));
}

fn paint_image_backdrop(painter: &egui::Painter, rect: Rect) {
    let cell = 16.0;
    // A checkerboard behind transparent images, one shade either side of the canvas.
    let c = crate::app::theme::p();
    let (a, b) = (c.app.lerp_to_gamma(c.white(1.0), 0.06), c.app.lerp_to_gamma(c.white(1.0), 0.02));
    painter.rect_filled(rect, CornerRadius::ZERO, b);
    for row in 0..(rect.height() / cell).ceil() as usize {
        for col in (row % 2..(rect.width() / cell).ceil() as usize).step_by(2) {
            let at = pos2(rect.left() + col as f32 * cell, rect.top() + row as f32 * cell);
            painter.rect_filled(Rect::from_min_size(at, Vec2::splat(cell)), CornerRadius::ZERO, a);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn wrapped_rows_take_their_screen_lines() {
        use super::{row_tops, visible_rows, wrapped_lines, LINE};
        assert_eq!(wrapped_lines("", 10), 1);
        assert_eq!(wrapped_lines("0123456789", 10), 1);
        assert_eq!(wrapped_lines("0123456789a", 10), 2);
        assert_eq!(wrapped_lines("\tab", 4), 2);
        let tops = row_tops(3, |r| [1, 3, 1][r]);
        assert_eq!(tops, vec![0.0, LINE, LINE * 4.0, LINE * 5.0]);
        // The tall second row is shown while any of its lines are in view.
        assert_eq!(visible_rows(&tops, LINE * 2.0, LINE * 3.0), 1..2);
        assert_eq!(visible_rows(&tops, 0.0, LINE * 10.0), 0..3);
        assert_eq!(visible_rows(&tops, LINE * 4.5, LINE * 10.0), 2..3);
    }

    #[test]
    fn f7_and_shift_f7_ask_for_the_next_and_previous_change_in_a_diff() {
        use super::App;
        use crate::app::repo::DiffTarget;
        use gitcraft_core::git::DiffSource;
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        assert_eq!(app.keys_of("repo:nextChange").as_deref(), Some("F7"));
        assert_eq!(app.keys_of("repo:previousChange").as_deref(), Some("Shift+F7"));
        let tab = 9;
        app.ensure_repo(tab, "change-navigation-fixture");
        let request = |app: &App| app.repos[&tab].diff_ui.change_request;

        app.request_change(tab, true);
        assert_eq!(request(&app), None, "nothing to move through without a diff");
        app.repos.get_mut(&tab).unwrap().ui.diff =
            Some(DiffTarget { source: DiffSource::Unstaged, file: "a.txt".into(), untracked: false, parent: None });
        app.request_change(tab, true);
        assert_eq!(request(&app), Some(true));
        app.request_change(tab, false);
        assert_eq!(request(&app), Some(false));
        let r = app.repos.get_mut(&tab).unwrap();
        r.diff_ui.change_request = None;
        r.diff_ui.file_view = true;
        app.request_change(tab, true);
        assert_eq!(request(&app), None, "the file view has no changes to step through");
    }

    #[test]
    fn editor_preferences_and_saves_follow_editorconfig_unless_turned_off() {
        use super::{App, DiffCache};
        use crate::app::repo::DiffTarget;
        use gitcraft_core::editorconfig::{EditorConfig, IndentStyle};
        use gitcraft_core::files::SaveFormat;
        use gitcraft_core::git::DiffSource;
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let tab = 7;
        app.ensure_repo(tab, "editorconfig-fixture");
        let open = |app: &mut App, file: &str| {
            app.repos.get_mut(&tab).unwrap().diff_ui.target =
                Some(DiffTarget { source: DiffSource::Unstaged, file: file.into(), untracked: false, parent: None });
        };
        let cache = DiffCache {
            editorconfig: EditorConfig { indent_style: Some(IndentStyle::Tab), tab_width: Some(8), ..Default::default() },
            ..Default::default()
        };

        open(&mut app, "src/main.rs");
        let format = app.save_format(tab, SaveFormat { utf8_bom: true, ..Default::default() });
        assert!(format.utf8_bom && format.editorconfig && !format.trim_whitespace, "EditorConfig on, trimming off by default");
        let prefs = app.file_editor_prefs(&app.ctx, Some(&cache));
        assert!(prefs.hard_tabs);
        assert_eq!(prefs.tab, 8);

        app.settings.set("editorTrimWhitespace", true);
        assert!(app.save_format(tab, SaveFormat::default()).trim_whitespace);
        open(&mut app, "docs/README.md");
        assert!(!app.save_format(tab, SaveFormat::default()).trim_whitespace, "Markdown keeps its line-break spaces");

        app.settings.set("editorConfig", false);
        assert!(!app.save_format(tab, SaveFormat::default()).editorconfig);
        let prefs = app.file_editor_prefs(&app.ctx, Some(&cache));
        assert!(!prefs.hard_tabs, "turned off, the file's EditorConfig is ignored");
    }
}

/// `range` of `from`, moved to the same non-whitespace characters of `to` (the same text apart from whitespace).
fn remap_ignoring_whitespace(range: &std::ops::Range<usize>, from: &str, to: &str) -> Option<std::ops::Range<usize>> {
    let before = from.get(..range.start)?.chars().filter(|c| !c.is_whitespace()).count();
    let inside = from.get(range.clone())?.chars().filter(|c| !c.is_whitespace()).count();
    if inside == 0 {
        return None;
    }
    let mut seen = 0;
    let (mut start, mut end) = (None, None);
    for (at, c) in to.char_indices().filter(|(_, c)| !c.is_whitespace()) {
        if seen == before {
            start = Some(at);
        }
        seen += 1;
        if seen == before + inside {
            end = Some(at + c.len_utf8());
            break;
        }
    }
    Some(start?..end?)
}

/// The cache name of a previewed picture. egui's loaders pick a decoder from the extension, so an SVG's name ends in
/// `.svg`, after the content hash that keeps a changed picture from being shown from the cache.
fn preview_uri(key: &str, side: impl std::fmt::Display, id: u64, bytes: &[u8]) -> String {
    let svg = key.to_ascii_lowercase().ends_with(".svg") || bytes.iter().take(2048).copied().collect::<Vec<u8>>().windows(4).any(|w| w.eq_ignore_ascii_case(b"<svg"));
    format!("bytes://{key}-{side}-{id:016x}{}", if svg { ".svg" } else { "" })
}

/// Whether File View can show this file rendered as Markdown.
fn is_markdown(file: &str) -> bool {
    let lower = file.to_ascii_lowercase();
    [".md", ".markdown", ".mdown", ".mkd"].iter().any(|ext| lower.ends_with(ext))
}
