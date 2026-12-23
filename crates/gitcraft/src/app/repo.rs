//! A repository tab's data and what the tab is showing: reading the repository away from the
//! window, more history pages, status-only refreshes after small changes, the file watcher,
//! and Git actions run one after another per repository.

use super::{App, Msg};
use gitcraft_core::actions::{Action, ActionResult};
use gitcraft_core::git::{self, Commit, CommitFile, DiffSource, FileChange, HistoryFilter, RefView, WorkStatus};
use gitcraft_core::session::{self, HistoryPage, RepoView};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

pub(super) fn other_worktree<'a>(view: &'a RepoView, branch: &str) -> Option<&'a git::Worktree> {
    view.data.worktrees.iter().find(|w| w.has_branch(branch) && !super::same_folder(&w.path, &view.path))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    Wip,
    Commit(String),
}

/// A file opened in the centre: whose diff, and from where.
#[derive(Clone, Debug, PartialEq)]
pub struct DiffTarget {
    pub source: DiffSource,
    pub file: String,
    pub untracked: bool,
    pub parent: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryMode {
    History,
    Blame,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryTarget {
    pub file: String,
    pub mode: HistoryMode,
    pub start: Option<String>,
    pub sha: Option<String>,
}

/// Something read for the tab, by key.
pub enum Loaded<T> {
    Loading,
    Ready(T),
    Failed(String),
}

#[derive(Clone)]
pub(super) struct HistorySelection {
    selection: Option<Selection>,
    multi: Vec<String>,
    diff: Option<DiffTarget>,
    commit_tree_preview: Option<DiffTarget>,
    compare_workdir: Option<String>,
    upstream_comparison: Option<UpstreamComparison>,
    comparison_order: Option<[String; 2]>,
    history: Option<HistoryTarget>,
}

#[derive(Clone)]
pub(super) struct GraphSearchOrigin {
    selection: HistorySelection,
    comparison: Option<HistorySelection>,
    working_return: Option<(HistorySelection, Option<HistorySelection>)>,
    offset: egui::Vec2,
}

#[derive(Clone)]
pub(super) struct UpstreamComparison {
    pub local: (String, String),
    pub upstream: (String, String),
    pub remote: Option<String>,
    pub fetch_note: String,
}

#[derive(Clone, Default)]
pub(super) struct FetchHistory {
    all: FetchAttempt,
    remotes: HashMap<String, FetchAttempt>,
    recent_success: Option<std::time::Instant>,
    recent_failed: bool,
}

#[derive(Clone, Default)]
struct FetchAttempt {
    success: Option<String>,
    failed: Option<String>,
}

impl FetchHistory {
    pub(super) fn record(&mut self, remote: Option<&str>, ok: bool) {
        let attempt = match remote {
            Some(remote) => self.remotes.entry(remote.to_owned()).or_default(),
            None => &mut self.all,
        };
        let time = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        if ok {
            attempt.success = Some(time);
            attempt.failed = None;
            self.recent_success = Some(std::time::Instant::now());
        } else {
            attempt.failed = Some(time);
        }
        self.recent_failed = !ok;
    }

    pub(super) fn summary(&self) -> (Option<std::time::Instant>, bool) {
        (self.recent_success, self.recent_failed)
    }

    pub(super) fn describe(&self, remote: Option<&str>) -> String {
        let mut lines = Vec::new();
        let mut describe = |name: &str, attempt: &FetchAttempt| {
            if let Some(time) = &attempt.failed {
                lines.push(tr!("repo-failed-at", name = name, time = time));
            }
            if let Some(time) = &attempt.success {
                lines.push(tr!("repo-last-succeeded-at", name = name, time = time));
            }
        };
        if let Some((remote, attempt)) = remote.and_then(|remote| self.remotes.get(remote).map(|attempt| (remote, attempt))) {
            describe(&tr!("repo-fetch", remote = remote), attempt);
        }
        describe(tr!("repo-fetch-all"), &self.all);
        if lines.is_empty() {
            tr!("repo-no-matching-fetch-recorded-in-this").into()
        } else {
            lines.join("\n")
        }
    }
}

#[cfg(test)]
#[test]
fn fetch_freshness_keeps_success_separate_from_a_failed_attempt() {
    let mut history = FetchHistory::default();
    history.record(None, true);
    history.record(Some("origin"), true);
    history.record(Some("origin"), false);
    let origin = history.describe(Some("origin"));
    assert!(origin.contains("Fetch origin failed") && origin.contains("Fetch origin last succeeded"));
    assert!(origin.contains("Fetch all last succeeded"));
    assert!(!history.describe(Some("upstream")).contains("Fetch origin"));
    history.record(Some("origin"), true);
    assert!(!history.describe(Some("origin")).contains("failed"));
}

/// What the tab shows besides its data.
#[derive(Clone, Default)]
pub struct TabUi {
    pub selection: Option<Selection>,
    pub multi: Vec<String>,
    pub diff: Option<DiffTarget>,
    pub(super) commit_tree_preview: Option<DiffTarget>,
    /// A merge's alternate parent, scoped to the commit it belongs to.
    pub(super) merge_diff_parent: Option<(String, String)>,
    pub search: String,
    pub search_open: bool,
    pub focus_search: bool,
    pub(super) search_origin: Option<GraphSearchOrigin>,
    pub(super) search_advance: Option<super::graph::SearchAdvance>,
    pub history_filter: Option<HistoryFilter>,
    pub compare_workdir: Option<String>,
    pub(super) upstream_comparison: Option<UpstreamComparison>,
    pub comparison_order: Option<[String; 2]>,
    pub history: Option<HistoryTarget>,
    pub conflict: Option<String>,
    pub rebase: Option<super::rebase::RebasePlan>,
    pub pr: Option<u64>,
    pub issue: Option<String>,
    /// Scroll the graph so the selection shows.
    pub reveal: bool,
    pub reveal_more: bool,
    /// Centre the selection when revealing it, instead of only scrolling it into view. Set by
    /// jumps (branch panel, command palette, Go to HEAD), not by keyboard row navigation.
    pub reveal_center: bool,
    pub(super) working_return: Option<(HistorySelection, Option<HistorySelection>)>,
    pub(super) comparison_return: Option<HistorySelection>,
}

impl TabUi {
    pub fn selection(&self) -> Selection {
        self.selection.clone().unwrap_or(Selection::Wip)
    }

    pub(super) fn set_merge_diff_parent(&mut self, sha: &str, alternate: Option<String>, first: &str) {
        let parent = alternate.as_deref().unwrap_or(first);
        for target in [&mut self.diff, &mut self.commit_tree_preview].into_iter().flatten() {
            if matches!(&target.source, DiffSource::Commit(commit) if commit == sha) {
                target.parent = Some(parent.to_owned());
            }
        }
        self.merge_diff_parent = alternate.map(|parent| (sha.to_owned(), parent));
    }

    /// Show a commit (or the working changes) in the right panel, closing whatever the centre showed.
    pub fn select(&mut self, sel: Selection) {
        self.working_return = None;
        self.comparison_return = None;
        self.selection = Some(sel);
        self.diff = None;
        self.commit_tree_preview = None;
        self.multi.clear();
        self.compare_workdir = None;
        self.upstream_comparison = None;
        self.comparison_order = None;
        self.history = None;
        self.reveal = true;
        self.reveal_more = false;
        self.reveal_center = false;
    }

    pub(super) fn show_working_changes(&mut self) {
        let previous = self.working_return.take()
            .unwrap_or_else(|| (self.take_history_selection(), self.comparison_return.take()));
        self.select(Selection::Wip);
        self.working_return = Some(previous);
        self.conflict = None;
        self.pr = None;
        self.issue = None;
    }

    fn take_history_selection(&mut self) -> HistorySelection {
        HistorySelection {
            selection: self.selection.take(),
            multi: std::mem::take(&mut self.multi),
            diff: self.diff.take(),
            commit_tree_preview: self.commit_tree_preview.take(),
            compare_workdir: self.compare_workdir.take(),
            upstream_comparison: self.upstream_comparison.take(),
            comparison_order: self.comparison_order.take(),
            history: self.history.take(),
        }
    }

    pub(super) fn set_graph_selection(&mut self, selection: Selection, commits: Vec<String>) {
        if commits.len() < 2 {
            self.comparison_return = None;
            self.set_comparison(selection, Vec::new(), None);
            return;
        }
        if self.comparison_return.is_none() {
            self.comparison_return = Some(self.take_history_selection());
        }
        self.set_comparison(selection, commits, None);
    }

    pub(super) fn compare_with_workdir(&mut self, sha: String) {
        if self.comparison_return.is_none() {
            self.comparison_return = Some(self.take_history_selection());
        }
        self.set_comparison(Selection::Commit(sha.clone()), Vec::new(), Some(sha));
    }

    pub(super) fn compare_with_upstream(&mut self, comparison: UpstreamComparison) {
        if self.comparison_return.is_none() {
            self.comparison_return = Some(self.take_history_selection());
        }
        self.set_comparison(Selection::Commit(comparison.local.1.clone()), Vec::new(), None);
        self.upstream_comparison = Some(comparison);
    }

    fn set_comparison(&mut self, selection: Selection, multi: Vec<String>, workdir: Option<String>) {
        self.working_return = None;
        self.selection = Some(selection);
        self.multi = multi;
        self.compare_workdir = workdir;
        self.upstream_comparison = None;
        self.comparison_order = None;
        self.commit_tree_preview = None;
        self.diff = None;
        self.history = None;
    }

    pub(super) fn close_comparison(&mut self) -> bool {
        if self.compare_workdir.is_none() && self.upstream_comparison.is_none() && self.multi.len() < 2 {
            return false;
        }
        if let Some(previous) = self.comparison_return.take() {
            self.restore_history_selection(previous);
        } else {
            self.set_comparison(self.selection(), Vec::new(), None);
        }
        true
    }

    pub(super) fn can_return_from_working_changes(&self) -> bool {
        self.working_return.is_some()
    }

    pub(super) fn return_from_working_changes(&mut self) {
        let Some((previous, comparison)) = self.working_return.take() else { return };
        self.comparison_return = comparison;
        self.restore_history_selection(previous);
    }

    pub(super) fn capture_search_origin(&mut self, offset: egui::Vec2) {
        if self.search_origin.is_some() { return; }
        let selection = HistorySelection {
            selection: self.selection.clone(),
            multi: self.multi.clone(),
            diff: self.diff.clone(),
            commit_tree_preview: self.commit_tree_preview.clone(),
            compare_workdir: self.compare_workdir.clone(),
            upstream_comparison: self.upstream_comparison.clone(),
            comparison_order: self.comparison_order.clone(),
            history: self.history.clone(),
        };
        self.search_origin = Some(GraphSearchOrigin {
            selection,
            comparison: self.comparison_return.clone(),
            working_return: self.working_return.clone(),
            offset,
        });
    }

    pub(super) fn restore_search_origin(&mut self) -> Option<egui::Vec2> {
        let origin = self.search_origin.take()?;
        self.restore_history_selection(origin.selection);
        self.comparison_return = origin.comparison;
        self.working_return = origin.working_return;
        self.reveal = false;
        self.reveal_center = false;
        Some(origin.offset)
    }

    fn restore_history_selection(&mut self, previous: HistorySelection) {
        self.selection = previous.selection;
        self.multi = previous.multi;
        self.diff = previous.diff;
        self.commit_tree_preview = previous.commit_tree_preview;
        self.compare_workdir = previous.compare_workdir;
        self.upstream_comparison = previous.upstream_comparison;
        self.comparison_order = previous.comparison_order;
        self.history = previous.history;
        self.conflict = None;
        self.pr = None;
        self.issue = None;
        self.reveal = true;
        self.reveal_more = false;
        self.reveal_center = false;
    }

    /// Whether the centre shows a file, conflict or rebase instead of the graph.
    pub fn viewing(&self) -> bool {
        self.diff.is_some() || self.history.is_some() || self.conflict.is_some() || self.rebase.is_some()
    }

    pub(super) fn swap_comparison(&mut self, from: &str, to: &str, files: &[FileChange]) {
        self.comparison_order = Some([to.into(), from.into()]);
        if let Some(target) = self.diff.as_mut().filter(|target| matches!(&target.source, DiffSource::Range(a, b) if a == from && b == to)) {
            if let Some(original) = files.iter().find(|file| file.path == target.file).and_then(|file| file.original_path.as_ref()) {
                target.file.clone_from(original);
            }
            target.source = DiffSource::Range(to.into(), from.into());
        }
    }
}

#[cfg(test)]
#[test]
fn closing_comparison_restores_its_original_selection() {
    let diff = DiffTarget {
        source: DiffSource::Commit("first".into()),
        file: "before.txt".into(), untracked: false, parent: None,
    };
    let mut ui = TabUi {
        selection: Some(Selection::Commit("first".into())),
        diff: Some(diff.clone()),
        ..Default::default()
    };
    ui.set_graph_selection(Selection::Commit("second".into()), vec!["first".into(), "second".into()]);
    ui.swap_comparison("first", "second", &[]);
    ui.set_graph_selection(Selection::Commit("third".into()), vec!["first".into(), "third".into()]);
    let offset = egui::vec2(10.0, 20.0);
    ui.capture_search_origin(offset);
    ui.select(Selection::Commit("search match".into()));
    assert_eq!(ui.restore_search_origin(), Some(offset));
    assert_eq!(ui.multi, ["first", "third"]);
    ui.show_working_changes();
    ui.show_working_changes();
    ui.return_from_working_changes();
    assert!(ui.close_comparison());
    assert_eq!(ui.selection(), Selection::Commit("first".into()));
    assert_eq!(ui.diff, Some(diff.clone()));
    ui.compare_with_workdir("elsewhere".into());
    assert!(ui.close_comparison());
    assert_eq!(ui.selection(), Selection::Commit("first".into()));
    assert_eq!(ui.diff, Some(diff.clone()));
    ui.compare_with_upstream(UpstreamComparison {
        local: ("feature".into(), "local-tip".into()),
        upstream: ("origin/feature".into(), "remote-tip".into()),
        remote: Some("origin".into()),
        fetch_note: "Fetch status before reading comparison".into(),
    });
    assert_eq!(ui.selection(), Selection::Commit("local-tip".into()));
    assert!(ui.close_comparison());
    assert!(ui.upstream_comparison.is_none());
    assert_eq!(ui.diff, Some(diff));
    assert!(!ui.close_comparison());
    ui.show_working_changes();
    ui.set_graph_selection(Selection::Commit("other".into()), vec!["first".into(), "other".into()]);
    assert!(!ui.can_return_from_working_changes());
}

#[cfg(test)]
#[test]
fn returning_from_working_changes_restores_the_selected_comparison_file() {
    let diff = DiffTarget {
        source: DiffSource::Range("tip".into(), "base".into()),
        file: "old.txt".into(), untracked: false, parent: None,
    };
    let mut ui = TabUi {
        selection: Some(Selection::Commit("tip".into())),
        multi: vec!["base".into(), "tip".into()],
        diff: Some(diff.clone()),
        comparison_order: Some(["tip".into(), "base".into()]),
        ..Default::default()
    };
    ui.show_working_changes();
    assert_eq!(ui.selection(), Selection::Wip);
    assert!(ui.diff.is_none());
    assert!(ui.can_return_from_working_changes());
    ui.diff = Some(DiffTarget {
        source: DiffSource::Unstaged, file: "draft.txt".into(), untracked: true, parent: None,
    });
    ui.return_from_working_changes();
    assert_eq!(ui.selection(), Selection::Commit("tip".into()));
    assert_eq!(ui.diff, Some(diff));
    assert_eq!(ui.multi, ["base", "tip"]);
    assert_eq!(ui.comparison_order, Some(["tip".into(), "base".into()]));
    assert!(!ui.can_return_from_working_changes());
}

/// A commit draft: what the commit box holds, kept per repository.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Draft {
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub amend: bool,
}

impl Draft {
    pub(super) fn prefill_merge(&mut self, message: Option<&str>) {
        if self.summary.is_empty() && self.description.is_empty()
            && let Some(message) = message
        {
            let (summary, description) = message.split_once('\n').unwrap_or((message, ""));
            self.summary = summary.to_owned();
            self.description = description.trim().to_owned();
        }
    }
}

#[cfg(test)]
#[test]
fn initial_history_seeks_checkout_within_one_extra_window() {
    use gitcraft_core::{graph, session::HistoryCursor};
    let mut tab = RepoTab::new("example");
    tab.shown_query = Some(RefView::default());
    let mut view = RepoView {
        path: "example".into(),
        name: "Example".into(),
        data: git::RepoData { head_branch: Some("main".into()), head_sha: "checkout".into(), ..Default::default() },
        graph: graph::layout(&[]),
        undo: Default::default(),
        history_cursor: Some(HistoryCursor {
            revs: vec!["tip".into()], offset: 0,
            layout: graph::LayoutCursor::new(None), filter: Default::default(),
            stashes: Vec::new(), date_order: true, seen: Default::default(),
        }),
    };
    let sample = Commit { sha: "tip".into(), parents: Vec::new(), author: String::new(), email: String::new(), time: 0, summary: String::new(), body: String::new() };
    view.data.commits = vec![sample.clone(); 500];
    tab.view = Some(view);
    assert!(tab.wants_more(false, 500));
    tab.index.insert("checkout".into(), 20);
    assert!(!tab.wants_more(false, 500));
    tab.index.clear();
    tab.shown_query.as_mut().unwrap().solo.push("refs/heads/other".into());
    assert!(!tab.wants_more(false, 500));
    tab.shown_query.as_mut().unwrap().solo.clear();
    tab.view.as_mut().unwrap().data.commits.resize(1_000, sample);
    assert!(!tab.wants_more(false, 500));
}

#[cfg(test)]
#[test]
fn merge_parent_switch_preserves_the_open_file() {
    let target = DiffTarget {
        source: DiffSource::Commit("merge".into()),
        file: "shared.txt".into(), untracked: false, parent: Some("first".into()),
    };
    let mut ui = TabUi { diff: Some(target.clone()), commit_tree_preview: Some(target), ..Default::default() };
    ui.set_merge_diff_parent("merge", Some("second".into()), "first");
    assert_eq!(ui.merge_diff_parent, Some(("merge".into(), "second".into())));
    assert_eq!(ui.diff, ui.commit_tree_preview);
    let diff = ui.diff.as_ref().unwrap();
    assert_eq!(diff.file, "shared.txt");
    assert_eq!(diff.parent.as_deref(), Some("second"));
    ui.set_merge_diff_parent("unrelated", None, "another");
    assert_eq!(ui.diff.as_ref().unwrap().parent.as_deref(), Some("second"));
    ui.set_merge_diff_parent("merge", None, "first");
    assert_eq!(ui.diff.as_ref().unwrap().parent.as_deref(), Some("first"));
}

pub struct RepoTab {
    pub path: String,
    pub view: Option<RepoView>,
    pub index: HashMap<String, usize>,
    pub error: Option<String>,
    pub loading: bool,
    pub last_fetch: Option<std::time::Instant>,
    pub(super) fetch_history: FetchHistory,
    pub rebase_review: Option<gitcraft_core::actions::RebaseReview>,
    /// Bumped by every change that makes running reads stale.
    pub generation: u64,
    /// What the running full read asks for, and what the history shown was read with: loaded
    /// pages are kept across a refresh only when both are the same.
    requested: Option<RefView>,
    shown_query: Option<RefView>,
    /// Another full read was asked for while one ran.
    again: bool,
    status_loading: bool,
    status_again: bool,
    /// The read `status_again` asks for stays a quiet check when everything that asked for it was one.
    status_again_quiet: bool,
    /// The status read under way is only a check when the window came back to the front: if it
    /// finds nothing new, what is on screen (an open diff, picked lines) stays as it is.
    status_quiet: bool,
    /// A status read finished while a full read of the repository was running: that read's own status is older.
    status_during_read: bool,
    pub page_loading: bool,
    pub page_error: Option<String>,
    /// The tab is in the background; refresh when it comes to the front (true: a full read).
    pub deferred: Option<bool>,
    pub ui: TabUi,
    pub(super) graph_offset: egui::Vec2,
    watch: Option<gitcraft_core::watch::RepoWatch>,
    watching: bool,
    pub commit_files: HashMap<String, Loaded<Vec<CommitFile>>>,
    pub(super) commit_tree: super::right::CommitTree,
    pub(super) stash_recovery: Option<gitcraft_core::actions::StashRecovery>,
    pub commit_details: HashMap<String, Loaded<Commit>>,
    pub signatures: HashMap<String, String>,
    pub stats: HashMap<String, gitcraft_core::files::Stats>,
    stats_asked: std::collections::HashSet<String>,
    pub range_files: HashMap<(String, String), Loaded<Vec<FileChange>>>,
    /// The read each `Loading` entry of `range_files` waits for; only that read's answer is installed.
    pub range_requests: HashMap<(String, String), u64>,
    /// Actions waiting to run, oldest first; one runs at a time.
    queue: VecDeque<(Action, bool, Option<u64>)>,
    pub running: Option<String>,
    /// A change the watcher saw while an action ran (true: a full read).
    action_change: Option<bool>,
    /// Reveal the new HEAD from the full read that follows a successful checkout.
    reveal_checkout: bool,
    /// Which toolbar buttons spin: "fetch", "pull", "push", "stash", "pop".
    pub spinning: Option<&'static str>,
    pub work: super::right::WorkUi,
    pub side: super::left::SideData,
    pub diff_ui: super::diff::DiffUi,
    pub history_ui: super::history::HistoryUi,
    pub conflict_ui: super::conflict::ConflictUi,
    /// What the tab showed at the end of the last frame with unsaved editor text, to go back
    /// to when a move away is held for the unsaved-changes prompt.
    pub guard: Option<TabUi>,
    /// After a full read: the selected commit and how many commits were loaded before, paged
    /// back in before the selection is given up.
    restore: Option<(String, usize)>,
    /// The running full read and page read, by their cancellable read ids.
    reading: Option<String>,
    paging: Option<String>,
    pub pr_ui: super::hosting::PrUi,
    pub agents: super::agents::AgentsUi,
}

impl RepoTab {
    pub fn new(path: &str) -> RepoTab {
        RepoTab {
            path: path.to_owned(),
            view: None,
            index: HashMap::new(),
            error: None,
            loading: false,
            last_fetch: None,
            fetch_history: FetchHistory::default(),
            rebase_review: None,
            generation: 0,
            requested: None,
            shown_query: None,
            again: false,
            status_loading: false,
            status_again: false,
            status_again_quiet: false,
            status_quiet: false,
            status_during_read: false,
            page_loading: false,
            page_error: None,
            deferred: None,
            ui: TabUi::default(),
            graph_offset: egui::Vec2::ZERO,
            watch: None,
            watching: false,
            commit_files: HashMap::new(),
            commit_tree: Default::default(),
            stash_recovery: None,
            commit_details: HashMap::new(),
            signatures: HashMap::new(),
            stats: HashMap::new(),
            stats_asked: Default::default(),
            range_files: HashMap::new(),
            range_requests: HashMap::new(),
            queue: VecDeque::new(),
            running: None,
            action_change: None,
            reveal_checkout: false,
            spinning: None,
            work: Default::default(),
            side: Default::default(),
            diff_ui: Default::default(),
            history_ui: Default::default(),
            conflict_ui: Default::default(),
            guard: None,
            restore: None,
            reading: None,
            paging: None,
            pr_ui: Default::default(),
            agents: Default::default(),
        }
    }

