use super::{ACCENT, Color32, Icon, Ui, widgets};
use crate::app::widgets::Tip;
use regex::{Regex, RegexBuilder};
use std::ops::Range;
use std::sync::Arc;

/// Cut `text` to at most `max` characters, as a field's character limit would.
fn limit_chars(text: &mut String, max: usize) {
    if let Some((at, _)) = text.char_indices().nth(max) {
        text.truncate(at);
    }
}

#[derive(Default)]
pub struct FileFind {
    pub open: bool,
    focus: bool,
    query: String,
    pattern: Option<Regex>,
    case: bool,
    whole: bool,
    regex: bool,
    invalid: bool,
    replace: bool,
    replacement: String,
    resume: Option<usize>,
    revision: Option<(u64, Option<u64>)>,
    classification: Option<(super::Matching, bool)>,
    hit: Option<Match>,
    /// The last replacement was refused for being too large; shown beside the replacement controls.
    too_large: bool,
    /// The lines with a match, for the minimap, and the search they were found for.
    match_lines: Option<(MatchLinesKey, Arc<[usize]>)>,
}

type MatchLinesKey = ((u64, Option<u64>), String, bool);

/// The most matches the minimap marks, so a pattern matching everywhere stays fast.
const MAX_MARKED: usize = 100_000;

/// The largest document a replacement may produce.
const MAX_REPLACED: usize = 8 * 1024 * 1024;

#[derive(Debug, PartialEq)]
pub enum ReplaceError {
    /// There is no match, or replacing changes nothing.
    Nothing,
    /// The result would exceed [`MAX_REPLACED`].
    TooLarge,
}

pub struct Match {
    bytes: Range<usize>,
    pub line: usize,
    /// The part of each line the match covers: a match across line breaks marks every line it touches.
    spans: Vec<(usize, Range<usize>)>,
}

impl Match {
    pub fn mark(&self, line: usize, text: &str) -> Option<(Range<usize>, Color32)> {
        let (_, span) = self.spans.iter().find(|(row, _)| *row == line)?;
        let span = span.start..span.end.min(text.trim_end_matches(['\r', '\n']).len());
        (span.start < span.end && text.get(span.clone()).is_some()).then(|| (span, ACCENT.gamma_multiply(0.45)))
    }

    pub fn start(&self) -> usize {
        self.bytes.start
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }
}

impl FileFind {
    pub fn show(&mut self) {
        self.open = true;
        self.focus = true;
    }

    pub fn show_replace(&mut self) {
        self.show();
        self.replace = true;
    }

    pub fn source_changed(&mut self) {
        self.revision = None;
        self.resume = None;
    }

    pub fn replaced(&mut self, text: &str, at: usize) {
        self.hit = None;
        self.resume = Some(text.char_indices().nth(at).map_or(text.len(), |(byte, _)| byte));
    }

    pub fn hit(&self) -> Option<&Match> {
        self.open.then_some(self.hit.as_ref()).flatten()
    }

    /// The lines of `text` with a match, in order, while the find bar is open.
    pub fn match_lines(&mut self, text: &str, revision: (u64, Option<u64>)) -> Option<Arc<[usize]>> {
        let pattern = self.pattern.as_ref().filter(|_| self.open)?;
        let key = (revision, pattern.as_str().to_owned(), self.case);
        if let Some((cached, lines)) = &self.match_lines
            && *cached == key
        {
            return Some(lines.clone());
        }
        let mut lines: Vec<usize> = Vec::new();
        let (mut line, mut at) = (0, 0);
        for found in pattern.find_iter(text).take(MAX_MARKED) {
            line += text[at..found.start()].bytes().filter(|b| *b == b'\n').count();
            at = found.start();
            // A match can run over several lines (a regex with `\n`): each one has a match.
            // The newline a match ends with belongs to its own line: nothing of the match is on the next.
            let matched = &text[found.range()];
            let last = line
                + matched
                    .strip_suffix('\n')
                    .unwrap_or(matched)
                    .bytes()
                    .filter(|b| *b == b'\n')
                    .count();
            let first = lines.last().map_or(line, |&seen| (seen + 1).max(line));
            lines.extend((first..=last).take(MAX_MARKED.saturating_sub(lines.len())));
        }
        let lines: Arc<[usize]> = lines.into();
        self.match_lines = Some((key, lines.clone()));
        Some(lines)
    }

