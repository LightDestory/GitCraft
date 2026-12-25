//! Repository-wide dialogs: clean up local branches, sparse checkout, Repository Management,
//! the activity log and the feature plan.

use super::widgets::Tip;
use super::App;
use super::dialogs::{Body, Dialog, Field, FieldKind, Pick};
use super::icons::{self, Icon};
use super::theme::{GOOD, WARN, p};
use super::widgets::{self, Kind, REMOVED};
use egui::{Color32, CornerRadius, FontId, Rect, Sense, Ui, Vec2, pos2, vec2};
use gitcraft_core::actions::Action;
use gitcraft_core::manage::{CleanupBranch, CleanupExclusion, CleanupReview};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use crate::app::theme::text;

/// The latest branch review's number and, once it is done, its branches.
type Review = Arc<Mutex<(u64, Option<Result<CleanupReview, String>>)>>;

fn cleanup_candidates(review: &Option<Result<CleanupReview, String>>) -> &[CleanupBranch] {
    review.as_ref().and_then(|result| result.as_ref().ok()).map_or(&[], |result| &result.candidates)
}

/// Resolve repository overrides before sending work to the background.
struct SyncOptions {
    pull: Option<(String, Option<bool>)>,
    initialize_submodules: bool,
}

#[derive(Default)]
struct RepositoryScanProgress {
    visited: AtomicUsize,
    canceled: AtomicBool,
}

struct RepositoryScanDialog(Arc<RepositoryScanProgress>);

impl RepositoryScanDialog {
    fn visited(&self) -> usize {
        self.0.visited.load(Ordering::Relaxed)
    }
}

impl Drop for RepositoryScanDialog {
    fn drop(&mut self) {
        self.0.canceled.store(true, Ordering::Relaxed);
    }
}

#[derive(Clone)]
pub(super) struct CheckedRepository {
    pub(super) summary: gitcraft_core::extras::RepoSummary,
    pub(super) time: String,
    pub(super) generation: u64,
}

#[derive(Default)]
pub(super) struct RepositoryReads {
    pub(super) generation: u64,
    /// Allow one refresh to bypass a slow read. Further requests coalesce
    /// into the latest generation until a worker finishes and repaints.
    running: HashSet<u64>,
    requested: HashSet<String>,
    pub(super) rows: HashMap<String, CheckedRepository>,
}

impl RepositoryReads {
    pub(super) fn refresh(&mut self) {
        self.generation += 1;
        self.requested.clear();
    }
}

fn activity_repo_label(path: &str) -> &str {
    Path::new(path).file_name().and_then(|name| name.to_str()).unwrap_or(path)
}

fn shareable_activity(rows: &[&gitcraft_core::git::LogEntry]) -> String {
    rows.iter().map(|entry| {
        format!("{}  |  {}  |  {}", entry.time, gitcraft_l10n::text(entry.operation), if entry.ok { tr!("workspaces-succeeded") } else { tr!("workspaces-failed") })
    }).collect::<Vec<_>>().join("\n")
}

#[test]
fn shareable_activity_excludes_commands_output_and_repository_paths() {
    let entry = gitcraft_core::git::LogEntry {
        time: "10:20:30".into(),
        duration_ms: Some(321),
        command: "git push https://user:secret@example.test".into(),
        ok: false,
        output: "private commit message or network error".into(),
        repository: Some("folder-with-a-private-name".into()),
        operation: "Push",
        pull: None,
    };
    assert_eq!(shareable_activity(&[&entry]), "10:20:30  |  Push  |  Failed");
    let serialized = serde_json::to_value(entry).unwrap();
    assert!(serialized.get("repository").is_none());
    assert!(serialized.get("operation").is_none());
}

#[test]
fn headless_branch_cleanup_fits_results_and_keeps_actions_visible() {
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx.clone());
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1033.0));
    let compact = Rect::from_min_size(pos2(0.0, 0.0), vec2(760.0, 520.0));
    let render = |app: &mut App, screen, events| {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |_| app.draw_dialog(&ctx));
        output.textures_delta.clear();
        output.shapes
    };
    let visible = |shapes: &[egui::epaint::ClippedShape], label: &str| shapes.iter().find_map(|shape| match &shape.shape {
        egui::Shape::Text(text) if text.galley.text() == label && shape.clip_rect.contains_rect(text.visual_bounding_rect()) => {
            Some(text.visual_bounding_rect().center())
        }
        _ => None,
    });
    app.dialog = Some(Dialog::new("Short dialog", Body::Text("Short body".into())).no_cancel());
    for _ in 0..3 {
        render(&mut app, screen, vec![]);
    }
    let branches = (1..=19).map(|i| CleanupBranch {
        name: format!("topic-{i:02}"), time: 0, merged: true, patch_equivalent: false, upstream_gone: false,
        upstream: format!("origin/topic-{i:02}"), tip: "1".repeat(40), remote_branch: None,
    }).collect();
    let list: Review = Default::default();
    app.dialog = Some(App::cleanup_review_dialog(1, String::new(), list.clone()));
    let loading = render(&mut app, screen, vec![]);
    assert!(visible(&loading, "Delete 0 branches").is_some());
    list.lock().unwrap().1 = Some(Ok(CleanupReview { candidates: branches, excluded: vec![
        CleanupExclusion::DefaultBranch("main".into()),
        CleanupExclusion::CheckedOut { branch: "active".into(), worktree: "/test/active".into() },
    ] }));
    let desktop = render(&mut app, screen, vec![]);
    for label in ["Select all branches", "topic-01", "topic-19", "Delete 0 branches", "Cancel"] {
        assert!(visible(&desktop, label).is_some(), "{label} is clipped or missing on desktop");
    }

    let dialog_rect = || ctx.memory(|m| m.area_rect(egui::Id::NULL.with("dialog"))).expect("the dialog has a frame");
    let full = dialog_rect();
    let grip = full.right_bottom() - Vec2::splat(14.0 + ctx.global_style().visuals.resize_corner_size / 2.0);
    let mouse_button = |pos, pressed| egui::Event::PointerButton {
        pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
    };
    render(&mut app, screen, vec![egui::Event::PointerMoved(grip), mouse_button(grip, true)]);
    let dragged = grip - vec2(0.0, 150.0);
    render(&mut app, screen, vec![egui::Event::PointerMoved(dragged)]);
    render(&mut app, screen, vec![mouse_button(dragged, false)]);
    assert!(dialog_rect().height() < full.height() - 100.0, "dragging the corner adjusts the dialog height");

    let small = render(&mut app, compact, vec![]);
    let cancel = visible(&small, "Cancel").expect("Cancel is visible in a small window");
    let delete = visible(&small, "Delete 0 branches").expect("Delete is visible in a small window");
    let first_branch = visible(&small, "topic-01").expect("the first branch is visible in a small window");
    assert!(visible(&small, "topic-19").is_none());
    let scroll = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -800.0), modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown,
    };
    render(&mut app, compact, vec![egui::Event::PointerMoved(first_branch), scroll]);
    for _ in 0..12 {
        render(&mut app, compact, vec![]);
    }
    let scrolled = render(&mut app, compact, vec![]);
    assert!(visible(&scrolled, "topic-19").is_some(), "the last branch is reachable by scrolling");
    assert_eq!(visible(&scrolled, "Cancel"), Some(cancel));
    assert_eq!(visible(&scrolled, "Delete 0 branches"), Some(delete));
    render(&mut app, compact, vec![egui::Event::PointerMoved(cancel), mouse_button(cancel, true)]);
    render(&mut app, compact, vec![mouse_button(cancel, false)]);
    assert!(app.dialog.is_none(), "Cancel closes the dialog after scrolling");
}

