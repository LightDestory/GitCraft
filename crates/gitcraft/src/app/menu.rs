//! The File, Edit, View and Help menus (craft-menu), with GitCraft's items, order and
//! shortcuts. Items run the same commands as the keys and the command palette (see `keys.rs`).

use super::App;
use super::icons::Icon;
use gitcraft_core::diagnostics::{GitSource, GitVersion};
use std::sync::{Arc, Mutex};
use craft_menu::{CommandRef, Gate, Item, ItemRole, LayoutOptions, Menu, MenuBar, MenuBarUi, MenuRole, Node, Target};
use crate::app::theme::text;

pub const MOD: &str = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };
pub const REPO_URL: &str = "https://github.com/MystifiedSky/GitCraft";
pub const RELEASES_URL: &str = "https://github.com/MystifiedSky/GitCraft/releases";
const ISSUES_URL: &str = "https://github.com/MystifiedSky/GitCraft/issues/new/choose";
const LICENSE_URL: &str = "https://github.com/MystifiedSky/GitCraft/blob/main/LICENSE";
/// The license's short name, shown in About GitCraft.
const LICENSE: &str = "GPL-3.0";

/// What the build script recorded about this build; empty when it couldn't tell.
const BUILD_COMMIT: &str = env!("GITCRAFT_COMMIT");
const BUILD_DATE: &str = env!("GITCRAFT_BUILD_DATE");
const BUILD_TARGET: &str = env!("GITCRAFT_TARGET");
const BUILD_RUSTC: &str = env!("GITCRAFT_RUSTC");
const DEBUG_BUILD: bool = cfg!(debug_assertions);
const DISCORD_URL: &str = "https://discord.gg/BsUgBu65YG";

/// The app icon, shown in About.
const APP_MARK: &[u8] = include_bytes!("../../../../icons/128x128.png");

/// The labels the menu layout writes itself, in the interface language. The layout labels the
/// system items it moves or adds in English unless the app maps them; the app's own items are
/// already translated, but Quit (or Exit on Windows) is taken out of File, moved last and
/// relabelled by the layout.
fn layout_label(english: &'static str) -> String {
    match english {
        "Quit" | "Quit {app}" => tr!("app-quit").to_owned(),
        "Exit" => tr!("app-exit").to_owned(),
        "About {app}" => tr!("app-about-gitcraft").to_owned(),
        "Preferences…" | "Settings…" => tr!("app-preferences").to_owned(),
        "Preferences" | "Settings" => tr!("app-preferences-2").to_owned(),
        "File" => tr!("app-file").to_owned(),
        "Edit" => tr!("app-edit").to_owned(),
        "View" => tr!("app-view").to_owned(),
        "Help" => tr!("app-help").to_owned(),
        "Language" => tr!("prefs-language").to_owned(),
        _ => english.to_owned(),
    }
}

/// The layout options, with the labels above instead of the layout's English ones.
fn layout_options() -> LayoutOptions<'static> {
    LayoutOptions { app_name: "GitCraft", label: &layout_label, extra_shortcuts: &[] }
}

impl App {
    /// A menu item running `command`, with its key when it has one.
    fn item(&self, command: &str, label: &str) -> Item {
        let it = Item::new(CommandRef::new(command), label);
        match self.keys_of(command).and_then(|k| super::keys::chord(&k)) {
            Some(c) => it.shortcut(c),
            None => it,
        }
    }

