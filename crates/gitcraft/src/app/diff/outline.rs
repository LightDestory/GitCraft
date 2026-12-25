//! Document-local declarations from the syntax grammar with a line-based fallback.
use super::{FileRevision, Ui, VIRTUAL_PREVIEW_THRESHOLD, highlight};
use regex::Regex;
use std::sync::{LazyLock, mpsc};

#[derive(Default)]
pub struct Outline {
    pub open: bool,
    pub(super) selected: Option<(usize, usize)>,
    query: String,
    pending: Option<(FileRevision, mpsc::Receiver<Vec<Symbol>>)>,
    ready: Option<(FileRevision, Vec<Symbol>)>,
    filtered: Vec<usize>,
    filtered_query: Option<String>,
}

struct Symbol {
    line: usize,
    column: usize,
    label: String,
    search: String,
}

const LIMIT: usize = 5000;

fn collect(file: &str, text: &str) -> Vec<Symbol> {
    static DECL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"^(?:(?:pub(?:\([^)]*\))?|export|default|async|public|protected|private|static|abstract|unsafe|open|final|sealed|internal|partial|declare|override|virtual|extern|inline)\s+)*(?:(?:fn|def|function\*?|class|struct|enum|namespace|trait|mod|impl|type|interface|record|func|fun|extension|protocol|object|module|sub|union|const|let(?:\s+ref)?(?:\s+mut)?|var)\s+(?:<[^>]*>\s*|\([^)]*\)\s*)?([\w$]+)|(?:[\w:<>\[\]*&]+\s+)+([\w$]+)\s*\([^;]*\)\s*(?:const\s*)?(?:\{|=>|$))"
    ).expect("outline declaration pattern")
    });
    let md = super::is_markdown(file);
    // Large virtual previews retain the inexpensive line matcher.
    let mut syntax = if !md && text.len() <= VIRTUAL_PREVIEW_THRESHOLD {
        highlight::OutlineSyntax::new(file)
    } else {
        None
    };
    let mut fence = None;
    let mut symbols = Vec::new();
    for (line, raw) in text.split_inclusive('\n').enumerate() {
        // Even blank lines must pass through the grammar to retain multiline state.
        let info = syntax
            .as_mut()
            .map(|parser| parser.line(line, raw))
            .unwrap_or_default();
        let s = raw.trim();
        if s.is_empty() || s.len() > 2048 {
            continue;
        }
        let offset = raw.len() - raw.trim_start().len();
        let name = if md {
            if let Some(marker @ ('~' | '\x60')) = s.chars().next() {
                let rest = s.trim_start_matches(marker);
                let count = s.len() - rest.len();
                match fence {
                    Some((open, width)) if marker == open && count >= width && rest.is_empty() => {
                        fence = None
                    }
                    None if count >= 3 && (marker != '\x60' || !rest.contains(marker)) => {
                        fence = Some((marker, count))
                    }
                    _ => {}
                }
                continue;
            }
            let body = s.trim_start_matches('#');
            if fence.is_some()
                || !(1..=6).contains(&(s.len() - body.len()))
                || !body.starts_with(' ')
            {
                continue;
            }
            offset + s.len() - body.trim_start().len()
        } else if let Some(name) = info.name {
            name
        } else {
            // Control flow followed by a call is not a typed method declaration.
            if info.ignored
                || matches!(
                    s.split_whitespace().next(),
                    Some(
                        "return"
                            | "else"
                            | "if"
                            | "while"
                            | "for"
                            | "throw"
                            | "yield"
                            | "await"
                            | "new"
                            | "match"
                    )
                )
            {
                continue;
            }
            let Some(captures) = DECL.captures(s) else {
                continue;
            };
            let Some(name) = captures.get(1).or_else(|| captures.get(2)) else {
                continue;
            };
            offset + name.start()
        };
        let label = s.chars().take(160).collect::<String>();
        symbols.push(Symbol {
            line,
            column: raw[..name].chars().count(),
            search: label.to_lowercase(),
            label,
        });
        if symbols.len() == LIMIT {
            break;
        }
    }
    symbols
}

