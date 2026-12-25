//! Indent guides and whitespace marks over the file editor's text, painted from its layout for
//! the visible rows only.

use egui::epaint::text::Galley;
use egui::{Color32, Painter, Pos2, Stroke, pos2};
use std::ops::Range;

/// How far above and below the visible rows a blank line looks for the code around it.
const NEIGHBOR_ROWS: usize = 400;

/// Which whitespace gets a mark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whitespace {
    #[default]
    None,
    /// At the start and end of lines.
    Boundary,
    All,
}

impl Whitespace {
    pub fn from_setting(value: &str) -> Self {
        match value {
            "boundary" => Self::Boundary,
            "all" => Self::All,
            _ => Self::None,
        }
    }
}

pub struct Aids {
    pub guides: bool,
    pub whitespace: Whitespace,
    /// Columns one level of indentation takes.
    pub tab: usize,
    pub color: Color32,
}

/// Paint the aids for `rows` of `galley`, laid out at `origin`.
pub fn paint(painter: &Painter, galley: &Galley, origin: Pos2, rows: Range<usize>, aids: &Aids) {
    let rows = rows.start.min(galley.rows.len())..rows.end.min(galley.rows.len());
    if rows.is_empty() || aids.tab == 0 {
        return;
    }
    if aids.guides {
        paint_guides(painter, galley, origin, rows.clone(), aids);
    }
    if aids.whitespace != Whitespace::None {
        paint_whitespace(painter, galley, origin, rows, aids);
    }
}

/// The rows of the logical line (text up to a line break) that `row` is part of.
fn line_rows(galley: &Galley, row: usize) -> Range<usize> {
    let mut start = row;
    while start > 0 && !galley.rows[start - 1].ends_with_newline {
        start -= 1;
    }
    let mut end = row;
    while end + 1 < galley.rows.len() && !galley.rows[end].ends_with_newline {
        end += 1;
    }
    start..end + 1
}

/// Where each indentation level of the line starting at `row` begins, or `None` for a blank line.
fn levels(galley: &Galley, rows: Range<usize>, tab: usize) -> Option<Vec<f32>> {
    let glyphs = || {
        rows.clone()
            .flat_map(|row| galley.rows[row].row.glyphs.iter().map(move |glyph| (row, glyph)))
    };
    if glyphs().all(|(_, glyph)| glyph.chr.is_whitespace()) {
        return None;
    }
    let mut starts = Vec::new();
    let mut column = 0;
    for (row, glyph) in glyphs() {
        let x = galley.rows[row].pos.x + glyph.pos.x;
        match glyph.chr {
            ' ' => {
                if column % tab == 0 {
                    starts.push(x);
                }
                column += 1;
            }
            '\t' => {
                if column % tab == 0 {
                    starts.push(x);
                }
                column = (column / tab + 1) * tab;
            }
            _ => break,
        }
    }
    Some(starts)
}

/// The levels of the nearest line with text from `row` towards `step`, within reach.
fn nearest(galley: &Galley, mut row: usize, up: bool, tab: usize) -> Option<Vec<f32>> {
    for _ in 0..NEIGHBOR_ROWS {
        let rows = line_rows(galley, row);
        if let Some(levels) = levels(galley, rows.clone(), tab) {
            return Some(levels);
        }
        row = if up {
            rows.start.checked_sub(1)?
        } else {
            (rows.end < galley.rows.len()).then_some(rows.end)?
        };
    }
    None
}

fn paint_guides(painter: &Painter, galley: &Galley, origin: Pos2, rows: Range<usize>, aids: &Aids) {
    let stroke = Stroke::new(1.0, aids.color);
    let mut row = line_rows(galley, rows.start).start;
    let mut blank_run: Option<Vec<f32>> = None;
    while row < rows.end {
        let line = line_rows(galley, row);
        let starts = if let Some(starts) = levels(galley, line.clone(), aids.tab) {
            blank_run = None;
            starts
        } else {
            blank_run
                .get_or_insert_with(|| {
                    // A blank line continues the guides both lines around it share.
                    let above = line.start.checked_sub(1).and_then(|row| nearest(galley, row, true, aids.tab));
                    let below = (line.end < galley.rows.len())
                        .then(|| nearest(galley, line.end, false, aids.tab))
                        .flatten();
                    match (above, below) {
                        (Some(above), Some(below)) => {
                            let shared = above.len().min(below.len());
                            above.into_iter().take(shared).collect()
                        }
                        _ => Vec::new(),
                    }
                })
                .clone()
        };
        if !starts.is_empty() {
            let top = origin.y + galley.rows[line.start].rect().min.y;
            let bottom = origin.y + galley.rows[line.end - 1].rect().max.y;
            for x in starts {
                let x = (origin.x + x).round() + 0.5;
                painter.line_segment([pos2(x, top), pos2(x, bottom)], stroke);
            }
        }
        row = line.end;
    }
}

