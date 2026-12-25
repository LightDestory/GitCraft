use super::{EditorPrefs, clipboard, highlight};
use egui::epaint::text::{CharIndex, grapheme};
use egui::text::{CCursor, CCursorRange};
use egui::{Color32, Event, Id, Key, Modifiers, Stroke, Ui};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::{Arc, OnceLock};

const MAX_CURSORS: usize = 1000;

#[derive(Default)]
pub struct Cursors {
    others: Vec<CCursorRange>,
    /// The selections Expand Selection grew from, for Shrink Selection to go back through.
    expansions: Vec<(CCursorRange, CCursorRange)>,
    pointer_origin: Option<CCursorRange>,
    rectangle: Option<egui::Vec2>,
    last_galley: Option<Arc<egui::Galley>>,
}

impl Cursors {
    pub fn secondary(&self) -> &[CCursorRange] {
        &self.others
    }

    pub fn restore_secondary(&mut self, others: Vec<CCursorRange>) {
        self.others = others;
        self.pointer_origin = None;
    }

    pub fn multiple(&self) -> bool {
        !self.others.is_empty()
    }

    pub fn clear(&mut self) {
        self.expansions.clear();
        self.others.clear();
        self.pointer_origin = None;
        self.rectangle = None;
    }

    fn selections(&self, primary: CCursorRange) -> impl Iterator<Item = CCursorRange> + '_ {
        std::iter::once(primary).chain(self.others.iter().copied())
    }

    fn overlaps(&self, primary: CCursorRange, next: CCursorRange) -> bool {
        self.selections(primary)
            .any(|old| overlaps(&range(old), &range(next)))
    }

    pub fn dragging_rectangle(&self, ui: &Ui) -> bool {
        self.rectangle.is_some() && ui.input(|input| {
            !input.pointer.primary_pressed() && (input.pointer.primary_down() || input.pointer.primary_released())
        })
    }

    pub fn pointer(
        &mut self,
        ui: &Ui,
        out: &mut egui::text_edit::TextEditOutput,
        before: Option<CCursorRange>,
    ) {
        let alt = ui.input(|input| input.modifiers.alt);
        if ui.input(|input| input.pointer.primary_pressed()) {
            self.rectangle = None;
            if alt && out.response.contains_pointer() {
                self.pointer_origin = before;
                self.rectangle = out.response.interact_pointer_pos().map(|pos| pos - out.galley_pos);
            }
        }
        if let Some(origin) = self.rectangle
            && (out.response.dragged_by(egui::PointerButton::Primary)
                || out.response.drag_stopped_by(egui::PointerButton::Primary))
            && let Some(pos) = out.response.interact_pointer_pos()
        {
            self.expansions.clear();
            self.others = rectangle(&out.galley, origin, pos - out.galley_pos);
            if let Some(primary) = self.others.pop() {
                out.cursor_range = Some(primary);
                out.state.cursor.set_char_range(Some(primary));
                out.state.clone().store(ui.ctx(), out.response.id);
            }
            if out.response.drag_stopped() {
                self.rectangle = None;
            }
            return;
        }
        if !out.response.clicked() && !out.response.drag_started() {
            return;
        }
        if alt && !out.response.clicked() {
            return;
        }
        self.expansions.clear();
        let click = out.response.interact_pointer_pos();
        if let (true, Some(primary), Some(pos)) =
            (alt, self.pointer_origin.take().or(before), click)
        {
            let cursor = CCursorRange::one(out.galley.cursor_from_pos(pos - out.galley_pos));
            if let Some(at) = self
                .others
                .iter()
                .position(|old| overlaps(&range(*old), &range(cursor)))
            {
                self.others.remove(at);
            } else if self.others.len() + 1 < MAX_CURSORS && !self.overlaps(primary, cursor) {
                self.others.push(cursor);
            }
            out.cursor_range = Some(primary);
            out.state.cursor.set_char_range(Some(primary));
            out.state.clone().store(ui.ctx(), out.response.id);
        } else {
            self.clear();
        }
    }

    pub fn paint(
        &mut self,
        ui: &Ui,
        out: &egui::text_edit::TextEditOutput,
        paint_primary: bool,
        positions: Option<&super::folding::Positions>,
        visible_rows: Range<usize>,
        visible_chars: Range<usize>,
    ) {
        if positions.is_none() {
            self.last_galley = Some(out.galley.clone());
        }
        if !out.response.has_focus() {
            return;
        }
        if visible_rows.is_empty() {
            return;
        }
        let painter = ui.painter().with_clip_rect(out.text_clip_rect);
        let color = super::ACCENT;
        let primary = out.cursor_range.as_ref().filter(|_| paint_primary);
        for selection in self.others.iter().chain(primary) {
            let selection = positions.map_or(*selection, |positions| positions.in_view(*selection));
            let [from, to] = selection.sorted_cursors();
            if to.index.0 < visible_chars.start || from.index.0 >= visible_chars.end {
                continue;
            }
            if from != to {
                let first = out.galley.layout_from_cursor(from);
                let last = out.galley.layout_from_cursor(to);
                for i in first.row.max(visible_rows.start)..(last.row + 1).min(visible_rows.end) {
                    let row = &out.galley.rows[i];
                    let left = if i == first.row {
                        first.column
                    } else {
                        CharIndex::ZERO
                    };
                    let right = if i == last.row {
                        last.column
                    } else {
                        row.char_count_excluding_newline()
                    };
                    let pos = out.galley_pos + row.pos.to_vec2();
                    for x in row.x_ranges(left..right) {
                        let rect = egui::Rect::from_min_max(
                            pos + egui::vec2(x.min, 0.0),
                            pos + egui::vec2(x.max, row.height()),
                        );
                        painter.rect_filled(rect, 0, color.gamma_multiply(0.26));
                    }
                }
            }
            if visible_chars.contains(&selection.primary.index.0) {
                let rect = out
                    .galley
                    .pos_from_cursor(selection.primary)
                    .translate(out.galley_pos.to_vec2());
                painter.line_segment(
                    [rect.left_top(), rect.left_bottom()],
                    Stroke::new(1.0, color),
                );
            }
        }
    }
}

/// Map each edge independently on every displayed row, including short and wrapped rows.
/// The moving end comes last, so it becomes the primary selection.
fn rectangle(galley: &egui::Galley, from: egui::Vec2, to: egui::Vec2) -> Vec<CCursorRange> {
    let rows = &galley.rows;
    if rows.is_empty() { return Vec::new(); }
    let row_at = |y| rows.partition_point(|row| row.max_y() < y).min(rows.len() - 1);
    let first = row_at(from.y);
    let last = row_at(to.y).clamp(first.saturating_sub(MAX_CURSORS - 1), first + MAX_CURSORS - 1);
    let start = first.min(last);
    let mut offset: usize = rows[..start].iter().map(|row| row.char_count_including_newline().0).sum();
    let mut ranges = Vec::with_capacity(first.abs_diff(last) + 1);
    for row in &rows[start..=first.max(last)] {
        let cursor = |x: f32| {
            let column = row.char_at(x - row.pos.x);
            CCursor { index: CharIndex(offset + column.0), prefer_next_row: column == CharIndex::ZERO }
        };
        ranges.push(CCursorRange::two(cursor(from.x), cursor(to.x)));
        offset += row.char_count_including_newline().0;
    }
    if first > last { ranges.reverse(); }
    ranges
}

fn range(selection: CCursorRange) -> Range<usize> {
    let chars = selection.as_sorted_char_range();
    chars.start.0..chars.end.0
}

fn selection(chars: Range<usize>) -> CCursorRange {
    CCursorRange::two(CCursor::new(chars.start), CCursor::new(chars.end))
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    if a.is_empty() {
        b.start <= a.start && a.start <= b.end
    } else if b.is_empty() {
        a.start <= b.start && b.start <= a.end
    } else {
        a.start < b.end && b.start < a.end
    }
}

struct Index<'a> {
    text: &'a str,
    // ASCII needs no translation. For Unicode, store one byte offset per block of characters.
    checkpoints: Vec<usize>,
}

impl<'a> Index<'a> {
    const BLOCK: usize = 1024;

    fn new(text: &'a str) -> Self {
        Self {
            text,
            checkpoints: if text.is_ascii() {
                Vec::new()
            } else {
                text.char_indices()
                    .step_by(Self::BLOCK)
                    .map(|(byte, _)| byte)
                    .collect()
            },
        }
    }

