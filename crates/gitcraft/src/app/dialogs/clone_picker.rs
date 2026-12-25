//! Repository choices live only for this dialog and connection.
use super::super::widgets::Tip;
use super::{App, Dialog, NEXT_TOKEN, Value, Values, hosting};
use gitcraft_core::hosting_api::{self, HostedRepo};

#[derive(Default)]
pub(super) struct Picker {
    source: String,
    manual: String,
    request: u64,
    query: String,
    pub(super) connecting: bool,
    pub(super) state: State,
}

#[derive(Default)]
pub(super) enum State {
    #[default]
    Loading,
    Disconnected,
    Failed(String),
    Ready(Vec<Choice>),
}

pub(super) struct Choice {
    name: String,
    search: String,
    private: bool,
    url: String,
}

fn choice(repo: HostedRepo) -> Option<Choice> {
    // Azure and Bitbucket can include a username. GitCraft already supplies
    // authentication separately. Keep only reviewable web clone addresses.
    let mut url = url::Url::parse(&repo.https_url).ok()?;
    if url.password().is_some() || repo.https_url.chars().any(char::is_control) {
        return None;
    }
    url.set_username("").ok()?;
    let url = gitcraft_core::session::clone_url(url.as_str())?;
    let name = if repo.full_name.trim().is_empty() {
        repo.name
    } else {
        repo.full_name
    };
    if name.trim().is_empty() {
        return None;
    }
    Some(Choice {
        search: name.to_lowercase(),
        name,
        private: repo.private,
        url,
    })
}

fn load(service: &str) -> Result<State, String> {
    if !hosting::has_connection(service)? {
        return Ok(State::Disconnected);
    }
    let mut repos: Vec<_> = hosting_api::repositories(service)?
        .into_iter()
        .filter_map(choice)
        .collect();
    repos.sort_by(|a, b| a.search.cmp(&b.search).then(a.url.cmp(&b.url)));
    repos.dedup_by(|a, b| a.url == b.url);
    Ok(State::Ready(repos))
}

impl Picker {
    pub(super) fn manual() -> Self {
        Self {
            source: "url".into(),
            ..Self::default()
        }
    }

    pub(super) fn reset(&mut self, values: &mut Values) {
        self.request = 0;
        self.query.clear();
        self.state = State::Loading;
        if self.source != "url" {
            values.0.remove("url");
        }
    }

    fn switch(&mut self, source: &str, values: &mut Values) {
        if self.source == "url" {
            self.manual = values.text("url");
        }
        self.source = source.to_owned();
        self.reset(values);
        if source == "url" {
            values
                .0
                .insert("url".into(), Value::Text(std::mem::take(&mut self.manual)));
        }
    }

    pub(super) fn matches(&self, source: &str) -> bool {
        self.source == source
    }

    pub(super) fn hosted(&self) -> bool {
        self.source != "url"
    }

    pub(super) fn draw(&mut self, ui: &mut egui::Ui, values: &mut Values, width: f32) {
        let State::Ready(repos) = &self.state else {
            return;
        };
        let current = values.text("url");
        let shown = repos
            .iter()
            .find(|r| r.url == current)
            .map_or_else(|| tr!("dialogs-select").to_owned(), |r| r.name.clone());
        let mut selected = None;
        let combo = egui::ComboBox::from_id_salt(("clone-repositories", self.request))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .width((width - 8.0).max(1.0))
            .height(310.0)
            .truncate()
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.set_width((width - 26.0).max(80.0));
                let input = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .desired_width(f32::INFINITY)
                        .hint_text(tr!("repo-search-repositories")),
                );
                if !input.has_focus() && !input.lost_focus() {
                    input.request_focus();
                }
                let query = self.query.trim().to_lowercase();
                let mut any = false;
                for item in repos.iter().filter(|r| r.search.contains(&query)) {
                    any = true;
                    let label = if item.private {
                        tr!(
                            "dialogs-private-repository-choice",
                            name = item.name.as_str()
                        )
                    } else {
                        item.name.clone()
                    };
                    let response = ui
                        .add(egui::Button::selectable(current == item.url, label).truncate())
                        .tip(&item.url);
                    if response.clicked() {
                        selected = Some(item.url.clone());
                        ui.close();
                    }
                }
                if !any {
                    ui.label(tr!("workspaces-no-repositories-match-the-filter"));
                }
            });
        if combo.inner.is_none() {
            self.query.clear();
        }
        if let Some(url) = selected {
            values.0.insert("url".into(), Value::Text(url));
        }
        let url = values.text("url");
        if !url.is_empty() {
            ui.add(egui::Label::new(&url).truncate())
                .tip(&url);
        }
    }
}

