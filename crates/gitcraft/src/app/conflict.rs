//! The merge conflict tool: A (current) and B (incoming) side by side with a check box per line,
//! the Output below, which can also be edited by hand, and saving the result as resolved.

use super::widgets::Tip;
use super::App;
use super::ctxmenu::Later;
use super::diff::DiffUi;
use super::icons::Icon;
use super::repo::{Loaded, RepoTab};
use super::theme::{BAD, p};
use super::widgets::{self, Kind, REMOVED};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use gitcraft_core::actions::Action;
use gitcraft_core::rewrite::ConflictInfo;
use std::collections::HashMap;
use crate::app::theme::text;

#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    Common(Vec<String>),
    Conflict { ours: Vec<String>, base: Vec<String>, theirs: Vec<String>, raw: Vec<String> },
}

#[derive(Clone, Debug, Default)]
pub struct Pick {
    pub a: Vec<bool>,
    pub b: Vec<bool>,
    pub touched: bool,
}

#[derive(Default)]
pub struct ConflictUi {
    pub file: String,
    pub info: Option<Loaded<ConflictInfo>>,
    /// The version being edited, kept while picks or the manual edit are in progress.
    pub base: Option<ConflictInfo>,
    pub picks: HashMap<usize, Pick>,
    pub history: ResolutionHistory,
    pub find: super::diff::find::FileFind,
    pub output_visible: bool,
    /// A separate file-editor session. Its draft is saved only through the conflict guard.
    pub manual: Option<Box<DiffUi>>,
    pub current: usize,
    pub jump: bool,
    pub ai_busy: bool,
    /// The AI's account of each conflict it resolved (shown with the suggestion it made).
    pub ai_notes: Vec<gitcraft_core::ai::ConflictNote>,
    /// Bumped by every edit; an AI answer for an older edit is dropped.
    pub revision: u64,
    pub saving: bool,
    pub show_base: bool,
    /// The latest read of the file's conflict (a run-wide id), so an earlier read, also one from
    /// before the editor opened again, doesn't replace it.
    pub request: u64,
    /// This editor, opened for `file`: an AI answer asked for by an editor closed since is dropped.
    pub editor: u64,
}

// Store only the picks affected by each operation, never another copy of the working file.
type Change = Vec<(usize, Option<Pick>)>;

#[derive(Default)]
pub struct ResolutionHistory {
    undo: std::collections::VecDeque<Change>,
    redo: Vec<Change>,
}

impl ConflictUi {
    pub(super) fn begin_manual(&mut self, text: String) {
        let mut find = std::mem::take(&mut self.find);
        find.source_changed();
        // A fresh id prevents undo, folded positions or cursors leaking across Reset.
        self.manual = Some(Box::new(DiffUi {
            editor: super::unique_id(), editing: true, file_view: true,
            draft: Some(text), find, ..Default::default()
        }));
        self.revision += 1;
    }

    pub(super) fn end_manual(&mut self) {
        if let Some(manual) = self.manual.take() {
            self.find = manual.find;
        }
        self.find.source_changed();
    }

    fn output_text(&self) -> Option<&str> {
        self.manual.as_ref()?.draft.as_deref()
    }

    fn remember(&mut self, indices: &[usize]) {
        self.history.redo.clear();
        if self.history.undo.len() >= 64 {self.history.undo.pop_front();}
        self.history.undo.push_back(indices.iter().map(|&i|(i,self.picks.get(&i).cloned())).collect());
    }

    fn step(&mut self, redo: bool, chunks: &[usize]) {
        if self.saving || self.manual.is_some() { return; }
        let Some(mut changes) = (if redo { self.history.redo.pop() } else { self.history.undo.pop_back() }) else {return};
        for (index, old) in &mut changes {
            *old = match old.take() {
                Some(pick) => self.picks.insert(*index,pick),
                None => self.picks.remove(index),
            };
        }
        if let Some((first,_)) = changes.first() && let Ok(n) = chunks.binary_search(first) {
            self.current=n;
            self.jump=true;
        }
        if redo { self.history.undo.push_back(changes); } else { self.history.redo.push(changes); }
        self.revision+=1;
    }

    fn unresolved_after(&self,chunks:&[usize]) -> Option<usize> {
        (1..=chunks.len()).map(|i|(self.current+i)%chunks.len())
            .find(|&n| !self.picks.get(&chunks[n]).is_some_and(|p|p.touched))
    }
}

/// Complete Git conflict blocks, with markers at least `marker` characters long (the file's
/// conflict-marker size); incomplete or ordinary marker-like text stays as it is.
pub fn parse_conflicts(text: &str, marker: usize) -> Vec<Segment> {
    let normalized = text.replace("\r\n", "\n");
    let mut lines: Vec<&str> = normalized.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let mut out = Vec::new();
    let mut common: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let size = lines[i].chars().take_while(|c| *c == '<').count();
        let opening = size >= if marker == 0 { 7 } else { marker } && (lines[i].len() == size || lines[i][size..].starts_with(' '));
        if !opening {
            common.push(lines[i].to_owned());
            i += 1;
            continue;
        }
        let marker = |line: &str, ch: char| {
            let run: String = std::iter::repeat_n(ch, size).collect();
            line == run || line.starts_with(&format!("{run} "))
        };
        let (mut ours, mut base, mut theirs) = (Vec::new(), Vec::new(), Vec::new());
        let mut part = 0;
        let (mut separator, mut base_seen) = (false, false);
        let mut end = i + 1;
        while end < lines.len() {
            let line = lines[end];
            if marker(line, '<') || marker(line, '>') {
                break;
            }
            if !separator && !base_seen && marker(line, '|') {
                base_seen = true;
                part = 1;
            } else if line == "=".repeat(size) {
                // Markdown headings can use exactly the same underline as
                // Git's separator. Never guess where either side ends.
                if separator {
                    return vec![Segment::Common(lines.into_iter().map(str::to_owned).collect())];
                }
                separator = true;
                part = 2;
            } else {
                match part {
                    0 => ours.push(line.to_owned()),
                    1 => base.push(line.to_owned()),
                    _ => theirs.push(line.to_owned()),
                }
            }
            end += 1;
        }
        if end >= lines.len() || !separator || !marker(lines[end], '>') {
            common.push(lines[i].to_owned());
            i += 1;
            continue;
        }
        if !common.is_empty() {
            out.push(Segment::Common(std::mem::take(&mut common)));
        }
        out.push(Segment::Conflict { ours, base, theirs, raw: lines[i..=end].iter().map(|s| s.to_string()).collect() });
        i = end + 1;
    }
    if !common.is_empty() {
        out.push(Segment::Common(common));
    }
    out
}

