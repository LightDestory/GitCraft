//! The status bar, the screen of the tab in front (start screen, repository, Launchpad) and
//! the toasts.

use super::widgets::{self, Kind, Tip};
use super::dialogs::{Body, Dialog};
use super::icons::{self, Icon};
use super::menu::RELEASES_URL;
use super::theme::{ACCENT, BAD, GOOD, p};
use super::{App, Msg, TabKind, VERSION, folder_name};
use egui::{CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use gitcraft_core::sample::GuidedWorkflow;
use crate::app::theme::text;

impl App {
    /// The 26 px bar along the bottom of the window.
    pub(super) fn status_bar(&mut self, ui: &mut Ui) {
        let c = p();
        let corners = super::frame::bottom_corners(ui.ctx());
        egui::Panel::bottom("status_bar")
            .exact_size(26.0)
            .frame(egui::Frame::new().fill(c.panel).corner_radius(corners))
            .show_separator_line(false)
            .show(ui, |ui| {
                let bar = ui.max_rect();
                ui.painter().line_segment([bar.left_top() + vec2(0.0, 0.5), bar.right_top() + vec2(0.0, 0.5)], Stroke::new(1.0, c.black(0.3)));
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.horizontal_centered(|ui| {
                    ui.add_space(crate::app::theme::space::XL);
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    let working = self.busy.is_some() || !self.jobs.is_empty() || self.ai_label.is_some();
                    if working {
                        let t = ui.input(|i| i.time) as f32;
                        ui.painter().add(egui::Shape::line((0..=20).map(|k| {
                            let a = t * 6.0 + k as f32 / 20.0 * std::f32::consts::TAU * 0.75;
                            pos2(rect.center().x + 6.0 * a.cos(), rect.center().y + 6.0 * a.sin())
                        }).collect(), Stroke::new(1.5, c.link)));
                        ui.ctx().request_repaint();
                    } else {
                        icons::paint(ui, rect, Icon::Rocket, 14.0, c.white(0.8));
                    }
                    ui.add_space(crate::app::theme::space::SM);
                    let hint = if working { None } else { self.integration_hint() };
                    if let Some((hint, launchpad)) = &hint {
                        let launchpad = *launchpad;
                        let resp = ui.add(egui::Label::new(RichText::new(hint.as_str()).size(text::BODY).color(c.white(0.9))).truncate().sense(Sense::click())).tip(if launchpad { tr!("app-open-the-launchpad") } else { tr!("app-connect-github-gitlab-bitbucket-and-more") });
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            if launchpad {
                                self.open_launchpad();
                            } else {
                                self.open_prefs(Some("integrations"));
                            }
                        }
                    }
                    let text = self.jobs.last().map(|j| j.text.clone()).filter(|t| !t.is_empty()).or_else(|| self.busy.clone()).or_else(|| (!self.ai_reads.is_empty()).then(|| tr!("app-waiting-for-ai").to_owned())).or_else(|| self.ai_label.clone()).unwrap_or_else(|| tr!("app-ready").into());
                    if hint.is_none() {
                        ui.add(egui::Label::new(RichText::new(text).size(text::BODY).color(c.white(0.9))).truncate());
                    }
                    if let Some(pct) = self.jobs.last().and_then(|j| j.percent) {
                        ui.add_space(crate::app::theme::space::SM);
                        let (bar, _) = ui.allocate_exact_size(vec2(90.0, 5.0), Sense::hover());
                        ui.painter().rect_filled(bar, CornerRadius::same(crate::app::theme::radius::pill(bar.height())), c.white(0.1));
                        ui.painter().rect_filled(Rect::from_min_size(bar.min, vec2(90.0 * pct.min(100) as f32 / 100.0, 5.0)), CornerRadius::same(crate::app::theme::radius::pill(5.0)), c.link);
                    }
                    if !self.ai_reads.is_empty() {
                        ui.add_space(crate::app::theme::space::SM);
                        if super::widgets::button(ui, super::widgets::Kind::Default, None, tr!("app-stop-ai"), crate::app::theme::size::CONTROL_XS, true).clicked() {
                            self.stop_ai();
                        }
                    }
                    if let Some(job) = self.jobs.last() {
                        ui.add_space(crate::app::theme::space::SM);
                        // A progress event may switch the visible job between press and release.
                        let resp = ui.push_id(&job.id, |ui| super::widgets::button(ui, super::widgets::Kind::Default, None, tr!("app-cancel"), crate::app::theme::size::CONTROL_XS, true)).inner.tip(tr!("app-stop-this-job"));
                        if resp.clicked() {
                            self.engine.jobs.cancel(&job.id);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Version badge, kept clear of the window's resize edge.
                        ui.add_space(crate::app::theme::space::LG);
                        let font = FontId::monospace(text::CODE);
                        let galley = ui.painter().layout_no_wrap(VERSION.to_owned(), font, c.white(0.9));
                        let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x + 12.0, 20.0), Sense::hover());
                        ui.painter().rect_stroke(rect, CornerRadius::same(crate::app::theme::radius::SM), Stroke::new(1.0, c.white(0.25)), StrokeKind::Inside);
                        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, c.white(0.9));
                        ui.add_space(crate::app::theme::space::SM);
                        let support = widgets::link(ui, tr!("app-support"), text::BODY).tip(tr!("app-report-a-problem-or-ask-for"));
                        if support.clicked() {
                            self.open_url(&RELEASES_URL.replace("/releases", "/issues"));
                        }
                        ui.add_space(crate::app::theme::space::MD);
                        let zoom = super::App::zoom_label(self.settings.zoom());
                        // The zoom level opens a list of presets.
                        let zr = status_button(ui, Icon::ZoomIn, Some(&zoom), tr!("app-zoom"));
                        let now = self.settings.zoom();
                        let mut pick = None;
                        egui::Popup::menu(&zr).show(|ui| {
                            let steps = super::App::zoom_steps();
                            let labels: Vec<String> = steps.iter().map(|z| super::App::zoom_label(*z)).collect();
                            ui.set_width(widgets::menu_width(ui, labels.iter().map(String::as_str).chain([tr!("app-reset-zoom")]), true, 140.0));
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for (z, label) in steps.into_iter().zip(&labels) {
                                if widgets::menu_row(ui, widgets::MenuLead::None, label, Some(super::App::is_zoom(now, z)), true).clicked() {
                                    pick = Some(z);
                                    ui.close();
                                }
                            }
                            ui.add_space(2.0);
                            ui.separator();
                            ui.add_space(2.0);
                            if widgets::menu_row(ui, widgets::MenuLead::None, tr!("app-reset-zoom"), None, true).clicked() {
                                pick = Some(1.0);
                                ui.close();
                            }
                        });
                        if let Some(z) = pick {
                            self.set_zoom(ui.ctx(), z);
                        }
                        if status_button(ui, Icon::Gift, None, tr!("app-whats-new-release-notes")).clicked() {
                            self.open_url(RELEASES_URL);
                        }
                        if status_button(ui, Icon::Map, None, tr!("app-feature-plan")).clicked() {
                            self.plan_dialog();
                        }
                        if status_button(ui, Icon::Keyboard, None, tr!("app-keyboard-shortcuts")).clicked() {
                            self.shortcuts_dialog();
                        }
                        if status_button(ui, Icon::List, None, tr!("app-activity-log")).clicked() {
                            self.log_dialog();
                        }
                        match self.update.phase {
                            super::updater::Phase::Ready => {
                                let version = self.update.version();
                                let resp = super::widgets::button(ui, super::widgets::Kind::Success, None, &tr!("app-update-to-version", version = version), crate::app::theme::size::CONTROL_XS, true).tip(tr!("app-install-gitcraft-and-restart", version = version));
                                if resp.clicked() {
                                    self.install_update();
                                }
                                ui.add_space(crate::app::theme::space::MD);
                            }
                            super::updater::Phase::Checking => {
                                ui.label(RichText::new(tr!("app-checking-update")).size(text::SMALL).color(c.fg2));
                                ui.add_space(crate::app::theme::space::MD);
                            }
                            super::updater::Phase::Downloading => {
                                let text = self.update.percent().map_or(tr!("app-downloading-update").to_owned(), |p| tr!("app-downloading-update-2", percent = p));
                                ui.label(RichText::new(text).size(text::SMALL).color(c.fg2));
                                ui.add_space(crate::app::theme::space::MD);
                                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                            }
                            super::updater::Phase::Installing => {
                                ui.label(RichText::new(tr!("app-installing-gitcraft-update")).size(text::SMALL).color(c.fg2));
                                ui.add_space(crate::app::theme::space::MD);
                            }
                            _ => {}
                        }
                    });
                });
            });
    }

    /// The screen of the tab in front.
    pub(super) fn screen(&mut self, ui: &mut Ui) {
        let c = p();
        let kind = self.active_tab().map(|t| t.kind.clone());
        let id = self.active;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(c.app)).show(ui, |ui| match kind {
            Some(TabKind::Repo(path)) => self.repo_screen(ui, id, &path),
            Some(TabKind::Launchpad) => self.launchpad(ui),
            Some(TabKind::Workspaces) => self.workspaces_page(ui),
            _ => self.start_screen(ui),
        });
    }

    fn start_screen(&mut self, ui: &mut Ui) {
        let full = ui.available_width();
        let height = ui.available_height();
        super::frame::keep_scroll_bars_clear(ui);
        egui::ScrollArea::vertical().id_salt("start").show(ui, |ui| {
            if full <= 760.0 {
                egui::Frame::new().inner_margin(egui::Margin::symmetric(20, 24)).show(ui, |ui| {
                    ui.set_width(ui.available_width().max(0.0));
                    self.repositories(ui);
                    ui.add_space(crate::app::theme::space::XL);
                    self.integrations(ui);
                });
                return;
            }
            let left = (full * 0.15).round();
            let right = (full * 0.08).round();
            ui.add_space(32.0);
            let (repo_width, integration_width) = start_columns(ui.available_width() - left - right);
            let row = ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(left);
                ui.vertical(|ui| {
                    ui.set_width(repo_width);
                    self.repositories(ui);
                });
                let divider_x = ui.cursor().left() + 36.5;
                ui.add_space(61.0);
                ui.vertical(|ui| {
                    ui.set_width(integration_width);
                    self.integrations(ui);
                });
                divider_x
            });
            let top = row.response.rect.top();
            let bottom = row.response.rect.bottom().max(top + height - 30.0);
            ui.painter().line_segment([pos2(row.inner, top), pos2(row.inner, bottom)], Stroke::new(1.0, p().white(0.08)));
        });
    }

    fn repositories(&mut self, ui: &mut Ui) {
        let c = p();
        ui.label(RichText::new(tr!("app-repositories")).font(crate::app::fonts::semibold(text::TITLE)).color(c.white(0.9)));
        ui.add_space(crate::app::theme::space::SM);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = crate::app::theme::space::SM;
            if big_button(ui, Icon::FolderOpen, tr!("app-open")).clicked() {
                self.open_repo_dialog();
            }
            if big_button(ui, Icon::CloudDownload, tr!("app-clone")).clicked() {
                self.clone_dialog("");
            }
            if big_button(ui, Icon::SquarePlus, tr!("app-create")).clicked() {
                self.init_dialog();
            }
        });
        ui.add_space(crate::app::theme::space::SM);
        let filter_id = egui::Id::unique("start_filter");
        let mut filter: String = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();
        // Ctrl+Alt+F (or its binding) goes to this field while the Start screen is in front.
        let focus = self.focus_left_filter.replace(false);
        let search = tr!("app-search-repositories");
        let hint = match self.keys_of("ui:filterLeft") {
            Some(keys) => format!("{search} ({})", super::keys::label(&keys)),
            None => search.to_owned(),
        };
        search_field(ui, &mut filter, &hint, focus);
        ui.data_mut(|d| d.insert_temp(filter_id, filter.clone()));
        ui.add_space(crate::app::theme::space::SM);
        let needle = filter.to_lowercase();
        let favorites: Vec<String> = self.settings.get::<Vec<String>>("favorites").unwrap_or_default().into_iter().filter(|r| r.to_lowercase().contains(&needle)).collect();
        if !favorites.is_empty() {
            ui.label(RichText::new(tr!("app-favorites")).size(text::SMALL).color(c.fg));
            for path in favorites {
                self.repo_row(ui, &path);
            }
            ui.add_space(crate::app::theme::space::MD);
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr!("app-recent")).size(text::SMALL).color(c.fg));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::link_strong(ui, tr!("app-repository-management"), crate::app::theme::text::SMALL).clicked() {
                    self.repo_management_dialog();
                }
            });
        });
        let recents: Vec<String> = self.settings.recents().into_iter().filter(|r| r.to_lowercase().contains(&needle)).collect();
        if recents.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let text = if filter.trim().is_empty() { tr!("app-no-recent-repositories-yet").to_owned() } else { tr!("app-no-repositories-match", filter = filter) };
                ui.label(RichText::new(text).size(text::SMALL).color(c.fg3));
                let label = if self.sample_loading { tr!("app-preparing-the-sample-project") } else { tr!("app-try-the-sample-project") };
                if ui.add_enabled_ui(!self.sample_loading, |ui| widgets::link_strong(ui, label, crate::app::theme::text::SMALL)).inner.clicked() {
                    self.open_sample();
                }
            });
        }
        for path in recents {
            self.repo_row(ui, &path);
        }
    }

    /// A repository's name, which opens it, and its folder.
    fn repo_row(&mut self, ui: &mut Ui, path: &str) {
        let c = p();
        ui.horizontal(|ui| {
            ui.set_height(17.0);
            ui.spacing_mut().item_spacing.x = crate::app::theme::space::SM;
            if widgets::link_strong(ui, &folder_name(path), crate::app::theme::text::SMALL).clicked() {
                self.open_repo(path);
            }
            ui.add(egui::Label::new(RichText::new(path).size(text::SMALL).color(c.fg2)).truncate());
        });
    }

    fn integrations(&mut self, ui: &mut Ui) {
        let c = p();
        ui.label(RichText::new(tr!("app-connect-more-integrations")).font(crate::app::fonts::semibold(text::TITLE)).color(c.white(0.9)));
        ui.add_space(crate::app::theme::space::SM);
        ui.label(RichText::new(tr!("app-connect-a-hosting-or-issue-tracking")).size(text::SMALL).color(c.fg));
        ui.add_space(crate::app::theme::space::SM);
        if big_button(ui, Icon::ExternalLink, tr!("app-connect-integrations")).clicked() {
            self.open_prefs(Some("integrations"));
        }
        ui.add_space(20.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(RichText::new(tr!("app-resources")).size(text::SMALL).color(c.fg));
        ui.add_space(crate::app::theme::space::XS);
        let sample = if self.sample_loading { tr!("app-preparing") } else { tr!("app-try-the-sample-project") };
        if ui.add_enabled_ui(!self.sample_loading, |ui| widgets::link_strong(ui, sample, crate::app::theme::text::SMALL)).inner.clicked() {
            self.open_sample();
        }
        if widgets::link_strong(ui, tr!("app-intro-tutorials"), crate::app::theme::text::SMALL).clicked() {
            self.open_url("https://git-scm.com/book/en/v2/Getting-Started-What-is-Git%3F");
        }
        if widgets::link_strong(ui, tr!("app-release-notes"), crate::app::theme::text::SMALL).clicked() {
            self.open_url(RELEASES_URL);
        }
        if widgets::link_strong(ui, &format!("{} ↗", tr!("app-documentation")), crate::app::theme::text::SMALL).clicked() {
            self.open_url("https://git-scm.com/docs");
        }
        if widgets::link_strong(ui, tr!("app-keyboard-shortcuts-2"), crate::app::theme::text::SMALL).clicked() {
            self.shortcuts_dialog();
        }
        if widgets::link_strong(ui, tr!("app-feature-plan-2"), crate::app::theme::text::SMALL).clicked() {
            self.plan_dialog();
        }
        if widgets::link_strong(ui, tr!("app-about-gitcraft"), crate::app::theme::text::SMALL).clicked() {
            self.about_dialog();
        }
    }

    /// Make the sample repository away from the window (it runs Git), then open it.
    fn open_sample(&mut self) {
        if self.sample_loading {
            return;
        }
        self.sample_loading = true;
        self.spawn(|| {
            let result = gitcraft_core::sample::ensure_sample();
            Msg::Apply(Box::new(move |app| {
                app.sample_loading = false;
                match result {
                    Ok(path) => app.open_repo(&path.to_string_lossy()),
                    Err(e) => app.toast(false, e),
                }
            }))
        });
    }

    pub(crate) fn guided_sample_dialog(&mut self) {
        if self.sample_loading {
            self.toast(true, tr!("app-preparing-a-sample-repository"));
            return;
        }
        let mut dialog = Dialog::new(tr!("app-guided-sample-workflows"),
            Body::Text(tr!("app-practice-in-a-disposable-local-repository").into()))
            .width(540.0).cancel_label(tr!("app-close"));
        if let Some((path, workflow)) = self.guided_demo.clone() {
            dialog = dialog.choice(tr!("app-resume-last-sample"), Kind::Default, move |app, _| {
                if !std::path::Path::new(&path).join(".git").is_dir() {
                    app.guided_demo = None;
                    return app.start_guided_sample(workflow);
                }
                app.open_repo(&path);
                app.guided_sample_instructions(&path, workflow);
            });
        }
        for (label, workflow) in [
            (tr!("app-resolve-a-conflict"), GuidedWorkflow::Conflict),
            (tr!("app-recover-a-stash"), GuidedWorkflow::Stash),
            (tr!("app-review-a-commit"), GuidedWorkflow::Review),
        ] {
            dialog = dialog.choice(label, Kind::Default, move |app, _| app.start_guided_sample(workflow));
        }
        self.dialog = Some(dialog);
    }

    fn start_guided_sample(&mut self, workflow: GuidedWorkflow) {
        if self.sample_loading { return; }
        self.sample_loading = true;
        self.spawn(move || {
            let result = gitcraft_core::sample::create_guided_sample(workflow);
            Msg::Apply(Box::new(move |app| {
                app.sample_loading = false;
                let path = match result {
                    Ok(path) => path.to_string_lossy().into_owned(),
                    Err(error) => return app.toast(false, error),
                };
                app.open_repo(&path);
                app.guided_demo = Some((path.clone(), workflow));
                app.guided_sample_instructions(&path, workflow);
            }))
        });
    }

    fn guided_sample_instructions(&mut self, path: &str, workflow: GuidedWorkflow) {
        let (title, steps) = match workflow {
            GuidedWorkflow::Conflict if !std::path::Path::new(path).join(".git/MERGE_HEAD").is_file() =>
                (tr!("app-review-the-merge-sample"), tr!("app-the-sample-has-no-active-merge")),
            GuidedWorkflow::Conflict => (tr!("app-resolve-a-merge-conflict"),
                tr!("app-the-sample-is-paused-in-a")),
            GuidedWorkflow::Stash => (tr!("app-recover-changes-from-a-stash"),
                tr!("app-expand-stashes-and-select-draft-release")),
            GuidedWorkflow::Review => (tr!("app-review-a-commit"),
                tr!("app-select-document-the-release-checks-in")),
        };
        let tab = self.tabs.iter().find(|tab| tab.path().is_some_and(|p| super::same_folder(p, path))).map(|tab| tab.id);
        let mut dialog = Dialog::new(title, Body::Text(steps.into())).width(510.0).cancel_label(tr!("app-start-practicing"));
        if let Some(tab) = tab {
            dialog = dialog.choice(tr!("app-close-sample-tab"), Kind::Default, move |app, _| app.close_tab(tab));
        }
        self.dialog = Some(dialog);
    }

    /// While files are dragged over the window, say that dropping one opens its repository.
    pub(super) fn draw_drop_hint(&self, ctx: &egui::Context) {
        let hovered = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let over_terminal = ctx.data(|d| d.get_temp::<bool>(super::terminal_drop_target_id()).unwrap_or(false));
        if !hovered || over_terminal {
            return;
        }
        let c = p();
        let adding_to_workspace = self.active_tab().is_some_and(|tab| tab.kind == TabKind::Workspaces)
            && self.workspaces_page.selected.as_deref().is_some_and(|id| self.workspace_record(id).is_some());
        let hint = if adding_to_workspace {
            tr!("app-drop-a-folder-or-file-to-add-to-the-workspace")
        } else {
            tr!("app-drop-a-folder-or-file-to-open-its-repository")
        };
        egui::Area::new(egui::Id::unique("gitcraft_drop_hint"))
            .order(egui::Order::Foreground)
            .interactable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 76.0])
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(c.panel2)
                    .stroke(Stroke::new(1.0, ACCENT))
                    .corner_radius(CornerRadius::same(crate::app::theme::radius::LG))
                    .inner_margin(egui::Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.label(RichText::new(hint).size(text::BODY).color(c.fg));
                    });
            });
    }

    pub(super) fn draw_toasts(&mut self, ctx: &egui::Context) {
        let now = std::time::Instant::now();
        self.toasts.retain(|t| t.until > now);
        if let Some(next) = self.toasts.iter().map(|t| t.until).min() {
            ctx.request_repaint_after(next - now);
        }
        let c = p();
        let screen = ctx.content_rect();
        let location = self.settings.string("notificationLocation", "bottom-left");
        let top = matches!(location.as_str(), "top-left" | "top-right");
        let right = matches!(location.as_str(), "top-right" | "bottom-right");
        let width = (screen.width() - 24.0).clamp(1.0, 300.0);
        let x = if right { screen.right() - 12.0 - width } else { screen.left() + 12.0 };
        let mut y = if top { self.below_tabs + 14.0 } else { screen.bottom() - 36.0 };
        let mut dismissed = None;
        for (i, toast) in self.toasts.iter().enumerate().rev() {
            let status = if toast.ok { GOOD } else { BAD };
            let anchor = if top { egui::Align2::LEFT_TOP } else { egui::Align2::LEFT_BOTTOM };
            let area = egui::Area::new(egui::Id::NULL.with(("toast", toast.until)))
                .order(egui::Order::Foreground)
                .pivot(anchor)
                .fixed_pos(pos2(x, y))
                .show(ctx, |ui| {
                    let frame = egui::Frame::new().fill(c.panel2).stroke(Stroke::new(1.0, status.gamma_multiply(0.7)))
                        .corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(egui::Margin::symmetric(12, 8));
                    frame.show(ui, |ui| {
                        ui.set_width(width - frame.total_margin().sum().x);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            if widgets::icon_button(ui, Icon::X, crate::app::theme::size::ICON, tr!("app-dismiss-notification")).clicked() {
                                dismissed = Some(i);
                            }
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                                ui.spacing_mut().item_spacing.x = crate::app::theme::space::SM;
                                let (mark, _) = ui.allocate_exact_size(Vec2::new(crate::app::theme::size::ICON, 20.0), Sense::hover());
                                icons::paint(ui, mark, if toast.ok { Icon::CheckCircle2 } else { Icon::AlertTriangle }, crate::app::theme::size::ICON, status);
                                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                                    ui.add_space(crate::app::theme::space::XS - 1.0);
                                    egui::ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                                        ui.add(egui::Label::new(RichText::new(&toast.text).size(text::SMALL).color(c.fg)).wrap());
                                    });
                                    if !toast.ok && widgets::link_strong(ui, tr!("app-copy-error-message"), text::CAPTION).clicked() {
                                        ctx.copy_text(toast.text.clone());
                                    }
                                });
                            });
                        });
                    });
            });
            y = if top { area.response.rect.bottom() + 8.0 } else { area.response.rect.top() - 8.0 };
        }
        if let Some(index) = dismissed {
            self.toasts.remove(index);
        }
    }
}

