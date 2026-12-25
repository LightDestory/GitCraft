//! Go to Line: a field above the file editor that takes a line, or a line and column, and moves
//! the caret there.

use super::{Icon, Ui, widgets};

#[derive(Default)]
pub struct GoToLine {
    open: bool,
    focus: bool,
    query: String,
    /// Where the editor should put the caret next: line and column, both from 0.
    cursor: Option<(usize, usize)>,
}

impl GoToLine {
    pub fn show(&mut self) {
        self.open = true;
        self.focus = true;
        self.query.clear();
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// An outline result uses the same folded/virtual caret path as Go to Line.
    pub(super) fn reveal(&mut self, line: usize) {
        self.open = false;
        self.cursor = Some((line, 0));
    }

    pub(super) fn refine_target(&mut self, line: usize, column: usize) {
        if let Some((target, col)) = &mut self.cursor && *target == line {
            *col = column;
        }
    }

    /// The caret position asked for, once.
    pub fn take_cursor(&mut self) -> Option<(usize, usize)> {
        self.cursor.take()
    }

    /// The field, while open. Enter goes to the line typed in a text of `lines` lines, closing
    /// the field; Escape closes it. Returns the line to scroll to.
    pub fn bar(&mut self, ui: &mut Ui, lines: usize) -> Option<usize> {
        if !self.open {
            return None;
        }
        let mut target = None;
        ui.horizontal(|ui| {
            ui.add_space(crate::app::theme::space::SM);
            let response = crate::app::widgets::field_with_id(ui, ui.scope_id().with("go_to_line"), &mut self.query, &tr!("diff-go-to-line-hint", lines = lines), 180.0, crate::app::theme::size::CONTROL_SM, crate::app::theme::text::SMALL);
            if let Some((at, _)) = self.query.char_indices().nth(24) {
                self.query.truncate(at);
            }
            if std::mem::take(&mut self.focus) {
                response.request_focus();
            }
            let place = parse(&self.query, lines);
            if !self.query.trim().is_empty() && place.is_none() {
                ui.label(tr!("diff-enter-a-line-from-1-to", lines = lines));
            }
            let (enter, escape) = ui.input(|input| (input.key_pressed(egui::Key::Enter), input.key_pressed(egui::Key::Escape)));
            let typing = response.has_focus() || response.lost_focus();
            if typing && enter && let Some(place) = place {
                // The editor takes the keyboard this frame and must not type the Enter.
                ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                self.cursor = Some(place);
                self.open = false;
                target = Some(place.0);
            } else if typing && enter {
                // Keep the field for a correction, as Find does.
                response.request_focus();
            } else if typing && escape || widgets::icon_button(ui, Icon::X, 14.0, tr!("diff-close-go-to-line")).clicked() {
                self.open = false;
            }
        });
        target
    }
}

/// A line, or a line and column, written `12`, `12:5` or `12,5` and counted from 1, as a line
/// and column counted from 0. The line must be one of `lines`; a column past the end of its line
/// is taken as the end.
pub fn parse(query: &str, lines: usize) -> Option<(usize, usize)> {
    let query = query.trim();
    let (line, column) = match query.split_once([':', ',']) {
        Some((line, column)) => (line.trim(), Some(column.trim())),
        None => (query, None),
    };
    let line: usize = line.parse().ok()?;
    let column: usize = match column {
        Some(column) => column.parse().ok()?,
        None => 1,
    };
    (1..=lines.max(1)).contains(&line).then(|| (line - 1, column.saturating_sub(1)))
}

/// Lines in `text` as the editor shows them: a final line break starts one more, empty line.
pub fn line_count(text: &str) -> usize {
    text.bytes().filter(|&byte| byte == b'\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_and_columns_read_from_one() {
        assert_eq!(parse("12", 20), Some((11, 0)));
        assert_eq!(parse(" 3:7 ", 20), Some((2, 6)));
        assert_eq!(parse("3,7", 20), Some((2, 6)));
        assert_eq!(parse("3:0", 20), Some((2, 0)), "column 0 is the start of the line");
        assert_eq!(parse("20", 20), Some((19, 0)));
        for wrong in ["", "0", "21", "-1", "a", "3:x", "3:-2", "1.5"] {
            assert_eq!(parse(wrong, 20), None, "{wrong:?}");
        }
        assert_eq!(line_count("a\nb"), 2);
        assert_eq!(line_count("a\nb\n"), 3);
        assert_eq!(line_count(""), 1);
    }
}

#[test]
fn outline_column_only_refines_the_requested_line() {
    let mut jump = GoToLine::default();
    jump.reveal(3);
    jump.refine_target(2, 8);
    assert_eq!(jump.take_cursor(), Some((3, 0)));
    jump.reveal(3);
    jump.refine_target(3, 8);
    assert_eq!(jump.take_cursor(), Some((3, 8)));
    assert_eq!(jump.take_cursor(), None);
}
