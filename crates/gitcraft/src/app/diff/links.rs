//! Web addresses in the file editor: with Ctrl (Cmd on macOS) held, the one under the pointer is
//! underlined and a click opens it. Only the text around the pointer is read, so long lines and
//! large files cost no more than short ones.

use egui::{Galley, Pos2, Rect, pos2};
use std::ops::Range;

/// How far from the pointer, in characters, a link is looked for each way.
const REACH: usize = 2048;

/// Characters that end a web address in code and prose.
const STOPS: &[char] = &['<', '>', '"', '\'', '`', '{', '}', '|', '\\', '^'];

/// The link under the pointer: its address and where its text is, relative to the galley.
pub(super) struct Link {
    pub url: String,
    pub rects: Vec<Rect>,
}

/// The web address under `pos`, relative to the galley, if there is one.
pub(super) fn at(galley: &Galley, pos: Pos2) -> Option<Link> {
    let rows = &galley.rows;
    let row = rows.partition_point(|placed| placed.max_y() < pos.y);
    let placed = rows.get(row).filter(|placed| placed.min_y() <= pos.y)?;
    let x = pos.x - placed.pos.x;
    let glyphs = &placed.row.glyphs;
    let index = glyphs.partition_point(|glyph| glyph.pos.x + glyph.advance_width <= x);
    if glyphs.get(index).is_none_or(|glyph| glyph.pos.x > x || glyph.chr.is_whitespace()) {
        return None;
    }
    // The text without spaces around the pointer, across wrapped rows but not line breaks.
    let mut back = Vec::new();
    let mut here = (row, index);
    while back.len() < REACH
        && let Some(previous) = step(galley, here, false).filter(|&(row, glyph)| !rows[row].row.glyphs[glyph].chr.is_whitespace())
    {
        back.push(previous);
        here = previous;
    }
    back.reverse();
    let pointer = back.len();
    let mut places = back;
    places.push((row, index));
    let mut here = (row, index);
    while places.len() < pointer + REACH
        && let Some(next) = step(galley, here, true).filter(|&(row, glyph)| !rows[row].row.glyphs[glyph].chr.is_whitespace())
    {
        places.push(next);
        here = next;
    }
    // Refuse a truncated token instead of opening a prefix with a different destination.
    if step(galley, here, true).is_some_and(|(r, g)| !rows[r].row.glyphs[g].chr.is_whitespace()) {
        return None;
    }
    let chars: Vec<char> = places.iter().map(|&(row, glyph)| rows[row].row.glyphs[glyph].chr).collect();
    let range = link_in(&chars, pointer)?;
    let url = super::super::markdown::web_url(&chars[range.clone()].iter().collect::<String>(), "")?;
    let mut rects: Vec<Rect> = Vec::new();
    for &(row, glyph) in &places[range] {
        let placed = &rows[row];
        let glyph = &placed.row.glyphs[glyph];
        let left = placed.pos.x + glyph.pos.x;
        let rect = Rect::from_min_max(pos2(left, placed.min_y()), pos2(left + glyph.advance_width, placed.max_y()));
        match rects.last_mut() {
            Some(last) if last.min.y == rect.min.y => *last = last.union(rect),
            _ => rects.push(rect),
        }
    }
    Some(Link { url, rects })
}

/// The glyph before or after `(row, glyph)` on the same line.
fn step(galley: &Galley, (row, glyph): (usize, usize), forward: bool) -> Option<(usize, usize)> {
    let rows = &galley.rows;
    if forward {
        if glyph + 1 < rows[row].row.glyphs.len() {
            return Some((row, glyph + 1));
        }
        (!rows[row].ends_with_newline && rows.get(row + 1).is_some_and(|next| !next.row.glyphs.is_empty())).then_some((row + 1, 0))
    } else if glyph > 0 {
        Some((row, glyph - 1))
    } else {
        let previous = row.checked_sub(1).map(|previous| &rows[previous])?;
        (!previous.ends_with_newline && !previous.row.glyphs.is_empty()).then(|| (row - 1, previous.row.glyphs.len() - 1))
    }
}

/// The length of the `http://` or `https://` that `text` starts with.
fn scheme(text: &[char]) -> Option<usize> {
    ["https://", "http://"].into_iter().find_map(|scheme| {
        (text.len() >= scheme.len() && text.iter().zip(scheme.chars()).all(|(have, want)| have.eq_ignore_ascii_case(&want)))
            .then_some(scheme.len())
    })
}

