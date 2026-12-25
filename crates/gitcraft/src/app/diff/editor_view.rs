//! Editable file and comparison surfaces backed by one working-folder draft.

use super::cursor_history::{CursorHistory, Direction};
use super::unicode_highlight::{self, Report};
use super::{
    ACCENT, App, BAD, DiffUi, FileHighlightKey, FileLines, FileRevision, GOOD, GUTTER, ParseCache,
    REMOVED, VIRTUAL_PREVIEW_THRESHOLD, editing, editor_id, file_lines, folding, highlight,
    git_gutter::{Change, GitGutter}, minimap, p,
    go_to,
    split_view::{self, LineTops, Pane, Scroll, Sync},
    syntax_runs, widgets,
};
use crate::app::highlight::Runs;
use crate::app::theme::WARN;
use crate::app::textdiff::Comparison;
use egui::{Align2, FontId, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use std::borrow::Cow;
use std::cell::Cell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::sync::{Arc, Weak};

/// Preferences > Editor, as the file editor uses them.
#[derive(Clone)]
pub struct EditorPrefs {
    pub font: FontId,
    /// Tab inserts spaces up to the next multiple of this.
    pub tab: usize,
    /// New lines typed or pasted are CRLF.
    pub crlf: bool,
    /// Tab and indentation insert a tab character instead of spaces.
    pub hard_tabs: bool,
    pub syntax: bool,
    pub numbers: bool,
    pub minimap: bool,
    /// The first lines of the blocks around the top of the editor stay in view.
    pub sticky: bool,
    /// Lines at each indentation level.
    pub guides: bool,
    /// Which spaces and tabs get a mark.
    pub whitespace: super::display_aids::Whitespace,
}

impl EditorPrefs {
    /// These preferences as a file's EditorConfig changes them: its indentation, and the line
    /// endings of new lines.
    pub(in crate::app) fn follow(mut self, config: &gitcraft_core::editorconfig::EditorConfig) -> Self {
        use gitcraft_core::editorconfig::IndentStyle;
        if let Some(style) = config.indent_style {
            self.hard_tabs = style == IndentStyle::Tab;
        }
        let width = if self.hard_tabs { config.tab_width.or(config.indent_size) } else { config.indent_size.or(config.tab_width) };
        if let Some(width) = width {
            self.tab = width.clamp(1, 64);
        }
        if let Some(ending) = config.end_of_line {
            self.crlf = ending == gitcraft_core::files::LineEnding::Crlf;
        }
        self
    }
}

pub(super) fn editor_line_height(font: &FontId) -> f32 {
    (font.size * 1.5).round()
}

impl App {
    pub(in crate::app) fn editor_prefs(&self, ctx: &egui::Context) -> EditorPrefs {
        let size = (self.settings.num("editorFontSize", 12.0) as f32).clamp(8.0, 32.0);
        let name = self.settings.string("editorFontFamily", "");
        EditorPrefs {
            font: crate::app::fonts::preferred(ctx, &name, size),
            tab: (self.settings.num("editorTabSize", 4.0) as usize).clamp(1, 16),
            crlf: self
                .settings
                .string("editorEol", if cfg!(windows) { "crlf" } else { "lf" })
                == "crlf",
            hard_tabs: false,
            syntax: self.settings.flag("editorSyntax", true),
            numbers: self.settings.flag("editorLineNumbers", true),
            minimap: self.settings.flag("editorMinimap", true),
            sticky: self.settings.flag("editorStickyScroll", true),
            guides: self.settings.flag("editorIndentGuides", true),
            whitespace: super::display_aids::Whitespace::from_setting(&self.settings.string("editorWhitespace", "none")),
        }
    }
}

pub(super) struct FileEditor<'a> {
    pub(super) file: &'a str,
    pub(super) base: &'a str,
    pub(super) generation: u64,
    pub(super) wrap: bool,
    pub(super) dark: bool,
    pub(super) prefs: &'a EditorPrefs,
    pub(super) editable: bool,
    pub(super) changed: &'a [bool],
    pub(super) removed: &'a [folding::RemovedLine<'a>],
    pub(super) old_runs: &'a [Runs],
    pub(super) jump: Option<usize>,
    pub(super) scroll: Option<f32>,
    pub(super) spacers: bool,
}

pub(super) fn file_editor(ui: &mut Ui, d: &mut DiffUi, file: FileEditor<'_>) {
    show_file_editor(ui, d, file, false, None, None);
}

fn show_file_editor(
    ui: &mut Ui,
    d: &mut DiffUi,
    mut file: FileEditor<'_>,
    track_scroll: bool,
    old_unicode: Option<&Report>,
    comparison: Option<&Comparison>,
) -> Pane {
    let shown = d.draft.as_deref().unwrap_or(file.base);
    let revision = (file.generation, d.draft.as_ref().map(|_| d.edits));
    let mut reveal = d.find.bar(ui, shown, revision);
    if file.editable
        && let Some((updated, caret)) = d.find.replace_bar(ui, shown)
    {
        let id = editor_id(d.editor);
        let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let mut undo = state.undoer();
        undo.add_undo(&(
            state.cursor.char_range().unwrap_or_default(),
            shown.to_owned(),
        ));
        let cursor = egui::text::CCursorRange::one(egui::text::CCursor::new(caret));
        undo.add_undo(&(cursor, updated.clone()));
        state.set_undoer(undo);
        state.cursor.set_char_range(Some(cursor));
        state.store(ui.ctx(), id);
        d.find.replaced(&updated, caret);
        d.folds.unfold_all();
        d.editor_positions = None;
        d.cursors.clear();
        d.edits += 1;
        d.draft = Some(updated);
        reveal = false;
    }
    let shown = d.draft.as_deref().unwrap_or(file.base);
    let revision = (file.generation, d.draft.as_ref().map(|_| d.edits));
    // File and conflict editors share this path, including the virtual preview.
    if let Some((line, column)) = d.outline.selected.take() && file.jump == Some(line) {
        d.go_to.refine_target(line, column);
    }
    if d.go_to.is_open() && let Some(line) = d.go_to.bar(ui, go_to::line_count(shown)) {
        file.jump = Some(line);
    }
    if file.editable
        && std::path::Path::new(file.file)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
    {
        if d.json_check
            .as_ref()
            .is_none_or(|(checked, _)| *checked != revision)
        {
            d.json_check = Some((revision, json_syntax_error(shown)));
        }
        if let Some((_, Some(error))) = &d.json_check {
            ui.label(egui::RichText::new(tr!("diff-json-syntax-error", error = error)).color(REMOVED));
        }
    }
    if file.editable || shown.len() <= VIRTUAL_PREVIEW_THRESHOLD {
        editor(ui, d, file, revision, reveal, track_scroll, old_unicode, comparison)
    } else {
        d.folds.update(revision, file.file, shown, file.prefs.tab);
        if let Some(line) = file.jump {
            d.folds.reveal(line);
        }
        if reveal && let Some(hit) = d.find.hit() {
            d.folds.reveal(hit.line);
        }
        file_lines(
            ui,
            file.file,
            shown,
            file.wrap,
            file.dark,
            file.prefs,
            d.editor,
            revision,
            d.find.hit(),
            reveal,
            FileLines {
                blame: d.inline_blame.lines(revision.0, d.draft.is_some()),
                jump: file.jump,
                git: Some(&mut d.git_gutter),
                added: file.changed,
                scroll: file.scroll,
                jump_column: d.go_to.take_cursor().map(|(_, column)| column),
                folds: Some(&mut d.folds),
                ..Default::default()
            },
        )
    }
}

pub(super) fn split_ratio(ui: &Ui, id: egui::Id, rect: Rect) -> f32 {
    let id = id.with("split_size");
    let mut ratio: f32 = ui.data_mut(|data| data.get_temp(id)).unwrap_or(0.5);
    let x = rect.left() + rect.width() * ratio;
    let handle = Rect::from_min_max(pos2(x - 4.0, rect.top()), pos2(x + 4.0, rect.bottom()));
    let response = ui
        .interact(handle, id, Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    response.widget_info(|| {
        egui::WidgetInfo::slider(ui.is_enabled(), f64::from(ratio), tr!("diff-resize-comparison-panes"))
    });
    if response.clicked() {
        response.request_focus();
    }
    if response.dragged()
        && let Some(pointer) = response.interact_pointer_pos()
        && rect.width() > 0.0
    {
        ratio = (pointer.x - rect.left()) / rect.width();
    }
    if response.has_focus() {
        ratio += ui.input_mut(|input| {
            if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                -0.025
            } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                0.025
            } else {
                0.0
            }
        });
    }
    ratio = ratio.clamp(0.23, 0.77);
    ui.data_mut(|data| data.insert_temp(id, ratio));
    ratio
}

