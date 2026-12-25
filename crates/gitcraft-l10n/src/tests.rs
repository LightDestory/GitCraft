//! Checks that keep the catalogs and the code in step. Each test lists every problem it finds.

use super::{Language, catalog_files, language, set_language, text};
use fluent_syntax::ast;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// A message's variables: all of them, and those shown as text (not only used to pick a form).
#[derive(Default, Debug)]
struct Variables {
    all: BTreeSet<String>,
    shown: BTreeSet<String>,
}

struct Message {
    file: &'static str,
    variables: Variables,
    /// Messages it refers to (`{ other-message }`).
    references: BTreeSet<String>,
}

/// Every message of a language directory, by id, and the problems found reading them.
fn messages(directory: &str) -> (BTreeMap<String, Message>, Vec<String>) {
    let mut messages = BTreeMap::new();
    let mut problems = Vec::new();
    let Some((_, files)) = catalog_files().iter().find(|(name, _)| *name == directory) else {
        return (messages, vec![format!("{directory}: no catalogs")]);
    };
    for (file, source) in files.iter() {
        let resource = match fluent_syntax::parser::parse(*source) {
            Ok(resource) => resource,
            Err((resource, errors)) => {
                for error in errors {
                    let line = source[..error.pos.start.min(source.len())].matches('\n').count() + 1;
                    problems.push(format!("{directory}/{file}:{line}: {:?}", error.kind));
                }
                resource
            }
        };
        for entry in resource.body {
            match entry {
                ast::Entry::Message(message) => {
                    let id = message.id.name.to_owned();
                    let mut variables = Variables::default();
                    let mut references = BTreeSet::new();
                    match &message.value {
                        Some(pattern) => pattern_variables(pattern, &mut variables, &mut references, false),
                        None => problems.push(format!("{directory}/{file}: {id} has no text")),
                    }
                    if !message.attributes.is_empty() {
                        problems.push(format!("{directory}/{file}: {id} has attributes; GitCraft gives each text its own message"));
                    }
                    if let Some(first) = messages.insert(id.clone(), Message { file, variables, references }) {
                        problems.push(format!("{directory}: {id} is defined in {} and again in {file}", first.file));
                    }
                }
                ast::Entry::Junk { content } => problems.push(format!("{directory}/{file}: unreadable entry: {}", content.trim())),
                _ => {}
            }
        }
    }
    (messages, problems)
}

fn pattern_variables(pattern: &ast::Pattern<&str>, variables: &mut Variables, references: &mut BTreeSet<String>, selector: bool) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_variables(expression, variables, references, selector);
        }
    }
}

fn expression_variables(expression: &ast::Expression<&str>, variables: &mut Variables, references: &mut BTreeSet<String>, selector: bool) {
    match expression {
        ast::Expression::Inline(inline) => inline_variables(inline, variables, references, selector),
        ast::Expression::Select { selector: chooser, variants } => {
            inline_variables(chooser, variables, references, true);
            for variant in variants {
                pattern_variables(&variant.value, variables, references, selector);
            }
        }
    }
}

fn inline_variables(inline: &ast::InlineExpression<&str>, variables: &mut Variables, references: &mut BTreeSet<String>, selector: bool) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            variables.all.insert(id.name.to_owned());
            if !selector {
                variables.shown.insert(id.name.to_owned());
            }
        }
        ast::InlineExpression::MessageReference { id, .. } => {
            references.insert(id.name.to_owned());
        }
        ast::InlineExpression::FunctionReference { arguments, .. } | ast::InlineExpression::TermReference { arguments: Some(arguments), .. } => {
            for argument in &arguments.positional {
                inline_variables(argument, variables, references, selector);
            }
            for argument in &arguments.named {
                inline_variables(&argument.value, variables, references, selector);
            }
        }
        ast::InlineExpression::Placeable { expression } => expression_variables(expression, variables, references, selector),
        _ => {}
    }
}