fn start_columns(room: f32) -> (f32, f32) {
    let content = (room - 61.0).max(0.0);
    let integrations = (content * 1.15 / 3.75).max(188.0).min(content);
    (content - integrations, integrations)
}

/// A status-bar button: an icon, maybe a label, the full height of the bar.
fn status_button(ui: &mut Ui, icon: Icon, label: Option<&str>, tip: &str) -> egui::Response {
    let c = p();
    let space = crate::app::theme::space::SM;
    let icon_size = 15.0;
    let galley = label.map(|l| ui.painter().layout_no_wrap(l.to_owned(), FontId::proportional(text::BODY), c.white(0.85)));
    let width = space + icon_size + galley.as_ref().map_or(0.0, |g| 6.0 + g.size().x) + space;
    let (rect, _) = ui.allocate_exact_size(vec2(width, ui.available_height()), Sense::hover());
    let response = widgets::clickable(ui, rect, ui.auto_id_with(tip), egui::Role::Button, tip, CornerRadius::ZERO);
    if response.hovered() {
        let pressed = response.is_pointer_button_down_on();
        ui.painter().rect_filled(rect, CornerRadius::ZERO, c.white(if pressed { 0.03 } else { 0.05 }));
    }
    let ink = if response.hovered() { c.white(1.0) } else { c.white(0.85) };
    icons::paint(ui, Rect::from_min_size(pos2(rect.left() + space, rect.center().y - icon_size / 2.0), Vec2::splat(icon_size)), icon, icon_size, ink);
    if let Some(galley) = galley {
        ui.painter().galley(pos2(rect.left() + space + icon_size + 6.0, rect.center().y - galley.size().y / 2.0), galley, ink);
    }
    response.tip(tip)
}