    fn update_query(&mut self) {
        self.invalid = false;
        self.pattern = if self.query.is_empty() {
            None
        } else {
            let source = if self.regex {
                self.query.clone()
            } else {
                regex::escape(&self.query)
            };
            let source = if self.whole { format!(r"\b(?:{source})\b") } else { source };
            let pattern = RegexBuilder::new(&source)
                .case_insensitive(!self.case)
                .size_limit(2 * 1024 * 1024)
                .build()
                .ok();
            self.invalid = pattern.is_none();
            pattern
        };
    }

    fn select(&mut self, text: &str, step: i32) {
        self.select_filtered(text, step, None);
    }

    fn select_filtered(&mut self, text: &str, step: i32, filter: Option<(&[bool], bool)>) {
        let found = self.pattern.as_ref().and_then(|pat| {
            if let Some((changes, wanted)) = filter {
                // Keep the full haystack for anchors and word boundaries. A rejected
                // multiline candidate may overlap a later, eligible occurrence.
                let (mut row, mut at, mut next) = (0, 0, Some(0));
                let mut first = None;
                let mut last = None;
                let mut previous = None;
                let mut accepted_end = None;
                while let Some(found) = next.and_then(|start| pat.find_at(text, start)) {
                    row += text.as_bytes()[at..found.start()].iter().filter(|&&b| b == b'\n').count();
                    at = found.start();
                    if changes.get(row) != Some(&wanted) {
                        // No occurrence starting on this line can qualify.
                        let Some(newline) = text[at..].find('\n') else { break };
                        next = Some(at + newline + 1);
                        continue;
                    }
                    let qualifies = found.as_str().strip_suffix('\n').unwrap_or(found.as_str())
                        .split('\n').enumerate().all(|(i, _)| changes.get(row + i) == Some(&wanted));
                    if !qualifies || found.is_empty() {
                        next = text[at..].chars().next().map(|ch| at + ch.len_utf8());
                        if !qualifies || accepted_end == Some(at) {
                            continue;
                        }
                    } else {
                        next = Some(found.end());
                    }
                    accepted_end = Some(found.end());
                    first.get_or_insert(found);
                    last = Some(found);
                    if step >= 0 && self.hit.as_ref().is_none_or(|hit| found.start() > hit.bytes.start) {
                        return Some(found);
                    }
                    if self.hit.as_ref().is_some_and(|hit| found.start() < hit.bytes.start) {
                        previous = Some(found);
                    }
                }
                return if step < 0 { previous.or(last) } else { first };
            }
            match (step, &self.hit) {
                (1, Some(hit)) => pat
                    .find_at(text, hit.bytes.end)
                    .filter(|next| next.range() != hit.bytes)
                    .or_else(|| pat.find_iter(text).find(|next| next.start() > hit.bytes.start))
                    .or_else(|| pat.find(text)),
                (-1, Some(hit)) => pat
                    .find_iter(text)
                    .take_while(|previous| previous.start() < hit.bytes.start)
                    .last()
                    .or_else(|| pat.find_iter(text).last()),
                (-1, None) => pat.find_iter(text).last(),
                _ => self.resume.take().and_then(|at| pat.find_at(text, at)).or_else(|| pat.find(text)),
            }
        });
        self.hit = found.map(|found| {
            let before = &text[..found.start()];
            let column = before.rsplit('\n').next().map_or(0, str::len);
            let line = before.bytes().filter(|b| *b == b'\n').count();
            // One span per line the match touches.
            let mut spans = Vec::new();
            let mut offset = column;
            for (row, piece) in found.as_str().split('\n').enumerate() {
                spans.push((line + row, offset..offset + piece.len()));
                offset = 0;
            }
            Match {
                bytes: found.range(),
                line,
                spans,
            }
        });
    }

    pub fn bar(&mut self, ui: &mut Ui, text: &str, revision: (u64, Option<u64>)) -> bool {
        self.filtered_bar(ui, text, revision, None, super::Matching::default())
    }

    // Matching options affect the line flags even when both file revisions are unchanged.
    fn set_classification(&mut self, classification: Option<(super::Matching, bool)>) {
        if self.classification != classification {
            self.classification = classification;
            self.source_changed();
        }
    }

