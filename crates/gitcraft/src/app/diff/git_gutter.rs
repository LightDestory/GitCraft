//! Mark exact Git hunks in two lanes. Staged hunks use index coordinates, so they
//! cross the worktree edits before they can be shown on a working file.
use super::{
    ACCENT, DiffLine, DiffLineKind, DiffOptions, DiffSource, DiffTarget, GOOD, HunkAction, Later,
    PatchOp, Ui, widgets::Tip,
};
use egui::{Id, Pos2, Rect, Sense, vec2};
use std::{collections::BTreeMap, sync::mpsc};

#[derive(Debug, PartialEq)]
struct Edit {
    old: usize,
    new: usize,
    removed: usize,
    added: usize,
    hunk: usize,
}

fn edits(lines: &[DiffLine]) -> Vec<Edit> {
    let mut changes = Vec::new();
    let mut offset = 0isize;
    for (hunk, body) in lines
        .split(|l| l.kind == DiffLineKind::Hunk)
        .skip(1)
        .enumerate()
    {
        for block in body.split(|l| l.kind == DiffLineKind::Context) {
            let removed = block
                .iter()
                .filter(|l| l.kind == DiffLineKind::Removed)
                .count();
            let added = block
                .iter()
                .filter(|l| l.kind == DiffLineKind::Added)
                .count();
            if added == 0 && removed == 0 {
                continue;
            }
            let old = block
                .iter()
                .find_map(|l| l.old_no)
                .map(|n| n.saturating_sub(1));
            let new = block
                .iter()
                .find_map(|l| l.new_no)
                .map(|n| n.saturating_sub(1));
            let change = match (old, new) {
                (Some(old), Some(new)) => (old, new),
                (Some(old), None) => (old, old.saturating_add_signed(offset)),
                (None, Some(new)) => (new.saturating_add_signed(-offset), new),
                (None, None) => continue,
            };
            changes.push(Edit {
                old: change.0,
                new: change.1,
                removed,
                added,
                hunk,
            });
            offset += added as isize - removed as isize;
        }
    }
    changes
}