/// The start screen's Open, Clone and Create buttons: a `CONTROL_LG` default button, with the
/// external-link mark after the label rather than before it.
fn big_button(ui: &mut Ui, icon: Icon, label: &str) -> egui::Response {
    use crate::app::theme::{radius, size, space};
    let c = p();
    let ink = c.fg;
    let galley = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(text::BODY), ink);
    let gap = 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(space::MD * 2.0 + size::ICON + gap + galley.size().x, size::CONTROL_LG), Sense::hover());
    let corner = CornerRadius::same(radius::MD);
    let response = widgets::clickable(ui, rect, ui.auto_id_with(label), egui::Role::Button, label, corner);
    let (hover, pressed) = (response.hovered(), response.is_pointer_button_down_on());
    let fill = c.white(if pressed { 0.05 } else if hover { 0.11 } else { 0.07 });
    ui.painter().rect(rect, corner, fill, Stroke::new(1.0, c.white(if hover { 0.16 } else { 0.11 })), StrokeKind::Inside);
    let trailing = icon == Icon::ExternalLink;
    let icon_x = if trailing { rect.right() - space::MD - size::ICON } else { rect.left() + space::MD };
    let text_x = if trailing { rect.left() + space::MD } else { rect.left() + space::MD + size::ICON + gap };
    icons::paint(ui, Rect::from_min_size(pos2(icon_x, rect.center().y - size::ICON / 2.0), Vec2::splat(size::ICON)), icon, size::ICON, ink);
    ui.painter().galley(pos2(text_x, rect.center().y - galley.size().y / 2.0), galley, ink);
    response
}