/// Untouched chunks keep their markers; picked lines replace touched ones.
fn conflict_output(segments: &[Segment], picks: &HashMap<usize, Pick>, working: &str, sides: [Option<&str>;2]) -> String {
    // Keep the original terminators, including on common lines. The parsed
    // display strings omit CR, and Git adds a separator before an EOF marker.
    let lines: Vec<_> = working.split_inclusive('\n').collect();
    let mut start = 0;
    let mut out = String::new();
    for (i, seg) in segments.iter().enumerate() {
        let len = match seg {
            Segment::Common(lines) => lines.len(),
            Segment::Conflict { raw, .. } => raw.len(),
        };
        let end = start + len;
        if let Segment::Conflict { ours, theirs, .. } = seg
            && let Some(p) = picks.get(&i).filter(|p| p.touched)
        {
            let mut final_side = None;
            for (offset, count, selected, side) in [
                (start + 1, ours.len(), &p.a, 0),
                (end - 1 - theirs.len(), theirs.len(), &p.b, 1),
            ] {
                for (index, &on) in selected.iter().take(count).enumerate() {
                    if on {
                        out.push_str(lines[offset+index]);
                        final_side = (index+1 == count).then_some(side);
                    }
                }
            }
            // Create Conflict Chunks can remove a common tail. Only trust the
            // stage's EOF if projecting this version still reproduces that side.
            if end == lines.len() && out.ends_with('\n')
                && let Some(side) = final_side
                && let Some(text) = sides[side]
                && !text.ends_with('\n')
                && text.lines().eq(segments.iter().flat_map(|segment| match segment {
                    Segment::Common(lines) => lines,
                    Segment::Conflict { ours, theirs, .. } => if side == 0 { ours } else { theirs },
                }).map(String::as_str))
            {
                out.pop();
                if out.ends_with('\r') { out.pop(); }
            }
        } else {
            for line in &lines[start..end] { out.push_str(line); }
        }
        start = end;
    }
    out
}

/// Even an incomplete marker block must not be staged as resolved. `marker` is the file's
/// conflict-marker size.
pub fn has_conflict_markers(text: &str, marker: usize) -> bool {
    let marker = if marker == 0 { 7 } else { marker };
    text.lines().any(|l| {
        let l = l.trim_end_matches('\r');
        for ch in ['<', '|', '>'] {
            let n = l.chars().take_while(|c| *c == ch).count();
            if n >= marker && (l.len() == n || l[n..].starts_with(' ')) {
                return true;
            }
        }
        // A lone `=======` is also how Markdown underlines a heading, so it only counts together with an
        // opening, base or closing marker line, which the checks above already report.
        false
    })
}

fn hex(c: &str) -> Color32 {
    let v = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn next_conflict_file<'a>(files: &[&'a str], current: &str) -> Option<&'a str> {
    let current_index = files.iter().position(|file| *file == current);
    let next = current_index.and_then(|index| files.get(index + 1)).or_else(|| files.first());
    next.copied().filter(|file| *file != current)
}

fn show_base_preview(ui: &mut Ui, rect: Rect, editor: u64, base: &str) {
    if rect.height() <= 28.0 {
        return;
    }
    let c = p();
    let mut panel = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    panel.set_clip_rect(rect);
    panel.spacing_mut().item_spacing.y = 0.0;
    egui::Frame::new().fill(c.toolbar).inner_margin(egui::Margin::symmetric(8, 3)).show(&mut panel, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr!("repo-base-version")).font(crate::app::fonts::semibold(text::SMALL)));
            ui.label(egui::RichText::new(tr!("repo-common-ancestor")).size(text::CAPTION).color(c.fg3));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, Icon::Copy, 13.0, tr!("repo-copy-base-version")).clicked() {
                    ui.ctx().copy_text(base.to_owned());
                }
            });
        });
    });
    if base.is_empty() {
        panel.label(egui::RichText::new(tr!("repo-the-base-file-is-empty")).size(text::SMALL).color(c.fg3));
        return;
    }
    let lines: Vec<&str> = base.lines().collect();
    egui::ScrollArea::both().id_salt(("conflict_base", editor)).auto_shrink([false, false])
        .show_rows(&mut panel, 19.0, lines.len(), |ui, rows| {
            for index in rows {
                ui.horizontal(|ui| {
                    ui.add_sized([38.0, 19.0], egui::Label::new(egui::RichText::new((index + 1).to_string()).monospace().size(text::CODE_SM).color(c.fg3)));
                    ui.add(egui::Label::new(egui::RichText::new(lines[index]).monospace().size(text::CODE)).extend());
                });
            }
        });
}

impl App {
    fn want_conflict(&mut self, tab: u64, file: &str) {
        let Some(r) = self.repo_mut(tab) else { return };
        r.conflict_ui.info = Some(Loaded::Loading);
        let request = super::unique_id();
        r.conflict_ui.request = request;
        let (path, file) = (r.path.clone(), file.to_owned());
        self.spawn(move || Msg::ConflictInfo { tab, info: Box::new(gitcraft_core::rewrite::conflict_info(std::path::Path::new(&path), &file)), file, request });
    }

    /// A read of a file's conflict: used only if it is the editor's latest read of that file.
    pub(crate) fn conflict_loaded(&mut self, tab: u64, file: String, request: u64, info: ConflictInfo) {
        if let Some(r) = self.repo_mut(tab)
            && r.conflict_ui.file == file
            && r.conflict_ui.request == request
        {
            r.conflict_ui.info = Some(Loaded::Ready(info));
        }
    }