    fn byte(&self, character: usize) -> usize {
        if self.checkpoints.is_empty() {
            return character.min(self.text.len());
        }
        let Some(&start) = self.checkpoints.get(character / Self::BLOCK) else {
            return self.text.len();
        };
        self.text[start..]
            .char_indices()
            .nth(character % Self::BLOCK)
            .map_or(self.text.len(), |(offset, _)| start + offset)
    }

    fn character(&self, byte: usize) -> usize {
        let byte = byte.min(self.text.len());
        if self.checkpoints.is_empty() {
            return byte;
        }
        let block = self.checkpoints.partition_point(|&offset| offset <= byte) - 1;
        block * Self::BLOCK + self.text[self.checkpoints[block]..byte].chars().count()
    }

    fn bytes(&self, chars: Range<usize>) -> Range<usize> {
        self.byte(chars.start)..self.byte(chars.end)
    }

    fn selection(&self, bytes: Range<usize>) -> CCursorRange {
        selection(self.character(bytes.start)..self.character(bytes.end))
    }
}

/// The layout counts both characters in CRLF. Keep edit positions outside that boundary.
fn snap_crlf(text: &str, index: CharIndex, byte: usize) -> CharIndex {
    if byte > 0 && text.as_bytes().get(byte - 1..=byte) == Some(b"\r\n") {
        CharIndex(index.0 - 1)
    } else {
        index
    }
}

impl Index<'_> {
    fn snap_cursor(&self, text: &str, mut cursor: CCursorRange) -> CCursorRange {
        for point in [&mut cursor.primary, &mut cursor.secondary] {
            point.index = snap_crlf(text, point.index, self.byte(point.index.0));
        }
        cursor
    }
}

pub fn document_cursor(text: &str, mut cursor: CCursorRange) -> CCursorRange {
    for point in [&mut cursor.primary, &mut cursor.secondary] {
        let byte = egui::TextBuffer::byte_index_from_char_index(&text, point.index);
        point.index = snap_crlf(text, point.index, byte.0);
    }
    cursor
}

pub struct DocumentBuffer<'a, 'doc> {
    pub text: &'a mut Cow<'doc, str>,
    pub crlf: bool,
    pub mutations: &'a Cell<u64>,
}

impl egui::TextBuffer for DocumentBuffer<'_, '_> {
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<DocumentBuffer<'static, 'static>>()
    }

    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.text.as_ref()
    }

    fn insert_text(&mut self, added: &str, at: CharIndex) -> usize {
        if added.is_empty() {
            return 0;
        }
        let byte = self.boundary(at);
        let inserted = inserted_text(added, self.crlf);
        self.text.to_mut().insert_str(byte, &inserted);
        self.mutations.set(self.mutations.get() + 1);
        inserted.chars().count()
    }

    fn delete_char_range(&mut self, range: Range<CharIndex>) {
        let range = self.boundary(range.start)..self.boundary(range.end);
        if !range.is_empty() {
            self.text.to_mut().replace_range(range, "");
            self.mutations.set(self.mutations.get() + 1);
        }
    }

    // Undo and redo supply the original document, including any mixed line endings.
    fn replace_with(&mut self, text: &str) {
        self.text.to_mut().clear();
        self.text.to_mut().push_str(text);
        self.mutations.set(self.mutations.get() + 1);
    }
}

impl DocumentBuffer<'_, '_> {
    fn boundary(&self, at: CharIndex) -> usize {
        let byte = egui::TextBuffer::byte_index_from_char_index(self.text, at).0;
        byte - (at.0 - snap_crlf(self.text, at, byte).0)
    }
}

#[cfg(test)]
#[test]
fn headless_editor_buffer_never_splits_crlf() {
    use egui::TextBuffer;
    let mut text = Cow::Borrowed("é\r\nnext");
    let mutations = Cell::new(0);
    let mut buffer = DocumentBuffer {
        text: &mut text,
        crlf: true,
        mutations: &mutations,
    };
    assert_eq!(buffer.insert_text("字", CharIndex(2)), 1);
    assert_eq!(buffer.as_str(), "é字\r\nnext");
    buffer.delete_char_range(CharIndex(2)..CharIndex(3));
    assert_eq!(buffer.as_str(), "é字\r\nnext");
    buffer.delete_char_range(CharIndex(2)..CharIndex(4));
    assert_eq!(buffer.as_str(), "é字next");
    assert_eq!(buffer.insert_text("\nπ\r\n", CharIndex(2)), 5);
    assert_eq!(buffer.as_str(), "é字\r\nπ\r\nnext");
    buffer.replace_with("one\ntwo\r\n");
    assert_eq!(buffer.as_str(), "one\ntwo\r\n");
}

fn inserted_text(text: &str, crlf: bool) -> Cow<'_, str> {
    if crlf {
        let mut prior = b'\r';
        let bare_lf = text.bytes().any(|byte| {
            let bare = byte == b'\n' && prior != b'\r';
            prior = byte;
            bare
        }) || text.starts_with('\n');
        if bare_lf {
            return Cow::Owned(text.replace("\r\n", "\n").replace('\n', "\r\n"));
        }
    } else if text.contains("\r\n") {
        return Cow::Owned(text.replace("\r\n", "\n"));
    }
    Cow::Borrowed(text)
}

pub fn shortcut(key: Key, mods: Modifiers) -> bool {
    (key == Key::D && mods.matches_exact(Modifiers::COMMAND))
        || (key == Key::L && mods.matches_exact(Modifiers::COMMAND | Modifiers::SHIFT))
        || (matches!(key, Key::ArrowUp | Key::ArrowDown)
            && mods.matches_exact(Modifiers::COMMAND | Modifiers::ALT))
        || (key == Key::Slash && mods.matches_exact(Modifiers::COMMAND))
        || (key == Key::Backslash && mods.matches_exact(Modifiers::COMMAND | Modifiers::SHIFT))
        || line_command(key, mods).is_some()
        || edit_command(key, mods).is_some()
}

pub fn navigation(key: Key) -> bool {
    matches!(
        key,
        Key::ArrowLeft
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown
    )
}

#[derive(Clone, Copy)]
enum LineCommand {
    Move(bool),
    Duplicate(bool),
    Delete,
}

fn line_command(key: Key, mods: Modifiers) -> Option<LineCommand> {
    if key == Key::K && mods.matches_exact(Modifiers::COMMAND | Modifiers::SHIFT) {
        return Some(LineCommand::Delete);
    }
    let up = match key {
        Key::ArrowUp => true,
        Key::ArrowDown => false,
        _ => return None,
    };
    if mods.matches_exact(Modifiers::ALT | Modifiers::SHIFT) {
        Some(LineCommand::Duplicate(up))
    } else if mods.matches_exact(Modifiers::ALT) {
        Some(LineCommand::Move(up))
    } else {
        None
    }
}

/// Commands from VS Code the editor follows, by their usual keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EditCommand {
    /// Ctrl+L: select the caret's line; again, the next line too.
    SelectLine,
    /// Ctrl+Enter (`false`) and Ctrl+Shift+Enter (`true`): a new line below or above.
    InsertLine(bool),
    /// Ctrl+] and Ctrl+[: indent or outdent the lines.
    Indent(bool),
    /// Shift+Alt+Right and Shift+Alt+Left (Ctrl+Shift+Cmd on macOS): grow the selection to the
    /// word, the brackets' contents, the brackets, the line and the file, and back.
    Expand(bool),
}

impl EditCommand {
    fn edits(self) -> bool {
        matches!(self, Self::InsertLine(_) | Self::Indent(_))
    }
}

pub(super) fn edit_command(key: Key, mods: Modifiers) -> Option<EditCommand> {
    let expand = if cfg!(target_os = "macos") {
        Modifiers { alt: false, ctrl: true, shift: true, mac_cmd: true, command: true }
    } else {
        Modifiers::ALT | Modifiers::SHIFT
    };
    match key {
        Key::L if mods.matches_exact(Modifiers::COMMAND) => Some(EditCommand::SelectLine),
        Key::Enter if mods.matches_exact(Modifiers::COMMAND) => Some(EditCommand::InsertLine(false)),
        Key::Enter if mods.matches_exact(Modifiers::COMMAND | Modifiers::SHIFT) => Some(EditCommand::InsertLine(true)),
        Key::CloseBracket if mods.matches_exact(Modifiers::COMMAND) => Some(EditCommand::Indent(true)),
        Key::OpenBracket if mods.matches_exact(Modifiers::COMMAND) => Some(EditCommand::Indent(false)),
        Key::ArrowRight if mods.matches_exact(expand) => Some(EditCommand::Expand(true)),
        Key::ArrowLeft if mods.matches_exact(expand) => Some(EditCommand::Expand(false)),
        _ => None,
    }
}