impl App {
    pub(super) fn update_clone_source(&mut self, dialog: &mut Dialog) {
        let Some(picker) = &mut dialog.clone_picker else {
            return;
        };
        let Some((_, source)) = &dialog.sidebar else {
            return;
        };
        if !picker.matches(source) {
            picker.switch(source, &mut dialog.values);
            dialog.error = None;
            dialog.clone_suggestion = None;
        }
        if !picker.hosted() || picker.request != 0 || picker.connecting || dialog.busy.is_some() {
            return;
        }
        let request = NEXT_TOKEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        picker.request = request;
        let token = dialog.token;
        let source = source.clone();
        self.spawn(move || {
            let state = load(&source).unwrap_or_else(State::Failed);
            super::super::Msg::Apply(Box::new(move |app| {
                if let Some(d) = app.dialog.as_mut().filter(|d| d.token == token)
                    && let Some(picker) = &mut d.clone_picker
                    && picker.request == request
                    && picker.matches(&source)
                {
                    picker.state = state;
                }
            }))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(name: &str, url: &str) -> HostedRepo {
        HostedRepo {
            full_name: name.into(),
            https_url: url.into(),
            ..Default::default()
        }
    }

    #[test]
    fn clone_picker_accepts_web_urls_without_embedding_account_details() {
        let item = choice(repo(
            "group/sub/project",
            "https://user@example.org/group/sub/project.git",
        ))
        .unwrap();
        assert_eq!(item.url, "https://example.org/group/sub/project.git");
        for address in [
            "",
            "../folder",
            "file:///some/path",
            "https://user:secret@example.org/r",
            "https://example.org/r?token=test",
        ] {
            assert!(choice(repo("team/project", address)).is_none());
        }
    }

    #[test]
    fn clone_picker_switch_invalidates_selection_and_restores_manual_draft() {
        let mut picker = Picker::manual();
        let mut values = Values::default();
        values.0.insert(
            "url".into(),
            Value::Text("git@example.org:mine/repo".into()),
        );
        picker.switch("github", &mut values);
        assert!(values.text("url").is_empty());
        picker.request = 55;
        picker.query = "old".into();
        values.0.insert(
            "url".into(),
            Value::Text("https://github.com/example/project.git".into()),
        );
        picker.switch("gitlab", &mut values);
        assert_eq!(picker.request, 0);
        assert!(values.text("url").is_empty() && picker.query.is_empty());
        picker.switch("url", &mut values);
        assert_eq!(values.text("url"), "git@example.org:mine/repo");
    }

    #[test]
    fn headless_clone_picker_filters_and_selects_the_right_namespace() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        app.clone_dialog("");
        let d = app.dialog.as_mut().unwrap();
        d.sidebar.as_mut().unwrap().1 = "github".into();
        let picker = d.clone_picker.as_mut().unwrap();
        picker.switch("github", &mut d.values);
        picker.request = 42;
        let expected = "https://github.com/team/demo.git";
        picker.state = State::Ready(vec![
            choice(repo("other/demo", "https://github.com/other/demo.git")).unwrap(),
            choice(repo("team/demo", expected)).unwrap(),
        ]);
        let render = |app: &mut App, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1160.0, 860.0),
                    )),
                    events,
                    ..Default::default()
                },
                |_| app.draw_dialog(&ctx),
            );
            out.textures_delta.clear();
            out.shapes
                .into_iter()
                .filter_map(|shape| match shape.shape {
                    egui::Shape::Text(t) => Some((
                        t.galley.text().to_owned(),
                        t.visual_bounding_rect().center(),
                    )),
                    _ => None,
                })
                .collect::<std::collections::HashMap<_, _>>()
        };
        let click = |app: &mut App, pos| {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            render(app, vec![egui::Event::PointerMoved(pos), button(true)]);
            render(app, vec![button(false)]);
        };
        render(&mut app, vec![]);
        let labels = render(&mut app, vec![]);
        click(&mut app, labels[tr!("dialogs-select")]);
        render(&mut app, vec![]);
        render(&mut app, vec![egui::Event::Text("TEAM".into())]);
        let labels = render(&mut app, vec![]);
        assert!(!labels.contains_key("other/demo"));
        click(&mut app, labels["team/demo"]);
        let dialog = app.dialog.as_ref().unwrap();
        assert_eq!(dialog.values.text("url"), expected);
        assert!(dialog.values.flag("submodules"));
        let token = dialog.token;
        app.dialog.as_mut().unwrap().busy = Some(tr!("dialogs-cloning").into());
        app.refresh_init_connection("github");
        app.cloned(token, String::new(), Err("offline".into()));
        assert!(app.dialog.as_ref().unwrap().busy.is_none());
        assert!(app.dialog.as_ref().unwrap().values.text("url").is_empty());
    }
}
