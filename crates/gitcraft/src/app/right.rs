//! The right panel: staging and committing (or stashing, or saving a patch) for the working
//! changes, and the details of a selected commit, a comparison of two commits, or what can be
//! done with several picked commits.

use super::widgets::Tip;
use super::App;
use super::ctxmenu::{self, Later};
use super::icons::{self, Icon};
use super::repo::{DiffTarget, Draft, Loaded, RepoTab, Selection};
use super::theme::{ACCENT, BAD, GOOD, p};
use super::widgets::{self, Kind, MODIFIED, REMOVED, SELECTED_BRANCH};
use egui::{Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use gitcraft_core::actions::{Action, StashRecovery, StashRecoveryKind};
use gitcraft_core::git::{DiffSource, FileChange, WORKDIR, WorkStatus};
use gitcraft_core::session::{TreeEntry, TreeKind};
use std::collections::{BTreeMap, BTreeSet};
use crate::app::theme::text;

mod spelling;

#[derive(Default)]
pub(super) struct CommitTree {
    sha: String,
    browsing: bool,
    search: String,
    expanded: BTreeSet<String>,
    directories: BTreeMap<String, Loaded<Vec<TreeEntry>>>,
}

enum CommitTreeRow<'a> {
    Entry(&'a TreeEntry, String),
    Note(&'a str),
    Failed { folder: String, error: &'a str },
}

impl CommitTree {
    fn visible_rows<'a>(&'a self, folder: &str, depth: usize, search: &str, rows: &mut Vec<(usize, CommitTreeRow<'a>)>, missing: &mut Vec<String>) {
        match self.directories.get(folder) {
            Some(Loaded::Ready(entries)) => {
                let start = rows.len();
                for entry in entries {
                    let directory = entry.kind == TreeKind::Directory;
                    let path = if folder.is_empty() { entry.name.clone() } else { format!("{folder}/{}", entry.name) };
                    if !directory && !search.is_empty() && !path.to_lowercase().contains(search) {
                        continue;
                    }
                    rows.push((depth, CommitTreeRow::Entry(entry, path.clone())));
                    if directory && self.expanded.contains(&path) {
                        self.visible_rows(&path, depth + 1, search, rows, missing);
                    }
                }
                if rows.len() == start {
                    rows.push((depth, CommitTreeRow::Note(if search.is_empty() { tr!("panels-this-folder-is-empty") } else { tr!("panels-no-matching-files") })));
                }
            }
            Some(Loaded::Failed(error)) => rows.push((depth, CommitTreeRow::Failed { folder: folder.to_owned(), error })),
            state => {
                rows.push((depth, CommitTreeRow::Note(tr!("panels-loading-files"))));
                if state.is_none() {
                    missing.push(folder.to_owned());
                }
            }
        }
    }


}

/// The working-changes panel's own state.
#[derive(Default)]
pub struct WorkUi {
    pub tab: WorkTab,
    pub options_open: bool,
    pub(super) commit_identity: Option<(u64, Loaded<gitcraft_core::accounts::CommitIdentity>)>,
    pub unstaged_closed: bool,
    pub staged_closed: bool,
    file_filter: String,
    pub stash_message: String,
    stash_scope: StashScope,
    pub skip_hooks: Option<bool>,
    pub sign_off: bool,
    pub coauthors: String,
    /// The commit running now: the draft and co-authors it was made from, and whether to push
    /// once it succeeds.
    pub submitted: Option<Submitted>,
    /// Folders closed in the tree view.
    pub closed: std::collections::HashSet<String>,
    /// Files picked with Ctrl- or Shift-click, for a menu or Space that acts on all of them.
    picked: Picked,
    pub template_applied: bool,
    pub abort_merge_prefill: Option<Draft>,
    pub commit_ai_error: Option<String>,
    summary_spelling: spelling::State,
    description_spelling: spelling::State,
}

/// Files picked together, all from one of the two working lists.
#[derive(Default)]
struct Picked {
    staged: bool,
    paths: BTreeSet<String>,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum WorkTab {
    #[default]
    Commit,
    Stash,
    Patch,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum StashScope {
    #[default]
    All,
    Tracked,
    KeepStaged,
    Untracked,
}

impl StashScope {
    const CHOICES: [Self; 4] = [Self::All, Self::Tracked, Self::KeepStaged, Self::Untracked];

    fn label(self) -> &'static str {
        match self {
            Self::All => tr!("panels-all-changes"),
            Self::Tracked => tr!("panels-tracked-changes-only"),
            Self::KeepStaged => tr!("panels-keep-staged-changes"),
            Self::Untracked => tr!("panels-untracked-files-only"),
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::All => tr!("panels-include-staged-unstaged-and-untracked-files"),
            Self::Tracked => tr!("panels-new-untracked-files-stay-in-the"),
            Self::KeepStaged => tr!("panels-stash-changes-and-new-files-while"),
            Self::Untracked => tr!("panels-leave-tracked-edits-and-the-index"),
        }
    }

    fn action(self, message: String) -> Action {
        match self {
            Self::All => Action::Stash { message },
            Self::Tracked => Action::StashTracked { message },
            Self::KeepStaged => Action::StashKeepIndex { message },
            Self::Untracked => Action::StashUntracked { message },
        }
    }
}

/// The heights the work form can take, leaving the file lists at least 60 px.
const WORK_FORM_MIN: f32 = 120.0;
const WORK_FORM_MAX: f32 = 800.0;
const WORK_FORM_DEFAULT: f32 = 300.0;
const WORK_FORM_HEIGHT: &str = "workFormHeight";

/// The heights a commit's description can take, leaving the rest of the details panel on screen.
const COMMIT_BODY_MIN: f32 = 44.0;
const COMMIT_BODY_DEFAULT: f32 = 120.0;
const COMMIT_BODY_MAX: f32 = 600.0;
/// The space the details panel keeps under the description: grip, checks, author row, parent
/// link, files header, view switch, the tree's Collapse All button and two changed-file rows.
const COMMIT_BODY_ROOM: f32 = 304.0;
const COMMIT_BODY_HEIGHT: &str = "commitDescriptionHeight";

/// Files changed in the index and the working folder, counted once.
pub fn working_changes(s: &WorkStatus) -> (usize, usize, usize, usize) {
    let mut files: BTreeMap<&str, &FileChange> = s.staged.iter().map(|f| (f.path.as_str(), f)).collect();
    for f in &s.unstaged {
        let staged = files.get(f.path.as_str()).copied();
        files.insert(f.path.as_str(), if staged.is_some_and(|x| x.status == 'A' || x.status == 'R') { staged.expect("checked") } else { f });
    }
    let total = files.len();
    let added = files.values().filter(|f| f.status == 'A' || f.status == '?').count();
    let deleted = files.values().filter(|f| f.status == 'D').count();
    (total, added, deleted, total - added - deleted)
}

fn discard_summary(status: &WorkStatus) -> String {
    let untracked = status.unstaged.iter().filter(|f| f.status == '?').count();
    let staged = status.staged.len();
    let unstaged = status.unstaged.len() - untracked;
    let (total, ..) = working_changes(status);
    let overlap = if total < staged + unstaged + untracked {
        tr!("panels-a-file-with-staged-and-unstaged")
    } else {
        ""
    };
    tr!("panels-discard-summary", count = total, staged = staged, unstaged = unstaged, untracked = untracked, overlap = overlap)
}

fn file_matches(file: &FileChange, search: &str) -> bool {
    search.is_empty() || file.path.to_lowercase().contains(search)
        || file.original_path.as_ref().is_some_and(|path| path.to_lowercase().contains(search))
}

fn stash_recovery_counts(recovery: &StashRecovery, status: &WorkStatus) -> (usize, usize, usize) {
    let paths: std::collections::HashSet<_> = recovery.paths.iter().chain(&recovery.stash_paths).map(String::as_str).collect();
    let affected = |file: &&FileChange| paths.contains(file.path.as_str());
    let staged = status.staged.iter().filter(affected).count();
    let (unresolved, unstaged) = status.unstaged.iter().filter(affected)
        .fold((0, 0), |(conflicts, working), file| {
            if file.status == 'U' { (conflicts + 1, working) } else { (conflicts, working + 1) }
        });
    (unresolved, staged, unstaged)
}

fn stash_recovery_panel(ui: &mut Ui, recovery: &StashRecovery, view: &gitcraft_core::session::RepoView, tab_ui: &mut super::repo::TabUi) -> bool {
    let c = p();
    let (unresolved, staged, unstaged) = stash_recovery_counts(recovery, &view.data.status);
    let stash = recovery.stash_sha.as_ref().and_then(|sha| view.data.stashes.iter().find(|stash| &stash.sha == sha));
    let (title, instruction) = match recovery.kind {
        StashRecoveryKind::Pop => (tr!("panels-stash-pop-stopped-on-conflicts"), tr!("panels-resolve-the-files-to-keep-the")),
        StashRecoveryKind::Apply => (tr!("panels-stash-apply-stopped-on-conflicts"), tr!("panels-resolve-the-files-to-keep-the")),
        StashRecoveryKind::Branch => (tr!("panels-stash-branch-stopped-on-conflicts"), tr!("panels-resolve-the-files-on-the-new")),
        StashRecoveryKind::Pull => (tr!("panels-pull-completed-with-autostash-conflicts"), tr!("panels-the-upstream-changes-are-on-the")),
    };
    let other_conflicts = view.data.status.unstaged.iter().any(|file| file.status == 'U' && !recovery.paths.contains(&file.path));
    let tone = if unresolved > 0 || other_conflicts { MODIFIED } else { GOOD };
    let mut review = false;
    let mut dismiss = false;
    widgets::callout(Some(tone)).outer_margin(egui::Margin::symmetric(crate::app::theme::space::SM as i8, crate::app::theme::space::XS as i8)).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(crate::app::theme::space::XS, crate::app::theme::space::XS);
            ui.label(egui::RichText::new(if unresolved > 0 { title } else if other_conflicts { tr!("panels-other-conflicts-remain") } else { tr!("panels-stash-conflicts-resolved") }).font(crate::app::fonts::semibold(text::BODY)).color(c.fg));
            let paths = recovery.paths.len();
            let scope = if recovery.stash_paths.is_empty() { "conflict" } else { "stash" };
            ui.label(egui::RichText::new(tr!("panels-recovery-summary", scope = scope, unresolved = unresolved, staged = staged, unstaged = unstaged)).size(text::SMALL).color(c.fg2));
            if let Some(stash) = stash {
                let sha: String = stash.sha.chars().take(7).collect();
                ui.add(egui::Label::new(egui::RichText::new(tr!("panels-retained-stash", sha = sha, message = stash.display_message())).size(text::SMALL).color(c.fg)).truncate())
                    .tip(stash.display_message());
            } else if recovery.stash_sha.is_none() {
                ui.label(egui::RichText::new(tr!("panels-check-stashes-for-the-copy-git")).size(text::SMALL).color(c.fg2));
            } else {
                ui.label(egui::RichText::new(tr!("panels-the-original-stash-is-absent-from")).size(text::SMALL).color(c.fg2));
            }
            ui.label(egui::RichText::new(if unresolved > 0 { instruction.to_owned() } else {
                tr!("panels-review-resolved-stash-paths", count = paths)
            }).size(text::SMALL).color(c.fg2));
            ui.horizontal_wrapped(|ui| {
                if stash.is_some() {
                    review = widgets::small(ui, Kind::Default, tr!("panels-review-stash")).clicked();
                }
                if unresolved == 0 {
                    dismiss = widgets::small(ui, Kind::Default, tr!("panels-dismiss")).clicked();
                }
            });
        });
    if review && let Some(stash) = stash {
        tab_ui.select(Selection::Commit(stash.sha.clone()));
        tab_ui.conflict = None;
    }
    dismiss
}

/// Add Co-authored-by trailers for each `Name <email>` in the comma-separated list.
/// Show a working change in the centre, in place of an open conflict.
fn show_working_file(ui: &mut super::repo::TabUi, file: FileChange, staged: bool) {
    ui.conflict = None;
    ui.diff = Some(DiffTarget { source: if staged { DiffSource::Staged } else { DiffSource::Unstaged }, untracked: file.status == '?', file: file.path, parent: None });
}

/// What a commit was made from, kept until its result arrives.
#[derive(Clone, Default)]
pub struct Submitted {
    pub draft: super::repo::Draft,
    pub coauthors: String,
    pub push: bool,
}

/// Parse every co-author before queuing a commit. An invalid fragment
/// must not silently turn the remainder of a name into a different credit.
pub fn with_coauthors(description: &str, list: &str) -> Option<String> {
    if list.trim().is_empty() { return Some(description.to_owned()); }
    if list.contains(['\n', '\r']) { return None; }
    let mut quoted = false;
    let entries = list.split(|ch| {
        if ch == '"' { quoted = !quoted; }
        ch == ',' && !quoted
    });
    let mut trailers = Vec::new();
    for entry in entries {
        let (name, rest) = entry.trim().split_once('<')?;
        let name = name.trim();
        let name = if let Some(quoted) = name.strip_prefix('"') {
            quoted.strip_suffix('"')?
        } else {
            name
        };
        let email = rest.strip_suffix('>')?;
        if name.trim().is_empty() || name.contains(['"', '>']) || !email.contains('@')
            || email.contains(char::is_whitespace) || email.contains(['<', '>', '"']) {
            return None;
        }
        trailers.push(format!("Co-authored-by: {name} <{email}>"));
    }
    let trailers = trailers.join("\n");
    Some(if description.trim().is_empty() { trailers } else { format!("{}\n\n{trailers}", description.trim_end()) })
}

struct TreeNode<'a> {
    name: String,
    path: String,
    dirs: BTreeMap<String, TreeNode<'a>>,
    files: Vec<&'a FileChange>,
    counts: [usize; 3],
}

fn build_tree<'a>(files: &[&'a FileChange]) -> TreeNode<'a> {
    let mut root = TreeNode { name: String::new(), path: String::new(), dirs: BTreeMap::new(), files: Vec::new(), counts: [0; 3] };
    for f in files {
        let parts: Vec<&str> = f.path.split('/').collect();
        let mut node = &mut root;
        for part in &parts[..parts.len() - 1] {
            let path = if node.path.is_empty() { part.to_string() } else { format!("{}/{part}", node.path) };
            node = node.dirs.entry(part.to_string()).or_insert_with(|| TreeNode { name: part.to_string(), path, dirs: BTreeMap::new(), files: Vec::new(), counts: [0; 3] });
        }
        node.files.push(f);
    }
    fn rollup(n: &mut TreeNode) {
        for f in &n.files {
            match f.status {
                'A' | '?' => n.counts[1] += 1,
                'D' => n.counts[2] += 1,
                _ => n.counts[0] += 1,
            }
        }
        let mut add = [0; 3];
        for d in n.dirs.values_mut() {
            rollup(d);
            for (total, count) in add.iter_mut().zip(d.counts) {
                *total += count;
            }
        }
        for (count, total) in n.counts.iter_mut().zip(add) {
            *count += total;
        }
    }
    rollup(&mut root);
    root
}

/// What a file row does.
pub struct FileRows<'a> {
    pub files: &'a [FileChange],
    pub active: Option<&'a str>,
    /// The hover button: (label, kind).
    pub button: Option<(&'a str, Kind)>,
    pub partially_staged: Option<&'a BTreeSet<&'a str>>,
    /// The files picked in this list; `None` where files can't be picked together.
    pub picked: Option<&'a BTreeSet<String>>,
}

pub enum FileEvent {
    Open(FileChange),
    /// The open file's row was clicked again: close the file, as its back button does.
    Close,
    /// Stage or unstage a file. `next` is the file of the same list to show in its place.
    /// `button`: asked with the row's button rather than the row itself.
    Move { file: FileChange, next: Option<FileChange>, button: bool },
    /// Stage or unstage all the picked files.
    MoveAll(Vec<String>),
    /// These are the picked files now.
    Pick(BTreeSet<String>),
}

/// The files picked after a Ctrl- or Shift-click on `path`. `shown` is the list in the order on screen.
fn pick_files(shown: &[&FileChange], picked: &BTreeSet<String>, active: Option<&str>, path: &str, range: bool) -> BTreeSet<String> {
    let position = |wanted: &str| shown.iter().position(|f| f.path == wanted);
    if range && let Some(clicked) = position(path) {
        // From the file on screen if it is among the picked, otherwise from the first of them.
        let from = active.filter(|a| picked.is_empty() || picked.contains(*a)).and_then(position)
            .or_else(|| shown.iter().position(|f| picked.contains(&f.path)))
            .unwrap_or(clicked);
        return shown[from.min(clicked)..=from.max(clicked)].iter().map(|f| f.path.clone()).collect();
    }
    let mut next = picked.clone();
    // A selection starts with the file on screen.
    if next.is_empty() && let Some(active) = active.filter(|a| position(a).is_some()) {
        next.insert(active.to_owned());
    }
    if !next.remove(path) {
        next.insert(path.to_owned());
    }
    next
}

impl App {
    pub(super) fn invalidate_commit_identities(&mut self) {
        for repo in self.repos.values_mut() {
            repo.work.commit_identity = None;
        }
    }