fn paint_whitespace(painter: &Painter, galley: &Galley, origin: Pos2, rows: Range<usize>, aids: &Aids) {
    let mut until = 0;
    let (mut first, mut last) = (None, None);
    for row in rows {
        let placed = &galley.rows[row];
        let glyphs = &placed.row.glyphs;
        if aids.whitespace == Whitespace::Boundary && row >= until {
            let line = line_rows(galley, row);
            until = line.end;
            let mut text = line.flat_map(|r| {
                galley.rows[r]
                    .row
                    .glyphs
                    .iter()
                    .enumerate()
                    .filter(|(_, g)| !g.chr.is_whitespace())
                    .map(move |(i, _)| (r, i))
            });
            first = text.next();
            last = text.next_back().or(first);
        }
        let marked = |index: usize| first.is_none_or(|start| (row, index) < start) || last.is_some_and(|end| (row, index) > end);
        let rect = placed.rect();
        let y = origin.y + (rect.min.y + rect.max.y) / 2.0;
        for (index, glyph) in glyphs.iter().enumerate() {
            if !matches!(glyph.chr, ' ' | '\t') || !marked(index) {
                continue;
            }
            let left = origin.x + placed.pos.x + glyph.pos.x;
            if glyph.chr == ' ' {
                painter.circle_filled(pos2(left + glyph.advance_width / 2.0, y), 1.0, aids.color);
            } else {
                let (from, to) = (left + 2.0, left + glyph.advance_width.max(6.0) - 2.0);
                let stroke = Stroke::new(1.0, aids.color);
                painter.line_segment([pos2(from, y), pos2(to, y)], stroke);
                painter.line_segment([pos2(to - 3.0, y - 3.0), pos2(to, y)], stroke);
                painter.line_segment([pos2(to - 3.0, y + 3.0), pos2(to, y)], stroke);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(text: &str) -> std::sync::Arc<Galley> {
        let ctx = egui::Context::default();
        let mut galley = None;
        let mut output = ctx.run_ui(Default::default(), |ui| {
            galley = Some(ui.fonts_mut(|fonts| fonts.layout_no_wrap(text.to_owned(), egui::FontId::monospace(crate::app::theme::text::CODE), Color32::WHITE)));
        });
        output.textures_delta.clear();
        galley.unwrap()
    }

    #[test]
    fn indentation_levels_start_at_each_tab_stop() {
        let galley = layout("fn f() {\n    if x {\n        y();\n\n    }\n\t\tz;\n  \n}");
        let fifth = galley.rows[2].row.glyphs[4].pos.x;
        let at = |row| levels(&galley, line_rows(&galley, row), 4);
        assert_eq!(at(0), Some(vec![]));
        assert_eq!(at(1), Some(vec![0.0]));
        assert_eq!(at(2), Some(vec![0.0, fifth]), "levels start at columns 0 and 4");
        assert!(fifth > 0.0);
        assert_eq!(at(3), None, "a blank line has no levels of its own");
        assert_eq!(at(5).map(|levels| levels.len()), Some(2), "a tab is one level");
        assert_eq!(at(6), None, "spaces only is blank");
        assert_eq!(nearest(&galley, 3, true, 4).map(|levels| levels.len()), Some(2));
        assert_eq!(nearest(&galley, 3, false, 4).map(|levels| levels.len()), Some(1));
    }

    #[test]
    fn painting_stays_in_the_visible_rows() {
        let text: String = (0..2000).map(|n| format!("    line {n}  \n")).collect();
        let galley = layout(&text);
        let ctx = egui::Context::default();
        let painter = Painter::new(ctx, egui::LayerId::background(), egui::Rect::EVERYTHING);
        let aids = Aids {
            guides: true,
            whitespace: Whitespace::All,
            tab: 4,
            color: Color32::GRAY,
        };
        paint(&painter, &galley, Pos2::ZERO, 100..140, &aids);
        paint(&painter, &galley, Pos2::ZERO, 1990..5000, &aids);
        assert_eq!(Whitespace::from_setting("boundary"), Whitespace::Boundary);
        assert_eq!(Whitespace::from_setting("nonsense"), Whitespace::None);
    }
}