    /// Save the output: resolved when no markers remain, otherwise just written.
    /// Returns whether a save was started.
    pub(crate) fn save_conflict(&mut self, tab: u64, utf8: bool) -> bool {
        if self.update.installing() {
            return false;
        }
        let Some(r) = self.repo_mut(tab) else { return false };
        let cu = &mut r.conflict_ui;
        let Some(info) = cu.base.clone().or_else(|| match &cu.info {
            Some(Loaded::Ready(i)) => Some(i.clone()),
            _ => None,
        }) else {
            return false;
        };
        if cu.saving {
            return false;
        }
        let editor = cu.editor;
        if info.decoding_loss && !utf8 {
            let held = self.hold_for_conversion(tab, super::guard::Editor::Conflict);
            self.dialog = Some(super::dialogs::Dialog::confirm_with(
                tr!("repo-review-this-encoding-before-saving"),
                tr!("repo-some-original-bytes-could-not-be"),
                tr!("repo-convert-output-to-utf-8"),
                false,
                move |app, _| {
                    if app.repo(tab).is_some_and(|r| r.conflict_ui.editor == editor) {
                        app.resume_after_conversion(&held);
                        app.save_conflict(tab, true);
                    }
                },
            ));
            return false;
        }
        let working = info.working.clone().unwrap_or_default();
        let segments = parse_conflicts(&working, info.marker_size);
        let output = cu.output_text().map(str::to_owned).unwrap_or_else(|| conflict_output(&segments, &cu.picks, &working, [info.ours.as_deref(), info.theirs.as_deref()]));
        let text = if working.contains("\r\n") && working.split_inclusive('\n').all(|l| !l.ends_with('\n') || l.ends_with("\r\n")) {
            output.replace("\r\n", "\n").replace('\n', "\r\n")
        } else { output.clone() };
        let file = cu.file.clone();
        if !has_conflict_markers(&output, info.marker_size) {
            // The picks and the editor stay until the file is saved and marked resolved
            // (`conflict_resolved`), so a failed save can be tried again. The editor is locked until then, so no
            // edit made after this snapshot can be lost when the editor closes.
            cu.saving = true;
            self.act(tab, Action::SaveResolved { file, content: text, stages: Some(info.stages.clone()), expected: Some(info.working_token.clone()), utf8: Some(utf8) });
        } else {
            cu.saving = true;
            let path = r.path.clone();
            let token = info.working_token.clone();
            let stages = info.stages.clone();
            self.spawn(move || {
                let dir = std::path::Path::new(&path);
                let operation = gitcraft_core::operation::lock_for(dir);
                let _guard = operation.lock().unwrap_or_else(|e| e.into_inner());
                let result = gitcraft_core::rewrite::verify_conflict(dir, &file, Some(&stages))
                    .and_then(|_| gitcraft_core::files::save_checked_mode(dir, &file, &text, Some(&token), utf8))
                    .map(|_| tr!("repo-saved-conflict-markers-remain-to-resolve", file = file));
                Msg::ConflictSaved { tab, editor, result }
            });
        }
        true
    }

    /// The file was saved and marked resolved: close its editor.
    pub(crate) fn conflict_resolved(&mut self, tab: u64, file: &str) {
        if let Some(r) = self.repo_mut(tab)
            && r.conflict_ui.file == file
        {
            r.conflict_ui.saving = false;
            r.conflict_ui.base = None;
            r.conflict_ui.history = Default::default();
            r.conflict_ui.picks.clear();
            r.conflict_ui.end_manual();
            if r.ui.conflict.as_deref() == Some(file) {
                r.ui.conflict = None;
            }
        }
        self.left_saved(tab, super::guard::Editor::Conflict, true);
    }

    pub(crate) fn conflict_saved(&mut self, tab: u64, editor: u64, result: Result<String, String>) {
        let Some(r) = self.repo_mut(tab) else { return };
        // A marker-only save can outlive a clean editor. Its result cannot unlock
        // a successor, release its close guard or offer to convert a different file.
        if r.conflict_ui.editor != editor || !r.conflict_ui.saving {
            match result {
                Ok(text) => self.toast(true, text),
                Err(error) => self.toast(false, error),
            }
            return;
        }
        r.conflict_ui.saving = false;
        match result {
            Ok(text) => {
                if let Some(r) = self.repo_mut(tab) {
                    r.conflict_ui.base = None;
                    r.conflict_ui.history = Default::default();
                    r.conflict_ui.picks.clear();
                    r.conflict_ui.end_manual();
                    r.conflict_ui.info = None;
                }
                self.toast(true, text);
                self.load_repo(tab);
                self.left_saved(tab, super::guard::Editor::Conflict, true);
            }
            Err(e) if e.contains("ENCODING_UNREPRESENTABLE") || e.contains("ENCODING_DECODE_LOSS") => {
                let held = self.hold_for_conversion(tab, super::guard::Editor::Conflict);
                self.dialog = Some(super::dialogs::Dialog::confirm_with(
                    tr!("repo-save-this-file-as-utf-8"),
                    tr!("repo-the-current-encoding-cannot-preserve-all"),
                    tr!("repo-save-as-utf-8"),
                    false,
                    move |app, _| {
                        if app.repo(tab).is_some_and(|r| r.conflict_ui.editor == editor) {
                            app.resume_after_conversion(&held);
                            app.save_conflict(tab, true);
                        }
                    },
                ));
            }
            Err(e) => {
                self.left_saved(tab, super::guard::Editor::Conflict, false);
                self.toast(false, e);
            }
        }
    }

    fn confirm_output_link(&mut self, link: String) {
        if self.dialog.is_some() {
            return;
        }
        let Some(url) = super::markdown::web_url(&link, "") else { return };
        self.dialog = Some(super::dialogs::Dialog::confirm_with(
            tr!("repo-confirm-output-link"), &url, tr!("hosting-open-in-browser-2"), false,
            move |app, _| app.open_url(&link),
        ).width(580.0));
    }