    fn want_commit_identity(&mut self, tab: u64) {
        let Some(repo) = self.repo_mut(tab).filter(|repo| repo.work.commit_identity.is_none()) else { return };
        let request = super::unique_id();
        let path = repo.path.clone();
        repo.work.commit_identity = Some((request, Loaded::Loading));
        self.spawn(move || {
            let identity = gitcraft_core::accounts::commit_identity(std::path::Path::new(&path));
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if let Some(repo) = app.repo_mut(tab)
                    && repo.work.commit_identity.as_ref().is_some_and(|(current, _)| *current == request)
                {
                    repo.work.commit_identity = Some((request, Loaded::Ready(identity)));
                }
            }))
        });
    }

    /// Draw a file list in path or tree view; returns what was clicked.
    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn file_list(&self, ui: &mut Ui, id: egui::Id, rows: FileRows, closed: &mut std::collections::HashSet<String>, menu: &dyn Fn(&FileChange) -> Vec<ctxmenu::Entry>, folder_menu: Option<&dyn Fn(&str, egui::Id) -> Vec<ctxmenu::Entry>>, later: &mut Vec<Later>) -> Option<FileEvent> {
        let c = p();
        let tree = self.settings.string("fileView", "tree") == "tree";
        let by_status = self.settings.string("fileSort", "path") == "status";
        let mut sorted: Vec<&FileChange> = rows.files.iter().collect();
        sorted.sort_by(|a, b| if by_status { a.status.cmp(&b.status).then(a.path.cmp(&b.path)) } else { a.path.cmp(&b.path) });
        let mut event = None;
        let row_id = |path: &str| id.with(("file", self.active, path));
        let chosen = rows.picked.filter(|picked| !picked.is_empty());
        let file_row = |ui: &mut Ui, f: &FileChange, shown: &[&FileChange], indent: usize, label: &str, event: &mut Option<FileEvent>, later: &mut Vec<Later>| {
            let w = ui.available_width();
            let (_, rect) = ui.allocate_space(vec2(w, 24.0));
            let resp = ui.interact(rect, row_id(&f.path), Sense::click());
            let picked = chosen.is_some_and(|chosen| chosen.contains(&f.path));
            // With files picked, the highlight shows which; otherwise it marks the file on screen.
            if picked || chosen.is_none() && rows.active == Some(f.path.as_str()) {
                ui.painter().rect_filled(rect, CornerRadius::ZERO, c.selrow);
            } else if resp.hovered() {
                ui.painter().rect_filled(rect, CornerRadius::ZERO, c.hoverrow);
            }
            let x = rect.left() + 12.0 + indent as f32 * 14.0;
            widgets::status_mark(ui, Rect::from_min_size(pos2(x, rect.center().y - 7.0), Vec2::splat(14.0)), f.status);
            let partial = rows.partially_staged.is_some_and(|paths| paths.contains(f.path.as_str()));
            let mut right = rect.right() - 8.0;
            let mut button_hit = false;
            if let Some((label, kind)) = rows.button
                && (ui.rect_contains_pointer(rect) || rows.active == Some(f.path.as_str()))
            {
                let galley = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(text::CAPTION), c.fg);
                let bw = galley.size().x + 12.0;
                if right - bw - x >= 46.0 {
                    let br = Rect::from_min_size(pos2(right - bw, rect.center().y - 10.0), vec2(bw, 20.0));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(br));
                    if widgets::button(&mut child, kind, None, label, crate::app::theme::size::CONTROL_XS, true).clicked() {
                        button_hit = true;
                        *event = Some(FileEvent::Move { file: f.clone(), next: None, button: true });
                    }
                    right -= bw + 6.0;
                }
            }
            if partial && right - x > 55.0 {
                let label = widgets::badge_galley(ui, tr!("panels-partially-staged"), widgets::Tone::Neutral);
                let width = widgets::badge_width(&label);
                if right - x - width > 78.0 {
                    let badge = widgets::paint_badge(ui.painter(), pos2(right - width, rect.center().y), label, widgets::Tone::Neutral);
                    right = badge.left() - 6.0;
                } else {
                    let mark = Rect::from_center_size(pos2(right - 6.0, rect.center().y), Vec2::splat(12.0));
                    icons::paint(ui, mark, Icon::CircleDot, 12.0, c.fg2);
                    right -= 17.0;
                }
            }
            let g = widgets::fit(ui, label, FontId::proportional(text::ROW), c.white(0.85), right - x - 20.0);
            ui.painter().galley(pos2(x + 20.0, rect.center().y - g.size().y / 2.0), g, c.fg);
            let mut tip = match &f.original_path {
                Some(old) => format!("{old} → {}", f.path),
                None => f.path.clone(),
            };
            let name = if partial { tr!("panels-partially-staged-2", path = f.path) } else { f.path.clone() };
            resp.widget_info(|| match picked {
                true => egui::WidgetInfo::selected(egui::Role::Button, true, true, &name),
                false => egui::WidgetInfo::labeled(egui::Role::Button, true, &name),
            });
            widgets::focus_ring(ui, &resp, rect.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
            if partial {
                tip.push_str(tr!("panels-partially-staged-this-file-has-staged"));
            }
            let resp = resp.tip(tip);
            if resp.clicked() && !button_hit {
                let held = super::graph::click_modifiers(ui, &resp);
                let space = resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Space));
                // Where files can be staged, a double-click or Space does it; Enter only shows the file.
                let moves = rows.button.is_some() && (resp.double_clicked() || space);
                // A plain mouse click on the open file closes it; Enter and a double-click don't.
                let again = chosen.is_none() && rows.active == Some(f.path.as_str()) && resp.clicked_by(egui::PointerButton::Primary)
                    && !resp.double_clicked() && held.is_none();
                *event = Some(match (rows.picked, chosen) {
                    (Some(_), _) if resp.clicked_by(egui::PointerButton::Primary) && (held.command || held.shift) => {
                        let before = chosen.cloned().unwrap_or_default();
                        FileEvent::Pick(pick_files(shown, &before, rows.active, &f.path, held.shift))
                    }
                    (_, Some(chosen)) if space && picked && chosen.len() > 1 => FileEvent::MoveAll(chosen.iter().cloned().collect()),
                    _ if moves => FileEvent::Move { file: f.clone(), next: None, button: false },
                    _ if again => FileEvent::Close,
                    _ => FileEvent::Open(f.clone()),
                });
            }
            // A menu opened elsewhere is about that file alone.
            if resp.secondary_clicked() && rows.picked.is_some() && !picked {
                *event = Some(FileEvent::Pick(BTreeSet::new()));
            }
            let f2 = f.clone();
            ctxmenu::attach(&resp, later, || menu(&f2));
        };
        // The file that takes the moved one's place, among the rows in the order they are shown.
        let follow = |ui: &Ui, shown: &[&FileChange], event: &mut Option<FileEvent>| {
            let Some(FileEvent::Move { file, next, button }) = event else { return };
            let Some(at) = shown.iter().position(|f| f.path == file.path) else { return };
            let Some(neighbour) = shown.get(at + 1).or_else(|| at.checked_sub(1).map(|before| &shown[before])) else { return };
            let focused = ui.memory(|m| m.has_focus(row_id(&file.path)));
            if focused {
                ui.memory_mut(|m| m.request_focus(row_id(&neighbour.path)));
            }
            // The button of a file that isn't shown leaves the view where it is. A double-click on a row
            // moves on even when both clicks arrived before the row became the one on screen.
            if !*button || focused || rows.active == Some(file.path.as_str()) {
                *next = Some((*neighbour).clone());
            }
        };
        if !tree {
            for f in &sorted {
                file_row(ui, f, &sorted, 0, &f.path, &mut event, later);
            }
            follow(ui, &sorted, &mut event);
            return event;
        }
        let root = build_tree(&sorted);
        let mut all_dirs = Vec::new();
        fn collect(n: &TreeNode, out: &mut Vec<String>) {
            for d in n.dirs.values() {
                out.push(d.path.clone());
                collect(d, out);
            }
        }
        collect(&root, &mut all_dirs);
        if !all_dirs.is_empty() {
            let any_open = all_dirs.iter().any(|d| !closed.contains(d));
            ui.horizontal(|ui| {
                ui.add_space(crate::app::theme::space::MD);
                let resp = widgets::button(ui, widgets::Kind::Default, None, if any_open { tr!("panels-collapse-all") } else { tr!("panels-expand-all") }, crate::app::theme::size::CONTROL_XS, true);
                if resp.clicked() {
                    if any_open {
                        closed.extend(all_dirs.iter().cloned());
                    } else {
                        closed.clear();
                    }
                }
            });
        }
        let mut stack: Vec<(&TreeNode, usize)> = vec![(&root, 0)];
        // Depth-first: folders first (by name), then files.
        fn walk<'a>(n: &'a TreeNode<'a>, depth: usize, out: &mut Vec<(Option<&'a TreeNode<'a>>, Option<&'a FileChange>, usize)>, closed: &std::collections::HashSet<String>) {
            for d in n.dirs.values() {
                out.push((Some(d), None, depth));
                if !closed.contains(&d.path) {
                    walk(d, depth + 1, out, closed);
                }
            }
            for f in &n.files {
                out.push((None, Some(f), depth));
            }
        }
        stack.clear();
        let mut flat = Vec::new();
        walk(&root, 0, &mut flat, closed);
        let mut toggle: Option<String> = None;
        let shown: Vec<&FileChange> = flat.iter().filter_map(|(_, file, _)| *file).collect();
        for (dir, file, depth) in flat {
            if let Some(d) = dir {
                let w = ui.available_width();
                let (_, rect) = ui.allocate_space(vec2(w, 24.0));
                // Named after the folder, not the row it is on: an open menu is kept by this id, and a
                // refresh must not hand it to whichever folder moves into the row.
                let resp = ui.interact(rect, id.with((self.active, &d.path)), Sense::click());
                let is_open = !closed.contains(&d.path);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle, true, &d.name));
                ui.ctx().accesskit_node_builder(resp.id, |node| node.set_expanded(is_open));
                widgets::focus_ring(ui, &resp, rect.shrink(2.0), CornerRadius::same(crate::app::theme::radius::SM));
                if resp.hovered() {
                    ui.painter().rect_filled(rect, CornerRadius::ZERO, c.hoverrow);
                }
                let x = rect.left() + 10.0 + depth as f32 * 14.0;
                let is_closed = closed.contains(&d.path);
                widgets::chevron(ui, Rect::from_min_size(pos2(x, rect.center().y - 6.0), Vec2::splat(12.0)), !is_closed, 12.0, c.fg2);
                icons::paint(ui, Rect::from_min_size(pos2(x + 18.0, rect.center().y - 6.5), Vec2::splat(13.0)), Icon::Folder, 13.0, c.fg2);
                let g = ui.painter().layout_no_wrap(d.name.clone(), FontId::proportional(text::ROW), c.fg2);
                let gw = g.size().x;
                ui.painter().galley(pos2(x + 37.0, rect.center().y - g.size().y / 2.0), g, c.fg2);
                if is_closed {
                    widgets::counts(ui, ui.painter(), x + 37.0 + gw + 6.0, rect.center().y, d.counts, crate::app::theme::text::CAPTION);
                }
                if resp.clicked() {
                    toggle = Some(d.path.clone());
                }
                if let Some(folder_menu) = folder_menu {
                    let key = resp.id.with(&d.path);
                    // Each opening asks Git again.
                    if resp.secondary_clicked() {
                        ui.data_mut(|data| data.remove::<ctxmenu::FolderProbe>(key));
                    }
                    ctxmenu::attach(&resp, later, || folder_menu(&d.path, key));
                }
            } else if let Some(f) = file {
                let name = f.path.rsplit('/').next().unwrap_or(&f.path).to_owned();
                file_row(ui, f, &shown, depth, &name, &mut event, later);
            }
        }
        if let Some(t) = toggle
            && !closed.remove(&t)
        {
            closed.insert(t);
        }
        follow(ui, &shown, &mut event);
        event
    }

    pub(crate) fn right_panel(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, later: &mut Vec<Later>) {
        let c = p();
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, CornerRadius::ZERO, c.panel);
        let Some(v) = r.view.as_ref() else { return };
        let (total, ..) = working_changes(&v.data.status);
        let inspecting = matches!(r.ui.selection(), Selection::Commit(_)) || r.ui.multi.len() > 1
            || r.ui.compare_workdir.is_some() || r.ui.history.as_ref().is_some_and(|view| view.sha.is_some())
            || r.ui.diff.as_ref().is_some_and(|diff| matches!(diff.source, DiffSource::Commit(_) | DiffSource::Range(_, _)));
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        if inspecting && total > 0 {
            let w = ui.available_width();
            let (bar, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
            ui.painter().rect_filled(bar, CornerRadius::ZERO, ACCENT.gamma_multiply(0.4));
            let text = tr!("panels-file-changes-in-working-directory", count = total);
            let bw = 100.0;
            let g = widgets::fit(ui, &text, FontId::proportional(text::SMALL), c.white(1.0), (w - bw - 28.0).max(0.0));
            let x0 = bar.center().x - (g.size().x + 8.0 + bw) / 2.0;
            ui.painter().galley(pos2(x0, bar.center().y - g.size().y / 2.0), g.clone(), c.white(1.0));
            let br = Rect::from_min_size(pos2(x0 + g.size().x + 8.0, bar.center().y - 10.0), vec2(bw, 20.0));
            let resp = ui.interact(br, ui.scope_id().with("view_changes"), Sense::click()).tip(&text);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("panels-view-changes")));
            ui.painter().rect(br, CornerRadius::same(crate::app::theme::radius::MD), if resp.hovered() { c.white(0.15) } else { egui::Color32::TRANSPARENT }, Stroke::new(1.0, c.white(0.4)), StrokeKind::Inside);
            ui.painter().text(br.center(), Align2::CENTER_CENTER, tr!("panels-view-changes"), FontId::proportional(text::SMALL), c.white(1.0));
            if resp.clicked() {
                r.ui.show_working_changes();
            }
        } else if r.ui.can_return_from_working_changes() {
            ui.horizontal(|ui| {
                ui.add_space(crate::app::theme::space::SM);
                if widgets::button(ui, Kind::Default, Some(Icon::ArrowLeft), tr!("panels-back-to-history"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                    r.ui.return_from_working_changes();
                }
            });
        }
        let bottom = self.settings.flag("rightPanelBottom", false);
        let tip = if bottom { tr!("panels-move-to-right") } else { tr!("panels-move-to-bottom") };
        let button = Rect::from_min_size(pos2(rect.right() - 30.0, ui.cursor().top() + 3.0), Vec2::splat(crate::app::theme::size::CONTROL_SM));
        let response = widgets::put(ui, button, "move_right_panel", |ui| widgets::icon_button(ui, if bottom { Icon::ArrowBigRight } else { Icon::ArrowBigDown }, crate::app::theme::size::ICON, tip));
        if response.clicked() {
            later.push(Box::new(move |app| app.settings.set("rightPanelBottom", !bottom)));
        }
        if let Some(from) = r.ui.compare_workdir.clone() {
            return self.compare_panel(ui, tab, r, &from, WORKDIR, later);
        }
        if let Some(comparison) = r.ui.upstream_comparison.clone() {
            let (from, to) = r.ui.comparison_order.clone().map_or((comparison.upstream.1, comparison.local.1), |[from, to]| (from, to));
            return self.compare_panel(ui, tab, r, &from, &to, later);
        }
        if r.ui.multi.len() == 2 {
            let pos = |x: &str| r.index.get(x).copied().unwrap_or(0);
            let mut pair = r.ui.multi.clone();
            pair.sort_by_key(|x| std::cmp::Reverse(pos(x)));
            if r.ui.comparison_order.as_ref().is_some_and(|order| order[0] == pair[1] && order[1] == pair[0]) {
                pair.swap(0, 1);
            }
            return self.compare_panel(ui, tab, r, &pair[0], &pair[1], later);
        }
        if r.ui.multi.len() > 2 {
            // A run of consecutive commits: their combined changes below the actions for the selection.
            if let Some((from, to)) = consecutive_range(r) {
                let full = ui.available_rect_before_wrap();
                let selection_height = 48.0 + 30.0 * r.ui.multi.len() as f32;
                let top_h = selection_height.min((full.height() * 0.4).clamp(150.0, 320.0)).min(full.height());
                let mut top = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(full.min, vec2(full.width(), top_h))).layout(egui::Layout::top_down(egui::Align::Min)));
                top.set_clip_rect(Rect::from_min_size(full.min, vec2(full.width(), top_h)));
                self.multi_panel(&mut top, tab, r, true, later);
                let mut bottom = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(full.left(), full.top() + top_h), full.max)).layout(egui::Layout::top_down(egui::Align::Min)));
                return self.compare_panel(&mut bottom, tab, r, &from, &to, later);
            }
            return self.multi_panel(ui, tab, r, false, later);
        }
        match r.ui.selection() {
            Selection::Commit(sha) => self.commit_details(ui, tab, r, &sha, later),
            Selection::Wip => self.work_panel(ui, tab, r, later),
        }
    }

    fn panel_header(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
        let c = p();
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::BAR), Sense::hover());
        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, c.black(0.2)));
        let content = Rect::from_min_max(pos2(rect.left() + 8.0, rect.top()), pos2((rect.right() - 38.0).max(rect.left() + 8.0), rect.bottom()));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(content).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.spacing_mut().item_spacing.x = crate::app::theme::space::SM;
        add(&mut child);
    }

    fn ai_button(ui: &mut Ui, tip: &str) -> egui::Response {
        widgets::button_labeled(ui, widgets::Kind::Ai, Some(Icon::Sparkles), "", tip, crate::app::theme::size::CONTROL_SM, true).tip(tip)
    }

    fn recompose_button(ui: &mut Ui, tab: u64, base: String, count: usize, later: &mut Vec<Later>) {
        let button = Self::ai_button(ui, tr!("panels-recompose-with-ai"));
        if button.clicked() {
            later.push(Box::new(move |app| app.recompose_commits(tab, base, count)));
        }
    }

    /// Path / Tree switch and the sort button.
    fn view_switch(&self, ui: &mut Ui, later: &mut Vec<Later>) {
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 38.0), Sense::hover());
        let by_status = self.settings.string("fileSort", "path") == "status";
        let sort = Rect::from_min_size(pos2(rect.left() + crate::app::theme::space::XS, rect.center().y - crate::app::theme::size::CONTROL_SM / 2.0), Vec2::splat(crate::app::theme::size::CONTROL_SM));
        let sort_tip = if by_status { tr!("panels-sorted-by-status-click-to-sort") } else { tr!("panels-sorted-by-path-click-to-sort") };
        if widgets::put(ui, sort, "sort", |ui| widgets::icon_button(ui, Icon::ArrowDownAZ, crate::app::theme::size::ICON, sort_tip)).clicked() {
            later.push(Box::new(move |app| app.settings.set("fileSort", if by_status { "path" } else { "status" })));
        }
        let tree = self.settings.string("fileView", "tree") == "tree";
        // The switch sits centred in the row, as wide as its labels need and never under the sort button.
        let items = [(Some(Icon::List), tr!("panels-path")), (Some(Icon::FolderTree), tr!("panels-tree"))];
        let natural = items.iter().map(|(_, label)| widgets::button_width(ui, Some(Icon::List), label, super::theme::size::CONTROL_SM) + 4.0).fold(0.0_f32, f32::max) * 2.0;
        let sw_w = natural.max(150.0).min(rect.width() - 2.0 * 36.0);
        let sw = Rect::from_center_size(rect.center(), vec2(sw_w, super::theme::size::CONTROL_SM));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(sw));
        if let Some(i) = widgets::segmented(&mut child, ui.scope_id().with("fileview"), Some(sw.width()), sw.height(), &items, usize::from(tree)) {
            // The `fileView` setting's values, in the order of the segments.
            const VIEWS: [&str; 2] = ["path", "tree"];
            let id = VIEWS[i];
            later.push(Box::new(move |app| app.settings.set("fileView", id)));
        }
    }

    pub(super) fn confirm_discard_all(&mut self, tab: u64) {
        let Some(view) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let status = &view.data.status;
        if status.conflicted {
            self.toast(false, tr!("panels-resolve-the-conflicts-or-abort-the"));
        } else if !status.staged.is_empty() || !status.unstaged.is_empty() {
            let head = if matches!(view.data.head_sha.len(), 40 | 64) { view.data.head_sha.clone() } else { String::new() };
            let branch = view.data.head_branch.as_ref().map_or_else(String::new, |name| format!("refs/heads/{name}"));
            let summary = discard_summary(status);
            let status = status.clone();
            self.review_discard(tab, None, move |app, snapshot, _| {
                let action = Action::DiscardReviewed { head, branch, status, snapshot };
                app.confirm_act(tab, tr!("panels-discard-all-changes"), &summary, tr!("panels-discard-all"), action);
            });
        }
    }

    fn work_panel(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, later: &mut Vec<Later>) {
        let c = p();
        let v = r.view.as_ref().expect("view");
        let path = v.path.clone();
        let mut draft = self.draft(&path);
        let mut draft_changed = false;
        let status = &v.data.status;
        let conflicted: Vec<&FileChange> = status.unstaged.iter().filter(|f| f.status == 'U').collect();
        let mut unstaged: Vec<FileChange> = status.unstaged.iter().filter(|f| f.status != 'U').cloned().collect();
        let mut staged = status.staged.clone();
        let (unstaged_count, staged_count) = (unstaged.len(), staged.len());
        let staged_paths: BTreeSet<_> = status.staged.iter().map(|file| file.path.as_str()).collect();
        let partially_staged: BTreeSet<_> = status.unstaged.iter().filter(|file| file.status != 'U')
            .map(|file| file.path.as_str()).filter(|path| staged_paths.contains(path)).collect();
        let (total, ..) = working_changes(status);
        let merging = v.data.state_note.as_deref() == Some("merging");
        let recovery = r.stash_recovery.as_ref().filter(|recovery| recovery.head == v.data.head_sha && v.data.state_note.is_none());
        let (cur, inc) = match recovery.map(|recovery| recovery.kind) {
            Some(StashRecoveryKind::Pull) => (tr!("panels-pulled-branch").into(), tr!("panels-stashed-local-changes").into()),
            Some(_) => (tr!("panels-current-changes").into(), tr!("panels-stashed-changes").into()),
            None => v.data.conflict_labels.clone().unwrap_or_else(|| (v.data.head_branch.clone().unwrap_or_else(|| "HEAD".into()), "incoming".into())),
        };
        let branch = v.data.head_branch.clone().unwrap_or_else(|| v.data.head_sha.chars().take(6).collect());
        let wu = &mut r.work;
        // Prefill: the merge message, or the commit template.
        if merging {
            // Git owns the generated message. Only user edits become a stored draft.
            draft.prefill_merge(v.data.merge_msg.as_deref());
        }
        if !wu.template_applied && self.settings.flag("useCommitTemplate", true) && !merging && !draft.amend && draft.summary.is_empty() && draft.description.is_empty() {
            wu.template_applied = true;
            let (ts, td) = (self.settings.string("templateSummary", ""), self.settings.string("templateDescription", ""));
            if !ts.is_empty() || !td.is_empty() {
                draft.summary = ts;
                draft.description = td;
                draft_changed = true;
            } else if let Ok(Some((s, d))) = gitcraft_core::extras::commit_template(std::path::Path::new(&path)) {
                draft.summary = s;
                draft.description = d;
                draft_changed = true;
            }
        }
        Self::panel_header(ui, |ui| {
            let tip = tr!("panels-discard-all-changes-2");
            let resp = widgets::button_labeled(ui, Kind::Danger, Some(Icon::Trash2), "", tip, crate::app::theme::size::CONTROL_XS, total > 0).tip(tip);
            if resp.clicked() {
                later.push(Box::new(move |app| app.confirm_discard_all(tab)));
            }
            let right_w = 26.0;
            let mid = ui.available_width() - right_w - 8.0;
            let text = tr!("panels-file-changes-on-branch", count = total);
            let g = ui.painter().layout_no_wrap(text, FontId::proportional(text::BODY), c.white(0.9));
            let bg = widgets::fit(ui, &branch, FontId::proportional(text::BODY), c.white(1.0), (mid - g.size().x - 30.0).max(30.0));
            let (area, _) = ui.allocate_exact_size(vec2(mid, 24.0), Sense::hover());
            let all = g.size().x + 6.0 + bg.size().x + 12.0;
            let x0 = area.center().x - all / 2.0;
            ui.painter().galley(pos2(x0, area.center().y - g.size().y / 2.0), g.clone(), c.white(0.9));
            let pill = Rect::from_min_size(pos2(x0 + g.size().x + 6.0, area.center().y - 10.0), vec2(bg.size().x + 12.0, 20.0));
            ui.painter().rect_filled(pill, CornerRadius::same(crate::app::theme::radius::SM), widgets::mix(SELECTED_BRANCH, 0.45));
            ui.painter().galley(pos2(pill.left() + 6.0, pill.center().y - bg.size().y / 2.0), bg, c.white(1.0));
            if self.ai_on() && Self::ai_button(ui, tr!("panels-compose-commits-with-ai")).clicked() {
                later.push(Box::new(move |app| app.compose_commits(tab)));
            }
        });
        self.view_switch(ui, later);
        // The lists, above the commit box.
        let options_extra = if wu.tab == WorkTab::Commit && wu.options_open { 110.0 } else { 0.0 };
        let line_h = ui.fonts_mut(|f| f.row_height(&FontId::proportional(spelling::DESCRIPTION_SIZE))) + ui.spacing().extra_text_line_spacing;
        let min_h = min_form_height(wu.tab, wu.options_open, line_h);
        let base_min = (min_h - options_extra).max(WORK_FORM_MIN);
        let base_h = (self.settings.num(WORK_FORM_HEIGHT, WORK_FORM_DEFAULT as f64) as f32).clamp(base_min, WORK_FORM_MAX);
        let box_h = base_h + options_extra;
        const FILE_SECTION_HEIGHT: f32 = crate::app::theme::size::BAR;
        let form_min = 50.0 + bottom_fixed_height(wu.tab, wu.options_open);
        let lists_h = work_list_height(ui.available_height(), box_h, form_min);
        let mut events: Vec<(bool, FileEvent)> = Vec::new();
        let active_unstaged = r.ui.diff.as_ref().filter(|d| d.source == DiffSource::Unstaged).map(|d| d.file.clone());
        let active_staged = r.ui.diff.as_ref().filter(|d| d.source == DiffSource::Staged).map(|d| d.file.clone());
        egui::ScrollArea::vertical().id_salt(("work_lists", tab)).max_height(lists_h).min_scrolled_height(lists_h).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let recovery = r.stash_recovery.as_ref().filter(|recovery| recovery.head == v.data.head_sha && v.data.state_note.is_none());
            let showing_recovery = recovery.is_some_and(|recovery| conflicted.iter().all(|file| recovery.paths.contains(&file.path)));
            if recovery.is_some_and(|recovery| stash_recovery_panel(ui, recovery, v, &mut r.ui)) {
                r.stash_recovery = None;
            }
            if !conflicted.is_empty() || v.data.state_note.is_some() {
                widgets::callout(Some(BAD)).inner_margin(0).outer_margin(egui::Margin { left: 8, right: 8, top: 4, bottom: 8 }).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    if !showing_recovery {
                        egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
                            let title = match v.data.state_note.as_deref() {
                                _ if v.data.interactive_pick => tr!("graph-operation-in-progress", state = "cherry-picking"),
                                _ if v.data.empty_pick => tr!("core-git-empty-pick").to_owned(),
                                Some("rebasing") => tr!("graph-rebasing-onto", incoming = inc, current = cur),
                                _ if merging => tr!("graph-merging-into", incoming = inc, current = cur),
                                Some(n) => tr!("graph-operation-in-progress", state = n),
                                None => tr!("panels-conflicts-in-progress").to_owned(),
                            };
                            ui.label(egui::RichText::new(title).size(text::SMALL).color(c.white(0.9)));
                            if !conflicted.is_empty() {
                                let t = tr!("panels-file-conflicts-were-found", count = conflicted.len());
                                ui.label(egui::RichText::new(t).size(text::CAPTION).color(REMOVED));
                            }
                        });
                    }
                    if !conflicted.is_empty() {
                        ui.horizontal(|ui| {
                            ui.add_space(crate::app::theme::space::SM);
                            ui.label(egui::RichText::new(tr!("panels-conflicted-files", count = conflicted.len())).size(text::ROW).color(c.white(0.9)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.add_space(crate::app::theme::space::SM);
                                if widgets::button(ui, Kind::Default, None, tr!("panels-mark-all-resolved"), crate::app::theme::size::CONTROL_XS, true).clicked() {
                                    let paths: Vec<String> = conflicted.iter().map(|f| f.path.clone()).collect();
                                    later.push(Box::new(move |app| app.act(tab, Action::MarkResolved { paths })));
                                }
                            });
                        });
                        ui.add_space(crate::app::theme::space::XS);
                        for f in &conflicted {
                            let w = ui.available_width();
                            let (rect, resp) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::ROW), Sense::click());
                            if r.ui.conflict.as_deref() == Some(f.path.as_str()) {
                                ui.painter().rect_filled(rect, CornerRadius::ZERO, c.selrow);
                            } else if resp.hovered() {
                                ui.painter().rect_filled(rect, CornerRadius::ZERO, c.hoverrow);
                            }
                            widgets::status_mark(ui, Rect::from_min_size(pos2(rect.left() + 8.0, rect.center().y - 7.0), Vec2::splat(14.0)), 'U');
                            let mut right = rect.right() - 8.0;
                            let mut hit = false;
                            if ui.rect_contains_pointer(rect) {
                                for (label, side) in [(tr!("panels-incoming"), "theirs"), (tr!("panels-current"), "ours")] {
                                    let bw = 62.0;
                                    let br = Rect::from_min_size(pos2(right - bw, rect.center().y - 10.0), vec2(bw, 20.0));
                                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(br));
                                    let tip = if side == "ours" { tr!("panels-take-current", branch = cur) } else { tr!("panels-take-incoming", branch = inc) };
                                    if widgets::button(&mut child, Kind::Default, None, label, crate::app::theme::size::CONTROL_XS, true).tip(tip).clicked() {
                                        hit = true;
                                        let path = f.path.clone();
                                        later.push(Box::new(move |app| app.act(tab, Action::TakeSide { paths: vec![path], side: side.into() })));
                                    }
                                    right -= bw + 4.0;
                                }
                            }
                            let g = widgets::fit(ui, &f.path, FontId::proportional(text::ROW), c.white(0.85), right - rect.left() - 34.0);
                            ui.painter().galley(pos2(rect.left() + 28.0, rect.center().y - g.size().y / 2.0), g, c.fg);
                            let resp = resp.tip(tr!("panels-open-in-the-merge-tool"));
                            if resp.clicked() && !hit {
                                r.ui.conflict = Some(f.path.clone());
                                r.ui.diff = None;
                            }
                            let (fp, cur2, inc2) = (f.path.clone(), cur.clone(), inc.clone());
                            ctxmenu::attach(&resp, later, || {
                                let (a, b, d, e) = (fp.clone(), fp.clone(), fp.clone(), fp.clone());
                                vec![
                                    ctxmenu::item(tr!("panels-open-in-the-merge-tool"), move |app| {
                                        if let Some(r) = app.repo_mut(tab) {
                                            r.ui.conflict = Some(a);
                                            r.ui.diff = None;
                                        }
                                    }),
                                    ctxmenu::item(tr!("panels-take-current", branch = cur2), ctxmenu::act(tab, Action::TakeSide { paths: vec![b], side: "ours".into() })),
                                    ctxmenu::item(tr!("panels-take-incoming", branch = inc2), ctxmenu::act(tab, Action::TakeSide { paths: vec![d], side: "theirs".into() })),
                                    ctxmenu::Entry::Separator,
                                    ctxmenu::item(tr!("panels-mark-resolved"), ctxmenu::act(tab, Action::MarkResolved { paths: vec![e] })),
                                ]
                            });
                        }
                        ui.add_space(crate::app::theme::space::XS);
                    }
                });
            }
            if total > 1 || !wu.file_filter.is_empty() {
                egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - crate::app::theme::size::CONTROL_SM - crate::app::theme::space::SM).max(30.0);
                        widgets::field(ui, &mut wu.file_filter, tr!("panels-filter-changed-files"), width, crate::app::theme::size::CONTROL_SM, text::SMALL);
                        if !wu.file_filter.is_empty() && widgets::icon_button(ui, Icon::X, crate::app::theme::size::ICON, tr!("panels-clear")).clicked() {
                            wu.file_filter.clear();
                        }
                    });
                });
            }
            let search = wu.file_filter.trim().to_lowercase();
            let filtered = !search.is_empty();
            if filtered {
                unstaged.retain(|f| file_matches(f, &search));
                staged.retain(|f| file_matches(f, &search));
            }
            // A refresh or the filter can take picked files off their list.
            if !wu.picked.paths.is_empty() {
                let list = if wu.picked.staged { &staged } else { &unstaged };
                let listed: std::collections::HashSet<&str> = list.iter().map(|f| f.path.as_str()).collect();
                wu.picked.paths.retain(|path| listed.contains(path.as_str()));
            }
            let nothing = BTreeSet::new();
            let unstaged_picked = if wu.picked.staged { nothing.clone() } else { wu.picked.paths.clone() };
            let staged_picked = if wu.picked.staged { wu.picked.paths.clone() } else { nothing };
            let title = |label: &str, shown: usize, count: usize| if filtered { tr!("panels-files-shown-of-total", label = label, shown = shown, total = count) } else { format!("{label} ({count})") };
            // The full label when it fits beside the heading, in any language; otherwise the short one.
            let unstaged_title = title(tr!("panels-unstaged-files"), unstaged.len(), unstaged_count);
            let stage_label = if widgets::section_head_fits(ui, &unstaged_title, tr!("panels-stage-all-changes")) { tr!("panels-stage-all-changes") } else { tr!("panels-stage-all") };
            let resp = widgets::section_head(ui, !wu.unstaged_closed, FILE_SECTION_HEIGHT, &unstaged_title, |ui| {
                let tip = if filtered { tr!("panels-stage-all-including-hidden").into() } else { format!("{}+Shift+S", super::menu::MOD) };
                if unstaged_count > 0 && widgets::small(ui, Kind::Success, stage_label).tip(tip).clicked() {
                    later.push(Box::new(move |app| app.act_quiet(tab, Action::StageAll, true)));
                }
            });
            if resp.clicked() {
                wu.unstaged_closed = !wu.unstaged_closed;
            }
            if !wu.unstaged_closed {
                if unstaged.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(crate::app::theme::space::MD);
                        ui.label(egui::RichText::new(if filtered && unstaged_count > 0 { tr!("panels-no-unstaged-files-match-the-filter") } else if total == 0 { tr!("panels-working-directory-clean") } else { tr!("panels-no-unstaged-changes") }).size(text::SMALL).color(c.fg3));
                    });
                    ui.add_space(crate::app::theme::space::SM);
                }
                let menu = |f: &FileChange| if unstaged_picked.len() > 1 && unstaged_picked.contains(&f.path) {
                    self.files_menu(tab, v, &unstaged_picked, false)
                } else {
                    self.file_menu(tab, v, &f.path, false, false, None, None)
                };
                let folder_menu = |dir: &str, key: egui::Id| self.folder_menu(tab, v, dir, key);
                if let Some(e) = self.file_list(ui, ui.scope_id().with("unstaged"), FileRows { files: &unstaged, active: active_unstaged.as_deref(), button: Some((tr!("panels-stage-file"), Kind::Success)), partially_staged: Some(&partially_staged), picked: Some(&unstaged_picked) }, &mut wu.closed, &menu, Some(&folder_menu), later) {
                    events.push((false, e));
                }
            }
            let staged_title = title(tr!("panels-staged-files"), staged.len(), staged_count);
            let unstage_label = if widgets::section_head_fits(ui, &staged_title, tr!("panels-unstage-all-changes")) { tr!("panels-unstage-all-changes") } else { tr!("panels-unstage-all") };
            let resp = widgets::section_head(ui, !wu.staged_closed, FILE_SECTION_HEIGHT, &staged_title, |ui| {
                let tip = if filtered { tr!("panels-unstage-all-including-hidden").into() } else { format!("{}+Shift+U", super::menu::MOD) };
                if staged_count > 0 && widgets::small(ui, Kind::Danger, unstage_label).tip(tip).clicked() {
                    later.push(Box::new(move |app| app.act_quiet(tab, Action::UnstageAll, true)));
                }
            });
            if resp.clicked() {
                wu.staged_closed = !wu.staged_closed;
            }
            if !wu.staged_closed && !staged.is_empty() {
                let menu = |f: &FileChange| if staged_picked.len() > 1 && staged_picked.contains(&f.path) {
                    self.files_menu(tab, v, &staged_picked, true)
                } else {
                    self.file_menu(tab, v, &f.path, true, false, None, None)
                };
                let folder_menu = |dir: &str, key: egui::Id| self.folder_menu(tab, v, dir, key);
                if let Some(e) = self.file_list(ui, ui.scope_id().with("staged"), FileRows { files: &staged, active: active_staged.as_deref(), button: Some((tr!("panels-unstage-file"), Kind::Danger)), partially_staged: Some(&partially_staged), picked: Some(&staged_picked) }, &mut wu.closed, &menu, Some(&folder_menu), later) {
                    events.push((true, e));
                }
            } else if !wu.staged_closed && filtered && staged_count > 0 {
                ui.horizontal(|ui| {
                    ui.add_space(crate::app::theme::space::MD);
                    ui.label(egui::RichText::new(tr!("panels-no-staged-files-match-the-filter")).size(text::SMALL).color(c.fg3));
                });
            }
        });
        for (is_staged, e) in events {
            match e {
                FileEvent::Open(f) => {
                    wu.picked = Picked::default();
                    show_working_file(&mut r.ui, f, is_staged);
                }
                // With files picked in the other list, a plain click goes back to the one file instead.
                FileEvent::Close if !wu.picked.paths.is_empty() => wu.picked = Picked::default(),
                // Unsaved edits keep their file on screen, so a double-click still stages it.
                FileEvent::Close if super::guard::file_dirty(&r.diff_ui) => {}
                FileEvent::Close => r.ui.diff = None,
                FileEvent::Pick(paths) => wu.picked = Picked { staged: is_staged, paths },
                FileEvent::MoveAll(paths) => {
                    wu.picked = Picked::default();
                    let action = if is_staged { Action::Unstage { paths } } else { Action::Stage { paths } };
                    later.push(Box::new(move |app| app.act_quiet(tab, action, true)));
                }
                FileEvent::Move { file, next, .. } => {
                    let action = if is_staged { Action::Unstage { paths: vec![file.path] } } else { Action::Stage { paths: vec![file.path] } };
                    later.push(Box::new(move |app| app.act_quiet(tab, action, true)));
                    // Unsaved edits keep their file on screen.
                    if let Some(next) = next.filter(|_| !super::guard::file_dirty(&r.diff_ui)) {
                        show_working_file(&mut r.ui, next, is_staged);
                    }
                }
            }
        }
        // Grip, then the Commit / Stash / Patch tabs.
        let form_top = ui.cursor().top();
        let form_h = ui.available_height().min((ui.clip_rect().bottom() - form_top).max(0.0));
        let grip_w = ui.available_width();
        let (grip, _) = ui.allocate_exact_size(vec2(grip_w, 20.0), Sense::hover());
        let response = ui.interact(grip, egui::Id::NULL.with(("work_form_split", tab)), Sense::drag());
        let lit = response.hovered() || response.dragged();
        let bar = Rect::from_center_size(grip.center(), vec2(100.0, 4.0));
        ui.painter().rect_filled(bar, CornerRadius::same(crate::app::theme::radius::pill(bar.height().min(bar.width()))), if lit { ACCENT } else { c.white(0.1) });
        if lit {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        if let Some(height) = super::screen::dragged_details_size(&response, box_h, false) {
            let base = clamped_base_height(height, min_h, options_extra);
            later.push(Box::new(move |app| app.settings.set(WORK_FORM_HEIGHT, base.round())));
        }
        let push = self.settings.flag("pushAfterCommit", false);
        let mut commit_now: Option<bool> = None;
        // The tabs and the bottom controls stay visible; only the form between them scrolls.
        let w = ui.available_width();
        let (tabs, _) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::BAR), Sense::hover());
        ui.painter().line_segment([tabs.left_bottom(), tabs.right_bottom()], Stroke::new(1.0, c.white(0.1)));
        let mut tx = tabs.left() + crate::app::theme::space::SM;
        let (pad, icon_size, gap) = (crate::app::theme::space::MD, crate::app::theme::size::ICON, crate::app::theme::space::XS);
        for (t, icon, label) in [(WorkTab::Commit, Icon::GitCommitHorizontal, tr!("panels-commit")), (WorkTab::Stash, Icon::Download, tr!("panels-stash")), (WorkTab::Patch, Icon::FileDown, tr!("panels-patch"))] {
            let on = wu.tab == t;
            let show_label = on || t == WorkTab::Commit;
            let g = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(text::BODY), c.white(1.0));
            let tw = pad * 2.0 + icon_size + if show_label { gap + g.size().x } else { 0.0 };
            let tr = Rect::from_min_size(pos2(tx, tabs.top()), vec2(tw, tabs.height()));
            let resp = ui.interact(tr, ui.scope_id().with(("worktab", label)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, label));
            widgets::focus_ring(ui, &resp, tr.shrink(3.0), CornerRadius::same(crate::app::theme::radius::SM));
            if on {
                ui.painter().rect(tr, CornerRadius { nw: crate::app::theme::radius::SM, ne: crate::app::theme::radius::SM, sw: 0, se: 0 }, c.field, Stroke::new(1.0, c.white(0.1)), StrokeKind::Inside);
                ui.painter().line_segment([tr.left_bottom() + vec2(1.0, 0.0), tr.right_bottom() - vec2(1.0, 0.0)], Stroke::new(1.0, c.field));
            }
            let ink = if on || resp.hovered() { c.white(1.0) } else { c.white(0.7) };
            icons::paint(ui, Rect::from_min_size(pos2(tr.left() + pad, tr.center().y - icon_size / 2.0), Vec2::splat(icon_size)), icon, icon_size, ink);
            if show_label {
                ui.painter().galley(pos2(tr.left() + pad + icon_size + gap, tr.center().y - g.size().y / 2.0), g, ink);
            }
            if resp.tip(label).clicked() {
                wu.tab = t;
            }
            tx += tw + 2.0;
        }
        // The bottom controls keep their place; their height is known from the last frame.
        let bottom_id = egui::Id::NULL.with(("work_bottom_h", tab, work_tab_id(wu.tab), wu.tab == WorkTab::Commit && wu.options_open));
        let bottom_estimate = if wu.tab == WorkTab::Commit && wu.options_open {
            220.0
        } else {
            bottom_fixed_height(wu.tab, wu.options_open)
        };
        let bottom_h = ui.data(|d| d.get_temp::<f32>(bottom_id)).unwrap_or(bottom_estimate).min((form_h - 50.0).max(0.0));
        let middle_h = (form_h - 20.0 - 30.0 - bottom_h).max(0.0);
        work_form_scroll(tab, middle_h).show(ui, |ui| {
            let content_top = ui.cursor().top();
            egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 8, top: 10, bottom: 0 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                match wu.tab {
                    WorkTab::Commit => {
                        let mut amend = draft.amend;
                        if widgets::checkbox(ui, &mut amend, tr!("panels-amend-previous-commit-option"), crate::app::theme::text::BODY).clicked() {
                            if amend {
                                let (s, d) = gitcraft_core::git::last_commit_message(std::path::Path::new(&path));
                                draft = Draft { summary: s, description: d, amend: true };
                            } else {
                                draft = Draft::default();
                            }
                            draft_changed = true;
                        }
                        let left = m_counter() as i64 - draft.summary.chars().count() as i64;
                        // The box takes the accent colour while either field has the focus.
                        let (summary_id, description_id) = (egui::Id::NULL.with(("summary", tab)), egui::Id::NULL.with(("description", tab)));
                        let focused = ui.memory(|m| m.has_focus(summary_id) || m.has_focus(description_id));
                        // Spelling follows the interface language. Chinese has no dictionary, so it
                        // checks the English words in a message; Han text is never marked.
                        let language = self.settings.flag("spellcheck", true).then(|| match gitcraft_l10n::language() {
                            gitcraft_l10n::Language::Spanish => spelling::Language::Spanish,
                            gitcraft_l10n::Language::French => spelling::Language::French,
                            _ => spelling::Language::English,
                        });
                        widgets::field_box(ui, focused, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            ui.horizontal(|ui| {
                                ui.add_space(crate::app::theme::space::SM);
                                let ai_on = self.ai_on();
                                let w = ui.available_width() - if ai_on { 26.0 } else { 0.0 } - 6.0 - 40.0;
                                let sresp = spelling::edit(ui, &mut draft.summary, summary_id, spelling::Field::Summary(w), language, &mut wu.summary_spelling);
                                if sresp.changed() {
                                    draft_changed = true;
                                }
                                if sresp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command) {
                                    commit_now = Some(ui.input(|i| i.modifiers.shift));
                                }
                                ui.add_sized([40.0, 30.0], egui::Label::new(egui::RichText::new(left.to_string()).size(text::TITLE).color(if left < 0 { REMOVED } else { c.white(0.6) })));
                                if ai_on {
                                    let ai = Self::ai_button(ui, tr!("panels-generate-a-commit-message-with-ai"));
                                    if ai.clicked() {
                                        later.push(Box::new(move |app| app.ai_commit_message(tab)));
                                    }
                                    ai.context_menu(|ui| {
                                        if ui.button(tr!("panels-review-ai-context")).clicked() {
                                            later.push(Box::new(move |app| app.preview_commit_ai_context(tab)));
                                            ui.close();
                                        }
                                    });
                                }
                            });
                            // The description takes the room left under the summary, so the form only
                            // scrolls when even its two shortest rows don't fit.
                            let room = middle_h - (ui.cursor().top() - content_top) - DESCRIPTION_CHROME;
                            let rows = description_rows(room, line_h);
                            let dresp = spelling::edit(ui, &mut draft.description, description_id, spelling::Field::Description(rows), language, &mut wu.description_spelling);
                            if dresp.changed() {
                                draft_changed = true;
                            }
                            if dresp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command) {
                                commit_now = Some(ui.input(|i| i.modifiers.shift));
                            }
                        });
                        if let Some(error) = wu.commit_ai_error.as_ref() {
                            ui.add(egui::Label::new(egui::RichText::new(tr!("panels-could-not-generate-a-commit-message", error = error)).size(text::ROW).color(REMOVED)).wrap());
                            let mut dismiss = false;
                            ui.horizontal_wrapped(|ui| {
                                if widgets::button(ui, Kind::Default, Some(Icon::Copy), tr!("panels-copy-error"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                                    ui.ctx().copy_text(error.clone());
                                }
                                if gitcraft_core::ai::mentions_settings(error)
                                    && widgets::button(ui, Kind::Default, None, tr!("panels-ai-settings"), crate::app::theme::size::CONTROL_SM, true).clicked()
                                {
                                    later.push(Box::new(|app| app.open_prefs(Some("ai"))));
                                }
                                dismiss = widgets::button(ui, Kind::Default, None, tr!("panels-dismiss"), crate::app::theme::size::CONTROL_SM, true).clicked();
                            });
                            if dismiss {
                                wu.commit_ai_error = None;
                            }
                        }
                    }
                    WorkTab::Patch => {
                        widgets::callout(None).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_min_height(ui.available_height());
                            ui.add(egui::Label::new(egui::RichText::new(tr!("panels-share-your-uncommitted-changes-as-a")).size(text::ROW).color(c.fg2)).wrap());
                            ui.add_space(crate::app::theme::space::SM);
                            if widgets::button(ui, widgets::Kind::Default, None, tr!("panels-apply-a-patch-file"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                                later.push(Box::new(move |app| app.apply_patch(tab)));
                            }
                        });
                    }
                    WorkTab::Stash => {
                        let stash_id = ui.scope_id().with(("stash_message", tab));
                        let stash_focused = ui.memory(|m| m.has_focus(stash_id));
                        widgets::field_box(ui, stash_focused, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            ui.set_min_height(ui.available_height());
                            ui.horizontal(|ui| {
                                ui.add_space(crate::app::theme::space::SM);
                                let ai_on = self.ai_on();
                                let w = ui.available_width() - if ai_on { 26.0 } else { 0.0 } - 8.0;
                                ui.add_sized([w, 34.0], egui::TextEdit::singleline(&mut wu.stash_message).id(stash_id).frame(egui::Frame::NONE).font(FontId::proportional(text::TITLE)).hint_text(egui::RichText::new(tr!("panels-stash-title")).color(c.white(0.7))).align(Align2::LEFT_CENTER));
                                if ai_on && Self::ai_button(ui, tr!("panels-name-the-stash-with-ai")).clicked() {
                                    later.push(Box::new(move |app| app.ai_stash_title(tab)));
                                }
                            });
                            ui.add_space(crate::app::theme::space::SM);
                        });
                    }
                }
            });
        });
        // The options and the big green button keep their place at the bottom of the form.
        let bottom = egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 8, top: 8, bottom: 8 }).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            if wu.tab == WorkTab::Commit {
                ui.horizontal(|ui| {
                    let (cr, cresp) = ui.allocate_exact_size(vec2(14.0, 20.0), Sense::click());
                    widgets::chevron(ui, cr, wu.options_open, 14.0, c.white(0.7));
                    let resp = ui.add(egui::Label::new(egui::RichText::new(tr!("panels-commit-options")).size(text::BODY).color(c.white(0.7))).sense(Sense::click()));
                    if resp.clicked() || cresp.clicked() {
                        wu.options_open = !wu.options_open;
                        wu.commit_identity = None;
                    }
                    if !self.ai_on() {
                        return;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Only the icon when the words would run over the heading, as longer languages can.
                        let compose = tr!("panels-compose-with-ai");
                        let wide = ui.available_width() >= widgets::button_width(ui, Some(Icon::Sparkles), compose, 24.0) + ui.spacing().item_spacing.x + 26.0;
                        let tip = if wide { tr!("panels-split-your-changes-into-focused-commits").to_owned() } else { format!("{compose}\n{}", tr!("panels-split-your-changes-into-focused-commits")) };
                        if widgets::button_labeled(ui, Kind::Ai, Some(Icon::Sparkles), if wide { compose } else { "" }, compose, crate::app::theme::size::CONTROL_SM, true).tip(tip).clicked() {
                            later.push(Box::new(move |app| app.compose_commits(tab)));
                        }
                        if Self::ai_button(ui, tr!("panels-explain-the-working-changes-with-ai")).clicked() {
                            later.push(Box::new(move |app| app.explain_working(tab)));
                        }
                    });
                });
                if wu.options_open {
                    if wu.commit_identity.is_none() && self.prefs.is_none() {
                        later.push(Box::new(move |app| app.want_commit_identity(tab)));
                    }
                    // The options scroll on their own rather than push the message out of view: the amend
                    // line, the summary and two lines of description keep their room.
                    let message_min = crate::app::theme::size::CONTROL_SM + 8.0 + 30.0 + 2.0 * line_h + DESCRIPTION_CHROME + 10.0;
                    let options_h = (form_h - 50.0 - bottom_fixed_height(WorkTab::Commit, true) - message_min).max(0.0);
                    let mut rows = |ui: &mut Ui| {
                        if let Some((_, Loaded::Ready(identity))) = &wu.commit_identity {
                            let author = if draft.amend { &identity.previous_author } else { &identity.author };
                            let author = author.as_deref().unwrap_or(tr!("panels-unavailable"));
                            let signing = if identity.sign_commits {
                                let key = if identity.signing_key.is_empty() { tr!("panels-git-default-key") } else { &identity.signing_key };
                                format!("{} · {key}", identity.signing_format.to_ascii_uppercase())
                            } else {
                                tr!("panels-off").into()
                            };
                            ui.horizontal(|ui| {
                                ui.add_space(20.0);
                                ui.add(egui::Label::new(egui::RichText::new(tr!("panels-author", author = author)).size(text::SMALL).color(c.fg2)).truncate())
                                    .tip(if draft.amend { tr!("panels-this-amend-keeps-as-the-author", author = author) } else { author.to_owned() });
                            });
                            ui.horizontal(|ui| {
                                ui.add_space(20.0);
                                ui.add(egui::Label::new(egui::RichText::new(tr!("panels-signing", signing = signing)).size(text::SMALL).color(c.fg2)).truncate())
                                    .tip(tr!("panels-effective-git-signing-configuration-for-this", signing = signing));
                            });
                        } else {
                            ui.horizontal(|ui| {
                                ui.add_space(20.0);
                                ui.label(egui::RichText::new(tr!("panels-reading-git-identity")).size(text::SMALL).color(c.fg3));
                            });
                        }
                        ui.horizontal(|ui| {
                            ui.add_space(20.0);
                            let mut push = push;
                            if widgets::checkbox(ui, &mut push, tr!("panels-push-after-committing"), crate::app::theme::text::SMALL).clicked() {
                                later.push(Box::new(move |app| app.settings.set("pushAfterCommit", push)));
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(20.0);
                            ui.label(egui::RichText::new(tr!("panels-co-authors")).size(text::ROW).color(c.white(0.8)));
                            let w = ui.available_width();
                            widgets::field(ui, &mut wu.coauthors, tr!("panels-name-email"), w, crate::app::theme::size::CONTROL_SM, crate::app::theme::text::SMALL).tip(tr!("panels-adds-a-co-authored-by-line"));
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(20.0);
                            let mut skip = wu.skip_hooks.unwrap_or_else(|| self.settings.flag("skipHooks", false));
                            if widgets::checkbox(ui, &mut skip, tr!("panels-skip-git-hooks"), crate::app::theme::text::SMALL).clicked() {
                                wu.skip_hooks = Some(skip);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(20.0);
                            widgets::checkbox(ui, &mut wu.sign_off, tr!("panels-sign-off-dco"), crate::app::theme::text::SMALL).tip(tr!("panels-add-a-signed-off-by-trailer"));
                        });
                    };
                    if options_h > 0.0 {
                        egui::ScrollArea::vertical().id_salt(("work_options", tab)).max_height(options_h).auto_shrink([false, true]).show(ui, |ui| rows(ui));
                    }
                }
                let caption = if draft.amend && staged_count == 0 {
                    tr!("panels-amend-message-only").to_owned()
                } else {
                    tr!("panels-staged-unstaged-stay", staged = staged_count, unstaged = unstaged_count)
                };
                ui.add(egui::Label::new(egui::RichText::new(caption).size(text::CAPTION).color(c.fg3)).truncate())
                    .tip(tr!("panels-commit-includes-the-staged-changes-unstaged"));
            }
            if wu.tab == WorkTab::Stash {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(tr!("panels-scope")).size(text::CAPTION).color(c.fg3));
                    let current = wu.stash_scope;
                    crate::app::widgets::combo(("stash_scope", tab)).selected_text(current.label()).width(164.0)
                        .show_ui(ui, |ui| {
                            for scope in StashScope::CHOICES {
                                ui.selectable_value(&mut wu.stash_scope, scope, scope.label()).tip(scope.hint());
                            }
                        }).response.tip(current.hint());
                });
            }
            let tracked_count = || status.staged.iter().chain(status.unstaged.iter().filter(|file| file.status != '?'))
                .map(|file| &file.path).collect::<BTreeSet<_>>().len();
            let (label, enabled) = match wu.tab {
                _ if r.running.is_some() => (tr!("panels-waiting-for-git").to_owned(), false),
                WorkTab::Patch if tracked_count() == 0 => (tr!("panels-no-tracked-changes-for-a-patch").to_owned(), false),
                WorkTab::Patch => (tr!("panels-save-patch").to_owned(), true),
                WorkTab::Stash => {
                    let count = match wu.stash_scope {
                        StashScope::All | StashScope::KeepStaged => total,
                        StashScope::Tracked => tracked_count(),
                        StashScope::Untracked => status.unstaged.iter().filter(|file| file.status == '?').count(),
                    };
                    if count == 0 {
                        (tr!("panels-no-changes-in-this-scope").to_owned(), false)
                    } else {
                        (tr!("panels-stash-changes-to-files", count = count), true)
                    }
                }
                _ if !conflicted.is_empty() => (tr!("panels-resolve-conflicts-to-commit", count = conflicted.len()), false),
                _ if merging && !draft.summary.trim().is_empty() => (tr!("panels-commit-and-merge").to_owned(), true),
                _ if total == 0 && !draft.amend => (tr!("panels-no-changes-to-commit").to_owned(), false),
                _ if staged_count == 0 && !draft.amend => (tr!("panels-stage-files-to-commit").to_owned(), false),
                _ if draft.summary.trim().is_empty() => (tr!("panels-type-a-message-to-commit").to_owned(), false),
                _ if draft.amend => (if push { tr!("panels-amend-previous-commit-and-push") } else { tr!("panels-amend-previous-commit") }.to_owned(), true),
                _ if push => (tr!("panels-commit-changes-to-files-and-push", count = staged_count), true),
                _ => (tr!("panels-commit-changes-to-files", count = staged_count), true),
            };
            // The panel's main action; while it can't run, its label says why.
            let w = ui.available_width();
            let resp = widgets::button_wide(ui, Kind::Success, Some(Icon::GitCommitHorizontal), &label, crate::app::theme::size::CONTROL_LG, w, enabled).tip(&label);
            if resp.clicked() {
                match wu.tab {
                    WorkTab::Patch => {
                        let name = super::patches::patch_name(if draft.summary.is_empty() { &branch } else { &draft.summary });
                        later.push(Box::new(move |app| app.save_patch(tab, Vec::new(), &name)));
                    }
                    WorkTab::Stash => {
                        // The title stays while Git runs and if it fails; it is cleared once the stash is made.
                        let action = wu.stash_scope.action(wu.stash_message.clone());
                        later.push(Box::new(move |app| app.act(tab, action)));
                    }
                    WorkTab::Commit => commit_now = Some(false),
                }
            }
            if let Some(all) = commit_now
                && wu.tab == WorkTab::Commit
                && (all || enabled)
            {
                // The summary typed this frame is stored first, so the commit uses what was submitted rather than the
                // draft as it was before the last key press.
                let (stored_path, typed) = (path.clone(), draft_changed.then(|| draft.clone()));
                later.push(Box::new(move |app| {
                    if let Some(typed) = typed {
                        app.set_draft(&stored_path, typed);
                    }
                    app.commit_from_wip(tab, all);
                }));
            }
        });
        ui.data_mut(|d| d.insert_temp(bottom_id, bottom.response.rect.height()));
        if draft_changed {
            later.push(Box::new(move |app| app.set_draft(&path, draft)));
        }
    }

    /// Commit the draft (with `all`, staging everything first), with the panel's options.
    pub(crate) fn commit_from_wip(&mut self, tab: u64, all: bool) {
        self.commit_checked(tab, all, None);
    }

    fn commit_checked(&mut self, tab: u64, all: bool, confirmed: Option<[u8; 32]>) {
        if self.update.installing() {
            return self.toast(false, tr!("app-wait-for-the-update-to-finish"));
        }
        let Some(r) = self.repo(tab) else { return };
        let Some(v) = r.view.as_ref() else { return };
        let path = v.path.clone();
        // One commit at a time: what a commit was made from is cleared only when it succeeds.
        if r.work.submitted.is_some() {
            return self.toast(false, tr!("panels-wait-for-the-running-commit-to"));
        }
        if v.data.status.conflicted || v.data.status.unstaged.iter().any(|f| f.status == 'U') {
            return self.toast(false, tr!("panels-resolve-and-stage-every-conflicted-file"));
        }
        let stored = self.draft(&path);
        let mut draft = stored.clone();
        // With nothing staged there is nothing to commit, except during a merge: the merge
        // commit itself records the merge.
        let merging = v.data.state_note.as_deref() == Some("merging");
        if merging {
            draft.prefill_merge(v.data.merge_msg.as_deref());
        }
        if !all && v.data.status.staged.is_empty() && !draft.amend && !merging {
            return;
        }
        if draft.summary.trim().is_empty() {
            return;
        }
        if draft.amend && confirmed.is_none() && gitcraft_core::session::head_is_upstream(&path, &v.data.head_sha) {
            self.review_work(tab, None, false, move |app, snapshot, _| {
                app.dialog = Some(super::dialogs::Dialog::confirm_with(
                    tr!("panels-amend-a-published-commit"),
                    tr!("panels-this-commit-is-already-on-its"),
                    tr!("panels-amend-commit"),
                    true,
                    move |app, _| app.commit_checked(tab, all, Some(snapshot)),
                ));
            });
            return;
        }
        if confirmed.is_some() && !draft.amend {
            return self.toast(false, tr!("core-git-review-changed"));
        }
        let wu = &r.work;
        let Some(description) = with_coauthors(&draft.description, &wu.coauthors) else {
            return self.toast(false, tr!("panels-invalid-coauthors"));
        };
        let skip = wu.skip_hooks.unwrap_or_else(|| self.settings.flag("skipHooks", false));
        let sign_off = wu.sign_off;
        // The draft and co-authors stay until the commit succeeds; a push after the commit
        // runs only then.
        let submitted = Submitted { draft: stored, coauthors: wu.coauthors.clone(), push: self.settings.flag("pushAfterCommit", false) };
        let action = Action::Commit { summary: draft.summary.clone(), description, amend: draft.amend, stage_all: all, skip_hooks: skip, strip_comments: self.settings.flag("stripComments", false), sign_off };
        self.act(tab, match confirmed {
            Some(snapshot) => Action::Reviewed { snapshot, action: Box::new(action) },
            None => action,
        });
        if let Some(r) = self.repo_mut(tab) {
            r.work.submitted = Some(submitted);
        }
    }

    fn want_commit_directory(&mut self, tab: u64, sha: String, folder: String) {
        let Some(repo) = self.repo_mut(tab).filter(|r| r.commit_tree.sha == sha) else { return };
        if repo.commit_tree.directories.contains_key(&folder) {
            return;
        }
        repo.commit_tree.directories.insert(folder.clone(), Loaded::Loading);
        let path = repo.path.clone();
        self.spawn(move || {
            let result = gitcraft_core::session::commit_directory(&path, &sha, &folder);
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if let Some(repo) = app.repo_mut(tab).filter(|r| r.path == path && r.commit_tree.sha == sha) {
                    repo.commit_tree.directories.insert(folder, match result {
                        Ok(entries) => Loaded::Ready(entries),
                        Err(error) => Loaded::Failed(error),
                    });
                }
            }))
        });
    }

    fn commit_tree_panel(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, commit: &gitcraft_core::git::Commit, parent: Option<&str>, later: &mut Vec<Later>) {
        let tree = &mut r.commit_tree;
        let c = p();
        egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 4)).show(ui, |ui| {
            let width = ui.available_width();
            widgets::field(ui, &mut tree.search, tr!("panels-filter-visible-files"), width, crate::app::theme::size::CONTROL_SM, text::SMALL);
        });

        let mut rows = Vec::new();
        let mut missing = Vec::new();
        tree.visible_rows("", 0, &tree.search.trim().to_lowercase(), &mut rows, &mut missing);
        for folder in missing {
            let sha = tree.sha.clone();
            later.push(Box::new(move |app| app.want_commit_directory(tab, sha, folder)));
        }

        let mut selected = None;
        let mut retry = None;
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().id_salt(("commit_tree", tab, &tree.sha)).auto_shrink([false, false]).show_rows(ui, 24.0, rows.len(), |ui, visible| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (depth, row) in &rows[visible] {
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), crate::app::theme::size::ROW), Sense::hover());
                let x = rect.left() + 12.0 + (*depth as f32 * 14.0).min(rect.width() / 2.0);
                let (entry, path) = match row {
                    CommitTreeRow::Entry(entry, path) => (entry, path),
                    CommitTreeRow::Failed { folder, error } => {
                        let button = Rect::from_min_max(pos2(x, rect.top()), rect.right_bottom());
                        // A detached child, so the button doesn't move the list's cursor past this row.
                        let mut button_ui = ui.new_child(egui::UiBuilder::new().max_rect(button).layout(egui::Layout::left_to_right(egui::Align::Center)));
                        let retry_button = widgets::small(&mut button_ui, widgets::Kind::Default, tr!("panels-retry-folder-load"));
                        if retry_button.tip(*error).clicked() {
                            retry = Some(folder.clone());
                        }
                        continue;
                    }
                    CommitTreeRow::Note(message) => {
                        let text = widgets::fit(ui, message, FontId::proportional(text::SMALL), c.fg3, (rect.right() - x - 8.0).max(0.0));
                        ui.painter().galley(pos2(x, rect.center().y - text.size().y / 2.0), text, c.fg3);
                        continue;
                    }
                };
                let folder = entry.kind == TreeKind::Directory;
                let active = r.ui.diff.as_ref().is_some_and(|target| {
                    matches!(&target.source, DiffSource::Commit(sha) if sha == &tree.sha) && target.file == *path
                }) || r.ui.history.as_ref().is_some_and(|history| {
                    history.start.as_deref() == Some(&tree.sha) && history.file == *path
                });
                let open = tree.expanded.contains(path);
                let enabled = matches!(entry.kind, TreeKind::Directory | TreeKind::File);
                let resp = ui.interact(rect, ui.scope_id().with((path, &entry.kind)), if enabled { Sense::click() } else { Sense::hover() });
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, if folder { open } else { active }, &entry.name));
                if active || resp.hovered() {
                    ui.painter().rect_filled(rect.shrink2(vec2(4.0, 0.0)), CornerRadius::same(crate::app::theme::radius::SM), if active { ACCENT.gamma_multiply(0.30) } else { c.white(0.07) });
                }
                let icon = |x| Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(16.0));
                if folder {
                    widgets::chevron(ui, icon(x + 6.0), open, 10.0, c.fg2);
                }
                icons::paint(ui, icon(x + 23.0), match entry.kind {
                    TreeKind::Directory => Icon::Folder,
                    TreeKind::File | TreeKind::UnsupportedPath => Icon::FileText,
                    TreeKind::Submodule => Icon::Package,
                }, 14.0, c.fg2);
                let ink = if active { c.white(1.0) } else if enabled { c.fg } else { c.fg2 };
                let text = widgets::fit(ui, &entry.name, FontId::proportional(text::BODY), ink, (rect.right() - x - 44.0).max(0.0));
                ui.painter().galley(pos2(x + 36.0, rect.center().y - text.size().y / 2.0), text, ink);
                let tip = match entry.kind {
                    TreeKind::Submodule => tr!("panels-submodule-at", commit = entry.oid),
                    TreeKind::UnsupportedPath => tr!("panels-this-path-contains-bytes-outside-utf").into(),
                    _ => path.clone(),
                };
                if resp.tip(tip).clicked() {
                    selected = Some((folder, path.clone()));
                }
            }
        });
        if let Some(folder) = retry {
            tree.directories.remove(&folder);
            let sha = tree.sha.clone();
            later.push(Box::new(move |app| app.want_commit_directory(tab, sha, folder)));
        }
        match selected {
            Some((true, folder)) => {
                if !tree.expanded.remove(&folder) {
                    tree.expanded.insert(folder);
                }
            }
            Some((false, file)) => {
                let target = DiffTarget { source: DiffSource::Commit(commit.sha.clone()), file, untracked: false, parent: parent.map(str::to_owned) };
                r.ui.commit_tree_preview = Some(target.clone());
                r.ui.history = None;
                r.ui.diff = Some(target);
            }
            None => {}
        }
    }

    fn commit_details(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, sha: &str, later: &mut Vec<Later>) {
        let c = p();
        let v = r.view.as_ref().expect("view");
        let stash = v.data.stashes.iter().find(|stash| stash.sha == sha);
        let loaded = r.commit(sha).cloned();
        let commit = match loaded {
            Some(cm) => cm,
            None => match r.commit_details.get(sha) {
                Some(Loaded::Ready(cm)) => cm.clone(),
                Some(Loaded::Failed(e)) => {
                    ui.label(egui::RichText::new(e).size(text::SMALL).color(c.fg2));
                    return;
                }
                _ => {
                    let s = sha.to_owned();
                    later.push(Box::new(move |app| app.want_commit_details(tab, &s)));
                    ui.add_space(crate::app::theme::space::MD);
                    ui.horizontal(|ui| {
                        ui.add_space(crate::app::theme::space::MD);
                        ui.label(egui::RichText::new(tr!("panels-loading-commit")).size(text::SMALL).color(c.fg2));
                    });
                    return;
                }
            },
        };
        if !r.commit_files.contains_key(sha) {
            let s = sha.to_owned();
            later.push(Box::new(move |app| app.want_commit_files(tab, &s)));
        }
        let short: String = commit.sha.chars().take(6).collect();
        Self::panel_header(ui, |ui| {
            ui.label(egui::RichText::new(tr!("panels-commit-label")).size(text::ROW).color(c.fg2));
            let resp = ui.add(egui::Label::new(egui::RichText::new(&short).size(text::CODE).monospace().color(c.link)).sense(Sense::click())).tip(tr!("panels-copy-commit-sha"));
            let copy = widgets::icon_button(ui, Icon::Copy, 12.0, tr!("panels-copy-commit-sha"));
            if resp.clicked() || copy.clicked() {
                let s = commit.sha.clone();
                later.push(Box::new(move |app| app.copy(&s)));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, Icon::X, 15.0, tr!("panels-close-esc")).clicked() {
                    r.ui.select(Selection::Wip);
                }
                if self.ai_on() && Self::ai_button(ui, tr!("panels-explain-this-commit-with-ai")).clicked() {
                    let (s, summary) = (commit.sha.clone(), commit.summary.clone());
                    later.push(Box::new(move |app| app.explain_commit(tab, &s, &summary)));
                }
            });
        });
        egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 12, bottom: 8 }).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(crate::app::theme::space::XS, crate::app::theme::space::XS);
            let summary = stash.map_or(commit.summary.as_str(), |stash| stash.display_message());
            let job = super::fonts::emoji_job(ui.ctx(), summary, super::fonts::semibold(text::TITLE), c.white(1.0));
            ui.add(egui::Label::new(egui::WidgetText::LayoutJob(job.into())).wrap().selectable(true));
            // The pull request this commit was the head of, once merged.
            ui.horizontal(|ui| self.merged_pill(ui, tab, None, Some(&commit.sha), later));
            if let Some(Loaded::Ready(_)) = r.commit_files.get(sha) {
                let code = r.signatures.get(sha).map(String::as_str).unwrap_or("");
                let label = match code {
                    "G" => Some(tr!("panels-verified-signature")),
                    "B" => Some(tr!("panels-bad-signature")),
                    "U" => Some(tr!("panels-valid-signature-unknown-trust")),
                    "X" => Some(tr!("panels-expired-signature")),
                    "Y" => Some(tr!("panels-signature-key-expired")),
                    "R" => Some(tr!("panels-signature-key-revoked")),
                    "E" => Some(tr!("panels-signature-could-not-be-checked")),
                    _ => None,
                };
                if let Some(label) = label {
                    egui::Frame::new().fill(c.white(0.08)).corner_radius(CornerRadius::same(crate::app::theme::radius::SM)).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
                        ui.label(egui::RichText::new(label).size(text::CAPTION).color(if code == "G" { GOOD } else { super::theme::WARN }));
                    });
                }
            }
            if !commit.body.is_empty() {
                let max = description_max_height(ui.available_height());
                let height = (self.settings.num(COMMIT_BODY_HEIGHT, COMMIT_BODY_DEFAULT as f64) as f32).min(max);
                egui::ScrollArea::vertical().id_salt(("body", tab)).max_height(height).min_scrolled_height(COMMIT_BODY_MIN).auto_shrink([false, false]).show(ui, |ui| {
                    show_commit_body(ui, &commit.body, r.side.issue_base.as_deref(), later);
                });
                // Grip: drag it to give the description more or less height.
                let (grip, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
                let response = ui.interact(grip, ui.scope_id().with(("commit_body_split", tab)), Sense::drag());
                let lit = response.hovered() || response.dragged();
                let bar = Rect::from_center_size(grip.center(), vec2(100.0, 4.0));
                ui.painter().rect_filled(bar, CornerRadius::same(crate::app::theme::radius::pill(bar.height().min(bar.width()))), if lit { ACCENT } else { c.white(0.1) });
                if lit {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                }
                let start_id = ui.scope_id().with(("commit_body_start", tab));
                if response.drag_started() {
                    ui.data_mut(|data| data.insert_temp(start_id, height));
                }
                if let Some(delta) = response.total_drag_delta() {
                    // From where the drag started, so returning to it restores that height.
                    let start = ui.data(|data| data.get_temp::<f32>(start_id)).unwrap_or(height);
                    let height = (start + delta.y).clamp(COMMIT_BODY_MIN, max);
                    later.push(Box::new(move |app| app.settings.set(COMMIT_BODY_HEIGHT, height.round())));
                }
            }
            if !v.data.remotes.is_empty() {
                self.commit_checks(ui, tab, r.path.as_str(), &commit.sha, later);
            }
        });
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 48.0), Sense::hover());
        ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, c.white(0.05)));
        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, c.white(0.05)));
        widgets::paint_avatar_source(ui, pos2(rect.left() + 12.0 + 14.0, rect.center().y), 28.0, &commit.author, &commit.email, v.data.avatar_source.as_ref(), &commit.sha);
        let fmt = self.settings.string("dateTimeFormat", "MM/DD/YYYY @ h:mm A");
        let ag = widgets::fit(ui, &commit.author, FontId::proportional(text::BODY), c.white(1.0), w - 60.0);
        ui.painter().galley(pos2(rect.left() + 48.0, rect.center().y - 16.0), ag, c.white(1.0));
        let authored = tr!("panels-authored-date", date = widgets::format_date(commit.time, &fmt));
        let dg = widgets::fit(ui, &authored, FontId::proportional(text::CAPTION), c.fg3, w - 60.0);
        ui.painter().galley(pos2(rect.left() + 48.0, rect.center().y + 2.0), dg, c.fg3);
        ui.interact(rect, ui.scope_id().with(("authored", sha)), Sense::hover()).tip(&authored);
        let parents = stash.map_or(commit.parents.as_slice(), |stash| std::slice::from_ref(&stash.base));
        if let Some(first) = parents.first().filter(|sha| !sha.is_empty()) {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = crate::app::theme::space::XS;
                ui.add_space(crate::app::theme::space::MD);
                ui.label(egui::RichText::new(if stash.is_some() { tr!("panels-based-on") } else { tr!("panels-parent") }).size(text::CAPTION).color(c.fg3));
                let short: String = first.chars().take(6).collect();
                if widgets::link(ui, &short, text::CAPTION).tip(first).clicked() {
                    r.ui.select(Selection::Commit(first.clone()));
                }
                if let Some(branch) = stash.and_then(|stash| stash.source_branch()) {
                    ui.label(egui::RichText::new(format!("({branch})")).size(text::CAPTION).color(c.fg3));
                }
                if parents.len() > 1 {
                    let more = widgets::button(ui, widgets::Kind::Default, None, &tr!("panels-more-parents", count = parents.len() - 1), crate::app::theme::size::CONTROL_XS, true);
                    egui::Popup::menu(&more).show(|ui| {
                        for parent in &parents[1..] {
                            if widgets::link(ui, &parent.chars().take(6).collect::<String>(), text::SMALL).tip(parent).clicked() {
                                r.ui.select(Selection::Commit(parent.clone()));
                                ui.close();
                            }
                        }
                    });
                }
            });
        }
        let mut alternate = r.ui.merge_diff_parent.as_ref()
            .filter(|(owner, parent)| owner == sha && stash.is_none() && commit.parents.get(1..).is_some_and(|parents| parents.contains(parent)))
            .map(|(_, parent)| parent.clone());
        if stash.is_none() && commit.parents.len() > 1 {
            let first = &commit.parents[0];
            let chosen = alternate.as_ref().unwrap_or(first);
            let index = commit.parents.iter().position(|parent| parent == chosen).unwrap_or(0);
            let short: String = chosen.chars().take(7).collect();
            ui.horizontal_wrapped(|ui| {
                ui.add_space(crate::app::theme::space::MD);
                ui.label(egui::RichText::new(tr!("panels-compare-with-2")).size(text::CAPTION).color(c.fg3));
                crate::app::widgets::combo(("merge_diff_parent", tab))
                    .selected_text(tr!("panels-parent-2", number = index + 1, sha = short))
                    .width(132.0)
                    .show_ui(ui, |ui| {
                        for (i, parent) in commit.parents.iter().enumerate() {
                            let short: String = parent.chars().take(7).collect();
                            let label = tr!("panels-parent-2", number = i + 1, sha = short);
                            if ui.selectable_label(i == index, label).tip(parent).clicked() && i != index {
                                alternate = (i > 0).then(|| parent.clone());
                                r.ui.set_merge_diff_parent(sha, alternate.clone(), first);
                            }
                        }
                    });
            });
        }
        let alternate_key = alternate.as_ref().map(|parent| (parent.clone(), sha.to_owned()));
        if let Some(key) = &alternate_key && !r.range_files.contains_key(key) {
            let (parent, sha) = key.clone();
            later.push(Box::new(move |app| app.want_range_files(tab, &parent, &sha)));
        }
        let parent = alternate.as_deref().or_else(|| commit.parents.first().map(String::as_str));
        ui.add_space(crate::app::theme::space::SM);
        ui.separator();
        let standard_files = r.commit_files.get(sha);
        let alternate_files = alternate_key.as_ref().and_then(|key| r.range_files.get(key));
        let files = if alternate_key.is_some() {
            match alternate_files {
                Some(Loaded::Ready(files)) => Some(files.clone()),
                _ => None,
            }
        } else {
            match standard_files {
                Some(Loaded::Ready(files)) => Some(files.iter().map(|file| file.change.clone()).collect::<Vec<FileChange>>()),
                _ => None,
            }
        };
        let failure = if alternate_key.is_some() {
            match alternate_files { Some(Loaded::Failed(error)) => Some(error), _ => None }
        } else {
            match standard_files { Some(Loaded::Failed(error)) => Some(error), _ => None }
        };
        let storage: std::collections::HashMap<String, String> = match standard_files {
            Some(Loaded::Ready(f)) => f.iter().filter_map(|f| f.storage.clone().map(|s| (f.change.path.clone(), s))).collect(),
            _ => Default::default(),
        };
        let counts = files.as_ref().map_or((0, 0, 0), |f| (f.iter().filter(|x| x.status == 'M' || x.status == 'R').count(), f.iter().filter(|x| x.status == 'A').count(), f.iter().filter(|x| x.status == 'D').count()));
        if let Some(stash) = stash.filter(|stash| {
            r.stash_recovery.as_ref().is_some_and(|recovery| recovery.stash_sha.as_deref() == Some(&stash.sha))
        }) {
            egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 5)).show(ui, |ui| {
                if widgets::button(ui, Kind::Danger, None, tr!("panels-delete-reviewed-stash"), crate::app::theme::size::CONTROL_SM, !v.data.status.conflicted)
                    .tip(if v.data.status.conflicted { tr!("panels-resolve-the-conflicts-first") } else { tr!("panels-delete-the-saved-copy-after-reviewing") }).clicked()
                {
                    let sha = stash.sha.clone();
                    later.push(Box::new(move |app| app.confirm_reviewed_stash_drop(tab, &sha)));
                }
            });
        }
        ui.horizontal(|ui| {
            ui.set_height(32.0);
            ui.add_space(crate::app::theme::space::MD);
            ui.spacing_mut().item_spacing.x = 4.0;
            if counts.0 > 0 {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                icons::paint(ui, r, Icon::Pencil, 11.0, MODIFIED);
                ui.label(egui::RichText::new(tr!("panels-modified-count", count = counts.0)).size(text::SMALL).color(MODIFIED));
                ui.add_space(crate::app::theme::space::SM);
            }
            if counts.1 > 0 {
                ui.label(egui::RichText::new(tr!("panels-added-count", count = counts.1)).size(text::SMALL).color(GOOD));
                ui.add_space(crate::app::theme::space::SM);
            }
            if counts.2 > 0 {
                ui.label(egui::RichText::new(tr!("panels-deleted-count", count = counts.2)).size(text::SMALL).color(REMOVED));
            }
        });
        if stash.is_none() {
            if r.commit_tree.sha != sha {
                r.commit_tree = CommitTree { sha: sha.to_owned(), ..Default::default() };
            }
            egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 4)).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(tr!("panels-files")).font(super::fonts::semibold(text::BODY)).color(c.fg));
                    ui.add_space(crate::app::theme::space::SM);
                    widgets::checkbox(ui, &mut r.commit_tree.browsing, tr!("panels-include-unchanged-files"), crate::app::theme::text::SMALL)
                        .tip(tr!("panels-browse-every-file-in-this-commit"));
                });
            });
            if r.commit_tree.browsing {
                self.commit_tree_panel(ui, tab, r, &commit, parent, later);
                return;
            }
        }
        self.view_switch(ui, later);
        let active = r.ui.diff.as_ref().filter(|d| matches!(d.source, DiffSource::Commit(_))).map(|d| d.file.clone());
        let mut open: Option<FileChange> = None;
        let mut close_file = false;
        egui::ScrollArea::vertical().id_salt(("commit_files", tab, sha)).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            match (&files, failure) {
                (None, Some(e)) => {
                    ui.label(egui::RichText::new(e).size(text::SMALL).color(REMOVED));
                }
                (None, _) => {
                    ui.horizontal(|ui| {
                        ui.add_space(crate::app::theme::space::MD);
                        ui.label(egui::RichText::new(tr!("panels-loading-files-2")).size(text::SMALL).color(c.fg3));
                    });
                }
                (Some(f), _) if f.is_empty() => {
                    ui.horizontal(|ui| {
                        ui.add_space(crate::app::theme::space::MD);
                        ui.label(egui::RichText::new(tr!("panels-no-file-changes-to-show")).size(text::SMALL).color(c.fg3));
                    });
                }
                (Some(f), _) => {
                    let menu = |fc: &FileChange| {
                        let deleted = fc.status == 'D';
                        // Stash actions refer to the stash itself. Reading a deleted
                        // file for Copy or Blame still needs its original contents.
                        let from_stash = v.data.stashes.iter().any(|stash| stash.sha == commit.sha);
                        let rev = if deleted && !from_stash { parent } else { Some(commit.sha.as_str()) };
                        let stored = if deleted { parent } else { storage.get(&fc.path).map(String::as_str) };
                        self.file_menu(tab, v, &fc.path, false, true, rev, stored)
                    };
                    match self.file_list(ui, ui.scope_id().with("commit_files"), FileRows { files: f, active: active.as_deref(), button: None, partially_staged: None, picked: None }, &mut r.work.closed, &menu, None, later) {
                        Some(FileEvent::Open(fc)) => open = Some(fc),
                        Some(FileEvent::Close) => close_file = true,
                        _ => {}
                    }
                }
            }
        });
        if let Some(fc) = open {
            let store = storage.get(&fc.path).cloned();
            r.ui.commit_tree_preview = None;
            r.ui.diff = Some(DiffTarget {
                source: DiffSource::Commit(store.clone().unwrap_or_else(|| commit.sha.clone())),
                file: fc.path,
                untracked: false,
                parent: if store.is_some() { None } else { parent.map(str::to_owned) },
            });
        }
        if close_file && !super::guard::file_dirty(&r.diff_ui) {
            r.ui.diff = None;
        }
    }

    fn confirm_reviewed_stash_drop(&mut self, tab: u64, sha: &str) {
        let Some(stash) = self.repo(tab).and_then(|r| r.view.as_ref()).filter(|v| !v.data.status.conflicted)
            .and_then(|v| v.data.stashes.iter().find(|stash| stash.sha == sha)) else {
            self.toast(false, tr!("panels-the-stash-or-conflict-state-changed"));
            return;
        };
        let short: String = sha.chars().take(7).collect();
        let message = tr!("panels-delete-the-saved-stash-after-reviewing", sha = short, message = stash.display_message());
        let action = Action::StashDrop { index: stash.index, expected: Some(sha.to_owned()) };
        self.show_dialog(super::dialogs::Dialog::confirm_with(tr!("panels-delete-reviewed-stash-2"), &message, tr!("panels-delete-stash"), true, move |app, _| {
            let current = app.repo(tab).and_then(|repo| repo.view.as_ref()).is_some_and(|view| !view.data.status.conflicted);
            if current {
                app.act(tab, action);
            } else {
                app.toast(false, tr!("panels-resolve-the-current-conflicts-before-deleting"));
            }
        }));
    }

    fn compare_panel(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, from: &str, to: &str, later: &mut Vec<Later>) {
        let c = p();
        let key = (from.to_owned(), to.to_owned());
        if !r.range_files.contains_key(&key) {
            let (a, b) = key.clone();
            later.push(Box::new(move |app| app.want_range_files(tab, &a, &b)));
        }
        let recompose = (to != WORKDIR && r.ui.multi.len() == 2)
            .then(|| recompose_base(r)).flatten();
        let combined = to != WORKDIR && r.ui.multi.len() > 2;
        let upstream = r.ui.upstream_comparison.clone();
        let title = if upstream.is_some() {
            tr!("panels-compare-with-upstream")
        } else if to == WORKDIR {
            tr!("panels-viewing-diff-between-a-commit-and")
        } else if combined {
            tr!("panels-combined-changes")
        } else {
            tr!("panels-viewing-diff-between-2-commits")
        };
        let mut close = false;
        Self::panel_header(ui, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, Icon::X, 15.0, tr!("panels-close-comparison-esc")).clicked() {
                    close = true;
                }
                if let Some(base) = recompose.filter(|_| self.ai_on()) {
                    Self::recompose_button(ui, tab, base, 2, later);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(title).size(text::ROW).color(c.white(1.0))).truncate());
                });
            });
        });
        let files = match r.range_files.get(&key) {
            Some(Loaded::Ready(f)) => Some(f.clone()),
            _ => None,
        };
        egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = crate::app::theme::space::XS;
            let labels = upstream.as_ref().map(|comparison| {
                let from_upstream = from == comparison.upstream.1;
                if from_upstream { [&comparison.upstream.0, &comparison.local.0] } else { [&comparison.local.0, &comparison.upstream.0] }
            });
            for (index, (label, sha)) in [(tr!("panels-from"), from), (tr!("panels-to"), to)].into_iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.add_sized([32.0, 19.0], egui::Label::new(egui::RichText::new(label).size(text::SMALL).color(c.fg3)));
                    if sha == WORKDIR {
                        ui.label(tr!("panels-working-directory"));
                    } else {
                        let short: String = sha.chars().take(6).collect();
                        if widgets::link(ui, &short, text::SMALL).tip(tr!("panels-copy", sha = sha)).clicked() {
                            let sha = sha.to_owned();
                            later.push(Box::new(move |app| app.copy(&sha)));
                        }
                        if let Some(names) = labels {
                            ui.add(egui::Label::new(names[index]).truncate()).tip(names[index]);
                        } else if let Some(commit) = r.commit(sha) {
                            ui.add(egui::Label::new(&commit.summary).truncate()).tip(&commit.summary);
                        }
                    }
                });
            }
            if let Some(comparison) = &upstream {
                let status = comparison.remote.as_deref().map_or_else(
                    || tr!("panels-the-upstream-is-a-local-branch").to_owned(),
                    |remote| tr!("panels-comparison-uses-a-snapshot-of-fetch", remote = remote, status = comparison.fetch_note),
                );
                ui.add(egui::Label::new(egui::RichText::new(status).size(text::CAPTION).color(c.fg3)).wrap());
            }
            ui.horizontal(|ui| {
                if let Some(f) = &files {
                    if to != WORKDIR && from != to && !combined && widgets::small(ui, Kind::Default, tr!("panels-swap-endpoints")).clicked() {
                        r.ui.swap_comparison(from, to, f);
                    }
                    ui.label(egui::RichText::new(tr!("panels-files-changed", count = f.len())).size(text::SMALL).color(c.fg3));
                }
            });
        });
        self.view_switch(ui, later);
        let v = r.view.as_ref().expect("view");
        let active = r.ui.diff.as_ref().filter(|d| matches!(d.source, DiffSource::Range(..))).map(|d| d.file.clone());
        let mut open = None;
        let mut close_file = false;
        egui::ScrollArea::vertical().id_salt(("range_files", tab)).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            match (&files, r.range_files.get(&key)) {
                (None, Some(Loaded::Failed(e))) => {
                    ui.label(egui::RichText::new(e).size(text::SMALL).color(REMOVED));
                }
                (None, _) => {
                    ui.label(egui::RichText::new(tr!("panels-loading-files-2")).size(text::SMALL).color(c.fg3));
                }
                (Some(f), _) => {
                    let menu = |fc: &FileChange| {
                        let rev = if fc.status == 'D' { Some(from.to_owned()) } else if to == WORKDIR { None } else { Some(to.to_owned()) };
                        self.file_menu(tab, v, &fc.path, false, true, rev.as_deref(), None)
                    };
                    match self.file_list(ui, ui.scope_id().with("range"), FileRows { files: f, active: active.as_deref(), button: None, partially_staged: None, picked: None }, &mut r.work.closed, &menu, None, later) {
                        Some(FileEvent::Open(fc)) => open = Some(fc),
                        Some(FileEvent::Close) => close_file = true,
                        _ => {}
                    }
                }
            }
        });
        if let Some(fc) = open {
            r.ui.diff = Some(DiffTarget { source: DiffSource::Range(from.to_owned(), to.to_owned()), file: fc.path, untracked: false, parent: None });
        }
        if close_file && !super::guard::file_dirty(&r.diff_ui) {
            r.ui.diff = None;
        }
        if close {
            r.ui.close_comparison();
        }
    }

    fn multi_panel(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, combined: bool, later: &mut Vec<Later>) {
        let c = p();
        let v = r.view.as_ref().expect("view");
        let picked: Vec<&gitcraft_core::git::Commit> = v.data.commits.iter().filter(|cm| r.ui.multi.contains(&cm.sha)).collect();
        let oldest_first: Vec<String> = picked.iter().rev().map(|cm| cm.sha.clone()).collect();
        let line = super::rebase::head_line(v);
        let on_line = v.data.head_branch.is_some() && r.ui.multi.iter().all(|x| line.contains(x));
        let n = picked.len();
        let mut clear = false;
        Self::panel_header(ui, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, Icon::X, 15.0, tr!("panels-clear-selection-esc")).clicked() {
                    clear = true;
                }
                let actions = widgets::icon_button(ui, Icon::EllipsisVertical, 16.0, tr!("panels-selected-commit-actions"));
                egui::Popup::menu(&actions).align(egui::RectAlign::BOTTOM_END).show(|ui| {
                    let multi = &r.ui.multi;
                    let commits = multi.clone();
                    let mut entries = vec![ctxmenu::item(tr!("commands-cherry-pick-commits", count = n), move |app| app.open_cherry_pick(tab, &commits))];
                    if on_line {
                        let squash = multi.clone();
                        let drop = multi.clone();
                        let base = super::rebase::base_for(v, &oldest_first[0]);
                        let onto = v.data.head_branch.clone().unwrap_or_else(|| "HEAD".into());
                        entries.extend([
                            ctxmenu::Entry::Separator,
                            ctxmenu::item(tr!("commands-squash-commits", count = n), move |app| app.squash_commits(tab, squash)),
                            ctxmenu::item(tr!("panels-interactive-rebase"), move |app| app.open_rebase(tab, &base, &onto, false)),
                            ctxmenu::danger(tr!("panels-drop-commits", count = n), move |app| app.drop_commits(tab, drop)),
                        ]);
                    }
                    ctxmenu::show(ui, entries, later);
                });
                if on_line && self.ai_on() && let Some(base) = recompose_base(r) {
                    Self::recompose_button(ui, tab, base, n, later);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(tr!("panels-commits-selected", count = n)).size(text::ROW).color(c.white(1.0))).truncate());
                });
            });
        });
        if !combined {
            egui::Frame::new().inner_margin(egui::Margin::same(crate::app::theme::space::MD as i8)).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(tr!("panels-select-consecutive-commits-to-see-their")).size(text::SMALL).color(c.fg3)).wrap());
            });
        } else {
            ui.add_space(crate::app::theme::space::SM);
        }
        egui::ScrollArea::vertical().id_salt(("multi", tab)).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for cm in &picked {
                let w = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, c.white(0.05)));
                widgets::paint_avatar_source(ui, pos2(rect.left() + 12.0 + 9.0, rect.center().y), 18.0, &cm.author, &cm.email, v.data.avatar_source.as_ref(), &cm.sha);
                let short: String = cm.sha.chars().take(6).collect();
                let sg = ui.painter().layout_no_wrap(short, FontId::monospace(text::CODE_SM), c.fg3);
                let sw = sg.size().x;
                ui.painter().galley(pos2(rect.right() - 12.0 - sw, rect.center().y - sg.size().y / 2.0), sg, c.fg3);
                let g = widgets::fit(ui, &cm.summary, FontId::proportional(text::ROW), c.white(0.9), w - 60.0 - sw);
                ui.painter().galley(pos2(rect.left() + 38.0, rect.center().y - g.size().y / 2.0), g, c.white(0.9));
            }
        });
        if clear {
            r.ui.close_comparison();
        }
    }
}