    fn queue_action(&mut self, action: Action, quiet: bool, busy: bool, dialog_token: Option<u64>) -> bool {
        if busy && matches!(&action, Action::Fetch | Action::FetchRemote { .. } | Action::FetchHistory { .. } | Action::Pull { .. } | Action::StashAndPull { .. }) {
            return false;
        }
        self.queue.push_back((action, quiet, dialog_token));
        true
    }

    fn reveal_clean_checkout(&mut self) {
        if self.again || self.running.is_some() || !std::mem::take(&mut self.reveal_checkout)
            || self.ui.selection != Some(Selection::Wip)
        {
            return;
        }
        let Some(view) = &self.view else { return };
        let data = &view.data;
        if data.head_sha.is_empty() || data.state_note.is_some() || data.status.conflicted
            || !data.status.staged.is_empty() || !data.status.unstaged.is_empty()
        {
            return;
        }
        let can_page = self.checkout_outside_loaded_history(view);
        if can_page || self.index.contains_key(&data.head_sha) {
            self.ui.select(Selection::Commit(data.head_sha.clone()));
            self.ui.reveal_center = true;
            self.ui.reveal_more = can_page;
        }
    }

    pub(super) fn checkout_outside_loaded_history(&self, view: &RepoView) -> bool {
        !view.data.head_sha.is_empty() && !self.index.contains_key(&view.data.head_sha)
            && self.shown_query.as_ref().is_some_and(|query| {
                !query.filter.is_active() && query.solo.is_empty()
                    && view.data.head_branch.as_ref().is_none_or(|head| !query.hidden.contains(&format!("refs/heads/{head}")))
            })
    }