    pub fn filtered_bar(&mut self, ui: &mut Ui, text: &str, revision: (u64, Option<u64>), filter: Option<(&[bool], bool)>, matching: super::Matching) -> bool {
        self.set_classification(filter.map(|(_, changed)| (matching, changed)));
        if !self.open {
            return false;
        }
        let mut reveal = false;
        ui.horizontal_wrapped(|ui| {
            ui.add_space(crate::app::theme::space::SM);
            ui.spacing_mut().interact_size.y = crate::app::theme::size::CONTROL_SM;
            let response = widgets::field(ui, &mut self.query, tr!("diff-find-in-file"), 180.0, crate::app::theme::size::CONTROL_SM, crate::app::theme::text::SMALL);
            limit_chars(&mut self.query, 512);
            if std::mem::take(&mut self.focus) {
                response.request_focus();
            }
            let enter = (response.has_focus() || response.lost_focus()) && ui.input(|input| input.key_pressed(egui::Key::Enter));
            let h = crate::app::theme::size::CONTROL_SM;
            let prev = widgets::button(ui, widgets::Kind::Default, None, tr!("diff-previous"), h, true)
                .tip(tr!("diff-previous-match-shift-enter"))
                .clicked();
            let next = widgets::button(ui, widgets::Kind::Default, None, tr!("diff-next"), h, true).tip(tr!("diff-next-match-enter")).clicked();
            let mut options_changed = false;
            for (on, label, tip) in [(&mut self.case, "Aa", tr!("diff-match-case")), (&mut self.whole, tr!("diff-word"), tr!("diff-match-whole-word")), (&mut self.regex, ".*", tr!("diff-use-regular-expression"))] {
                if widgets::toggle_chip(ui, *on, None, label, h).tip(tip).clicked() {
                    *on = !*on;
                    options_changed = true;
                }
            }
            if response.changed() || options_changed {
                self.resume = None;
                self.update_query();
            }
            let step = if prev || (enter && ui.input(|input| input.modifiers.shift)) {
                -1
            } else if next || enter {
                1
            } else {
                0
            };
            let changed = self.revision.replace(revision) != Some(revision) || response.changed() || options_changed;
            if changed || step != 0 {
                if changed {
                    self.hit = None;
                }
                let step = if changed { 0 } else { step };
                if filter.is_some() {
                    self.select_filtered(text, step, filter);
                } else {
                    self.select(text, step);
                }
                reveal = self.hit.is_some();
            }
            if self.invalid {
                ui.label(tr!("diff-invalid-regular-expression"));
            } else if self.hit.is_none() && !self.query.is_empty() {
                ui.label(tr!("diff-no-matches"));
            }
            if widgets::icon_button(ui, Icon::X, 14.0, tr!("diff-close-find")).clicked() {
                self.open = false;
            }
            if enter {
                response.request_focus();
            }
        });
        reveal && self.open
    }

    fn replace_text(&self, content: &str, all: bool) -> Result<(String, usize), ReplaceError> {
        let pattern = self.pattern.as_ref().ok_or(ReplaceError::Nothing)?;
        let first = self.hit.as_ref().ok_or(ReplaceError::Nothing)?;
        let matches: Box<dyn Iterator<Item = regex::Captures<'_>> + '_> = if all {
            Box::new(pattern.captures_iter(content))
        } else {
            Box::new(
                pattern
                    .captures_at(content, first.bytes.start)
                    .into_iter()
                    .filter(|caps| caps.get(0).is_some_and(|m| m.range() == first.bytes)),
            )
        };
        let mut result = String::with_capacity(content.len());
        let mut wrote = 0;
        let mut caret = first.bytes.start;
        for caps in matches {
            let hit = caps.get(0).ok_or(ReplaceError::Nothing)?;
            result.push_str(&content[wrote..hit.start()]);
            if self.regex {
                caps.expand(&self.replacement, &mut result);
            } else {
                result.push_str(&self.replacement);
            }
            if wrote == 0 || hit.start() == first.bytes.start {
                caret = result.len();
            }
            wrote = hit.end();
            if result.len() > MAX_REPLACED {
                return Err(ReplaceError::TooLarge);
            }
        }
        result.push_str(&content[wrote..]);
        // The unmatched rest counts too.
        if result.len() > MAX_REPLACED {
            return Err(ReplaceError::TooLarge);
        }
        let changed = result != content;
        let caret = result[..caret.min(result.len())].chars().count();
        if changed { Ok((result, caret)) } else { Err(ReplaceError::Nothing) }
    }