fn work_list_height(available: f32, box_h: f32, form_min: f32) -> f32 {
    let available = available.max(0.0);
    let lists = (available - box_h).max(60.0_f32.min(available / 2.0));
    lists.min((available - form_min).max(0.0))
}

/// The footer height besides the optional options fields.
fn bottom_fixed_height(tab: WorkTab, options_open: bool) -> f32 {
    match tab {
        WorkTab::Commit if options_open => 116.0,
        WorkTab::Commit => 108.0,
        WorkTab::Stash => 84.0,
        WorkTab::Patch => 56.0,
    }
}

fn work_tab_id(tab: WorkTab) -> u8 {
    match tab {
        WorkTab::Commit => 0,
        WorkTab::Stash => 1,
        WorkTab::Patch => 2,
    }
}

fn default_form_height(tab: WorkTab, options_open: bool) -> f32 {
    WORK_FORM_DEFAULT + if tab == WorkTab::Commit && options_open { 110.0 } else { 0.0 }
}

fn clamped_base_height(height: f32, min_h: f32, options_extra: f32) -> f32 {
    (height - options_extra).clamp((min_h - options_extra).max(WORK_FORM_MIN), WORK_FORM_MAX)
}

/// The form cannot shrink past the controls and two lines of text.
fn min_form_height(tab: WorkTab, options_open: bool, line_h: f32) -> f32 {
    (default_form_height(tab, options_open) - 2.0 * line_h).max(WORK_FORM_MIN)
}