    /// Load the requested history, restore prior selections, and spend at most one extra
    /// initial-sized window looking for the checkout in the ordinary graph.
    fn wants_more(&self, show_all: bool, initial: usize) -> bool {
        let Some(v) = &self.view else { return false };
        let len = v.data.commits.len();
        let seek_checkout = len < initial.saturating_mul(2) && self.checkout_outside_loaded_history(v);
        v.history_cursor.is_some() && (show_all || len < initial || seek_checkout || self.restore.as_ref().is_some_and(|(_, depth)| len < *depth))
    }

    /// A selection being paged back to: kept once its commit is loaded, given up when the
    /// history is loaded as far as before (or has no more, or paging failed) without it.
    fn settle_restore(&mut self, failed: bool) {
        let Some((sha, depth)) = self.restore.clone() else { return };
        if self.ui.selection != Some(Selection::Commit(sha.clone())) {
            self.restore = None;
            return;
        }
        let (len, more) = self.view.as_ref().map_or((0, false), |v| (v.data.commits.len(), v.history_cursor.is_some()));
        let found = self.index.contains_key(&sha);
        if failed || len >= depth || !more {
            self.restore = None;
            if !found {
                self.ui.selection = None;
            }
        }
    }

    /// Stop the tab's running reads (the tab is closing).
    pub fn cancel_reads(&mut self) {
        for id in [self.reading.take(), self.paging.take()].into_iter().flatten() {
            gitcraft_core::read_jobs::cancel(&id);
        }
    }

    fn finish_page(&mut self, request: &str) -> bool {
        if self.paging.as_deref() != Some(request) {
            return false;
        }
        self.paging = None;
        self.page_loading = false;
        true
    }

    /// The repository folder as its view reports it, which the commit box keys its draft by. The tab's
    /// own path can be a subfolder or another spelling of it, such as Git's forward slashes on Windows.
    pub fn root(&self) -> &str {
        self.view.as_ref().map_or(&self.path, |view| &view.path)
    }

    pub fn commit(&self, sha: &str) -> Option<&Commit> {
        let v = self.view.as_ref()?;
        self.index.get(sha).and_then(|i| v.data.commits.get(*i))
    }

    fn reindex(&mut self) {
        self.index = self.view.as_ref().map(|v| v.data.commits.iter().enumerate().map(|(i, c)| (c.sha.clone(), i)).collect()).unwrap_or_default();
    }
}

pub(super) fn pull_busy(running: bool, background: &[String], path: &str) -> bool {
    running || background.iter().any(|p| super::same_folder(p, path))
}

/// History equal when HEAD and every ref are where they were.
fn same_history(a: &RepoView, b: &RepoView) -> bool {
    let sig = |v: &RepoView| {
        let mut refs: Vec<String> = v.data.refs.iter().map(|r| format!("{}:{}", r.full, r.sha)).collect();
        refs.sort();
        (v.data.head_sha.clone(), refs)
    };
    sig(a) == sig(b)
}

/// Actions that only move changes in or out of the index.
fn index_only(a: &Action) -> bool {
    match a {
        Action::Stage { .. } | Action::Unstage { .. } | Action::StageAll | Action::UnstageAll => true,
        Action::Patch { op, .. } => !matches!(op, gitcraft_core::files::PatchOp::Discard),
        _ => false,
    }
}

/// What the file lists will look like once Git has staged or unstaged, shown straight away.
pub fn predict_status(s: &WorkStatus, a: &Action) -> Option<WorkStatus> {
    let shift = |from: &[FileChange], to: &[FileChange], paths: Option<&[String]>, to_staged: bool| -> Option<(Vec<FileChange>, Vec<FileChange>)> {
        let moving: Vec<&FileChange> = from.iter().filter(|f| f.status != 'U' && paths.is_none_or(|p| p.contains(&f.path))).collect();
        if moving.is_empty() {
            return None;
        }
        let left: Vec<FileChange> = from.iter().filter(|f| !moving.iter().any(|m| m.path == f.path)).cloned().collect();
        let mut merged: Vec<FileChange> = to.iter().filter(|f| !moving.iter().any(|m| m.path == f.path)).cloned().collect();
        merged.extend(moving.iter().map(|f| FileChange {
            path: f.path.clone(),
            original_path: f.original_path.clone(),
            status: if to_staged { if f.status == '?' { 'A' } else { f.status } } else if f.status == 'A' { '?' } else { f.status },
        }));
        merged.sort_by(|x, y| x.path.cmp(&y.path));
        Some((left, merged))
    };
    match a {
        Action::Stage { paths } => shift(&s.unstaged, &s.staged, Some(paths), true).map(|(l, m)| WorkStatus { unstaged: l, staged: m, conflicted: s.conflicted }),
        Action::StageAll => shift(&s.unstaged, &s.staged, None, true).map(|(l, m)| WorkStatus { unstaged: l, staged: m, conflicted: s.conflicted }),
        Action::Unstage { paths } => shift(&s.staged, &s.unstaged, Some(paths), false).map(|(l, m)| WorkStatus { staged: l, unstaged: m, conflicted: s.conflicted }),
        Action::UnstageAll => shift(&s.staged, &s.unstaged, None, false).map(|(l, m)| WorkStatus { staged: l, unstaged: m, conflicted: s.conflicted }),
        _ => None,
    }
}

fn action_caption(action: &Action) -> &'static str {
    match action {
        Action::CreateBranch { .. } => tr!("repo-create-branch"),
        Action::RenameBranch { .. } => tr!("repo-rename-branch"),
        Action::DeleteBranch { .. } | Action::DeleteRemoteBranch { .. } | Action::DeleteBranchAndRemote { .. } => tr!("repo-delete-branch"),
        Action::Checkout { .. } | Action::CheckoutRemote { .. } => tr!("repo-checkout"),
        Action::SetUpstream { .. } => tr!("repo-set-upstream"),
        Action::Fetch | Action::FetchRemote { .. } | Action::FetchHistory { .. } => tr!("repo-fetch-2"),
        Action::Pull { .. } | Action::PullBranch { .. } => tr!("repo-pull"),
        Action::StashAndPull { .. } => tr!("repo-stash-and-pull"),
        Action::Push { .. } | Action::PushBranch { .. } | Action::ForcePushBranch { .. } | Action::CreateMissingUpstream { .. } | Action::PushTag { .. } => tr!("repo-push"),
        Action::Merge { .. } | Action::MergeSquash { .. } => tr!("repo-merge"),
        Action::AbortMerge { .. } => tr!("repo-abort-merge"),
        Action::Rebase { .. } => tr!("repo-rebase"),
        Action::Commit { .. } => tr!("repo-commit"),
        Action::StashPop { .. } => tr!("repo-pop-stash"),
        Action::StashApply { .. } => tr!("repo-apply-stash"),
        Action::StashBranch { .. } => tr!("repo-create-branch-from-stash"),
        Action::Discard { .. } | Action::DiscardSelected { .. } | Action::DiscardAll | Action::DiscardReviewed { .. } => tr!("repo-discard-changes"),
        Action::DeleteWorkingFile { .. } | Action::DeleteReviewedFiles { .. } => tr!("repo-delete-file"),
        Action::LfsFetchObject { .. } => tr!("repo-download-lfs-object"),
        Action::LfsCheckoutObject { .. } => tr!("repo-restore-lfs-working-file"),
        Action::SubmoduleSetUrl { .. } => tr!("repo-update-submodule-url"),
        _ => tr!("repo-git-operation"),
    }
}

fn busy_label(a: &Action) -> &'static str {
    match a {
        Action::Stage { .. } => tr!("repo-staging"),
        Action::StageAll => tr!("repo-staging-all-changes"),
        Action::Unstage { .. } => tr!("repo-unstaging"),
        Action::UnstageAll => tr!("repo-unstaging-all-changes"),
        Action::Patch { .. } => tr!("repo-updating"),
        Action::Fetch => tr!("repo-fetching"),
        Action::FetchHistory { .. } => tr!("repo-fetching-history"),
        Action::Pull { .. } | Action::StashAndPull { .. } => tr!("repo-pulling"),
        Action::Push { .. } | Action::PushBranch { .. } | Action::ForcePushBranch { .. } | Action::CreateMissingUpstream { .. } => tr!("repo-pushing"),
        Action::PushTag { .. } => tr!("repo-pushing-tag"),
        Action::DeleteRemoteTag { .. } => tr!("repo-deleting-remote-tag"),
        Action::Commit { .. } => tr!("repo-committing"),
        Action::Checkout { .. } => tr!("repo-checking-out"),
        Action::CheckoutRemote { .. } => tr!("repo-checking-out-remote-branch"),
        Action::Merge { .. } => tr!("repo-merging"),
        Action::Rebase { .. } => tr!("repo-rebasing"),
        Action::LfsFetchObject { .. } => tr!("repo-downloading-lfs-object"),
        Action::LfsCheckoutObject { .. } => tr!("repo-restoring-lfs-working-file"),
        Action::Stash { .. } | Action::StashTracked { .. } | Action::StashKeepIndex { .. } | Action::StashUntracked { .. } => tr!("repo-stashing"),
        _ => tr!("repo-working"),
    }
}

fn spin_for(a: &Action) -> Option<&'static str> {
    match a {
        Action::Fetch | Action::FetchRemote { .. } | Action::FetchHistory { .. } => Some("fetch"),
        Action::Pull { .. } | Action::StashAndPull { .. } => Some("pull"),
        Action::Push { .. } | Action::CreateMissingUpstream { .. } => Some("push"),
        Action::Stash { .. } | Action::StashTracked { .. } | Action::StashKeepIndex { .. } | Action::StashUntracked { .. } => Some("stash"),
        Action::StashPop { .. } => Some("pop"),
        _ => None,
    }
}

#[cfg(test)]
#[test]
fn headless_fetch_and_pull_toolbar_spinners_are_distinct() {
    assert_eq!(spin_for(&Action::Fetch), Some("fetch"));
    assert_eq!(spin_for(&Action::FetchRemote { remote: "origin".into() }), Some("fetch"));
    assert_eq!(spin_for(&Action::FetchHistory { remote: "origin".into(), mode: "deepen".into() }), Some("fetch"));
    assert_eq!(spin_for(&Action::Pull { mode: "ff".into(), autostash: None }), Some("pull"));
    assert_eq!(spin_for(&Action::StashAndPull { mode: "ff".into(), initialize_submodules: false, review: None }), Some("pull"));
    assert_eq!(spin_for(&Action::Undo), None);
}

/// SSH refused the server's key: Some(true) when it changed, Some(false) when it is unknown.
pub fn ssh_host_key_problem(message: &str) -> Option<bool> {
    let m = message.to_lowercase();
    if m.contains("remote host identification has changed") || m.contains("possible dns spoofing") || (m.contains("offending ") && m.contains(" key in ")) {
        return Some(true);
    }
    if m.contains("host key verification failed") || (m.contains("no ") && m.contains("host key is known for")) || (m.contains("the authenticity of host") && m.contains("can't be established")) {
        return Some(false);
    }
    None
}

fn widgets_kind_primary() -> super::widgets::Kind {
    super::widgets::Kind::Primary
}

fn network(a: &Action) -> bool {
    matches!(a, Action::Fetch | Action::Pull { .. } | Action::StashAndPull { .. } | Action::PullBranch { .. } | Action::Push { .. } | Action::PushBranch { .. } | Action::ForcePushBranch { .. } | Action::CreateMissingUpstream { .. } | Action::PushTag { .. } | Action::DeleteRemoteTag { .. } | Action::DeleteBranchAndRemote { .. } | Action::FetchRemote { .. } | Action::FetchHistory { .. })
}

impl App {
    pub(crate) fn repo(&self, tab: u64) -> Option<&RepoTab> {
        self.repos.get(&tab)
    }