    pub fn replace_bar(&mut self, ui: &mut Ui, content: &str) -> Option<(String, usize)> {
        if !self.open {
            return None;
        }
        let mut result = None;
        ui.horizontal_wrapped(|ui| {
            ui.add_space(crate::app::theme::space::SM);
            let h = crate::app::theme::size::CONTROL_SM;
            if widgets::toggle_chip(ui, self.replace, None, tr!("diff-replace"), h).tip(tr!("diff-show-replacement-controls")).clicked() {
                self.replace = !self.replace;
            }
            if self.replace {
                widgets::field(ui, &mut self.replacement, tr!("diff-replace-with"), 180.0, h, crate::app::theme::text::SMALL);
                limit_chars(&mut self.replacement, 2048);
                let enabled = self.hit.is_some();
                let one = widgets::button(ui, widgets::Kind::Default, None, tr!("diff-replace-match"), h, enabled).clicked();
                let all = widgets::button(ui, widgets::Kind::Default, None, tr!("diff-replace-all"), h, enabled).clicked();
                if one || all {
                    match self.replace_text(content, all) {
                        Ok(replaced) => {
                            self.too_large = false;
                            result = Some(replaced);
                        }
                        Err(error) => self.too_large = error == ReplaceError::TooLarge,
                    }
                }
                if self.too_large {
                    ui.colored_label(crate::app::widgets::REMOVED, tr!("diff-the-result-would-be-larger-than"));
                }
            }
        });
        result
    }
}

#[cfg(test)]
#[test]
fn headless_find_replace_checks_whole_words_and_expands_regex_groups() {
    let mut find = FileFind {
        query: "undo".into(),
        whole: true,
        replacement: "$1".into(),
        ..Default::default()
    };
    find.update_query();
    find.select("Undo undoes undo", 0);
    assert_eq!(find.replace_text("Undo undoes undo", true).unwrap().0, "$1 undoes $1");
    find.regex = true;
    find.whole = false;
    find.query = r"(\p{L}+)-(\d+)".into();
    find.replacement = "$2/$1".into();
    find.update_query();
    find.select("π-12", 0);
    assert_eq!(find.replace_text("π-12", false).unwrap().0, "12/π");
}

#[cfg(test)]
#[test]
fn headless_file_find_tracks_unicode_and_wraps() {
    let text = "π Grüße [?]\r\nSecond GRÜẞE [?]";
    let mut find = FileFind {
        query: "grüße [?]".into(),
        ..Default::default()
    };
    find.update_query();
    find.select(text, 0);
    let first = find.hit.as_ref().unwrap();
    assert_eq!(first.line, 0);
    assert_eq!(&text[first.bytes.clone()], "Grüße [?]");
    assert!(first.mark(0, text.lines().next().unwrap()).is_some());
    find.select(text, -1);
    let last = find.hit.as_ref().unwrap();
    assert_eq!(last.line, 1);
    assert_eq!(&text[last.bytes.clone()], "GRÜẞE [?]");
    find.select(text, 1);
    assert_eq!(find.hit.unwrap().line, 0);
}

#[cfg(test)]
#[test]
fn headless_file_find_bar_accepts_text_and_enter() {
    let ctx = egui::Context::default();
    let mut find = FileFind::default();
    find.show();
    let text = "one match\nanother match";
    let mut draw = |events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                find.bar(ui, text, (1, None));
            },
        );
        output.textures_delta.clear();
        find.hit().map(|hit| hit.line)
    };
    assert_eq!(draw(vec![]), None);
    assert_eq!(draw(vec![egui::Event::Text("match".into())]), Some(0));
    assert_eq!(
        draw(vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]),
        Some(1)
    );
}