fn show_commit_body(ui: &mut Ui, body: &str, issue_base: Option<&str>, later: &mut Vec<Later>) {
    static LINKS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"https?://[^\s<>\x22]+|[#][0-9]+\b"#).unwrap());
    let color = p().white(0.75);
    let label = |ui: &mut Ui, part: &str| {
        let job = super::fonts::emoji_job(ui.ctx(), part, FontId::proportional(text::BODY), color);
        ui.add(egui::Label::new(egui::WidgetText::LayoutJob(job.into())).wrap().selectable(true));
    };
    for line in body.split('\n') {
        if line.is_empty() {
            ui.add_space(crate::app::theme::space::MD);
            continue;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let mut end = 0;
            for found in LINKS.find_iter(line) {
                let part = found.as_str();
                let (text, url) = if let Some(number) = part.strip_prefix('#') {
                    let Some(base) = issue_base else { continue };
                    if line[..found.start()].chars().next_back().is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '/' | '_' | '-')) { continue; }
                    (part, format!("{base}{number}"))
                } else {
                    let text = part.trim_end_matches(['.', ',', '!', ';', ')', ']', ':']);
                    if !url::Url::parse(text).is_ok_and(|u| u.host_str().is_some()) { continue; }
                    (text, text.to_owned())
                };
                let Some(url) = super::markdown::web_url(&url, "") else { continue };
                if end < found.start() { label(ui, &line[end..found.start()]); }
                if widgets::link(ui, text, crate::app::theme::text::BODY).tip(&url).clicked() {
                    later.push(Box::new(move |app| app.open_url(&url)));
                }
                end = found.start() + text.len();
            }
            if end < line.len() { label(ui, &line[end..]); }
        });
    }
}