impl App {
    pub(crate) fn scan_repository_folder(&mut self, root: String) {
        let progress = Arc::new(RepositoryScanProgress::default());
        let guard = RepositoryScanDialog(progress.clone());
        let label = root.clone();
        let dialog = Dialog::new(tr!("workspaces-scan-for-repositories"), Body::Custom(Box::new(move |_, ui| {
            ui.add(egui::Label::new(&label).wrap().selectable(true));
            ui.label(tr!("workspaces-checked-folders", count = guard.visited()));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
            false
        }))).width(580.0);
        let token = dialog.token;
        self.show_dialog(dialog);
        self.spawn(move || {
            let result = gitcraft_core::manage::scan_repositories(Path::new(&root), |visited| {
                progress.visited.store(visited, Ordering::Relaxed);
                !progress.canceled.load(Ordering::Relaxed)
            });
            super::Msg::Apply(Box::new(move |app| {
                if app.dialog.as_ref().is_some_and(|dialog| dialog.token == token) {
                    app.review_repository_scan(root, result);
                }
            }))
        });
    }

    fn review_repository_scan(&mut self, root: String, result: Result<gitcraft_core::manage::RepositoryScan, String>) {
        let scan = match result {
            Ok(scan) => scan,
            Err(error) => {
                self.show_dialog(Dialog::new(tr!("workspaces-scan-for-repositories"), Body::Info(error)).cancel_label(tr!("workspaces-close")));
                return;
            }
        };
        let favorites: Vec<String> = self.settings.get("favorites").unwrap_or_default();
        let paths: std::rc::Rc<Vec<String>> = std::rc::Rc::new(scan.repositories.iter().map(|path| crate::plain_path(&path.to_string_lossy())).collect());
        let available: Vec<bool> = paths.iter().map(|path| !favorites.iter().any(|favorite| super::same_folder(favorite, path))).collect();
        let selected = std::rc::Rc::new(std::cell::RefCell::new(available.clone()));
        let checked_selection = selected.clone();
        let draw_selection = selected.clone();
        let draw_paths = paths.clone();
        let mut query = String::new();
        let body = Body::Custom(Box::new(move |_, ui| {
            let colors = p();
            ui.add(egui::Label::new(&root).wrap().selectable(true));
            ui.horizontal_wrapped(|ui| {
                let found = draw_paths.len();
                ui.label(tr!("workspaces-repositories-found", count = found));
                if scan.linked_worktrees > 0 {
                    let count = scan.linked_worktrees;
                    ui.label(tr!("workspaces-linked-worktrees-grouped", count = count));
                }
                if scan.unreadable > 0 {
                    ui.colored_label(WARN, tr!("workspaces-folders-could-not-be-read", count = scan.unreadable));
                }
            });
            widgets::field(ui, &mut query, tr!("workspaces-filter-discovered-repositories"), ui.available_width().min(380.0), crate::app::theme::size::CONTROL_SM, crate::app::theme::text::SMALL);
            let needle = query.trim().to_lowercase();
            let visible: Vec<_> = draw_paths.iter().enumerate().filter(|(_, path)| needle.is_empty() || path.to_lowercase().contains(&needle)).map(|(index, _)| index).collect();
            let mut selection = draw_selection.borrow_mut();
            ui.horizontal_wrapped(|ui| {
                if widgets::button(ui, widgets::Kind::Default, None, tr!("workspaces-select-visible"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                    for &i in &visible {
                        selection[i] = available[i];
                    }
                }
                if widgets::button(ui, widgets::Kind::Default, None, tr!("workspaces-clear-visible"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                    for &i in &visible {
                        selection[i] = false;
                    }
                }
                ui.label(egui::RichText::new(tr!("workspaces-selected-count", count = selection.iter().filter(|chosen| **chosen).count())).size(text::SMALL).color(colors.fg3));
            });
            ui.separator();
            if visible.is_empty() {
                ui.label(if draw_paths.is_empty() { tr!("workspaces-no-git-working-directories-found") } else { tr!("workspaces-no-repositories-match-the-filter") });
            } else {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, 40.0, visible.len(), |ui, rows| {
                    for row in rows {
                        let i = visible[row];
                        let path = &draw_paths[i];
                        ui.push_id(i, |ui| {
                            ui.horizontal(|ui| {
                                let name = Path::new(path).file_name().and_then(|name| name.to_str()).unwrap_or(path);
                                ui.add_enabled_ui(available[i], |ui| {
                                    widgets::checkbox(ui, &mut selection[i], name, crate::app::theme::text::SMALL);
                                });
                                if !available[i] {
                                    ui.label(egui::RichText::new(tr!("workspaces-already-in-favorites")).size(text::CAPTION).color(colors.fg3));
                                }
                            });
                            ui.add(egui::Label::new(egui::RichText::new(path).size(text::CAPTION).color(colors.fg3)).truncate()).tip(path);
                        });
                    }
                });
            }
            false
        }));
        self.show_dialog(Dialog::new(tr!("workspaces-review-discovered-repositories"), body).width(730.0).resizable_height(420.0)
            .checked(move |_| (!checked_selection.borrow().iter().any(|selected| *selected)).then(String::new))
            .choice(tr!("workspaces-add-to-favorites"), Kind::Primary, move |app, _| {
                let mut favorites: Vec<String> = app.settings.get("favorites").unwrap_or_default();
                let original_count = favorites.len();
                for (path, selected) in paths.iter().zip(selected.borrow().iter()) {
                    if *selected && !favorites.iter().any(|favorite| super::same_folder(favorite, path)) {
                        favorites.push(path.clone());
                    }
                }
                let added = favorites.len() - original_count;
                app.settings.set("favorites", favorites);
                app.toast(true, tr!("workspaces-added-to-favorites", count = added));
                app.repo_management_dialog();
            }));
    }

    /// Clean Up Local Branches: filter by age, merge and upstream state, then delete the picked ones.
    pub(crate) fn cleanup_dialog(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        // The branches of the latest review, with the number of that review: a slower, earlier
        // review never replaces a newer one's list.
        let list: Review = Default::default();
        self.load_cleanup(&list, &path, false);
        self.dialog = Some(Self::cleanup_review_dialog(tab, path, list));
    }

    fn load_cleanup(&self, list: &Review, path: &str, patches: bool) {
        let request = {
            let mut review = list.lock().unwrap_or_else(|e| e.into_inner());
            review.0 += 1;
            review.1 = None;
            review.0
        };
        let (list, path) = (list.clone(), path.to_owned());
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let branches = gitcraft_core::manage::cleanup_review(Path::new(&path), patches);
            let mut review = list.lock().unwrap_or_else(|e| e.into_inner());
            if review.0 == request {
                review.1 = Some(branches);
            }
            drop(review);
            ctx.request_repaint();
        });
    }

    fn cleanup_review_dialog(tab: u64, path: String, list: Review) -> Dialog {
        let mut days = String::from("0");
        let mut merge = "merged";
        let mut up = "any";
        let mut patches = false;
        let mut show_excluded = false;
        let mut picked: HashSet<String> = HashSet::new();
        let mut remotes: HashSet<String> = HashSet::new();
        let draw = move |app: &mut App, ui: &mut Ui| -> bool {
            let c = p();
            let mut close = false;
            let mut review = list.lock().unwrap_or_else(|e| e.into_inner()).1.clone();
            let remote_count = cleanup_candidates(&review).iter().filter(|b| {
                picked.contains(&b.name) && remotes.contains(&b.name) && !b.upstream.is_empty() && !b.upstream_gone
            }).count();
            let warning = (remote_count > 0).then(|| {
                ui.painter().layout(
                    tr!("workspaces-remote-branches-will-be-deleted", count = remote_count),
                    FontId::proportional(text::SMALL), REMOVED, ui.available_width(),
                )
            });
            let footer_height = 44.0 + warning.as_ref().map_or(0.0, |g| g.size().y + 6.0);
            let age_valid = egui::ScrollArea::both().id_salt("cleanup_contents").auto_shrink([false, false])
                .min_scrolled_height(0.0).max_height((ui.available_height() - footer_height).max(0.0))
                .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    ui.label(egui::RichText::new(tr!("workspaces-older-than-days")).size(text::ROW).color(c.fg2));
                    widgets::field(ui, &mut days, "", 56.0, crate::app::theme::size::CONTROL, crate::app::theme::text::BODY);
                    days.retain(|ch| ch.is_ascii_digit());
                    ui.label(egui::RichText::new(tr!("workspaces-merge-status")).size(text::ROW).color(c.fg2));
                    crate::app::widgets::combo("cleanup_merge").selected_text(match merge {
                        "any" => tr!("workspaces-any"),
                        "merged" => tr!("workspaces-merged"),
                        _ => tr!("workspaces-not-merged"),
                    }).show_ui(ui, |ui| {
                        for (v, l) in [("any", tr!("workspaces-any")), ("merged", tr!("workspaces-merged")), ("unmerged", tr!("workspaces-not-merged"))] {
                            ui.selectable_value(&mut merge, v, l);
                        }
                    });
                    ui.label(egui::RichText::new(tr!("workspaces-remote-status")).size(text::ROW).color(c.fg2));
                    crate::app::widgets::combo("cleanup_up").selected_text(match up {
                        "any" => tr!("workspaces-any"),
                        "has" => tr!("workspaces-has-upstream"),
                        "none" => tr!("workspaces-doesnt-have-upstream"),
                        _ => tr!("workspaces-upstream-gone"),
                    }).show_ui(ui, |ui| {
                        for (v, l) in [("any", tr!("workspaces-any")), ("has", tr!("workspaces-has-upstream")), ("none", tr!("workspaces-doesnt-have-upstream")), ("gone", tr!("workspaces-upstream-gone"))] {
                            ui.selectable_value(&mut up, v, l);
                        }
                    });
                });
                ui.add_space(crate::app::theme::space::SM);
                if widgets::checkbox(ui, &mut patches, tr!("workspaces-include-squash-and-rebase-merged-changes"), crate::app::theme::text::SMALL).tip(tr!("workspaces-compare-patches-against-the-default-branch")).clicked() {
                    picked.clear();
                    remotes.clear();
                    app.load_cleanup(&list, &path, patches);
                    review = None;
                }
                ui.add_space(crate::app::theme::space::SM);
                let now = chrono::Local::now().timestamp();
                // An age that isn't a number of days, or that overflows, deletes nothing until it is fixed.
                let min_age = days.trim().parse::<i64>().ok().and_then(|d| d.checked_mul(86400)).filter(|d| *d >= 0);
                if min_age.is_none() {
                    ui.label(egui::RichText::new(tr!("workspaces-enter-the-age-in-whole-days")).size(text::SMALL).color(REMOVED));
                }
                let age_valid = min_age.is_some();
                let min_age = min_age.unwrap_or(i64::MAX);
                let shown: Vec<&CleanupBranch> = cleanup_candidates(&review).iter().filter(|b| {
                    now - b.time >= min_age
                        && (merge == "any" || (merge == "merged") == (b.merged || b.patch_equivalent))
                        && match up {
                            "gone" => b.upstream_gone,
                            "has" => !b.upstream.is_empty() && !b.upstream_gone,
                            "none" => b.upstream.is_empty() && !b.upstream_gone,
                            _ => true,
                        }
                }).collect();
                let visible: HashSet<&str> = shown.iter().map(|branch| branch.name.as_str()).collect();
                picked.retain(|branch| visible.contains(branch.as_str()));
                remotes.retain(|branch| visible.contains(branch.as_str()));
                if let Some(Ok(review)) = &review {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(tr!("workspaces-eligible-branches-shown", shown = shown.len(), total = review.candidates.len())).size(text::SMALL).color(c.fg3));
                        if widgets::button(ui, widgets::Kind::Default, None, tr!("workspaces-select-all-branches"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                            picked = shown.iter().map(|b| b.name.clone()).collect();
                        }
                        if !review.excluded.is_empty() {
                            let action = if show_excluded { "hide" } else { "show" };
                            if widgets::button(ui, widgets::Kind::Default, None, &tr!("workspaces-show-excluded", action = action, count = review.excluded.len()), crate::app::theme::size::CONTROL_SM, true).clicked() {
                                show_excluded = !show_excluded;
                            }
                        }
                    });
                    if show_excluded {
                        for exclusion in &review.excluded {
                            let (branch, reason) = match exclusion {
                                CleanupExclusion::DefaultBranch(branch) => (branch, tr!("workspaces-default-branch").into()),
                                CleanupExclusion::CheckedOut { branch, worktree } => (branch, tr!("workspaces-checked-out-at", worktree = worktree)),
                            };
                            ui.add(egui::Label::new(egui::RichText::new(format!("{branch} · {reason}")).size(text::SMALL).color(c.fg2)).wrap());
                        }
                    }
                }
                ui.add_space(crate::app::theme::space::SM);
                egui::Frame::new().stroke(egui::Stroke::new(1.0, c.white(0.05))).corner_radius(CornerRadius::same(crate::app::theme::radius::SM)).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    if let Some(Err(error)) = &review {
                        ui.add(egui::Label::new(egui::RichText::new(error).size(text::SMALL).color(REMOVED)).wrap());
                    } else if review.is_none() {
                        ui.label(egui::RichText::new(tr!("workspaces-loading")).size(text::SMALL).color(c.fg3));
                    } else if shown.is_empty() {
                        ui.label(egui::RichText::new(tr!("workspaces-no-branches-match-the-current-filters")).size(text::ROW).color(c.fg3));
                    }
                    let fmt = app.settings.string("dateFormat", "MM/DD/YYYY");
                    for b in &shown {
                        ui.horizontal(|ui| {
                            ui.set_height(30.0);
                            ui.add_space(crate::app::theme::space::SM);
                            let mut on = picked.contains(&b.name);
                            if widgets::checkbox(ui, &mut on, "", crate::app::theme::text::SMALL).clicked() {
                                if on { picked.insert(b.name.clone()) } else { picked.remove(&b.name) };
                            }
                            let w = ui.available_width() - 340.0;
                            let g = widgets::fit(ui, &b.name, FontId::proportional(text::ROW), c.white(0.9), w.max(60.0));
                            let (r, _) = ui.allocate_exact_size(vec2(w.max(60.0), 20.0), Sense::hover());
                            ui.painter().galley(pos2(r.left(), r.center().y - g.size().y / 2.0), g, c.white(0.9));
                            let state = if b.merged { (tr!("workspaces-merged-state"), GOOD) } else if b.patch_equivalent { (tr!("workspaces-equivalent-patch"), c.fg3) } else { (tr!("workspaces-not-merged-2"), c.fg3) };
                            ui.label(egui::RichText::new(state.0).size(text::CAPTION).color(state.1));
                            ui.add_sized([80.0, 20.0], egui::Label::new(egui::RichText::new(widgets::format_date(b.time, &fmt)).size(text::CAPTION).color(c.fg3)));
                            let upstream = if b.upstream_gone { tr!("workspaces-upstream-branch-gone", upstream = if b.upstream.is_empty() { tr!("workspaces-upstream") } else { &b.upstream }) } else if b.upstream.is_empty() { tr!("workspaces-none").into() } else { b.upstream.clone() };
                            ui.add_sized([110.0, 20.0], egui::Label::new(egui::RichText::new(upstream).size(text::CAPTION).color(c.fg2)).truncate());
                            if !b.upstream.is_empty() && !b.upstream_gone && b.remote_branch.is_some() {
                                let mut r = remotes.contains(&b.name);
                                if widgets::checkbox(ui, &mut r, tr!("workspaces-delete-remote-option"), crate::app::theme::text::CAPTION).tip(tr!("workspaces-also-delete-remote-branch", upstream = b.upstream)).clicked() {
                                    if r { remotes.insert(b.name.clone()) } else { remotes.remove(&b.name) };
                                }
                            }
                        });
                    }
                });
                age_valid
            }).inner;
            ui.add_space(crate::app::theme::space::SM);
            if let Some(warning) = warning {
                ui.add(egui::Label::new(warning));
                ui.add_space(crate::app::theme::space::SM);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(ui.visuals().resize_corner_size + 4.0);
                let n = picked.len();
                if widgets::button(ui, Kind::Danger, None, &tr!("workspaces-delete-branches", count = n), crate::app::theme::size::CONTROL, n > 0 && age_valid).clicked() {
                    let branches: Vec<_> = cleanup_candidates(&review).iter().filter(|b| picked.contains(&b.name)).cloned().collect();
                    let selected = branches.iter().filter(|b| remotes.contains(&b.name) && b.remote_branch.is_some()
                        && !b.upstream.is_empty() && !b.upstream_gone).map(|b| b.name.clone()).collect();
                    app.act(tab, Action::DeleteBranches { branches, remotes: selected });
                    close = true;
                }
                if widgets::button(ui, Kind::Default, None, tr!("workspaces-cancel"), crate::app::theme::size::CONTROL, true).clicked() {
                    close = true;
                }
            });
            close
        };
        Dialog::new(tr!("workspaces-clean-up-local-branches"), Body::Custom(Box::new(draw)))
            .width(760.0).resizable_height(740.0).no_cancel()
    }

    /// Sparse Checkout: the patterns of files to keep in the working folder.
    pub(crate) fn sparse_dialog(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let info = gitcraft_core::manage::sparse_info(Path::new(&path));
        let value = if info.enabled { info.patterns.join("\n") } else { "/src/\n/docs/".to_owned() };
        let fields = vec![Field::new("patterns", "", FieldKind::Multiline(7))];
        let mut d = Dialog::new(tr!("workspaces-sparse-checkout"), Body::Form { intro: String::new(), fields, grid: false })
            .width(480.0)
            .text_value("patterns", &value)
            .choice(if info.enabled { tr!("workspaces-update") } else { tr!("workspaces-turn-on") }, Kind::Primary, move |app, v| {
                let patterns = v.text("patterns").lines().filter(|line| !line.is_empty()).map(str::to_owned).collect();
                app.act(tab, Action::SparseSet { patterns });
            });
        if let Body::Form { intro, .. } = &mut d.body {
            *intro = String::new();
        }
        if info.enabled {
            d.choices.insert(0, super::dialogs::Choice { label: tr!("workspaces-turn-off").into(), kind: Kind::Danger, then: Box::new(move |app, _| app.act(tab, Action::SparseDisable)), again: None });
        }
        // The explanation above the box.
        let fields_note = if info.cone {
            tr!("workspaces-sparse-cone-directories")
        } else {
            tr!("workspaces-only-files-matching-these-patterns-stay")
        };
        if let Body::Form { fields, .. } = &mut d.body {
            fields[0].label = fields_note.into();
        }
        self.dialog = Some(d);
    }

    /// Repository Management: open, favourite and recent repositories with their branch and
    /// changes, and fetch, pull, open or remove one or all of them.
    pub(crate) fn repo_management_dialog(&mut self) {
        let reads: Arc<Mutex<RepositoryReads>> = Default::default();
        let mut query = String::new();
        let mut collapsed: HashSet<&'static str> = HashSet::new();
        let draw = move |app: &mut App, ui: &mut Ui| -> bool {
            let c = p();
            let open: Vec<String> = {
                let mut v: Vec<String> = Vec::new();
                for t in app.tabs.iter().filter_map(|t| t.path()) {
                    if !v.iter().any(|x| super::same_folder(x, t)) {
                        v.push(t.to_owned());
                    }
                }
                v
            };
            let favorites: Vec<String> = app.settings.get("favorites").unwrap_or_default();
            let recents = app.settings.recents();
            // Keyed by name ("Open", "Favorites", "Recent"); headings show the translated title.
            let groups: [(&'static str, Vec<String>); 3] = [("Open", open), ("Favorites", favorites.clone()), ("Recent", recents.clone())];
            let group_title = |key: &str| match key {
                "Open" => tr!("workspaces-open"),
                "Favorites" => tr!("workspaces-favorites"),
                _ => tr!("workspaces-recent"),
            };
            let mut all: Vec<String> = Vec::new();
            for (_, ps) in &groups {
                for p in ps {
                    if !all.contains(p) {
                        all.push(p.clone());
                    }
                }
            }
            let mut run: Option<(Vec<String>, bool)> = None;
            ui.horizontal_wrapped(|ui| {
                let w = (ui.available_width() - 432.0).clamp(140.0, 370.0);
                widgets::field(ui, &mut query, tr!("workspaces-search-repositories"), w, crate::app::theme::size::CONTROL_SM, crate::app::theme::text::SMALL);
                if widgets::button(ui, Kind::Default, Some(Icon::Folder), tr!("workspaces-scan-folder"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                    app.pick_folder(tr!("workspaces-choose-a-folder-to-scan-for"), Pick::ScanRepositoryFolder);
                }
                if widgets::button(ui, Kind::Default, None, tr!("workspaces-refresh-status"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("workspaces-read-the-working-copy-and-branch")).clicked() {
                    reads.lock().unwrap_or_else(|e| e.into_inner()).refresh();
                }
                if widgets::button(ui, Kind::Default, Some(Icon::CloudDownload), tr!("workspaces-fetch-all"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("workspaces-fetch-all-repositories")).clicked() {
                    run = Some((all.clone(), false));
                }
                if widgets::button(ui, Kind::Default, Some(Icon::Download), tr!("workspaces-pull-all"), crate::app::theme::size::CONTROL_SM, true).tip(tr!("workspaces-pull-all-repositories")).clicked() {
                    run = Some((all.clone(), true));
                }
            });
            ui.add_space(crate::app::theme::space::MD);
            let q = query.to_lowercase();
            let mut close = false;
            let mut toggle_fav: Option<String> = None;
            let mut remove: Vec<String> = Vec::new();
            let mut open_paths: Vec<String> = Vec::new();
            // Resizable Repository, Location and Upstream columns, remembered across restarts; the rest of the row
            // shows the branch and its status.
            const DEFAULT_COLUMNS: [f32; 3] = [130.0, 180.0, 125.0];
            const MIN_COLUMN: f32 = 72.0;
            // Leave space for branch details, status and the four hover actions.
            let column_room = (ui.available_width() - 42.0 - 230.0).max(3.0 * MIN_COLUMN);
            let mut cols: [f32; 3] = app.settings.get("repoManagementColumns").unwrap_or(DEFAULT_COLUMNS);
            cols = cols.map(|width| width.clamp(MIN_COLUMN, 600.0));
            let flexible = cols.iter().sum::<f32>() - 3.0 * MIN_COLUMN;
            let room = column_room - 3.0 * MIN_COLUMN;
            if flexible > room {
                cols = cols.map(|width| MIN_COLUMN + (width - MIN_COLUMN) * room / flexible);
            }
            {
                let w = ui.available_width();
                let (head, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
                let mut x = head.left() + 42.0;
                let mut changed = false;
                for (i, title) in [tr!("workspaces-repository"), tr!("workspaces-location"), tr!("workspaces-upstream")].into_iter().enumerate() {
                    ui.painter().text(pos2(x, head.center().y), egui::Align2::LEFT_CENTER, title, super::fonts::semibold(text::CAPTION), c.fg3);
                    x += cols[i];
                    let grip = Rect::from_center_size(pos2(x - 4.0, head.center().y), vec2(8.0, 22.0));
                    let g = ui.interact(grip, ui.scope_id().with(("repo_col", i)), Sense::drag());
                    if g.hovered() || g.dragged() || g.has_focus() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                        ui.painter().line_segment([pos2(x - 4.0, head.top() + 4.0), pos2(x - 4.0, head.bottom() - 4.0)], egui::Stroke::new(1.0, c.fg3));
                    }
                    g.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, tr!("workspaces-resize-column", title = title)));
                    let keyboard = if g.has_focus() {
                        ui.input(|input| {
                            i32::from(input.key_pressed(egui::Key::ArrowRight)) - i32::from(input.key_pressed(egui::Key::ArrowLeft))
                        }) as f32 * 8.0
                    } else { 0.0 };
                    let drag = if g.drag_stopped() { ui.input(|input| input.pointer.delta().x) } else { g.drag_delta().x };
                    let delta = drag + keyboard;
                    if delta != 0.0 {
                        let others: f32 = cols.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, width)| width).sum();
                        let width = (cols[i] + delta).clamp(MIN_COLUMN, (column_room - others).max(MIN_COLUMN));
                        changed |= width != cols[i];
                        cols[i] = width;
                    }
                }
                ui.painter().text(pos2(head.right() - 8.0, head.center().y), egui::Align2::RIGHT_CENTER, tr!("workspaces-branch"), super::fonts::semibold(text::CAPTION), c.fg3);
                if changed {
                    app.settings.set("repoManagementColumns", cols);
                }
            }
            egui::ScrollArea::vertical().max_height(ui.ctx().content_rect().height() * 0.58).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (title, paths) in &groups {
                    let list: Vec<&String> = paths.iter().filter(|p| q.is_empty() || p.to_lowercase().contains(&q)).collect();
                    let is_collapsed = collapsed.contains(title);
                    ui.horizontal(|ui| {
                        ui.set_height(28.0);
                        let heading = format!("{} ({})", group_title(title), list.len());
                        let (r, _) = ui.allocate_exact_size(vec2(14.0, 28.0), Sense::hover());
                        let resp = widgets::clickable(ui, r, ui.auto_id_with(("group_chevron", title)), egui::Role::DisclosureTriangle, &heading, CornerRadius::same(crate::app::theme::radius::SM));
                        widgets::chevron(ui, r, !is_collapsed, 14.0, c.fg2);
                        let head = ui.add(egui::Label::new(egui::RichText::new(heading).font(super::fonts::semibold(text::CAPTION)).color(c.fg2)).sense(Sense::click()));
                        if resp.clicked() || head.clicked() {
                            if is_collapsed { collapsed.remove(title) } else { collapsed.insert(title) };
                        }
                        if list.len() > 1 {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                if *title == "Recent" && widgets::button(ui, widgets::Kind::Default, None, tr!("workspaces-remove-all"), crate::app::theme::size::CONTROL_XS, true).clicked() {
                                    remove.extend(list.iter().map(|s| s.to_string()));
                                }
                                if widgets::button(ui, widgets::Kind::Default, None, &tr!("workspaces-fetch", count = list.len()), crate::app::theme::size::CONTROL_XS, true).clicked() {
                                    run = Some((list.iter().map(|s| s.to_string()).collect(), false));
                                }
                                if *title != "Open" && widgets::button(ui, widgets::Kind::Default, None, &tr!("workspaces-open-repositories", count = list.len()), crate::app::theme::size::CONTROL_XS, true).clicked() {
                                    open_paths.extend(list.iter().map(|s| s.to_string()));
                                }
                            });
                        }
                    });
                    if is_collapsed {
                        continue;
                    }
                    if list.is_empty() {
                        ui.horizontal(|ui| {
                            ui.add_space(crate::app::theme::space::XL);
                            ui.label(egui::RichText::new(if q.is_empty() { tr!("workspaces-none-yet") } else { tr!("workspaces-no-results-found") }).size(text::SMALL).color(c.fg3));
                        });
                    }
                    for path in list {
                        let (read, current) = {
                            let reads = reads.lock().unwrap_or_else(|e| e.into_inner());
                            (reads.rows.get(path).cloned(), reads.generation)
                        };
                        let sum = read.as_ref().map(|entry| &entry.summary);
                        let job = app.tab_of(path).and_then(|tab| app.repo(tab)).and_then(|repo| repo.running.clone())
                            .or_else(|| app.repo_pull_busy(path).then(|| tr!("workspaces-git-operation-running").into()));
                        let w = ui.available_width();
                        let (row, resp) = ui.allocate_exact_size(vec2(w, 46.0), Sense::hover());
                        let hovered = resp.hovered() || ui.rect_contains_pointer(row);
                        if hovered {
                            ui.painter().rect_filled(row, CornerRadius::same(crate::app::theme::radius::SM), c.hoverrow);
                        }
                        let fav = favorites.iter().any(|f| super::same_folder(f, path));
                        let star = Rect::from_min_size(pos2(row.left() + 20.0, row.center().y - 7.0), Vec2::splat(14.0));
                        let fav_label = if fav { tr!("workspaces-remove-repository-from-favorites") } else { tr!("workspaces-add-repository-to-favorites") };
                        let sresp = widgets::clickable(ui, star, ui.scope_id().with(("fav", title, path)), egui::Role::Button, fav_label, CornerRadius::same(crate::app::theme::radius::SM)).tip(fav_label);
                        icons::paint(ui, star, Icon::Star, 14.0, if fav { crate::app::theme::WARN } else if sresp.hovered() { c.white(1.0) } else { c.fg3 });
                        if sresp.clicked() {
                            toggle_fav = Some(path.clone());
                        }
                        let name = super::folder_name(path);
                        let main = sum.and_then(|s| s.main_worktree.as_deref());
                        let ng = widgets::fit(ui, &name, super::fonts::semibold(text::ROW), c.link, cols[0] - 12.0);
                        let label_y = if main.is_some() { row.center().y - 7.0 } else { row.center().y };
                        let nr = Rect::from_min_size(pos2(star.right() + 8.0, label_y - ng.size().y / 2.0), ng.size());
                        if let Some(main) = main {
                            let label = tr!("workspaces-worktree-of", repository = super::folder_name(main));
                            let note = widgets::fit(ui, &label, FontId::proportional(text::MICRO), c.fg3, cols[0] - 12.0);
                            ui.painter().galley(pos2(nr.left(), row.center().y + 1.0), note, c.fg3);
                        }
                        ui.painter().galley(nr.min, ng, c.link);
                        if widgets::clickable(ui, nr, ui.scope_id().with(("open", title, path)), egui::Role::Link, &name, CornerRadius::same(crate::app::theme::radius::SM)).tip(tr!("workspaces-open")).clicked() {
                            open_paths.push(path.clone());
                            close = true;
                        }
                        let location_x = star.right() + 8.0 + cols[0];
                        let pg = widgets::fit_path(ui, path, FontId::proportional(text::ROW), c.fg3, cols[1] - 12.0);
                        let path_rect = Rect::from_min_size(pos2(location_x, row.center().y - pg.size().y / 2.0), pg.size());
                        ui.painter().galley(path_rect.min, pg, c.fg3);
                        ui.interact(path_rect, ui.scope_id().with(("location", title, path)), Sense::hover()).tip(path);
                        if let Some(up) = sum.and_then(|s| s.upstream.as_deref()) {
                            let ug = widgets::fit(ui, up, FontId::proportional(text::SMALL), c.fg2, cols[2] - 12.0);
                            ui.painter().galley(pos2(location_x + cols[1], row.center().y - ug.size().y / 2.0), ug, c.fg2);
                        }
                        let mut x = row.right() - 8.0;
                        // Always there for the keyboard; drawn while the row is hovered.
                        {
                            let shown = hovered;
                            let mut buttons: Vec<(Icon, &str, u8)> = vec![(Icon::FolderOpen, tr!("workspaces-open-in-file-manager"), 2), (Icon::Download, tr!("workspaces-pull-repository"), 1), (Icon::CloudDownload, tr!("workspaces-fetch-repository"), 0)];
                            if *title == "Recent" {
                                buttons.insert(0, (Icon::Trash2, tr!("workspaces-remove-repository"), 3));
                            }
                            for (icon, tip, what) in buttons {
                                let br = Rect::from_min_size(pos2(x - 22.0, row.top() + 2.0), Vec2::splat(22.0));
                                let b = super::widgets::icon_button_at(ui, br, ui.scope_id().with(("btn", title, path, what)), icon, tip, shown);
                                if b.clicked() {
                                    match what {
                                        0 => run = Some((vec![path.clone()], false)),
                                        1 => run = Some((vec![path.clone()], true)),
                                        2 => {
                                            if let Err(error) = gitcraft_core::shell::open_path(Path::new(path)) {
                                                app.toast(false, error);
                                            }
                                        }
                                        _ => remove.push(path.clone()),
                                    }
                                }
                                x -= 26.0;
                            }
                        }
                        let branch_left = location_x + cols[1] + cols[2];
                        let branch_area = Rect::from_min_max(pos2(branch_left, row.top()), row.right_bottom());
                        let branch_painter = ui.painter().with_clip_rect(branch_area);
                        let status_y = row.top() + 14.0;
                        let checked = read.as_ref().map(|entry| tr!("workspaces-checked", age = entry.time));
                        let detail = match (job.as_deref(), checked.as_deref()) {
                            (Some(job), _) => job.to_owned(),
                            (None, _) if read.as_ref().is_none_or(|entry| entry.generation != current) => tr!("workspaces-checking").into(),
                            (None, Some(_)) => checked.clone().unwrap_or_default(),
                            _ => tr!("workspaces-checking").into(),
                        };
                        let detail_width = (branch_area.width() - 8.0).max(0.0);
                        let line = widgets::fit(ui, &detail, FontId::proportional(text::MICRO), c.fg3, detail_width);
                        let line_rect = Rect::from_min_size(pos2(row.right() - 8.0 - line.size().x, row.bottom() - 14.0), line.size());
                        branch_painter.galley(line_rect.min, line, if job.is_some() { c.link } else { c.fg3 });
                        let tip = read.as_ref().and_then(|entry| entry.summary.unavailable.as_deref())
                            .or(checked.as_deref()).unwrap_or(&detail);
                        ui.interact(line_rect, ui.scope_id().with(("readiness", title, path)), Sense::hover()).tip(tip);
                        match sum {
                            Some(s) if !s.exists => {
                                let error = s.unavailable.as_deref().unwrap_or(tr!("workspaces-the-repository-is-unavailable"));
                                let message = widgets::fit(ui, error, FontId::proportional(text::CAPTION), REMOVED, (x - branch_left).max(0.0));
                                let problem = Rect::from_min_size(pos2(x - message.size().x, status_y - message.size().y / 2.0), message.size());
                                branch_painter.galley(problem.min, message, REMOVED);
                                ui.interact(problem, ui.scope_id().with(("open_problem", title, path)), Sense::hover()).tip(error);
                            }
                            Some(s) => {
                                let changes = if s.conflicted { tr!("workspaces-conflicts").into() } else if s.changes > 0 {
                                    tr!("workspaces-change-count", count = s.changes)
                                } else { tr!("workspaces-clean").into() };
                                let r = branch_painter.text(pos2(x, status_y), egui::Align2::RIGHT_CENTER, changes, FontId::proportional(text::CAPTION), if s.changes > 0 { WARN } else { c.fg3 });
                                x = r.left() - 8.0;
                                if s.ahead > 0 || s.behind > 0 {
                                    let r = branch_painter.text(pos2(x, status_y), egui::Align2::RIGHT_CENTER, format!("↑{} ↓{}", s.ahead, s.behind), FontId::proportional(text::CAPTION), c.fg2);
                                    x = r.left() - 8.0;
                                }
                                if let Some(b) = &s.branch
                                    && x - branch_left > 24.0
                                {
                                    let g = widgets::fit(ui, b, FontId::proportional(text::CAPTION), c.white(0.85), x - branch_left - 12.0);
                                    let br = Rect::from_min_size(pos2(x - g.size().x - 12.0, status_y - 9.0), vec2(g.size().x + 12.0, 18.0));
                                    branch_painter.rect_filled(br, CornerRadius::same(crate::app::theme::radius::SM), c.white(0.08));
                                    branch_painter.galley(pos2(br.left() + 6.0, br.center().y - g.size().y / 2.0), g, c.white(0.85));
                                    ui.interact(br, ui.scope_id().with(("branch", title, path)), Sense::hover()).tip(b);
                                }
                            }
                            None => {}
                        }
                    }
                    ui.add_space(crate::app::theme::space::SM);
                }
            });
            let visible = groups.iter().filter(|(title, _)| !collapsed.contains(title)).flat_map(|(_, paths)| paths)
                .filter(|path| q.is_empty() || path.to_lowercase().contains(&q));
            App::check_repository_rows(&reads, &app.ctx, visible);
            if let Some(p) = toggle_fav {
                let mut fav: Vec<String> = app.settings.get("favorites").unwrap_or_default();
                if let Some(i) = fav.iter().position(|f| super::same_folder(f, &p)) {
                    fav.remove(i);
                } else {
                    fav.push(p);
                }
                app.settings.set("favorites", fav);
            }
            if !remove.is_empty() {
                let mut rec = app.settings.recents();
                rec.retain(|r| !remove.iter().any(|x| super::same_folder(x, r)));
                app.settings.set("recents", rec);
            }
            for p in open_paths {
                app.open_repo_checked(&p);
            }
            if let Some((paths, pull)) = run {
                app.run_all(paths, pull, reads.clone(), HashMap::new());
            }
            close
        };
        self.dialog = Some(Dialog::new(tr!("workspaces-repository-management"), Body::Custom(Box::new(draw))).width(760.0).no_cancel());
    }

    pub(super) fn check_repository_rows<'a>(reads: &Arc<Mutex<RepositoryReads>>, ctx: &egui::Context, paths: impl Iterator<Item = &'a String>) {
        let (generation, pending) = {
            let mut reads = reads.lock().unwrap_or_else(|error| error.into_inner());
            let generation = reads.generation;
            if reads.running.len() >= 2 || reads.running.contains(&generation) { return }
            let pending: Vec<_> = paths.filter(|path| reads.requested.insert((*path).clone())).cloned().collect();
            if pending.is_empty() { return }
            reads.running.insert(generation);
            (generation, pending)
        };
        let reads = reads.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for path in pending {
                if reads.lock().unwrap_or_else(|e| e.into_inner()).generation != generation { break }
                let summary = gitcraft_core::extras::repo_summary(Path::new(&path));
                let mut reads = reads.lock().unwrap_or_else(|error| error.into_inner());
                if reads.generation != generation { break }
                reads.rows.insert(path, CheckedRepository { summary, time: chrono::Local::now().format("%H:%M:%S").to_string(), generation });
                ctx.request_repaint();
            }
            let mut reads = reads.lock().unwrap_or_else(|error| error.into_inner());
            reads.running.remove(&generation);
            drop(reads);
            ctx.request_repaint();
        });
    }

    /// Fetch or pull several repositories, three at a time, with progress in the status bar.
    pub(super) fn run_all(&mut self, paths: Vec<String>, pull: bool, refresh: Arc<Mutex<RepositoryReads>>, expected_remotes: HashMap<String, String>) {
        if paths.is_empty() {
            return self.toast(false, if pull { tr!("workspaces-no-repositories-to-pull") } else { tr!("workspaces-no-repositories-to-fetch") });
        }
        // One bulk run at a time, so one can't clear another's progress.
        if self.bulk.is_some() {
            return self.toast(false, tr!("workspaces-wait-for-the-repositories-being-pulled"));
        }
        if paths.iter().any(|path| self.repo_pull_busy(path)) {
            return self.toast(false, tr!("workspaces-wait-for-the-current-repository-operation"));
        }
        self.bulk_batch += 1;
        let batch = self.bulk_batch;
        self.bulk = Some((batch, 0));
        self.busy_repos.extend(paths.iter().cloned());
        // Each repository's pull mode, and its autostash preference for a rebase pull.
        let modes: Vec<SyncOptions> = paths.iter().map(|p| {
            let m = self.pull_mode(p);
            let m = if m == "fetch" { "ff".to_owned() } else { m };
            let autostash = if m == "rebase" { self.repo_pref(p, "pullAutostash").and_then(|v| v.as_bool()) } else { None };
            SyncOptions {
                pull: pull.then_some((m, autostash)),
                initialize_submodules: pull && self.auto_update_submodules(p),
            }
        }).collect();
        let engine = self.engine.clone();
        let total = paths.len();
        let kind = if pull { "pull" } else { "fetch" };
        self.bulk_message = Some(tr!("workspaces-bulk-progress", action = kind, done = 0, total = total));
        self.update_busy();
        let inbox = self.inbox.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let queue: Arc<Mutex<Vec<(String, SyncOptions)>>> = Arc::new(Mutex::new(paths.into_iter().zip(modes).collect()));
            let expected_remotes = Arc::new(expected_remotes);
            let done = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let failed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let workers: Vec<_> = (0..3.min(total)).map(|_| {
                let (q, done, failed, engine, inbox, ctx) = (queue.clone(), done.clone(), failed.clone(), engine.clone(), inbox.clone(), ctx.clone());
                let expected_remotes = expected_remotes.clone();
                std::thread::spawn(move || loop {
                    let Some((path, options)) = q.lock().unwrap_or_else(|e| e.into_inner()).pop() else { break };
                    let remote = expected_remotes.get(&path).map_or("", String::as_str);
                    let result = engine.sync_checkout(&path, remote, options.pull, options.initialize_submodules);
                    let matches = result.is_some();
                    let ok = result.is_some_and(|result| result.ok);
                    if !ok {
                        failed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    // Counts arrive from several workers: only a higher count of this batch shows.
                    inbox.post(super::Msg::Apply(Box::new(move |app: &mut App| {
                        app.finish_busy_repo(&path);
                        if !matches {
                            app.toast(false, tr!("workspaces-skipped-the-folder-no-longer-contains", path = path));
                        }
                        if ok && let Some(tab) = app.tab_of(&path) {
                            app.invalidate_open_prs(tab);
                        }
                        if let Some((b, shown)) = app.bulk.as_mut()
                            && *b == batch
                            && n > *shown
                        {
                            *shown = n;
                            app.bulk_message = Some(tr!("workspaces-bulk-progress", action = kind, done = n, total = total));
                            app.update_busy();
                        }
                    })));
                    ctx.request_repaint();
                })
            }).collect();
            for w in workers {
                let _ = w.join();
            }
            let failed = failed.load(std::sync::atomic::Ordering::Relaxed);
            inbox.post(super::Msg::Apply(Box::new(move |app: &mut App| {
                if app.bulk.is_some_and(|(b, _)| b == batch) {
                    app.bulk = None;
                    app.bulk_message = None;
                    app.update_busy();
                }
                refresh.lock().unwrap_or_else(|e| e.into_inner()).refresh();
                app.toast(failed == 0, tr!("workspaces-bulk-done", action = if pull { "pull" } else { "fetch" }, done = total - failed, total = total, failed = failed));
                app.reload_all();
            })));
            ctx.request_repaint();
        });
    }

    /// Human-readable pull steps and their underlying Git output, newest first.
    pub(crate) fn log_dialog(&mut self) {
        let rows = self.engine.log_entries();
        let repositories: std::collections::BTreeSet<_> = rows.iter().filter_map(|entry| entry.repository.clone()).collect();
        let operations: std::collections::BTreeSet<_> = rows.iter().map(|entry| entry.operation).collect();
        let mut repository = None::<String>;
        let mut operation = None::<&'static str>;
        let mut result = None::<bool>;
        let draw = move |app: &mut App, ui: &mut Ui| {
            let c = p();
            ui.horizontal_wrapped(|ui| {
                crate::app::widgets::combo("activity_repo_filter")
                    .selected_text(repository.as_deref().map_or(tr!("workspaces-all-repositories"), activity_repo_label))
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut repository, None, tr!("workspaces-all-repositories"));
                        for path in &repositories {
                            ui.selectable_value(&mut repository, Some(path.clone()), activity_repo_label(path)).tip(path);
                        }
                    });
                crate::app::widgets::combo("activity_operation_filter")
                    .selected_text(operation.map_or(tr!("workspaces-all-operations"), gitcraft_l10n::text))
                    .width(122.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut operation, None, tr!("workspaces-all-operations"));
                        for category in &operations {
                            ui.selectable_value(&mut operation, Some(*category), gitcraft_l10n::text(category));
                        }
                    });
                crate::app::widgets::combo("activity_result_filter")
                    .selected_text(match result { None => tr!("workspaces-any-result"), Some(true) => tr!("workspaces-succeeded"), Some(false) => tr!("workspaces-failed") })
                    .width(92.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut result, None, tr!("workspaces-any-result"));
                        ui.selectable_value(&mut result, Some(true), tr!("workspaces-succeeded"));
                        ui.selectable_value(&mut result, Some(false), tr!("workspaces-failed"));
                    });
            });
            let visible: Vec<_> = rows.iter().rev().filter(|entry| {
                repository.as_ref().is_none_or(|path| entry.repository.as_ref() == Some(path))
                    && operation.is_none_or(|category| category == entry.operation)
                    && result.is_none_or(|ok| ok == entry.ok)
            }).collect();
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(tr!("workspaces-entries-shown", shown = visible.len(), count = rows.len())).size(text::SMALL).color(c.fg2));
                if widgets::button(ui, Kind::Default, Some(Icon::Copy), tr!("workspaces-copy-summary"), crate::app::theme::size::CONTROL_SM, !visible.is_empty())
                    .tip(tr!("workspaces-copy-the-time-operation-and-result"))
                    .clicked()
                {
                    app.copy(&shareable_activity(&visible));
                }
            });
            ui.separator();
            if visible.is_empty() {
                ui.label(egui::RichText::new(if rows.is_empty() { tr!("workspaces-no-git-activity-yet") } else { tr!("workspaces-no-activity-matches-these-filters") }).size(text::ROW).color(c.fg2));
                return false;
            }
            egui::ScrollArea::vertical().id_salt(("activity_rows", repository.as_deref(), operation, result))
                .auto_shrink([false, false]).show(ui, |ui| {
                for (index, entry) in visible.into_iter().enumerate() {
                    let title = format!("{}  {}", entry.time, entry.command);
                    let color = if entry.ok { c.fg } else { REMOVED };
                    if ui.push_id(index, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if let Some(ms) = entry.duration_ms {
                                let duration = if ms < 1_000 { format!("{ms} ms") } else { format!("{:.1} s", ms as f64 / 1_000.0) };
                                let slow = ms >= 2_000;
                                ui.label(egui::RichText::new(duration).monospace().size(text::CODE)
                                    .color(if slow { WARN } else { c.fg2 }))
                                    .tip(if slow { tr!("workspaces-command-took-at-least-2-seconds") } else { tr!("workspaces-command-duration") });
                            }
                            ui.add(egui::Label::new(egui::RichText::new(title).font(crate::app::fonts::semibold(text::ROW)).color(color)).wrap());
                        });
                        if let Some(repo) = &entry.repository {
                            ui.add(egui::Label::new(egui::RichText::new(activity_repo_label(repo)).size(text::CAPTION).color(c.fg3)).truncate()).tip(repo);
                        }
                        if !entry.output.is_empty() {
                            ui.add(egui::Label::new(egui::RichText::new(&entry.output).size(text::ROW).color(c.fg2)).wrap());
                        }
                        let Some(link) = &entry.pull else { return false };
                        let Some((tab, view)) = app.repos.iter().find_map(|(tab, repo)| {
                            (repo.path == link.repo).then(|| repo.view.as_ref().map(|view| (*tab, view))).flatten()
                        }) else { return false };
                        let stash = link.stash.as_ref().filter(|oid| view.data.stashes.iter().any(|stash| stash.sha == **oid));
                        let conflict = (link.conflicted && view.data.head_sha == link.head && view.data.head_branch.as_deref() == Some(link.branch.as_str()))
                            .then(|| view.data.status.unstaged.iter().find(|file| file.status == 'U')).flatten();
                        let mut target = None;
                        ui.horizontal_wrapped(|ui| {
                            if let Some(file) = conflict
                                && widgets::small(ui, Kind::Default, tr!("workspaces-open-conflict")).clicked()
                            {
                                target = Some((super::repo::Selection::Wip, Some(file.path.clone())));
                            }
                            if let Some(oid) = stash
                                && widgets::small(ui, Kind::Default, tr!("workspaces-review-stash")).clicked()
                            {
                                target = Some((super::repo::Selection::Commit(oid.clone()), None));
                            }
                        });
                        if let Some((selection, conflict)) = target {
                            app.open_repo(&link.repo);
                            if let Some(repo) = app.repo_mut(tab) {
                                repo.ui.select(selection);
                                repo.ui.conflict = conflict;
                                repo.ui.issue = None;
                                repo.ui.pr = None;
                            }
                            return true;
                        }
                        false
                    }).inner {
                        return true;
                    }
                    ui.add_space(crate::app::theme::space::SM);
                }
                false
            }).inner
        };
        self.dialog = Some(Dialog::new(tr!("workspaces-activity-log"), Body::Custom(Box::new(draw))).width(760.0).resizable_height(420.0).cancel_label(tr!("workspaces-close")));
    }

    pub(crate) fn plan_dialog(&mut self) {
        /// How far along a stage is.
        #[derive(Clone, Copy)]
        enum Progress {
            Done,
            Underway,
            /// No stage is planned yet; keep the badge for the stages to come.
            #[allow(dead_code)]
            Planned,
        }
        impl Progress {
            fn done(self) -> bool {
                matches!(self, Progress::Done)
            }
            /// The badge's ink, or `None` for a neutral badge.
            fn ink(self) -> Option<Color32> {
                match self {
                    Progress::Done => Some(GOOD),
                    Progress::Underway => Some(WARN),
                    Progress::Planned => None,
                }
            }
            fn badge(self) -> &'static str {
                match self {
                    Progress::Done => tr!("workspaces-plan-done"),
                    Progress::Underway => tr!("workspaces-plan-in-progress"),
                    Progress::Planned => tr!("workspaces-plan-planned"),
                }
            }
        }
        let draw = move |_app: &mut App, ui: &mut Ui| {
            // (number, the mark's name, title, how far along, its features)
            let stages: [(u32, &str, &str, Progress, &str); 6] = [
                (1, tr!("workspaces-stage-1"), tr!("workspaces-plan-main-window"), Progress::Done, tr!("workspaces-tabs-toolbar-panels-commit-graph-stage")),
                (2, tr!("workspaces-stage-2"), tr!("workspaces-plan-deeper-graph-and-diffs"), Progress::Done, tr!("workspaces-hunk-inline-split-diffs-line-staging")),
                (3, tr!("workspaces-stage-3"), tr!("workspaces-rewriting-history-and-conflicts"), Progress::Done, tr!("workspaces-interactive-rebase-merge-conflict-tool-reword")),
                (4, tr!("workspaces-stage-4"), tr!("workspaces-repository-management-and-accounts"), Progress::Done, tr!("workspaces-remotes-worktrees-submodules-gitflow-lfs-credent")),
                (5, tr!("workspaces-stage-5"), tr!("workspaces-productivity"), Progress::Done, tr!("workspaces-command-palette-built-in-terminal-workspaces")),
                (6, tr!("workspaces-stage-6"), tr!("workspaces-online-services-ai-and-shipping"), Progress::Underway, tr!("workspaces-pull-requests-issues-launchpad-cloud-patches")),
            ];
            for (number, mark, title, progress, items) in stages {
                widgets::stage_card(ui, number, progress.done(), mark, title, (progress.badge(), progress.ink()), items);
                ui.add_space(crate::app::theme::space::SM);
            }
            false
        };
        self.dialog = Some(Dialog::new(tr!("workspaces-gitcraft-feature-plan"), Body::Custom(Box::new(draw))).width(600.0).cancel_label(tr!("workspaces-close")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_refreshes_wait_for_a_free_worker_without_consuming_the_request() {
        let reads = Arc::new(Mutex::new(RepositoryReads {
            generation: 2, running: HashSet::from([0, 1]), ..Default::default()
        }));
        let ctx = egui::Context::default();
        for _ in 0..10 {
            reads.lock().unwrap().refresh();
            App::check_repository_rows(&reads, &ctx, [String::from("pending")].iter());
        }
        let state = reads.lock().unwrap();
        assert_eq!(state.running.len(), 2);
        assert!(state.requested.is_empty());
    }

    #[test]
    fn a_refresh_can_start_while_an_older_read_is_still_running() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_string_lossy().into_owned();
        let reads = Arc::new(Mutex::new(RepositoryReads { generation: 1, running: HashSet::from([0]), ..Default::default() }));
        let ctx = egui::Context::default();
        App::check_repository_rows(&reads, &ctx, [path.clone()].iter());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            if reads.lock().unwrap().rows.contains_key(&path) {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "the newer generation should read the repository");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let state = reads.lock().unwrap();
        assert_eq!(state.generation, 1);
        assert_eq!(state.rows[&path].generation, 1);
    }
}