/// The whole lines `cursor` touches, line breaks included; lines it already covers grow by the next.
fn select_line(text: &str, cursor: CCursorRange) -> CCursorRange {
    let index = Index::new(text);
    let chars = range(cursor);
    let (start, end) = (index.byte(chars.start), index.byte(chars.end));
    let bytes = select_line_bytes(text, start..end);
    selection(index.character(bytes.start)..index.character(bytes.end))
}

pub(super) fn select_line_bytes(text: &str, chars: Range<usize>) -> Range<usize> {
    let (start, end) = (chars.start, chars.end);
    let line_start = |at: usize| text[..at].rfind('\n').map_or(0, |n| n + 1);
    let next_line = |at: usize| text[at..].find('\n').map_or(text.len(), |n| at + n + 1);
    let at_line_start = |at: usize| at == 0 || text.as_bytes()[at - 1] == b'\n';
    let whole = !chars.is_empty() && at_line_start(start) && (at_line_start(end) || end == text.len());
    let (from, to) = if whole {
        (start, next_line(end).max(end))
    } else if !chars.is_empty() && at_line_start(end) {
        (line_start(start), end)
    } else {
        (line_start(start), next_line(end))
    };
    let to = if whole && end == text.len() { end } else { to };
    from..to
}

/// A new line below (or above) each caret's line, indented as that line, with the caret on it.
fn insert_lines(
    text: &str,
    primary: CCursorRange,
    cursors: &Cursors,
    above: bool,
    crlf: bool,
) -> (String, CCursorRange, Vec<CCursorRange>) {
    let newline = if crlf { "\r\n" } else { "\n" };
    let index = Index::new(text);
    let mut inserts: Vec<(usize, usize, String, usize)> = cursors
        .selections(primary)
        .enumerate()
        .map(|(i, cursor)| {
            let at = index.byte(cursor.primary.index.0);
            let start = text[..at].rfind('\n').map_or(0, |n| n + 1);
            let mut end = text[at..].find('\n').map_or(text.len(), |n| at + n);
            if end > start && text.as_bytes()[end - 1] == b'\r' && end < text.len() {
                end -= 1;
            }
            let indent: String = text[start..end]
                .chars()
                .take_while(|&c| c == ' ' || c == '\t')
                .collect();
            let caret = indent.chars().count();
            if above {
                (start, i, format!("{indent}{newline}"), caret)
            } else {
                (end, i, format!("{newline}{indent}"), newline.len() + caret)
            }
        })
        .collect();
    inserts.sort_unstable_by_key(|&(at, i, ..)| (at, i));
    let mut result = String::with_capacity(text.len() + inserts.len() * 8);
    let mut positions = vec![0; inserts.len()];
    let (mut previous, mut added) = (0, 0);
    let mut last: Option<(usize, usize)> = None;
    for (at, i, insert, caret) in inserts {
        // Carets on one line get one new line.
        if let Some((line, position)) = last
            && line == at
        {
            positions[i] = position;
            continue;
        }
        result.push_str(&text[previous..at]);
        result.push_str(&insert);
        positions[i] = index.character(at) + added + caret;
        added += insert.chars().count();
        previous = at;
        last = Some((at, positions[i]));
    }
    result.push_str(&text[previous..]);
    let at = |pos| CCursorRange::one(CCursor::new(pos));
    let mut others: Vec<_> = positions[1..]
        .iter()
        .copied()
        .filter(|&pos| pos != positions[0])
        .collect();
    others.sort_unstable();
    others.dedup();
    (result, at(positions[0]), others.into_iter().map(at).collect())
}

/// The smallest of the word, the contents of the brackets around, the brackets, the lines and
/// the file that is larger than `chars`.
fn expand_selection(file: &str, text: &str, chars: Range<usize>) -> Option<Range<usize>> {
    let index = Index::new(text);
    let (start, end) = (index.byte(chars.start), index.byte(chars.end));
    expand_bytes(Some(file), text, start..end).map(|c| index.character(c.start)..index.character(c.end))
}

pub(super) fn expand_bytes(file: Option<&str>, text: &str, bytes: Range<usize>) -> Option<Range<usize>> {
    let (start, end) = (bytes.start, bytes.end);
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut candidates = Vec::new();
    let word_start = text[..start]
        .char_indices()
        .rev()
        .take_while(|&(_, c)| word(c))
        .last()
        .map_or(start, |(at, _)| at);
    let word_end = text[end..]
        .char_indices()
        .take_while(|&(_, c)| word(c))
        .last()
        .map_or(end, |(at, c)| end + at + c.len_utf8());
    if text[start..end].chars().all(word) {
        candidates.push(word_start..word_end);
    }
    let pairs = file.map(|file| highlight::structure(file, text, |span| {
        if span.start <= start && end <= span.end {
            let raw = &text[span.clone()];
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                let at = span.start + raw.len() - raw.trim_start().len();
                candidates.push(at..at + trimmed.len());
            }
        }
    }));
    for (open, close) in pairs.into_iter().flatten() {
        if open < close && open < start && end <= close {
            candidates.push(open + 1..close);
        }
        if open < close && open <= start && end <= close + 1 {
            candidates.push(open..close + 1);
        }
    }
    let line_start = text[..start].rfind('\n').map_or(0, |n| n + 1);
    let line_end = if end > start && text.as_bytes()[end - 1] == b'\n' {
        end - 1
    } else {
        text[end..].find('\n').map_or(text.len(), |n| end + n)
    };
    let content = &text[line_start..line_end];
    let indent = content.len() - content.trim_start_matches([' ', '\t']).len();
    let trailing = content.len() - content.trim_end().len();
    candidates.push(line_start + indent..line_end - trailing);
    candidates.push(line_start..(line_end + 1).min(text.len()));
    candidates.push(0..text.len());
    candidates
        .into_iter()
        .filter(|c| c.start <= start && end <= c.end && c.len() > end - start)
        .min_by_key(|c| c.len())
}

fn line_edit(
    text: &str,
    cursor: CCursorRange,
    command: LineCommand,
    crlf: bool,
) -> Option<(String, CCursorRange)> {
    let index = Index::new(text);
    let chars = range(cursor);
    let mut lines = Vec::new();
    let mut starts = Vec::new();
    let mut offset = 0;
    for raw in text
        .split_inclusive('\n')
        .chain((text.is_empty() || text.ends_with('\n')).then_some(""))
    {
        let body = raw.trim_end_matches('\n');
        let body = if raw.ends_with('\n') {
            body.strip_suffix('\r').unwrap_or(body)
        } else {
            body
        };
        starts.push(index.character(offset));
        lines.push((body, &raw[body.len()..]));
        offset += raw.len();
    }
    let row_at = |at| {
        starts
            .partition_point(|&start| start <= at)
            .saturating_sub(1)
    };
    let first = row_at(chars.start);
    let last = row_at(if chars.is_empty() {
        chars.end
    } else {
        chars.end - 1
    });
    let end = last + 1;
    let len = end - first;
    let destination = match command {
        LineCommand::Move(true) if first > 0 => {
            lines[first - 1..end].rotate_left(1);
            first - 1
        }
        LineCommand::Move(false) if end < lines.len() => {
            lines[first..end + 1].rotate_right(1);
            first + 1
        }
        LineCommand::Move(_) => return None,
        LineCommand::Duplicate(up) => {
            let block = lines[first..end].to_vec();
            let destination = if up { first } else { end };
            lines.splice(destination..destination, block);
            destination
        }
        LineCommand::Delete => {
            lines.drain(first..end);
            first.min(lines.len().saturating_sub(1))
        }
    };
    let mut output = String::with_capacity(text.len());
    let mut new_starts = Vec::with_capacity(lines.len());
    let mut position = 0;
    // The line that was last has no line break of its own. Moved up, it takes the one of the line now at the end,
    // so a document's own separator is kept and its final-newline state does not change.
    let tail_ending = lines.last().map(|(_, ending)| *ending).filter(|ending| !ending.is_empty());
    for (i, (body, source_ending)) in lines.iter().enumerate() {
        new_starts.push(position);
        let eol = if i + 1 == lines.len() {
            ""
        } else if !source_ending.is_empty() {
            source_ending
        } else if let Some(ending) = tail_ending {
            ending
        } else if crlf {
            "\r\n"
        } else {
            "\n"
        };
        output.push_str(body);
        output.push_str(eol);
        position += body.chars().count() + eol.len();
    }
    if matches!(command, LineCommand::Delete) {
        let column = chars.start - starts[first];
        let at = new_starts.get(destination).map_or(0, |&start| {
            start + column.min(lines[destination].0.chars().count())
        });
        return Some((output, CCursorRange::one(CCursor::new(at))));
    }
    let move_cursor = |point: CCursor| {
        let pos = point.index.0;
        let row = row_at(pos);
        let new_row = destination + (row - first).min(len);
        let column = pos - starts[row];
        let at = new_starts
            .get(new_row)
            .map_or(position, |&start| start + column);
        CCursor::new(at.min(position))
    };
    let moved = CCursorRange {
        primary: move_cursor(cursor.primary),
        secondary: move_cursor(cursor.secondary),
        ..cursor
    };
    Some((output, moved))
}