    fn menus(&self) -> MenuBar {
        let repo = self.active_tab().and_then(|t| t.path()).is_some();
        let s = &self.settings;
        let editor = super::external_tools::editor_name(&s.string("externalEditor", "vscode"));
        let i = |id: &str, label: &str| -> Node { self.item(id, label).into() };
        let on = |id: &str, label: &str, enabled: bool| -> Node { self.item(id, label).enabled(enabled).into() };
        let update = match self.update.checked_at {
            Some(at) if at.elapsed().as_secs() < 60 => tr!("app-check-for-updates-checked-just-now").to_owned(),
            Some(at) => tr!("app-check-for-updates-checked-minutes-ago", minutes = at.elapsed().as_secs() / 60),
            None => tr!("app-check-for-updates").to_owned(),
        };
        let file = vec![
            i("nav:newTab", tr!("app-new-tab")),
            i("nav:closeTab", tr!("app-close-tab")),
            on("nav:reopenTab", tr!("app-reopen-closed-tab"), !self.closed.is_empty()),
            Node::Separator,
            i("nav:clone", tr!("app-clone-repo")),
            i("nav:init", tr!("app-init-repo")),
            i("nav:openRepo", tr!("app-open-repo")),
            i("app.window", tr!("app-open-repo-in-new-window")),
            i("nav:repoManagement", tr!("app-open-repo-management")),
            i("nav:workspaceManager", tr!("app-manage-workspaces")),
            on("repo:openInEditor", &tr!("app-open-repo-in", editor = editor), repo),
            Node::Separator,
            on("repo:terminal", tr!("app-open-external-terminal"), repo),
            on("repo:fileManager", tr!("app-open-in-file-manager"), repo),
            Node::Separator,
            on("repo:history", tr!("app-file-history-blame"), repo),
            Node::Separator,
            i("ui:settings", tr!("app-preferences")),
            Node::Separator,
            self.item("app.update", &update).into(),
            i("app.sign_out", tr!("app-sign-out")),
            self.item("app.exit", tr!("app-exit")).role(ItemRole::Quit).into(),
        ];
        let edit = vec![on("repo:undo", tr!("app-undo"), repo), on("repo:redo", tr!("app-redo"), repo)];
        let view = vec![
            self.item("ui:leftPanel", tr!("app-show-left-panel")).check(s.flag("showLeft", true)).into(),
            self.item("ui:detailPanel", tr!("app-show-commit-details-panel")).check(s.flag("showRight", true)).into(),
            self.item("ui:detailPanelBottom", tr!("app-commit-details-below-graph")).check(s.flag("rightPanelBottom", false)).into(),
            self.item("ui:toolbarLabels", tr!("app-show-toolbar-labels")).check(s.flag("toolbarLabels", true)).into(),
            self.item("ui:menusInTitleBar", tr!("app-show-menus-in-title-bar")).check(s.flag("menusInTitleBar", true)).into(),
            self.item("ui:terminalPanel", tr!("app-show-terminal-panel")).check(s.flag("showTerminal", false)).into(),
            Node::Separator,
            i("ui:zoomIn", tr!("app-increase-zoom")),
            i("ui:zoomOut", tr!("app-decrease-zoom")),
            i("ui:zoomReset", tr!("app-reset-zoom-2")),
            Node::Separator,
            i("ui:fullscreen", tr!("app-toggle-full-screen")),
            i("ui:activityLog", tr!("app-activity-log-2")),
        ];
        let help = vec![
            i("palette:toggle", tr!("app-command-palette")),
            i("ui:shortcuts", tr!("app-keyboard-shortcuts-2")),
            i("help.guided_demo", tr!("app-guided-sample-workflows-2")),
            i("help.plan", tr!("app-feature-plan-2")),
            i("help.diagnostics", tr!("app-copy-diagnostics")),
            i("ui:activityLog", tr!("app-view-activity-logs")),
            Node::Separator,
            i("help.release_notes", tr!("app-view-release-notes")),
            i("help.discord", tr!("app-join-discord")),
            i("help.about", tr!("app-about-gitcraft")),
        ];
        MenuBar {
            menus: vec![
                Menu::new(tr!("app-file"), file).role(MenuRole::File),
                Menu::new(tr!("app-edit"), edit).role(MenuRole::Edit),
                Menu::new(tr!("app-view"), view).role(MenuRole::View),
                Menu::new(tr!("app-help"), help).role(MenuRole::Help),
            ],
            documents: Vec::new(),
        }
    }

