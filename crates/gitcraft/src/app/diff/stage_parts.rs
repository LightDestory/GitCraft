//! Staging from the Inline and Split views. Rows picked there become Git's hunk and line
//! indexes, so the actions build the same patches as the Hunk view.

use super::{DiffLine, DiffSource, DiffTarget, Ui, textdiff::Comparison};
use gitcraft_core::files::PatchOp;
use gitcraft_core::git::DiffLineKind;
use std::ops::RangeInclusive;
use std::sync::Arc;

use super::HunkAction as PartOp;

/// A part action picked in a view: Git's hunk index and, for some lines, their indexes in it.
#[derive(Clone, PartialEq, Debug)]
pub struct PartRequest {
    pub op: PartOp,
    pub hunk: usize,
    pub lines: Option<Vec<usize>>,
}

pub struct PartMenu<'a> {
    pub target: &'a DiffTarget,
    pub request: Option<PartRequest>,
}

pub struct Pick {
    hunk: usize,
    lines: Vec<usize>,
}

/// Look up the clicked source line in Git's patch, without copying the diff or rebuilding
/// indexes during scrolling. Count every body line, including Git's no-newline markers.
pub fn pick(
    lines: &[DiffLine],
    cmp: &Comparison,
    split: bool,
    row: usize,
    side: usize,
    selected: Option<RangeInclusive<usize>>,
) -> Option<Arc<Pick>> {
    let numbers = if split {
        let pair = cmp.split.get(row)?;
        [pair.left, pair.right]
    } else {
        let pair = cmp.rows.get(row)?;
        [pair.old, pair.new]
    };
    // Inline has one selection across the pane. A click on the other version can still
    // target its hunk, but must never apply the previous version's selection.
    let (side, selected) = if !split && numbers[side].is_none() {
        (1 - side, None)
    } else {
        (side, selected)
    };
    let clicked = numbers[side]?;
    let number = |line: &DiffLine| [line.old_no, line.new_no][side].and_then(|n| n.checked_sub(1));
    let mut hunks = lines.split(|line| line.kind == DiffLineKind::Hunk).skip(1).enumerate();
    let (hunk, body) = hunks.find(|(_, body)| body.iter().any(|line| number(line) == Some(clicked)))?;
    let mut picked = Vec::new();
    if let Some(range) = selected.filter(|range| range.contains(&clicked)) {
        for (index, line) in body.iter().enumerate() {
            if matches!(line.kind, DiffLineKind::Added | DiffLineKind::Removed) && number(line).is_some_and(|n| range.contains(&n)) {
                picked.push(index);
            }
        }
        // A selection of context alone must not become a whole-hunk operation.
        if picked.is_empty() {
            return None;
        }
    }
    Some(Arc::new(Pick { hunk, lines: picked }))
}

