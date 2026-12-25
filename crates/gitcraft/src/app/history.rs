//! File History and Blame for one file: the commits that changed it on the left, and the
//! selected commit's change or who last changed each line on the right.

use super::widgets::Tip;
use super::App;
use super::ctxmenu::Later;
use super::icons::{self, Icon};
use super::repo::{DiffTarget, HistoryMode, HistoryTarget, Loaded, RepoTab, Selection};
use super::theme::{GOOD, p};
use super::widgets::{self, MODIFIED, REMOVED, lane_color};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use gitcraft_core::files::{BlameLine, BlameRevision, FileHistoryCursor, HistoryEntry};
use gitcraft_core::git::DiffSource;
use std::collections::HashMap;
use crate::app::theme::text;

pub struct HistoryUi {
    pub file: String,
    pub start: Option<String>,
    pub entries: Vec<HistoryEntry>,
    pub cursor: Option<FileHistoryCursor>,
    pub loading: bool,
    pub error: Option<String>,
    pub ignore_revs: bool,
    pub blame: HashMap<(String, Option<String>, bool), Loaded<Vec<BlameLine>>>,
    /// The blame reads running, by key: a finished read fills its entry only if it is still the
    /// one awaited (a change in the working folder asks for a new one).
    pub blame_reads: HashMap<(String, Option<String>, bool), u64>,
    pub hover: Option<String>,
    /// The read whose page is awaited.
    pub request: u64,
}

impl Default for HistoryUi {
    fn default() -> Self {
        HistoryUi { file: String::new(), start: None, entries: Vec::new(), cursor: None, loading: false, error: None, ignore_revs: true, blame: HashMap::new(), blame_reads: HashMap::new(), hover: None, request: 0 }
    }
}

/// "3d", "2w": the first unit that fits, coloured red, orange or green by age.
pub fn time_since(unix: i64, now: i64) -> (String, Color32) {
    use gitcraft_core::metrics as m;
    let red = REMOVED;
    let orange = MODIFIED;
    let secs = now - unix;
    let units: [(u32, &str, Color32); 6] = [(m::TIME_YEAR_SECS, "year", red), (m::TIME_MONTH_SECS, "month", red), (m::TIME_WEEK_SECS, "week", red), (m::TIME_DAY_SECS, "day", orange), (m::TIME_HOUR_SECS, "hour", GOOD), (m::TIME_MINUTE_SECS, "minute", GOOD)];
    for (len, unit, color) in units {
        if secs >= len as i64 {
            return (tr!("app-age-short", unit = unit, count = secs / len as i64), color);
        }
    }
    if secs > 0 { (tr!("app-age-short", unit = "second", count = secs), GOOD) } else { ("--".into(), p().fg3) }
}

impl App {
    fn want_history_page(&mut self, tab: u64) {
        let Some(r) = self.repo_mut(tab) else { return };
        if r.history_ui.loading {
            return;
        }
        r.history_ui.loading = true;
        let (path, file, cursor) = (r.path.clone(), r.history_ui.file.clone(), r.history_ui.cursor.clone());
        let cursor = cursor.or_else(|| r.history_ui.start.clone().map(|tip| FileHistoryCursor { tip, offset: 0 }));
        // Each read has a number; only the latest one's page is added, so a read for this file
        // from before it was opened again doesn't add its page.
        self.history_reads += 1;
        let request = self.history_reads;
        if let Some(r) = self.repo_mut(tab) {
            r.history_ui.request = request;
        }
        self.spawn(move || {
            let result = gitcraft_core::files::file_history_page(std::path::Path::new(&path), &file, cursor, gitcraft_core::metrics::FILE_HISTORY_MAX);
            super::Msg::FileHistory { tab, file, request, result }
        });
    }