/// The description grows by the rows the form gained above its default height.
/// What the description box adds around its lines: its 6 px margins, the box's edge, and the spacing
/// under the box.
const DESCRIPTION_CHROME: f32 = 2.0 * 6.0 + 1.0 + 8.0;

/// How many lines the commit description shows in `room` px: as many as fit, and at least two.
fn description_rows(room: f32, line_h: f32) -> usize {
    (room / line_h.max(1.0)).floor().max(2.0) as usize
}

/// The tallest a commit's description may be where `available` px are left: what the rest of the
/// panel does not need, so a changed file stays visible.
fn description_max_height(available: f32) -> f32 {
    (available - COMMIT_BODY_ROOM).clamp(COMMIT_BODY_MIN, COMMIT_BODY_MAX)
}

fn work_form_scroll(tab: u64, height: f32) -> egui::ScrollArea {
    egui::ScrollArea::vertical().id_salt(("work_form", tab)).max_height(height.max(0.0)).min_scrolled_height(0.0).auto_shrink([false, false])
}

fn recompose_base(r: &RepoTab) -> Option<String> {
    let (base, newest) = consecutive_range(r)?;
    (newest == r.view.as_ref()?.data.head_sha).then_some(base)
}

fn m_counter() -> u32 {
    gitcraft_core::metrics::COMMIT_SUMMARY_COUNTER
}