    /// The 26 px menu row under the title bar, when the menus are not in it.
    pub(super) fn menu_bar(&mut self, ui: &mut egui::Ui) {
        let c = super::theme::p();
        egui::Panel::top("menu_bar")
            .exact_size(26.0)
            .frame(egui::Frame::new().fill(c.menubar).inner_margin(egui::Margin::symmetric(2, 0)))
            .show_separator_line(false)
            .show(ui, |ui| self.menu_row(ui));
    }

    /// The File, Edit, View and Help menus, on one row of the title bar (`menusInTitleBar`).
    /// Returns the room the titles took.
    pub(super) fn menu_row(&mut self, ui: &mut egui::Ui) -> egui::Rect {
        let ctx = ui.ctx().clone();
        let (shown, used) = ui
            .horizontal_centered(|ui| {
                // The menus stay in the window on every system, laid out as on Windows and Linux.
                let target = if cfg!(windows) { Target::Windows } else { Target::Linux };
                let bar = craft_menu::desktop_layout(&self.menus(), target, &layout_options()).bar;
                let gate = Gate { modal: self.dialog.is_some(), recording_shortcut: self.recording.is_some(), text_editing: ctx.egui_wants_keyboard_input() };
                let rows = row_icons(&bar);
                let painted = painted_shapes(&ctx);
                let shown = MenuBarUi::new(&bar).style(bar_style(ui)).gate(gate).shrink_to_fit(f32::INFINITY).show(ui);
                paint_row_icons(&ctx, &painted, &rows);
                (shown, ui.min_rect())
            })
            .inner;
        for command in shown {
            self.run(&ctx, &command.id);
        }
        used
    }

    /// Run a menu item: commands of the command list, and the items only the menus have.
    pub(super) fn run(&mut self, ctx: &egui::Context, id: &str) {
        match id {
            "repo.file_manager" | "repo:fileManager" => {
                if let Some(path) = self.active_tab().and_then(|t| t.path()).map(str::to_owned)
                    && let Err(e) = gitcraft_core::shell::open_path(std::path::Path::new(&path))
                {
                    self.toast(false, e);
                }
            }
            "app.exit" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            "app.window" => self.open_in_new_window(),
            "app.update" => self.check_for_updates(),
            "app.sign_out" => self.sign_out_all(),
            "ui:detailPanelBottom" => self.settings.toggle("rightPanelBottom", false),
            "help.plan" => self.plan_dialog(),
            "help.guided_demo" => self.guided_sample_dialog(),
            "help.diagnostics" => self.copy_diagnostics(ctx),
            "help.release_notes" => self.open_url(RELEASES_URL),
            "help.discord" => self.open_url(DISCORD_URL),
            "help.about" => self.about_dialog(),
            other if super::keys::command(other).is_some() => self.run_command(other),
            _ => {}
        }
    }

    pub(super) fn open_url(&mut self, url: &str) {
        if let Err(e) = gitcraft_core::shell::open_external(url) {
            self.toast(false, e);
        }
    }