fn comment_marker(file: &str) -> Option<&'static str> {
    let name = file.rsplit(['/', '\\']).next()?.to_ascii_lowercase();
    let ext = name.rsplit_once('.').map_or(name.as_str(), |(_, ext)| ext);
    match ext {
        "rs" | "c" | "h" | "cpp" | "cc" | "cs" | "dart" | "go" | "java" | "js" | "jsx" | "kt"
        | "kts" | "mjs" | "cjs" | "mts" | "cts" | "scss" | "sass" | "less" | "styl" | "swift"
        | "ts" | "tsx" | "zig" | "proto" => Some("//"),
        "py" | "rb" | "sh" | "bash" | "zsh" | "yaml" | "yml" | "toml" | "ps1" | "dockerfile"
        | "makefile" | "cmake" | "nix" | "ex" | "exs" | "tf" | "tfvars" | "hcl" | "graphql"
        | "gql" => Some("#"),
        "lua" | "sql" | "hs" => Some("--"),
        "ini" => Some(";"),
        _ if name == "cmakelists.txt" || name.starts_with("dockerfile.") || name.starts_with(".env") => Some("#"),
        _ => None,
    }
}

fn word_at(text: &str, byte: usize) -> Option<Range<usize>> {
    static WORD: OnceLock<regex::Regex> = OnceLock::new();
    let word = WORD.get_or_init(|| regex::Regex::new(r"[\p{L}\p{M}\p{N}_]+").unwrap());
    let start = text[..byte].rfind('\n').map_or(0, |pos| pos + 1);
    let end = text[byte..].find('\n').map_or(text.len(), |pos| byte + pos);
    word.find_iter(&text[start..end])
        .find(|m| (start + m.start()..=start + m.end()).contains(&byte))
        .map(|m| start + m.start()..start + m.end())
}

fn occurrences(text: &str, primary: &mut CCursorRange, cursors: &mut Cursors, all: bool) {
    let index = Index::new(text);
    let mut bytes = index.bytes(range(*primary));
    if bytes.is_empty() {
        let Some(word) = word_at(text, bytes.start) else {
            return;
        };
        bytes = word;
        *primary = index.selection(bytes.clone());
        if !all {
            return;
        }
    }
    let needle = &text[bytes.clone()];
    if all {
        cursors.clear();
        for (start, _) in text.match_indices(needle) {
            let next = index.selection(start..start + needle.len());
            if !overlaps(&range(*primary), &range(next)) {
                cursors.others.push(next);
                if cursors.others.len() + 1 == MAX_CURSORS {
                    break;
                }
            }
        }
    } else if cursors.others.len() + 1 < MAX_CURSORS {
        let found = text[bytes.end..]
            .match_indices(needle)
            .map(|(at, _)| at + bytes.end)
            .chain(text[..bytes.start].match_indices(needle).map(|(at, _)| at))
            .map(|start| index.selection(start..start + needle.len()))
            .find(|&next| !cursors.overlaps(*primary, next));
        if let Some(next) = found {
            cursors.others.push(*primary);
            *primary = next;
        }
    }
}

fn adjacent_line(text: &str, primary: CCursorRange, up: bool) -> Option<CCursorRange> {
    let index = Index::new(text);
    let pos = index.byte(primary.primary.index.0);
    let start = text[..pos].rfind('\n').map_or(0, |at| at + 1);
    let (from, to) = if up {
        let end = start.checked_sub(1)?;
        (text[..end].rfind('\n').map_or(0, |n| n + 1), end)
    } else {
        let start = pos + text[pos..].find('\n')? + 1;
        (
            start,
            text[start..].find('\n').map_or(text.len(), |n| start + n),
        )
    };
    let end = to - usize::from(to > from && text.as_bytes()[to - 1] == b'\r');
    let column = index.character(pos) - index.character(start);
    let char_pos = (index.character(from) + column).min(index.character(end));
    Some(CCursorRange::one(CCursor::new(char_pos)))
}

