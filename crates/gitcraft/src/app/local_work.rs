//! Launchpad's offline view of work already open in the application.

use super::App;
use super::repo::{RepoTab, Selection};
use super::theme::{BAD, GOOD, WARN, p};
use super::widgets::{self, Tip};
use egui::{Color32, CornerRadius, RichText, Stroke, Ui};
use std::{path::Path, time::{Duration, Instant}};
use gitcraft_core::git::{self, WorkStatus};
use crate::app::theme::text;

pub(super) struct LocalRead {
    at: Instant,
    loading: bool,
    overview: Option<Overview>,
    error: Option<String>,
}

#[derive(Clone)]
struct Overview {
    branch: String,
    staged: usize,
    unstaged: usize,
    conflicted: bool,
    operation: Option<String>,
    linked: usize,
    has_remote: bool,
}

impl Overview {
    fn new(branch: String, status: &WorkStatus, operation: Option<String>, worktrees: usize, has_remote: bool) -> Self {
        Self {
            branch,
            staged: status.staged.len(),
            unstaged: status.unstaged.len(),
            conflicted: status.conflicted,
            operation,
            linked: worktrees.saturating_sub(1),
            has_remote,
        }
    }

    fn from_repo(repo: &RepoTab) -> Option<Self> {
        let data = &repo.view.as_ref()?.data;
        let branch = data.head_branch.clone().unwrap_or_else(|| tr!("repo-detached", sha = data.head_sha.chars().take(7).collect::<String>()));
        Some(Self::new(branch, &data.status, data.state_note.clone(), data.worktrees.len(), !data.remotes.is_empty()))
    }

    fn read(path: &str) -> Result<Self, String> {
        let dir = Path::new(path);
        let status = git::try_status(dir)?;
        let branch = git::run(dir, &["symbolic-ref", "--quiet", "--short", "HEAD"]);
        let branch = if branch.ok {
            branch.stdout.trim().to_owned()
        } else {
            tr!("repo-detached", sha = git::run(dir, &["rev-parse", "--short", "HEAD"]).stdout.trim())
        };
        let worktrees = git::try_worktrees(dir)?;
        let remote = git::run(dir, &["remote"]);
        if !remote.ok {
            return Err(remote.message());
        }
        let git_dir = git::run(dir, &["rev-parse", "--git-dir"]);
        if !git_dir.ok { return Err(git_dir.message()); }
        let operation = git::state_note(&dir.join(git_dir.stdout.trim()));
        Ok(Self::new(branch, &status, operation, worktrees.len(), !remote.stdout.trim().is_empty()))
    }
}

fn fetch_label(repo: &RepoTab, has_remote: bool, now: Instant, interval: Duration) -> (&'static str, Color32) {
    let c = p();
    if !has_remote {
        return (tr!("repo-no-remote"), c.fg3);
    }
    let (success, failed) = repo.fetch_history.summary();
    if failed {
        return (tr!("repo-last-fetch-failed"), BAD);
    }
    if interval.is_zero() {
        return (tr!("repo-auto-fetch-off"), c.fg3);
    }
    match success {
        None => (tr!("repo-fetch-pending"), c.fg3),
        Some(last) if now.saturating_duration_since(last) >= interval => (tr!("repo-fetch-overdue"), WARN),
        Some(_) => (tr!("repo-fetched-recently"), GOOD),
    }
}

fn activity(overview: Option<&Overview>, error: Option<&str>) -> u8 {
    if error.is_some() {
        return 0;
    }
    match overview {
        Some(view) if view.conflicted || view.operation.is_some() => 0,
        Some(view) if view.staged > 0 || view.unstaged > 0 => 1,
        Some(_) => 2,
        None => 3,
    }
}