/// The selected commits as one range, when they follow each other (each is the first parent of the next): the parent
/// of the oldest and the newest. `None` for scattered commits or a run that starts at the root commit.
fn consecutive_range(r: &RepoTab) -> Option<(String, String)> {
    let v = r.view.as_ref()?;
    let mut picked: Vec<usize> = r.ui.multi.iter().map(|sha| r.index.get(sha).copied()).collect::<Option<Vec<_>>>()?;
    picked.sort_unstable();
    let commits = &v.data.commits;
    for pair in picked.windows(2) {
        let (newer, older) = (commits.get(pair[0])?, commits.get(pair[1])?);
        if newer.parents.first() != Some(&older.sha) {
            return None;
        }
    }
    let newest = commits.get(*picked.first()?)?;
    let oldest = commits.get(*picked.last()?)?;
    Some((oldest.parents.first()?.clone(), newest.sha.clone()))
}

#[cfg(test)]
mod tests {
    /// The accessible names of everything in the working changes panel that mentions AI.
    fn ai_controls(enabled: bool) -> Vec<String> {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = super::super::App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set("ai", serde_json::json!({ "enabled": enabled }));
        let mut repo = super::super::repo::RepoTab::new("example");
        repo.view = Some(gitcraft_core::session::RepoView {
            path: "example".into(), name: "example".into(),
            data: Default::default(), graph: Default::default(), history_cursor: None, undo: Default::default(),
        });
        repo.ui.select(super::super::repo::Selection::Wip);
        let mut names = Vec::new();
        for _ in 0..2 {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420.0, 900.0));
            let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
                app.right_panel(ui, 1, &mut repo, &mut Vec::new());
            });
            output.textures_delta.clear();
            names = output.platform_output.accesskit_update.expect("accessibility tree").nodes.iter()
                .filter_map(|(_, node)| node.label().filter(|label| label.contains("AI")).map(str::to_owned))
                .collect();
        }
        names
    }

    #[test]
    fn turning_ai_off_removes_its_buttons_from_the_working_changes() {
        let on = ai_controls(true);
        for name in ["Generate a commit message with AI", "Compose with AI", "Explain the working changes with AI"] {
            assert!(on.iter().any(|label| label == name), "{name} is missing from {on:?}");
        }
        assert_eq!(ai_controls(false), Vec::<String>::new());
    }

    /// A working changes panel over three unstaged and two staged files, drawn headlessly.
    struct Lists {
        ctx: egui::Context,
        app: super::super::App,
        repo: super::super::repo::RepoTab,
        later: Vec<super::Later>,
    }

    impl Lists {
        fn new() -> Lists {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let mut app = super::super::App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
            app.settings.set("fileView", "path");
            let change = |path: &str| super::FileChange { path: path.into(), original_path: None, status: 'M' };
            let mut repo = super::super::repo::RepoTab::new("example");
            repo.view = Some(gitcraft_core::session::RepoView {
                path: "example".into(), name: "example".into(),
                data: gitcraft_core::git::RepoData {
                    status: gitcraft_core::git::WorkStatus { unstaged: vec![change("a"), change("b"), change("c")], staged: vec![change("x"), change("y")], conflicted: false },
                    ..Default::default()
                },
                graph: Default::default(), history_cursor: None, undo: Default::default(),
            });
            repo.ui.select(super::super::repo::Selection::Wip);
            let mut lists = Lists { ctx, app, repo, later: Vec::new() };
            lists.draw(vec![]);
            lists.draw(vec![]);
            lists
        }

        fn draw(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420.0, 900.0));
            let (app, repo, later) = (&self.app, &mut self.repo, &mut self.later);
            let mut output = self.ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                app.right_panel(ui, 1, repo, later);
            });
            output.textures_delta.clear();
            output
        }

        /// The accessibility node and centre of a file's row.
        fn row(&mut self, path: &str) -> (egui::accesskit::NodeId, egui::Pos2) {
            let tree = self.draw(vec![]).platform_output.accesskit_update.expect("accessibility tree");
            let (id, node) = tree.nodes.iter().find(|(_, node)| node.label() == Some(path)).unwrap_or_else(|| panic!("no row {path}"));
            let bounds = node.bounds().expect("row bounds");
            (*id, egui::pos2(bounds.x0 as f32 + 60.0, (bounds.y0 + bounds.y1) as f32 / 2.0))
        }

        fn click(&mut self, path: &str) {
            self.click_with(path, egui::PointerButton::Primary, egui::Modifiers::NONE);
        }

        fn click_with(&mut self, path: &str, button: egui::PointerButton, modifiers: egui::Modifiers) {
            let pos = self.row(path).1;
            self.draw(vec![egui::Event::PointerMoved(pos)]);
            let press = |pressed| egui::Event::PointerButton { pos, button, pressed, modifiers };
            // As the platform does: the held keys are reported, not only carried on the click.
            self.draw(vec![egui::Event::ModifiersChanged(modifiers), press(true)]);
            self.draw(vec![press(false), egui::Event::ModifiersChanged(egui::Modifiers::NONE)]);
        }

        /// The labels of everything on screen.
        fn labels(&mut self) -> Vec<String> {
            let tree = self.draw(vec![]).platform_output.accesskit_update.expect("accessibility tree");
            tree.nodes.iter().filter_map(|(_, node)| node.label().map(str::to_owned)).collect()
        }

        fn picked(&self) -> Vec<&str> {
            self.repo.work.picked.paths.iter().map(String::as_str).collect()
        }

        fn open(&self) -> Option<(&str, bool)> {
            self.repo.ui.diff.as_ref().map(|target| (target.file.as_str(), target.source == super::DiffSource::Staged))
        }
    }

    #[test]
    fn a_double_click_stages_or_unstages_and_shows_the_next_file() {
        let mut lists = Lists::new();
        lists.click("b");
        assert_eq!(lists.open(), Some(("b", false)));
        assert!(lists.later.is_empty(), "one click only shows the file");
        lists.click("b");
        assert_eq!(lists.later.len(), 1, "the double-click stages it");
        assert_eq!(lists.open(), Some(("c", false)));

        // Both clicks can reach one frame, before the first has made the file the one on screen.
        let mut lists = Lists::new();
        lists.click("a");
        // Long enough that the click on `a` is not counted with these.
        for _ in 0..30 {
            lists.draw(vec![]);
        }
        let pos = lists.row("b").1;
        let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        lists.draw(vec![egui::Event::PointerMoved(pos)]);
        lists.draw(vec![press(true), press(false), press(true), press(false)]);
        assert_eq!(lists.later.len(), 1);
        assert_eq!(lists.open(), Some(("c", false)));

        // The last file of a list hands over to the one before it.
        let mut lists = Lists::new();
        lists.click("y");
        lists.click("y");
        assert_eq!(lists.later.len(), 1);
        assert_eq!(lists.open(), Some(("x", true)));
    }

    #[test]
    fn space_stages_the_focused_file_and_moves_on_while_enter_only_shows_it() {
        let mut lists = Lists::new();
        let (node, _) = lists.row("a");
        lists.draw(vec![egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Focus, target_tree: egui::accesskit::TreeId::ROOT, target_node: node, data: None,
        })]);
        let key = |key| vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }];
        lists.draw(key(egui::Key::Enter));
        assert_eq!(lists.open(), Some(("a", false)));
        assert!(lists.later.is_empty());
        lists.draw(key(egui::Key::Space));
        assert_eq!(lists.later.len(), 1);
        assert_eq!(lists.open(), Some(("b", false)));
        let focused = lists.row("b").0;
        assert_eq!(lists.ctx.memory(|memory| memory.focused()).map(|id| id.accesskit_id()), Some(focused), "the keyboard moves on too");
    }

    #[test]
    fn ctrl_and_shift_pick_several_files_of_one_list() {
        use egui::{Modifiers, PointerButton::{Primary, Secondary}};
        let mut lists = Lists::new();
        lists.click("a");
        assert!(lists.picked().is_empty(), "one file is only shown");
        lists.click_with("c", Primary, Modifiers::COMMAND);
        assert_eq!(lists.picked(), ["a", "c"], "the file on screen starts the selection");
        assert_eq!(lists.open(), Some(("a", false)), "picking leaves the view alone");
        lists.click_with("c", Primary, Modifiers::COMMAND);
        assert_eq!(lists.picked(), ["a"]);
        lists.click_with("c", Primary, Modifiers::SHIFT);
        assert_eq!(lists.picked(), ["a", "b", "c"]);
        // The other list starts a selection of its own.
        lists.click_with("y", Primary, Modifiers::COMMAND);
        assert_eq!(lists.picked(), ["y"]);
        lists.click_with("x", Primary, Modifiers::SHIFT);
        assert_eq!(lists.picked(), ["x", "y"]);
        lists.click("a");
        assert!(lists.picked().is_empty(), "a plain click picks nothing");
        assert!(lists.later.is_empty());

        lists.click_with("c", Primary, Modifiers::SHIFT);
        lists.click_with("b", Secondary, Modifiers::NONE);
        let labels = lists.labels();
        for wanted in ["Stage 3 files", "Stash 3 files", "Discard changes to 3 files", "Delete 3 files", "Copy file paths"] {
            assert!(labels.iter().any(|label| label == wanted), "{wanted} in {labels:?}");
        }
    }

    #[test]
    fn a_menu_on_a_file_outside_the_selection_is_about_that_file() {
        use egui::{Modifiers, PointerButton::{Primary, Secondary}};
        let mut lists = Lists::new();
        lists.click_with("a", Primary, Modifiers::COMMAND);
        lists.click_with("b", Primary, Modifiers::COMMAND);
        lists.click_with("c", Secondary, Modifiers::NONE);
        assert!(lists.picked().is_empty());
        let labels = lists.labels();
        assert!(labels.iter().any(|label| label == "Stash file") && !labels.iter().any(|label| label.ends_with("2 files")), "{labels:?}");
    }

    #[test]
    fn space_acts_on_every_picked_file_and_a_refresh_forgets_the_gone_ones() {
        use egui::{Modifiers, PointerButton::Primary};
        let mut lists = Lists::new();
        lists.click_with("x", Primary, Modifiers::COMMAND);
        lists.click_with("y", Primary, Modifiers::COMMAND);
        let (node, _) = lists.row("y");
        lists.draw(vec![egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Focus, target_tree: egui::accesskit::TreeId::ROOT, target_node: node, data: None,
        })]);
        lists.draw(vec![egui::Event::Key { key: egui::Key::Space, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        assert_eq!(lists.later.len(), 1, "one action for both");
        assert!(lists.picked().is_empty());

        lists.click_with("a", Primary, Modifiers::COMMAND);
        lists.click_with("b", Primary, Modifiers::COMMAND);
        lists.repo.view.as_mut().unwrap().data.status.unstaged.retain(|file| file.path != "b");
        lists.draw(vec![]);
        assert_eq!(lists.picked(), ["a"]);
    }

    #[test]
    fn clicking_the_open_file_again_closes_it() {
        use egui::{Modifiers, PointerButton::Primary};
        /// Long enough that the next click is not counted with the last one as a double-click.
        fn wait(lists: &mut Lists) {
            for _ in 0..30 {
                lists.draw(vec![]);
            }
        }
        let mut lists = Lists::new();
        lists.click("a");
        assert_eq!(lists.open(), Some(("a", false)));
        wait(&mut lists);
        lists.click("a");
        assert_eq!(lists.open(), None, "a second click on the open file closes it");
        wait(&mut lists);
        lists.click("a");
        assert_eq!(lists.open(), Some(("a", false)), "and a third opens it again");
        wait(&mut lists);
        lists.click("b");
        assert_eq!(lists.open(), Some(("b", false)), "a click on another file still shows that one");
        wait(&mut lists);
        lists.click("x");
        wait(&mut lists);
        lists.click("x");
        assert_eq!(lists.open(), None, "the staged list closes its file too");
        assert!(lists.later.is_empty(), "nothing was staged or unstaged");

        // Enter only shows the file.
        wait(&mut lists);
        lists.click("a");
        let (node, _) = lists.row("a");
        lists.draw(vec![egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Focus, target_tree: egui::accesskit::TreeId::ROOT, target_node: node, data: None,
        })]);
        lists.draw(vec![egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        assert_eq!(lists.open(), Some(("a", false)), "Enter keeps the file open");

        // With files picked, in either list, a plain click goes back to the one file instead.
        wait(&mut lists);
        lists.click_with("c", Primary, Modifiers::COMMAND);
        assert_eq!(lists.picked(), ["a", "c"]);
        wait(&mut lists);
        lists.click("a");
        assert_eq!((lists.open(), lists.picked()), (Some(("a", false)), vec![]));
        wait(&mut lists);
        lists.click_with("y", Primary, Modifiers::COMMAND);
        assert_eq!(lists.picked(), ["y"]);
        wait(&mut lists);
        lists.click("a");
        assert_eq!((lists.open(), lists.picked()), (Some(("a", false)), vec![]));
        wait(&mut lists);
        lists.click("a");
        assert_eq!(lists.open(), None);

        // Unsaved edits keep the file open, so a double-click on it still stages it.
        wait(&mut lists);
        lists.click("a");
        lists.repo.diff_ui.editing = true;
        lists.repo.diff_ui.draft = Some("edited".into());
        wait(&mut lists);
        lists.click("a");
        assert_eq!(lists.open(), Some(("a", false)), "a click keeps a file with unsaved edits");
        lists.click("a");
        assert_eq!(lists.later.len(), 1, "the double-click stages it");
        assert_eq!(lists.open(), Some(("a", false)));
    }

    #[test]
    fn a_folder_menu_never_passes_to_the_folder_that_takes_its_row() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let app = super::super::App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        let change = |path: &str| super::FileChange { path: path.into(), original_path: None, status: '?' };
        let both = [change("aaa/x"), change("bbb/y")];
        let render = |files: &[super::FileChange], events: Vec<egui::Event>| {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
            let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                let rows = super::FileRows { files, active: None, button: None, partially_staged: None, picked: None };
                let folder_menu = |dir: &str, _: egui::Id| vec![super::ctxmenu::item(format!("menu of {dir}"), |_| {})];
                let id = ui.scope_id().with("unstaged");
                app.file_list(ui, id, rows, &mut Default::default(), &|_| Vec::new(), Some(&folder_menu), &mut Vec::new());
            });
            output.textures_delta.clear();
            output.shapes
        };
        let text = |shapes: &[egui::epaint::ClippedShape], wanted: &str| shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == wanted => Some(text.visual_bounding_rect().center()),
            _ => None,
        });

        render(&both, vec![]);
        let row = text(&render(&both, vec![]), "aaa").expect("the first folder row");
        let press = |pressed| egui::Event::PointerButton { pos: row, button: egui::PointerButton::Secondary, pressed, modifiers: egui::Modifiers::NONE };
        render(&both, vec![egui::Event::PointerMoved(row)]);
        render(&both, vec![press(true), press(false)]);
        assert!(text(&render(&both, vec![]), "menu of aaa").is_some(), "the right-click opens the folder's menu");

        // A refresh removes the folder, and the next one moves up into its row.
        render(&both[1..], vec![]);
        let after = render(&both[1..], vec![]);
        assert!(text(&after, "bbb").is_some());
        assert!(text(&after, "menu of bbb").is_none(), "the open menu must not pass to another folder");
    }

    #[test]
    fn historical_tree_expands_in_place_and_filters_visible_files() {
        let entry = |name: &str, kind| TreeEntry { name: name.into(), kind, oid: String::new() };
        let mut tree = CommitTree {
            directories: BTreeMap::from([
                (String::new(), Loaded::Ready(vec![entry("docs", TreeKind::Directory), entry("readme.md", TreeKind::File)])),
                ("docs".into(), Loaded::Ready(vec![entry("nested", TreeKind::Directory), entry("notes.txt", TreeKind::File)])),
                ("docs/nested".into(), Loaded::Ready(vec![entry("guide.txt", TreeKind::File)])),
            ]),
            expanded: BTreeSet::from(["docs".into(), "docs/nested".into()]),
            ..Default::default()
        };
        let paths = |tree: &CommitTree, search: &str| {
            let mut rows = Vec::new();
            let mut missing = Vec::new();
            tree.visible_rows("", 0, search, &mut rows, &mut missing);
            assert!(missing.is_empty());
            rows.into_iter().filter_map(|(depth, row)| match row {
                CommitTreeRow::Entry(_, path) => Some((depth, path)),
                _ => None,
            }).collect::<Vec<_>>()
        };
        assert_eq!(paths(&tree, ""), [
            (0, "docs".into()), (1, "docs/nested".into()), (2, "docs/nested/guide.txt".into()),
            (1, "docs/notes.txt".into()), (0, "readme.md".into()),
        ]);
        assert_eq!(paths(&tree, "guide"), [(0, "docs".into()), (1, "docs/nested".into()), (2, "docs/nested/guide.txt".into())]);
        tree.expanded.remove("docs");
        assert_eq!(paths(&tree, ""), [(0, "docs".into()), (0, "readme.md".into())]);
        tree.expanded.insert("docs".into());
        assert!(paths(&tree, "").contains(&(2, "docs/nested/guide.txt".into())));
    }

    #[test]
    fn swapping_comparison_keeps_the_renamed_file_selected() {
        use super::{DiffSource, DiffTarget, FileChange};
        let mut ui = super::super::repo::TabUi {
            diff: Some(DiffTarget { source: DiffSource::Range("old".into(), "new".into()), file: "renamed.txt".into(), untracked: false, parent: None }),
            ..Default::default()
        };
        ui.swap_comparison("old", "new", &[FileChange { path: "renamed.txt".into(), original_path: Some("before.txt".into()), status: 'R' }]);
        assert_eq!(ui.comparison_order, Some(["new".into(), "old".into()]));
        let diff = ui.diff.unwrap();
        assert_eq!(diff.file, "before.txt");
        assert_eq!(diff.source, DiffSource::Range("new".into(), "old".into()));
    }
    #[test]
    fn discard_summary_distinguishes_unique_files_from_overlapping_changes() {
        let file = |path: &str, status| super::FileChange { path: path.into(), original_path: None, status };
        let changes = super::WorkStatus { staged: vec![file("both", 'M')], unstaged: vec![file("both", 'M'), file("new", '?')], conflicted: false };
        let summary = super::discard_summary(&changes);
        assert!(summary.starts_with("2 files affected"));
        assert!(summary.contains("Staged  1\nUnstaged  1\nUntracked  1"));
        assert!(summary.contains("both counts"));
    }

    #[test]
    fn changed_file_search_matches_both_paths_of_a_rename() {
        let file = super::FileChange { path: "Docs/New.md".into(), original_path: Some("archive/OLD.md".into()), status: 'R' };
        assert!(super::file_matches(&file, "docs/"));
        assert!(super::file_matches(&file, "old.md"));
        assert!(!super::file_matches(&file, "missing"));
    }
    use super::*;

    #[test]
    fn headless_merge_prefill_is_used_without_saving_it_as_a_draft() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let path = "merge-prefill-fixture";
        let data = gitcraft_core::git::RepoData {
            state_note: Some("merging".into()), merge_msg: Some("Merge incoming\n\nDetails".into()),
            ..Default::default()
        };
        let mut repo = RepoTab::new(path);
        repo.view = Some(gitcraft_core::session::RepoView {
            path: path.into(), name: "Fixture".into(), data, graph: Default::default(), history_cursor: None, undo: Default::default(),
        });
        let mut later = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 700.0))),
            ..Default::default()
        }, |ui| app.right_panel(ui, 1, &mut repo, &mut later));
        output.textures_delta.clear();
        for run in later {
            run(&mut app);
        }
        assert!(app.draft(path) == Draft::default(), "rendering a stale merge view must not save Git's prefill");
        let mut typed = Draft { summary: "My own draft".into(), ..Default::default() };
        typed.prefill_merge(Some("Merge incoming"));
        assert_eq!(typed.summary, "My own draft");
    }

    #[test]
    fn short_work_panel_leaves_room_for_the_form() {
        let available: f32 = 32.0;
        let lists_h = work_list_height(available, 300.0, 0.0);
        assert!(lists_h < available, "the form must have a visible viewport");
        assert_eq!(lists_h, 16.0);
        assert_eq!(work_list_height(0.0, 300.0, 0.0), 0.0);
        assert_eq!(work_list_height(600.0, 300.0, 0.0), 300.0);
        assert_eq!(work_list_height(150.0, 410.0, 0.0), 60.0);
    }

    #[test]
    fn work_list_height_follows_a_resized_form() {
        assert_eq!(work_list_height(600.0, 400.0, 0.0), 200.0);
        assert_eq!(work_list_height(600.0, 120.0, 0.0), 480.0);
        assert_eq!(work_list_height(600.0, 900.0, 0.0), 60.0);
        assert_eq!(work_list_height(200.0, 300.0, 146.0), 54.0);
        assert_eq!(work_list_height(140.0, 300.0, 146.0), 0.0);
    }

    #[test]
    fn form_heights_keep_their_defaults_and_limits() {
        assert_eq!(work_tab_id(WorkTab::Commit), 0);
        assert_eq!(work_tab_id(WorkTab::Stash), 1);
        assert_eq!(work_tab_id(WorkTab::Patch), 2);
        assert_eq!(default_form_height(WorkTab::Commit, false), 300.0);
        assert_eq!(default_form_height(WorkTab::Commit, true), 410.0);
        assert_eq!(default_form_height(WorkTab::Stash, false), 300.0);
        assert_eq!(default_form_height(WorkTab::Patch, false), 300.0);
        assert_eq!(min_form_height(WorkTab::Commit, false, 18.0), 264.0);
        assert_eq!(min_form_height(WorkTab::Commit, true, 18.0), 374.0);
        assert_eq!(min_form_height(WorkTab::Stash, false, 18.0), 264.0);
        assert_eq!(bottom_fixed_height(WorkTab::Commit, false), 108.0);
        assert_eq!(bottom_fixed_height(WorkTab::Commit, true), 116.0);
        assert_eq!(bottom_fixed_height(WorkTab::Stash, false), 84.0);
        assert_eq!(clamped_base_height(10.0, 264.0, 0.0), 264.0);
        assert_eq!(clamped_base_height(900.0, 264.0, 0.0), WORK_FORM_MAX);
        assert_eq!(clamped_base_height(320.0, 264.0, 0.0), 320.0);
        assert_eq!(clamped_base_height(910.0, 374.0, 110.0), WORK_FORM_MAX);
    }

    #[test]
    fn description_grows_with_the_form() {
        assert_eq!(description_rows(72.0, 18.0), 4);
        assert_eq!(description_rows(89.0, 18.0), 4);
        assert_eq!(description_rows(162.0, 18.0), 9);
        assert_eq!(description_rows(20.0, 18.0), 2);
        assert_eq!(description_rows(-40.0, 18.0), 2);
    }

    #[test]
    fn a_resized_description_leaves_room_for_the_changed_files() {
        assert_eq!(description_max_height(365.0), 61.0);
        assert_eq!(description_max_height(2000.0), COMMIT_BODY_MAX);
        assert_eq!(description_max_height(300.0), COMMIT_BODY_MIN);
    }

    /// A commit's details drawn headlessly in a panel as short as the bottom layout allows.
    struct Details {
        ctx: egui::Context,
        app: super::super::App,
        repo: super::super::repo::RepoTab,
        later: Vec<super::Later>,
    }

    impl Details {
        fn new(body: &str) -> Details {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let mut app = super::super::App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
            app.settings.set(super::COMMIT_BODY_HEIGHT, 2000.0);
            let sha = "0123456789abcdef".to_owned();
            let mut repo = super::super::repo::RepoTab::new("example");
            repo.view = Some(gitcraft_core::session::RepoView {
                path: "example".into(), name: "example".into(),
                data: gitcraft_core::git::RepoData { remotes: vec!["origin".into()], ..Default::default() },
                graph: Default::default(), history_cursor: None, undo: Default::default(),
            });
            repo.commit_details.insert(sha.clone(), super::Loaded::Ready(gitcraft_core::git::Commit {
                sha: sha.clone(),
                parents: vec!["base".into()],
                author: "Sample User".into(),
                email: "sample@example.com".into(),
                time: 0,
                summary: "app: run the desktop UI on linux".into(),
                body: body.into(),
            }));
            let file = |path: &str| super::FileChange { path: path.into(), original_path: None, status: 'M' };
            repo.commit_files.insert(sha.clone(), super::Loaded::Ready(vec![
                gitcraft_core::git::CommitFile { change: file("README.md"), storage: None },
                gitcraft_core::git::CommitFile { change: file("main.rs"), storage: None },
                gitcraft_core::git::CommitFile { change: file("src/app.rs"), storage: None },
            ]));
            repo.ui.select(super::super::repo::Selection::Commit(sha));
            let mut details = Details { ctx, app, repo, later: Vec::new() };
            details.draw();
            details.draw();
            details
        }

        fn draw(&mut self) -> egui::FullOutput {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420.0, 428.0));
            let (app, repo, later) = (&self.app, &mut self.repo, &mut self.later);
            let mut output = self.ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
                app.right_panel(ui, 1, repo, later);
            });
            output.textures_delta.clear();
            output
        }

        /// The bounds of a changed file's row.
        fn file_row(&mut self, path: &str) -> egui::Rect {
            let tree = self.draw().platform_output.accesskit_update.expect("accessibility tree");
            let node = &tree.nodes.iter().find(|(_, node)| node.label() == Some(path)).unwrap_or_else(|| panic!("no row {path}")).1;
            let bounds = node.bounds().expect("row bounds");
            egui::Rect::from_min_max(egui::pos2(bounds.x0 as f32, bounds.y0 as f32), egui::pos2(bounds.x1 as f32, bounds.y1 as f32))
        }
    }

    #[test]
    fn an_expanded_description_leaves_a_changed_file_on_screen() {
        let body = (0..30).map(|line| format!("- change {line}")).collect::<Vec<_>>().join("\n");
        let mut details = Details::new(&body);
        let row = details.file_row("src/app.rs");
        let panel = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420.0, 428.0));
        let shown = row.intersect(panel).height();
        assert!(shown >= 20.0, "the changed file has no visible row ({shown} px): {row:?}");
    }

    #[test]
    fn short_work_form_scrolls_to_its_last_control() {
        egui::__run_test_ui(|ui| {
            let output = work_form_scroll(1, 16.0).vertical_scroll_offset(410.0).show(ui, |ui| {
                ui.add_space(400.0);
                ui.allocate_exact_size(vec2(100.0, 40.0), Sense::click()).0
            });
            assert!(output.inner_rect.height() <= 16.0);
            assert!(output.state.clamped_offset().y > 0.0);
            assert!(output.inner.intersects(output.inner_rect));
        });
    }

    #[test]
    fn coauthor_trailers() {
        assert_eq!(with_coauthors("Body", r#""Doe, Jane" <jane@example.com>, Sam <sam@example.invalid>"#).unwrap(),
            "Body\n\nCo-authored-by: Doe, Jane <jane@example.com>\nCo-authored-by: Sam <sam@example.invalid>");
        assert_eq!(with_coauthors("", "One <a@example.org>, Two <b@example.org>").unwrap(),
            "Co-authored-by: One <a@example.org>\nCo-authored-by: Two <b@example.org>");
        assert_eq!(with_coauthors("Body", "").unwrap(), "Body");
        for invalid in ["Doe, Jane <jane@example.com>", "Sam <sam@example.invalid>, bad", "nobody",
            "\"Doe, Jane <jane@example.com>", "Jane\nDoe <jane@example.com>"] {
            assert!(with_coauthors("Body", invalid).is_none(), "{invalid}");
        }
    }

    #[test]
    fn changes_count_each_file_once() {
        let f = |p: &str, s: char| FileChange { path: p.into(), original_path: None, status: s };
        let s = WorkStatus { staged: vec![f("a", 'A')], unstaged: vec![f("a", 'M'), f("b", 'D')], conflicted: false };
        assert_eq!(working_changes(&s), (2, 1, 1, 0));
    }
}