#[allow(clippy::too_many_arguments)]
pub(super) fn edit_comparison(
    ui: &mut Ui,
    id: egui::Id,
    mode: &str,
    original: &str,
    comparison: Option<&Comparison>,
    previous: Option<&Comparison>,
    hl: &(bool, Vec<Runs>, Vec<Runs>),
    reports: Option<&super::ComparisonUnicode>,
    mut file: FileEditor<'_>,
    d: &mut DiffUi,
    nav: (bool, bool),
    search: Option<(&super::FileVersions, super::Matching)>,
) {
    let mut old_jump = None;
    let [removed, added] = comparison.map_or([&[][..]; 2], |cmp| {
        [&cmp.split_index.changed[0], &cmp.split_index.changed[1]]
    });
    if let Some(cmp) = comparison
        && (nav.0 || nav.1)
        && !cmp.split_changes.is_empty()
    {
        let last = cmp.split_changes.len() - 1;
        let at = d
            .comparison_change
            .map(|i| {
                if nav.0 {
                    (i + 1) % (last + 1)
                } else if i > 0 {
                    (i - 1).min(last)
                } else {
                    last
                }
            })
            .unwrap_or(if nav.0 { 0 } else { last });
        d.comparison_change = Some(at);
        let row = cmp.split_changes[at];
        old_jump = cmp.split[row..]
            .iter()
            .find_map(|r| r.left)
            .or_else(|| cmp.old.len().checked_sub(1));
        file.jump = cmp.split[row..]
            .iter()
            .find_map(|r| r.right)
            .or_else(|| cmp.new.len().checked_sub(1));
    }
    if mode != "split" {
        let mut old_lines = Vec::new();
        if let Some(cmp) = comparison {
            let mut before = None;
            for row in cmp.rows.iter().rev() {
                if let Some(new) = row.new {
                    before = Some(new);
                } else if let Some(old) = row.old {
                    old_lines.push(folding::RemovedLine {
                        before,
                        number: old,
                        text: &cmp.old[old],
                    });
                }
            }
            old_lines.reverse();
        }
        show_file_editor(
            ui,
            d,
            FileEditor {
                changed: added,
                removed: &old_lines,
                old_runs: &hl.1,
                ..file
            },
            false,
            reports.map(|pair| pair[0].as_ref()),
            comparison,
        );
        return;
    }

    // Keep the last alignment while the background comparison catches up with typing.
    let scroll_comparison = comparison.or(previous);
    let read_only = !file.editable;
    let search = search.zip(comparison).filter(|_| read_only && d.find.open);
    let (search_original, reveal) = match search {
        Some(((versions, matching), cmp)) => super::comparison_find(ui, d, versions, cmp, matching, file.generation),
        None => (false, false),
    };
    let full = ui.available_rect_before_wrap();
    let (rect, overview) = split_view::reserve_ruler(full);
    let x = rect.left() + rect.width() * split_ratio(ui, id, rect);
    let half_gap = (rect.width() * 0.04).clamp(0.0, 3.0);
    let left = Rect::from_min_max(rect.min, pos2(x - half_gap, rect.bottom()));
    let right = Rect::from_min_max(pos2(x + half_gap, rect.top()), rect.max);
    let mut old = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("split_original")
            .max_rect(left),
    );
    let mut modified = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("split_modified")
            .max_rect(right),
    );
    old.set_clip_rect(ui.clip_rect().intersect(left));
    modified.set_clip_rect(ui.clip_rect().intersect(right));
    ui.painter()
        .vline(x, rect.y_range(), Stroke::new(1.0, p().line));
    old.label(tr!("diff-original"));
    modified.label(tr!("diff-modified"));

    // Retain the exactly aligned rows used for small unwrapped edits. Large or wrapped
    // documents stay in their own layouts and scroll together by corresponding logical line.
    let aligned = !read_only && !file.wrap
        && !d.folds.has_collapsed()
        && d.draft
            .as_deref()
            .unwrap_or(file.base)
            .len()
            .max(original.len())
            <= VIRTUAL_PREVIEW_THRESHOLD
        && scroll_comparison.is_some();
    let mut rows = Vec::new();
    let mut gaps = Vec::new();
    if aligned && let Some(cmp) = scroll_comparison {
        let mut before = None;
        for row in cmp.split.iter().rev() {
            if let Some(new) = row.right {
                before = Some(new);
            } else if let Some(old) = row.left {
                gaps.push(folding::RemovedLine {
                    before,
                    number: old,
                    text: "",
                });
            }
            rows.push(row.left);
        }
        gaps.reverse();
        rows.reverse();
    }
    let sync_key = id.with(("edit_split_scroll", d.editor));
    let mut sync: Sync = ui
        .data_mut(|data| data.get_temp(sync_key))
        .unwrap_or_default();
    let [old_pending, new_pending] = sync.input();
    let old_pane = file_lines(
        &mut old,
        file.file,
        original,
        file.wrap,
        file.dark,
        file.prefs,
        d.editor,
        (file.generation, None),
        d.find.hit().filter(|_| search_original),
        search_original && reveal,
        FileLines {
            removed,
            blame: None,
            added: &[],
            report: reports.map(|pair| &pair[0]),
            git: None,
            aligned: aligned.then_some(rows.as_slice()),
            jump: old_jump,
            jump_column: None,
            scroll: old_pending,
            row_height: Some(editor_line_height(&file.prefs.font)),
            folds: None,
        },
    );
    // Split view has its own overview ruler, aligned or not, so its panes get no minimap.
    let split_prefs = EditorPrefs { minimap: false, ..file.prefs.clone() };
    let new_pane = if read_only {
        file_lines(
            &mut modified, file.file, d.draft.as_deref().unwrap_or(file.base),
            file.wrap, file.dark, &split_prefs, d.editor,
            (file.generation, d.draft.as_ref().map(|_| d.edits)),
            d.find.hit().filter(|_| search.is_some() && !search_original), !search_original && reveal,
            FileLines {
                git: Some(&mut d.git_gutter),
                added, jump: file.jump, scroll: new_pending,
                blame: d.inline_blame.lines(file.generation, d.draft.is_some()),
                report: reports.filter(|_| d.draft.is_none()).map(|pair| &pair[1]),
                row_height: Some(editor_line_height(&file.prefs.font)),
                ..Default::default()
            },
        )
    } else {
        show_file_editor(
        &mut modified,
        d,
        FileEditor {
            changed: added,
            removed: &gaps,
            scroll: new_pending,
            spacers: true,
            prefs: &split_prefs,
            ..file
        },
        !aligned,
        None,
        comparison,
        )
    };
    let panes = [&old_pane, &new_pane];
    let layout = id.with((
        (
            file.generation,
            d.edits,
            d.folds.generation(),
            aligned,
            file.wrap,
        ),
        scroll_comparison.map(|cmp| cmp.split.as_ptr().addr()),
        panes.map(|p| [p.scroll.viewport.to_bits(), p.scroll.total.to_bits()]),
        [
            left.width().to_bits(),
            right.width().to_bits(),
            ui.pixels_per_point().to_bits(),
        ],
        // Synchronizing again lines the follower up with the pane in front at once.
        d.split_unsynced,
    ));
    let preferred = usize::from(old_jump.is_some() || !ui.rect_contains_pointer(left));
    let map = |from: usize, to: usize, y: f32| {
        if aligned || y <= 0.0 {
            return y;
        }
        let anchor = panes[from].anchor(y);
        scroll_comparison.map_or_else(
            || panes[to].offset(anchor.0, anchor.1),
            |cmp| {
                // Before the comparison catches up with an edit, the other pane stays where it is.
                match split_view::mapped_position(&cmp.split_index, from, anchor, cmp.split.len()) {
                    Some(diff) => split_view::pane_offset(&cmp.split_index, to, diff, panes[to]),
                    None => panes[to].scroll.top,
                }
            },
        )
    };
    // Unsynchronized, each pane keeps its own place (the follower is mapped to where it is);
    // jumps to a change and ruler clicks still move both.
    let unsynced = d.split_unsynced;
    let follow = |from: usize, to: usize, y: f32| if unsynced { panes[to].scroll.top } else { map(from, to, y) };
    if sync.update(panes, layout, preferred, follow) {
        ui.ctx().request_repaint();
    }
    if let Some(cmp) = comparison {
        let leading = sync.leader(panes);
        let leader = panes[leading];
        let rows = cmp.split.len().max(1) as f32;
        let at = |y| {
            if aligned {
                y / editor_line_height(&file.prefs.font)
            } else {
                split_view::diff_position(
                    &cmp.split_index,
                    leading,
                    leader.anchor(y),
                    cmp.split.len(),
                )
            }
        };
        let viewport = (
            at(leader.scroll.top) / rows,
            at(leader.scroll.top + leader.scroll.viewport) / rows,
        );
        if let Some(fraction) = split_view::ruler(
            ui,
            id,
            overview,
            &cmp.split_index,
            viewport,
            layout,
            |row| row as f32 / rows,
        ) {
            let targets = [0, 1].map(|side| {
                let y = if aligned {
                    fraction * rows * editor_line_height(&file.prefs.font)
                } else {
                    split_view::pane_offset(&cmp.split_index, side, fraction * rows, panes[side])
                };
                panes[side].scroll.clamp(y)
            });
            sync.jump(targets, leading);
            ui.ctx().request_repaint();
        }
    }
    ui.data_mut(|data| data.insert_temp(sync_key, sync));
}