    pub(crate) fn repo_mut(&mut self, tab: u64) -> Option<&mut RepoTab> {
        self.repos.get_mut(&tab)
    }

    /// The tab showing `path`.
    pub(crate) fn tab_of(&self, path: &str) -> Option<u64> {
        self.repos.iter().find(|(_, r)| super::same_folder(&r.path, path)).map(|(id, _)| *id)
    }

    /// What the graph is asked to show: hidden, soloed and pinned refs and the history filters.
    fn ref_view(&self, tab: u64) -> RefView {
        let Some(r) = self.repo(tab) else { return RefView::default() };
        RefView { filter: r.ui.history_filter.clone().unwrap_or_default(), ..saved_view(&self.settings, &r.path) }
    }

    fn initial_commits(&self) -> usize {
        initial_commits(&self.settings)
    }

    /// Run `job` away from the window; what it returns comes back as a message.
    pub(crate) fn spawn(&self, job: impl FnOnce() -> Msg + Send + 'static) {
        let inbox = self.inbox.clone();
        let ctx = self.ctx.clone();
        gitcraft_core::runtime().spawn_blocking(move || {
            let msg = job();
            inbox.post(msg);
            ctx.request_repaint();
        });
    }

    /// Read the repository again (commits, refs, status).
    pub(crate) fn load_repo(&mut self, tab: u64) {
        let active = tab == self.active;
        let view = self.ref_view(tab);
        let max = self.initial_commits();
        let engine = self.engine.clone();
        let Some(r) = self.repo_mut(tab) else { return };
        if !active {
            r.generation += 1;
            r.deferred = Some(true);
            return;
        }
        if r.loading {
            // Another filter or set of branches: the running read is of no use any more. A
            // refresh of the same view lets it finish (its result stays valid, so steady file changes
            // can't starve it) and is run once it has published.
            if r.requested.as_ref() != Some(&view) {
                r.generation += 1;
                if let Some(id) = &r.reading {
                    gitcraft_core::read_jobs::cancel(id);
                }
            }
            r.again = true;
            return;
        }
        r.generation += 1;
        r.status_during_read = false;
        r.loading = true;
        r.again = false;
        r.deferred = None;
        let (path, generation) = (r.path.clone(), r.generation);
        r.requested = Some(view.clone());
        let id = format!("repo:{tab}:{generation}");
        r.reading = Some(id.clone());
        // A page read for the history being replaced is of no use either.
        if let Some(page) = r.paging.take() {
            gitcraft_core::read_jobs::cancel(&page);
        }
        r.page_loading = false;
        super::bench::mark("repo-read");
        if let Some(early) = take_prefetch(&path, &view, max) {
            return self.spawn(move || Msg::Repo { tab, generation, result: Box::new(early.recv().unwrap_or_else(|_| Err(tr!("repo-the-repository-read-stopped-unexpectedly").into()))) });
        }
        self.spawn(move || Msg::Repo { tab, generation, result: Box::new(gitcraft_core::read_jobs::scope(Some(id), || session::open_repo(&engine, &path, Some(max), Some(view)))) });
    }

    pub(crate) fn repo_loaded(&mut self, tab: u64, generation: u64, result: Result<RepoView, String>) {
        super::bench::mark("repo-loaded");
        let show_all = self.settings.flag("showAllCommits", false);
        let initial = self.initial_commits();
        let mut stale_status = false;
        let start_watch = {
            let Some(r) = self.repo_mut(tab) else { return };
            r.loading = false;
            r.reading = None;
            if r.generation == generation {
                let query = r.requested.take();
                match result {
                    Ok(mut next) => {
                        let loaded_before = r.view.as_ref().map_or(0, |v| v.data.commits.len()).max(r.restore.as_ref().map_or(0, |x| x.1));
                        r.restore = None;
                        if let Some(prev) = r.view.take() {
                            // Keep the pages already loaded when the history itself didn't change:
                            // the same branches, read the same way, and the new first page is
                            // the start of what was loaded.
                            let same_query = query.is_some() && r.shown_query == query;
                            let starts_the_same = !next.data.commits.is_empty() && next.data.commits.len() <= prev.data.commits.len() && next.data.commits.iter().zip(prev.data.commits.iter()).all(|(a, b)| a.sha == b.sha);
                            if same_query && same_history(&prev, &next) && starts_the_same {
                                next.data.commits = prev.data.commits;
                                next.graph = prev.graph;
                                next.data.has_more = prev.data.has_more;
                                next.history_cursor = prev.history_cursor;
                            }
                        }
                        if r.stash_recovery.as_ref().is_some_and(|recovery| {
                            recovery.head != next.data.head_sha || recovery.branch != next.data.head_branch || next.data.state_note.is_some()
                        }) {
                            r.stash_recovery = None;
                        }
                        r.view = Some(next);
                        // A newer working-tree status arrived while this read ran: its own is older, so read again.
                        if std::mem::take(&mut r.status_during_read) {
                            r.status_again = true;
                            stale_status = true;
                        }
                        r.shown_query = query;
                        r.error = None;
                        r.page_error = None;
                        // The working folder may have changed: comparisons against it are read again.
                        r.range_files.retain(|(_, to), _| to != git::WORKDIR);
                        r.reindex();
                        r.reveal_clean_checkout();
                        if !r.ui.reveal_more
                            && let Some(Selection::Commit(sha)) = r.ui.selection.clone()
                            && !r.index.contains_key(&sha)
                            && !r.view.as_ref().is_some_and(|v| v.data.stashes.iter().any(|s| s.sha == sha))
                        {
                            // An older commit: page back to where the history was loaded to
                            // before giving the selection up.
                            r.restore = Some((sha, loaded_before));
                            r.settle_restore(false);
                        }
                    }
                    Err(e) => {
                        r.reveal_checkout = false;
                        r.error = Some(e);
                    }
                }
            }
            let again = r.again;
            let watch = r.view.is_some() && !r.watching;
            if again {
                r.again = false;
            }
            (again, watch)
        };
        if start_watch.0 {
            self.load_repo(tab);
        } else if stale_status {
            self.refresh_status(tab);
        }
        if start_watch.1 {
            self.watch(tab);
        }
        // Load the rest of the initial history, or all of it, a page at a time.
        if self.repo(tab).is_some_and(|r| r.wants_more(show_all, initial)) {
            self.load_more(tab);
        }
    }

    /// The next page of history.
    pub(crate) fn load_more(&mut self, tab: u64) {
        let max = self.initial_commits();
        let Some(r) = self.repo_mut(tab) else { return };
        if r.page_loading || r.loading {
            return;
        }
        let Some(cursor) = r.view.as_ref().and_then(|v| v.history_cursor.clone()) else { return };
        r.page_loading = true;
        r.page_error = None;
        let (path, generation) = (r.path.clone(), r.generation);
        let id = format!("page:{tab}:{generation}:{}", super::unique_id());
        r.paging = Some(id.clone());
        self.spawn(move || {
            let result = gitcraft_core::read_jobs::scope(Some(id.clone()), || session::history_page(&path, cursor, Some(max)));
            Msg::Page { tab, generation, request: id, result: Box::new(result) }
        });
    }

    pub(crate) fn page_loaded(&mut self, tab: u64, generation: u64, request: &str, result: Result<HistoryPage, String>) {
        let show_all = self.settings.flag("showAllCommits", false);
        let initial = self.initial_commits();
        let Some(r) = self.repo_mut(tab) else { return };
        if !r.finish_page(request) {
            return;
        }
        if r.generation != generation {
            // An outdated page is dropped; paging goes on from the history shown, unless a full
            // read is running (it starts paging itself when it's done).
            let more = !r.loading && r.wants_more(show_all, initial);
            if more {
                self.load_more(tab);
            }
            return;
        }
        match result {
            Ok(page) => {
                let Some(v) = r.view.as_mut() else { return };
                v.data.commits.extend(page.commits);
                v.graph.rows.extend(page.graph.rows);
                v.graph.width = page.graph.width;
                v.data.has_more = page.has_more;
                v.history_cursor = page.history_cursor;
                r.reindex();
                r.settle_restore(false);
                if r.wants_more(show_all, initial) {
                    self.load_more(tab);
                }
            }
            // Git's plain order put a parent before its child: read it all again in date order,
            // keeping the selection and how far it was loaded.
            Err(e) if e == gitcraft_core::git::HISTORY_REORDERED => self.load_repo(tab),
            Err(e) => {
                r.page_error = Some(e);
                r.settle_restore(true);
            }
        }
    }

    /// Re-read only the file lists (after edits in the working folder or the index).
    pub(crate) fn refresh_status(&mut self, tab: u64) {
        self.refresh_status_as(tab, false);
    }

    /// `quiet`: a check only, which leaves what is on screen alone when it finds nothing new.
    fn refresh_status_as(&mut self, tab: u64, quiet: bool) {
        let active = tab == self.active;
        let Some(r) = self.repo_mut(tab) else { return };
        if !active {
            if r.deferred.is_none() {
                r.deferred = Some(false);
            }
            return;
        }
        if r.status_loading {
            // The read under way is not touched; the one that follows is quiet only if every request for it was.
            r.status_again_quiet = quiet && (r.status_again_quiet || !r.status_again);
            r.status_again = true;
            return;
        }
        r.status_loading = true;
        r.status_again = false;
        r.status_again_quiet = false;
        r.status_quiet = quiet;
        let (path, generation) = (r.path.clone(), r.generation);
        self.spawn(move || Msg::Status { tab, generation, result: git::try_status(std::path::Path::new(&path)) });
    }

    /// The window came back to the front: read the file lists once more, because an edit made in
    /// another program a moment ago may not have reached the working-folder watcher (it waits a
    /// couple of seconds). Nothing changes on screen when the lists are the same.
    pub(crate) fn refresh_status_after_focus(&mut self, tab: u64) {
        let Some(r) = self.repo_mut(tab) else { return };
        if r.view.is_none() || r.loading || r.running.is_some() {
            return;
        }
        self.refresh_status_as(tab, true);
    }

    pub(crate) fn status_loaded(&mut self, tab: u64, generation: u64, result: Result<WorkStatus, String>) {
        let Some(r) = self.repo_mut(tab) else { return };
        r.status_loading = false;
        let again = std::mem::take(&mut r.status_again);
        let again_quiet = std::mem::take(&mut r.status_again_quiet);
        let quiet = std::mem::take(&mut r.status_quiet);
        if quiet && r.generation == generation && matches!(&result, Ok(status) if r.view.as_ref().is_some_and(|view| view.data.status == *status)) {
            if again {
                self.refresh_status_as(tab, again_quiet);
            }
            return;
        }
        match result {
            Ok(status) if r.generation == generation => {
                r.status_during_read |= r.loading;
                if let Some(target) = r.ui.diff.as_mut().filter(|t| t.source == DiffSource::Unstaged) {
                    target.untracked = status.unstaged.iter().any(|file| file.path == target.file && file.status == '?');
                }
                if let Some(v) = r.view.as_mut() {
                    v.data.status = status;
                }
                r.range_files.retain(|(_, to), _| to != git::WORKDIR);
                self.diff_changed(tab);
            }
            Ok(_) => {}
            Err(_) => return self.load_repo(tab),
        }
        if again {
            self.refresh_status_as(tab, again_quiet);
        }
    }

    /// The tab came to the front: catch up with what changed while it was behind.
    pub(crate) fn tab_shown(&mut self, tab: u64) {
        let Some(r) = self.repo(tab) else { return };
        match r.deferred {
            Some(true) => self.load_repo(tab),
            Some(false) => {
                if let Some(r) = self.repo_mut(tab) {
                    r.deferred = None;
                }
                self.refresh_status(tab);
            }
            None if r.view.is_none() && !r.loading && r.error.is_none() => self.load_repo(tab),
            None => {}
        }
    }