#[derive(Clone, Copy)]
enum Change<'a> {
    Insert(&'a str),
    Enter(&'a str),
    Tab,
    Backspace(bool),
    Delete(bool),
    Cut,
}

/// Enter only examines the prefix of the current line. A hash following a quoted
/// value starts a comment, but one inside a string does not.
fn opens_block(file: &str, line: &str) -> bool {
    let ext = file.rsplit_once('.').map_or("", |(_, ext)| ext);
    let python = matches!(ext, "py" | "pyi" | "pyw");
    let yaml = matches!(ext, "yaml" | "yml");
    let ruby = ext == "rb";
    let shell = matches!(ext, "sh" | "bash" | "zsh");
    let mut code = line.trim();
    let mut command_start = 0;
    if python || yaml || ruby || shell {
        let mut quote = None;
        let mut escaped = false;
        for (byte, ch) in code.char_indices() {
            if escaped {
                escaped = false;
            } else if ch == '\\' && !((shell || yaml) && quote == Some('\'')) {
                escaped = true;
            } else if quote == Some(ch) {
                quote = None;
            } else if quote.is_none() {
                if shell && ch == ';' {
                    command_start = byte + 1;
                }
                let previous = code.as_bytes().get(byte.wrapping_sub(1)).copied();
                let boundary = previous.is_none_or(|b| b.is_ascii_whitespace());
                let quoted_key = boundary || matches!(previous, Some(b'[' | b'{' | b',' | b':'));
                if matches!(ch, '\'' | '"') && (!yaml || quoted_key) {
                    quote = Some(ch);
                } else if ch == '#' && (boundary || (!shell && !yaml)
                    || (shell && matches!(previous, Some(b';' | b'|' | b'&' | b'(' | b')' | b'<' | b'>')))) {
                    code = code[..byte].trim_end();
                    break;
                }
            }
        }
        if quote.is_some() { return false; }
    }
    if code.ends_with(['{', '[', '(']) {
        return true;
    }
    let first = code.split_whitespace().next().unwrap_or("");
    if python {
        code.ends_with(':') && (matches!(first.trim_end_matches(':'), "if" | "elif" | "else" | "for" | "while" | "with" | "def" | "class" | "try" | "except" | "except*" | "finally" | "match" | "case" | "async")
            || code.ends_with("):") || code.starts_with("if("))
    } else if yaml {
        // Literal and folded scalars may specify chomping and indentation in either order.
        let header = match code.rsplit_once(':') {
            Some((_, value)) if value.starts_with(char::is_whitespace) => value.trim_start(),
            _ => code.strip_prefix("- ").unwrap_or(code).trim_start(),
        };
        code.ends_with(':') || header.strip_prefix(['|', '>']).is_some_and(|suffix| {
            matches!(suffix.as_bytes(),
                [] | [b'+' | b'-' | b'1'..=b'9'] |
                [b'+' | b'-', b'1'..=b'9'] | [b'1'..=b'9', b'+' | b'-'])
        })
    } else if ruby {
        matches!(first, "def" | "module" | "class" | "if" | "unless" | "elsif" | "else" | "begin" | "case" | "when" | "while" | "until" | "for")
            || code.ends_with(" do") || (code.contains(" do |") && code.ends_with('|'))
    } else if shell {
        matches!(code[command_start..].trim_start(), "then" | "do" | "else")
    } else {
        false
    }
}

#[test]
fn enter_uses_the_language_of_the_current_line() {
    assert!(opens_block("a.py", "    if k == '#': # comment"));
    assert!(opens_block("a.py", "async def example():"));
    assert!(opens_block("a.py", "    else:"));
    assert!(!opens_block("a.py", "  # if condition:"));
    assert!(!opens_block("a.py", "    x = 'literal:"));
    assert!(!opens_block("a.rs", "field:"));
    assert!(opens_block("a.rs", "fn main() {"));
    assert!(opens_block("a.yaml", "description: |"));
    for header in ["|-", ">-", "|+", ">+2", "|2-", "|2"] {
        assert!(opens_block("a.yaml", &format!("description: {header} # text")));
    }
    assert!(!opens_block("a.yaml", "literal:|-"));
    for header in ["|--", ">0", "|20", "|words"] {
        assert!(!opens_block("a.yaml", &format!("description: {header}")));
    }
    for keyword in ["then", "do", "else"] {
        assert!(opens_block("a.sh", keyword));
        assert!(!opens_block("a.sh", &format!("echo {keyword}")));
    }
    assert!(!opens_block("a.sh", r"echo \; then"));
    assert!(opens_block("a.rb", "items.each do |item|"));
    assert!(opens_block("a.sh", "if true; then # comment"));
    assert!(opens_block("a.sh", r"printf '%s' '\' && {"));
    assert!(opens_block("a.sh", "if [ $# -gt 0 ]; then"));
    assert!(!opens_block("a.sh", "echo x;# then"));
    assert!(opens_block("a.yaml", "don't:"));
    assert!(opens_block("a.yaml", "\"don't\":"));
    assert!(opens_block("a.yaml", "key#id:"));
    assert!(!opens_block("a.yaml", "'unfinished:"));
}

fn replacement(
    text: &str,
    index: &Index,
    chars: Range<usize>,
    change: Change<'_>,
    prefs: &EditorPrefs,
) -> (Range<usize>, String) {
    let start = index.byte(chars.start);
    let before = &text[..start];
    let line = before.rsplit('\n').next().unwrap_or_default();
    match change {
        Change::Insert(s) => (chars, inserted_text(s, prefs.crlf).into_owned()),
        Change::Enter(file) => {
            let indent: String = line
                .chars()
                .take_while(|&c| c == ' ' || c == '\t')
                .collect();
            let mut inserted = if prefs.crlf {
                "\r\n".to_owned()
            } else {
                "\n".to_owned()
            };
            inserted.push_str(&indent);
            if opens_block(file, line) {
                inserted.push_str(&indent_unit(prefs.tab, prefs.hard_tabs));
            }
            (chars, inserted)
        }
        Change::Tab if prefs.hard_tabs => (chars, "\t".to_owned()),
        Change::Tab => {
            let column = line.chars().count();
            (chars, " ".repeat(prefs.tab - column % prefs.tab))
        }
        Change::Backspace(true) if chars.is_empty() => (
            egui::text_selection::text_cursor_state::ccursor_previous_word(
                text,
                CCursor::new(chars.start),
            )
            .index
            .0..chars.end,
            String::new(),
        ),
        Change::Delete(true) if chars.is_empty() => (
            chars.start
                ..egui::text_selection::text_cursor_state::ccursor_next_word(
                    text,
                    CCursor::new(chars.end),
                )
                .index
                .0,
            String::new(),
        ),
        Change::Backspace(false) if chars.is_empty() => (
            grapheme::backspace_start(text, CharIndex(chars.start)).0..chars.end,
            String::new(),
        ),
        Change::Delete(false) if chars.is_empty() => (
            chars.start..grapheme::next_boundary(text, CharIndex(chars.end)).0,
            String::new(),
        ),
        _ => (chars, String::new()),
    }
}

fn apply(
    text: &str,
    primary: CCursorRange,
    cursors: &Cursors,
    change: Change<'_>,
    prefs: &EditorPrefs,
) -> (String, CCursorRange, Vec<CCursorRange>) {
    let index = Index::new(text);
    let mut edits: Vec<_> = cursors
        .selections(primary)
        .enumerate()
        .map(|(i, cursor)| {
            let (chars, insert) = replacement(text, &index, range(cursor), change, prefs);
            (chars, i, insert)
        })
        .collect();
    edits.sort_unstable_by_key(|(r, i, _)| (r.start, r.end, *i));
    let mut merged: Vec<(Range<usize>, Vec<usize>, String)> = Vec::new();
    for (chars, at, insert) in edits {
        if let Some((previous, indices, _)) = merged.last_mut()
            && (chars.start < previous.end || chars == *previous)
        {
            previous.end = previous.end.max(chars.end);
            indices.push(at);
        } else {
            merged.push((chars, vec![at], insert));
        }
    }
    let mut result = String::with_capacity(text.len());
    let mut previous = 0;
    let mut char_pos = 0;
    let mut positions = vec![0; cursors.others.len() + 1];
    for (chars, indices, insert) in merged {
        result.push_str(&text[index.byte(previous)..index.byte(chars.start)]);
        result.push_str(&insert);
        char_pos += chars.start - previous + insert.chars().count();
        for i in indices {
            positions[i] = char_pos;
        }
        previous = chars.end;
    }
    result.push_str(&text[index.byte(previous)..]);
    let at = |pos| CCursorRange::one(CCursor::new(pos));
    let primary = at(positions[0]);
    let mut other: Vec<_> = positions[1..]
        .iter()
        .copied()
        .filter(|&pos| pos != positions[0])
        .collect();
    other.sort_unstable();
    other.dedup();
    (result, primary, other.into_iter().map(at).collect())
}

enum LinePrefix {
    Indent,
    Unindent,
    Comment(&'static str),
}

/// One level of indentation: a tab, or `tab` spaces.
fn indent_unit(tab: usize, hard_tabs: bool) -> String {
    if hard_tabs { "\t".to_owned() } else { " ".repeat(tab) }
}

fn prefix_lines(
    text: &str,
    primary: CCursorRange,
    cursors: &Cursors,
    command: LinePrefix,
    tab: usize,
    hard_tabs: bool,
) -> (String, CCursorRange, Vec<CCursorRange>) {
    let index = Index::new(text);
    let mut lines = BTreeSet::new();
    for cursor in cursors.selections(primary) {
        let bytes = index.bytes(range(cursor));
        let line = text[..bytes.start].rfind('\n').map_or(0, |at| at + 1);
        lines.insert(line);
        for (at, _) in text[line..bytes.end].match_indices('\n') {
            if line + at + 1 < bytes.end {
                lines.insert(line + at + 1);
            }
        }
    }
    let lines: Vec<_> = lines
        .into_iter()
        .map(|start| {
            let line = text[start..]
                .split('\n')
                .next()
                .unwrap_or("")
                .trim_end_matches('\r');
            let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
            (start, line, indent)
        })
        .collect();
    let uncomment = if let LinePrefix::Comment(marker) = command {
        lines.iter().any(|(_, line, indent)| line.len() > *indent)
            && lines.iter().all(|(_, line, indent)| {
                line.len() == *indent || line[*indent..].starts_with(marker)
            })
    } else {
        false
    };
    let padding = indent_unit(tab, hard_tabs);
    let comment = match command {
        LinePrefix::Comment(marker) => format!("{marker} "),
        _ => String::new(),
    };
    let mut changes = Vec::new();
    let mut result = String::with_capacity(text.len());
    let mut written = 0;
    for (start, line, indent) in lines {
        let at = if matches!(command, LinePrefix::Comment(_)) {
            start + indent
        } else {
            start
        };
        let (length, inserted) = match command {
            LinePrefix::Indent => (0, padding.as_str()),
            LinePrefix::Unindent if line.starts_with('\t') => (1, ""),
            LinePrefix::Unindent => (
                line.bytes().take(tab).take_while(|&b| b == b' ').count(),
                "",
            ),
            LinePrefix::Comment(marker) if uncomment && line[indent..].starts_with(marker) => {
                let len = marker.len()
                    + usize::from(line.as_bytes().get(indent + marker.len()) == Some(&b' '));
                (len, "")
            }
            LinePrefix::Comment(_) if !uncomment && line.len() > indent => (0, comment.as_str()),
            LinePrefix::Comment(_) => continue,
        };
        result.push_str(&text[written..at]);
        result.push_str(inserted);
        written = at + length;
        changes.push((
            index.character(at)..index.character(written),
            inserted.chars().count(),
        ));
    }
    result.push_str(&text[written..]);
    let adjust = |cursor: CCursor| {
        let position = cursor.index.0;
        let mut added = 0;
        let mut removed = 0;
        for (range, len) in &changes {
            if position < range.start {
                break;
            }
            if position < range.end {
                return CCursor::new(range.start + added - removed);
            }
            added += len;
            removed += range.len();
        }
        CCursor::new(position + added - removed)
    };
    let map = |cursor: CCursorRange| CCursorRange {
        primary: adjust(cursor.primary),
        secondary: adjust(cursor.secondary),
        ..cursor
    };
    (
        result,
        map(primary),
        cursors.others.iter().copied().map(map).collect(),
    )
}

fn record_change(
    state: &mut egui::text_edit::TextEditState,
    text: &mut Cow<'_, str>,
    before: CCursorRange,
    after: CCursorRange,
    updated: String,
) -> bool {
    if updated == *text {
        return false;
    }
    let mut undo = state.undoer();
    undo.add_undo(&(
        before,
        std::mem::replace(text, Cow::Owned(updated)).into_owned(),
    ));
    undo.add_undo(&(after, text.to_string()));
    state.set_undoer(undo);
    true
}

pub(super) fn copy(
    ui: &Ui,
    file: &str,
    text: &str,
    primary: CCursorRange,
    cursors: &Cursors,
    dark: bool,
    syntax: bool,
) {
    let index = Index::new(text);
    let mut ranges: Vec<_> = cursors
        .selections(primary)
        .map(|cursor| index.bytes(range(cursor)))
        .collect();
    if ranges.iter().all(Range::is_empty) {
        for range in &mut ranges {
            range.start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
            range.end = text[range.end..]
                .find('\n')
                .map_or(text.len(), |n| range.end + n + 1);
        }
    }
    ranges.retain(|r| !r.is_empty());
    ranges.sort_unstable_by_key(|r| (r.start, r.end));
    ranges.dedup();
    let runs = if syntax {
        highlight::whole(file, text, dark)
    } else {
        Vec::new()
    };
    clipboard::copy(ui, text, &ranges, &runs, super::p().fg);
}

#[allow(clippy::too_many_arguments)]
pub fn input(
    ui: &Ui,
    id: Id,
    file: &str,
    text: &mut Cow<'_, str>,
    cursors: &mut Cursors,
    prefs: &EditorPrefs,
    dark: bool,
    editable: bool,
) -> InputEffect {
    if !ui.memory(|memory| memory.has_focus(id))
        || crate::app::dialog_open(ui.ctx())
        || ui.input(|input| input.events.is_empty())
    {
        return InputEffect::default();
    }
    let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) else {
        return InputEffect::default();
    };
    let Some(mut primary) = state.cursor.char_range() else {
        return InputEffect::default();
    };
    let limit = text.chars().count();
    primary.primary.index.0 = primary.primary.index.0.min(limit);
    primary.secondary.index.0 = primary.secondary.index.0.min(limit);
    primary = document_cursor(text, primary);
    let before = primary;
    cursors.others.retain(|cursor| range(*cursor).end <= limit);
    if !cursors.others.is_empty() && text.as_bytes().contains(&b'\r') {
        let index = Index::new(text);
        for cursor in &mut cursors.others {
            *cursor = index.snap_cursor(text, *cursor);
        }
    }
    let marker = comment_marker(file);
    let mut process = Vec::new();
    ui.input_mut(|input| {
        if input
            .events
            .iter()
            .any(|event| matches!(event, Event::Ime(_)))
        {
            cursors.clear();
            return;
        }
        let mut multiple = !cursors.others.is_empty();
        // Typed text before a key this code handles (Enter, Tab) is handled here too, so the two apply in the order
        // they arrived instead of the key running ahead of the widget's text.
        let last_edit_key = input.events.iter().rposition(|event| {
            matches!(event, Event::Key { key, modifiers, pressed: true, .. }
                if editable && (edit_command(*key, *modifiers).is_some() || modifiers.is_none() && matches!(key, Key::Enter | Key::Tab)
                    || modifiers.matches_exact(Modifiers::SHIFT) && *key == Key::Tab))
        });
        let mut position = 0;
        input.events.retain(|event| {
            let before_edit_key = last_edit_key.is_some_and(|last| position < last);
            position += 1;
            let handle = match event {
                Event::Key {
                    key,
                    modifiers,
                    pressed: true,
                    ..
                } if shortcut(*key, *modifiers)
                    && (*key != Key::Slash || editable && marker.is_some())
                    && (editable
                        || line_command(*key, *modifiers).is_none()
                            && !edit_command(*key, *modifiers).is_some_and(EditCommand::edits)) =>
                {
                    multiple = true;
                    true
                }
                Event::Copy => true,
                Event::Cut | Event::Paste(_) | Event::Text(_) => editable && (multiple || before_edit_key),
                Event::Key {
                    key,
                    modifiers,
                    pressed: true,
                    ..
                } => {
                    let navigation = multiple && navigation(*key);
                    let edit = editable
                        && (modifiers.is_none() && matches!(key, Key::Enter | Key::Tab)
                            || modifiers.matches_exact(Modifiers::SHIFT) && *key == Key::Tab
                            || multiple && matches!(key, Key::Backspace | Key::Delete));
                    if multiple
                        && (*key == Key::Escape
                            || modifiers.command && matches!(key, Key::A | Key::Z | Key::Y))
                    {
                        cursors.clear();
                        multiple = false;
                    }
                    edit || navigation
                }
                _ => false,
            };
            if handle {
                process.push(event.clone());
            }
            !handle
        });
    });

    let mut changed = false;
    for event in process {
        if let Event::Key { key, modifiers, .. } = event
            && let Some(command) = edit_command(key, modifiers)
        {
            if !matches!(command, EditCommand::Expand(_))
                || cursors.expansions.last().is_some_and(|(_, selected)| range(primary) != range(*selected))
            {
                cursors.expansions.clear();
            }
            match command {
                EditCommand::SelectLine => {
                    primary = select_line(text, primary);
                    for cursor in &mut cursors.others {
                        *cursor = select_line(text, *cursor);
                    }
                    let mut seen = vec![range(primary)];
                    cursors.others.retain(|cursor| {
                        let next = range(*cursor);
                        let new = !seen.iter().any(|existing| overlaps(existing, &next));
                        seen.push(next);
                        new
                    });
                }
                EditCommand::InsertLine(above) => {
                    let (next, cursor, others) = insert_lines(text, primary, cursors, above, prefs.crlf);
                    changed |= record_change(&mut state, text, primary, cursor, next);
                    primary = cursor;
                    cursors.others = others;
                }
                EditCommand::Indent(indent) => {
                    let prefix = if indent { LinePrefix::Indent } else { LinePrefix::Unindent };
                    let (next, cursor, others) = prefix_lines(text, primary, cursors, prefix, prefs.tab, prefs.hard_tabs);
                    changed |= record_change(&mut state, text, primary, cursor, next);
                    primary = cursor;
                    cursors.others = others;
                }
                EditCommand::Expand(true) => {
                    if let Some(next) = expand_selection(file, text, range(primary)) {
                        let previous = primary;
                        primary = selection(next);
                        cursors.expansions.push((previous, primary));
                        cursors.others.clear();
                    }
                }
                EditCommand::Expand(false) => match cursors.expansions.pop() {
                    Some((last, _)) => primary = last,
                    _ => cursors.expansions.clear(),
                },
            }
            continue;
        }
        cursors.expansions.clear();
        if let Event::Key { key, modifiers, .. } = event
            && let Some(command) = line_command(key, modifiers)
        {
            if let Some((next, cursor)) = line_edit(text, primary, command, prefs.crlf) {
                changed |= record_change(&mut state, text, primary, cursor, next);
                primary = cursor;
                cursors.clear();
            }
            continue;
        }
        if let Event::Key { key, modifiers, .. } = event
            && !shortcut(key, modifiers)
            && navigation(key)
        {
            let galley = cursors
                .last_galley
                .as_ref()
                .filter(|galley| galley.job.text == *text)
                .cloned()
                .unwrap_or_else(|| {
                    ui.fonts_mut(|fonts| {
                        fonts.layout_no_wrap(
                            text.to_string(),
                            prefs.font.clone(),
                            Color32::PLACEHOLDER,
                        )
                    })
                });
            let os = ui.ctx().os();
            primary.on_key_press(os, &galley, &modifiers, key);
            for cursor in &mut cursors.others {
                cursor.on_key_press(os, &galley, &modifiers, key);
            }
            let mut seen = vec![range(primary)];
            cursors.others.retain(|cursor| {
                let next = range(*cursor);
                if seen.iter().any(|existing| overlaps(existing, &next)) {
                    false
                } else {
                    seen.push(next);
                    true
                }
            });
            continue;
        }
        let prefix = match &event {
            Event::Key {
                key: Key::Tab,
                modifiers,
                ..
            } if modifiers.shift => Some(LinePrefix::Unindent),
            Event::Key { key: Key::Tab, .. }
                if cursors.selections(primary).any(|cursor| !cursor.is_empty()) =>
            {
                Some(LinePrefix::Indent)
            }
            Event::Key {
                key: Key::Slash, ..
            } => marker.map(LinePrefix::Comment),
            _ => None,
        };
        if let Some(prefix) = prefix {
            let (next, cursor, others) = prefix_lines(text, primary, cursors, prefix, prefs.tab, prefs.hard_tabs);
            changed |= record_change(&mut state, text, primary, cursor, next);
            primary = cursor;
            cursors.others = others;
            continue;
        }
        let op = match &event {
            Event::Key { key: Key::D, .. } => {
                occurrences(text, &mut primary, cursors, false);
                None
            }
            Event::Key { key: Key::L, .. } => {
                occurrences(text, &mut primary, cursors, true);
                None
            }
            Event::Key {
                key: Key::Backslash,
                ..
            } => {
                let index = Index::new(text);
                let caret = index.byte(primary.primary.index.0);
                if let Some((_, other)) =
                    highlight::bracket_at(&highlight::brackets(file, text), caret)
                {
                    primary = CCursorRange::one(CCursor::new(index.character(other)));
                    cursors.clear();
                }
                None
            }
            Event::Key {
                key: key @ (Key::ArrowUp | Key::ArrowDown),
                ..
            } => {
                if cursors.others.len() + 1 < MAX_CURSORS
                    && let Some(next) = adjacent_line(text, primary, *key == Key::ArrowUp)
                    && !cursors.overlaps(primary, next)
                {
                    cursors.others.push(primary);
                    primary = next;
                }
                None
            }
            Event::Copy | Event::Cut => {
                copy(ui, file, text, primary, cursors, dark, prefs.syntax);
                matches!(event, Event::Cut).then_some(Change::Cut)
            }
            Event::Text(s) | Event::Paste(s) => (!s.is_empty()).then_some(Change::Insert(s)),
            Event::Key {
                key: Key::Enter, ..
            } => Some(Change::Enter(file)),
            Event::Key { key: Key::Tab, .. } => Some(Change::Tab),
            Event::Key {
                key: Key::Backspace,
                modifiers,
                ..
            } => Some(Change::Backspace(modifiers.ctrl || modifiers.alt)),
            Event::Key {
                key: Key::Delete,
                modifiers,
                ..
            } => Some(Change::Delete(modifiers.ctrl || modifiers.alt)),
            _ => None,
        };
        if let Some(op) = op {
            let (next, cursor, others) = apply(text, primary, cursors, op, prefs);
            changed |= record_change(&mut state, text, primary, cursor, next);
            primary = cursor;
            cursors.others = others;
        }
    }
    state.cursor.set_char_range(Some(primary));
    state.store(ui.ctx(), id);
    InputEffect {
        changed,
        reveal_caret: primary != before,
    }
}

#[derive(Default)]
pub struct InputEffect {
    pub changed: bool,
    pub reveal_caret: bool,
}

#[cfg(test)]
#[test]
fn headless_multiple_cursors_edit_unicode_and_crlf_in_document_order() {
    let text = "π match\r\nmatch\r\nmatch";
    let index = Index::new(text);
    let mut primary = CCursorRange::one(CCursor::new(3));
    let mut cursors = Cursors::default();
    occurrences(text, &mut primary, &mut cursors, false);
    occurrences(text, &mut primary, &mut cursors, true);
    assert_eq!(range(primary), 2..7);
    assert_eq!(cursors.others.len(), 2);
    assert_eq!(&text[index.bytes(range(cursors.others[1]))], "match");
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
    let (edited, primary, others) = apply(text, primary, &cursors, Change::Insert("é\n字"), &prefs);
    assert_eq!(edited, "π é\r\n字\r\né\r\n字\r\né\r\n字");
    assert_eq!(range(primary), 6..6);
    assert_eq!(others.len(), 2);
}

#[cfg(test)]
#[test]
fn headless_editor_indents_and_comments_without_replacing_selected_text() {
    let text = "  α()\r\n  β()\r\nγ()";
    let cursor = selection(0..text.split_once("γ").unwrap().0.chars().count());
    let cursors = Cursors::default();
    let (indented, shifted, _) = prefix_lines(text, cursor, &cursors, LinePrefix::Indent, 2, false);
    assert_eq!(indented, "    α()\r\n    β()\r\nγ()");
    let (restored, shifted, _) =
        prefix_lines(&indented, shifted, &cursors, LinePrefix::Unindent, 2, false);
    assert_eq!(restored, text);
    let (commented, shifted, _) =
        prefix_lines(text, shifted, &cursors, LinePrefix::Comment("//"), 2, false);
    assert_eq!(commented, "  // α()\r\n  // β()\r\nγ()");
    assert_eq!(
        prefix_lines(&commented, shifted, &cursors, LinePrefix::Comment("//"), 2, false).0,
        text
    );
}

#[cfg(test)]
#[test]
fn headless_editorconfig_sets_the_indentation_and_new_line_endings() {
    use gitcraft_core::editorconfig::{EditorConfig, IndentStyle};
    use gitcraft_core::files::LineEnding;
    let user = EditorPrefs {
        font: egui::FontId::monospace(crate::app::theme::text::CODE),
        tab: 4,
        crlf: true,
        hard_tabs: false,
        syntax: true,
        numbers: true,
        guides: false, whitespace: Default::default(), sticky: false, minimap: false,
    };
    let tabs = user.clone().follow(&EditorConfig {
        indent_style: Some(IndentStyle::Tab),
        indent_size: Some(2),
        tab_width: Some(8),
        end_of_line: Some(LineEnding::Lf),
        ..Default::default()
    });
    assert!(tabs.hard_tabs && !tabs.crlf);
    assert_eq!(tabs.tab, 8, "a tab is as wide as tab_width");
    let spaces = user.clone().follow(&EditorConfig {
        indent_style: Some(IndentStyle::Space),
        indent_size: Some(2),
        tab_width: Some(8),
        ..Default::default()
    });
    assert!(!spaces.hard_tabs && spaces.crlf, "without end_of_line the preference stays");
    assert_eq!(spaces.tab, 2);
    let unset = user.clone().follow(&EditorConfig::default());
    assert_eq!((unset.tab, unset.hard_tabs, unset.crlf), (4, false, true));

    let cursors = Cursors::default();
    let at = |offset| CCursorRange::one(CCursor::new(offset));
    assert_eq!(apply("ab", at(1), &cursors, Change::Tab, &tabs).0, "a\tb");
    assert_eq!(apply("ab", at(1), &cursors, Change::Tab, &spaces).0, "a b", "spaces to the next indent");
    assert_eq!(apply("\tf() {", at(6), &cursors, Change::Enter("main.rs"), &tabs).0, "\tf() {\n\t\t");
    let text = "a\nb";
    let (indented, shifted, _) = prefix_lines(text, selection(0..3), &cursors, LinePrefix::Indent, 8, true);
    assert_eq!(indented, "\ta\n\tb");
    assert_eq!(prefix_lines(&indented, shifted, &cursors, LinePrefix::Unindent, 8, true).0, text);
}

#[cfg(test)]
#[test]
fn headless_editor_moves_duplicates_and_deletes_lines_with_crlf() {
    let text = "α\r\nβ\r\nγ";
    let cursor = CCursorRange::one(CCursor::new(3));
    let (moved, moved_at) = line_edit(text, cursor, LineCommand::Move(false), true).unwrap();
    assert_eq!(moved, "α\r\nγ\r\nβ");
    assert_eq!(range(moved_at), 6..6);
    let (duplicated, duplicated_at) =
        line_edit(&moved, moved_at, LineCommand::Duplicate(false), true).unwrap();
    assert_eq!(duplicated, "α\r\nγ\r\nβ\r\nβ");
    assert_eq!(
        line_edit(&duplicated, duplicated_at, LineCommand::Delete, true)
            .unwrap()
            .0,
        moved
    );
}

#[cfg(test)]
#[test]
fn comment_markers_cover_common_formats() {
    for (file, marker) in [
        ("a.rs", Some("//")),
        ("a.tsx", Some("//")),
        ("a.jsx", Some("//")),
        ("a.mjs", Some("//")),
        ("a.scss", Some("//")),
        ("a.zig", Some("//")),
        ("a.toml", Some("#")),
        ("a.nix", Some("#")),
        ("a.tf", Some("#")),
        ("a.graphql", Some("#")),
        ("Dockerfile", Some("#")),
        ("DOCKERFILE", Some("#")),
        ("Dockerfile.dev", Some("#")),
        ("CMakeLists.txt", Some("#")),
        (".env.local", Some("#")),
        ("a.sql", Some("--")),
        ("a.ini", Some(";")),
        ("a.txt", None),
    ] {
        assert_eq!(comment_marker(file), marker, "{file}");
    }
}

#[test]
fn headless_rectangle_selects_columns_and_clamps_short_rows() {
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        let galley = ui.painter().layout_no_wrap("abcd\nx\nwxyz".into(), egui::FontId::monospace(14.0), Color32::WHITE);
        let point = |row: usize, col| {
            let r = &galley.rows[row];
            egui::vec2(r.pos.x + r.x_offset(CharIndex(col)), r.pos.y + r.height() / 2.0)
        };
        let ranges = |a, b| rectangle(&galley, a, b).into_iter().map(range).collect::<Vec<_>>();
        assert_eq!(ranges(point(0, 1), point(2, 3)), [1..3, 6..6, 8..10]);
        assert_eq!(ranges(point(2, 3), point(0, 1)), [8..10, 6..6, 1..3]);
        assert_eq!(ranges(point(0, 1), point(2, 1)), [1..1, 6..6, 8..8]);
    });
    out.textures_delta.clear();
}