/// The 24 px search field over the repositories list.
fn search_field(ui: &mut Ui, text: &mut String, hint: &str, focus: bool) {
    let c = p();
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, crate::app::theme::size::CONTROL_SM), Sense::hover());
    let edit_rect = Rect::from_min_max(pos2(rect.left() + 22.0, rect.top()), rect.right_bottom());
    let id = egui::Id::unique("start_search");
    let focused = ui.memory(|m| m.has_focus(id));
    super::widgets::paint_field_frame(ui.painter(), rect, focused, ui.rect_contains_pointer(rect));
    icons::paint(ui, Rect::from_min_size(pos2(rect.left() + 6.0, rect.center().y - 6.0), Vec2::splat(12.0)), Icon::Search, 12.0, c.fg3);
    let edit = egui::TextEdit::singleline(text)
        .id(id)
        .frame(egui::Frame::NONE)
        .hint_text(RichText::new(hint).color(c.fg3))
        .font(FontId::proportional(text::CAPTION))
        .align(egui::Align2::LEFT_CENTER)
        .desired_width(edit_rect.width());
    let response = ui.put(edit_rect, edit);
    if focus {
        response.request_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_columns_share_the_available_space() {
        for room in [585.0, 715.0, 1478.0] {
            let (repos, integrations) = start_columns(room);
            assert!(repos > integrations);
            assert!(integrations >= 188.0);
            assert!((repos + 61.0 + integrations - room).abs() < 0.01);
        }
    }

    #[test]
    fn toast_position_follows_the_preferred_corner() {
        for (location, top, right) in [
            ("top-left", true, false),
            ("top-right", true, true),
            ("bottom-left", false, false),
            ("bottom-right", false, true),
        ] {
            let ctx = egui::Context::default();
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let mut settings = crate::settings::Store::in_memory();
            settings.set("notificationLocation", location);
            let mut app = App::new(&cc, crate::app::StartOptions::default(), settings);
            app.below_tabs = 86.0;
            app.toast(false, "Fixture failed");
            let render = || egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(930.0, 669.0))),
                ..Default::default()
            };
            ctx.run_ui(render(), |_| app.draw_toasts(&ctx)).textures_delta.clear();
            let mut output = ctx.run_ui(render(), |_| app.draw_toasts(&ctx));
            output.textures_delta.clear();
            let text = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text().contains("Fixture failed") => Some(text.pos),
                _ => None,
            }).expect("toast text is rendered");
            assert_eq!(text.y < 334.0, top, "{location}");
            assert_eq!(text.x > 465.0, right, "{location}");
        }
    }
}