    fn watch(&mut self, tab: u64) {
        let Some(r) = self.repo_mut(tab) else { return };
        r.watching = true;
        let path = r.path.clone();
        let inbox = self.inbox.clone();
        let ctx = self.ctx.clone();
        let (error_inbox, error_ctx) = (self.inbox.clone(), self.ctx.clone());
        self.spawn(move || {
            let notify_path = path.clone();
            // Said once per watch: the system stopped telling GitCraft about changes (or reported an error).
            let told = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let result = gitcraft_core::watch::start(std::path::Path::new(&path), move |full| {
                inbox.post(Msg::Changed { path: notify_path.clone(), full });
                ctx.request_repaint();
            }, move |error| {
                if !told.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    error_inbox.post(Msg::Toast(false, tr!("repo-gitcraft-stopped-receiving-file-change-events", error = error)));
                    error_ctx.request_repaint();
                }
            });
            Msg::Watching { tab, result: result.map(Arc::new) }
        });
    }

    pub(crate) fn watching(&mut self, tab: u64, result: Result<Arc<gitcraft_core::watch::RepoWatch>, String>) {
        let Some(r) = self.repo_mut(tab) else { return };
        match result.map(Arc::try_unwrap) {
            Ok(Ok(watch)) => r.watch = Some(watch),
            Ok(Err(_)) => {}
            Err(e) => {
                r.watching = false;
                self.toast(false, tr!("repo-changes-made-outside-gitcraft-wont-show", error = e));
            }
        }
    }

    /// The watcher saw a change: the file lists, or (full) commits, branches and HEAD.
    pub(crate) fn changed(&mut self, path: &str, full: bool) {
        let Some(tab) = self.tab_of(path) else { return };
        let Some(r) = self.repo_mut(tab) else { return };
        if full {
            r.work.commit_identity = None;
        }
        // A working-copy blame may be out of date now (the event doesn't say which file), also
        // one still being read: it is read again. Blames of a revision stay.
        r.history_ui.blame.retain(|(_, rev, _), _| rev.is_some());
        r.history_ui.blame_reads.retain(|(_, rev, _), _| rev.is_some());
        if r.running.is_some() {
            let seen = r.action_change.unwrap_or(false);
            r.action_change = Some(seen || full);
            return;
        }
        if full { self.load_repo(tab) } else { self.refresh_status(tab) }
    }

    /// Something the open diff, conflict or comparison shows may have changed.
    pub(crate) fn diff_changed(&mut self, tab: u64) {
        self.diffs.retain(|k, _| k.0 != tab);
        // Picked lines point into the diff just dropped; the new one may differ.
        if let Some(r) = self.repo_mut(tab) {
            r.diff_ui.picked = None;
        }
    }

    /// Run a Git action in the background, after the ones already waiting for this repository.
    pub(crate) fn act(&mut self, tab: u64, action: Action) {
        self.act_quiet(tab, action, false);
    }

    pub(crate) fn act_quiet(&mut self, tab: u64, action: Action, quiet: bool) {
        if self.update.installing() {
            self.toast(false, tr!("app-wait-for-the-update-to-finish"));
            return;
        }
        let mut action = action;
        let path = match self.repo(tab) {
            Some(r) => r.path.clone(),
            None => return,
        };
        if let Action::Pull { mode, autostash: None } = &action
            && mode == "rebase"
            && let Some(a) = self.repo_pref(&path, "pullAutostash").and_then(|v| v.as_bool())
        {
            action = Action::Pull { mode: mode.clone(), autostash: Some(a) };
        }
        if let Action::Merge { branch, into, changes } = &action
            && self.settings.flag("squashMerge", false)
        {
            // Its commit message draft is filled in once the squash succeeds (see `squash_done`).
            action = Action::MergeSquash { branch: branch.clone(), into: into.clone(), changes: *changes };
        }
        if let Action::Commit { strip_comments, .. } = &mut action {
            *strip_comments = self.settings.flag("stripComments", false);
        }
        let busy = self.repo(tab).is_some_and(|r| self.repo_pull_busy(&r.path));
        let Some(r) = self.repo_mut(tab) else { return };
        if !r.queue_action(action, quiet, busy, None) {
            return;
        }
        if r.running.is_none() {
            self.next_action(tab);
        }
    }

    pub(crate) fn act_from_ref_dialog(&mut self, tab: u64, action: Action) {
        let installing = self.update.installing();
        let Some(dialog) = self.dialog.as_mut() else { return };
        if installing {
            dialog.error = Some(tr!("app-wait-for-the-update-to-finish").into());
            return;
        }
        let token = dialog.token;
        let Some(repo) = self.repos.get_mut(&tab) else {
            dialog.error = Some(tr!("repo-the-repository-is-no-longer-open").into());
            return;
        };
        dialog.error = None;
        dialog.busy = Some(tr!("repo-working").into());
        repo.queue.push_back((action, false, Some(token)));
        if repo.running.is_none() {
            self.next_action(tab);
        }
    }

    /// A checkout that stopped for uncommitted changes (it asked first, or they block it): bring
    /// them along, stash them, commit first, or discard them after confirming. Returns whether
    /// it asked.
    pub(super) fn checkout_changes_dialog(&mut self, tab: u64, action: &Action, msg: &str, snapshot: Option<[u8; 32]>) -> bool {
        use super::dialogs::{Body, Dialog};
        use super::widgets::Kind;
        use gitcraft_core::actions::CheckoutChanges;
        let (target, changes, remote_stash) = match action {
            Action::Checkout { target, changes, .. } => (target.clone(), *changes, false),
            Action::CheckoutRemote { remote_branch, stash_if_needed, changes } => (remote_branch.clone(), *changes, *stash_if_needed),
            Action::Merge { into: Some(target), changes, .. } => (target.clone(), *changes, false),
            Action::MergeSquash { into: Some(target), changes, .. } => (target.clone(), *changes, false),
            Action::Rebase { branch: Some(target), changes, .. } => (target.clone(), *changes, false),
            _ => return false,
        };
        let choose = changes == CheckoutChanges::Ask && gitcraft_l10n::is_message!(msg, "core-git-choose-how-to-handle-your-uncommitted");
        let blocked = !matches!(changes, CheckoutChanges::Stash | CheckoutChanges::Discard(_)) && !remote_stash && gitcraft_l10n::mentions!(msg, "core-git-local-changes-block-this-checkout", message);
        if !choose && !blocked {
            return false;
        }
        let with = |changes: CheckoutChanges| match action.clone() {
            Action::Checkout { target, branch, .. } => Action::Checkout { target, changes, branch },
            Action::CheckoutRemote { remote_branch, stash_if_needed, .. } => Action::CheckoutRemote { remote_branch, stash_if_needed, changes },
            Action::Merge { branch, into, .. } => Action::Merge { branch, into, changes },
            Action::MergeSquash { branch, into, .. } => Action::MergeSquash { branch, into, changes },
            Action::Rebase { onto, branch, .. } => Action::Rebase { onto, branch, changes },
            other => other,
        };
        let stash = match action {
            // A remote branch blocked while updating: stash only if needed, then retry.
            Action::CheckoutRemote { remote_branch, .. } if blocked => Action::CheckoutRemote { remote_branch: remote_branch.clone(), stash_if_needed: true, changes: CheckoutChanges::Carry },
            _ => with(CheckoutChanges::Stash),
        };
        let carry = with(CheckoutChanges::Carry);
        let mut text = if choose { tr!("repo-choose-what-to-do-with-your", target = target) } else { msg.to_owned() };
        if choose {
            text.push_str(tr!("repo-bring-changes-carry-compatible-edits-over"));
        }
        text.push_str(tr!("repo-checkout-stash-and-commit"));
        if snapshot.is_some() {
            text.push_str(tr!("repo-checkout-discard-details"));
        }
        let mut d = Dialog::new(if choose { tr!("repo-switch-with-uncommitted-changes") } else { tr!("repo-local-changes-block-checkout") }, Body::Text(text)).width(520.0);
        if choose {
            d = d.choice(tr!("repo-bring-changes"), Kind::Primary, move |app, _| app.act(tab, carry));
        }
        d = d
            .choice(if choose { tr!("repo-stash-and-switch") } else { tr!("repo-stash-and-continue") }, Kind::Default, move |app, _| app.act(tab, stash))
            .choice(tr!("repo-commit-first"), Kind::Default, move |app, _| app.focus_commit_summary(tab));
        if let Some(snapshot) = snapshot {
            let discard = with(CheckoutChanges::Discard(snapshot));
            d = d.choice(tr!("repo-discard-and-switch"), Kind::Danger, move |app, _| {
                app.dialog = Some(Dialog::confirm_with(
                    tr!("repo-discard-changes-and-switch"),
                    &tr!("repo-staged-unstaged-and-untracked-changes-will", target = target),
                    tr!("repo-discard-and-switch"),
                    true,
                    move |app, _| app.act(tab, discard),
                ));
            });
        }
        self.dialog = Some(d);
        true
    }

    fn next_action(&mut self, tab: u64) {
        let engine = self.engine.clone();
        let Some(r) = self.repo_mut(tab) else { return };
        let Some((action, quiet, dialog_token)) = r.queue.pop_front() else {
            r.running = None;
            r.spinning = None;
            return self.update_busy();
        };
        if matches!(action, Action::AbortMerge { .. }) {
            // Older versions saved the untouched merge message as a draft. Recognize it
            // even after the app has restarted, using the message before Git removes it.
            r.work.abort_merge_prefill = r.view.as_ref().and_then(|view| view.data.merge_msg.as_deref()).map(|message| {
                let mut prefill = Draft::default();
                prefill.prefill_merge(Some(message));
                prefill
            });
        }
        // The worker retains the snapshot. UI follow-ups (including draft
        // cleanup and push after commit) need the operation it guards.
        let sent = action.clone();
        let action = match action {
            Action::Reviewed { action, .. } => *action,
            action => action,
        };
        r.running = Some(busy_label(&action).to_owned());
        r.spinning = spin_for(&action);
        r.action_change = Some(false);
        r.generation += 1;
        if index_only(&action)
            && let Some(v) = r.view.as_mut()
            && let Some(guess) = predict_status(&v.data.status, &action)
        {
            v.data.status = guess;
        }
        let path = r.path.clone();
        // The operation can outlive its tab. Keep its reservation until completion.
        self.busy_repos.push(path.clone());
        self.update_busy();
        let credentials = engine.jobs.tab_job(std::path::Path::new(&path));
        self.spawn(move || {
            let result = credentials.run(|| engine.perform_for_desktop(&path, sent));
            Msg::Acted { tab, path, action: Box::new(action), quiet, dialog_token, result }
        });
    }

    pub(crate) fn checkout_opened_worktree(&mut self, tab: u64, path: &str) {
        let Some(repo) = self.repo_mut(tab) else { return };
        repo.running = None;
        repo.action_change = None;
        self.load_repo(tab);
        self.diff_changed(tab);
        self.next_action(tab);
        if self.active == tab {
            self.open_repo(path);
        }
    }

    /// `menu`: the rejected push came from a branch's menu, so the branch may not be checked out.
    pub(super) fn offer_rejected_push(&mut self, tab: u64, path: &str, review: gitcraft_core::actions::PushReview, menu: bool) -> bool {
        if self.active != tab || self.dialog.is_some() || self.repo(tab).is_none_or(|r| r.path != path || !r.queue.is_empty()) {
            return false;
        }
        use super::dialogs::{Body, Dialog};
        use super::widgets::Kind;
        let branch = review.branch.trim_start_matches("refs/heads/");
        let destination = review.remote_ref.trim_start_matches("refs/heads/");
        let remote = review.remote.clone();
        let pull = if menu { "" } else { tr!("repo-pull-integrates-changes-from-your-configured") };
        let text = tr!("repo-the-remote-branch-has-commits-you", remote = remote, pull = pull, branch = branch, destination = destination);
        self.dialog = Some(Dialog::new(
            tr!("repo-push-rejected"),
            Body::Text(text),
        ).choice(tr!("repo-fetch-remote"), Kind::Primary, move |app, _| app.act(tab, Action::FetchRemote { remote }))
            .choice(tr!("repo-force-push"), Kind::Danger, move |app, _| {
                let action = if menu { Action::ForcePushBranch { review } } else { Action::Push { force: true, lease: Some(true), review: Some(review) } };
                app.act(tab, action)
            }));
        true
    }

    /// A new local branch whose upstream (such as `origin/feature`) isn't on the remote yet.
    /// Offer to create it there instead of leaving the person to work out the configuration.
    pub(super) fn offer_missing_upstream(&mut self, tab: u64, path: &str, offer: gitcraft_core::actions::MissingUpstream) -> bool {
        if self.active != tab || self.dialog.is_some() || self.repo(tab).is_none_or(|r| r.path != path || !r.queue.is_empty()) {
            return false;
        }
        use super::dialogs::{Body, Dialog};
        use super::widgets::Kind;
        let text = tr!("repo-remote-branch-doesnt-exist-create-it", upstream = offer.name, branch = offer.branch);
        self.dialog = Some(Dialog::new(tr!("repo-create-remote-branch"), Body::Text(text))
            .choice(tr!("repo-create-and-push"), Kind::Primary, move |app, _| app.act(tab, Action::CreateMissingUpstream { reviewed: offer })));
        true
    }

    pub(crate) fn acted(&mut self, tab: u64, action: Action, quiet: bool, dialog_token: Option<u64>, result: ActionResult, prompt_handled: bool) {
        let notify = self.settings.flag("notifySuccess", true);
        let dialog_handled = dialog_token.is_some_and(|token| self.finish_ref_dialog(token, &result));
        let handled = prompt_handled || self.after_action(tab, &action, &result, quiet) || dialog_handled;
        // A checkout that stashed or discarded local changes always says so (and where they went).
        let stashed = matches!(action, Action::Checkout { .. } | Action::CheckoutRemote { .. } | Action::Merge { .. } | Action::MergeSquash { .. } | Action::Rebase { .. }) && (gitcraft_l10n::mentions!(&result.message, "core-git-your-local-changes-are-saved-in", name)
            || gitcraft_l10n::mentions!(&result.message, "core-git-discarded-changes-a-backup-is-available")
            || gitcraft_l10n::mentions!(&result.message, "core-git-discarded-changes-the-backup-was-kept"));
        if !handled && (!result.ok || (!quiet && (notify || stashed))) {
            self.toast_with_context(result.ok, result.message.clone(), Some((tab, action_caption(&action))));
        }
        let light = index_only(&action) && result.ok;
        let Some(r) = self.repo_mut(tab) else { return };
        let full = r.action_change.take().unwrap_or(false);
        r.running = None;
        if result.ok {
            r.reveal_checkout = matches!(action,
                Action::Checkout { .. } | Action::CheckoutRemote { .. } | Action::CheckoutPullRequest { .. });
            if r.reveal_checkout {
                r.ui.select(Selection::Wip);
            }
        }
        if result.ok && !super::guard::file_dirty(&r.diff_ui)
            && let Some(target) = r.ui.diff.as_mut()
        {
            match (&target.source, &action) {
                (DiffSource::Unstaged, Action::Stage { paths }) if paths.contains(&target.file) => {
                    target.source = DiffSource::Staged;
                    target.untracked = false;
                }
                (DiffSource::Staged, Action::Unstage { paths }) if paths.contains(&target.file) => {
                    target.source = DiffSource::Unstaged;
                    target.untracked = r.view.as_ref().is_some_and(|view| view.data.status.unstaged.iter().any(|file| file.path == target.file && file.status == '?'));
                }
                (source, Action::Patch { file, op, hunk, lines, expected, .. })
                    if target.file == *file && r.diff_ui.target.as_ref() == Some(target)
                    && matches!((source, op),
                        (DiffSource::Unstaged, gitcraft_core::files::PatchOp::Stage)
                        | (DiffSource::Staged, gitcraft_core::files::PatchOp::Unstage)) =>
                {
                    r.diff_ui.patch_position = super::diff::patch_position(source, expected, *hunk, lines.as_deref());
                }
                _ => {}
            }
        }
        if light && !full { self.refresh_status(tab) } else { self.load_repo(tab) }
        self.diff_changed(tab);
        self.next_action(tab);
    }

    pub(super) fn finish_ref_dialog(&mut self, token: u64, result: &ActionResult) -> bool {
        let Some(dialog) = self.dialog.as_mut().filter(|dialog| dialog.token == token) else { return false };
        if result.ok {
            self.dialog = None;
            return false;
        }
        dialog.busy = None;
        dialog.error = Some(result.message.lines().map(|line| {
            line.strip_prefix("fatal: ").or_else(|| line.strip_prefix("error: ")).unwrap_or(line)
        }).collect::<Vec<_>>().join("\n"));
        true
    }

    /// Follow-ups for some failures: offer to add a remote, force push, set an upstream.
    /// Returns whether it showed something instead of the plain message.
    fn after_action(&mut self, tab: u64, action: &Action, result: &ActionResult, quiet: bool) -> bool {
        use super::dialogs::Dialog;
        if result.ok && (network(action) || matches!(action, Action::AddRemote { .. } | Action::RemoteEdit { .. } | Action::RemoteRemove { .. } | Action::DeleteRemoteBranch { .. })) {
            self.invalidate_open_prs(tab);
        }
        if self.offer_force_worktree_removal(tab, action, result) {
            return true;
        }
        if result.needs_stash_resolution() && matches!(action, Action::StashPop { .. } | Action::StashApply { .. } | Action::StashBranch { .. } | Action::Pull { .. } | Action::StashAndPull { .. }) {
            if let Some(r) = self.repo_mut(tab) {
                r.ui.select(Selection::Wip);
                r.work.tab = super::right::WorkTab::Commit;
            }
            self.toast_with_context(false, result.message.lines().next().unwrap_or_default(), Some((tab, action_caption(action))));
            return true;
        }
        // What the commit was made from: only that is cleared, so edits made while it ran stay.
        let submitted = if let Action::Commit { .. } = action { self.repo_mut(tab).and_then(|r| r.work.submitted.take()) } else { None };
        if !result.ok && matches!(action, Action::SaveResolved { .. } | Action::TakeReviewedSide { .. }) {
            if let Some(r) = self.repo_mut(tab) {
                r.conflict_ui.saving = false;
            }
            self.left_saved(tab, super::guard::Editor::Conflict, false);
        }
        if result.ok {
            if matches!(action, Action::AbortMerge { .. })
                && let Some(r) = self.repo_mut(tab)
                && let Some(prefill) = r.work.abort_merge_prefill.take()
            {
                let path = r.root().to_owned();
                let mut draft = self.draft(&path);
                if draft.summary == prefill.summary && draft.description == prefill.description {
                    draft.summary.clear();
                    draft.description.clear();
                    self.set_draft(&path, draft);
                }
            }
            if let Action::SaveResolved { file, .. } | Action::TakeReviewedSide { file, .. } = action {
                self.conflict_resolved(tab, file);
            }
            if let Action::Commit { .. } = action
                && let Some(r) = self.repo(tab)
            {
                let path = r.root().to_owned();
                let sent = submitted.unwrap_or_default();
                self.finish_committed_draft(&path, &sent.draft);
                if let Some(r) = self.repo_mut(tab) {
                    r.ui.diff = None;
                    r.work.template_applied = false;
                    if r.work.coauthors == sent.coauthors {
                        r.work.coauthors.clear();
                    }
                }
                // Next in line, before actions queued while the commit ran, so it pushes the
                // branch just committed to.
                if sent.push
                    && let Some(r) = self.repo_mut(tab)
                {
                    r.queue.push_front((Action::Push { force: false, lease: None, review: None }, false, None));
                }
            }
            return false;
        }
        let msg = result.message.as_str();
        let push_destination_changed = || gitcraft_l10n::mentions!(msg, "core-git-the-branch-commit-push-destination-or") || msg.contains("stale info")
            || gitcraft_l10n::mentions!(msg, "core-git-the-branch-commit-or-push-destination")
            || msg.lines().any(|line| line.contains("[rejected]") && (line.ends_with("(fetch first)") || line.ends_with("(non-fast-forward)")));
        let push_rejected = || msg.lines().any(|line| line.contains("[remote rejected]"));
        match action {
            Action::Checkout { .. } | Action::CheckoutRemote { .. } | Action::Merge { into: Some(_), .. } | Action::MergeSquash { into: Some(_), .. } | Action::Rebase { branch: Some(_), .. } if !quiet && self.checkout_changes_dialog(tab, action, msg, None) => true,
            Action::Push { force: false, .. } if gitcraft_l10n::is_message!(msg, "core-git-this-repository-has-no-remote-to") => {
                self.dialog = Some(Dialog::confirm(
                    tr!("repo-no-remote-to-push-to"),
                    tr!("repo-this-repository-has-no-remote-to"),
                    tr!("repo-add-remote"),
                    false,
                    super::dialogs::Then::AddRemote(tab),
                ));
                true
            }
            Action::Push { .. } | Action::ForcePushBranch { .. } | Action::CreateMissingUpstream { .. } if !quiet && self.active == tab && self.dialog.is_none()
                && (push_destination_changed() || push_rejected()) => {
                use super::dialogs::Then;
                use super::widgets::Kind;
                if push_destination_changed() {
                    self.dialog = Some(Dialog::choice_list(
                        tr!("repo-update-push-destination"),
                        tr!("repo-the-remote-or-push-destination-needs"),
                        vec![(tr!("repo-fetch-remotes").into(), Kind::Primary, Then::Act(tab, Action::Fetch))],
                    ));
                } else {
                    let mut remote_notes = msg.lines().filter_map(|line| line.trim().strip_prefix("remote: ")).take(6).collect::<Vec<_>>();
                    if let Some(reason) = msg.lines().find(|line| line.contains("[remote rejected]")) {
                        remote_notes.push(reason.trim());
                    }
                    let details = remote_notes.join("\n");
                    self.dialog = Some(Dialog::choice_list(
                        tr!("repo-remote-rejected-the-push"),
                        &tr!("repo-review-the-servers-reason-and-use", details = details),
                        vec![(tr!("repo-open-terminal").into(), Kind::Default, Then::OpenTerminal(tab))],
                    ));
                }
                true
            }
            Action::Pull { .. } | Action::StashAndPull { .. } if !quiet && gitcraft_l10n::is_message!(msg, "core-git-set-an-upstream-branch-before-pulling") => {
                self.prompt_upstream(tab);
                true
            }
            _ if network(action) && !quiet && ssh_host_key_problem(msg).is_some() => {
                let changed = ssh_host_key_problem(msg) == Some(true);
                let instructions = if changed {
                    tr!("repo-ssh-found-a-different-key-than")
                } else {
                    tr!("repo-ssh-could-not-verify-the-servers")
                };
                let fingerprint = msg.split_whitespace().find(|w| w.starts_with("SHA256:")).map(|f| f.trim_end_matches(['.', ',']));
                let text = match fingerprint {
                    Some(f) => tr!("repo-fingerprint-reported-by-ssh", instructions = instructions, fingerprint = f),
                    None => instructions.to_owned(),
                };
                let title = if changed { tr!("repo-ssh-host-key-changed") } else { tr!("repo-ssh-host-key-needs-verification") };
                self.dialog = Some(Dialog::choice_list(title, &text, vec![(tr!("repo-open-terminal").into(), widgets_kind_primary(), super::dialogs::Then::OpenTerminal(tab))]));
                true
            }
            _ => false,
        }
    }

    pub(super) fn offer_stash_and_pull(&mut self, tab: u64, mode: String, review: gitcraft_core::actions::PullReview, waiting: bool) {
        let mut dialog = super::dialogs::Dialog::confirm_with(
            tr!("repo-local-changes-block-the-pull"),
            tr!("repo-confirm-protected-stash-and-pull"),
            tr!("repo-stash-and-pull"),
            false,
            move |app, _| {
                if app.repo(tab).is_some_and(|repo| app.repo_pull_busy(&repo.path)) {
                    app.offer_stash_and_pull(tab, mode, review, true);
                } else {
                    let initialize_submodules = app.repo(tab).is_some_and(|repo| app.auto_update_submodules(&repo.path));
                    app.act(tab, Action::StashAndPull { mode, initialize_submodules, review: Some(review) });
                }
            },
        );
        if waiting {
            dialog.error = Some(tr!("repo-try-stash-and-pull-when-repository-is-ready").into());
        }
        self.dialog = Some(dialog);
    }

    pub(crate) fn update_busy(&mut self) {
        let running: Vec<&String> = self.repos.values().filter_map(|r| r.running.as_ref()).collect();
        let tabs = match running.len() {
            0 => None,
            1 => Some(running[0].clone()),
            n => Some(tr!("repo-working-in-repositories", count = n)),
        };
        // A bulk fetch or pull reports beside whatever the tabs are doing.
        self.busy = match (tabs, self.bulk_message.clone()) {
            (Some(tabs), Some(bulk)) => Some(format!("{tabs} · {bulk}")),
            (tabs, bulk) => tabs.or(bulk),
        };
    }

    /// A repository's own preference (`repoPrefs[path][key]`).
    pub(crate) fn repo_pref(&self, path: &str, key: &str) -> Option<serde_json::Value> {
        self.settings.get::<serde_json::Value>("repoPrefs").and_then(|v| v.get(path).and_then(|p| p.get(key)).cloned())
    }

    pub(crate) fn pull_mode(&self, path: &str) -> String {
        self.repo_pref(path, "pullMode").and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_else(|| self.settings.string("pullMode", "ff"))
    }

    pub(crate) fn draft(&self, path: &str) -> Draft {
        self.drafts.get(path).cloned().unwrap_or_default()
    }

    pub(super) fn update_submodules_override(&self, path: &str) -> Option<bool> {
        self.repo_pref(path, "pullCheckoutSubmodules").and_then(|v| match v {
            serde_json::Value::Bool(b) => Some(b),
            serde_json::Value::String(s) if s == "true" => Some(true),
            serde_json::Value::String(s) if s == "false" => Some(false),
            _ => None,
        })
    }

    pub(super) fn auto_update_submodules(&self, path: &str) -> bool {
        self.update_submodules_override(path).unwrap_or_else(|| self.settings.flag("autoUpdateSubmodules", true))
    }

    /// Update configured submodules after a pull or checkout when the effective preference is enabled.
    pub(crate) fn update_submodules_after(&mut self, tab: u64) {
        let Some(repo) = self.repo(tab) else { return };
        let path = repo.path.clone();
        if self.auto_update_submodules(&path) && std::path::Path::new(repo.root()).join(".gitmodules").is_file() {
            self.act_quiet(tab, Action::AutoUpdateSubmodules, true);
        }
    }

    /// Delete the `.orig` backups that appeared since the last merge-like operation began, once it is finished.
    pub(crate) fn clean_orig_files(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        self.spawn(move || {
            let dir = std::path::Path::new(&path);
            let candidates = gitcraft_core::prefs::orig_cleanup_candidates(dir);
            if candidates.is_empty() {
                return Msg::Nothing;
            }
            match gitcraft_core::prefs::delete_orig_selected(dir, &candidates) {
                Ok(removed) if !removed.is_empty() => Msg::Toast(true, tr!("repo-removed-orig-backup-files", count = removed.len())),
                Ok(_) => Msg::Nothing,
                Err(e) => Msg::Toast(false, e),
            }
        });
    }

    /// A squash merge succeeded: offer its message as the commit draft, unless the user already has a draft.
    pub(crate) fn squash_done(&mut self, tab: u64, branch: &str, into: Option<&str>) {
        let Some(r) = self.repo(tab) else { return };
        let path = r.root().to_owned();
        if self.draft(&path) != Draft::default() {
            return;
        }
        let head = into.map(super::ctxmenu::short_ref).map(str::to_owned).or_else(|| r.view.as_ref().and_then(|v| v.data.head_branch.clone())).unwrap_or_else(|| "HEAD".into());
        self.pending_drafts.push((path, Draft { summary: tr!("repo-squash-merge-into", branch = super::ctxmenu::short_ref(branch), into = head), description: String::new(), amend: false }));
    }

    fn finish_committed_draft(&mut self, path: &str, submitted: &Draft) {
        if self.draft(path) != *submitted { return; }
        // A conflict can leave a newer saved draft beside the submitted editor copy.
        let mut saved = self.settings.get_root::<HashMap<String, Draft>>("drafts").unwrap_or_default();
        match saved.remove(path) {
            Some(current) if current == *submitted => {
                self.drafts.remove(path);
                self.settings.set_root("drafts", saved);
            }
            Some(newer) => { self.drafts.insert(path.to_owned(), newer); }
            None => { self.drafts.remove(path); }
        }
    }

    pub(crate) fn set_draft(&mut self, path: &str, draft: Draft) {
        if draft == Draft::default() {
            self.drafts.remove(path);
        } else {
            self.drafts.insert(path.to_owned(), draft);
        }
        // The editor cache can predate drafts merged from another window.
        // Only replace the repository whose editor actually changed.
        let mut saved = self.settings.get_root::<std::collections::HashMap<String, Draft>>("drafts").unwrap_or_default();
        if let Some(current) = self.drafts.get(path) {
            saved.insert(path.to_owned(), current.clone());
        } else {
            saved.remove(path);
        }
        self.settings.set_root("drafts", saved);
    }

    /// Read a commit's files once, for the right panel.
    pub(crate) fn want_commit_files(&mut self, tab: u64, sha: &str) {
        let Some(r) = self.repo_mut(tab) else { return };
        if r.commit_files.contains_key(sha) {
            return;
        }
        r.commit_files.insert(sha.to_owned(), Loaded::Loading);
        let (path, sha) = (r.path.clone(), sha.to_owned());
        self.spawn(move || {
            let (files, signature) = session::commit_files_and_signature(&path, &sha);
            Msg::CommitFiles { tab, sha, files, signature }
        });
    }

    /// A commit not among the loaded ones (a stash, an older commit).
    pub(crate) fn want_commit_details(&mut self, tab: u64, sha: &str) {
        let Some(r) = self.repo_mut(tab) else { return };
        if r.commit_details.contains_key(sha) {
            return;
        }
        r.commit_details.insert(sha.to_owned(), Loaded::Loading);
        let (path, sha) = (r.path.clone(), sha.to_owned());
        self.spawn(move || Msg::CommitDetails { tab, result: session::commit_details(&path, &sha), sha });
    }

    pub(crate) fn want_range_files(&mut self, tab: u64, from: &str, to: &str) {
        let Some(r) = self.repo_mut(tab) else { return };
        let key = (from.to_owned(), to.to_owned());
        if r.range_files.contains_key(&key) {
            return;
        }
        r.range_files.insert(key.clone(), Loaded::Loading);
        let request = super::unique_id();
        r.range_requests.insert(key.clone(), request);
        let path = r.path.clone();
        self.spawn(move || Msg::RangeFiles { tab, request, result: gitcraft_core::files::range_files(std::path::Path::new(&path), &key.0, &key.1), key });
    }

    /// Line counts for the CHANGES column, for commits on screen.
    pub(crate) fn want_stats(&mut self, tab: u64, shas: Vec<String>) {
        let Some(r) = self.repo_mut(tab) else { return };
        let need: Vec<String> = shas.into_iter().filter(|s| r.stats_asked.insert(s.clone())).collect();
        if need.is_empty() {
            return;
        }
        let path = r.path.clone();
        self.spawn(move || Msg::Stats { tab, stats: gitcraft_core::files::stats(std::path::Path::new(&path), &need).unwrap_or_default() });
    }

    /// Open a repository tab's data store when the tab is created.
    pub(crate) fn ensure_repo(&mut self, tab: u64, path: &str) {
        self.repos.entry(tab).or_insert_with(|| {
            self.engine.jobs.open_tab(std::path::Path::new(path));
            RepoTab::new(path)
        });
    }
}

