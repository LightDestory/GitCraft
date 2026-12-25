use crate::app::theme::p;
use crate::app::widgets::REMOVED;
use egui::{Align2, FontId, Id, Stroke, TextBuffer, TextEdit, Ui, WidgetAtomResponse, vec2};
use spellbook::Dictionary;
use std::ops::Range;
use std::sync::OnceLock;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Language {
    English,
    Spanish,
    French,
}

#[derive(Default)]
struct DictionarySlot {
    started: OnceLock<()>,
    dictionary: OnceLock<Option<Dictionary>>,
}

impl Language {
    fn load(self) -> Result<Dictionary, spellbook::ParseDictionaryError> {
        let (aff, dic) = match self {
            Self::English => (
                include_str!("../../../assets/dictionaries/en_US.aff"),
                include_str!("../../../assets/dictionaries/en_US.dic"),
            ),
            Self::Spanish => (
                include_str!("../../../assets/dictionaries/es_ES.aff"),
                include_str!("../../../assets/dictionaries/es_ES.dic"),
            ),
            Self::French => (
                include_str!("../../../assets/dictionaries/fr_FR.aff"),
                include_str!("../../../assets/dictionaries/fr_FR.dic"),
            ),
        };
        Dictionary::new(aff, dic)
    }

    fn dictionary(self, ctx: &egui::Context) -> Option<&'static Dictionary> {
        static ENGLISH: DictionarySlot = DictionarySlot {
            started: OnceLock::new(),
            dictionary: OnceLock::new(),
        };
        static SPANISH: DictionarySlot = DictionarySlot {
            started: OnceLock::new(),
            dictionary: OnceLock::new(),
        };
        static FRENCH: DictionarySlot = DictionarySlot {
            started: OnceLock::new(),
            dictionary: OnceLock::new(),
        };
        let slot = match self {
            Self::English => &ENGLISH,
            Self::Spanish => &SPANISH,
            Self::French => &FRENCH,
        };
        if let Some(dictionary) = slot.dictionary.get() {
            return dictionary.as_ref();
        }
        if slot.started.set(()).is_ok() {
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = slot.dictionary.set(self.load().ok());
                ctx.request_repaint();
            });
        } else {
            // Another window may have requested the dictionary first.
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        None
    }
}

#[derive(Default)]
pub(super) struct State {
    cached: Option<Checked>,
    menu: Option<Correction>,
}

struct Checked {
    language: Language,
    text: String,
    words: Vec<Range<usize>>,
}

struct Correction {
    range: Range<usize>,
    word: String,
    suggestions: Vec<String>,
}

fn misspellings(dictionary: &Dictionary, text: &str) -> Vec<Range<usize>> {
    static WORDS: OnceLock<regex::Regex> = OnceLock::new();
    static URLS: OnceLock<regex::Regex> = OnceLock::new();
    const HYPHENS: [char; 3] = ['-', '\u{2010}', '\u{2011}'];
    // Chinese and Japanese don't separate words with spaces, and no dictionary here covers
    // them or Korean, so their characters are never checked. They also end a word, as in
    // "修复Git仓库", so the Latin text beside them is still checked. A hyphen, or the
    // Unicode hyphens French text may use, joins the parts of a compound such as
    // "pêle-mêle" or "well-known" into one match.
    let words = WORDS.get_or_init(|| {
        regex::Regex::new(r"(?:[[\p{L}\p{M}\p{N}_]--[\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}]]+(?:['’][\p{L}\p{M}--[\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}]]+)*)(?:[-\u{2010}\u{2011}][[\p{L}\p{M}\p{N}_]--[\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}]]+(?:['’][\p{L}\p{M}--[\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}]]+)*)*").unwrap()
    });
    let full = text;
    let text = &text[..text.floor_char_boundary(32 * 1024)];
    // A word the limit cuts off, "pêle-" of "pêle-mêle" for one, isn't checked: its end is unknown.
    // The limit may also fall just after a hyphen, as in "pêle-".
    let cut_off = |end: usize| {
        text[end..].chars().all(|c| HYPHENS.contains(&c))
            && full[text.len()..].chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_' || HYPHENS.contains(&c) || c == '\'' || c == '’')
    };
    // Links are never checked, so words are only looked for in the text between them, even
    // when a hyphen joins a link to the word before it.
    let urls = URLS.get_or_init(|| regex::Regex::new(r"https?://[^\s]+").unwrap());
    let mut gaps = Vec::new();
    let mut from = 0;
    for url in urls.find_iter(text) {
        gaps.push(from..url.start());
        from = url.end();
    }
    gaps.push(from..text.len());
    let checked = |word: &str| {
        word.len() <= spellbook::MAX_WORD_LEN
            && !word.chars().any(|c| c == '_' || c.is_numeric())
            && !word.chars().all(char::is_uppercase)
    };
    let mut marked = Vec::new();
    for (gap, m) in gaps.into_iter().flat_map(|gap| words.find_iter(&text[gap.clone()]).map(move |m| (gap.start, m))) {
        let word = m.as_str();
        let m_start = gap + m.start();
        if cut_off(gap + m.end()) {
            continue;
        }
        // A compound the dictionary knows is right even when a part isn't a word on its own,
        // as "pêle" isn't. A part with a number or an underscore ends a compound, so "pêle-mêle-2-final" is
        // checked as "pêle-mêle" and "final". When the dictionary doesn't know a compound,
        // each of its parts is checked, so a typo inside it still shows.
        let parts: Vec<&str> = word.split(HYPHENS).collect();
        let offset = |part: &str| part.as_ptr() as usize - word.as_ptr() as usize;
        for run in parts.split(|part| part.chars().any(|c| c == '_' || c.is_numeric())) {
            if let [first, .., last] = run {
                let joined = word[offset(first)..offset(last) + last.len()].replace(['\u{2010}', '\u{2011}'], "-");
                if checked(&joined) && dictionary.check(&joined) {
                    continue;
                }
            }
            for part in run {
                let start = m_start + offset(part);
                if checked(part) && !dictionary.check(part) {
                    marked.push(start..start + part.len());
                }
            }
        }
    }
    marked
}