fn english() -> BTreeMap<String, Message> {
    let (messages, problems) = messages("en");
    assert!(problems.is_empty(), "the English catalogs have problems:\n{}", problems.join("\n"));
    messages
}

fn translated_directories() -> impl Iterator<Item = &'static str> {
    catalog_files().iter().map(|(directory, _)| *directory).filter(|directory| *directory != "en")
}

#[test]
fn every_catalog_parses_and_defines_each_message_once() {
    let mut problems = Vec::new();
    for (directory, _) in catalog_files() {
        problems.extend(messages(directory).1);
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_catalog_directory_is_a_language_gitcraft_knows() {
    for (directory, _) in catalog_files() {
        assert!(Language::from_code(directory).is_some_and(|language| language != Language::Pseudo), "locales/{directory} is not a Language; add it to lib.rs");
    }
    for language in Language::OFFERED {
        assert!(catalog_files().iter().any(|(directory, _)| *directory == language.code()), "{language:?} is offered but has no locales/{}", language.code());
    }
}

#[test]
fn translations_have_english_messages_files_and_variables() {
    let english = english();
    let mut problems = Vec::new();
    for directory in translated_directories() {
        let (translated, _) = messages(directory);
        for (id, message) in &translated {
            let Some(source) = english.get(id) else {
                problems.push(format!("{directory}/{}: {id} is not an English message; remove it or check the id", message.file));
                continue;
            };
            if source.file != message.file {
                problems.push(format!("{directory}/{}: {id} belongs in {}, as in English", message.file, source.file));
            }
            for unknown in message.variables.all.difference(&source.variables.all) {
                problems.push(format!("{directory}/{}: {id} uses ${unknown}, which English doesn't give", message.file));
            }
            for missing in source.variables.shown.difference(&message.variables.all) {
                problems.push(format!("{directory}/{}: {id} leaves out ${missing}", message.file));
            }
            for reference in &message.references {
                if !english.contains_key(reference) {
                    problems.push(format!("{directory}/{}: {id} refers to {reference}, which English doesn't define", message.file));
                } else if !translated.contains_key(reference) {
                    // Fluent resolves references within one bundle. Only a top-level
                    // lookup can fall back to English.
                    problems.push(format!("{directory}/{}: {id} needs a translation of {reference}", message.file));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A use of `tr!` or `msg!` in the code: the file and line, the id, and the argument names.
struct Use {
    place: String,
    id: String,
    arguments: Option<BTreeSet<String>>,
}

#[test]
fn the_code_and_the_english_catalog_name_the_same_messages() {
    let english = english();
    let uses = code_uses();
    let mut problems = Vec::new();
    let mut used = BTreeSet::new();
    for usage in &uses {
        let Some(message) = english.get(&usage.id) else {
            problems.push(format!("{}: {} is not in locales/en", usage.place, usage.id));
            continue;
        };
        used.insert(usage.id.clone());
        let given = usage.arguments.clone().unwrap_or_default();
        if given != message.variables.all {
            let wanted: Vec<_> = message.variables.all.iter().map(|name| format!("${name}")).collect();
            let given: Vec<_> = given.iter().map(|name| format!("${name}")).collect();
            problems.push(format!("{}: {} takes [{}] but is given [{}]", usage.place, usage.id, wanted.join(", "), given.join(", ")));
        }
    }
    // Messages other messages refer to are used through them.
    let mut pending: Vec<String> = used.iter().cloned().collect();
    while let Some(id) = pending.pop() {
        for reference in english.get(&id).map(|message| &message.references).into_iter().flatten() {
            if used.insert(reference.clone()) {
                pending.push(reference.clone());
            }
        }
    }
    for (id, message) in &english {
        if !used.contains(id) {
            problems.push(format!("locales/en/{}: {id} is never used; remove it from every language", message.file));
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

/// Interface text belongs in the catalogs. A string literal that reads as English (a capital
/// letter, then at least two words) fails here unless `english-in-code.txt` lists it: Git's own
/// wording, AI prompts, product names and the like. Tests, byte strings and terminal output
/// are skipped. An entry in the list that no longer matches fails too, so it stays short.
#[test]
fn interface_text_is_in_the_catalogs() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the crates directory");
    let list = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("english-in-code.txt")).expect("english-in-code.txt");
    let allowed: Vec<(&str, &str)> = list.lines().map(str::trim_end).filter(|line| !line.is_empty() && !line.starts_with('#')).map(|line| line.split_once(": ").expect("an entry is `file: start of the text`")).collect();
    let mut matched = vec![false; allowed.len()];
    let mut found = Vec::new();
    for path in source_files() {
        let name = path.strip_prefix(crates).unwrap_or(&path).display().to_string().replace('\\', "/");
        if name.starts_with("gitcraft-l10n/") {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("a readable source file");
        let (code, strings) = without_comments(&source);
        let tests = test_code(&code, &strings);
        for range in &strings {
            if tests.iter().any(|test| test.contains(&range.start)) {
                continue;
            }
            let before = &code[..range.start];
            if before.ends_with('b') && !before[..before.len() - 1].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let line = &before[before.rfind('\n').map_or(0, |at| at + 1)..];
            if ["eprintln!(", "println!(", "panic!(", "unreachable!(", ".expect(", "assert"].iter().any(|call| line.contains(call)) {
                continue;
            }
            let literal = &code[range.clone()];
            let text = literal.trim_start_matches('r').trim_matches('#');
            let text = text.strip_prefix('"').and_then(|text| text.strip_suffix('"')).unwrap_or(text).trim_start();
            if !reads_as_english(text) && !(drawn(line) && text.chars().filter(|c| c.is_alphabetic()).count() >= 2) && !(line.trim_end().ends_with("format!(") && formats_a_word(text)) && !plural_by_hand(line, text) {
                continue;
            }
            let mut listed = false;
            for (entry, (file, start)) in allowed.iter().enumerate() {
                if *file == name && text.starts_with(start) {
                    matched[entry] = true;
                    listed = true;
                }
            }
            if !listed {
                let line = before.matches('\n').count() + 1;
                found.push(format!("{name}:{line}: {}", text.chars().take(70).collect::<String>()));
            }
        }
    }
    let stale: Vec<String> = allowed.iter().zip(&matched).filter(|(_, matched)| !**matched).map(|((file, start), _)| format!("{file}: {start}")).collect();
    assert!(found.is_empty(), "{} literals look like interface text. Move each into a catalog with tr! (see docs/TRANSLATING.md) or, if it must stay English, add it to crates/gitcraft-l10n/english-in-code.txt:\n{}", found.len(), found.join("\n"));
    assert!(stale.is_empty(), "english-in-code.txt lists text the code no longer has; remove:\n{}", stale.join("\n"));
}

/// Whether a literal that follows `line` (the code before it on its line) is drawn as it is, so even
/// a single word is interface text.
fn drawn(line: &str) -> bool {
    let line = line.trim_end();
    // Calls whose first argument is text.
    const FIRST: [&str; 17] = ["RichText::new(", "toast_category(", ".label(", ".button(", ".heading(", "on_hover_text(", ".tip(", "small_button(", "hint_text(", "Button::new(", "Label::new(", "menu_button(", ".placeholder(", ".help(", ".cancel_label(", "Dialog::info(", "Dialog::new("];
    // Calls with text after other arguments; only a literal after a comma counts.
    const LATER: [&str; 24] = [
        "section(ui,", "section_inner(ui,", "section_head(ui,", "widgets::checkbox(", "widgets::button(", "button_labeled(", "widgets::small(", "icon_button(", "widgets::link(",
        "widgets::fit(", "widgets::field(", "Field::new(", ".choice(", ".retry_choice(", "Dialog::confirm(", "Dialog::confirm_with(", "Dialog::prompt(", "Dialog::form(",
        "Dialog::choice_list(", "confirm_act(", "selectable_label(", "Align2::", ".toast(", "status_button(",
    ];
    FIRST.iter().any(|call| argument_of(line, call).is_some()) || LATER.iter().any(|call| argument_of(line, call).is_some_and(|index| index > 0))
}

/// Which argument of the last `call` in `line` a literal right after `line` is, if it is one of the
/// call's own arguments rather than inside a nested call or after the call has closed.
fn argument_of(line: &str, call: &str) -> Option<usize> {
    let start = line.rfind(call)? + call.len();
    let (mut depth, mut index, mut in_string) = (0i32, if call.ends_with(',') { 1 } else { 0 }, false);
    let mut chars = line[start..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' if in_string => { chars.next(); }
            '"' => in_string = !in_string,
            _ if in_string => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            ',' if depth == 0 => index += 1,
            _ => {}
        }
    }
    (depth == 0 && !in_string && (index == 0 && line[start..].trim().is_empty() || line.trim_end().ends_with(','))).then_some(index)
}

/// Whether a format string puts a word next to its values, as `"{} lines"` does.
fn formats_a_word(text: &str) -> bool {
    let mut plain = String::new();
    let mut depth = 0;
    for c in text.replace("\\n", " ").replace("\\t", " ").chars() {
        match c {
            '{' => depth += 1,
            '}' if depth > 0 => {
                depth -= 1;
                plain.push('\u{1}');
            }
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    // Ref names, URLs, keys and file names have no spaces; a word stands between spaces.
    plain.len() < text.len() && !text.contains("://") && plain.contains(' ')
        && plain.split_whitespace().any(|word| word.chars().count() >= 2 && word.trim_matches(|c: char| !c.is_alphanumeric()).chars().all(char::is_alphabetic) && word.chars().any(char::is_alphabetic))
}

/// A word the code picks by count, as in `if count == 1 { "file" } else { "files" }`. Only English
/// works that way; a message with plural variants chooses the word instead.
fn plural_by_hand(line: &str, text: &str) -> bool {
    line.contains("== 1 {") && text.chars().any(char::is_alphabetic) && text.chars().all(|c| c.is_alphabetic() || c == ' ')
}

/// Text that reads as English words: it starts with a capital letter and has two words.
fn reads_as_english(text: &str) -> bool {
    let text = text.replace("\\n", " ");
    let words = text.split_whitespace().filter(|word| word.chars().filter(|c| c.is_alphabetic()).count() >= 2).count();
    text.chars().find(|c| c.is_alphabetic()).is_some_and(char::is_uppercase) && words >= 2
}

/// The byte ranges of items marked `#[test]` or `#[cfg(test)]`.
fn test_code(code: &str, strings: &[std::ops::Range<usize>]) -> Vec<std::ops::Range<usize>> {
    let mut in_string = vec![false; code.len()];
    for string in strings {
        in_string[string.clone()].fill(true);
    }
    let bytes = code.as_bytes();
    let char_literal = |at: usize| at > 0 && bytes.get(at - 1) == Some(&b'\'') && bytes.get(at + 1) == Some(&b'\'');
    let mut regions = Vec::new();
    for marker in ["#[cfg(test)]", "#[test]"] {
        let mut from = 0;
        while let Some(found) = code[from..].find(marker) {
            let start = from + found;
            from = start + marker.len();
            if in_string[start] {
                continue;
            }
            let mut depth = 0i32;
            let mut end = code.len();
            for at in from..bytes.len() {
                if in_string[at] || char_literal(at) {
                    continue;
                }
                match bytes[at] {
                    b';' | b',' if depth == 0 => {}
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => continue,
                }
                if depth <= 0 {
                    end = at + 1;
                    break;
                }
            }
            regions.push(start..end);
        }
    }
    regions
}

#[test]
fn every_catalog_formats_with_the_arguments_supplied_by_the_app() {
    let english = english();
    let mut problems = Vec::new();
    for &language in Language::OFFERED {
        let catalog = super::catalog(language);
        for (id, message) in &english {
            let Some(pattern) = catalog.bundle.get_message(id).and_then(|message| message.value()) else {
                continue; // Missing translations use the English bundle.
            };
            if message.variables.all.is_empty() {
                if !catalog.plain.contains_key(id.as_str()) {
                    problems.push(format!("{language:?}/{id}: no plain text"));
                }
                continue;
            }
            for count in [0, 1, 2, 3, 5, 11, 21, 100] {
                let mut args = fluent_bundle::FluentArgs::new();
                for name in &message.variables.all {
                    args.set(name.as_str(), count);
                }
                let mut errors = Vec::new();
                let _ = catalog.bundle.format_pattern(pattern, Some(&args), &mut errors);
                if !errors.is_empty() {
                    problems.push(format!("{language:?}/{id} with {count}: {errors:?}"));
                    break;
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// Only tests that change the process-wide language need to run one at a time.
// Restore it before releasing the lock, including during panic unwinding.
struct LanguageGuard { before: Language, _lock: std::sync::MutexGuard<'static, ()> }

impl LanguageGuard {
    fn acquire() -> Self {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let guard = LOCK.lock().unwrap_or_else(|error| error.into_inner());
        Self { before: language(), _lock: guard }
    }
}

impl Drop for LanguageGuard {
    fn drop(&mut self) {
        set_language(self.before);
    }
}

#[test]
fn a_missing_translation_shows_english_and_pseudo_marks_every_message() {
    let english = english();
    let guard = LanguageGuard::acquire();
    let before = guard.before;
    set_language(Language::Pseudo);
    let mut unmarked = Vec::new();
    for id in english.keys().filter(|id| english[*id].variables.all.is_empty()).take(200) {
        let shown = text(String::leak(id.clone()));
        if !(shown.starts_with('⟦') && shown.ends_with('⟧')) {
            unmarked.push(id.clone());
        }
    }
    set_language(before);
    assert!(unmarked.is_empty(), "pseudo text without marks: {unmarked:?}");
    for directory in translated_directories() {
        let language = Language::from_code(directory).expect("a known language");
        let (translated, _) = messages(directory);
        let Some(missing) = english.keys().find(|id| !translated.contains_key(*id) && english[*id].variables.all.is_empty()) else {
            continue;
        };
        let missing: &'static str = String::leak(missing.clone());
        let english_text = text(missing);
        set_language(language);
        let shown = text(missing);
        set_language(before);
        assert_eq!(shown, english_text, "{directory} lacks {missing}, so it shows in English");
    }
}

#[test]
fn language_codes_and_system_tags_pick_offered_languages() {
    for language in Language::OFFERED {
        assert_eq!(Language::from_code(language.code()), Some(*language));
        assert_eq!(Language::for_tag(language.code()), Some(*language));
        assert_eq!(Language::ALL[language.index()], *language);
        assert!(!language.name().is_empty());
    }
    assert_eq!(Language::from_code("pseudo"), Some(Language::Pseudo));
    assert_eq!(Language::for_tag("pseudo"), None);
    assert_eq!(Language::for_tag("en-US"), Some(Language::English));
    assert_eq!(Language::for_tag("es_MX.UTF-8"), Some(Language::Spanish));
    for (tag, language) in [
        ("pt_BR.UTF-8", Language::BrazilianPortuguese),
        ("pt", Language::BrazilianPortuguese),
        ("pt-PT", Language::BrazilianPortuguese),
        ("ja_JP.UTF-8", Language::Japanese),
        ("ko-KR", Language::Korean),
        ("ar-EG", Language::Arabic),
        ("fa_IR", Language::Persian),
        ("in-ID", Language::Indonesian),
        ("zh", Language::SimplifiedChinese),
        ("zh-CN", Language::SimplifiedChinese),
        ("zh_SG.UTF-8", Language::SimplifiedChinese),
        ("zh-Hans", Language::SimplifiedChinese),
        ("zh-Hans-HK", Language::SimplifiedChinese),
        ("zh-CHS", Language::SimplifiedChinese),
        ("zh-TW", Language::TraditionalChinese),
        ("zh_HK.UTF-8", Language::TraditionalChinese),
        ("zh-MO", Language::TraditionalChinese),
        ("zh-Hant", Language::TraditionalChinese),
        ("zh-Hant-CN", Language::TraditionalChinese),
        ("zh-CHT", Language::TraditionalChinese),
    ] {
        assert_eq!(Language::for_tag(tag), Some(language), "{tag}");
    }
    assert_eq!(Language::from_code("PT-br"), Some(Language::BrazilianPortuguese));
    assert_eq!(Language::from_code("ZH-hant"), Some(Language::TraditionalChinese));
    assert_eq!(Language::for_tag("fr-FR"), Some(Language::French));
    assert_eq!(Language::for_tag("fr_CA.UTF-8"), Some(Language::French));
    assert_eq!(Language::for_tag(""), None);
}

#[test]
fn mixed_direction_messages_isolate_the_tab_title() {
    let mut args = fluent_bundle::FluentArgs::new();
    args.set("title", "feature/123");
    for language in [Language::Arabic, Language::Persian] {
        let shown = super::format_in(super::catalog(language), "app-close-2", &args);
        assert!(shown.contains("\u{2068}feature/123\u{2069}"), "{language:?}: {shown}");
    }
}

#[test]
fn translations_preserve_literal_names_and_tool_placeholders() {
    // These identify real objects in the sample repo, filesystem paths and
    // substitution tokens. Fluent cannot check them as it does variables.
    for (language, files) in catalog_files() {
        for (id, literal) in [
            ("app-expand-stashes-and-select-draft-release", "Draft release note edits"),
            ("app-select-document-the-release-checks-in", "Document the release checks"),
            ("dialogs-ssh-host-key-changed-verify-the", "known_hosts"),
            ("repo-ssh-found-a-different-key-than", "known_hosts"),
            ("dialogs-choose-a-private-repository-that-you", "gitcraft-patches"),
            ("commands-pattern-for-example-psd-or-assets", "*.psd"),
            ("commands-pattern-for-example-psd-or-assets", "assets/**"),
            ("core-ai-enter-a-complete-http-or-https", "http://"),
            ("core-ai-enter-a-complete-http-or-https", "https://"),
            ("prefs-used-when-a-remotes-address-starts", "~/.ssh/config"),
            ("prefs-a-local-gpg-ssh-allowedsignersfile-config", "gpg.ssh.allowedSignersFile"),
            ("prefs-delete-orig-files-after-merging", ".orig"),
            ("repo-removed-orig-backup-files", ".orig"),
            ("prefs-arguments-file-is-the-file-repo", "$FILE"),
            ("prefs-arguments-file-is-the-file-repo", "$REPO_PATH"),
            ("prefs-arguments-repo-path-is-the-repository", "$REPO_PATH"),
            ("prefs-repo-path-is-the-repository-folder", "$REPO_PATH"),
        ] {
            let prefix = format!("{id} =");
            for (_, source) in files.iter() {
                let mut lines = source.lines();
                if let Some(first) = lines.find(|line| line.starts_with(&prefix)) {
                    let mut value = std::iter::once(first).chain(lines.take_while(|line| line.starts_with(' ')));
                    assert!(
                        value.any(|line| line.match_indices(literal).any(|(offset, _)| !line[..offset].ends_with('\\'))),
                        "{language}: {id} must contain unescaped {literal}"
                    );
                }
            }
        }
    }
}

#[test]
fn plural_forms_do_not_assume_one_means_exactly_one() {
    let mut args = fluent_bundle::FluentArgs::new();
    args.set("count", 21);
    for language in [Language::Russian, Language::Ukrainian] {
        for id in [
            "diff-show-hidden-unchanged-lines",
            "diff-show-unchanged-lines-above",
            "diff-show-unchanged-lines-below",
            "panels-file-conflicts-were-found",
            "ai-recompose-commits-text",
        ] {
            let label = super::format_in(super::catalog(language), id, &args);
            assert!(label.contains("21"), "{language:?} {id}: {label}");
        }
    }
}

#[test]
fn file_counts_use_the_selected_languages_plural_rules() {
    for (language, count, expected) in [
        (Language::BrazilianPortuguese, 1, "1 arquivo"),
        (Language::BrazilianPortuguese, 2, "2 arquivos"),
        (Language::Japanese, 2, "2 ファイル"),
        (Language::Polish, 2, "2 pliki"),
        (Language::Polish, 12, "12 plików"),
        (Language::Russian, 21, "21 файл"),
        (Language::Arabic, 2, "ملفان"),
    ] {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("count", count);
        assert_eq!(super::format_in(super::catalog(language), "graph-file-count", &args), expected);
    }
}

#[test]
fn mentions_finds_a_message_whatever_its_values() {
    let _guard = LanguageGuard::acquire();
    for language in Language::OFFERED.iter().copied().chain([Language::Pseudo]) {
        set_language(language);
        let made = crate::tr!("core-system-file-mode-changed", old = "100644", new = "100755");
        assert!(crate::mentions!(&made, "core-system-file-mode-changed", old, new), "{made}");
        assert!(crate::mentions!(&format!("Error: {made}"), "core-system-file-mode-changed", old, new));
        assert!(!crate::mentions!("File mode", "core-system-file-mode-changed", old, new));
        assert!(!crate::mentions!(&made, "core-ai-settings"));
        let error = crate::tr!("core-ai-set-the-api-endpoint-url-in");
        assert!(crate::mentions!(error, "core-ai-settings"), "{error}");
    }
    // A result formatted just before the person picks another language still matches.
    for (from, to) in [(Language::English, Language::French), (Language::French, Language::SimplifiedChinese), (Language::TraditionalChinese, Language::Spanish)] {
        set_language(from);
        let made = crate::tr!("core-git-your-local-changes-are-saved-in", name = "stash@{0}");
        let plain = crate::tr!("core-git-choose-how-to-handle-your-uncommitted");
        set_language(to);
        assert!(crate::mentions!(&made, "core-git-your-local-changes-are-saved-in", name), "{made}");
        assert!(crate::mentions!(plain, "core-git-choose-how-to-handle-your-uncommitted"), "{plain}");
        assert!(!crate::mentions!(plain, "core-git-set-an-upstream-branch-before-pulling"));
        assert!(crate::is_message!(plain, "core-git-choose-how-to-handle-your-uncommitted"));
        assert!(!crate::is_message!(&format!("remote: {plain}"), "core-git-choose-how-to-handle-your-uncommitted"));
    }
}

/// How much of each language is translated. Always passes; run it with `--nocapture` to see.
#[test]
fn translation_coverage() {
    let english = english();
    for directory in translated_directories() {
        let (translated, _) = messages(directory);
        let done = english.keys().filter(|id| translated.contains_key(*id)).count();
        println!("{directory}: {done} of {} messages translated ({:.1}%)", english.len(), 100.0 * done as f64 / english.len().max(1) as f64);
    }
}

/// The workspace's crates, read for `tr!` and `msg!`.
fn source_files() -> Vec<PathBuf> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the crates directory");
    let mut files = Vec::new();
    let mut pending = vec![crates.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).expect("a source directory").filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name != "target" && name != "locales") {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn code_uses() -> Vec<Use> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the crates directory");
    let mut uses = Vec::new();
    for path in source_files() {
        let source = std::fs::read_to_string(&path).expect("a readable source file");
        let (code, strings) = without_comments(&source);
        let name = path.strip_prefix(crates).unwrap_or(&path).display().to_string().replace('\\', "/");
        // `mentions!` and `is_message!` take the text first; `mentions!` names the message's
        // variables after the id.
        for (macro_name, has_arguments) in [("tr!(", true), ("msg!(", false), ("mentions!(", true), ("is_message!(", false)] {
            let mut from = 0;
            while let Some(found) = code[from..].find(macro_name) {
                let start = from + found;
                from = start + macro_name.len();
                // `ptr!(` isn't `tr!(`, and neither is text in a string.
                if code[..start].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') || strings.iter().any(|string| string.contains(&start)) {
                    continue;
                }
                let line = code[..start].matches('\n').count() + 1;
                let place = format!("{name}:{line}");
                let Some(mut arguments) = macro_arguments(&code[from..]) else {
                    uses.push(Use { place, id: "(unreadable macro call)".into(), arguments: None });
                    continue;
                };
                // The macros' own definitions.
                if arguments.first().is_some_and(|first| first.starts_with('$')) {
                    continue;
                }
                if macro_name == "is_message!(" {
                    arguments.remove(0);
                }
                if macro_name == "mentions!(" {
                    arguments.remove(0);
                    for name in arguments.iter_mut().skip(1) {
                        *name = format!("{name} = {name}");
                    }
                }
                let id = arguments.first().and_then(|first| first.strip_prefix('"')).and_then(|first| first.strip_suffix('"'));
                let Some(id) = id else {
                    uses.push(Use { place, id: format!("(not a literal id: {})", arguments.first().map_or("", String::as_str)), arguments: None });
                    continue;
                };
                let names: BTreeSet<String> = arguments[1..].iter().filter_map(|argument| argument.split_once('=').map(|(name, _)| name.trim().to_owned())).collect();
                uses.push(Use { place, id: id.to_owned(), arguments: has_arguments.then_some(names).filter(|names| !names.is_empty()) });
            }
        }
    }
    uses
}

/// The source without comments, and the byte ranges of its string literals.
fn without_comments(source: &str) -> (String, Vec<std::ops::Range<usize>>) {
    let bytes: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut strings = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        let next = bytes.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < bytes.len() && bytes[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < bytes.len() {
                if bytes[i] == '/' && bytes.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == '*' && bytes.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    if bytes[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        if c == 'r' && !i.checked_sub(1).is_some_and(|before| bytes[before].is_alphanumeric() || bytes[before] == '_') {
            let hashes = bytes[i + 1..].iter().take_while(|c| **c == '#').count();
            if bytes.get(i + 1 + hashes) == Some(&'"') {
                let close: Vec<char> = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
                let body = i + 2 + hashes;
                let end = (body..bytes.len()).find(|&j| bytes[j..].starts_with(&close)).map_or(bytes.len(), |j| j + close.len());
                let begin = out.len();
                out.extend(&bytes[i..end]);
                strings.push(begin..out.len());
                i = end;
                continue;
            }
        }
        if c == '"' {
            let end = string_end(&bytes, i);
            let begin = out.len();
            out.extend(&bytes[i..end]);
            strings.push(begin..out.len());
            i = end;
            continue;
        }
        // A char literal ('"', '\'') or a lifetime ('a).
        if c == '\''
            && let Some(end) = (i + 2..(i + 12).min(bytes.len())).find(|&j| bytes[j] == '\'' && (bytes[j - 1] != '\\' || bytes[j - 2] == '\\'))
            && (end == i + 2 || bytes[i + 1] == '\\')
        {
            out.extend(&bytes[i..=end]);
            i = end + 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    (out, strings)
}

/// The index just past the string literal opening at `start`.
fn string_end(chars: &[char], start: usize) -> usize {
    let mut i = start + 1;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 2,
            '"' => return i + 1,
            _ => i += 1,
        }
    }
    chars.len()
}

/// A macro call's top-level arguments, from just after its `(`.
fn macro_arguments(rest: &str) -> Option<Vec<String>> {
    let chars: Vec<char> = rest.chars().collect();
    let mut arguments = Vec::new();
    let mut current = String::new();
    let mut depth = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '"' => {
                let end = string_end(&chars, i);
                current.extend(&chars[i..end]);
                i = end;
                continue;
            }
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => {
                if !current.trim().is_empty() {
                    arguments.push(current.trim().to_owned());
                }
                return Some(arguments);
            }
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                arguments.push(current.trim().to_owned());
                current.clear();
                i += 1;
                continue;
            }
            _ => {}
        }
        current.push(c);
        i += 1;
    }
    None
}