impl App {
    fn refresh_local_work(&mut self, now: Instant) {
        const REFRESH: Duration = Duration::from_secs(30);
        self.launchpad.local_reads.retain(|id, _| self.tabs.iter().any(|tab| &tab.id == id && tab.path().is_some()));
        let mut pending = self.launchpad.local_reads.values().filter(|read| read.loading).count();
        let mut requests = Vec::new();
        for open in &self.tabs {
            if pending >= 3 { break; }
            let Some(path) = open.path() else { continue };
            let tab = open.id;
            let Some(repo) = self.repo(tab) else { continue };
            if repo.loading || (repo.view.is_some() && repo.deferred.is_none()) {
                continue;
            }
            let previous = self.launchpad.local_reads.get(&tab);
            if previous.is_some_and(|entry| entry.loading || now.saturating_duration_since(entry.at) < REFRESH) {
                continue;
            }
            requests.push((tab, path.to_owned()));
            pending += 1;
        }
        for (tab, path) in requests {
            self.launchpad.local_reads.entry(tab).or_insert(LocalRead { at: now, loading: true, overview: None, error: None }).loading = true;
            self.spawn(move || {
                let result = Overview::read(&path);
                super::Msg::Apply(Box::new(move |app| {
                    if app.repo(tab).is_some_and(|repo| repo.path == path)
                        && let Some(read) = app.launchpad.local_reads.get_mut(&tab)
                    {
                        read.at = Instant::now();
                        read.loading = false;
                        match result {
                            Ok(overview) => {
                                read.overview = Some(overview);
                                read.error = None;
                            }
                            Err(error) => read.error = Some(error),
                        }
                    }
                }))
            });
        }
        self.ctx.request_repaint_after(REFRESH);
    }

    pub(super) fn local_work_dashboard(&mut self, ui: &mut Ui) {
        let c = p();
        let now = Instant::now();
        let interval = self.auto_fetch_interval();
        self.refresh_local_work(now);
        let mut open = None;
        let mut browse = false;
        egui::ScrollArea::vertical().id_salt("launchpad-local-work").auto_shrink([false, false]).show(ui, |ui| {
            let width = (ui.available_width() - 48.0).clamp(0.0, 860.0);
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.add_space(crate::app::theme::space::XL);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(tr!("repo-local-work")).font(super::fonts::semibold(text::PAGE)).color(c.white(1.0)));
                        if widgets::small(ui, widgets::Kind::Default, tr!("repo-reviews")).clicked() {
                            self.launchpad.show_local_work = false;
                        }
                    });
                    ui.add_space(crate::app::theme::space::MD);
                    if !self.tabs.iter().any(|tab| tab.path().is_some()) {
                        ui.label(RichText::new(tr!("repo-open-a-repository-to-see-its")).color(c.fg2));
                        if widgets::link(ui, tr!("repo-open-a-repository"), crate::app::theme::text::BODY).clicked() {
                            browse = true;
                        }
                        return;
                    }
                    crate::app::widgets::field(ui, &mut self.launchpad.local_search, tr!("repo-filter-repositories-or-branches"), width, crate::app::theme::size::CONTROL, text::BODY);
                    ui.add_space(crate::app::theme::space::MD);
                    let search = self.launchpad.local_search.trim().to_lowercase();
                    let mut rows: Vec<_> = self.tabs.iter().filter_map(|tab| {
                        tab.path()?;
                        let repo = self.repo(tab.id)?;
                        let read = self.launchpad.local_reads.get(&tab.id)
                            .filter(|_| repo.view.is_none() || repo.deferred.is_some());
                        let overview = read.and_then(|read| read.overview.clone()).or_else(|| Overview::from_repo(repo));
                        let error = repo.error.as_deref().or_else(|| read.and_then(|read| read.error.as_deref()));
                        Some((tab, repo, overview, error))
                    }).collect();
                    if !search.is_empty() {
                        rows.retain(|(tab, _, overview, _)| {
                            tab.title.to_lowercase().contains(&search)
                                || tab.path().is_some_and(|path| path.to_lowercase().contains(&search))
                                || overview.as_ref().is_some_and(|view| view.branch.to_lowercase().contains(&search))
                        });
                    }
                    rows.sort_by_key(|(_, _, overview, error)| activity(overview.as_ref(), *error));
                    if rows.is_empty() {
                        ui.label(RichText::new(tr!("repo-no-open-repositories-match-this-filter")).color(c.fg2));
                    }
                    for (tab, repo, overview, error) in rows {
                        let selected = local_repo_card(ui, tab, repo, overview.as_ref(), error, now, interval);
                        if selected {
                            open = Some(tab.id);
                        }
                        ui.add_space(crate::app::theme::space::SM);
                    }
                });
            });
        });
        if browse {
            self.pick_folder(tr!("repo-open-a-git-repository"), super::dialogs::Pick::OpenRepo);
        }
        if let Some(tab) = open {
            let navigate = move |app: &mut App| {
                app.activate(tab);
                if let Some(repo) = app.repo_mut(tab) {
                    repo.ui.select(Selection::Wip);
                }
            };
            if !self.ask_unsaved(vec![tab], true, Box::new(navigate)) {
                navigate(self);
            }
        }
    }
}