fn initial_commits(settings: &crate::settings::Store) -> usize {
    (settings.num("initialCommits", 2000.0) as usize).clamp(500, 5000)
}

/// The refs a repository's graph shows by its saved preferences: hidden, soloed and pinned.
fn saved_view(settings: &crate::settings::Store, path: &str) -> RefView {
    let per = |key: &str| -> Vec<String> { settings.get::<HashMap<String, Vec<String>>>(key).and_then(|m| m.get(path).cloned()).unwrap_or_default() };
    RefView {
        hidden: per("hidden"),
        solo: per("solo"),
        pinned: settings.get::<HashMap<String, String>>("pinned").and_then(|m| m.get(path).cloned()),
        smart: super::graph::smart_branches(settings, path),
        filter: Default::default(),
    }
}

/// A read of the first repository shown, started before the window opens.
struct Prefetch {
    path: String,
    view: RefView,
    max: usize,
    result: std::sync::mpsc::Receiver<Result<RepoView, String>>,
}

static PREFETCH: std::sync::Mutex<Option<Prefetch>> = std::sync::Mutex::new(None);

/// Start reading the repository GitCraft will show first (the last one asked for at launch,
/// otherwise the saved tab in front), so the read runs while the window and the graphics are
/// set up. The first read of that tab takes it if it asks for the same history.
pub fn prefetch(engine: &Arc<gitcraft_core::actions::Engine>, settings: &crate::settings::Store, launch: &[session::LaunchIntent], saved_tabs: bool) {
    let launched = launch.iter().rev().find_map(|l| match l {
        session::LaunchIntent::Repository { path } => Some(path.clone()),
        _ => None,
    });
    let path = launched.or_else(|| {
        if !saved_tabs || !settings.flag("rememberTabs", true) {
            return None;
        }
        let (tabs, active) = settings.tabs();
        tabs.get(active.min(tabs.len().saturating_sub(1))).cloned()
    });
    let Some(path) = path else { return };
    let (view, max, engine) = (saved_view(settings, &path), initial_commits(settings), engine.clone());
    let (tx, rx) = std::sync::mpsc::channel();
    let (p, v) = (path.clone(), view.clone());
    gitcraft_core::runtime().spawn_blocking(move || {
        let _ = tx.send(session::open_repo(&engine, &p, Some(max), Some(v)));
    });
    *PREFETCH.lock().unwrap_or_else(|e| e.into_inner()) = Some(Prefetch { path, view, max, result: rx });
}