impl Outline {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        file: &str,
        text: &str,
        revision: FileRevision,
    ) -> Option<usize> {
        self.selected = None;
        if !self.open {
            return None;
        }
        let width = ui.available_width();
        crate::app::widgets::field(ui, &mut self.query, tr!("diff-filter-symbols"), width, crate::app::theme::size::CONTROL_SM, crate::app::theme::text::SMALL);
        if let Some((at, _)) = self.query.char_indices().nth(128) {
            self.query.truncate(at);
        }
        if let Some((key, rx)) = &self.pending {
            match rx.try_recv() {
                Ok(symbols) => {
                    if *key == revision {
                        self.ready = Some((revision, symbols));
                        self.filtered_query = None;
                    }
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let Some((_, symbols)) = self.ready.as_ref().filter(|(r, _)| *r == revision) else {
            if self.pending.is_none() {
                let (tx, rx) = mpsc::channel();
                self.pending = Some((revision, rx));
                let (file, source, ctx) = (file.to_owned(), text.to_owned(), ui.ctx().clone());
                std::thread::spawn(move || {
                    if tx.send(collect(&file, &source)).is_ok() {
                        ctx.request_repaint();
                    }
                });
            }
            ui.label(egui::RichText::new(tr!("diff-loading")).size(crate::app::theme::text::SMALL).color(crate::app::theme::p().fg3));
            return None;
        };
        if self.filtered_query.as_ref() != Some(&self.query) {
            self.filtered_query = Some(self.query.clone());
            let query = self.query.to_lowercase();
            self.filtered = symbols
                .iter()
                .enumerate()
                .filter_map(|(i, s)| s.search.contains(&query).then_some(i))
                .collect();
        }
        if self.filtered.is_empty() {
            ui.label(tr!("diff-outline-empty"));
        }
        if symbols.len() == LIMIT {
            ui.label(tr!("diff-outline-limit", count = LIMIT));
        }
        let mut jump = None;
        egui::ScrollArea::vertical()
            .id_salt("outline")
            .max_height(140.0)
            .show_rows(
                ui,
                ui.spacing().interact_size.y,
                self.filtered.len(),
                |ui, range| {
                    for &index in &self.filtered[range] {
                        let symbol = &symbols[index];
                        let label = tr!("diff-outline-entry", line = symbol.line + 1, label = symbol.label.as_str());
                        if outline_row(ui, index, &label).clicked() {
                            jump = Some((symbol.line, symbol.column));
                        }
                    }
                },
            );
        self.selected = jump;
        jump.map(|(line, _)| line)
    }
}

/// A row of the outline: a list row with the sidebar highlight and focus ring, its text cut short
/// to fit, and the full text as its tooltip.
fn outline_row(ui: &mut Ui, index: usize, label: &str) -> egui::Response {
    use crate::app::widgets::{self, Tip};
    let c = crate::app::theme::p();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), ui.spacing().interact_size.y), egui::Sense::hover());
    // The highlight goes under the focus ring that `clickable` draws.
    widgets::sidebar_row_bg(ui, rect, false, ui.rect_contains_pointer(rect));
    let response = widgets::clickable(ui, rect, ui.scope_id().with(("outline_row", index)), egui::Role::Button, label, egui::CornerRadius::same(crate::app::theme::radius::SM));
    let x = rect.left() + crate::app::theme::space::SM;
    let galley = widgets::fit(ui, label, egui::FontId::proportional(crate::app::theme::text::BODY), c.fg, rect.right() - crate::app::theme::space::SM - x);
    ui.painter().galley(egui::pos2(x, rect.center().y - galley.size().y / 2.0), galley, c.fg);
    response.tip(label)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outline_collects_only_headings_after_complete_closing_fences() {
        let text =
            "~~~~markdown\n~~~\n## Example\n~~~~ trailing\n## Still hidden\n~~~~~\n## Real\n";
        let symbols = collect("page.md", text);
        assert_eq!(symbols.len(), 1);
        assert_eq!(symbols[0].label, "## Real");
    }

    #[test]
    fn headless_outline_rechecks_filter_after_returning_to_cached_revision() {
        let ctx = egui::Context::default();
        let (tx, rx) = mpsc::channel();
        let base = (1, None);
        let draft = (1, Some(1));
        let text = "fn first() {}\nfn second() {}\n";
        let mut outline = Outline {
            open: true,
            ready: Some((base, collect("a.rs", text))),
            pending: Some((draft, rx)),
            query: "first".into(),
            ..Default::default()
        };
        for (revision, query) in [(base, "first"), (draft, "second"), (base, "second")] {
            outline.query = query.into();
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                outline.show(ui, "a.rs", text, revision);
            });
            out.textures_delta.clear();
        }
        drop(tx);
        assert_eq!(outline.filtered, [1]);
    }

    #[test]
    fn outline_ignores_multiline_comments_strings_and_calls() {
        let rust = "/*\nfn fake() {}\n*/\nconst DOC: &str = r#\"\nfn example() {}\n\"#;\nimpl<T> View<T> {\n    fn render() {}\n}\n";
        let symbols = collect("view.rs", rust);
        assert_eq!(
            symbols.iter().map(|s| s.line).collect::<Vec<_>>(),
            [3, 6, 7]
        );
        assert_eq!(symbols[1].column, 8);
        assert_eq!(symbols[2].column, 7);
        let python = "\"\"\"\nclass Fake:\n\"\"\"\nasync def real():\n    return other()\n";
        let symbols = collect("view.py", python);
        assert_eq!(symbols.len(), 1);
        assert_eq!((symbols[0].line, symbols[0].column), (3, 10));
    }

    #[test]
    fn outline_recognizes_methods_and_uses_character_columns() {
        let ts = "class Store {\n  save(item: string) {\n    run(item);\n    if (ready()) { run(item); }\n  }\n}\n";
        let symbols = collect("store.ts", ts);
        assert_eq!(
            symbols
                .iter()
                .map(|s| (s.line, s.column))
                .collect::<Vec<_>>(),
            [(0, 6), (1, 2)]
        );
        let unicode = collect("unknown.xyz123", "\u{2003}public void Work() {\n");
        assert_eq!(unicode[0].column, 13);
        assert_eq!(collect("page.md", "##  Title")[0].column, 4);
    }

    #[test]
    fn outline_jumps_past_rust_binding_modifiers_including_large_files() {
        let mut code = String::from("    let mut count = 0;\nlet ref mut name = value;\nlet ref item = value;\nlet count = 1;\nfn work() {}\n");
        for large in [false, true] {
            if large {
                code.push_str(&" ".repeat(VIRTUAL_PREVIEW_THRESHOLD));
            }
            let symbols = collect("bindings.rs", &code);
            assert_eq!(symbols.iter().map(|s| s.column).collect::<Vec<_>>(), [12, 12, 8, 4, 3]);
        }
    }

    #[test]
    fn outline_collects_declarations_in_source_order() {
        let text = "// fn skipped()\r\npub(crate) async fn greet() {\r\n  return greet()\r\n}\r\nclass Other {\n  public void Work() {\n  }\n}\n";
        assert_eq!(
            collect("app.rs", text)
                .iter()
                .map(|s| s.line)
                .collect::<Vec<_>>(),
            [1, 4, 5]
        );
        assert_eq!(
            collect("app.py", "async def greet(name):\n    print(name)").len(),
            1
        );
        assert_eq!(
            collect("page.md", "# title\n~~~\n## skip\n~~~\n## section\n").len(),
            2
        );
        assert_eq!(
            collect("many.rs", &"fn a() {}\n".repeat(LIMIT + 1)).len(),
            LIMIT
        );
    }
}