fn local_repo_card(ui: &mut Ui, tab: &super::Tab, repo: &RepoTab, overview: Option<&Overview>, error: Option<&str>, now: Instant, interval: Duration) -> bool {
    let c = p();
    let mut clicked = false;
    egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.white(0.10))).corner_radius(CornerRadius::same(crate::app::theme::radius::LG))
        .inner_margin(egui::Margin::same(crate::app::theme::space::MD as i8)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(&tab.title).font(super::fonts::semibold(text::TITLE))).truncate());
                if let Some(view) = overview {
                    ui.label(RichText::new(&view.branch).size(text::SMALL).color(c.link));
                    if view.conflicted {
                        ui.label(RichText::new(tr!("repo-conflicts")).size(text::SMALL).color(BAD));
                    } else if let Some(operation) = &view.operation {
                        let label = match operation.as_str() {
                            "merging" => tr!("repo-merge-in-progress"),
                            "rebasing" => tr!("repo-rebase-in-progress"),
                            "cherry-picking" => tr!("repo-cherry-pick-in-progress"),
                            "reverting" => tr!("repo-revert-in-progress"),
                            _ => tr!("repo-git-operation-in-progress"),
                        };
                        ui.label(RichText::new(label).size(text::SMALL).color(WARN));
                    }
                }
            });
            if let Some(path) = tab.path() {
                ui.add(egui::Label::new(RichText::new(path).size(text::CAPTION).color(c.fg3)).truncate()).tip(path);
            }
            ui.add_space(crate::app::theme::space::XS);
            if let Some(error) = error {
                let status = if overview.is_some() { tr!("repo-repository-unavailable-showing-last-known-detail") } else { tr!("repo-repository-unavailable") };
                ui.add(egui::Label::new(RichText::new(status).size(text::SMALL).color(BAD)).truncate()).tip(error);
            }
            if let Some(view) = overview {
                ui.horizontal_wrapped(|ui| {
                    let changes = if view.staged == 0 && view.unstaged == 0 {
                        tr!("repo-working-tree-clean").to_owned()
                    } else {
                        tr!("repo-staged-and-unstaged", staged = view.staged, unstaged = view.unstaged)
                    };
                    let linked = view.linked;
                    ui.label(RichText::new(changes).size(text::SMALL).color(c.fg2));
                    ui.label(RichText::new(tr!("repo-linked-worktrees", count = linked)).size(text::SMALL).color(c.fg2));
                    let (status, ink) = fetch_label(repo, view.has_remote, now, interval);
                    let response = ui.label(RichText::new(status).size(text::SMALL).color(ink));
                    if response.hovered() && view.has_remote {
                        let (success, _) = repo.fetch_history.summary();
                        if let Some(success) = success {
                            let age = now.saturating_duration_since(success).as_secs();
                            let unix = chrono::Local::now().timestamp();
                            let (text, _) = super::history::time_since(unix.saturating_sub(age as i64), unix);
                            response.tip(tr!("repo-last-successful-fetch", time = text));
                        }
                    }
                });
            } else if error.is_none() {
                ui.label(RichText::new(tr!("repo-repository-details-pending")).size(text::SMALL).color(c.fg3));
            }
            ui.add_space(crate::app::theme::space::XS);
            clicked = widgets::button_labeled(ui, widgets::Kind::Default, None, tr!("repo-open-working-changes"),
                &tr!("repo-open-working-changes-for", repository = tab.title), crate::app::theme::size::CONTROL_SM, true).clicked();
        });
    clicked
}

#[cfg(test)]
#[test]
fn local_work_reports_fetch_age_and_keeps_failure_visible() {
    let mut repo = RepoTab::new("/fixture");
    let interval = Duration::from_secs(60);
    assert_eq!(fetch_label(&repo, true, Instant::now(), interval).0, "Fetch pending");
    repo.fetch_history.record(None, true);
    assert_eq!(fetch_label(&repo, true, Instant::now(), interval).0, "Fetched recently");
    assert_eq!(fetch_label(&repo, true, Instant::now() + interval, interval).0, "Fetch overdue");
    repo.fetch_history.record(Some("origin"), false);
    assert_eq!(fetch_label(&repo, true, Instant::now(), interval).0, "Last fetch failed");
    assert!(repo.fetch_history.summary().0.is_some());
}