    /// Gather the diagnostics report away from the window (it runs Git) and copy it.
    fn copy_diagnostics(&mut self, ctx: &egui::Context) {
        let ctx = ctx.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            let report = gitcraft_core::diagnostics::report(super::VERSION);
            ctx.copy_text(report);
            inbox.send(true, tr!("app-diagnostics-copied"));
            ctx.request_repaint();
        });
    }

    /// The app's mark, name and version, links to the project, and what the build and the system are,
    /// with a button that copies the details for a bug report.
    pub(crate) fn about_dialog(&mut self) {
        use super::theme::{size, space};
        use super::widgets::{self, Kind, Tip};
        // Reading Git's version runs Git, so it is read away from the window.
        let git: Arc<Mutex<Option<GitVersion>>> = Arc::default();
        {
            let (git, ctx) = (git.clone(), self.ctx.clone());
            std::thread::spawn(move || {
                let version = gitcraft_core::diagnostics::git_version();
                *git.lock().unwrap_or_else(|e| e.into_inner()) = Some(version);
                ctx.request_repaint();
            });
        }
        let settings_folder = gitcraft_core::paths::config_dir();
        let draw = move |app: &mut super::App, ui: &mut egui::Ui| {
            let c = super::theme::p();
            let git = git.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let scale = super::App::zoom_label(app.settings.zoom());
            let language = gitcraft_l10n::language().name();
            let mut open: Option<String> = None;
            ui.vertical_centered(|ui| {
                ui.add_space(space::SM);
                ui.add(egui::Image::from_bytes("bytes://gitcraft-mark.png", APP_MARK).fit_to_exact_size(egui::vec2(48.0, 48.0)));
                ui.add_space(space::SM);
                ui.label(egui::RichText::new("GitCraft").font(super::fonts::bold(text::PAGE)).color(c.white(1.0)));
                ui.add_space(space::XS);
                let version = tr!("app-about-version", version = super::VERSION);
                let badges = widgets::badge_size(ui, &version) + if DEBUG_BUILD { space::XS + widgets::badge_size(ui, tr!("app-debug-build")) } else { 0.0 };
                centred_row(ui, badges, |ui| {
                    ui.spacing_mut().item_spacing.x = space::XS;
                    widgets::badge(ui, &version, widgets::Tone::Neutral);
                    if DEBUG_BUILD {
                        widgets::badge(ui, tr!("app-debug-build"), widgets::Tone::Accent);
                    }
                });
                ui.add_space(space::SM);
                ui.add(egui::Label::new(egui::RichText::new(tr!("app-a-graphical-git-client-built-with")).size(text::SMALL).color(c.fg3)).wrap());
                ui.add_space(space::MD);
                // The project's pages, centred when they fit on one line and wrapped when they don't.
                let links = [
                    (Icon::Github, tr!("app-github-repository"), REPO_URL),
                    (Icon::Tag, tr!("app-release-notes"), RELEASES_URL),
                    (Icon::CircleDot, tr!("app-report-an-issue"), ISSUES_URL),
                    (Icon::FileText, LICENSE, LICENSE_URL),
                ];
                let gap = space::SM;
                let width: f32 = links.iter().map(|(icon, label, _)| widgets::button_width(ui, Some(*icon), label, size::CONTROL_SM)).sum::<f32>() + gap * (links.len() - 1) as f32;
                centred_row(ui, width, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
                    for (icon, label, url) in links {
                        let tip = if url == LICENSE_URL { tr!("app-license") } else { label };
                        if widgets::button(ui, Kind::Default, Some(icon), label, size::CONTROL_SM, true).tip(tip).clicked() {
                            open = Some(url.to_owned());
                        }
                    }
                });
            });
            ui.add_space(space::LG);
            let unknown = tr!("app-unknown");
            let or_unknown = |value: &'static str| if value.is_empty() { unknown } else { value };
            let (git_version, git_source) = match &git {
                Some((version, source)) => (version.as_deref().unwrap_or(unknown), match source {
                    GitSource::Path => tr!("app-about-git-source-path"),
                    GitSource::Configured => tr!("app-about-git-source-configured"),
                }),
                None => (tr!("app-checking"), tr!("app-checking")),
            };
            let folder = settings_folder.display().to_string();
            // The version and the debug profile are the badges under the name.
            if group(ui, tr!("app-about-build"), "about_build", |_| {}, |ui, row| {
                row(ui, tr!("app-about-commit"), if BUILD_COMMIT.is_empty() { Value::Text(unknown) } else { Value::Link(BUILD_COMMIT, tr!("app-about-open-commit")) });
                row(ui, tr!("app-about-built"), Value::Text(or_unknown(BUILD_DATE)));
                row(ui, tr!("app-about-target"), Value::Code(or_unknown(BUILD_TARGET)));
                row(ui, tr!("app-about-compiler"), Value::Code(or_unknown(BUILD_RUSTC)));
            }).is_some() {
                open = Some(format!("{REPO_URL}/commit/{BUILD_COMMIT}"));
            }
            ui.add_space(space::LG);
            let mut copy = false;
            let open_folder = group(ui, tr!("app-about-system"), "about_system", |ui| {
                copy = widgets::button(ui, Kind::Default, Some(Icon::Copy), tr!("app-copy-details"), size::CONTROL_SM, true).tip(tr!("app-copy-details-tip")).clicked();
            }, |ui, row| {
                row(ui, tr!("app-about-os"), Value::Text(os_name()));
                row(ui, tr!("app-about-architecture"), Value::Code(std::env::consts::ARCH));
                row(ui, tr!("app-about-git"), Value::Text(git_version));
                row(ui, tr!("app-about-git-executable"), Value::Text(git_source));
                row(ui, tr!("app-about-language"), Value::Text(language));
                row(ui, tr!("app-about-scale"), Value::Text(&scale));
                row(ui, tr!("app-about-settings-folder"), Value::Link(&folder, tr!("app-about-open-settings-folder")));
            }).is_some();
            ui.add_space(space::SM);
            if copy {
                ui.ctx().copy_text(about_details(git.as_ref(), language, &scale));
                app.toast(true, tr!("app-details-copied"));
            }
            if let Some(url) = open {
                app.open_url(&url);
            }
            if open_folder && let Err(error) = gitcraft_core::shell::open_path(&settings_folder) {
                app.toast(false, error);
            }
            false
        };
        self.dialog = Some(super::dialogs::Dialog::new(tr!("app-about-gitcraft"), super::dialogs::Body::Custom(Box::new(draw))).width(520.0).no_cancel());
    }
}