#[cfg(test)]
#[test]
fn headless_select_line_takes_whole_lines_and_grows_by_one() {
    let text = "one\r\ntwo\r\nthree";
    let caret = CCursorRange::one(CCursor::new(1));
    let first = select_line(text, caret);
    assert_eq!(range(first), 0..5, "the line and its CRLF");
    let second = select_line(text, first);
    assert_eq!(range(second), 0..10, "again: the next line too");
    assert_eq!(range(select_line(text, second)), 0..15, "the last line has no break");
    assert_eq!(range(select_line(text, selection(0..15))), 0..15, "nothing past the end");
    assert_eq!(range(select_line(text, selection(6..12))), 5..15, "a selection across lines takes them whole");
    assert_eq!(range(select_line(text, selection(1..5))), 0..5, "a selection ending at a line start keeps to its lines");
    assert_eq!(range(select_line("π\nx", CCursorRange::one(CCursor::new(0)))), 0..2, "counted in characters");
}

#[cfg(test)]
#[test]
fn headless_insert_line_keeps_the_indent_and_moves_the_caret_there() {
    let cursors = Cursors::default();
    let at = |offset| CCursorRange::one(CCursor::new(offset));
    let text = "fn f() {\r\n    body();\r\n}";
    let (below, caret, _) = insert_lines(text, at(14), &cursors, false, true);
    assert_eq!(below, "fn f() {\r\n    body();\r\n    \r\n}");
    assert_eq!(range(caret), 27..27, "on the new line after its indent");
    let (above, caret, _) = insert_lines(text, at(14), &cursors, true, false);
    assert_eq!(above, "fn f() {\r\n    \n    body();\r\n}");
    assert_eq!(range(caret), 14..14);
    let (first, caret, _) = insert_lines("a", at(1), &cursors, true, false);
    assert_eq!((first.as_str(), range(caret)), ("\na", 0..0), "above the first line");
    let (last, caret, _) = insert_lines("a", at(0), &cursors, false, false);
    assert_eq!((last.as_str(), range(caret)), ("a\n", 2..2), "below the last line");

    let many = Cursors { others: vec![at(1), at(4)], ..Default::default() };
    let (lines, primary, others) = insert_lines("ab\ncd", at(0), &many, false, false);
    assert_eq!(lines, "ab\n\ncd\n", "carets on one line get one new line");
    assert_eq!(range(primary), 3..3);
    assert_eq!(others.iter().map(|c| range(*c)).collect::<Vec<_>>(), vec![7..7]);
}

