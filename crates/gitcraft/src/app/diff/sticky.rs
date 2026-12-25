//! Sticky scroll: while a block runs past the top of the file editor, its first line stays there,
//! so the function or section being read is always named. Click a sticky line to go to it.
//!
//! The blocks are the fold regions, and each sticky line is the editor's own laid-out row, so
//! nothing is laid out again.

use super::folding::{Folds, Line};
use crate::app::theme::p;
use egui::epaint::text::Galley;
use egui::{Align2, FontId, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use std::sync::Arc;

/// The most lines that stay at the top, as in VS Code.
const MAX_LINES: usize = 5;

pub(super) struct View<'a> {
    pub galley: &'a Arc<Galley>,
    pub galley_pos: Pos2,
    /// The visible part of the editor.
    pub clip: Rect,
    pub gutter: Rect,
    pub lines: &'a [Line],
    /// The first character of each galley row, when rows aren't lines (word wrap or folds).
    pub row_starts: Option<&'a [usize]>,
    pub font: &'a FontId,
    pub numbers: bool,
    pub id: egui::Id,
}

impl View<'_> {
    /// The shown line that galley `row` is part of.
    fn line_of_row(&self, row: usize) -> usize {
        match self.row_starts {
            None => row,
            Some(starts) => self.lines.partition_point(|line| line.start <= starts[row]).saturating_sub(1),
        }
    }

    /// The first galley row of shown line `line`.
    fn row_of_line(&self, line: usize) -> usize {
        match self.row_starts {
            None => line,
            Some(starts) => starts.partition_point(|&start| start <= self.lines[line].start).saturating_sub(1),
        }
    }

    /// The shown line at height `y` on screen.
    fn line_at(&self, y: f32) -> Option<usize> {
        let rows = &self.galley.rows;
        let row = rows.partition_point(|row| row.max_y() + self.galley_pos.y <= y);
        (row < rows.len()).then(|| self.line_of_row(row))
    }

    /// The shown line of document line `original`, if it is shown.
    fn shown(&self, original: usize) -> Option<usize> {
        let at = self.lines.partition_point(|line| line.original < original);
        // Removed lines shown before a line share its number.
        self.lines[at..]
            .iter()
            .take_while(|line| line.original == original)
            .position(|line| line.removed.is_none())
            .map(|n| at + n)
    }
}

/// The document lines that stay at the top: the headers of the blocks around the first line below
/// them, outermost first.
fn headers(folds: &mut Folds, view: &View<'_>, height: f32) -> Vec<usize> {
    let max = MAX_LINES.min((view.clip.height() / height / 3.0) as usize);
    let mut shown: Vec<usize> = Vec::new();
    // The sticky lines cover the top of the editor, so the block that counts is the one around
    // the first line below them.
    for _ in 0..=max {
        let Some(top) = view.line_at(view.clip.top() + shown.len() as f32 * height) else {
            return Vec::new();
        };
        let found = folds.enclosing(view.lines[top].original);
        let next = &found[found.len().saturating_sub(max)..];
        if shown == next { break; }
        shown = next.to_vec();
    }
    shown
}

/// Paint the sticky lines over the top of the editor. Returns the document line clicked.
pub(super) fn show(ui: &Ui, folds: &mut Folds, view: View<'_>) -> (Option<usize>, f32) {
    let height = super::editor_view::editor_line_height(view.font);
    let shown = headers(folds, &view, height);
    if shown.is_empty() {
        return (None, 0.0);
    }
    let c = p();
    let painter = ui.painter().with_clip_rect(view.clip);
    let band = Rect::from_min_size(view.clip.min, vec2(view.clip.width(), shown.len() as f32 * height));
    painter.rect_filled(band, 0.0, c.app);
    painter.hline(band.x_range(), band.bottom() - 0.5, Stroke::new(1.0, c.line));
    let template = ui.fonts_mut(|fonts| fonts.layout_no_wrap(String::new(), view.font.clone(), c.fg));
    let mut clicked = None;
    for (k, &header) in shown.iter().enumerate() {
        let slot = Rect::from_min_size(pos2(band.left(), band.top() + k as f32 * height), vec2(band.width(), height));
        let response = ui.interact(slot, view.id.with(("sticky", k)), Sense::click_and_drag());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("diff-go-to-sticky-line", line = header + 1)));
        if response.hovered() {
            painter.rect_filled(slot, 0.0, c.hoverrow);
        }
        if view.numbers {
            painter.text(pos2(view.gutter.right() - 2.0, slot.center().y), Align2::RIGHT_CENTER, (header + 1).to_string(), view.font.clone(), c.white(0.33));
        }
        if let Some(line) = view.shown(header) {
            painter.galley(pos2(view.galley_pos.x, slot.top()), row_galley(&template, view.galley, view.row_of_line(line)), c.fg);
        }
        if response.clicked() {
            clicked = Some(header);
        }
    }
    (clicked, band.height())
}

/// A galley of `source`'s row `row` alone, at the top, sharing its laid-out glyphs.
fn row_galley(template: &Galley, source: &Galley, row: usize) -> Arc<Galley> {
    let mut placed = source.rows[row].clone();
    placed.pos.y = 0.0;
    let mut galley = template.clone();
    galley.job = source.job.clone();
    galley.rect = Rect::from_min_size(Pos2::ZERO, vec2(placed.pos.x + placed.row.size.x, placed.row.size.y));
    galley.mesh_bounds = placed.row.visuals.mesh_bounds.translate(placed.pos.to_vec2());
    galley.num_vertices = placed.row.visuals.mesh.vertices.len();
    galley.num_indices = placed.row.visuals.mesh.indices.len();
    galley.pixels_per_point = source.pixels_per_point;
    galley.elided = false;
    galley.rows = vec![placed];
    Arc::new(galley)
}