/// A value in About GitCraft's grids.
enum Value<'a> {
    Text(&'a str),
    /// Git data and identifiers, in monospace.
    Code(&'a str),
    /// A value that opens something, with the tooltip that says what.
    Link(&'a str, &'a str),
}

/// Lay out `add` centred when it is `width` wide and fits, and wrapped from the left when it doesn't.
fn centred_row(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let room = ui.available_width();
    ui.horizontal_wrapped(|ui| {
        if width < room {
            ui.add_space((room - width) / 2.0);
        }
        add(ui);
    });
}

/// A heading, with `actions` at its right end, over a two-column grid of labels and values. Returns
/// `Some` when a link value was clicked.
fn group(ui: &mut egui::Ui, heading: &str, id: &str, actions: impl FnOnce(&mut egui::Ui), rows: impl FnOnce(&mut egui::Ui, &mut dyn FnMut(&mut egui::Ui, &str, Value))) -> Option<()> {
    use super::widgets::Tip;
    let c = super::theme::p();
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = super::theme::size::CONTROL_SM;
        ui.label(egui::RichText::new(heading).font(super::fonts::semibold(text::CAPTION)).color(c.fg2));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), actions);
    });
    ui.add_space(super::theme::space::XS);
    let mut clicked = None;
    egui::Grid::new(id).num_columns(2).spacing([super::theme::space::LG, super::theme::space::XS]).min_col_width(120.0).show(ui, |ui| {
        let mut row = |ui: &mut egui::Ui, label: &str, value: Value| {
            ui.label(egui::RichText::new(label).size(text::SMALL).color(c.fg3));
            match value {
                Value::Text(v) => { ui.add(egui::Label::new(egui::RichText::new(v).size(text::SMALL).color(c.fg)).truncate()).tip(v); }
                Value::Code(v) => { ui.add(egui::Label::new(egui::RichText::new(v).font(egui::FontId::monospace(text::CODE_SM)).color(c.fg)).truncate()).tip(v); }
                Value::Link(v, tip) => if super::widgets::link(ui, v, text::SMALL).tip(tip).clicked() { clicked = Some(()); },
            }
            ui.end_row();
        };
        rows(ui, &mut row);
    });
    clicked
}

/// The operating system's name as people know it.
fn os_name() -> &'static str {
    match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    }
}