#[cfg(test)]
#[test]
fn match_lines_list_each_line_once_and_follow_the_search() {
    let text = "one fish\ntwo fish fish\nred\nblue fish";
    let mut find = FileFind {
        query: "fish".into(),
        ..Default::default()
    };
    find.update_query();
    assert_eq!(find.match_lines(text, (0, None)), None, "the bar is closed");
    find.open = true;
    assert_eq!(find.match_lines(text, (0, None)).as_deref(), Some(&[0, 1, 3][..]));
    find.query = "re".into();
    find.update_query();
    assert_eq!(find.match_lines(text, (0, None)).as_deref(), Some(&[2][..]));
    assert_eq!(find.match_lines("re\nre", (1, None)).as_deref(), Some(&[0, 1][..]));
}

#[test]
fn match_lines_include_every_line_a_multi_line_match_covers() {
    let text = "foo\nbar\nbaz\nfoo\nbar";
    let mut find = FileFind {
        query: r"foo\nbar".into(),
        regex: true,
        open: true,
        ..Default::default()
    };
    find.update_query();
    assert_eq!(find.match_lines(text, (0, None)).as_deref(), Some(&[0, 1, 3, 4][..]));
    // A match that ends with its line's newline stays on that line; one that goes on does not.
    find.query = r"foo\n".into();
    find.update_query();
    assert_eq!(find.match_lines("foo\nbar", (2, None)).as_deref(), Some(&[0][..]));
    find.query = r"foo\nb".into();
    find.update_query();
    assert_eq!(find.match_lines("foo\nbar", (3, None)).as_deref(), Some(&[0, 1][..]));
    // Matches that touch the same line list it once.
    find.query = r"a.*\n.*a".into();
    find.update_query();
    let lines = find.match_lines(text, (1, None)).unwrap();
    assert!(lines.windows(2).all(|pair| pair[0] < pair[1]), "{lines:?}");
}

#[test]
fn filtered_find_wraps_and_skips_mixed_matches() {
    let mut find = FileFind {
        query: "cat".into(),
        ..Default::default()
    };
    find.update_query();
    let text = "cat\ncat\ncat\ncat";
    for (step, expected) in [(0, 1), (1, 3), (1, 1), (-1, 3)] {
        find.select_filtered(text, step, Some((&[false, true, false, true], true)));
        assert_eq!(find.hit.as_ref().unwrap().line, expected);
    }
    find.query = r"cat\ncat".into();
    find.regex = true;
    find.update_query();
    find.select_filtered(text, 0, Some((&[false, true, false, true], false)));
    assert!(find.hit.is_none());
}

#[test]
fn filtered_find_only_invalidates_when_classification_changes() {
    let mut find = FileFind::default();
    let exact = super::Matching::default();
    let ignored = super::Matching { whitespace: gitcraft_core::git::Whitespace::All, ..exact };
    find.set_classification(Some((exact, true)));
    find.revision = Some((42, None));
    find.set_classification(Some((exact, true)));
    assert!(find.revision.is_some());
    find.set_classification(Some((ignored, true)));
    assert!(find.revision.is_none());
    find.revision = Some((42, None));
    find.set_classification(Some((exact, true)));
    assert!(find.revision.is_none());
}

#[test]
fn filtered_find_retries_overlapping_matches_after_rejection() {
    let mut find = FileFind { query: r"cat\ncat".into(), regex: true, ..Default::default() };
    let text = "cat\ncat\ncat\n";
    find.update_query();
    let filter = Some((&[false, true, true][..], true));
    for step in [0, 1, -1] {
        find.select_filtered(text, step, filter);
        assert_eq!(find.hit.as_ref().map(|m| m.bytes.clone()), Some(4..11));
    }
    find.query = r"\Acat".into();
    find.update_query();
    find.select_filtered(text, 0, filter);
    assert!(find.hit.is_none());
    find.query = r"(?m)^".into();
    find.update_query();
    find.select_filtered(text, -1, filter);
    assert_eq!(find.hit.as_ref().unwrap().bytes, 8..8);

    // A match starting on an eligible line can still cross an excluded line.
    // Retry on a UTF-8 character boundary within that same eligible line.
    find.query = r".cat\ncat|cat".into();
    find.update_query();
    find.hit = None;
    find.select_filtered("\u{3c0}cat\ncat", 0, Some((&[true, false], true)));
    assert_eq!(find.hit.unwrap().bytes, 2..5);
}