    pub(crate) fn conflict_view(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, file: &str, later: &mut Vec<Later>) {
        let c = p();
        let installing = self.update.installing();
        if r.conflict_ui.file != file {
            // Keep the resolved-file action attached until its repository callback.
            if r.conflict_ui.saving {
                ui.label(tr!("app-wait-for-the-file-to-finish"));
                return;
            }
            // Picks for another file wait for the unsaved-changes prompt (`guard`).
            if super::guard::conflict_dirty(&r.conflict_ui) {
                return;
            }
            r.conflict_ui = ConflictUi { file: file.to_owned(), editor: super::unique_id(), ..Default::default() };
        }
        if r.conflict_ui.info.is_none() {
            let f = file.to_owned();
            later.push(Box::new(move |app| app.want_conflict(tab, &f)));
            r.conflict_ui.info = Some(Loaded::Loading);
        }
        let cu = &mut r.conflict_ui;
        cu.output_visible = false;
        let info = match (&cu.base, &cu.info) {
            (Some(b), _) => b.clone(),
            (None, Some(Loaded::Ready(i))) => i.clone(),
            (None, Some(Loaded::Failed(e))) => {
                ui.label(egui::RichText::new(e).size(text::BODY).color(REMOVED));
                return;
            }
            _ => {
                ui.add_space(crate::app::theme::space::LG);
                ui.label(egui::RichText::new(tr!("repo-loading-conflict")).size(text::BODY).color(c.fg3));
                return;
            }
        };
        let working = info.working.clone().unwrap_or_default();
        let marker = info.marker_size;
        let segments = parse_conflicts(&working, marker);
        let chunks: Vec<usize> = segments.iter().enumerate().filter(|(_, s)| matches!(s, Segment::Conflict { .. })).map(|(i, _)| i).collect();
        let (ours_label, theirs_label) = (info.ours_label.clone(), info.theirs_label.clone());
        let modify_delete = if info.base.is_some() && info.ours.is_some() != info.theirs.is_some() {
            Some(info.ours.is_none())
        } else {
            None
        };
        let side_button = |ours: bool| match modify_delete {
            Some(deleted_ours) if ours == deleted_ours => tr!("repo-keep-deletion").into(),
            Some(_) => tr!("repo-keep-modified-file").into(),
            None if ours => tr!("repo-take-current", branch = ours_label),
            None => tr!("repo-take-incoming", branch = theirs_label),
        };
        cu.output_visible = modify_delete.is_none() && !info.binary && !chunks.is_empty();
        let unresolved_files: Vec<_> = r.view.as_ref().into_iter()
            .flat_map(|view| &view.data.status.unstaged).filter(|entry| entry.status == 'U')
            .map(|entry| entry.path.as_str()).collect();
        let next_file = next_conflict_file(&unresolved_files, file).map(str::to_owned);
        let saving = cu.saving || installing;
        let mut move_file = false;
        let mut close = false;
        let base_content = info.base.as_deref().filter(|_| !info.binary);
        let w = ui.available_width();
        let (bar, _) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::BAR), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, c.toolbar.gamma_multiply(0.6));
        ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        widgets::status_mark(ui, Rect::from_min_size(pos2(bar.left() + 12.0, bar.center().y - 7.0), Vec2::splat(14.0)), 'U');
        let mut hr = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(8.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        if widgets::icon_button(&mut hr, Icon::X, 16.0, tr!("repo-close-esc")).clicked() {
            close = true;
        }
        let room = (hr.available_width() - 34.0).max(0.0);
        let path = widgets::fit_path(ui, file, FontId::proportional(text::BODY), c.fg, room);
        ui.painter().galley(pos2(bar.left() + 34.0, bar.center().y - path.size().y / 2.0), path, c.fg);
        let path_rect = Rect::from_min_size(pos2(bar.left() + 34.0, bar.top()), vec2(room, bar.height()));
        ui.interact(path_rect, ui.scope_id().with("conflict_path"), Sense::hover()).tip(file);
        egui::Frame::new().fill(c.toolbar).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(crate::app::theme::space::XS, crate::app::theme::space::XS);
            ui.horizontal_wrapped(|ui| {
                for (ours, label, side) in [(true, tr!("repo-keep-current"), "ours"), (false, tr!("repo-keep-incoming"), "theirs")] {
                    let text = side_button(ours);
                    let label = if modify_delete.is_some() { &text } else { label };
                    if widgets::button(ui, Kind::Default, None, label, crate::app::theme::size::CONTROL_SM, !saving).tip(text).clicked() {
                        let action = Action::TakeReviewedSide {
                            file: file.to_owned(), side: side.into(),
                            expected: info.working_token.clone(), stages: info.stages.clone(),
                        };
                        cu.saving = true;
                        later.push(Box::new(move |app| app.act(tab, action)));
                    }
                }
                let n = chunks.len();
                if n > 0 {
                    if widgets::icon_button(ui, Icon::ArrowUp, 14.0, tr!("repo-previous-conflict")).clicked() {
                        cu.current = (cu.current + n - 1) % n;
                        cu.jump = true;
                    }
                    if widgets::icon_button(ui, Icon::ArrowDown, 14.0, tr!("repo-next-conflict")).clicked() {
                        cu.current = (cu.current + 1) % n;
                        cu.jump = true;
                    }
                    ui.label(egui::RichText::new(tr!("repo-conflict-of", current = (cu.current + 1).min(n), total = n)).size(text::SMALL).color(c.fg2));
                }
                if n > 0 && cu.manual.is_none() {
                    if widgets::button(ui,Kind::Default,None,tr!("repo-undo-pick"), crate::app::theme::size::CONTROL_SM,!saving && !cu.history.undo.is_empty()).clicked() {cu.step(false,&chunks);}
                    if widgets::button(ui,Kind::Default,None,tr!("repo-redo-pick"), crate::app::theme::size::CONTROL_SM,!saving && !cu.history.redo.is_empty()).clicked() {cu.step(true,&chunks);}
                    if widgets::small(ui,Kind::Default,tr!("repo-next-unpicked")).clicked() && let Some(next)=cu.unresolved_after(&chunks) {
                        cu.current=next;
                        cu.jump=true;
                    }
                }
                if cu.output_visible {
                    if widgets::small(ui, Kind::Default, tr!("repo-search-output")).clicked() {
                        if let Some(manual) = &mut cu.manual {
                            manual.find.show();
                        } else {
                            cu.find.show();
                        }
                    }
                    if let Some(manual) = &mut cu.manual {
                        if widgets::small(ui, Kind::Default, tr!("commands-go-to-line")).clicked() {
                            manual.go_to.show();
                        }
                        if widgets::toggle_chip(ui, manual.outline.open, Some(Icon::List), tr!("diff-outline"), crate::app::theme::size::CONTROL_SM).clicked() {
                            manual.outline.open = !manual.outline.open;
                        }
                    }
                }
                if let Some(next) = &next_file {
                    move_file = widgets::button(ui, Kind::Default, None, tr!("repo-next-unresolved-file"), crate::app::theme::size::CONTROL_SM, !saving).tip(next).clicked();
                }
                if base_content.is_some() {
                    if widgets::small(ui, Kind::Default, if cu.show_base { tr!("repo-hide-base") } else { tr!("repo-show-base") })
                        .tip(tr!("repo-inspect-the-common-ancestor-from-gits"))
                        .clicked()
                    {
                        cu.show_base = !cu.show_base;
                    }
                } else {
                    let text = match (&info.base, &info.ours, &info.theirs) {
                        (None, Some(_), Some(_)) => tr!("repo-no-base-added-on-both-sides"),
                        (None, _, _) => tr!("repo-no-base-version"),
                        (Some(_), _, _) => tr!("repo-base-preview-unavailable-for-binary-conflicts"),
                    };
                    ui.label(egui::RichText::new(text).size(text::SMALL).color(c.fg3));
                }
                if !unresolved_files.is_empty() {
                    let remaining = unresolved_files.len();
                    ui.label(egui::RichText::new(tr!("repo-files-left", count = remaining)).size(text::SMALL).color(c.fg2));
                }
            });
        });
        if move_file {
            r.ui.conflict = next_file;
            return;
        }
        if !super::dialog_open(ui.ctx()) && !egui::Popup::is_any_open(ui.ctx()) && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(manual) = &mut cu.manual && manual.close_output_tool(ui) {
                // The editor has reclaimed keyboard focus.
            } else if cu.find.open {
                cu.find.open = false;
            } else if !ui.ctx().egui_wants_keyboard_input() {
                close = true;
            }
        }
        if close {
            r.ui.conflict = None;
            return;
        }
        let base_content = base_content.filter(|_| cu.show_base);
        if modify_delete.is_some() || info.binary || chunks.is_empty() {
            let text = match modify_delete {
                Some(true) => tr!("repo-deleted-in-modified-in", deleted = ours_label, modified = theirs_label),
                Some(false) => tr!("repo-deleted-in-modified-in", deleted = theirs_label, modified = ours_label),
                None if info.binary => tr!("repo-this-is-a-binary-file-so").into(),
                None if has_conflict_markers(&working, marker) => tr!("repo-conflict-boundaries-unclear").into(),
                None => tr!("repo-this-file-has-no-conflict-markers").into(),
            };
            egui::Frame::new().inner_margin(egui::Margin::same(20)).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(text).size(text::BODY).color(c.fg2)).wrap());
            });
            if let Some(base) = base_content {
                show_base_preview(ui, ui.available_rect_before_wrap(), cu.editor, base);
            }
            return;
        }
        let pick_of = |picks: &HashMap<usize, Pick>, i: usize| -> Pick {
            picks.get(&i).cloned().unwrap_or_else(|| match &segments[i] {
                Segment::Conflict { ours, theirs, .. } => Pick { a: vec![false; ours.len()], b: vec![false; theirs.len()], touched: false },
                _ => Pick::default(),
            })
        };
        let body = ui.available_rect_before_wrap();
        let output_top = body.bottom() - (body.height() * 0.45).round();
        let side_by_side = base_content.is_some() && body.width() >= 920.0;
        let base_height = if base_content.is_some() && !side_by_side { (body.height() * 0.20).round() } else { 0.0 };
        let base_width = if side_by_side { (body.width() / 3.0).round() } else { 0.0 };
        let panes = Rect::from_min_max(body.min, pos2(body.right() - base_width, output_top - base_height));
        if let Some(base) = base_content {
            let base_rect = if side_by_side {
                Rect::from_min_max(pos2(panes.right(), panes.top()), pos2(body.right(), output_top))
            } else {
                Rect::from_min_max(pos2(body.left(), panes.bottom()), pos2(body.right(), output_top))
            };
            show_base_preview(ui, base_rect, cu.editor, base);
        }
        let half = panes.width() / 2.0;
        let mut changed: Option<(usize, Pick)> = None;
        let mut take_all: Option<(bool, bool)> = None;
        let font = FontId::monospace(text::CODE);
        let jump_to = cu.jump.then(|| chunks.get(cu.current).copied()).flatten();
        for (side, label, color) in [(false, ours_label.clone(), hex(&gitcraft_core::metrics::metrics().conflict_a)), (true, theirs_label.clone(), hex(&gitcraft_core::metrics::metrics().conflict_b))] {
            let rect = Rect::from_min_size(pos2(panes.left() + if side { half } else { 0.0 }, panes.top()), vec2(half, panes.height()));
            let mut pui = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
            pui.set_clip_rect(rect);
            pui.spacing_mut().item_spacing = Vec2::ZERO;
            if !side {
                ui.painter().line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0, c.black(0.3)));
            }
            let (head, _) = pui.allocate_exact_size(vec2(half, 26.0), Sense::hover());
            pui.painter().rect_filled(Rect::from_min_max(pos2(head.left(), head.bottom() - 2.0), head.max), CornerRadius::ZERO, color);
            let t = pui.painter().text(pos2(head.left() + 8.0, head.center().y), Align2::LEFT_CENTER, if side { "B" } else { "A" }, super::fonts::bold(text::SMALL), color);
            let g = widgets::fit(&pui, &label, FontId::proportional(text::SMALL), c.fg, half - 120.0);
            pui.painter().galley(pos2(t.right() + 8.0, head.center().y - g.size().y / 2.0), g, c.fg);
            let mut all = !chunks.is_empty() && chunks.iter().all(|i| cu.picks.get(i).is_some_and(|p| {
                p.touched && (if side { &p.b } else { &p.a }).iter().all(|x| *x)
            }));
            let mut child = pui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(head.right() - 90.0, head.top()), head.max)).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let clicked = child.add_enabled_ui(!saving && cu.manual.is_none(), |ui| widgets::checkbox(ui, &mut all, tr!("repo-take-all"), crate::app::theme::text::SMALL)).inner.clicked();
            if clicked {
                take_all = Some((side, all));
            }
            egui::ScrollArea::both().id_salt(("conflict_pane", side)).auto_shrink([false, false]).show(&mut pui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (i, seg) in segments.iter().enumerate() {
                    match seg {
                        Segment::Common(lines) => {
                            for l in lines {
                                let (row, _) = ui.allocate_exact_size(vec2(half.max(l.len() as f32 * 7.3 + 40.0), 19.0), Sense::hover());
                                ui.painter().text(pos2(row.left() + 28.0, row.center().y), Align2::LEFT_CENTER, l, font.clone(), c.white(0.55));
                            }
                        }
                        Segment::Conflict { ours, theirs, .. } => {
                            let lines = if side { theirs } else { ours };
                            let p = pick_of(&cu.picks, i);
                            ui.add_space(2.0);
                            let start = ui.cursor().top();
                            if lines.is_empty() {
                                let (row, _) = ui.allocate_exact_size(vec2(half, 19.0), Sense::hover());
                                ui.painter().rect_filled(row, CornerRadius::ZERO, color.gamma_multiply(0.25));
                                ui.painter().text(pos2(row.left() + 28.0, row.center().y), Align2::LEFT_CENTER, tr!("repo-no-lines-on-this-side"), FontId::proportional(text::CAPTION), c.fg3);
                            }
                            for (k, l) in lines.iter().enumerate() {
                                let (row, resp) = ui.allocate_exact_size(vec2(half.max(l.len() as f32 * 7.3 + 40.0), 19.0), Sense::click());
                                ui.painter().rect_filled(row, CornerRadius::ZERO, color.gamma_multiply(0.25));
                                if resp.hovered() {
                                    ui.painter().rect_filled(row, CornerRadius::ZERO, c.white(0.05));
                                }
                                let on = if side { p.b.get(k).copied().unwrap_or(false) } else { p.a.get(k).copied().unwrap_or(false) };
                                let bx = Rect::from_min_size(pos2(row.left() + 8.0, row.center().y - 7.0), Vec2::splat(14.0));
                                widgets::paint_check(ui, bx, on, resp.hovered(), !saving && cu.manual.is_none());
                                ui.painter().text(pos2(row.left() + 28.0, row.center().y), Align2::LEFT_CENTER, l, font.clone(), c.white(0.9));
                                if !saving && cu.manual.is_none() && resp.tip(tr!("repo-take-this-line")).clicked() {
                                    let mut np = p.clone();
                                    let list = if side { &mut np.b } else { &mut np.a };
                                    if let Some(x) = list.get_mut(k) {
                                        *x = !*x;
                                    }
                                    changed = Some((i, np));
                                }
                            }
                            let end = ui.cursor().top();
                            ui.painter().rect_filled(Rect::from_min_max(pos2(ui.min_rect().left(), start), pos2(ui.min_rect().left() + 3.0, end)), CornerRadius::ZERO, color);
                            if jump_to == Some(i) {
                                ui.scroll_to_rect(Rect::from_min_max(pos2(ui.min_rect().left(), start), pos2(ui.min_rect().left() + 10.0, end)), Some(egui::Align::Center));
                            }
                            ui.add_space(2.0);
                        }
                    }
                }
            });
        }
        if jump_to.is_some() {
            cu.jump = false;
        }
        if !saving && cu.manual.is_none() {
            if let Some((i, mut p)) = changed {
                cu.remember(&[i]);
                cu.current=chunks.binary_search(&i).unwrap_or(cu.current);
                if cu.base.is_none() {
                    cu.base = Some(info.clone());
                }
                p.touched = true;
                cu.picks.insert(i, p);
                cu.revision += 1;
            }
            if let Some((side, on)) = take_all {
                cu.remember(&chunks);
                if cu.base.is_none() {
                    cu.base = Some(info.clone());
                }
                for &i in &chunks {
                    let mut p = pick_of(&cu.picks, i);
                    let list = if side { &mut p.b } else { &mut p.a };
                    list.iter_mut().for_each(|x| *x = on);
                    // Taking all back off a chunk with nothing else picked leaves it undecided
                    // again, not resolved to nothing.
                    p.touched = on || p.a.iter().chain(p.b.iter()).any(|x| *x);
                    cu.picks.insert(i, p);
                }
                cu.revision += 1;
            }
        }
        // Output.
        // Assembling unused picks and cloning the whole draft on every keystroke is unnecessary.
        let mut built = if cu.manual.is_none() { conflict_output(&segments, &cu.picks, &working, [info.ours.as_deref(), info.theirs.as_deref()]) } else { String::new() };
        let output = cu.output_text().unwrap_or(&built);
        let unresolved = if cu.manual.is_none() { chunks.iter().filter(|i| !cu.picks.get(i).is_some_and(|p| p.touched)).count() } else { parse_conflicts(output, marker).iter().filter(|s| matches!(s, Segment::Conflict { .. })).count() };
        let all_done = !has_conflict_markers(output, marker);
        let out_color = hex(&gitcraft_core::metrics::metrics().conflict_output);
        let orect = Rect::from_min_max(pos2(body.left(), output_top), body.max);
        let mut oui = ui.new_child(egui::UiBuilder::new().max_rect(orect).layout(egui::Layout::top_down(egui::Align::Min)));
        oui.set_clip_rect(orect);
        oui.spacing_mut().item_spacing = Vec2::ZERO;
        oui.painter().rect_filled(Rect::from_min_size(orect.min, vec2(orect.width(), 2.0)), CornerRadius::ZERO, out_color);
        oui.add_space(2.0);
        let state = if !all_done {
            if unresolved > 0 { tr!("repo-conflicts-left", count = unresolved) } else { tr!("repo-conflict-markers-remain").into() }
        } else if cu.manual.is_some() {
            tr!("repo-edited-by-hand").into()
        } else {
            tr!("repo-all-conflicts-decided").into()
        };
        egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 4)).show(&mut oui, |ui| {
            ui.spacing_mut().item_spacing = vec2(crate::app::theme::space::XS, crate::app::theme::space::XS);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(tr!("repo-output")).font(crate::app::fonts::semibold(text::BODY)).color(out_color));
                ui.label(egui::RichText::new(state).size(text::SMALL).color(c.fg2));
                    if widgets::button(ui, Kind::Success, None, if all_done { tr!("repo-save-output") } else { tr!("repo-create-conflict-chunks") }, crate::app::theme::size::CONTROL_SM, !saving).clicked() {
                        later.push(Box::new(move |app| {
                            app.save_conflict(tab, false);
                        }));
                    }
                    if widgets::button(ui, Kind::Default, None, tr!("repo-reset"), crate::app::theme::size::CONTROL_SM, !saving).clicked() {
                        cu.history = Default::default();
                        cu.picks.clear();
                        cu.end_manual();
                        built = conflict_output(&segments, &cu.picks, &working, [info.ours.as_deref(), info.theirs.as_deref()]);
                        cu.base = None;
                        cu.current = 0;
                        cu.revision += 1;
                        cu.ai_notes.clear();
                    }
                    if cu.manual.is_none() && widgets::button(ui, Kind::Default, Some(Icon::Pencil), tr!("repo-edit"), crate::app::theme::size::CONTROL_SM, !saving).tip(tr!("repo-type-in-the-output-directly")).clicked() {
                        if cu.base.is_none() {
                            cu.base = Some(info.clone());
                        }
                        cu.begin_manual(built.clone());
                    }
                    let ai_label = if cu.ai_busy { tr!("repo-resolving") } else { tr!("repo-auto-resolve-with-ai") };
                    if self.ai_on() && widgets::button(ui, Kind::Ai, Some(Icon::Sparkles), ai_label, crate::app::theme::size::CONTROL_SM, !cu.ai_busy && !installing).tip(tr!("repo-ask-the-ai-preferences-ai-to")).clicked() {
                        cu.ai_busy = true;
                        let (base, ours, theirs, f, editor, revision) = (info.base.clone().unwrap_or_default(), info.ours.clone().unwrap_or_default(), info.theirs.clone().unwrap_or_default(), file.to_owned(), cu.editor, cu.revision);
                        later.push(Box::new(move |app| app.ai_resolve_conflict(tab, base, ours, theirs, f, editor, revision)));
                    }
            });
        });
        // The AI's notes on its suggestion: each conflict, how it was resolved, and how sure it is.
        if !cu.ai_notes.is_empty() && cu.manual.is_some() {
            let notes_id = oui.scope_id().with(("ai_notes", cu.editor));
            let open = oui.data(|d| d.get_temp::<bool>(notes_id).unwrap_or(true));
            if widgets::section_head(&mut oui, open, crate::app::theme::size::CONTROL_SM, &tr!("panels-ai-notes", count = cu.ai_notes.len()), |_| {}).clicked() {
                oui.data_mut(|d| d.insert_temp(notes_id, !open));
            }
            if open { oui.indent(notes_id, |ui| {
                for note in &cu.ai_notes {
                    let color = match note.confidence.as_str() {
                        "high" => super::theme::GOOD,
                        "medium" => super::theme::WARN,
                        _ => BAD,
                    };
                    ui.horizontal_wrapped(|ui| {
                        widgets::status_badge(ui, &tr!("repo-ai-confidence", confidence = note.confidence.as_str()), color);
                        ui.label(egui::RichText::new(&note.summary).font(crate::app::fonts::semibold(text::SMALL)));
                    });
                    ui.add(egui::Label::new(egui::RichText::new(&note.explanation).size(text::SMALL).color(c.fg2)).wrap());
                    ui.add_space(crate::app::theme::space::XS);
                }
            }); }
        }
        match cu.manual.as_mut() {
            Some(manual) => {
                let edits = manual.edits;
                self.conflict_output_editor(&mut oui, manual, file, !saving);
                if manual.edits != edits {
                    cu.revision += 1;
                }
                if let Some(link) = manual.follow_link.take() {
                    later.push(Box::new(move |app| app.confirm_output_link(link)));
                }
            }
            None => {
                let output = &built;
                let reveal = cu.find.bar(&mut oui, output, (cu.editor, Some(cu.revision)));
                let hit=cu.find.hit();
                egui::ScrollArea::both().id_salt("conflict_output").auto_shrink([false, false]).show(&mut oui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    ui.add_space(crate::app::theme::space::XS);
                    for (line,l) in output.split('\n').enumerate() {
                        let marker = ["<<<<<<<", "=======", ">>>>>>>"].iter().any(|m| l.starts_with(m));
                        let (row, _) = ui.allocate_exact_size(vec2((l.len() as f32 * 7.3 + 30.0).max(orect.width()), 19.0), Sense::hover());
                        if hit.is_some_and(|hit|hit.line==line) {
                            ui.painter().rect_filled(row,CornerRadius::ZERO,super::theme::ACCENT.gamma_multiply(0.3));
                            if reveal {ui.scroll_to_rect(row,Some(egui::Align::Center));}
                        } else if marker {
                            ui.painter().rect_filled(row, CornerRadius::ZERO, BAD.gamma_multiply(0.1));
                        }
                        ui.painter().text(pos2(row.left() + 12.0, row.center().y), Align2::LEFT_CENTER, l, font.clone(), if marker { REMOVED } else { c.white(0.85) });
                    }
                });
            }
        }
    }

    /// Git took a side for these files: taking a side replaces the picks, so the matching editor closes and asks
    /// nothing. A refused take keeps the picks and the manual output.
    pub(crate) fn take_side_done(&mut self, tab: u64, paths: &[String]) {
        let Some(r) = self.repo_mut(tab) else { return };
        if r.ui.conflict.as_ref().is_some_and(|f| paths.contains(f)) {
            super::guard::discard_conflict(&mut r.conflict_ui);
            r.ui.conflict = None;
        }
    }

    /// The AI's merge of both sides, put in the Output for review.
    pub(crate) fn ai_merged(&mut self, tab: u64, file: &str, editor: u64, revision: u64, result: Result<(String, Vec<gitcraft_core::ai::ConflictNote>), String>) {
        let installing = self.update.installing();
        let ctx = self.ctx.clone();
        let Some(r) = self.repo_mut(tab) else { return };
        // A suggestion for another file, or for an editor of this file closed since, changes
        // nothing here.
        if r.conflict_ui.file != file || r.conflict_ui.editor != editor {
            return;
        }
        r.conflict_ui.ai_busy = false;
        if installing {
            // Keep the output the user already reviewed: the window may close when the package
            // installs, so an answer arriving now must not replace it.
            self.toast(false, tr!("repo-the-update-is-installing-so-the-ai"));
            return;
        }
        match result {
            Ok(_) if r.conflict_ui.revision != revision => self.toast(false, tr!("repo-the-conflict-or-your-output-changed")),
            // A save in progress clears the output when it finishes, which would erase the suggestion unseen.
            Ok(_) if r.conflict_ui.saving => self.toast(false, tr!("repo-the-output-was-being-saved-so")),
            Ok((text, notes)) => {
                let cu = &mut r.conflict_ui;
                cu.ai_notes = notes;
                if cu.base.is_none()
                    && let Some(Loaded::Ready(i)) = &cu.info
                {
                    cu.base = Some(i.clone());
                }
                let text = text.replace("\r\n", "\n");
                if let Some(manual) = &mut cu.manual {
                    manual.replace_output(&ctx, text);
                    cu.revision += 1;
                } else {
                    cu.begin_manual(text);
                }
                self.toast(true, tr!("repo-ai-suggestion-is-in-the-output"));
            }
            Err(e) => self.toast(false, e),
        }
    }
}