/// About GitCraft's details as plain text for a bug report. The labels stay English, like the
/// diagnostics report, so that maintainers can read every report.
fn about_details(git: Option<&GitVersion>, language: &str, scale: &str) -> String {
    let known = |value: &str| if value.is_empty() { "unknown".to_owned() } else { value.to_owned() };
    let (git_version, git_source) = git.map_or(("not checked yet".to_owned(), "unknown"), |(version, source)| (version.clone().unwrap_or_else(|| "unknown".to_owned()), source.report_label()));
    format!(
        "GitCraft {}\nCommit: {}\nBuilt: {}\nTarget: {}\nProfile: {}\nCompiler: {}\nOS: {} ({})\nGit: {}\nGit executable: {}\nInterface language: {}\nInterface scale: {}\n",
        super::VERSION, known(BUILD_COMMIT), known(BUILD_DATE), known(BUILD_TARGET), if DEBUG_BUILD { "debug" } else { "release" },
        known(BUILD_RUSTC), os_name(), std::env::consts::ARCH, git_version, git_source, language, scale,
    )
}

/// Where a row's label starts, from the start of its text: after the one column that holds an
/// item's icon or, for a check item that is on, its check mark, and a gap, as in the other menus
/// (`widgets::menu_row`).
const LABEL_X: f32 = super::theme::size::CHECK + 6.0;

/// The mark craft-menu writes before a check item's label when it is on. craft-menu draws marks as
/// text, so the mark is a space that only tells the row apart ([`paint_row_icons`] paints the
/// accent check icon over it, as the other menus show it); labels never start with a space.
const CHECK_MARK: char = ' ';

/// The menu bar's look. Every row keeps a mark column as wide as the widest mark, so the radio mark
/// (the menus have no radio items) is padded to reserve room for the icons and check marks.
fn bar_style(ui: &egui::Ui) -> craft_menu::BarStyle {
    let mut bar = craft_menu::BarStyle::from_style(ui.style());
    bar.check_mark = CHECK_MARK.to_string();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let width = |s: &str| ui.painter().layout_no_wrap(format!("{s} "), font.clone(), egui::Color32::PLACEHOLDER).size().x;
    let mut radio = "•".to_owned();
    while width(&radio) < LABEL_X && radio.len() < 64 {
        radio.push(' ');
    }
    bar.radio_mark = radio;
    bar
}

/// What a row shows in its leading column.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lead {
    /// A File, Edit or Help item's icon.
    Icon(Icon),
    /// A check item's mark, shown while it is on.
    Check,
}

/// The icon before a File, Edit or Help item.
fn item_icon(command: &str) -> Option<Icon> {
    Some(match command {
        "nav:newTab" => Icon::Plus,
        "nav:closeTab" => Icon::X,
        "nav:reopenTab" => Icon::RotateCcw,
        "nav:clone" => Icon::Download,
        "nav:init" => Icon::SquarePlus,
        "nav:openRepo" => Icon::FolderOpen,
        "app.window" => Icon::AppWindow,
        "nav:repoManagement" => Icon::FolderTree,
        "nav:workspaceManager" => Icon::Layers,
        "repo:openInEditor" => Icon::Code,
        "repo:terminal" => Icon::SquareTerminal,
        "repo:fileManager" => Icon::Folder,
        "repo:history" => Icon::History,
        "ui:settings" => Icon::Settings,
        "app.update" => Icon::CloudDownload,
        "app.sign_out" => Icon::LogOut,
        "app.exit" => Icon::Power,
        "repo:undo" => Icon::Undo2,
        "repo:redo" => Icon::Redo2,
        "palette:toggle" => Icon::Zap,
        "ui:shortcuts" => Icon::Keyboard,
        "help.guided_demo" => Icon::Play,
        "help.plan" => Icon::Map,
        "help.diagnostics" => Icon::Copy,
        "ui:activityLog" => Icon::List,
        "help.release_notes" => Icon::Gift,
        "help.discord" => Icon::MessageSquare,
        "help.about" => Icon::Info,
        _ => return None,
    })
}