#[cfg(test)]
#[test]
fn headless_expand_selection_grows_by_word_brackets_line_and_file() {
    let text = "fn main() {\n    call(first, second);\n}\n";
    let caret = text.find("irst").unwrap();
    let mut chars = caret..caret;
    let mut steps = Vec::new();
    while let Some(next) = expand_selection("x.rs", text, chars.clone()) {
        steps.push(text[next.clone()].to_owned());
        chars = next;
    }
    assert_eq!(
        steps,
        [
            "first",
            "first, second",
            "(first, second)",
            "call(first, second);",
            "    call(first, second);\n",
            "\n    call(first, second);\n",
            "{\n    call(first, second);\n}",
            "fn main() {\n    call(first, second);\n}",
            text,
        ]
    );
    let unicode = "x = [café]";
    assert_eq!(
        expand_selection("x.rs", unicode, 6..6).map(|chars| chars.start..chars.end),
        Some(5..9),
        "character offsets around a multi-byte word"
    );
}

#[test]
fn headless_expand_selection_takes_literals_and_complete_arguments() {
    let text = r#"run(one, nested("a, b", two) + three, last); // context"#;
    let next = |part: &str| {
        let start = text.find(part).unwrap();
        &text[expand_bytes(Some("example.rs"), text, start..start + part.len()).unwrap()]
    };
    assert_eq!(next("a, b"), "\"a, b\"");
    assert_eq!(next("three"), "nested(\"a, b\", two) + three");
    assert_eq!(next("context"), "// context");
    let start = text.find("three").unwrap();
    let virtual_step = expand_bytes(None, text, start..start+5).unwrap();
    assert_eq!(&text[virtual_step], text);
}