/// Deletions use the nearest surviving line. A replacement retains its relative row
/// up to the last row of the replacement.
fn working_row(changes: &[Edit], index: usize) -> usize {
    let end = changes.partition_point(|change| change.old <= index);
    let Some(edit) = changes[..end].last() else {
        return index;
    };
    let offset = index - edit.old;
    if offset < edit.removed {
        edit.new + offset.min(edit.added.saturating_sub(1))
    } else {
        edit.new + edit.added + (offset - edit.removed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Change {
    Added,
    Modified,
    Removed,
}

struct Marker {
    hunks: Vec<usize>,
    change: Change,
}

fn marks(changes: &[Edit], working: &[Edit], count: usize) -> BTreeMap<usize, Marker> {
    let mut rows = BTreeMap::new();
    for change in changes {
        for index in change.new..change.new + change.added.max(1) {
            let row = working_row(working, index).min(count.saturating_sub(1));
            let kind = if change.added == 0 {
                Change::Removed
            } else if index - change.new < change.removed {
                Change::Modified
            } else {
                Change::Added
            };
            let marker = rows.entry(row).or_insert_with(|| Marker { hunks: Vec::new(), change: kind });
            if marker.change != kind {
                marker.change = Change::Modified;
            }
            let hunks = &mut marker.hunks;
            if hunks.last() != Some(&change.hunk) {
                hunks.push(change.hunk);
            }
        }
    }
    rows
}

#[derive(Default)]
pub struct GitGutter {
    key: Option<(u64, DiffOptions, bool)>,
    count: usize,
    working: Vec<Edit>,
    rows: [BTreeMap<usize, Marker>; 2],
    staged: Option<Vec<DiffLine>>,
    pending: Option<mpsc::Receiver<Vec<DiffLine>>>,
    action: Option<(HunkAction, usize)>,
    untracked: bool,
}

impl GitGutter {
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        ui: &Ui,
        generation: u64,
        options: DiffOptions,
        repo: &str,
        target: &DiffTarget,
        mixed: bool,
        lines: &[DiffLine],
        text: &str,
    ) {
        let key = (generation, options, mixed);
        if self.key != Some(key) {
            *self = Self {
                key: Some(key),
                count: text.lines().count(),
                untracked: target.untracked,
                ..Default::default()
            };
            if target.source == DiffSource::Staged {
                self.rows[0] = marks(&edits(lines), &[], self.count);
            } else {
                self.working = edits(lines);
                self.rows[1] = marks(&self.working, &[], self.count);
                if mixed {
                    let (tx, rx) = mpsc::channel();
                    self.pending = Some(rx);
                    let (repo, file, ctx) =
                        (repo.to_owned(), target.file.clone(), ui.ctx().clone());
                    std::thread::spawn(move || {
                        let staged = gitcraft_core::git::file_diff_with(
                            std::path::Path::new(&repo),
                            &DiffSource::Staged,
                            &file,
                            false,
                            None,
                            &options,
                        );
                        if tx.send(staged).is_ok() {
                            ctx.request_repaint();
                        }
                    });
                }
            }
        }
        if let Some(rx) = &self.pending
            && let Ok(staged) = rx.try_recv()
        {
            self.pending = None;
            if !staged.iter().any(|l| l.kind == DiffLineKind::Limit) {
                self.rows[0] = marks(&edits(&staged), &self.working, self.count);
                self.staged = Some(staged);
            }
        }
    }

    /// Only query the visible minimap rows. The gutter already mapped staged rows
    /// through worktree edits, including any deletions anchored to a surviving row.
    pub(super) fn changes(&self, line: usize) -> [Option<Change>; 2] {
        self.rows.each_ref().map(|rows| rows.get(&line).map(|mark| mark.change))
    }

    pub fn width(&self) -> f32 {
        if self.key.is_some() { 20.0 } else { 0.0 }
    }

    pub fn paint(&mut self, ui: &mut Ui, id: Id, line: usize, at: Pos2, height: f32) {
        for (lane, rows) in self.rows.iter().enumerate() {
            let Some(Marker { hunks, .. }) = rows.get(&line) else {
                continue;
            };
            let area = Rect::from_min_size(at + vec2(10.0 * lane as f32, 0.0), vec2(10.0, height));
            let staged = lane == 0;
            let color = if staged { GOOD } else { ACCENT };
            ui.painter()
                .rect_filled(area.shrink2(vec2(2.0, 0.0)), 0, color);
            let hint = if staged {
                tr!("diff-gutter-staged")
            } else {
                tr!("diff-gutter-unstaged")
            };
            let response = ui
                .interact(
                    area,
                    id.with(("git_gutter", self.key, line, lane)),
                    Sense::click(),
                )
                .tip(hint);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, hint));
            crate::app::widgets::focus_ring(ui, &response, area, egui::CornerRadius::same(crate::app::theme::radius::SM));
            response.context_menu(|ui| {
                for &hunk in hunks {
                    ui.label(tr!("diff-gutter-hunk", number = hunk + 1));
                    let (label, op) = if staged {
                        (tr!("diff-unstage-hunk"), PatchOp::Unstage)
                    } else {
                        (tr!("diff-stage-hunk"), PatchOp::Stage)
                    };
                    if ui.button(label).clicked() {
                        self.action = Some((HunkAction::Patch(op), hunk));
                        ui.close();
                    }
                    if !staged {
                        if !self.untracked && ui.button(tr!("diff-stash-hunk")).clicked() {
                            self.action = Some((HunkAction::Stash, hunk));
                            ui.close();
                        }
                        ui.separator();
                        if ui
                            .button(
                                egui::RichText::new(tr!("diff-discard-hunk")).color(super::REMOVED),
                            )
                            .clicked()
                        {
                            self.action = Some((HunkAction::Patch(PatchOp::Discard), hunk));
                            ui.close();
                        }
                    }
                }
            });
        }
    }

    pub fn dispatch(
        &mut self,
        tab: u64,
        target: &DiffTarget,
        lines: &[DiffLine],
        later: &mut Vec<Later>,
    ) {
        let Some((action, hunk)) = self.action.take() else {
            return;
        };
        let Some((_, options, _)) = self.key else {
            return;
        };
        let expected = if action == HunkAction::Patch(PatchOp::Unstage)
            && target.source == DiffSource::Unstaged
        {
            let Some(staged) = &self.staged else { return };
            staged.as_slice()
        } else {
            lines
        };
        later.push(Box::new(super::hunk_action(
            tab,
            target,
            options,
            action,
            hunk,
            None,
            expected.to_vec(),
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gitcraft_core::git::parse_diff;

    #[test]
    fn staged_rows_cross_insertions_deletions_and_replacements() {
        let working = edits(&parse_diff(
            "@@ -1,4 +1,5 @@\n+a\n+b\n 1\n-2\n 3\n-4\n+four\n",
        ));
        assert_eq!(
            (0..5).map(|i| working_row(&working, i)).collect::<Vec<_>>(),
            [2, 3, 3, 4, 5]
        );
        let staged = edits(&parse_diff(
            "@@ -1,2 +1,2 @@\n-old\n+1\n 2\n@@ -4 +4 @@\n-old\n+4\n",
        ));
        let mapped = marks(&staged, &working, 5);
        let gutter = GitGutter {
            rows: [mapped, marks(&working, &[], 5)],
            ..Default::default()
        };
        use Change::*;
        assert_eq!(gutter.changes(0), [None, Some(Added)]);
        assert_eq!(gutter.changes(2), [Some(Modified), None]);
        assert_eq!(gutter.changes(3), [None, Some(Removed)]);
        assert_eq!(gutter.changes(4), [Some(Modified), Some(Modified)]);
        let mapped = &gutter.rows[0];
        assert_eq!(mapped[&2].hunks, [0]);
        assert_eq!(mapped[&4].hunks, [1]);
        assert_eq!(marks(&working, &[], 5)[&4].hunks, [0]);
    }

    #[test]
    fn checked_gutter_patches_preserve_the_other_hunk_and_reject_a_stale_read() {
        use gitcraft_core::{files::apply_part_checked, git};
        let repo = tempfile::tempdir().unwrap();
        let dir = repo.path();
        let run = |args: &[&str]| {
            let out = git::run(dir, args);
            assert!(out.ok, "{args:?} {}", out.message());
            out.stdout
        };
        run(&["init", "-q"]);
        let path = dir.join("example.txt");
        let base = (0..40).map(|n| format!("row {n}\n")).collect::<String>();
        std::fs::write(&path, &base).unwrap();
        run(&["add", "example.txt"]);
        run(&[
            "-c",
            "user.name=Tester",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "-qm",
            "initial",
        ]);
        let index = base.replace("row 20\n", "staged\n");
        std::fs::write(&path, &index).unwrap();
        run(&["add", "example.txt"]);
        let working = format!("added\n{}", index.replace("row 38\n", "later\n"));
        std::fs::write(&path, &working).unwrap();
        let options = DiffOptions::default();
        let read = |src| git::file_diff_with(dir, &src, "example.txt", false, None, &options);
        let apply = |op, hunk, expected: &[DiffLine]| {
            apply_part_checked(
                dir,
                "example.txt",
                false,
                op,
                hunk,
                None,
                expected,
                &options,
            )
        };
        let unstaged = read(DiffSource::Unstaged);
        let staged = read(DiffSource::Staged);
        let rows = marks(&edits(&staged), &edits(&unstaged), 41);
        apply(PatchOp::Unstage, rows[&21].hunks[0], &staged).unwrap();
        assert_eq!(run(&["show", ":example.txt"]), base);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), working);
        assert!(apply(PatchOp::Stage, 0, &unstaged).is_err());
        let fresh = read(DiffSource::Unstaged);
        let rows = marks(&edits(&fresh), &[], 41);
        apply(PatchOp::Stage, rows[&39].hunks[0], &fresh).unwrap();
        assert_eq!(
            run(&["show", ":example.txt"]),
            base.replace("row 38\n", "later\n")
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), working);
    }

    #[test]
    fn headless_gutter_menu_picks_the_hunk_for_the_clicked_lane() {
        use egui::{Event, Modifiers, PointerButton, RawInput, pos2};
        for (lane, label, op) in [
            (0, tr!("diff-unstage-hunk"), PatchOp::Unstage),
            (1, tr!("diff-stage-hunk"), PatchOp::Stage),
            (1, tr!("diff-discard-hunk"), PatchOp::Discard),
        ] {
            let ctx = egui::Context::default();
            let mut gutter = GitGutter::default();
            gutter.rows[0].insert(7, Marker { hunks: vec![2], change: Change::Modified });
            gutter.rows[1].insert(7, Marker { hunks: vec![4], change: Change::Modified });
            let render = |gutter: &mut GitGutter, events| {
                let mut output = ctx.run_ui(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(500.0, 400.0))),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        gutter.paint(ui, Id::NULL.with("git"), 7, pos2(20.0, 20.0), 20.0);
                    },
                );
                output.textures_delta.clear();
                output
                    .shapes
                    .into_iter()
                    .find_map(|shape| match shape.shape {
                        egui::Shape::Text(text) if text.galley.text() == &*label => {
                            Some(text.visual_bounding_rect().center())
                        }
                        _ => None,
                    })
            };
            let click = |pos, button| {
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button,
                        pressed: true,
                        modifiers: Modifiers::NONE,
                    },
                    Event::PointerButton {
                        pos,
                        button,
                        pressed: false,
                        modifiers: Modifiers::NONE,
                    },
                ]
            };
            render(&mut gutter, vec![]);
            render(
                &mut gutter,
                click(
                    pos2(25.0 + lane as f32 * 10.0, 30.0),
                    PointerButton::Secondary,
                ),
            );
            let item = render(&mut gutter, vec![]).expect("action on the clicked marker");
            render(&mut gutter, click(item, PointerButton::Primary));
            assert_eq!(
                gutter.action,
                Some((HunkAction::Patch(op), if lane == 0 { 2 } else { 4 }))
            );
        }
    }

    #[test]
    fn deleted_tail_anchors_to_existing_row_and_preserves_hunk_number() {
        let diff = edits(&parse_diff(
            "@@ -1 +1 @@\n-one\n+1\n@@ -8,2 +8 @@\n 8\n-9\n\\ No newline at end of file",
        ));
        assert_eq!(marks(&diff, &[], 8)[&7].hunks, [1]);
        assert_eq!(working_row(&diff, 9), 8);
    }
}