/// The byte where character `at` starts.
fn byte_at(text: &str, at: usize) -> usize {
    text.char_indices().nth(at).map_or(text.len(), |(b, _)| b)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PresentationKey {
    revision: FileRevision,
    folds: u64,
    removed: u64,
}

struct EditorPresentation {
    key: PresentationKey,
    positions: Arc<folding::Positions>,
    text: Option<String>,
}

fn fingerprint(value: &(impl Hash + ?Sized)) -> u64 {
    let mut hash = DefaultHasher::new();
    value.hash(&mut hash);
    hash.finish()
}

fn presentation(
    cached: &mut Option<Arc<EditorPresentation>>,
    revision: FileRevision,
    text: &str,
    folds: &folding::Folds,
    removed: &[folding::RemovedLine<'_>],
) -> Arc<EditorPresentation> {
    let key = PresentationKey {
        revision,
        folds: folds.generation(),
        removed: fingerprint(removed),
    };
    if let Some(cached) = cached.as_ref().filter(|cached| cached.key == key) {
        return cached.clone();
    }
    let visible = folding::Projection::with_removed(text, folds, removed);
    let next = Arc::new(EditorPresentation {
        key,
        positions: Arc::new(visible.positions),
        text: match visible.text {
            Cow::Borrowed(_) => None,
            Cow::Owned(text) => Some(text),
        },
    });
    *cached = Some(next.clone());
    next
}

struct SplitLineCache {
    galley: Weak<egui::Galley>,
    projection: Arc<EditorPresentation>,
    tops: Arc<Vec<(usize, f32)>>,
}

impl SplitLineCache {
    fn measure(galley: &Arc<egui::Galley>, projection: &Arc<EditorPresentation>) -> Self {
        let mut row = 0;
        let mut chars = 0;
        let mut tops = Vec::with_capacity(projection.positions.lines.len());
        for line in &projection.positions.lines {
            while let Some(visual) = galley.rows.get(row) {
                let next = chars + visual.char_count_including_newline().0;
                if next > line.start || row + 1 == galley.rows.len() {
                    if line.removed.is_none() {
                        tops.push((line.original, visual.min_y()));
                    }
                    break;
                }
                chars = next;
                row += 1;
            }
        }
        Self {
            galley: Arc::downgrade(galley),
            projection: projection.clone(),
            tops: Arc::new(tops),
        }
    }
}

#[derive(Default)]
pub(in crate::app) struct EditorCache {
    presentation: Option<Arc<EditorPresentation>>,
    layout_job: Option<(LayoutKey, Arc<egui::text::LayoutJob>)>,
    syntax: ParseCache<FileHighlightKey, Vec<Runs>>,
    unicode: ParseCache<FileRevision, Report>,
    brackets: ParseCache<FileRevision, std::collections::BTreeMap<usize, usize>>,
    wrapped_rows: Option<(Arc<egui::Galley>, Vec<usize>)>,
    split_lines: Option<SplitLineCache>,
    cursor_history: CursorHistory,
}

fn visible_editor_rows(
    out: &egui::text_edit::TextEditOutput,
    cached: &mut Option<(Arc<egui::Galley>, Vec<usize>)>,
    positions: &folding::Positions,
    wrap: bool,
    clip: Rect,
) -> (Range<usize>, Range<usize>) {
    let rows = &out.galley.rows;
    let start = rows.partition_point(|row| row.max_y() + out.galley_pos.y < clip.top());
    let end = rows.partition_point(|row| row.min_y() + out.galley_pos.y <= clip.bottom());
    let starts = if !wrap && rows.len() == positions.lines.len() {
        None
    } else {
        if cached
            .as_ref()
            .is_none_or(|(galley, _)| !Arc::ptr_eq(galley, &out.galley))
        {
            let mut chars = 0;
            let offsets = rows
                .iter()
                .map(|row| {
                    let first = chars;
                    chars += row.char_count_including_newline().0;
                    first
                })
                .collect();
            *cached = Some((out.galley.clone(), offsets));
        }
        cached.as_ref().map(|(_, offsets)| offsets)
    };
    let char_at = |row| {
        if let Some(starts) = starts {
            starts.get(row).copied()
        } else {
            positions
                .lines
                .get(row)
                .map(|line: &folding::Line| line.start)
        }
        .unwrap_or(usize::MAX)
    };
    (start..end, char_at(start)..char_at(end))
}

#[derive(PartialEq)]
struct LayoutKey {
    colors: u64,
    presentation: PresentationKey,
    font: FontId,
    dark: bool,
    syntax: bool,
    compose_emoji: bool,
    spacers: bool,
    added: u64,
    hit: Option<(usize, usize)>,
    ink: egui::Color32,
    base: egui::Color32,
}

fn plain_job(source: &str, font: &FontId, ink: egui::Color32) -> egui::text::LayoutJob {
    let height = editor_line_height(font);
    let mut job = egui::text::LayoutJob {
        first_row_min_height: height,
        ..Default::default()
    };
    job.append(
        source,
        0.0,
        egui::TextFormat {
            line_height: Some(height),
            ..egui::TextFormat::simple(font.clone(), ink)
        },
    );
    job
}

#[allow(clippy::too_many_arguments)]
fn editor_job(
    source: &str,
    positions: &folding::Positions,
    runs: &[Runs],
    old_runs: &[Runs],
    added: &[bool],
    spacers: bool,
    hit: Option<&super::find::Match>,
    font: &FontId,
    base: egui::Color32,
    ink: egui::Color32,
) -> egui::text::LayoutJob {
    if runs.is_empty()
        && old_runs.is_empty()
        && added.is_empty()
        && hit.is_none()
        && !positions.has_removed()
    {
        return plain_job(source, font, base);
    }
    let height = editor_line_height(font);
    let mut job = egui::text::LayoutJob {
        first_row_min_height: height,
        ..Default::default()
    };
    let mut lines = source.split('\n').peekable();
    let mut row = 0;
    while let Some(line) = lines.next() {
        let position = positions.lines.get(row);
        let original = position.map_or(row, |line| line.original);
        let old = position.and_then(|line| line.removed);
        let mark = old
            .is_none()
            .then(|| hit.and_then(|hit| hit.mark(original, line)))
            .flatten();
        let background = if old.is_some() && !spacers {
            Some((0..line.len(), BAD.gamma_multiply(0.23)))
        } else {
            (added.get(original) == Some(&true))
                .then_some((0..line.len(), GOOD.gamma_multiply(0.2)))
        };
        let marks: Vec<_> = mark.into_iter().chain(background).collect();
        let runs = if let Some(old) = old {
            old_runs.get(old)
        } else {
            runs.get(original)
        };
        let part = highlight::job(line, runs, base, font.clone(), &marks);
        for section in part.sections {
            let (a, b) = (section.byte_range.start.0, section.byte_range.end.0);
            job.append(
                &part.text[a..b],
                0.0,
                egui::TextFormat {
                    line_height: Some(height),
                    ..section.format
                },
            );
        }
        if lines.peek().is_some() {
            job.append(
                "\n",
                0.0,
                egui::TextFormat {
                    line_height: Some(height),
                    ..egui::TextFormat::simple(font.clone(), ink)
                },
            );
        }
        row += 1;
    }
    job
}

/// The editor: the working-folder copy with colours; Ctrl+S saves.
#[allow(clippy::too_many_arguments)]
fn editor(
    ui: &mut Ui,
    d: &mut DiffUi,
    view: FileEditor<'_>,
    revision: FileRevision,
    reveal: bool,
    track_scroll: bool,
    old_unicode: Option<&Report>,
    comparison: Option<&Comparison>,
) -> Pane {
    let FileEditor {
        file,
        base,
        wrap,
        dark,
        prefs,
        editable,
        changed: added,
        jump,
        mut removed,
        old_runs,
        scroll,
        spacers,
        ..
    } = view;
    let sticky_jump = d.sticky_jump.take();
    let c = p();
    let had_draft = d.draft.is_some();
    let mut text = d.draft.take().map_or(Cow::Borrowed(base), Cow::Owned);
    let id = editor_id(d.editor);
    let folded_id = id.with("folded");
    // Matches for the minimap, before this frame's typing: they follow on the next frame.
    let found = (prefs.minimap && !track_scroll)
        .then(|| d.find.match_lines(&text, revision))
        .flatten();
    let hit = d.find.hit();
    let mut changed = false;
    let mut go_to_caret = None;
    let mut reveal_caret = false;
    let mut restore_folds = None;
    let mut restore_scroll = None;
    let scope = ui.scope_id();
    d.editor_cache
        .cursor_history
        .update_revision(scope, revision);
    {
        d.folds.update(revision, file, &text, prefs.tab);
        let folded_focus =
            d.editor_positions.is_some() && ui.memory(|memory| memory.has_focus(folded_id));
        let expand_to_edit = folded_focus
            && !crate::app::dialog_open(ui.ctx())
            && ui.input(|input| {
                input.events.iter().any(|event| match event {
                    egui::Event::Key {
                        key,
                        modifiers,
                        pressed: true,
                        ..
                    } => {
                        editing::shortcut(*key, *modifiers)
                            || d.cursors.multiple() && editing::navigation(*key)
                            || (editable
                                && matches!(
                                    key,
                                    egui::Key::Enter
                                        | egui::Key::Backspace
                                        | egui::Key::Delete
                                        | egui::Key::Tab
                                        | egui::Key::Z
                                        | egui::Key::Y
                                ))
                    }
                    egui::Event::Text(_)
                    | egui::Event::Paste(_)
                    | egui::Event::Cut
                    | egui::Event::Ime(_) => editable,
                    _ => false,
                })
            });
        if expand_to_edit {
            if d.folds.has_collapsed()
                && !ui.input(|input| {
                    input
                        .events
                        .iter()
                        .any(|event| matches!(event, egui::Event::Ime(_)))
                })
            {
                restore_folds = Some((text.to_string(), d.folds.snapshot(&text)));
            }
            d.folds.unfold_all();
            removed = &[];
        } else if reveal && let Some(hit) = hit {
            d.folds.reveal(hit.line);
        } else if let Some(line) = jump {
            d.folds.reveal(line);
        }
        if let Some(line) = sticky_jump {
            d.folds.reveal(line);
            d.cursors.clear();
        }
        let projection = presentation(
            &mut d.editor_cache.presentation,
            revision,
            &text,
            &d.folds,
            removed,
        );
        let target = if projection.text.is_some() {
            folded_id
        } else {
            id
        };
        if let Some(previous) = d.editor_positions.take() {
            if (projection.text.is_none() || !Arc::ptr_eq(&previous, &projection.positions))
                && let Some(cursor) = egui::TextEdit::load_state(ui.ctx(), folded_id)
                    .and_then(|state| state.cursor.char_range())
            {
                let canonical = previous.in_document(cursor);
                set_editor_selection(
                    ui,
                    target,
                    projection.positions.in_view(canonical),
                    folded_focus,
                );
            }
        } else if projection.text.is_some()
            && let Some(cursor) =
                egui::TextEdit::load_state(ui.ctx(), id).and_then(|state| state.cursor.char_range())
        {
            let focus = ui.memory(|memory| memory.has_focus(id));
            set_editor_selection(ui, target, projection.positions.in_view(cursor), focus);
        }
        let history = &mut d.editor_cache.cursor_history;
        let undo_key = ui.memory(|memory| memory.has_focus(target))
            && !crate::app::dialog_open(ui.ctx())
            && ui.input_mut(|input| {
                let mut undo = false;
                input.events.retain(|event| {
                    let egui::Event::Key {
                        key: egui::Key::U,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                    else {
                        return true;
                    };
                    if modifiers.matches_exact(egui::Modifiers::COMMAND) {
                        undo = true;
                        return false;
                    }
                    // Windows AltGr can report Ctrl+Alt with a separate Text event.
                    cfg!(target_os = "macos") || !modifiers.ctrl
                });
                undo
            });
        let action = history
            .request
            .take()
            .or(undo_key.then_some(Direction::Undo));
        if let Some(selection) = action.and_then(|action| history.restore(action)) {
            set_editor_selection(
                ui,
                target,
                projection.positions.in_view(selection.primary),
                true,
            );
            d.cursors.restore_secondary(selection.secondary);
            restore_scroll = Some(selection.scroll);
        }
        // Go to Line puts the caret on the line it scrolls to, at the column or the line's end.
        if let Some((line, column)) = d.go_to.take_cursor()
            && let Some(row) = projection
                .positions
                .lines
                .iter()
                .find(|row| row.original == line && row.removed.is_none())
        {
            let length = text
                .split('\n')
                .nth(line)
                .map_or(0, |line| line.trim_end_matches('\r').chars().count());
            let caret = egui::text::CCursor::new(row.start + column.min(length));
            go_to_caret = Some(caret);
            d.cursors.clear();
            set_editor_selection(ui, target, egui::text::CCursorRange::one(caret), true);
        }
        if projection.text.is_some()
            && ui.memory(|memory| memory.has_focus(folded_id))
            && ui.input_mut(|input| {
                let before = input.events.len();
                input
                    .events
                    .retain(|event| !matches!(event, egui::Event::Copy));
                input.events.len() != before
            })
            && let Some(cursor) = egui::TextEdit::load_state(ui.ctx(), folded_id)
                .and_then(|state| state.cursor.char_range())
        {
            if removed.is_empty() || spacers || d.cursors.multiple() {
                editing::copy(
                    ui,
                    file,
                    &text,
                    projection.positions.in_document(cursor),
                    &d.cursors,
                    dark,
                    prefs.syntax,
                );
            } else {
                editing::copy(
                    ui,
                    file,
                    projection.text.as_deref().unwrap_or(&text),
                    cursor,
                    &d.cursors,
                    dark,
                    prefs.syntax,
                );
            }
        }
        if projection.text.is_none() {
            let effect = editing::input(
                ui,
                id,
                file,
                &mut text,
                &mut d.cursors,
                prefs,
                dark,
                editable,
            );
            changed = effect.changed;
            reveal_caret = effect.reveal_caret;
        }
    }
    let revision = if changed {
        (revision.0, Some(d.edits + 1))
    } else {
        revision
    };
    let syntax = syntax_runs(
        &mut d.editor_cache.syntax,
        ui.ctx(),
        (revision, dark, prefs.syntax, super::super::vs_themes::revision()),
        file,
        &text,
    );
    let unicode = d
        .editor_cache
        .unicode
        .get(ui.ctx(), revision, file, &text, Report::scan);
    if unicode.as_ref().is_some_and(|report| report.more)
        || old_unicode.is_some_and(|report| report.more)
    {
        unicode_highlight::caption(ui);
    }
    let runs = syntax.as_deref().map_or(&[][..], Vec::as_slice);
    let font = prefs.font.clone();
    let projection = presentation(
        &mut d.editor_cache.presentation,
        revision,
        &text,
        &d.folds,
        removed,
    );
    d.editor_positions = projection
        .text
        .as_ref()
        .map(|_| projection.positions.clone());
    let find_cursor = go_to_caret.or(hit
        .filter(|_| reveal)
        .and_then(|hit| text.get(..hit.start()))
        .map(|before| {
            let point =
                egui::text::CCursorRange::one(egui::text::CCursor::new(before.chars().count()));
            projection.positions.in_view(point).primary
        })
        ).or_else(|| {
            jump.and_then(|line| {
                projection
                    .positions
                    .lines
                    .iter()
                    .find(|row| row.original == line && row.removed.is_none())
                    .map(|row| egui::text::CCursor::new(row.start))
            })
        });
    // A sticky line clicked: the caret goes to the start of its line, which scrolls to the top.
    let sticky_cursor = sticky_jump.and_then(|line| {
        let lines = &projection.positions.lines;
        let at = lines.partition_point(|row| row.original < line);
        lines[at..]
            .iter()
            .take_while(|row| row.original == line)
            .find(|row| row.removed.is_none())
            .map(|row| egui::text::CCursor::new(row.start))
    });
    let mutations = Cell::new(0);
    let compose_emoji = crate::app::fonts::use_emoji_font(ui.ctx());
    let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, width: f32| {
        let source = buf.as_str();
        let mut job = if mutations.get() == 0 {
            let key = LayoutKey {
                colors: super::super::vs_themes::revision(),
                presentation: projection.key,
                font: font.clone(),
                dark,
                syntax: !runs.is_empty(),
                compose_emoji,
                spacers,
                added: fingerprint(added),
                hit: hit.map(|hit| (hit.start(), hit.len())),
                ink: c.fg,
                base: c.white(0.85),
            };
            if d.editor_cache
                .layout_job
                .as_ref()
                .is_none_or(|(old, _)| *old != key)
            {
                let mut job = editor_job(
                    source,
                    &projection.positions,
                    runs,
                    old_runs,
                    added,
                    spacers,
                    hit,
                    &font,
                    c.white(0.85),
                    c.fg,
                );
                crate::app::fonts::compose_emoji(&mut job, compose_emoji);
                d.editor_cache.layout_job = Some((key, Arc::new(job)));
            }
            (*d.editor_cache.layout_job.as_ref().expect("set above").1).clone()
        } else {
            // The widget just applied input. The next frame colors the new document revision.
            let mut job = plain_job(source, &font, c.white(0.85));
            crate::app::fonts::compose_emoji(&mut job, compose_emoji);
            job
        };
        if wrap {
            job.wrap.max_width = width;
        }
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let lines = projection.positions.lines.len().max(1);
    let folded = projection.text.is_some();
    let active_id = if folded { folded_id } else { id };
    // The unmodified document stays borrowed. Only the editable buffer can make it owned.
    let mut display = projection.text.as_deref().unwrap_or_default();
    let mut area = egui::ScrollArea::both()
        .id_salt(("editor", d.editor))
        .auto_shrink([false, false]);
    if let Some(offset) = scroll {
        area = area.vertical_scroll_offset(offset);
    }
    if let Some(offset) = restore_scroll {
        area = area.scroll_offset(offset);
    }
    // Split view has its own overview ruler for both panes.
    let (body, map) = minimap::reserve(ui.available_rect_before_wrap(), prefs.minimap && !track_scroll);
    let map_id = id.with("minimap");
    if let Some(rect) = map
        && let Some(offset) = minimap::interact(ui, map_id, rect, !had_draft && d.git_gutter.width() > 0.0)
    {
        area = area.vertical_scroll_offset(offset);
    }
    let mut map_galley = None;
    let mut observed_cursor = None;
    let mut lines_in_pane = LineTops::Fixed(editor_line_height(&font));
    let mut inset = 0.0;
    let output = ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| area.show(ui, |ui| {
        let origin = ui.cursor().top();
        ui.horizontal_top(|ui| {
            let git_width = d.git_gutter.width();
            let gutter_width = git_width + if prefs.numbers {
                GUTTER
            } else if d.folds.any() {
                18.0
            } else {
                0.0
            };
            let (gutter, _) = ui.allocate_exact_size(vec2(gutter_width, 0.0), Sense::hover());
            let cursor_before = egui::TextEdit::load_state(ui.ctx(), active_id)
                .and_then(|state| state.cursor.char_range());
            let mut working;
            let mut unmodified;
            let buffer: &mut dyn egui::TextBuffer = if folded {
                &mut display
            } else if editable {
                working = editing::DocumentBuffer {
                    text: &mut text,
                    crlf: prefs.crlf,
                    mutations: &mutations,
                };
                &mut working
            } else {
                unmodified = text.as_ref();
                &mut unmodified
            };
            if let Some(cursor) = sticky_cursor {
                set_editor_selection(ui, active_id, egui::text::CCursorRange::one(cursor), true);
            }
            // TextEdit recolors glyphs and inserts a linear selection into its galley
            // before returning. Keep the original syntax colors for a rectangular drag.
            let rectangle = !folded && d.cursors.dragging_rectangle(ui);
            let mut plain = None;
            let mut layout = |ui: &Ui, buf: &dyn egui::TextBuffer, width: f32| {
                let galley = layouter(ui, buf, width);
                if rectangle {
                    plain = Some(galley.clone());
                }
                galley
            };
            let edit = egui::TextEdit::multiline(buffer)
                .id(active_id)
                .code_editor()
                .font(font.clone())
                .frame(egui::Frame::NONE)
                .desired_width(f32::INFINITY)
                .desired_rows(lines)
                .layouter(&mut layout);
            let opacity = ui.opacity();
            if rectangle {
                ui.set_opacity(0.0);
            }
            let mut out = edit.show(ui);
            if rectangle {
                ui.set_opacity(opacity);
                if let Some(galley) = plain {
                    ui.painter().with_clip_rect(out.text_clip_rect).galley(out.galley_pos, galley.clone(), c.fg);
                    out.galley = galley;
                }
            }
            if track_scroll {
                inset = (out.galley_pos.y - origin).max(0.0);
                if wrap || folded {
                    let galley = Arc::downgrade(&out.galley);
                    if d.editor_cache.split_lines.as_ref().is_none_or(|old| {
                        !old.galley.ptr_eq(&galley) || !Arc::ptr_eq(&old.projection, &projection)
                    }) {
                        d.editor_cache.split_lines =
                            Some(SplitLineCache::measure(&out.galley, &projection));
                    }
                    lines_in_pane = LineTops::Editor(
                        d.editor_cache
                            .split_lines
                            .as_ref()
                            .expect("measured above")
                            .tops
                            .clone(),
                    );
                }
            }
            if let Some(cursor) = sticky_cursor {
                let position = out
                    .galley
                    .pos_from_cursor(cursor)
                    .translate(out.galley_pos.to_vec2());
                ui.scroll_to_rect(position, Some(egui::Align::Min));
            } else if let Some(cursor) = find_cursor {
                let position = out
                    .galley
                    .pos_from_cursor(cursor)
                    .translate(out.galley_pos.to_vec2());
                ui.scroll_to_rect(position, Some(egui::Align::Center));
            } else if reveal_caret && let Some(cursor) = out.cursor_range {
                let position = out
                    .galley
                    .pos_from_cursor(cursor.primary)
                    .translate(out.galley_pos.to_vec2());
                ui.scroll_to_rect(position, None);
            }
            let clip = ui.clip_rect();
            let (visible_rows, visible_chars) = visible_editor_rows(
                &out,
                &mut d.editor_cache.wrapped_rows,
                &projection.positions,
                wrap,
                clip,
            );
            if map.is_some() {
                map_galley = Some(out.galley.clone());
            }
            if !folded {
                d.cursors.pointer(ui, &mut out, cursor_before);
            }
            // Ctrl+click (Cmd+click) opens the web address under the pointer.
            if let Some(pointer) = out.response.hover_pos()
                && ui.input(|input| input.modifiers.command)
                && let Some(link) = super::links::at(&out.galley, (pointer - out.galley_pos).to_pos2())
            {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                for rect in &link.rects {
                    let rect = rect.translate(out.galley_pos.to_vec2());
                    ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, ACCENT));
                }
                if out.response.clicked() {
                    d.follow_link = Some(link.url);
                    ui.ctx().request_repaint();
                }
            }
            d.cursors.paint(
                ui,
                &out,
                rectangle,
                folded.then_some(projection.positions.as_ref()),
                visible_rows.clone(),
                visible_chars.clone(),
            );
            if !changed
                && !out.response.changed()
                && out.response.has_focus()
                && let Some(cursor) = out.cursor_range.filter(|cursor| cursor.is_empty())
            {
                paint_matching_brackets(
                    ui,
                    &out,
                    file,
                    &text,
                    revision,
                    &projection.positions,
                    cursor,
                    &mut d.editor_cache.brackets,
                );
            }
            if prefs.guides || prefs.whitespace != super::display_aids::Whitespace::None {
                super::display_aids::paint(
                    &ui.painter().with_clip_rect(out.text_clip_rect),
                    &out.galley,
                    out.galley_pos,
                    visible_rows.clone(),
                    &super::display_aids::Aids {
                        guides: prefs.guides,
                        whitespace: prefs.whitespace,
                        tab: prefs.tab,
                        color: c.line,
                    },
                );
            }
            let mut toggle = None;
            let painter = ui.painter().with_clip_rect(clip);
            let visible_start = projection
                .positions
                .lines
                .partition_point(|line| line.start < visible_chars.start);
            if mutations.get() == 0 && (unicode.is_some() || old_unicode.is_some()) {
                // The first visible wrapped row may be a continuation of a logical line.
                let visible_end = projection
                    .positions
                    .lines
                    .partition_point(|line| line.start < visible_chars.end);
                for line in
                    &projection.positions.lines[visible_start.saturating_sub(1)..visible_end]
                {
                    let (report, row) = if let Some(old) = line.removed {
                        (if spacers { None } else { old_unicode }, old)
                    } else {
                        (unicode.as_deref(), line.original)
                    };
                    if let Some(report) = report {
                        unicode_highlight::paint(
                            ui,
                            active_id.with("unicode"),
                            &painter,
                            &out.galley,
                            out.galley_pos,
                            report.line(row),
                            line.start,
                            visible_chars.clone(),
                            prefs.syntax,
                            unicode_highlight::ink(dark),
                        );
                    }
                }
            }
            for (i, line) in projection.positions.lines[visible_start..]
                .iter()
                .take_while(|line| line.start < visible_chars.end)
                .enumerate()
            {
                let rect = if !wrap && out.galley.rows.len() == lines {
                    let row = &out.galley.rows[visible_start + i];
                    Rect::from_min_max(pos2(0.0, row.min_y()), pos2(0.0, row.max_y()))
                } else {
                    let point = egui::text::CCursor::new(line.start);
                    let row = &out.galley.rows[out.galley.layout_from_cursor(point).row];
                    Rect::from_min_max(pos2(0.0, row.min_y()), pos2(0.0, row.max_y()))
                }
                .translate(out.galley_pos.to_vec2());
                if line.removed.is_none() && !changed && mutations.get() == 0
                    && let Some(label) = d.inline_blame.lines(revision.0, had_draft).and_then(|rows| rows.get(line.original))
                {
                    let row = out.galley.layout_from_cursor(egui::text::CCursor::new(line.start)).row;
                    let right = out.galley_pos.x + out.galley.rows[row].rect().right();
                    super::inline_blame::paint(ui, &painter, label, right, rect.center().y);
                }
                if prefs.numbers && (!spacers || line.removed.is_none()) {
                    let number = line.removed.unwrap_or(line.original) + 1;
                    let ink = if line.removed.is_some() {
                        REMOVED
                    } else {
                        c.white(0.33)
                    };
                    painter.text(
                        pos2(gutter.right() - 2.0, rect.center().y),
                        Align2::RIGHT_CENTER,
                        number.to_string(),
                        font.clone(),
                        ink,
                    );
                }
                if git_width > 0.0 && line.removed.is_none() && !changed && mutations.get() == 0 {
                    d.git_gutter.paint(ui, active_id, line.original, pos2(gutter.left(), rect.top()), rect.height());
                }
                if line.removed.is_none() && d.folds.foldable(line.original) {
                    let area = Rect::from_center_size(
                        pos2(gutter.left() + git_width + 8.0, rect.center().y),
                        vec2(16.0, rect.height()),
                    );
                    let button = ui.interact(
                        area,
                        active_id.with(("fold", line.original)),
                        Sense::click(),
                    );
                    let collapsed = d.folds.collapsed(line.original);
                    let action = if collapsed { "unfold" } else { "fold" };
                    button.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            ui.is_enabled(),
                            tr!("diff-fold-line", action = action, line = line.original + 1),
                        )
                    });
                    widgets::chevron(
                        ui,
                        area,
                        !collapsed,
                        12.0,
                        if button.hovered() || collapsed {
                            c.fg
                        } else {
                            c.fg3
                        },
                    );
                    if button.clicked() {
                        toggle = Some(line.original);
                    }
                }
            }
            if prefs.sticky && d.folds.any() {
                let row_starts = (wrap || out.galley.rows.len() != lines)
                    .then(|| d.editor_cache.wrapped_rows.as_ref().map(|(_, starts)| starts.as_slice()))
                    .flatten();
                let view = super::sticky::View {
                    galley: &out.galley,
                    galley_pos: out.galley_pos,
                    clip,
                    gutter,
                    lines: &projection.positions.lines,
                    row_starts,
                    font: &font,
                    numbers: prefs.numbers,
                    id: active_id,
                };
                let (clicked, band) = super::sticky::show(ui, &mut d.folds, view);
                if band > 0.0 && (reveal_caret || out.cursor_range != cursor_before || sticky_cursor.is_some())
                    && let Some(cursor) = out.cursor_range
                {
                    let mut position = out.galley.pos_from_cursor(cursor.primary).translate(out.galley_pos.to_vec2());
                    if position.top() < clip.top() + band {
                        position.min.y -= band;
                        ui.scroll_to_rect(position, None);
                    }
                }
                if let Some(line) = clicked {
                    d.sticky_jump = Some(line);
                    ui.ctx().request_repaint();
                }
            }
            observed_cursor = out.state.cursor.char_range();
            let mut fold_all = None;
            let active_selection = out.cursor_range.or(cursor_before);
            {
                out.response.context_menu(|ui| {
                    let history = &mut d.editor_cache.cursor_history;
                    for (label, action) in [
                        (tr!("diff-cursor-undo"), Direction::Undo),
                        (tr!("diff-cursor-redo"), Direction::Redo),
                    ] {
                        if ui
                            .add_enabled(history.enabled(action), egui::Button::new(label))
                            .clicked()
                        {
                            history.request = Some(action);
                            ui.ctx().request_repaint();
                            ui.close();
                        }
                    }
                    if let Some(cursor) = active_selection
                        && ui.button(tr!("diff-copy-with-syntax-highlighting")).clicked()
                    {
                        if removed.is_empty() || spacers || d.cursors.multiple() {
                            editing::copy(
                                ui,
                                file,
                                &text,
                                projection.positions.in_document(cursor),
                                &d.cursors,
                                dark,
                                prefs.syntax,
                            );
                        } else {
                            editing::copy(
                                ui,
                                file,
                                projection.text.as_deref().unwrap_or(&text),
                                cursor,
                                &d.cursors,
                                dark,
                                prefs.syntax,
                            );
                        }
                        ui.close();
                    }
                    if d.folds.any() {
                        if ui.button(tr!("diff-fold-all")).clicked() {
                            fold_all = Some(true);
                            ui.close();
                        }
                        if ui
                            .add_enabled(d.folds.has_collapsed(), egui::Button::new(tr!("diff-unfold-all")))
                            .clicked()
                        {
                            fold_all = Some(false);
                            ui.close();
                        }
                    }
                });
            }
            if let Some(line) = toggle {
                d.folds.toggle(line);
            }
            match fold_all {
                Some(true) => d.folds.fold_all(),
                Some(false) => d.folds.unfold_all(),
                None => {}
            }
            if toggle.is_some() || fold_all.is_some() {
                d.cursors.clear();
                ui.memory_mut(|memory| memory.request_focus(active_id));
                ui.ctx().request_repaint();
            }
            if editable && !folded && out.response.changed() {
                if let Some(cursor) = out.cursor_range {
                    out.state
                        .cursor
                        .set_char_range(Some(editing::document_cursor(&text, cursor)));
                    observed_cursor = out.state.cursor.char_range();
                    out.state.store(ui.ctx(), id);
                }
                changed = true;
            }
        });
    }))
    .inner;
    if let (Some(rect), Some(galley)) = (map, map_galley) {
        paint_minimap(
            ui,
            map_id,
            rect,
            &galley,
            &output,
            MinimapSource {
                git: (!had_draft && !changed && mutations.get() == 0).then_some(&d.git_gutter),
                comparison,
                positions: &projection.positions,
                offsets: d
                    .editor_cache
                    .wrapped_rows
                    .as_ref()
                    .filter(|(cached, _)| Arc::ptr_eq(cached, &galley))
                    .map(|(_, offsets)| offsets.as_slice()),
                runs,
                old_runs,
                added,
                spacers,
                found: found.as_deref(),
                ink: c.white(0.85),
            },
        );
    }
    let final_revision = if changed {
        (revision.0, Some(d.edits + 1))
    } else {
        revision
    };
    d.editor_cache
        .cursor_history
        .update_revision(scope, final_revision);
    if let Some(cursor) = observed_cursor {
        let primary = if folded {
            projection.positions.in_document(cursor)
        } else {
            cursor
        };
        d.editor_cache.cursor_history.observe(
            primary,
            d.cursors.secondary(),
            output.state.clamped_offset(),
            restore_scroll.is_some(),
        );
    }
    if changed {
        let working = text.into_owned();
        if let Some((before, snapshot)) = restore_folds {
            d.folds
                .update((revision.0, Some(d.edits + 1)), file, &working, prefs.tab);
            d.folds.restore_after_edit(&before, &working, snapshot);
            if d.folds.has_collapsed()
                && let Some(cursor) = egui::TextEdit::load_state(ui.ctx(), id)
                    .and_then(|state| state.cursor.char_range())
            {
                let byte = byte_at(&working, cursor.primary.index.0);
                let row = working[..byte].bytes().filter(|&b| b == b'\n').count();
                d.folds.reveal(row);
            }
        }
        d.draft = Some(working);
        d.edits += 1;
    } else {
        // A command that only moved the caret (such as going to the matching bracket) leaves the text alone: the
        // folds opened for it come back, except the one hiding the caret.
        if let Some((before, snapshot)) = restore_folds {
            d.folds.restore_after_edit(&before, &text, snapshot);
            if d.folds.has_collapsed()
                && let Some(cursor) = egui::TextEdit::load_state(ui.ctx(), id).and_then(|state| state.cursor.char_range())
            {
                let byte = byte_at(&text, cursor.primary.index.0);
                let row = text[..byte].bytes().filter(|&b| b == b'\n').count();
                d.folds.reveal(row);
            }
        }
        if had_draft {
            d.draft = Some(text.into_owned());
        }
    }
    Pane {
        scroll: Scroll::from_output(&output),
        lines: lines_in_pane,
        inset,
    }
}