#[test]
fn headless_expand_selection_keeps_generic_arguments_together() {
    for (path, text, word, expected) in [
        ("a.rs", "run(make::<A, B>(), last);", "make", "make::<A, B>()"),
        ("a.rs", "run(make::<A, B>(), last);", "B", "make::<A, B>()"),
        ("a.ts", "run(make<A, B>(), last);", "make", "make<A, B>()"),
        ("a.rs", "run(x < y, z);", "x", "x < y"),
    ] {
        let start = text.find(word).unwrap();
        let next = expand_bytes(Some(path), text, start..start + word.len()).unwrap();
        assert_eq!(&text[next], expected);
    }
}

#[test]
fn headless_expand_selection_keeps_rust_closure_arguments_together() {
    for (text, selected, expected) in [
        ("run(|a, b| a + b, last);", 'a', "|a, b| a + b"),
        ("run(|a, b| a + b, x + y);", 'x', "x + y"),
        ("fn f(a: i32, b: i32) {}", 'a', "a: i32"),
    ] {
        let start = text.find(selected).unwrap();
        let next = expand_bytes(Some("example.rs"), text, start..start + 1).unwrap();
        assert_eq!(&text[next], expected);
    }
}

#[test]
fn headless_expand_selection_recognizes_prefixed_closures_and_lambdas() {
    for (path, text, selected, expected) in [
        ("a.rs", "run(move |x, y| x + y, last);", "x", "move |x, y| x + y"),
        ("a.rs", "run(async move |x: i32, y| calc(x, y), last);", "x", "async move |x: i32, y| calc(x, y)"),
        ("a.rs", "run(move /* note */ |x, y| x | y, last);", "y", "move /* note */ |x, y| x | y"),
        ("a.rs", "run(move || x, y + z);", "y", "y + z"),
        ("a.rs", "run(mask | flags, x + y);", "mask", "mask | flags"),
        ("a.py", "run(lambda x, y: x + y, last)", "y", "lambda x, y: x + y"),
        ("a.py", "def f(x: int, y: int):", "x", "x: int"),
    ] {
        let start = text.find(selected).unwrap();
        let next = expand_bytes(Some(path), text, start..start + selected.len()).unwrap();
        assert_eq!(&text[next], expected, "{text}");
    }
}