/// The commit summary's text: larger than body text, as the message's title (a documented exception in
/// docs/DESIGN_LANGUAGE.md).
pub(super) const SUMMARY_SIZE: f32 = 15.0;
/// The commit description's text. The panel budgets its rows with this size, so the two must agree.
pub(super) const DESCRIPTION_SIZE: f32 = crate::app::theme::text::BODY;

pub(super) enum Field {
    Summary(f32),
    Description(usize),
}

pub(super) fn edit(
    ui: &mut Ui,
    text: &mut String,
    id: Id,
    field: Field,
    language: Option<Language>,
    state: &mut State,
) -> WidgetAtomResponse {
    let size = match field {
        Field::Summary(_) => SUMMARY_SIZE,
        Field::Description(_) => DESCRIPTION_SIZE,
    };
    let font = FontId::proportional(size);
    let dictionary = language
        .filter(|_| !text.is_empty())
        .and_then(|lang| lang.dictionary(ui.ctx()));
    let mut layout = |ui: &Ui, buf: &dyn TextBuffer, width: f32| {
        let s = buf.as_str();
        let ink = p().white(0.95);
        let format = egui::TextFormat::simple(font.clone(), ink);
        let Some((dictionary, lang)) = dictionary.zip(language) else {
            return ui.fonts_mut(|fonts| fonts.layout(s.to_owned(), font.clone(), ink, width));
        };
        if state
            .cached
            .as_ref()
            .is_none_or(|old| old.text != s || old.language != lang)
        {
            state.cached = Some(Checked {
                language: lang,
                text: s.to_owned(),
                words: misspellings(dictionary, s),
            });
        }
        let mut job = egui::text::LayoutJob::default();
        let marked = egui::TextFormat {
            underline: Stroke::new(1.0, REMOVED),
            ..format.clone()
        };
        let mut from = 0;
        for word in &state
            .cached
            .as_ref()
            .expect("checked the current text")
            .words
        {
            job.append(&s[from..word.start], 0.0, format.clone());
            job.append(&s[word.clone()], 0.0, marked.clone());
            from = word.end;
        }
        job.append(&s[from..], 0.0, format);
        job.wrap.max_width = width;
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let mut out = match field {
        Field::Summary(width) => TextEdit::singleline(text)
            .frame(egui::Frame::NONE)
            .hint_text(egui::RichText::new(tr!("panels-commit-summary")).color(p().white(0.7)))
            .align(Align2::LEFT_CENTER)
            .min_size(vec2(width, 30.0))
            .desired_width(width),
        Field::Description(rows) => TextEdit::multiline(text)
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(10, 6)))
            .hint_text(egui::RichText::new(tr!("panels-description")).color(p().white(0.7)))
            .desired_rows(rows)
            .desired_width(f32::INFINITY),
    }
    .id(id)
    .font(font.clone())
    .layouter(&mut layout)
    .show(ui);

    if language.is_none() {
        state.menu = None;
    }
    if out.response.secondary_clicked() {
        state.menu = None;
        if let (Some(dict), Some(checked), Some(pointer)) = (
            dictionary,
            state.cached.as_ref(),
            ui.ctx().pointer_hover_pos(),
        ) && checked.text == *text
        {
            let cursor = out.galley.cursor_from_pos(pointer - out.galley_pos);
            let at = text.byte_index_from_char_index(cursor.index).0;
            if let Some(range) = checked
                .words
                .iter()
                .find(|r| r.contains(&at) || r.end == at)
            {
                let word = &text[range.clone()];
                let mut suggestions = Vec::new();
                dict.suggest(word, &mut suggestions);
                suggestions.truncate(6);
                state.menu = Some(Correction {
                    range: range.clone(),
                    word: word.to_owned(),
                    suggestions,
                });
            }
        }
    }
    if let Some(correction) = &state.menu {
        let mut replacement = None;
        out.response.context_menu(|ui| {
            if correction.suggestions.is_empty() {
                ui.label(tr!("panels-no-spelling-suggestions"));
            }
            for suggestion in &correction.suggestions {
                if ui.button(suggestion).clicked() {
                    replacement = Some(suggestion.clone());
                    ui.close();
                }
            }
        });
        if let Some(replacement) = replacement
            && text.get(correction.range.clone()) == Some(correction.word.as_str())
        {
            let old = out.cursor_range.unwrap_or_default();
            let mut undo = out.state.undoer();
            undo.add_undo(&(old, text.clone()));
            let end = text[..correction.range.start].chars().count() + replacement.chars().count();
            text.replace_range(correction.range.clone(), &replacement);
            let cursor = egui::text::CCursorRange::one(egui::text::CCursor::new(end));
            out.state.cursor.set_char_range(Some(cursor));
            undo.add_undo(&(cursor, text.clone()));
            out.state.set_undoer(undo);
            out.state.store(ui.ctx(), id);
            out.response.request_focus();
            out.response.mark_changed();
            state.menu = None;
        }
    }
    out.response
}