/// What the minimap needs to know about the editor's rows.
struct MinimapSource<'a> {
    git: Option<&'a GitGutter>,
    comparison: Option<&'a Comparison>,
    positions: &'a folding::Positions,
    /// The first character of each visual row, when rows and lines differ (wrapping).
    offsets: Option<&'a [usize]>,
    runs: &'a [Runs],
    old_runs: &'a [Runs],
    added: &'a [bool],
    spacers: bool,
    found: Option<&'a [usize]>,
    ink: egui::Color32,
}

fn paint_minimap<R>(
    ui: &Ui,
    id: egui::Id,
    rect: Rect,
    galley: &egui::Galley,
    output: &egui::scroll_area::ScrollAreaOutput<R>,
    source: MinimapSource<'_>,
) {
    let MinimapSource {
        git,
        comparison,
        positions,
        offsets,
        runs,
        old_runs,
        added,
        spacers,
        found,
        ink,
    } = source;
    let line_of = |row: usize| match offsets {
        Some(offsets) => offsets.get(row).map_or(row, |&start| {
            positions
                .lines
                .partition_point(|line| line.start <= start)
                .saturating_sub(1)
        }),
        None => row,
    };
    // The last row given: its number, line and the bytes of the line before it.
    let previous = std::cell::Cell::new(None::<(usize, usize, usize)>);
    minimap::paint(
        ui,
        id,
        rect,
        galley.rows.len(),
        Scroll::from_output(output),
        ink,
        |row| {
            let glyphs = &galley.rows[row].glyphs[..];
            let index = line_of(row);
            // A wrapped continuation starts after the bytes of the line's earlier rows. Rows are
            // drawn in order, so a row carries on from the one before it instead of counting
            // the whole line again (a very long wrapped line has thousands of rows).
            let bytes = |row: usize| -> usize { galley.rows[row].glyphs.iter().map(|glyph| glyph.chr.len_utf8()).sum() };
            let byte = match previous.get() {
                Some((before, line, start)) if before + 1 == row && line == index => start + bytes(before),
                _ => (0..row)
                    .rev()
                    .take_while(|&earlier| line_of(earlier) == index)
                    .map(bytes)
                    .sum(),
            };
            previous.set(Some((row, index, byte)));
            let mut mark = minimap::Mark::default();
            let line_runs = match positions.lines.get(index) {
                Some(line) if line.removed.is_some() => {
                    if !spacers {
                        mark.tint = Some(BAD.gamma_multiply(0.3));
                        mark.lane = Some(BAD);
                    }
                    line.removed.and_then(|old| old_runs.get(old))
                }
                Some(line) => {
                    let status = git.map(|gutter| gutter.changes(line.original)).unwrap_or_default();
                    mark = minimap::Mark::source(status, || {
                        if added.get(line.original) != Some(&true) {
                            return None;
                        }
                        let paired = comparison.is_some_and(|cmp| cmp.split_index.lines[1]
                            .row(line.original).is_some_and(|row| cmp.split[row].left.is_some()));
                        Some(if paired { Change::Modified } else { Change::Added })
                    });
                    mark.found = found.is_some_and(|found| found.binary_search(&line.original).is_ok());
                    runs.get(line.original)
                }
                None => None,
            };
            if byte == 0 && minimap::conflict_marker(glyphs.iter().map(|glyph| glyph.chr)) {
                mark.tint = Some(WARN.gamma_multiply(0.35));
                mark.lane = Some(WARN);
            }
            minimap::Row {
                glyphs,
                runs: line_runs,
                byte,
                mark,
            }
        },
    );
}