impl PartMenu<'_> {
    pub fn show(&mut self, ui: &mut Ui, pick: &Pick) {
        let n = pick.lines.len();
        ui.separator();
        let mut item = |label: &str, op| {
            if ui.button(label).clicked() {
                self.request = Some(PartRequest {
                    op,
                    hunk: pick.hunk,
                    lines: (n > 0).then(|| pick.lines.clone()),
                });
                ui.close();
            }
        };
        match self.target.source {
            DiffSource::Unstaged => {
                let stage = if n > 0 {
                    tr!("diff-stage-lines", count = n)
                } else {
                    tr!("diff-stage-hunk").into()
                };
                item(&stage, PartOp::Patch(PatchOp::Stage));
                let discard = if n > 0 {
                    tr!("diff-discard-lines", count = n)
                } else {
                    tr!("diff-discard-hunk").into()
                };
                item(&discard, PartOp::Patch(PatchOp::Discard));
                if !self.target.untracked {
                    item(
                        if n > 0 {
                            tr!("diff-stash-selected-lines")
                        } else {
                            tr!("diff-stash-hunk")
                        },
                        PartOp::Stash,
                    );
                }
            }
            DiffSource::Staged => {
                let label = if n > 0 {
                    tr!("diff-unstage-lines", count = n)
                } else {
                    tr!("diff-unstage-hunk").into()
                };
                item(&label, PartOp::Patch(PatchOp::Unstage));
            }
            DiffSource::Commit(_) => {
                let label = if n > 0 {
                    tr!("diff-revert-lines-in-working-tree", count = n)
                } else {
                    tr!("diff-revert-hunk-in-working-tree").into()
                };
                item(&label, PartOp::Revert);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::textdiff;
    use gitcraft_core::git::parse_diff;

    #[test]
    fn selection_uses_only_the_clicked_hunk_and_highlighted_side() {
        let cmp = textdiff::compare("a\nb\nc\nd\ne\nf\ng\nh\n", "a\nB\nc\nd\ne\nf\nG\nh\n", false);
        let lines = parse_diff("@@ -1,3 +1,3 @@\n a\n-b\n+B\n c\n@@ -6,3 +6,3 @@\n f\n-g\n+G\n h\n");
        for split in [false, true] {
            let row = |n| {
                if split {
                    n
                } else {
                    cmp.rows.iter().position(|r| r.new == Some(n)).unwrap()
                }
            };
            let pick_at = |n, range| pick(&lines, &cmp, split, row(n), 1, range);
            let second = pick_at(6, Some(0..=7)).unwrap();
            assert_eq!((second.hunk, second.lines.as_slice()), (1, &[2][..]));
            assert!(pick_at(0, Some(0..=0)).is_none());
            assert!(pick_at(4, None).is_none());
            assert!(pick_at(1, None).unwrap().lines.is_empty());
            assert_eq!(pick(&lines, &cmp, split, 1, 0, Some(1..=1)).unwrap().lines, [1]);
        }
    }

    #[test]
    fn metadata_counts_toward_patch_indexes() {
        let cmp = textdiff::compare("before", "after", false);
        let lines = parse_diff("@@ -1 +1 @@\n-before\n\\ No newline at end of file\n+after\n\\ No newline at end of file\n");
        assert_eq!(pick(&lines, &cmp, true, 0, 1, Some(0..=0)).unwrap().lines, [2]);
    }

    #[test]
    fn headless_stage_parts_from_inline_and_split() {
        use super::super::{ComparisonSource, EditorPrefs, compare_view};
        use egui::{Event, FontId, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
        let old = "keep\n";
        let new = "keep\nadded text\nanother\n";
        let lines = parse_diff("@@ -1 +1,3 @@\n keep\n+added text\n+another\n");
        let cmp = textdiff::compare(old, new, false);
        let target = DiffTarget {
            file: "test.rs".into(),
            source: DiffSource::Unstaged,
            parent: None,
            untracked: false,
        };
        let prefs = EditorPrefs {
            font: FontId::monospace(crate::app::theme::text::CODE),
            tab: 4,
            hard_tabs: false,
            crlf: false,
            syntax: false,
            numbers: true,
            guides: false, whitespace: Default::default(), sticky: false, minimap: false,
        };
        for split in [false, true] {
            let ctx = egui::Context::default();
            let id = egui::Id::unique("part_menu");
            let mut menu = PartMenu {
                target: &target,
                request: None,
            };
            let mut run = |events| {
                let mut out = ctx.run_ui(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 460.0))),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        compare_view(
                            ui,
                            id,
                            (1, textdiff::Matching::default()),
                            None,
                            &cmp,
                            &prefs,
                            split,
                            false,
                            &(true, Vec::new(), Vec::new()),
                            ComparisonSource {
                                characters: false,
                                blame: None,
                                collapse: false,
                                texts: [old, new],
                                unicode: None,
                            },
                            false,
                            false,
                            &mut None,
                            None,
                            Some((&lines, &mut menu)),
                        )
                    },
                );
                out.textures_delta.clear();
                out.shapes
                    .into_iter()
                    .filter_map(|shape| match shape.shape {
                        egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.visual_bounding_rect().center())),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            };
            let find = |texts: Vec<(String, egui::Pos2)>, wanted: &str| {
                texts
                    .iter()
                    .find(|(text, _)| text == wanted)
                    .unwrap_or_else(|| panic!("missing {wanted} in {texts:?}"))
                    .1
            };
            let at = find(run(vec![]), "added text");
            let press = |pos, button, pressed| Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let from = at - vec2(20.0, 0.0);
            let to = find(run(vec![]), "another");
            run(vec![Event::PointerMoved(from), press(from, PointerButton::Primary, true)]);
            run(vec![Event::PointerMoved(to)]);
            run(vec![press(to, PointerButton::Primary, false)]);
            run(vec![Event::PointerMoved(at), press(at, PointerButton::Secondary, true)]);
            run(vec![press(at, PointerButton::Secondary, false)]);
            run(vec![]);
            let stage = find(run(vec![]), &tr!("diff-stage-lines", count = 2));
            run(vec![Event::PointerMoved(stage), press(stage, PointerButton::Primary, true)]);
            run(vec![press(stage, PointerButton::Primary, false)]);
            assert_eq!(
                menu.request,
                Some(PartRequest {
                    op: PartOp::Patch(PatchOp::Stage),
                    hunk: 0,
                    lines: Some(vec![1, 2])
                })
            );
        }
    }
}