/// The early read, when it is of this repository, view and history size. Any other read drops it.
fn take_prefetch(path: &str, view: &RefView, max: usize) -> Option<std::sync::mpsc::Receiver<Result<RepoView, String>>> {
    let p = PREFETCH.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    (super::same_folder(&p.path, path) && p.view == *view && p.max == max).then_some(p.result)
}

#[cfg(test)]
#[test]
fn headless_commit_preserves_a_newer_recovered_draft() {
    let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let mine = Draft { summary: "mine".into(), ..Default::default() };
    app.set_draft("repo", mine.clone());
    app.settings.set_root("drafts", serde_json::json!({"repo":{"summary":"theirs"}}));
    app.finish_committed_draft("repo", &mine);
    assert_eq!(app.draft("repo").summary, "theirs");
    assert_eq!(app.settings.get_root::<serde_json::Value>("drafts").unwrap()["repo"]["summary"], "theirs");
    app.finish_committed_draft("repo", &app.draft("repo"));
    assert!(app.settings.get_root::<serde_json::Value>("drafts").unwrap().get("repo").is_none());
}

#[cfg(test)]
#[test]
fn headless_superseded_page_cannot_clear_the_active_request() {
    let mut tab = RepoTab::new("fixture");
    tab.page_loading = true;
    tab.paging = Some("new request".into());
    assert!(!tab.finish_page("previous request"));
    assert!(tab.page_loading);
    assert_eq!(tab.paging.as_deref(), Some("new request"));
    assert!(tab.finish_page("new request"));
    assert!(!tab.page_loading);
}

#[cfg(test)]
#[test]
fn headless_dropped_actions_offer_checkout_changes_choices() {
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx);
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let result = ActionResult { ok: false, message: "Choose how to handle your uncommitted changes before checkout.".into() };
    for action in [
        Action::Merge { branch: "refs/heads/ff".into(), into: Some("dev".into()), changes: gitcraft_core::actions::CheckoutChanges::Ask },
        Action::Rebase { onto: "refs/heads/dev".into(), branch: Some("ff".into()), changes: gitcraft_core::actions::CheckoutChanges::Ask },
    ] {
        app.dialog = None;
        assert!(app.after_action(0, &action, &result, false));
        assert!(app.dialog.is_some());
    }
}