fn set_editor_selection(ui: &Ui, id: egui::Id, cursor: egui::text::CCursorRange, focus: bool) {
    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    state.cursor.set_char_range(Some(cursor));
    state.store(ui.ctx(), id);
    if focus {
        ui.memory_mut(|memory| memory.request_focus(id));
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_matching_brackets(
    ui: &Ui,
    out: &egui::text_edit::TextEditOutput,
    file: &str,
    text: &str,
    revision: FileRevision,
    projection: &folding::Positions,
    cursor: egui::text::CCursorRange,
    cache: &mut ParseCache<FileRevision, std::collections::BTreeMap<usize, usize>>,
) {
    let byte = byte_at(text, projection.in_document(cursor).primary.index.0);
    let is_bracket = |byte| {
        text.as_bytes()
            .get(byte)
            .is_some_and(|b| b"()[]{}".contains(b))
    };
    if !is_bracket(byte) && !byte.checked_sub(1).is_some_and(is_bracket) {
        return;
    }
    let Some(pairs) = cache.get(ui.ctx(), revision, file, text, highlight::brackets) else {
        return;
    };
    let Some((a, b)) = highlight::bracket_at(&pairs, byte) else {
        return;
    };
    let painter = ui.painter().with_clip_rect(out.text_clip_rect);
    for at in [a, b] {
        let start = text[..at].chars().count();
        let source = egui::text::CCursorRange::one(egui::text::CCursor::new(start));
        let visible = projection.in_view(source);
        if projection.in_document(visible) == source {
            let left = out.galley.pos_from_cursor(visible.primary);
            let right = out
                .galley
                .pos_from_cursor(egui::text::CCursor::new(visible.primary.index.0 + 1));
            let rect = left.union(right).translate(out.galley_pos.to_vec2());
            painter.rect_stroke(rect, 2, Stroke::new(1.0, ACCENT), StrokeKind::Inside);
        }
    }
}

fn json_syntax_error(text: &str) -> Option<String> {
    serde_json::from_str::<serde::de::IgnoredAny>(text)
        .err()
        .map(|error| error.to_string())
}

#[cfg(test)]
#[test]
fn headless_json_diagnostics_report_syntax_errors() {
    assert!(json_syntax_error("{\"value\":[1, true, null]}").is_none());
    assert!(
        json_syntax_error("{\n\"value\": [1,]\n}")
            .unwrap()
            .contains("line 2")
    );
    assert!(json_syntax_error("{} {}").is_some());
}

#[cfg(test)]
mod editor_tests {
    use super::{DiffUi, EditorPrefs, FileEditor, editor_id, file_editor};

    #[test]
    fn headless_editor_multicursor_change_undoes_as_a_single_edit() {
        check_multicursor_undo("let test = test;\r\n");
    }

    #[test]
    fn headless_large_editor_multicursor_edit_and_undo() {
        let filler = "// caf\u{e9} abcdefghijklmnopqrstuvwxyz\r\n".repeat(16_000);
        let text = format!("let test = test;\r\n{filler}let test = test;\r\n");
        assert!(text.len() > super::VIRTUAL_PREVIEW_THRESHOLD);
        check_multicursor_undo(&text);
    }

    fn check_multicursor_undo(base: &str) {
        use egui::{Event, Key, Modifiers};
        let ctx = egui::Context::default();
        let mut draft = DiffUi {
            editor: 19,
            ..Default::default()
        };
        let id = editor_id(draft.editor);
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: true,
            hard_tabs: false,
            syntax: false,
            numbers: true,
            sticky: false, minimap: false,
            guides: false,
            whitespace: Default::default(),
        };
        let send = |draft: &mut DiffUi, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    file_editor(
                        ui,
                        draft,
                        FileEditor {
                            file: "test.rs",
                            base,
                            generation: 1,
                            wrap: false,
                            dark: true,
                            prefs: &prefs,
                            editable: true,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump: None,
                            scroll: None,
                            spacers: false,
                        },
                    );
                },
            );
            output.textures_delta.clear();
        };
        send(&mut draft, vec![]);
        let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(
                egui::text::CCursor::new(5),
            )));
        state.store(&ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
        let key = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        send(
            &mut draft,
            vec![
                key(Key::L, Modifiers::COMMAND | Modifiers::SHIFT),
                key(Key::A, Modifiers::NONE),
                Event::Text("π".into()),
            ],
        );
        let expected = base.replace("test", "π");
        assert!(
            draft.draft.as_deref() == Some(expected.as_str()),
            "all occurrences edited"
        );
        send(&mut draft, vec![key(Key::Z, Modifiers::COMMAND)]);
        assert!(
            draft.draft.as_deref() == Some(base),
            "original bytes restored"
        );
        send(
            &mut draft,
            vec![key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT)],
        );
        assert!(
            draft.draft.as_deref() == Some(expected.as_str()),
            "all edits reapplied"
        );
    }

    #[test]
    fn headless_large_read_only_editor_folds_from_the_gutter() {
        check_large_read_only_fold(false);
        check_large_read_only_fold(true);
    }

    fn check_large_read_only_fold(wrap: bool) {
        use super::{pos2, vec2};
        use egui::{Event, Modifiers, PointerButton, RawInput};
        let ctx = egui::Context::default();
        let filler = "// padding abcdefghijklmnopqrstuvwxyz\n".repeat(20_050);
        // Hit a section past both the byte cutoff and the separate syntax-color line limit.
        let row = filler.lines().count();
        let file = "fixture.rs";
        let text = format!(
            "{filler}fn late() {{\n    // {}\n    again();\n}}\n",
            "wrapped ".repeat(30)
        );
        assert!(text.len() > super::VIRTUAL_PREVIEW_THRESHOLD);
        let mut draft = DiffUi::default();
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: false,
            hard_tabs: false,
            syntax: false,
            numbers: true,
            sticky: false, minimap: false,
            guides: false,
            whitespace: Default::default(),
        };
        let run = |draft: &mut DiffUi, jump, events| {
            let mut gutter_id = egui::Id::NULL;
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        pos2(0.0, 0.0),
                        vec2(930.0, 669.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    gutter_id = ui
                        .scope_id()
                        .with(("file_hl", file, draft.editor))
                        .with(("fold_line", row));
                    file_editor(
                        ui,
                        draft,
                        FileEditor {
                            file,
                            base: &text,
                            generation: 1,
                            wrap,
                            dark: true,
                            prefs: &prefs,
                            editable: false,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump,
                            scroll: None,
                            spacers: false,
                        },
                    );
                },
            );
            output.textures_delta.clear();
            ctx.read_response(gutter_id)
        };
        let click_gutter = |draft: &mut DiffUi, jump| {
            let button = run(draft, jump, vec![]).expect("visible fold control");
            let pos = button.rect.center();
            let click = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            run(draft, None, vec![Event::PointerMoved(pos), click(true)]);
            run(draft, None, vec![click(false)]);
        };
        click_gutter(&mut draft, Some(row));
        assert!(draft.folds.collapsed(row));
        let visible = draft.folds.visible_lines(row + 4);
        assert_eq!(visible.len(), row + 2);
        assert_eq!(visible.get(row), Some(row));
        assert_eq!(visible.get(row + 1), Some(row + 3));
        assert_eq!(visible.find(row + 1), None);
        assert_eq!(visible.find(row + 3), Some(row + 1));

        click_gutter(&mut draft, None);
        assert!(!draft.folds.collapsed(row));
    }

    #[test]
    fn headless_large_split_scrolls_both_ways_with_wrapping_and_ruler_navigation() {
        for wrap in [false, true] {
            check_large_split_scroll(wrap, false);
        }
    }

    #[test]
    fn headless_unsynchronized_split_panes_scroll_on_their_own_until_synchronized_again() {
        check_large_split_scroll(false, true);
    }

    /// With `unsynced_check`, the old pane scrolls alone while synchronized scrolling is off,
    /// and the new pane catches up once it is on again.
    fn check_large_split_scroll(wrap: bool, unsynced_check: bool) {
        use super::{Sync, edit_comparison, pos2, vec2};
        use egui::{Event, Key, Modifiers, PointerButton, RawInput};
        let ctx = egui::Context::default();
        let common =
            "// abcdefghijklmnopqrstuvwxyz abcdefghijklmnopqrstuvwxyz abcdefghijklmnopqrstuvwxyz\n"
                .repeat(7_000);
        let heading = "// common heading\n".repeat(8);
        let old = format!("{heading}{}{common}", "// removed line\n".repeat(48));
        let base = format!("{heading}{}{common}", "// added line\n".repeat(5));
        assert!(base.len() > super::VIRTUAL_PREVIEW_THRESHOLD);
        let comparison = crate::app::textdiff::compare(&old, &base, false);
        let draft = std::cell::RefCell::new(DiffUi {
            editor: 82,
            split_unsynced: unsynced_check,
            ..Default::default()
        });
        let id = egui::Id::unique("large_split");
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: false,
            hard_tabs: false,
            syntax: false,
            numbers: true,
            sticky: false, minimap: false,
            guides: false,
            whitespace: Default::default(),
        };
        ctx.data_mut(|data| data.insert_temp(id.with("split_size"), 0.29f32));
        let ready = std::cell::Cell::new(true);
        let mut run = |events| {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        pos2(0.0, 0.0),
                        vec2(930.0, 669.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    edit_comparison(
                        ui,
                        id,
                        "split",
                        &old,
                        ready.get().then_some(&comparison),
                        Some(&comparison),
                        &(true, Vec::new(), Vec::new()),
                        None,
                        FileEditor {
                            file: "fixture.txt",
                            base: &base,
                            generation: 1,
                            wrap,
                            dark: true,
                            prefs: &prefs,
                            editable: true,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump: None,
                            scroll: None,
                            spacers: false,
                        },
                        &mut draft.borrow_mut(),
                        (false, false),
                        None,
                    );
                },
            );
            output.textures_delta.clear();
            ctx.data_mut(|data| data.get_temp::<Sync>(id.with(("edit_split_scroll", 82u64))))
                .expect("split scroll state")
                .positions()
        };
        let settle = |run: &mut dyn FnMut(Vec<Event>) -> [f32; 2]| {
            let mut positions = [0.0; 2];
            for _ in 0..24 {
                positions = run(vec![]);
            }
            positions
        };
        assert_eq!(run(vec![]), [0.0; 2]);
        let wheel = |x, delta| {
            vec![
                Event::PointerMoved(pos2(x, 180.0)),
                Event::MouseWheel {
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, delta),
                    modifiers: Modifiers::NONE,
                },
            ]
        };
        run(wheel(115.0, -2300.0));
        let after_old = settle(&mut run);
        if unsynced_check {
            assert!(after_old[0] > 900.0 && after_old[1] == 0.0, "only the old pane scrolls: {after_old:?}");
            draft.borrow_mut().split_unsynced = false;
            let synchronized = settle(&mut run);
            assert!(synchronized[0] == after_old[0] && synchronized[1] > 400.0, "the new pane catches up: {synchronized:?}");
        }
        assert!(unsynced_check ||
            after_old[0] > 900.0 && after_old[1] > 400.0,
            "old to new: {after_old:?}"
        );
        if !wrap && !unsynced_check {
            let expected = 43.0 * super::editor_line_height(&prefs.font);
            assert!(
                (after_old[0] - after_old[1] - expected).abs() < 5.0,
                "{after_old:?}"
            );
        }
        if unsynced_check {
            return;
        }
        run(wheel(570.0, -1100.0));
        let after_new = settle(&mut run);
        assert!(
            after_new[0] > after_old[0] + 300.0 && after_new[1] > after_old[1] + 300.0,
            "new to old: {after_old:?} -> {after_new:?}"
        );
        assert_eq!(
            run(vec![]),
            after_new,
            "a settled scroll does not bounce back"
        );

        ready.set(false);
        assert_eq!(
            run(vec![]),
            after_new,
            "a pending diff preserves the established alignment"
        );
        ready.set(true);
        assert_eq!(run(vec![]), after_new);

        let ruler = ctx
            .read_response(id.with("overview_ruler"))
            .expect("ruler response");
        let pos = ruler.rect.center();
        let click = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        run(vec![Event::PointerMoved(pos), click(true)]);
        run(vec![click(false)]);
        let jumped = run(vec![]);
        assert!(
            jumped[0] > 30_000.0 && jumped[1] > 30_000.0,
            "ruler jump: {jumped:?}"
        );
        assert_eq!(run(vec![]), jumped);
        run(vec![Event::Key {
            key: Key::Home,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        assert_eq!(run(vec![]), [0.0; 2]);
        assert!(
            draft.borrow().draft.is_none(),
            "navigation never edits the working text"
        );
    }

    #[test]
    fn headless_windows_cursor_undo_restores_selections_without_editing_the_buffer() {
        use super::Direction;
        use egui::text::{CCursor, CCursorRange};
        use egui::{Event, Key, Modifiers, RawInput};
        let ctx = egui::Context::default();
        let mut draft = DiffUi {
            editor: 83,
            ..Default::default()
        };
        let id = editor_id(draft.editor);
        let base = "let test = test;\r\n";
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: true,
            hard_tabs: false,
            syntax: false,
            numbers: true,
            sticky: false, minimap: false,
            guides: false,
            whitespace: Default::default(),
        };
        let send = |draft: &mut DiffUi, events| {
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    file_editor(
                        ui,
                        draft,
                        FileEditor {
                            file: "fixture.rs",
                            base,
                            generation: 1,
                            wrap: false,
                            dark: true,
                            prefs: &prefs,
                            editable: true,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump: None,
                            scroll: None,
                            spacers: false,
                        },
                    );
                },
            );
            output.textures_delta.clear();
        };
        let key = |key, modifiers| Event::Key {
            key,
            modifiers,
            physical_key: None,
            pressed: true,
            repeat: false,
        };
        let cursor = || {
            egui::TextEdit::load_state(&ctx, id)
                .and_then(|state| state.cursor.char_range())
                .unwrap()
        };
        let cmd = Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        };

        send(&mut draft, vec![]);
        let mut edit = egui::TextEdit::load_state(&ctx, id).unwrap();
        edit.cursor
            .set_char_range(Some(CCursorRange::one(CCursor::new(5))));
        edit.store(&ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
        send(&mut draft, vec![]);
        let start = cursor();
        send(&mut draft, vec![key(Key::L, cmd | Modifiers::SHIFT)]);
        let multi = cursor();
        assert!(draft.cursors.multiple());
        send(&mut draft, vec![key(Key::U, cmd)]);
        assert_eq!(cursor(), start);
        assert!(!draft.cursors.multiple());
        assert!(
            draft.draft.is_none(),
            "Windows Ctrl+U must not delete the text before the caret"
        );
        draft.editor_cache.cursor_history.request = Some(Direction::Redo);
        send(&mut draft, vec![]);
        assert_eq!(cursor(), multi);
        assert!(
            draft.cursors.multiple(),
            "cursor redo restores secondary selections too"
        );

        send(&mut draft, vec![Event::Text("replacement".into())]);
        assert_eq!(
            draft.draft.as_deref(),
            Some("let replacement = replacement;\r\n")
        );
        send(&mut draft, vec![key(Key::U, cmd)]);
        assert_eq!(
            draft.draft.as_deref(),
            Some("let replacement = replacement;\r\n")
        );
        send(&mut draft, vec![key(Key::Z, cmd)]);
        assert_eq!(
            draft.draft.as_deref(),
            Some(base),
            "document undo remains available"
        );
        if cfg!(windows) {
            let mut edit = egui::TextEdit::load_state(&ctx, id).unwrap();
            edit.cursor
                .set_char_range(Some(CCursorRange::one(CCursor::new(5))));
            edit.store(&ctx, id);
            send(
                &mut draft,
                vec![
                    key(Key::U, cmd | Modifiers::ALT),
                    Event::Text("\u{fa}".into()),
                ],
            );
            assert_eq!(draft.draft.as_deref(), Some("let t\u{fa}est = test;\r\n"));
        }
    }

    #[test]
    fn headless_go_to_line_moves_the_caret_to_the_line_and_column() {
        for editable in [true, false] {
            check_go_to_line(editable);
        }
    }

    fn check_go_to_line(editable: bool) {
        use egui::{Event, Key, Modifiers, RawInput};
        let ctx = egui::Context::default();
        let mut draft = DiffUi {
            editor: 84,
            ..Default::default()
        };
        let id = editor_id(draft.editor);
        let base: String = (1..=200).map(|n| format!("line {n}\n")).collect();
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: false, hard_tabs: false,
            syntax: false,
            numbers: true,
            guides: false, whitespace: Default::default(), sticky: false, minimap: false,
        };
        let send = |draft: &mut DiffUi, events| {
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800.0, 400.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    file_editor(
                        ui,
                        draft,
                        FileEditor {
                            file: "fixture.txt",
                            base: &base,
                            generation: 1,
                            wrap: false,
                            dark: true,
                            prefs: &prefs,
                            editable,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump: None,
                            scroll: None,
                            spacers: false,
                        },
                    );
                },
            );
            output.textures_delta.clear();
        };
        let enter = Event::Key {
            key: Key::Enter,
            modifiers: Modifiers::NONE,
            physical_key: None,
            pressed: true,
            repeat: false,
        };
        let caret = || {
            egui::TextEdit::load_state(&ctx, id)
                .and_then(|state| state.cursor.char_range())
                .map(|range| range.primary.index)
        };
        let at = |offset| Some(egui::text::CCursor::new(offset).index);
        let start_of = |line: usize| -> usize {
            base.split_inclusive('\n')
                .take(line)
                .map(|text| text.chars().count())
                .sum()
        };
        let go = |draft: &mut DiffUi, query: &str| {
            draft.go_to.show();
            send(draft, vec![]);
            send(draft, vec![Event::Text(query.into())]);
            send(draft, vec![enter.clone()]);
            send(draft, vec![]);
        };

        send(&mut draft, vec![]);
        go(&mut draft, "150:4");
        assert!(!draft.go_to.is_open(), "Enter closes the field");
        assert_eq!(caret(), at(start_of(149) + 3), "editable: {editable}");
        assert!(
            ctx.memory(|memory| memory.has_focus(id)),
            "the editor takes the keyboard back"
        );
        assert!(draft.draft.is_none(), "going to a line edits nothing");

        go(&mut draft, "7,99");
        assert_eq!(
            caret(),
            at(start_of(6) + "line 7".len()),
            "a column past the end is the line's end"
        );

        // A line outside the file keeps the field open and the caret where it was.
        go(&mut draft, "202");
        assert!(draft.go_to.is_open());
        let field_focused = ctx.memory(|memory| memory.focused()).is_some_and(|focused| focused != id);
        assert!(field_focused, "the field keeps the keyboard for a correction");
        assert_eq!(caret(), at(start_of(6) + "line 7".len()));
        send(
            &mut draft,
            vec![Event::Key {
                key: Key::Escape,
                modifiers: Modifiers::NONE,
                physical_key: None,
                pressed: true,
                repeat: false,
            }],
        );
        assert!(!draft.go_to.is_open(), "Escape closes the field");
    }

    #[test]
    fn headless_editor_commands_select_lines_insert_lines_indent_and_expand() {
        use egui::text::{CCursor, CCursorRange};
        use egui::{Event, Key, Modifiers, RawInput};
        for editable in [true, false] {
            let ctx = egui::Context::default();
            let mut draft = DiffUi { editor: 85, ..Default::default() };
            let id = editor_id(draft.editor);
            let base = "fn f() {\n    call(first, second);\n}\n";
            let prefs = EditorPrefs {
                font: egui::FontId::monospace(crate::app::theme::text::CODE),
                tab: 4,
                crlf: false,
                hard_tabs: false,
                syntax: false,
                numbers: true,
                guides: false, whitespace: Default::default(), sticky: false, minimap: false,
            };
            let send = |draft: &mut DiffUi, events| {
                let mut output = ctx.run_ui(RawInput { events, ..Default::default() }, |ui| {
                    file_editor(
                        ui,
                        draft,
                        FileEditor {
                            file: "fixture.rs",
                            base,
                            generation: 1,
                            wrap: false,
                            dark: true,
                            prefs: &prefs,
                            editable,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump: None,
                            scroll: None,
                            spacers: false,
                        },
                    );
                });
                output.textures_delta.clear();
            };
            let key = |key, modifiers| Event::Key { key, modifiers, physical_key: None, pressed: true, repeat: false };
            let cmd = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
            let expand = if cfg!(target_os = "macos") {
                Modifiers { ctrl: true, shift: true, mac_cmd: true, command: true, alt: false }
            } else {
                Modifiers::ALT | Modifiers::SHIFT
            };
            let selected = || {
                let range = egui::TextEdit::load_state(&ctx, id).and_then(|state| state.cursor.char_range()).unwrap();
                let sorted = range.as_sorted_char_range();
                base.chars().skip(sorted.start.0).take(sorted.end.0 - sorted.start.0).collect::<String>()
            };
            let place = |offset| {
                let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
                state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(offset))));
                state.store(&ctx, id);
            };

            send(&mut draft, vec![]);
            ctx.memory_mut(|memory| memory.request_focus(id));
            let caret = base.find("irst").unwrap();
            place(caret);
            send(&mut draft, vec![]);
            send(&mut draft, vec![key(Key::L, cmd)]);
            assert_eq!(selected(), "    call(first, second);\n", "editable: {editable}");

            place(caret);
            send(&mut draft, vec![key(Key::ArrowRight, expand)]);
            assert_eq!(selected(), "first");
            send(&mut draft, vec![key(Key::ArrowRight, expand), key(Key::ArrowRight, expand)]);
            assert_eq!(selected(), "(first, second)");
            send(&mut draft, vec![key(Key::ArrowLeft, expand)]);
            assert_eq!(selected(), "first, second", "shrinking goes back the way it came");
            assert!(draft.draft.is_none(), "selecting edits nothing");

            place(caret);
            send(&mut draft, vec![key(Key::Enter, cmd), Event::Text("next();".into())]);
            send(&mut draft, vec![key(Key::CloseBracket, cmd)]);
            if editable {
                assert_eq!(
                    draft.draft.as_deref(),
                    Some("fn f() {\n    call(first, second);\n        next();\n}\n"),
                    "a new line below, typed into, then indented"
                );
                send(&mut draft, vec![key(Key::OpenBracket, cmd), key(Key::Enter, cmd | Modifiers::SHIFT)]);
                assert_eq!(
                    draft.draft.as_deref(),
                    Some("fn f() {\n    call(first, second);\n    \n    next();\n}\n"),
                    "outdented, and a new line above"
                );
            } else {
                assert!(draft.draft.is_none(), "a read-only file takes no edits");
            }
        }
    }

    #[test]
    fn headless_unicode_decorations_work_in_edit_mode_and_virtual_previews() {
        for (editable, large) in [(true, false), (true, true), (false, true)] {
            check_unicode_view(editable, large);
        }
    }

    fn check_unicode_view(editable: bool, large: bool) {
        use super::{pos2, unicode_highlight, vec2};
        let ctx = egui::Context::default();
        let filler = if large {
            "A plain line in the large preview.\n".repeat(20_050)
        } else {
            String::new()
        };
        let line = filler.lines().count();
        let text = format!(
            "{filler}café résumé Cafe\u{301} español 👩🏽‍💻 1️⃣ plain😀text\npayp\u{430}l a\u{200b}b x\u{202e}y\n"
        );
        let mut draft = DiffUi {
            editor: 84,
            ..Default::default()
        };
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: false,
            hard_tabs: false,
            syntax: false,
            numbers: true,
            sticky: false, minimap: false,
            guides: false,
            whitespace: Default::default(),
        };
        let run = |draft: &mut DiffUi| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        pos2(0.0, 0.0),
                        vec2(930.0, 669.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    file_editor(
                        ui,
                        draft,
                        FileEditor {
                            file: "example.txt",
                            base: &text,
                            generation: 1,
                            wrap: false,
                            dark: true,
                            prefs: &prefs,
                            editable,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump: Some(line),
                            scroll: None,
                            spacers: false,
                        },
                    );
                },
            );
            output.textures_delta.clear();
            let color = unicode_highlight::ink(true);
            output.shapes.iter().filter(|shape| {
                matches!(&shape.shape, egui::Shape::Rect(rect) if rect.stroke.color == color && rect.rect.width() >= 3.0)
            }).count()
        };
        let start = std::time::Instant::now();
        let count = loop {
            let count = run(&mut draft);
            if count > 0 || start.elapsed() > std::time::Duration::from_secs(4) {
                break count;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!(
            count, 3,
            "one marker for each suspicious code point; editable={editable}, large={large}"
        );
        assert!(
            draft.draft.is_none(),
            "painting markers cannot create a draft"
        );
    }

    #[test]
    fn headless_unicode_decorations_follow_edits_and_undo() {
        use super::unicode_highlight;
        use egui::text::{CCursor, CCursorRange};
        use egui::{Event, Key, Modifiers};
        let ctx = egui::Context::default();
        let mut draft = DiffUi {
            editor: 85,
            ..Default::default()
        };
        let id = editor_id(draft.editor);
        let base = "café a\u{200b}b 👩🏽‍💻\r\n";
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: true,
            hard_tabs: false,
            syntax: false,
            numbers: true,
            sticky: false, minimap: false,
            guides: false,
            whitespace: Default::default(),
        };
        let run = |draft: &mut DiffUi, events| {
            let mut result = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    file_editor(
                        ui,
                        draft,
                        FileEditor {
                            file: "example.txt",
                            base,
                            generation: 1,
                            wrap: true,
                            dark: true,
                            prefs: &prefs,
                            editable: true,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump: None,
                            scroll: None,
                            spacers: false,
                        },
                    );
                },
            );
            result.textures_delta.clear();
            result.shapes.iter().filter(|shape| {
                matches!(&shape.shape, egui::Shape::Rect(rect) if rect.stroke.color == unicode_highlight::ink(true))
            }).count()
        };
        assert_eq!(run(&mut draft, vec![]), 1);
        let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
        state
            .cursor
            .set_char_range(Some(CCursorRange::two(CCursor::new(6), CCursor::new(7))));
        state.store(&ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
        let key = |key, modifiers| Event::Key {
            key,
            modifiers,
            physical_key: None,
            pressed: true,
            repeat: false,
        };
        assert_eq!(run(&mut draft, vec![key(Key::Delete, Modifiers::NONE)]), 0);
        assert_eq!(draft.draft.as_deref(), Some("café ab 👩🏽‍💻\r\n"));
        assert_eq!(run(&mut draft, vec![]), 0);
        run(&mut draft, vec![key(Key::Z, Modifiers::COMMAND)]);
        assert_eq!(draft.draft.as_deref(), Some(base));
        assert_eq!(run(&mut draft, vec![]), 1);
    }

    #[test]
    fn headless_virtual_preview_can_copy_an_entire_large_file() {
        use super::{pos2, vec2};
        use egui::{Event, Key, Modifiers, OutputCommand, PointerButton, RawInput};
        let ctx = egui::Context::default();
        let file = "large.txt";
        let text = "café 👩🏽‍💻 in a large read-only file.\r\n".repeat(14_000);
        assert!(text.len() > super::VIRTUAL_PREVIEW_THRESHOLD);
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: true,
            hard_tabs: false,
            syntax: false,
            numbers: true,
            sticky: false, minimap: false,
            guides: false,
            whitespace: Default::default(),
        };
        let mut state = DiffUi::default();
        let mut selection = egui::Id::NULL;
        let mut run = |events| {
            let mut outcome = ctx.run_ui(
                RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        pos2(0.0, 0.0),
                        vec2(800.0, 480.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    selection = ui.scope_id().with(("file_hl", file, state.editor)).with("selection");
                    file_editor(
                        ui,
                        &mut state,
                        FileEditor {
                            file,
                            base: &text,
                            generation: 1,
                            wrap: false,
                            dark: true,
                            prefs: &prefs,
                            editable: false,
                            changed: &[],
                            removed: &[],
                            old_runs: &[],
                            jump: None,
                            scroll: None,
                            spacers: false,
                        },
                    );
                },
            );
            outcome.textures_delta.clear();
            (selection, outcome.platform_output.commands)
        };
        let (id, _) = run(vec![]);
        let preview = ctx.read_response(id).unwrap();
        let pos = preview.rect.center();
        let click = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        run(vec![Event::PointerMoved(pos), click(true)]);
        run(vec![click(false)]);
        let select_all = Event::Key {
            key: Key::A,
            modifiers: Modifiers::COMMAND,
            physical_key: None,
            pressed: true,
            repeat: false,
        };
        let (_, commands) = run(vec![select_all, Event::Copy]);
        assert!(
            commands.into_iter().any(
                |command| matches!(command, OutputCommand::CopyText(copied) if copied == text)
            )
        );
        assert!(state.draft.is_none());
    }

    #[test]
    fn headless_inline_edit_changes_only_the_modified_source() {
        use egui::{Event, RawInput};
        let ctx = egui::Context::default();
        let base = "new\r\n";
        let mut draft = DiffUi {
            editor: 44,
            ..Default::default()
        };
        let id = editor_id(draft.editor).with("folded");
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: true,
            hard_tabs: false,
            syntax: true,
            numbers: true,
            sticky: false, minimap: false,
            guides: false,
            whitespace: Default::default(),
        };
        let removed = [super::folding::RemovedLine {
            before: Some(0),
            number: 0,
            text: "old",
        }];
        let send = |draft: &mut DiffUi, events| {
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    file_editor(
                        ui,
                        draft,
                        FileEditor {
                            file: "test.rs",
                            base,
                            generation: 1,
                            wrap: false,
                            dark: true,
                            prefs: &prefs,
                            editable: true,
                            changed: &[true],
                            removed: &removed,
                            old_runs: &[],
                            jump: None,
                            scroll: None,
                            spacers: false,
                        },
                    );
                },
            );
            output.textures_delta.clear();
        };
        send(&mut draft, vec![]);
        let mut state = egui::TextEdit::load_state(&ctx, id).expect("inline editor state");
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(
                egui::text::CCursor::new("old\nnew\r".chars().count()),
            )));
        state.store(&ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
        send(&mut draft, vec![Event::Text("π".into())]);
        assert_eq!(draft.draft.as_deref(), Some("newπ\r\n"));
    }
}