use super::Msg;

#[cfg(test)]
mod tests {
    #[test]
    fn conflict_links_show_the_destination_and_allow_cancel() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        app.confirm_output_link("file:///test".into());
        assert!(app.dialog.is_none());
        let link = "https://example.org/path?item=42";
        app.confirm_output_link(link.into());
        let prompt = app.dialog.unwrap();
        assert!(matches!(prompt.body, crate::app::dialogs::Body::Text(text) if text == link));
        assert!(prompt.cancel.is_some());
    }

    #[test]
    fn resolution_history_groups_picks_and_skips_resolved_chunks() {
        let mut c=super::ConflictUi::default();
        let chunks=[1,3,5];
        c.remember(&[1,3]);
        for i in [1,3] { c.picks.insert(i,Pick { touched:true,..Default::default() }); }
        assert_eq!(c.unresolved_after(&chunks),Some(2));
        c.step(false,&chunks);
        assert!(c.picks.is_empty());
        c.step(true,&chunks);
        assert_eq!(c.picks.len(),2);
        c.step(false,&chunks);
        c.remember(&[5]);
        assert!(c.history.redo.is_empty());
    }

    #[test]
    fn next_unresolved_wraps_and_skips_the_only_current_file() {
        assert_eq!(super::next_conflict_file(&["a", "b", "c"], "b"), Some("c"));
        assert_eq!(super::next_conflict_file(&["a", "b"], "b"), Some("a"));
        assert_eq!(super::next_conflict_file(&["b"], "a"), Some("b"));
        assert_eq!(super::next_conflict_file(&["a"], "a"), None);
        assert_eq!(super::next_conflict_file(&[], "a"), None);
    }

    use super::*;

    const TEXT: &str = "a\n<<<<<<< HEAD\nmine\n=======\ntheirs\n>>>>>>> branch\nz\n";

    #[test]
    fn conflict_preserves_mixed_and_missing_line_endings() {
        let text = "a\r\nb\n<<<<<<< HEAD\nmine\n=======\ntheirs\n>>>>>>> branch\n";
        let segments = parse_conflicts(text,7);
        let sides = [Some("a\r\nb\nmine"),Some("a\r\nb\ntheirs\n")];
        let truncated = HashMap::from([(1, Pick { a: vec![true], b: vec![false], touched: true })]);
        let original = [Some("a\r\nb\nmine\nremoved tail"), None];
        assert_eq!(conflict_output(&segments,&truncated,text,original),"a\r\nb\nmine\n");
        for (ours, expected) in [(true,"a\r\nb\nmine"),(false,"a\r\nb\ntheirs\n")] {
            let picks = HashMap::from([(1, Pick { a: vec![ours], b: vec![!ours], touched: true })]);
            assert_eq!(conflict_output(&segments,&picks,text,sides),expected);
        }
    }

    #[test]
    fn ambiguous_markdown_separator_disables_partial_resolution() {
        for body in [
            "Heading\n=======\nparagraph\n=======\nincoming",
            "current\n=======\nHeading\n=======\nparagraph",
        ] {
            let text = format!("<<<<<<< HEAD\n{body}\n>>>>>>> side\n");
            let segments = parse_conflicts(&text, 7);
            assert!(matches!(segments.as_slice(), [Segment::Common(_)]));
            assert_eq!(conflict_output(&segments, &HashMap::new(), &text, [None; 2]), text);
            assert!(has_conflict_markers(&text, 7));
        }
    }

    #[test]
    fn conflicts_parse_and_rebuild() {
        let segs = parse_conflicts(TEXT, 7);
        assert_eq!(segs.len(), 3);
        assert!(matches!(&segs[1], Segment::Conflict { ours, theirs, .. } if ours == &["mine"] && theirs == &["theirs"]));
        assert_eq!(conflict_output(&segs, &HashMap::new(), TEXT, [None; 2]), TEXT);
        let mut picks = HashMap::new();
        picks.insert(1, Pick { a: vec![true], b: vec![true], touched: true });
        let out = conflict_output(&segs, &picks, TEXT, [None; 2]);
        assert_eq!(out, "a\nmine\ntheirs\nz\n");
        assert!(!has_conflict_markers(&out, 7));
        assert!(has_conflict_markers(TEXT, 7));
    }

    #[test]
    fn incomplete_blocks_stay_as_text() {
        let segs = parse_conflicts("<<<<<<< HEAD\nno end\n", 7);
        assert_eq!(segs, vec![Segment::Common(vec!["<<<<<<< HEAD".into(), "no end".into()])]);
    }

    #[test]
    fn a_shorter_marker_size_is_recognised_when_saving_too() {
        let text = "a\n<<< HEAD\nmine\n===\ntheirs\n>>> branch\nz\n";
        assert!(matches!(&parse_conflicts(text, 3)[1], Segment::Conflict { ours, .. } if ours == &["mine"]));
        assert!(has_conflict_markers(text, 3));
        // With Git's default, those lines are plain text.
        assert_eq!(parse_conflicts(text, 7).len(), 1);
        assert!(!has_conflict_markers(text, 7));
    }
}