    pub(crate) fn history_loaded(&mut self, tab: u64, file: String, request: u64, result: Result<gitcraft_core::files::FileHistoryPage, String>) {
        let Some(r) = self.repo_mut(tab) else { return };
        if r.history_ui.file != file || r.history_ui.request != request {
            return;
        }
        r.history_ui.loading = false;
        match result {
            Ok(page) => {
                r.history_ui.entries.extend(page.entries);
                r.history_ui.cursor = page.cursor;
                r.history_ui.error = None;
            }
            Err(e) => r.history_ui.error = Some(e),
        }
    }

    fn want_blame(&mut self, tab: u64, file: String, rev: Option<String>, ignore: bool) {
        let Some(r) = self.repo_mut(tab) else { return };
        let key = (file.clone(), rev.clone(), ignore);
        if r.history_ui.blame.contains_key(&key) {
            return;
        }
        r.history_ui.blame.insert(key.clone(), Loaded::Loading);
        let request = super::unique_id();
        r.history_ui.blame_reads.insert(key.clone(), request);
        let path = r.path.clone();
        self.spawn(move || super::Msg::Blame { tab, key, request, result: gitcraft_core::files::blame(std::path::Path::new(&path), &file, rev.as_deref(), ignore) });
    }

    pub(crate) fn history_view(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, target: &HistoryTarget, later: &mut Vec<Later>) {
        let c = p();
        let avatar_source = r.view.as_ref().and_then(|v| v.data.avatar_source.as_ref());
        if r.history_ui.file != target.file || r.history_ui.start != target.start {
            let ignore = r.history_ui.ignore_revs;
            r.history_ui = HistoryUi { file: target.file.clone(), start: target.start.clone(), ignore_revs: ignore, ..Default::default() };
            later.push(Box::new(move |app| app.want_history_page(tab)));
        }
        let h = &mut r.history_ui;
        let selected = target.sha.as_ref().and_then(|s| h.entries.iter().find(|e| e.commit.sha == *s));
        let current = selected.or(h.entries.first()).map(|e| (e.commit.sha.clone(), e.path.clone(), e.original_path.clone(), e.commit.parents.first().cloned()));
        let blame_file = if target.sha == target.start || target.sha.is_none() { Some(target.file.clone()) } else { selected.map(|e| e.path.clone()) };
        let w = ui.available_width();
        let (bar, _) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::BAR), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, c.toolbar.gamma_multiply(0.6));
        ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        icons::paint(ui, Rect::from_min_size(pos2(bar.left() + 12.0, bar.center().y - 7.0), Vec2::splat(14.0)), Icon::History, 14.0, c.link);
        let title = ui.painter().text(pos2(bar.left() + 34.0, bar.center().y), Align2::LEFT_CENTER, tr!("repo-file-history"), super::fonts::semibold(text::BODY), c.white(1.0));
        let mut set: Option<HistoryTarget> = None;
        let mut close = false;
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(8.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        right.spacing_mut().item_spacing.x = crate::app::theme::space::SM;
        if widgets::icon_button(&mut right, Icon::X, 16.0, tr!("repo-close-esc")).clicked() {
            close = true;
        }
        if target.mode == HistoryMode::Blame {
            widgets::checkbox(&mut right, &mut h.ignore_revs, tr!("repo-ignore-revisions"), crate::app::theme::text::CAPTION).tip(tr!("repo-apply-gits-blame-ignore-lists-including"));
        }
        // History / Blame switch.
        let modes = [HistoryMode::History, HistoryMode::Blame];
        let items = [(Some(Icon::History), tr!("repo-history")), (Some(Icon::ScanLine), tr!("repo-blame"))];
        let selected = modes.iter().position(|m| *m == target.mode).unwrap_or(0);
        let seg_id = right.scope_id().with("hmode");
        if let Some(i) = widgets::segmented(&mut right, seg_id, None, crate::app::theme::size::CONTROL_SM, &items, selected) {
            set = Some(HistoryTarget { mode: modes[i].clone(), ..target.clone() });
        }
        let room = right.available_width() - (title.right() - bar.left()) - 8.0;
        let g = widgets::fit(ui, &target.file, FontId::proportional(text::ROW), c.fg2, room.max(20.0));
        ui.painter().galley(pos2(title.right() + 8.0, bar.center().y - g.size().y / 2.0), g, c.fg2);
        if !ui.ctx().egui_wants_keyboard_input() && !super::dialog_open(ui.ctx()) && !egui::Popup::is_any_open(ui.ctx())
            && ui.input(|i| i.key_pressed(egui::Key::Escape))
        {
            close = true;
        }
        // List and detail.
        let body = ui.available_rect_before_wrap();
        let list = Rect::from_min_size(body.min, vec2(250.0, body.height()));
        let detail = Rect::from_min_max(pos2(list.right() + 1.0, body.top()), body.max);
        ui.painter().rect_filled(list, CornerRadius::ZERO, c.panel);
        ui.painter().line_segment([list.right_top(), list.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        let mut on_graph: Option<String> = None;
        let now = chrono::Local::now().timestamp();
        let mut lui = ui.new_child(egui::UiBuilder::new().max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
        egui::ScrollArea::vertical().id_salt(("hist_list", tab)).auto_shrink([false, false]).show(&mut lui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let note = |ui: &mut Ui, t: &str, color: Color32| {
                egui::Frame::new().inner_margin(egui::Margin::same(crate::app::theme::space::MD as i8)).show(ui, |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(t).size(text::SMALL).color(color)).wrap());
                });
            };
            if let Some(e) = &h.error
                && h.entries.is_empty()
            {
                note(ui, &tr!("repo-could-not-load-file-history", error = e), REMOVED);
                // The first page failed: read it again (later pages have their own retry).
                if h.cursor.is_none() && !h.loading {
                    ui.horizontal(|ui| {
                        ui.add_space(crate::app::theme::space::MD);
                        if widgets::button(ui, widgets::Kind::Default, None, tr!("repo-retry"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                            later.push(Box::new(move |app| app.want_history_page(tab)));
                        }
                    });
                }
            }
            if h.loading && h.entries.is_empty() {
                note(ui, tr!("repo-loading-history"), c.fg3);
            }
            if !h.loading && h.error.is_none() && h.entries.is_empty() {
                note(ui, tr!("repo-no-commits-touch-this-file"), c.fg3);
            }
            if target.mode == HistoryMode::Blame && target.start.is_none() {
                let (row, resp) = ui.allocate_exact_size(vec2(250.0, 34.0), Sense::click());
                let on = target.sha.is_none();
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, tr!("repo-working-folder-current")));
                ui.painter().rect_filled(row, CornerRadius::ZERO, if on { c.selrow } else if resp.hovered() { c.hoverrow } else { Color32::TRANSPARENT });
                widgets::focus_ring(ui, &resp, row.shrink(3.0), CornerRadius::same(crate::app::theme::radius::SM));
                ui.painter().text(pos2(row.left() + 12.0, row.center().y), Align2::LEFT_CENTER, tr!("repo-working-folder-current"), FontId::proportional(text::ROW), if on { c.white(1.0) } else { c.fg });
                ui.painter().line_segment([row.left_bottom(), row.right_bottom()], Stroke::new(1.0, c.white(0.05)));
                if resp.clicked() {
                    set = Some(HistoryTarget { sha: None, ..target.clone() });
                }
            }
            let current_sha = current.as_ref().map(|c| c.0.clone());
            for e in &h.entries {
                let path_label = if let Some(previous) = &e.original_path {
                    let verb = if e.status == 'C' { tr!("repo-copied-from") } else { tr!("repo-renamed-from") };
                    Some(format!("{verb} {previous}"))
                } else {
                    (e.path != target.file).then(|| tr!("repo-path-then", path = e.path))
                };
                let height = if path_label.is_some() { 62.0 } else { 48.0 };
                let (row, resp) = ui.allocate_exact_size(vec2(250.0, height), Sense::click());
                let on = Some(&e.commit.sha) == current_sha.as_ref() && (target.mode == HistoryMode::History || target.sha.is_some());
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, &e.commit.summary));
                ui.painter().rect_filled(row, CornerRadius::ZERO, if on { c.selrow } else if resp.hovered() { c.hoverrow } else { Color32::TRANSPARENT });
                widgets::focus_ring(ui, &resp, row.shrink(3.0), CornerRadius::same(crate::app::theme::radius::SM));
                ui.painter().line_segment([row.left_bottom(), row.right_bottom()], Stroke::new(1.0, c.white(0.05)));
                widgets::paint_avatar_source(ui, pos2(row.left() + 12.0 + 12.0, row.top() + 8.0 + 12.0), 24.0, &e.commit.author, &e.commit.email, avatar_source, &e.commit.sha);
                let x = row.left() + 44.0;
                let g = widgets::fit(ui, &e.commit.summary, FontId::proportional(text::ROW), c.white(1.0), row.right() - x - 8.0);
                ui.painter().galley(pos2(x, row.top() + 8.0), g, c.white(1.0));
                let (since, color) = time_since(e.commit.time, now);
                let mut job = egui::text::LayoutJob::default();
                let small = FontId::proportional(text::CAPTION);
                job.append(&format!("{} · ", e.commit.author), 0.0, egui::TextFormat::simple(small.clone(), c.fg3));
                job.append(&since, 0.0, egui::TextFormat::simple(small.clone(), color));
                job.append(" · ", 0.0, egui::TextFormat::simple(small.clone(), c.fg3));
                job.append(&e.commit.sha.chars().take(6).collect::<String>(), 0.0, egui::TextFormat::simple(FontId::monospace(text::CODE_SM), c.fg3));
                job.wrap = egui::text::TextWrapping::truncate_at_width(row.right() - x - 8.0);
                let g = ui.painter().layout_job(job);
                ui.painter().galley(pos2(x, row.top() + 26.0), g, c.fg3);
                if let Some(path_label) = &path_label {
                    let g = widgets::fit(ui, path_label, FontId::proportional(text::MICRO), c.fg3, row.right() - x - 8.0);
                    ui.painter().galley(pos2(x, row.top() + 42.0), g, c.fg3);
                }
                let tip = e.original_path.as_ref().map_or(tr!("repo-double-click-to-view-on-the").into(), |previous| {
                    tr!("repo-double-click-to-view-on-the-2", previous = previous, path = e.path)
                });
                let resp = resp.tip(tip);
                if resp.double_clicked() {
                    on_graph = Some(e.commit.sha.clone());
                } else if resp.clicked() {
                    set = Some(HistoryTarget { sha: Some(e.commit.sha.clone()), ..target.clone() });
                }
            }
            if h.cursor.is_some() {
                ui.add_space(crate::app::theme::space::SM);
                ui.horizontal(|ui| {
                    ui.add_space(crate::app::theme::space::MD);
                    let label = if h.loading { tr!("repo-loading-older-history") } else if h.error.is_some() { tr!("repo-retry-older-history") } else { tr!("repo-load-older-history") };
                    if widgets::button(ui, widgets::Kind::Default, None, label, crate::app::theme::size::CONTROL_SM, !h.loading).clicked() {
                        later.push(Box::new(move |app| app.want_history_page(tab)));
                    }
                });
            }
        });
        let mut dui = ui.new_child(egui::UiBuilder::new().max_rect(detail).layout(egui::Layout::top_down(egui::Align::Min)));
        dui.set_clip_rect(detail);
        match target.mode {
            HistoryMode::History => {
                if let Some((sha, file, previous, parent)) = current {
                    let (bar, _) = dui.allocate_exact_size(vec2(detail.width(), 26.0), Sense::hover());
                    dui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0, c.white(0.05)));
                    let link_r = dui.painter().text(pos2(bar.right() - 12.0, bar.center().y), Align2::RIGHT_CENTER, tr!("repo-view-on-graph"), FontId::proportional(text::CAPTION), c.link);
                    let link_id = dui.scope_id().with("on_graph");
                    if widgets::clickable(&mut dui, link_r, link_id, egui::Role::Link, tr!("repo-view-on-graph"), CornerRadius::same(crate::app::theme::radius::SM)).clicked() {
                        on_graph = Some(sha.clone());
                    }
                    let g = widgets::fit_path(&dui, &file, FontId::proportional(text::CAPTION), c.fg2, link_r.left() - bar.left() - 24.0);
                    dui.painter().galley(pos2(bar.left() + 12.0, bar.center().y - g.size().y / 2.0), g, c.fg2);
                    if let Some(previous) = previous.as_deref() {
                        super::diff::rename_paths(&mut dui, previous, &file, later);
                    }
                    let t = DiffTarget { source: DiffSource::Commit(sha.clone()), file: file.clone(), untracked: false, parent: parent.clone() };
                    self.history_diff(&mut dui, tab, r, &t, later);
                }
            }
            HistoryMode::Blame => match blame_file {
                Some(file) => {
                    let ignore = h.ignore_revs;
                    let key = (file.clone(), target.sha.clone(), ignore);
                    match h.blame.get(&key) {
                        None => {
                            let (f, s) = (file.clone(), target.sha.clone());
                            later.push(Box::new(move |app| app.want_blame(tab, f, s, ignore)));
                        }
                        Some(Loaded::Loading) => {
                            dui.label(egui::RichText::new(tr!("repo-loading-blame")).size(text::BODY).color(c.fg3));
                        }
                        Some(Loaded::Failed(e)) => {
                            dui.label(egui::RichText::new(e).size(text::BODY).color(REMOVED));
                        }
                        Some(Loaded::Ready(lines)) => {
                            match blame_view(&mut dui, lines, &mut h.hover, self.settings.flag("wordWrap", false), later) {
                                Some(BlameAction::Origin(sha)) => on_graph = Some(sha),
                                Some(BlameAction::Previous(revision)) => {
                                    set = Some(HistoryTarget {
                                        file: revision.path, mode: HistoryMode::Blame,
                                        start: Some(revision.sha.clone()), sha: Some(revision.sha),
                                    });
                                }
                                None => {}
                            }
                        }
                    }
                }
                None => {
                    let t = if h.loading { tr!("repo-loading-file-history") } else { tr!("repo-select-a-revision-from-this-files") };
                    dui.label(egui::RichText::new(t).size(text::BODY).color(c.fg3));
                }
            },
        }
        if let Some(sha) = on_graph {
            if r.commit(&sha).is_some() {
                r.ui.select(Selection::Commit(sha));
            } else {
                later.push(Box::new(|app| app.toast(false, tr!("repo-this-commit-is-outside-the-loaded"))));
            }
            return;
        }
        if close {
            r.ui.history = None;
        } else if let Some(t) = set {
            r.ui.history = Some(t);
        }
    }

    /// One commit's change to the file, compared inline or split.
    fn history_diff(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, target: &DiffTarget, later: &mut Vec<Later>) {
        let c = p();
        let key = super::diff::diff_key(target, false);
        let cache = self.diffs.get(&(tab, key.clone()));
        let Some(cache) = cache else {
            let t = target.clone();
            later.push(Box::new(move |app| app.want_diff(tab, t, false)));
            return;
        };
        let v = match &cache.versions {
            Some(Loaded::Ready(v)) => v,
            Some(Loaded::Failed(e)) => {
                ui.label(egui::RichText::new(e).size(text::BODY).color(c.fg3));
                return;
            }
            _ => {
                ui.label(egui::RichText::new(tr!("repo-loading")).size(text::BODY).color(c.fg3));
                return;
            }
        };
        if v.too_large {
            ui.label(egui::RichText::new(tr!("repo-this-file-exceeds-the-preview-limit")).size(text::BODY).color(c.fg3));
            return;
        }
        if v.binary {
            ui.label(egui::RichText::new(tr!("repo-binary-file")).size(text::BODY).color(c.fg3));
            return;
        }
        let matching = super::textdiff::Matching::of(&self.diff_options());
        let dark = c.dark;
        let comparison = cache.current_comparison(matching, None);
        if cache.comparing.is_none() && (comparison.is_none() || cache.hl.as_ref().is_none_or(|h| h.0 != dark)) {
            let wanted = (matching, None, dark);
            let (old, new, file) = (v.old.clone().unwrap_or_default(), v.new.clone().unwrap_or_default(), target.file.clone());
            let target_key = key.clone();
            later.push(Box::new(move |app| app.compare_later(tab, target_key, file, old, new, wanted)));
        }
        if let Some(cmp) = comparison {
            let empty = (dark, Vec::new(), Vec::new());
            let hl = cache.hl.as_ref().filter(|h| h.0 == dark).unwrap_or(&empty);
            let split = self.settings.string("diffMode", "hunk") == "split";
            let wrap = self.settings.flag("wordWrap", false);
            let prefs = self.editor_prefs(ui.ctx());
            let source = super::diff::ComparisonSource {
                characters: self.settings.flag("diffCharacters",false),
                blame: None,
                texts: [v.old.as_deref().unwrap_or(""), v.new.as_deref().unwrap_or("")],
                unicode: cache.unicode.as_ref(),
                collapse: self.settings.flag("diffCollapseUnchanged", true),
            };
            if let Some([old, new]) = cmp.line_endings {
                ui.label(tr!("diff-only-the-line-endings-changed", old = old.key(), new = new.key()));
            }
            super::diff::compare_view(ui, ui.scope_id().with(("hist_cmp", &key)), (cache.generation, matching), None, cmp, &prefs, split, wrap, hl, source, false, false, &mut r.diff_ui.jump, None, None);
        }
    }
}