#[cfg(test)]
#[test]
fn headless_minimap_shows_beside_the_editor_and_drags_the_text() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let text: String = (0..3000).map(|i| format!("let line_{i} = {i};\n")).collect();
    let changed: Vec<bool> = (0..3000).map(|i| i % 100 == 0).collect();
    let mut draft = DiffUi::default();
    let map_id = editor_id(draft.editor).with("minimap");
    let run = |draft: &mut DiffUi, minimap: bool, events: Vec<Event>| {
        let prefs = EditorPrefs {
            font: egui::FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            crlf: false,
            hard_tabs: false,
            syntax: true,
            numbers: true,
            minimap,
            sticky: false,
            guides: false,
            whitespace: Default::default(),
        };
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0))),
                events,
                ..Default::default()
            },
            |ui| {
                file_editor(
                    ui,
                    draft,
                    FileEditor {
                        file: "fixture.rs",
                        base: &text,
                        generation: 1,
                        wrap: false,
                        dark: true,
                        prefs: &prefs,
                        editable: true,
                        changed: &changed,
                        removed: &[],
                        old_runs: &[],
                        jump: None,
                        scroll: None,
                        spacers: false,
                    },
                );
            },
        );
        output.textures_delta.clear();
        ctx.read_response(map_id)
    };
    let top = || {
        ctx.data(|data| data.get_temp::<(usize, Scroll)>(map_id.with("geometry")))
            .map(|(rows, scroll)| (rows, scroll.top))
    };
    let map = run(&mut draft, true, vec![]).expect("the minimap is shown");
    assert_eq!(map.rect.width(), minimap::WIDTH);
    assert_eq!(map.rect.right(), 900.0);
    assert_eq!(top(), Some((3001, 0.0)));
    let press = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let bottom = pos2(map.rect.center().x, map.rect.bottom() - 1.0);
    run(&mut draft, true, vec![Event::PointerMoved(bottom), press(bottom, true)]);
    run(&mut draft, true, vec![press(bottom, false)]);
    run(&mut draft, true, vec![]);
    let (_, scrolled) = top().unwrap();
    assert!(scrolled > 30_000.0, "a click at the bottom scrolls to the end: {scrolled}");
    let middle = map.rect.center();
    run(&mut draft, true, vec![Event::PointerMoved(middle), press(middle, true)]);
    run(&mut draft, true, vec![press(middle, false)]);
    run(&mut draft, true, vec![]);
    let (_, halfway) = top().unwrap();
    assert!(halfway < scrolled && halfway > 0.0, "{halfway}");
    // Turned off in preferences, the editor takes the whole width.
    ctx.data_mut(|data| data.remove::<(usize, Scroll)>(map_id.with("geometry")));
    run(&mut draft, false, vec![]);
    assert!(run(&mut draft, false, vec![]).is_none());
    assert_eq!(top(), None);
}