/// The labels of the menu bar's items and what each shows in the leading column: File, Edit and
/// Help items their icons, check items (View's) the check mark while on.
fn row_icons(bar: &MenuBar) -> Vec<(String, Lead)> {
    fn walk(nodes: &[Node], icons: bool, out: &mut Vec<(String, Lead)>) {
        for node in nodes {
            match node {
                Node::Item(it) => {
                    let lead = match it.kind.checked() {
                        Some(_) => Some(Lead::Check),
                        None => item_icon(&it.command.id).filter(|_| icons).map(Lead::Icon),
                    };
                    out.extend(lead.map(|lead| (it.label.clone(), lead)));
                }
                Node::Submenu { children, .. } => walk(children, icons, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for menu in &bar.menus {
        walk(&menu.children, matches!(menu.role, MenuRole::File | MenuRole::Edit | MenuRole::Help), &mut out);
    }
    out
}

/// How many shapes each layer held before the menus were drawn, so that only the menus' own text
/// is looked at after.
fn painted_shapes(ctx: &egui::Context) -> Vec<(egui::LayerId, usize)> {
    let layers: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().filter(|l| l.order == egui::Order::Foreground).collect());
    ctx.graphics(|g| layers.into_iter().map(|l| (l, g.get(l).map_or(0, |list| list.all_entries().len()))).collect())
}

/// Whether `shown`, a row's text as craft-menu wrote it, is the row of `label`, and whether it
/// carries the check mark. The text may also carry a mnemonic in brackets ("開く(O)…") that the label
/// lacks.
fn row_of(shown: &str, label: &str) -> Option<bool> {
    let (marked, shown) = match shown.strip_prefix(CHECK_MARK) {
        Some(rest) => (true, rest),
        None => (false, shown),
    };
    if shown == label {
        return Some(marked);
    }
    let chars: Vec<char> = shown.chars().collect();
    let at = chars.windows(3).position(|w| w[0] == '(' && w[1].is_ascii_alphanumeric() && w[2] == ')')?;
    (chars[..at].iter().chain(&chars[at + 3..]).collect::<String>() == label).then_some(marked)
}

/// Paint the items' icons and check marks in the column craft-menu leaves before the labels
/// ([`bar_style`]). craft-menu draws a row's text alone, so the rows are found by their text among
/// the shapes the menus painted. Icons take the text's colour (dimmed when the item is disabled, lit
/// when it is hovered); check marks are the accent check icon, as in the other menus.
fn paint_row_icons(ctx: &egui::Context, before: &[(egui::LayerId, usize)], rows: &[(String, Lead)]) {
    fn texts(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(egui::epaint::TextShape, egui::Rect)>) {
        match shape {
            egui::Shape::Text(text) => out.push((text.clone(), clip)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| texts(s, clip, out)),
            _ => {}
        }
    }
    let layers: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().filter(|l| l.order == egui::Order::Foreground).collect());
    for layer in layers {
        let skip = before.iter().find(|(l, _)| *l == layer).map_or(0, |(_, n)| *n);
        let mut found = Vec::new();
        ctx.graphics(|g| {
            if let Some(list) = g.get(layer) {
                list.all_entries().skip(skip).for_each(|c| texts(&c.shape, c.clip_rect, &mut found));
            }
        });
        for (text, clip) in found {
            let Some((lead, marked)) = rows.iter().find_map(|(label, lead)| Some((*lead, row_of(text.galley.text(), label)?))) else { continue };
            let ink = text.override_text_color.unwrap_or(text.fallback_color);
            let (icon, color) = match lead {
                Lead::Icon(icon) => (icon, ink),
                Lead::Check if marked => (Icon::Check, super::theme::ACCENT.gamma_multiply(ink.a() as f32 / 255.0)),
                Lead::Check => continue,
            };
            let color = color.gamma_multiply(text.opacity_factor);
            let y = text.pos.y + text.galley.rect.center().y;
            let size = super::theme::size::CHECK;
            let rect = egui::Rect::from_min_size(egui::pos2(text.pos.x, y - size / 2.0), egui::vec2(size, size));
            let mut ui = egui::Ui::new(ctx.clone(), egui::Id::unique(("menu_icon", layer)), egui::UiBuilder::new().layer_id(layer).max_rect(clip));
            ui.set_clip_rect(clip);
            super::icons::paint(&ui, rect, icon, super::theme::size::ICON, color);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_details_name_the_build_and_the_system() {
        let git = (Some("git version 2.47.1".to_owned()), gitcraft_core::diagnostics::GitSource::Path);
        let text = super::about_details(Some(&git), "English", "100%");
        for expected in [super::super::VERSION, std::env::consts::ARCH, super::os_name(), "git version 2.47.1", "System PATH", "Interface scale: 100%"] {
            assert!(text.contains(expected), "{expected} missing from:\n{text}");
        }
        let target = if super::BUILD_TARGET.is_empty() { "unknown" } else { super::BUILD_TARGET };
        assert!(text.contains(&format!("Target: {target}")), "{text}");
        assert!(super::about_details(None, "English", "100%").contains("Git: not checked yet"));
    }

    use super::*;
    use gitcraft_l10n::{Language, set_language};

    fn file_menu_labels(target: Target) -> Vec<String> {
        let bar = MenuBar {
            menus: vec![Menu::new(tr!("app-file"), vec![Node::Item(Item::new("app.exit", tr!("app-exit")).role(ItemRole::Quit))]).role(MenuRole::File)],
            documents: Vec::new(),
        };
        let laid = craft_menu::desktop_layout(&bar, target, &layout_options());
        let file = laid.bar.menus.iter().find(|menu| menu.role == MenuRole::File).expect("a File menu");
        file.children
            .iter()
            .filter_map(|node| match node {
                Node::Item(item) => Some(item.label.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_layout_writes_the_quit_item_in_the_interface_language() {
        let before = gitcraft_l10n::language();
        set_language(Language::French);
        assert_eq!(file_menu_labels(Target::Linux).last().map(String::as_str), Some("Quitter"));
        assert_eq!(file_menu_labels(Target::Windows).last().map(String::as_str), Some("Quitter"));
        set_language(Language::English);
        assert_eq!(file_menu_labels(Target::Linux).last().map(String::as_str), Some("Quit"));
        assert_eq!(file_menu_labels(Target::Windows).last().map(String::as_str), Some("Exit"));
        set_language(before);
    }

    #[test]
    fn every_file_edit_and_help_item_has_an_icon() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let bar = craft_menu::desktop_layout(&app.menus(), Target::Linux, &layout_options()).bar;
        for menu in bar.menus.iter().filter(|m| matches!(m.role, MenuRole::File | MenuRole::Edit | MenuRole::Help)) {
            for node in &menu.children {
                if let Node::Item(it) = node {
                    assert!(item_icon(&it.command.id).is_some(), "{} has no icon", it.command.id);
                }
            }
        }
        assert!(!row_icons(&bar).is_empty());
    }

    #[test]
    fn a_row_is_found_by_its_label_with_a_check_mark_or_a_mnemonic() {
        assert_eq!(row_of("Undo", "Undo"), Some(false));
        assert_eq!(row_of(" Show Left Panel", "Show Left Panel"), Some(true));
        assert_eq!(row_of("開く(O)…", "開く…"), Some(false));
        assert_eq!(row_of("文件(F)", "文件"), Some(false));
        assert_eq!(row_of("Undo all", "Undo"), None);
        assert_eq!(row_of("Ctrl+Z", "Undo"), None);
    }

    #[test]
    fn view_items_show_the_check_mark_in_the_icon_column() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let bar = craft_menu::desktop_layout(&app.menus(), Target::Linux, &layout_options()).bar;
        let rows = row_icons(&bar);
        assert!(rows.contains(&(tr!("app-show-left-panel").to_owned(), Lead::Check)));
        assert!(rows.contains(&(tr!("app-undo").to_owned(), Lead::Icon(Icon::Undo2))));
    }
}