/// What a blame result's drawing needs that doesn't change from frame to frame.
struct BlameMeta {
    colors: HashMap<String, Color32>,
    longest: f32,
}

enum BlameAction {
    Origin(String),
    Previous(BlameRevision),
}

/// Blame: each run of lines from one commit has a coloured bar with its author, age and sha.
fn blame_view(ui: &mut Ui, lines: &[BlameLine], hover: &mut Option<String>, wrap: bool, later: &mut Vec<Later>) -> Option<BlameAction> {
    let c = p();
    let font = FontId::monospace(text::CODE);
    // What is worked out once for a blame result (found again by where its lines are) rather than every frame.
    let result = ui.scope_id().with(("blame_meta", lines.as_ptr().addr(), lines.len()));
    let meta: std::sync::Arc<BlameMeta> = match ui.data(|d| d.get_temp(result)) {
        Some(meta) => meta,
        None => {
            let mut colors: HashMap<String, Color32> = HashMap::new();
            for l in lines {
                let n = colors.len();
                colors.entry(l.sha.clone()).or_insert_with(|| lane_color(n));
            }
            let longest = lines.iter().map(|l| l.text.len()).max().unwrap_or(0) as f32 * 7.3 + 300.0;
            let meta = std::sync::Arc::new(BlameMeta { colors, longest });
            ui.data_mut(|d| d.insert_temp(result, meta.clone()));
            meta
        }
    };
    let colors = &meta.colors;
    // With word wrap a long line takes several rows; the tops of all lines come from laying them out once per width.
    let text_width = (ui.available_width() - 294.0).max(120.0);
    let tops: Option<std::sync::Arc<Vec<f32>>> = wrap.then(|| {
        let id = result.with(text_width.to_bits());
        if let Some(tops) = ui.data(|d| d.get_temp::<std::sync::Arc<Vec<f32>>>(id)) {
            return tops;
        }
        let mut tops = Vec::with_capacity(lines.len() + 1);
        let mut y = 0.0;
        for l in lines {
            tops.push(y);
            let g = ui.painter().layout(l.text.clone(), font.clone(), Color32::WHITE, text_width);
            y += g.size().y.max(19.0);
        }
        tops.push(y);
        let tops = std::sync::Arc::new(tops);
        ui.data_mut(|d| d.insert_temp(id, tops.clone()));
        tops
    });
    let row_top = |i: usize| tops.as_ref().map_or(i as f32 * 19.0, |t| t[i]);
    let row_height = |i: usize| tops.as_ref().map_or(19.0, |t| t[i + 1] - t[i]);
    let total_height = row_top(lines.len());
    let uncommitted = |l: &BlameLine| !l.sha.is_empty() && l.sha.bytes().all(|b| b == b'0');
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    let text = format!("{} · ", tr!("repo-blame-line-count", count = lines.len()));
    let g = ui.painter().layout_no_wrap(text, FontId::proportional(text::CAPTION), c.fg3);
    let gw = g.size().x;
    ui.painter().galley(pos2(head.left() + 12.0, head.center().y - g.size().y / 2.0), g, c.fg3);
    let cr = ui.painter().text(pos2(head.left() + 12.0 + gw, head.center().y), Align2::LEFT_CENTER, tr!("repo-copy-file-text"), FontId::proportional(text::CAPTION), c.link);
    if widgets::clickable(ui, cr, ui.scope_id().with("copy_blame"), egui::Role::Link, tr!("repo-copy-file-text"), CornerRadius::same(crate::app::theme::radius::SM)).clicked() {
        let all = gitcraft_core::files::blame_text(lines);
        later.push(Box::new(move |app| app.copy(&all)));
    }
    let mut pick = None;
    let now = chrono::Local::now().timestamp();
    let longest = if wrap { 0.0 } else { meta.longest };
    let mut new_hover = None;
    egui::ScrollArea::both().id_salt("blame").auto_shrink([false, false]).content_margin(0).show_viewport(ui, |ui, viewport| {
        let width = longest.max(ui.available_width());
        let (_, _) = ui.allocate_exact_size(vec2(width, total_height), Sense::hover());
        let origin = ui.min_rect().min;
        let (first, last) = match &tops {
            Some(tops) => (
                tops.partition_point(|top| *top <= viewport.top()).saturating_sub(1).min(lines.len()),
                tops.partition_point(|top| *top < viewport.bottom()).min(lines.len()),
            ),
            None => ((viewport.top() / 19.0).floor().max(0.0) as usize, ((viewport.bottom() / 19.0).ceil() as usize + 1).min(lines.len())),
        };
        for i in first..last {
            let l = &lines[i];
            let height = row_height(i);
            let row = Rect::from_min_size(origin + vec2(0.0, row_top(i)), vec2(width, height));
            let resp = ui.interact(row, ui.scope_id().with(("blame_row", i)), Sense::hover());
            if resp.hovered() {
                new_hover = Some(l.sha.clone());
            }
            if hover.as_deref() == Some(l.sha.as_str()) {
                ui.painter().rect_filled(row, CornerRadius::ZERO, c.white(0.04));
            }
            let starts = i == 0 || lines[i - 1].sha != l.sha;
            if starts && i > 0 {
                ui.painter().line_segment([row.left_top(), row.right_top()], Stroke::new(1.0, c.white(0.05)));
            }
            let color = if uncommitted(l) { crate::app::theme::p().fg3 } else { colors[l.sha.as_str()] };
            ui.painter().rect_filled(Rect::from_min_size(row.min, vec2(3.0, height)), CornerRadius::ZERO, color);
            if starts || i == first {
                let small = FontId::proportional(text::CAPTION);
                let who = if uncommitted(l) { tr!("repo-you").to_owned() } else { l.author.clone() };
                let g = widgets::fit(ui, &who, small.clone(), c.white(0.85), 90.0);
                let gw = g.size().x;
                ui.painter().galley(pos2(row.left() + 8.0, row.center().y - g.size().y / 2.0), g, c.white(0.85));
                let (since, sc) = if uncommitted(l) { (tr!("repo-blame-uncommitted").to_owned(), c.fg3) } else { time_since(l.time, now) };
                ui.painter().text(pos2(row.left() + 14.0 + gw, row.center().y), Align2::LEFT_CENTER, since, small, sc);
                if !uncommitted(l) {
                    ui.painter().text(pos2(row.left() + 205.0, row.center().y), Align2::RIGHT_CENTER, l.sha.chars().take(6).collect::<String>(), FontId::monospace(text::CODE_SM), c.link);
                }
                let meta_rect = Rect::from_min_size(row.min, vec2(208.0, 19.0));
                let tip = if uncommitted(l) { tr!("repo-not-committed-yet").to_owned() } else { tr!("repo-click-to-view-on-the-graph", summary = l.summary, date = widgets::format_date(l.time, "MM/DD/YYYY @ h:mm A")) };
                let mresp = widgets::clickable(ui, meta_rect, ui.scope_id().with(("blame_meta", i)), egui::Role::Link, &tip, CornerRadius::same(crate::app::theme::radius::SM));
                if mresp.tip(tip).clicked() && !uncommitted(l) {
                    pick = Some(BlameAction::Origin(l.sha.clone()));
                }
                if !uncommitted(l) || l.previous.is_some() {
                    let bounds = Rect::from_min_size(row.min + vec2(208.0, 0.0), vec2(22.0, 19.0));
                    let mut actions = ui.new_child(egui::UiBuilder::new().id_salt(("blame_actions", i)).max_rect(bounds));
                    let response = widgets::icon_button(&mut actions, Icon::EllipsisVertical, 12.0, tr!("repo-blame-revision-actions"));
                    egui::Popup::menu(&response).show(|ui| {
                        if let Some(revision) = &l.previous {
                            if ui.button(tr!("repo-view-previous-revision")).tip(format!("{} · {}", &revision.sha[..7], revision.path)).clicked() {
                                pick = Some(BlameAction::Previous(revision.clone()));
                                ui.close();
                            }
                        } else {
                            ui.add_enabled(false, egui::Button::new(tr!("repo-no-previous-revision")));
                        }
                        if !uncommitted(l) {
                            if ui.button(tr!("repo-view-originating-commit")).clicked() {
                                pick = Some(BlameAction::Origin(l.sha.clone()));
                                ui.close();
                            }
                            if ui.button(tr!("repo-copy-commit-sha")).clicked() {
                                let sha = l.sha.clone();
                                later.push(Box::new(move |app| app.copy(&sha)));
                                ui.close();
                            }
                        }
                    });
                }
            }
            // The line number and text start at the row's first line when the text wraps.
            let first_line_y = row.top() + 9.5;
            ui.painter().text(pos2(row.left() + 230.0 + 44.0 - 8.0, first_line_y), Align2::RIGHT_CENTER, l.line.to_string(), font.clone(), c.fg3);
            ui.painter().line_segment([pos2(row.left() + 274.0, row.top()), pos2(row.left() + 274.0, row.bottom())], Stroke::new(1.0, c.white(0.05)));
            if wrap {
                let g = ui.painter().layout(l.text.clone(), font.clone(), c.white(0.85), text_width);
                ui.painter().galley(pos2(row.left() + 286.0, row.top() + (19.0 - font.size) / 2.0 - 1.0), g, c.white(0.85));
            } else {
                ui.painter().text(pos2(row.left() + 286.0, first_line_y), Align2::LEFT_CENTER, &l.text, font.clone(), c.white(0.85));
            }
        }
    });
    *hover = new_hover;
    pick
}

#[cfg(test)]
mod tests {
    #[test]
    fn ages_pick_the_largest_unit() {
        let now = 1_000_000_000;
        assert_eq!(super::time_since(now - 3 * 86400, now).0, "3d");
        assert_eq!(super::time_since(now - 90, now).0, "1m");
        assert_eq!(super::time_since(now, now).0, "--");
    }
}