#[cfg(test)]
#[test]
fn headless_independent_split_panes_search_only_added_lines() {
    use egui::RawInput;
    let ctx = egui::Context::default();
    let old = "cat\n";
    let base = "cat\ncat\n";
    let versions = super::FileVersions { old: Some(old.into()), new: Some(base.into()), ..Default::default() };
    let comparison = crate::app::textdiff::compare(old, base, false);
    let mut draft = DiffUi { split_unsynced: true, search_changed: Some(true), ..Default::default() };
    draft.find.show();
    let id = egui::Id::unique("small_split");
    let prefs = EditorPrefs {
        font: egui::FontId::monospace(crate::app::theme::text::CODE),
        tab: 4,
        crlf: false,
        hard_tabs: false,
        syntax: false,
        numbers: true,
        sticky: false, minimap: true,
        guides: false,
        whitespace: Default::default(),
    };
    for events in [vec![], vec![egui::Event::Text("cat".into())], vec![]] {
        let mut output = ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 600.0))),
                ..Default::default()
            },
            |ui| {
                edit_comparison(
                    ui,
                    id,
                    "split",
                    old,
                    Some(&comparison),
                    Some(&comparison),
                    &(true, Vec::new(), Vec::new()),
                    None,
                    FileEditor {
                        file: "fixture.txt",
                        base,
                        generation: 1,
                        wrap: false,
                        dark: true,
                        prefs: &prefs,
                        editable: false,
                        changed: &[],
                        removed: &[],
                        old_runs: &[],
                        jump: None,
                        scroll: None,
                        spacers: false,
                    },
                    &mut draft,
                    (false, false),
                    Some((&versions, super::Matching::default())),
                );
            },
        );
        output.textures_delta.clear();
    }
    assert_eq!(draft.find.hit().map(|m| m.line), Some(1));
}