#[cfg(test)]
#[test]
fn headless_commit_spelling_preserves_unicode_and_suggests_corrections() {
    let dictionary = Language::English.load().expect("English dictionary");
    let text = "Fix teh JSON and retry_count in https://example.test/shoud";
    let marked: Vec<&str> = misspellings(&dictionary, text)
        .into_iter()
        .map(|r| &text[r])
        .collect();
    assert_eq!(marked, ["teh"]);
    let mixed = "修复Gti仓库的提交说明，そして변경 retry";
    let marked: Vec<&str> = misspellings(&dictionary, mixed)
        .into_iter()
        .map(|r| &mixed[r])
        .collect();
    assert_eq!(marked, ["Gti"]);
    let mut suggestions = Vec::new();
    dictionary.suggest("teh", &mut suggestions);
    assert!(suggestions.contains(&"the".into()));
    let spanish = Language::Spanish.load().expect("Spanish dictionary");
    assert!(spanish.check("solución"));
    assert!(!spanish.check("soluccción"));
    // Affix flags are single characters: each rule keeps its own, so one rule's suffix never leaks into another.
    assert!(spanish.check("telepáticamente"));
    assert!(!spanish.check("telepáticísimo"));
    let french = Language::French.load().expect("French dictionary");
    assert!(french.check("dépôt"));
    assert!(french.check("modifications"));
    assert!(!french.check("déppôt"));
    let message = "Corrige l’arbre et l'index aujourd’hui, qu’il soit pêle-mêle ou pêle-mêel, voir https://exemple.test/mal-ecrit";
    let marked: Vec<&str> = misspellings(&french, message)
        .into_iter()
        .map(|r| &message[r])
        .collect();
    // "pêle" is only a word inside "pêle-mêle", so a misspelled compound marks both parts.
    assert_eq!(marked, ["pêle", "mêel"]);
    // The Unicode hyphens join a compound too, and a link joined to a word by a hyphen
    // is still left alone.
    let message = "Voir pêle\u{2011}mêle, pêle-mêle-2, 3-pêle-mêle-2-final, pêle-mêle-2-finel, pêle\u{2010}mêle, pêle-mêle-retry_count, pêle\u{2011}mêel et Voir-https://exemple.test/déppôt http://a.test mal-ecrit pêle-mêle-https://exemple.test/déppôt";
    let marked: Vec<&str> = misspellings(&french, message)
        .into_iter()
        .map(|r| &message[r])
        .collect();
    assert_eq!(marked, ["finel", "pêle", "mêel", "ecrit"]);
    // A word the 32 KiB limit cuts off is left alone; a whole word ending at the limit isn't.
    for cut in ["pêle".len(), "pêle-".len()] {
        let mut long = " ".repeat(32 * 1024 - cut);
        long.push_str("pêle-mêle");
        assert!(misspellings(&french, &long).is_empty(), "cut after {cut} bytes");
    }
    let mut long = " ".repeat(32 * 1024 - "mêel".len());
    long.push_str("mêel suite");
    assert_eq!(misspellings(&french, &long).into_iter().map(|r| &long[r]).collect::<Vec<_>>(), ["mêel"]);
    let message = "Use a well-known dependancy";
    let marked: Vec<&str> = misspellings(&dictionary, message)
        .into_iter()
        .map(|r| &message[r])
        .collect();
    assert_eq!(marked, ["dependancy"]);
}