#[cfg(test)]
#[test]
fn headless_stash_and_pull_is_offered_when_untracked_files_block_a_pull() {
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx);
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let mut repo = RepoTab::new("/repo");
    repo.running = Some("test".into());
    app.repos.insert(7, repo);
    for (diagnostic, initialize_submodules) in [
        ("error: The following untracked working tree files would be overwritten by merge:", true),
        ("error: Updating the following directories would lose untracked files in them:", false),
    ] {
        app.settings.set("autoUpdateSubmodules", initialize_submodules);
        let blocked = ActionResult { ok: false, message: format!("{diagnostic}\n\tcollision\nAborting") };
        let pull = Action::Pull { mode: "ffonly".into(), autostash: Some(true) };
        let review = gitcraft_core::actions::PullReview {
            branch: "refs/heads/main".into(), head: "abc".into(), upstream: "refs/remotes/origin/main".into(),
        };
        app.handle(super::Msg::Acted {
            tab: 7, path: "/repo".into(), action: Box::new(pull), quiet: false, dialog_token: None,
            result: gitcraft_core::actions::DesktopActionResult::PullReview { result: blocked.clone(), review: review.clone() },
        });
        app.repo_mut(7).unwrap().running = Some("test".into());
        app.busy_repos.push("/repo".into());
        let mut dialog = app.dialog.take().expect("stash confirmation");
        let confirm = dialog.choices.pop().expect("Stash and Pull");
        (confirm.then)(&mut app, &dialog.values);
        assert!(app.dialog.as_ref().unwrap().error.is_some());
        assert!(app.repo(7).unwrap().queue.is_empty());
        app.busy_repos.clear();
        let mut dialog = app.dialog.take().expect("stash confirmation");
        let confirm = dialog.choices.pop().expect("Stash and Pull");
        (confirm.then)(&mut app, &dialog.values);
        let (action, _, _) = app.repo_mut(7).unwrap().queue.pop_back().expect("queued pull");
        assert!(matches!(&action, Action::StashAndPull { mode, initialize_submodules: initialize, review: Some(selected) }
            if selected == &review && mode == "ffonly" && *initialize == initialize_submodules));
        assert!(!app.after_action(7, &action, &blocked, false));
    }
}

#[cfg(test)]
#[test]
fn headless_squash_preference_applies_to_targeted_merges() {
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx);
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    app.settings.set("squashMerge", true);
    let mut repo = RepoTab::new("/repo");
    repo.running = Some("test".into());
    app.repos.insert(7, repo);
    app.act_quiet(7, Action::Merge { branch: "refs/heads/ff".into(), into: Some("dev".into()), changes: gitcraft_core::actions::CheckoutChanges::Ask }, false);
    let (action, _, _) = app.repos.get(&7).unwrap().queue.back().expect("queued action");
    assert!(matches!(action, Action::MergeSquash { branch, into: Some(into), changes: gitcraft_core::actions::CheckoutChanges::Ask } if branch == "refs/heads/ff" && into == "dev"));
}

#[cfg(test)]
#[test]
fn headless_busy_pull_fetch_dispatch_is_rejected() {
    for running in ["pull", "fetch"] {
        for quiet in [false, true] {
            for action in [Action::Fetch, Action::Pull { mode: "ff".into(), autostash: None }, Action::StashAndPull { mode: "ff".into(), initialize_submodules: false, review: None }] {
                let mut repo = RepoTab::new("/repo");
                repo.running = Some(running.into());
                let busy = pull_busy(repo.running.is_some(), &[], &repo.path);
                assert!(!repo.queue_action(action, quiet, busy, None));
                assert!(repo.queue.is_empty());
            }
        }
    }

    for quiet in [false, true] {
        for action in [
            Action::Fetch,
            Action::FetchRemote { remote: "origin".into() },
            Action::FetchHistory { remote: "origin".into(), mode: "deepen".into() },
            Action::Pull { mode: "ff".into(), autostash: None },
        ] {
            let mut repo = RepoTab::new("/repo");
            let background = vec!["/repo/".into()];
            let busy = pull_busy(repo.running.is_some(), &background, &repo.path);
            assert!(!repo.queue_action(action, quiet, busy, None));
            assert!(repo.queue.is_empty());
        }
    }

    let mut repo = RepoTab::new("/repo");
    let unrelated = vec!["/other".into()];
    let busy = pull_busy(repo.running.is_some(), &unrelated, &repo.path);
    assert!(repo.queue_action(Action::Pull { mode: "ff".into(), autostash: None }, false, busy, None));
    assert_eq!(repo.queue.len(), 1);

    let mut repo = RepoTab::new("/repo");
    repo.running = Some("pull".into());
    assert!(repo.queue_action(Action::StageAll, false, true, None));
    assert_eq!(repo.queue.len(), 1);
}

#[cfg(test)]
#[test]
fn headless_rejected_push_confirmation_submits_the_review_and_preserves_other_dialogs() {
    let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let path = std::env::temp_dir().join("gitcraft-force-push-confirmation");
    let path = path.to_string_lossy().into_owned();
    let tab = app.repo_tab_id(&path);
    let review = gitcraft_core::actions::PushReview {
        branch: "refs/heads/my-branch".into(), head: "local".into(),
        remote: "origin".into(), remote_ref: "refs/heads/published".into(), url: "fixture".into(),
        remote_oid: "remote".into(), tracking_oid: "tracking".into(), config: String::new(),
    };
    assert!(!app.offer_rejected_push(tab, &path, review.clone(), false));
    app.active = tab;
    app.dialog = Some(super::dialogs::Dialog::confirm_with("Another dialog", "", "OK", false, |_, _| {}));
    assert!(!app.offer_rejected_push(tab, &path, review.clone(), false));
    assert_eq!(app.dialog.take().unwrap().title, "Another dialog");

    assert!(app.offer_rejected_push(tab, &path, review.clone(), false));
    let mut dialog = app.dialog.take().unwrap();
    assert_eq!(dialog.title, "Push rejected");
    let super::dialogs::Body::Text(text) = dialog.body else { panic!("expected a push confirmation") };
    assert!(text.contains("my-branch to origin/published"));
    let choice = dialog.choices.pop().unwrap();
    assert_eq!(choice.label, "Force Push");
    let fetch = dialog.choices.pop().unwrap();
    assert_eq!(fetch.label, "Fetch Remote");
    // Keep the action in the queue so the test can inspect what the button submits.
    app.repo_mut(tab).unwrap().running = Some("Test".into());
    (fetch.then)(&mut app, &dialog.values);
    let (action, _, _) = app.repo_mut(tab).unwrap().queue.pop_front().unwrap();
    assert!(matches!(action, Action::FetchRemote { remote } if remote == "origin"));
    (choice.then)(&mut app, &dialog.values);
    let (action, _, _) = app.repo_mut(tab).unwrap().queue.pop_front().unwrap();
    assert!(matches!(action, Action::Push { force: true, review: Some(actual), .. } if actual == review));

    // A rejected push from a branch's menu forces that branch without checking it out.
    app.repo_mut(tab).unwrap().running = None;
    assert!(app.offer_rejected_push(tab, &path, review.clone(), true));
    let mut dialog = app.dialog.take().unwrap();
    let super::dialogs::Body::Text(text) = &dialog.body else { panic!("expected a push confirmation") };
    assert!(!text.contains("Pull integrates"));
    let choice = dialog.choices.pop().unwrap();
    assert_eq!(choice.label, "Force Push");
    app.repo_mut(tab).unwrap().running = Some("Test".into());
    (choice.then)(&mut app, &dialog.values);
    let (action, _, _) = app.repo_mut(tab).unwrap().queue.pop_front().unwrap();
    assert!(matches!(action, Action::ForcePushBranch { review: actual } if actual == review));
}

#[cfg(test)]
#[test]
fn headless_push_recovery_never_offers_force_for_a_stale_review_or_server_rejection() {
    let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let tab = app.repo_tab_id("push-recovery-fixture");
    app.active = tab;
    for (message, title, choice) in [
        ("The branch, commit, push destination or remote tip changed after confirmation. Review the push again.", "Update push destination", "Fetch Remotes"),
        ("! [remote rejected] main -> main (pre-receive hook declined)", "Remote rejected the push", "Open Terminal"),
    ] {
        let review = gitcraft_core::actions::PushReview {
            branch: "refs/heads/topic".into(), head: "local".into(), remote: "origin".into(), remote_ref: "refs/heads/topic".into(),
            url: "fixture".into(), remote_oid: "remote".into(), tracking_oid: String::new(), config: String::new(),
        };
        for action in [Action::Push { force: false, lease: None, review: None }, Action::ForcePushBranch { review }] {
            assert!(app.after_action(tab, &action, &ActionResult { ok: false, message: message.into() }, false));
            let dialog = app.dialog.take().unwrap();
            assert_eq!(dialog.title, title);
            assert_eq!(dialog.choices.len(), 1);
            assert_eq!(dialog.choices[0].label, choice);
        }
    }
}

#[cfg(test)]
#[test]
fn headless_a_status_check_after_the_window_returns_leaves_the_screen_alone_unless_something_changed() {
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx);
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let path = std::env::temp_dir().join(format!("gitcraft-focus-status-{}", std::process::id())).to_string_lossy().into_owned();
    let tab = app.repo_tab_id(&path);
    let view = gitcraft_core::session::RepoView {
        path: path.clone(), name: String::new(), data: Default::default(),
        graph: Default::default(), history_cursor: None, undo: Default::default(),
    };
    app.repo_mut(tab).unwrap().view = Some(view);
    app.activate(tab);
    // Coming back to the front starts a status read that is only a check.
    app.refresh_status_after_focus(tab);
    let repo = app.repo(tab).unwrap();
    assert!(repo.status_loading && repo.status_quiet);
    let generation = repo.generation;
    // It finds the same lists: lines picked in the open diff stay picked.
    app.repo_mut(tab).unwrap().diff_ui.picked = Some((1, vec![2], 3));
    app.status_loaded(tab, generation, Ok(Default::default()));
    let repo = app.repo(tab).unwrap();
    assert!(repo.diff_ui.picked.is_some(), "an unchanged status leaves the diff alone");
    assert!(!repo.status_loading && !repo.status_quiet);
    // It finds something new: the lists and the diff are refreshed as usual.
    let repo = app.repo_mut(tab).unwrap();
    repo.status_loading = true;
    repo.status_quiet = true;
    let news = gitcraft_core::git::WorkStatus { conflicted: true, ..Default::default() };
    app.status_loaded(tab, generation, Ok(news.clone()));
    let repo = app.repo(tab).unwrap();
    assert_eq!(repo.view.as_ref().unwrap().data.status, news);
    assert!(repo.diff_ui.picked.is_none(), "a changed status drops what the old diff had picked");
    // A full read in progress already covers it, and so does an action under way.
    let repo = app.repo_mut(tab).unwrap();
    repo.status_quiet = false;
    repo.status_loading = false;
    repo.loading = true;
    app.refresh_status_after_focus(tab);
    assert!(!app.repo(tab).unwrap().status_loading);
}

#[cfg(test)]
#[test]
fn headless_a_queued_focus_check_stays_quiet_unless_something_else_asked_for_the_retry() {
    let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
    let mut app = App::new(&cc, super::StartOptions::default(), crate::settings::Store::in_memory());
    let path = std::env::temp_dir().join(format!("gitcraft-focus-retry-{}", std::process::id())).to_string_lossy().into_owned();
    let tab = app.repo_tab_id(&path);
    let view = gitcraft_core::session::RepoView {
        path: path.clone(), name: String::new(), data: Default::default(),
        graph: Default::default(), history_cursor: None, undo: Default::default(),
    };
    app.repo_mut(tab).unwrap().view = Some(view);
    app.activate(tab);
    let same = || Ok(Default::default());
    let picked = Some((1, vec![2], 3));

    // The window comes back twice before the first check finishes: the retry is a check too, so
    // nothing changes on screen when the lists are the same.
    app.refresh_status_after_focus(tab);
    let generation = app.repo(tab).unwrap().generation;
    app.refresh_status_after_focus(tab);
    let repo = app.repo(tab).unwrap();
    assert!(repo.status_again && repo.status_again_quiet);
    app.repo_mut(tab).unwrap().diff_ui.picked = picked.clone();
    app.status_loaded(tab, generation, same());
    let repo = app.repo(tab).unwrap();
    assert!(repo.status_loading && repo.status_quiet && !repo.status_again, "the retry started, as a check");
    app.status_loaded(tab, generation, same());
    assert_eq!(app.repo(tab).unwrap().diff_ui.picked, picked, "the retry found nothing new");

    // The watcher asks for a refresh while a check runs: that retry is an ordinary one.
    app.refresh_status_after_focus(tab);
    app.refresh_status_after_focus(tab);
    app.refresh_status(tab);
    assert!(!app.repo(tab).unwrap().status_again_quiet);
    app.status_loaded(tab, generation, same());
    let repo = app.repo(tab).unwrap();
    assert!(repo.status_loading && !repo.status_quiet, "the retry started, as an ordinary read");
    app.status_loaded(tab, generation, same());
    assert_eq!(app.repo(tab).unwrap().diff_ui.picked, None, "an ordinary read refreshes the diff");
    assert!(!app.repo(tab).unwrap().status_again_quiet);
}