/// The web address in `text` that covers character `at`, as a range of characters.
fn link_in(text: &[char], at: usize) -> Option<Range<usize>> {
    let mut from = 0;
    while from <= at {
        let start = (from..=at).find(|&i| scheme(&text[i..]).is_some() && (i == 0 || !text[i - 1].is_alphanumeric()))?;
        let host = start + scheme(&text[start..])?;
        let mut end = text[host..].iter().position(|&c| c.is_whitespace() || c.is_control() || STOPS.contains(&c)).map_or(text.len(), |n| host + n);
        // Punctuation after an address ends the sentence or the brackets around it.
        let next = end;
        let count = |c| text[start..end].iter().filter(|&&have| have == c).count();
        let mut parens = count(')').saturating_sub(count('('));
        let mut brackets = count(']').saturating_sub(count('['));
        while end > host {
            match text[end - 1] {
                '.' | ',' | ';' | ':' | '!' | '?' | '*' | '_' => end -= 1,
                ')' if parens > 0 => { parens -= 1; end -= 1; }
                ']' if brackets > 0 => { brackets -= 1; end -= 1; }
                _ => break,
            }
        }
        if end > host && at < end {
            return Some(start..end);
        }
        from = next;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;

    fn find(text: &str, at: &str) -> Option<String> {
        let chars: Vec<char> = text.chars().collect();
        let at = text[..text.find(at).unwrap()].chars().count();
        link_in(&chars, at).map(|range| chars[range].iter().collect())
    }

    #[test]
    fn links_end_where_code_and_prose_end_them() {
        let link = Some("https://example.com/a".to_owned());
        assert_eq!(find("see https://example.com/a.", "example"), link);
        assert_eq!(find("let url = \"https://example.com/a\";", "com"), link);
        assert_eq!(find("(https://example.com/a)", "https"), link);
        assert_eq!(find("[docs](https://example.com/a), then", "/a"), link);
        assert_eq!(find("<https://example.com/a>", "https"), link);
        assert_eq!(find("https://en.wikipedia.org/wiki/Rust_(language) end", "language").as_deref(), Some("https://en.wikipedia.org/wiki/Rust_(language)"));
        assert_eq!(find("HTTP://EXAMPLE.COM/a", "EXAMPLE").as_deref(), Some("HTTP://EXAMPLE.COM/a"));
        assert_eq!(find("format!(\"https://example.com/{id}/x\")", "example").as_deref(), Some("https://example.com/"));
    }

    #[test]
    fn only_web_addresses_are_links() {
        assert_eq!(find("see https://example.com/a", "see"), None, "text before the link");
        assert_eq!(find("xhttps://example.com", "example"), None, "a scheme inside a word");
        assert_eq!(find("https:// and more", "https"), None, "no host");
        assert_eq!(find("ftp://example.com/a", "example"), None);
        assert_eq!(find("https://example.com/a. Next", ". N"), None, "the full stop after the link");
    }

    fn layout(text: &str, wrap: f32) -> std::sync::Arc<Galley> {
        let ctx = egui::Context::default();
        let mut galley = None;
        let mut output = ctx.run_ui(Default::default(), |ui| {
            galley = Some(ui.fonts_mut(|fonts| fonts.layout(text.to_owned(), egui::FontId::monospace(crate::app::theme::text::CODE), Color32::WHITE, wrap)));
        });
        output.textures_delta.clear();
        galley.unwrap()
    }

    fn middle(galley: &Galley, row: usize, glyph: usize) -> Pos2 {
        let placed = &galley.rows[row];
        let glyph = &placed.row.glyphs[glyph];
        pos2(placed.pos.x + glyph.pos.x + glyph.advance_width / 2.0, (placed.min_y() + placed.max_y()) / 2.0)
    }

    #[test]
    fn the_pointer_finds_the_link_it_is_over() {
        let galley = layout("// docs: https://example.com/guide\nnext line https://example.org\n", f32::INFINITY);
        let link = at(&galley, middle(&galley, 0, 20)).expect("over the first link");
        assert_eq!(link.url, "https://example.com/guide");
        assert_eq!(link.rects.len(), 1);
        let first = middle(&galley, 0, 9);
        assert!(link.rects[0].contains(first) && !link.rects[0].contains(middle(&galley, 0, 7)));
        assert!(at(&galley, middle(&galley, 0, 3)).is_none(), "over the comment");
        assert!(at(&galley, middle(&galley, 0, 8)).is_none(), "over the space");
        assert_eq!(at(&galley, middle(&galley, 1, 12)).map(|link| link.url).as_deref(), Some("https://example.org/"));
        assert!(at(&galley, pos2(first.x, galley.rect.max.y + 50.0)).is_none(), "below the text");
    }

    #[test]
    fn a_wrapped_link_is_found_from_each_row() {
        let text = format!("https://example.com/{}", "a".repeat(200));
        let galley = layout(&text, 300.0);
        assert!(galley.rows.len() > 1);
        let last = galley.rows.len() - 1;
        for pos in [middle(&galley, 0, 2), middle(&galley, last, 0)] {
            let link = at(&galley, pos).expect("each row of the link");
            assert_eq!(link.url, text);
            assert_eq!(link.rects.len(), galley.rows.len());
        }
    }

    #[test]
    fn a_long_line_is_read_only_near_the_pointer() {
        let path = "p".repeat(3 * REACH);
        let text = format!("{} https://example.com/{path} {}", "a".repeat(50_000), "b".repeat(50_000));
        let galley = layout(&text, f32::INFINITY);
        let start = 50_001;
        assert!(at(&galley, middle(&galley, 0, start + 30)).is_none(), "never open a truncated address");
        assert!(at(&galley, middle(&galley, 0, start + 2 * REACH)).is_none(), "the scheme is out of reach");
    }
}