#[cfg(test)]
#[test]
fn headless_split_view_has_no_minimap_even_when_its_rows_are_aligned() {
    use egui::RawInput;
    let ctx = egui::Context::default();
    let old = "one\ntwo\nthree\n";
    let base = "one\n2\nthree\n";
    let comparison = crate::app::textdiff::compare(old, base, false);
    let mut draft = DiffUi::default();
    let id = egui::Id::unique("small_split");
    let prefs = EditorPrefs {
        font: egui::FontId::monospace(crate::app::theme::text::CODE),
        tab: 4,
        crlf: false,
        hard_tabs: false,
        syntax: false,
        numbers: true,
        sticky: false, minimap: true,
        guides: false,
        whitespace: Default::default(),
    };
    let map_id = editor_id(draft.editor).with("minimap");
    for _ in 0..3 {
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 600.0))),
                ..Default::default()
            },
            |ui| {
                edit_comparison(
                    ui,
                    id,
                    "split",
                    old,
                    Some(&comparison),
                    Some(&comparison),
                    &(true, Vec::new(), Vec::new()),
                    None,
                    FileEditor {
                        file: "fixture.txt",
                        base,
                        generation: 1,
                        wrap: false,
                        dark: true,
                        prefs: &prefs,
                        editable: true,
                        changed: &[],
                        removed: &[],
                        old_runs: &[],
                        jump: None,
                        scroll: None,
                        spacers: false,
                    },
                    &mut draft,
                    (false, false),
                    None,
                );
            },
        );
        output.textures_delta.clear();
    }
    assert!(ctx.read_response(map_id).is_none(), "Split view keeps its overview ruler instead");
}

#[cfg(test)]
#[test]
fn headless_rectangle_paints_each_range_without_a_linear_highlight() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let mut draft = DiffUi::default();
    let id = editor_id(draft.editor);
    let prefs = EditorPrefs {
        font: egui::FontId::monospace(crate::app::theme::text::CODE), tab: 4, crlf: false, syntax: true, numbers: true,
        hard_tabs: false, guides: false, whitespace: Default::default(), sticky: false, minimap: false,
    };
    let linear = egui::Color32::from_rgb(17, 222, 137);
    let mut run = |events: Vec<Event>| {
        let mut output = ctx.run_ui(RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0))),
            events: std::iter::once(Event::ModifiersChanged(Modifiers::ALT)).chain(events).collect(),
            ..Default::default()
        }, |ui| {
            ui.visuals_mut().selection.bg_fill = linear;
            file_editor(ui, &mut draft, FileEditor {
                file: "notes.txt", base: "abcdefgh\nabcdefgh\nabcdefgh\n", generation: 1, wrap: false,
                dark: true, prefs: &prefs, editable: false, changed: &[], removed: &[], old_runs: &[],
                jump: None, scroll: None, spacers: false,
            });
        });
        output.textures_delta.clear();
        output.shapes
    };
    run(vec![]);
    let start = ctx.read_response(id).unwrap().rect.min + vec2(9.0, 6.0);
    let end = start + vec2(21.0, editor_line_height(&prefs.font) * 2.0);
    run(vec![Event::PointerMoved(start), Event::PointerButton {
        pos: start, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::ALT,
    }]);
    let mut ranges = 0;
    for clipped in run(vec![Event::PointerMoved(end)]) {
        match clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == ACCENT.gamma_multiply(0.26) => ranges += 1,
            egui::Shape::Text(text) => {
                for row in &text.galley.rows {
                    assert!(!row.visuals.mesh.vertices.iter().any(|v| v.color == linear));
                }
            }
            _ => {}
        }
    }
    assert_eq!(ranges, 3);
}

#[cfg(test)]
#[test]
fn headless_ctrl_click_on_a_web_address_follows_it() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let text = "https://example.com/docs and more text\nplain line\n";
    let mut draft = DiffUi::default();
    let id = editor_id(draft.editor);
    let prefs = EditorPrefs {
        font: egui::FontId::monospace(crate::app::theme::text::CODE),
        tab: 4,
        crlf: false,
        syntax: true,
        numbers: true,
        hard_tabs: false, guides: false, whitespace: Default::default(), sticky: false, minimap: false,
    };
    let run = |draft: &mut DiffUi, modifiers: Modifiers, events: Vec<Event>| {
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0))),
                events: std::iter::once(Event::ModifiersChanged(modifiers)).chain(events).collect(),
                ..Default::default()
            },
            |ui| {
                file_editor(
                    ui,
                    draft,
                    FileEditor {
                        file: "notes.txt",
                        base: text,
                        generation: 1,
                        wrap: false,
                        dark: true,
                        prefs: &prefs,
                        editable: false,
                        changed: &[],
                        removed: &[],
                        old_runs: &[],
                        jump: None,
                        scroll: None,
                        spacers: false,
                    },
                );
            },
        );
        output.textures_delta.clear();
        output.platform_output.cursor_icon
    };
    run(&mut draft, Modifiers::NONE, vec![]);
    let area = ctx.read_response(id).expect("the editor is shown").rect;
    let on_link = area.min + vec2(40.0, 6.0);
    let on_plain = area.min + vec2(40.0, 6.0 + editor_line_height(&prefs.font));
    let click = |pos, modifiers| {
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers },
            Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers },
        ]
    };
    // Without Ctrl, a click only places the caret.
    run(&mut draft, Modifiers::NONE, click(on_link, Modifiers::NONE));
    assert_eq!(draft.follow_link, None);
    let ctrl = Modifiers::COMMAND;
    let icon = run(&mut draft, ctrl, vec![Event::PointerMoved(on_link)]);
    assert_eq!(icon, egui::CursorIcon::PointingHand, "a hand over the link with Ctrl held");
    run(&mut draft, ctrl, click(on_plain, ctrl));
    assert_eq!(draft.follow_link, None, "no link on the plain line");
    run(&mut draft, ctrl, click(on_link, ctrl));
    assert_eq!(draft.follow_link.as_deref(), Some("https://example.com/docs"));
}

#[cfg(test)]
#[test]
fn headless_sticky_lines_name_the_blocks_above_and_go_to_them() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let body: String = (0..200).map(|i| format!("        work({i});\n")).collect();
    let text = format!("mod outer {{\n    fn inner() {{\n{body}    }}\n}}\n");
    let mut draft = DiffUi::default();
    let id = editor_id(draft.editor);
    let font = egui::FontId::monospace(crate::app::theme::text::CODE);
    let height = editor_line_height(&font);
    let run = |draft: &mut DiffUi, sticky: bool, scroll: Option<f32>, events: Vec<Event>| {
        let prefs = EditorPrefs { font: font.clone(), tab: 4, crlf: false, syntax: false, numbers: true, hard_tabs: false, guides: false, whitespace: Default::default(), minimap: false, sticky };
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0))),
                events,
                ..Default::default()
            },
            |ui| {
                file_editor(
                    ui,
                    draft,
                    FileEditor {
                        file: "lib.rs",
                        base: &text,
                        generation: 1,
                        wrap: false,
                        dark: true,
                        prefs: &prefs,
                        editable: true,
                        changed: &[],
                        removed: &[],
                        old_runs: &[],
                        jump: None,
                        scroll,
                        spacers: false,
                    },
                );
            },
        );
        output.textures_delta.clear();
    };
    let sticky = |row: usize| ctx.read_response(id.with(("sticky", row)));
    run(&mut draft, true, None, vec![]);
    assert!(sticky(0).is_none(), "nothing is sticky at the top of the file");
    run(&mut draft, true, Some(height * 100.0), vec![]);
    run(&mut draft, true, None, vec![]);
    let (outer, inner) = (sticky(0).expect("the outer block"), sticky(1).expect("the inner block"));
    assert!(sticky(2).is_none());
    assert_eq!(inner.rect.top(), outer.rect.bottom());
    let scrolled = ctx.read_response(id).unwrap().rect.top();
    // Click the inner block's line: the editor goes to it.
    let at = inner.rect.center();
    let press = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    run(&mut draft, true, None, vec![Event::PointerMoved(at), press(true)]);
    run(&mut draft, true, None, vec![press(false)]);
    assert_eq!(draft.sticky_jump, Some(1));
    // The scroll is animated.
    for _ in 0..90 {
        run(&mut draft, true, None, vec![]);
    }
    assert_eq!(draft.sticky_jump, None);
    let state = egui::TextEdit::load_state(&ctx, id).unwrap();
    let caret = state.cursor.char_range().unwrap().primary.index;
    assert_eq!(caret, egui::text::CCursor::new("mod outer {\n".chars().count()).index, "the caret is on line 2");
    let top = ctx.read_response(id).unwrap().rect.top();
    assert!(top > scrolled + height * 90.0, "scrolled back up to the block: {scrolled} -> {top}");
    // Turned off, nothing stays at the top.
    run(&mut draft, false, Some(height * 100.0), vec![]);
    run(&mut draft, false, None, vec![]);
    assert!(sticky(0).is_none());
}
