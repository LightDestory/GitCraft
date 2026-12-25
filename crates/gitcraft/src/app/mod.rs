//! The window: title bar, menu bar, tabs, the tab's screen and the status bar, laid out from
//! top to bottom.

pub mod frame;
mod agents;
mod ai;
mod avatars;
pub mod bench;
mod chrome;
mod commands;
mod conflict;
mod ctxmenu;
mod dialogs;
mod diff;
mod external_tools;
pub(crate) mod askpass;
mod fonts;
mod graph;
mod guard;
mod highlight;
mod history;
mod keys;
mod local_work;
mod hosting;
mod icons;
mod left;
mod manage;
mod markdown;
mod menu;
mod patches;
pub mod placement;
mod platform;
mod prefs;
mod prefs_ui;
mod vs_themes;
mod rebase;
pub mod repo;
mod right;
mod screen;
mod system_language;
mod tabs;
pub(crate) mod updater;
mod terminal;
mod textdiff;
pub mod theme;
mod toolbar;
mod weblinks;
mod widgets;
mod workspace;
mod workspaces;

use crate::settings::{Store, ZOOM_FACTORS};
use gitcraft_core::actions::{Action, DesktopActionResult, Engine};
use gitcraft_core::session::{HistoryPage, RepoView};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub enum TabKind {
    /// The repositories list (a new tab).
    Start,
    Repo(String),
    /// Pull requests and issues across services, opened from the rocket in the tabs bar.
    Launchpad,
    /// The workspace list and the selected workspace's repositories.
    Workspaces,
}

#[derive(Clone, Debug)]
pub struct Tab {
    pub id: u64,
    pub kind: TabKind,
    pub title: String,
}

impl Tab {
    pub fn path(&self) -> Option<&str> {
        match &self.kind {
            TabKind::Repo(path) => Some(path),
            _ => None,
        }
    }
}

pub struct Toast {
    pub ok: bool,
    pub text: String,
    pub until: Instant,
}

/// One entry of the bell's list.
pub struct Notice {
    pub text: String,
    pub repository: Option<(String, String)>,
    pub action: Option<&'static str>,
    pub at: i64,
    pub read: bool,
    pub category: NoticeCategory,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum NoticeCategory {
    Git,
    Hosting,
    Updates,
    Other,
}

impl NoticeCategory {
    pub(super) fn preference(self) -> Option<&'static str> {
        match self {
            Self::Git => Some("notifyGitJobs"),
            Self::Hosting => Some("notifyHosting"),
            Self::Updates => Some("notifyUpdates"),
            Self::Other => None,
        }
    }
}

/// A long job's progress (clone, fetch, pull, push).
#[derive(Clone)]
pub struct Job {
    pub id: String,
    pub text: String,
    pub percent: Option<u32>,
}

impl Job {
    fn update(self, jobs: &mut Vec<Job>) {
        // Empty progress means just this invocation finished. Keep other jobs
        // available for cancellation when the most recent one finishes.
        jobs.retain(|job| job.id != self.id);
        if !self.text.is_empty() { jobs.push(self); }
    }
}

#[test]
fn overlapping_clone_jobs_keep_the_other_cancel_target() {
    let mut jobs = Vec::new();
    let event = |id: &str, text: &str| Job { id: id.into(), text: text.into(), percent: None };
    event("clone-1", "A").update(&mut jobs);
    event("clone-2", "B").update(&mut jobs);
    event("clone-1", "C").update(&mut jobs);
    assert_eq!(jobs.len(), 2);
    event("clone-1", "").update(&mut jobs);
    assert_eq!(jobs.last().unwrap().id, "clone-2");
    event("clone-2", "").update(&mut jobs);
    assert!(jobs.is_empty());
}

/// What background work hands back to the window.
pub enum Msg {
    Nothing,
    /// Work done away from the window, applied to the app when it arrives.
    Apply(Box<dyn FnOnce(&mut App) + Send>),
    Toast(bool, String),
    Copy(String),
    OpenRepo(String),
    /// A missing repository's tab was pointed at this repository: replace the tab with it.
    Located { tab: u64, path: String },
    Repo { tab: u64, generation: u64, result: Box<Result<RepoView, String>> },
    Page { tab: u64, generation: u64, request: String, result: Box<Result<HistoryPage, String>> },
    Status { tab: u64, generation: u64, result: Result<gitcraft_core::git::WorkStatus, String> },
    Changed { path: String, full: bool },
    Watching { tab: u64, result: Result<Arc<gitcraft_core::watch::RepoWatch>, String> },
    Acted { tab: u64, path: String, action: Box<Action>, quiet: bool, dialog_token: Option<u64>, result: DesktopActionResult },
    CommitFiles { tab: u64, sha: String, files: Vec<gitcraft_core::git::CommitFile>, signature: String },
    PatchPreview { tab: u64, token: u64, file: String, result: Result<gitcraft_core::extras::PatchPreview, String> },
    CommitDetails { tab: u64, sha: String, result: Result<gitcraft_core::git::Commit, String> },
    RangeFiles { tab: u64, request: u64, key: (String, String), result: Result<Vec<gitcraft_core::git::FileChange>, String> },
    Stats { tab: u64, stats: Vec<gitcraft_core::files::Stats> },
    Side { tab: u64, side: Box<left::SideData> },
    Locks { tab: u64, result: Result<Vec<gitcraft_core::manage::LfsLock>, String> },
    Plan { tab: u64, result: Result<rebase::RebasePlan, String> },
    QuickEdit { tab: u64, result: Result<Option<Action>, String> },
    Cloned { token: u64, dir: String, result: Result<String, String> },
    Initialized(u64, Result<gitcraft_core::manage::InitOutcome, String>),
    Mono { title: String, result: Result<String, String> },
    Job(Job),
    Tracked { request: u64, result: Result<Vec<String>, String> },
    Diff { tab: u64, key: String, generation: u64, versions: Box<gitcraft_core::files::FileVersions>, lines: Option<Vec<gitcraft_core::git::DiffLine>>, options: gitcraft_core::git::DiffOptions, editorconfig: Box<gitcraft_core::editorconfig::EditorConfig> },
    Saved { tab: u64, file: String, editor: u64, edits: u64, token: Option<String>, result: Result<(), String> },
    FileHistory { tab: u64, file: String, request: u64, result: Result<gitcraft_core::files::FileHistoryPage, String> },
    ConflictInfo { tab: u64, file: String, request: u64, info: Box<gitcraft_core::rewrite::ConflictInfo> },
    ConflictSaved { tab: u64, editor: u64, result: Result<String, String> },
    Ai { id: String, commit_tab: Option<u64>, result: Box<Result<ai::AiOutput, String>> },
    AiPreview { tab: u64, kind: u8, result: Result<(Option<u32>, Vec<String>), String> },
    Blame { tab: u64, key: (String, Option<String>, bool), request: u64, result: Result<Vec<gitcraft_core::files::BlameLine>, String> },
}

/// Where background threads leave [`Msg`]s; the window takes them each frame.
#[derive(Clone, Default)]
pub struct Inbox(std::sync::Arc<std::sync::Mutex<Vec<Msg>>>);

impl Inbox {
    pub fn send(&self, ok: bool, text: impl Into<String>) {
        self.post(Msg::Toast(ok, text.into()));
    }

    pub fn post(&self, msg: Msg) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push(msg);
    }

    fn take(&self) -> Vec<Msg> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// What the program was started with.
#[derive(Default)]
pub struct StartOptions {
    /// Draw a few frames, save the window as a PNG and quit.
    pub screenshot: Option<PathBuf>,
    /// The theme for this run only (picture-taking runs).
    pub theme: Option<String>,
    /// Repositories to open in tabs and clone links to offer.
    pub launch: Vec<gitcraft_core::session::LaunchIntent>,
    /// A repository window of its own (Open Repo in New Window): no saved tabs, no hand-off.
    pub new_window: bool,
    /// The running window's hand-off server, kept until GitCraft quits.
    pub primary: Option<Box<crate::instance::Primary>>,
    /// Picture-taking runs: which view to show (diff, inline, split, history, blame, palette).
    pub shot_view: Option<String>,
    /// The engine, when `main` started reading the first repository with it.
    pub engine: Option<Arc<Engine>>,
    /// The interface language for this run only, from `--language`.
    pub language: Option<gitcraft_l10n::Language>,
}

pub struct App {
    pub(crate) settings: Store,
    /// `--language`: the interface language for this run, whatever Preferences says.
    language_override: Option<gitcraft_l10n::Language>,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active: u64,
    /// Recently closed tabs, newest last, for Reopen Closed Tab.
    pub(crate) closed: Vec<Tab>,
    next_id: u64,
    pub(crate) toasts: Vec<Toast>,
    pub(crate) tab_drag: Option<tabs::Drag>,
    pub(crate) inbox: Inbox,
    screenshot: Option<PathBuf>,
    shot_view: Option<String>,
    shot_at: u64,
    shot_since: Instant,
    shot_wait: u64,
    pub(crate) screenshot_sent: bool,
    frames: u64,
    movable: Option<bool>,
    /// Where the tabs bar ends, so Preferences start below it.
    below_tabs: f32,
    pub(crate) ctx: egui::Context,
    pub(crate) engine: Arc<Engine>,
    pub(crate) repos: HashMap<u64, repo::RepoTab>,
    pub(crate) dialog: Option<dialogs::Dialog>,
    pub(crate) pickers: craft_dialogs::Dialogs<dialogs::Pick>,
    /// What the status bar says is running.
    pub(crate) busy: Option<String>,
    sample_loading: bool,
    guided_demo: Option<(String, gitcraft_core::sample::GuidedWorkflow)>,
    pub(crate) jobs: Vec<Job>,
    pub(crate) drafts: HashMap<String, repo::Draft>,
    /// Drafts to set once the action that asked for them is queued.
    pub(crate) pending_drafts: Vec<(String, repo::Draft)>,
    /// What waits for the saves chosen in the unsaved-changes prompt.
    pub(crate) leaving: Option<guard::Leaving>,
    /// The window was asked to close while another dialog was open.
    pub(crate) close_pending: bool,
    /// Discard was chosen for a close or restart: unsaved text no longer holds it up.
    pub(crate) discarding: bool,
    /// The benchmark probe (`GITCRAFT_BENCH`).
    bench: Option<bench::Bench>,
    pub(crate) notices: Vec<Notice>,
    /// The left panel shown over an open file until the file closes.
    pub(crate) left_peek: bool,
    pub(crate) focus_left_filter: std::cell::Cell<bool>,
    /// Cached diffs, by tab and file.
    pub(crate) diffs: HashMap<(u64, String), diff::DiffCache>,
    shown_tab: u64,
    pub(crate) palette: Option<keys::Palette>,
    pub(crate) palette_files: Option<Vec<String>>,
    /// Counts palette openings, so a file list for an earlier one is dropped.
    pub(crate) palette_request: u64,
    /// The bulk pull or fetch running in Repository Management (its number and the count
    /// shown), and how many have been started.
    pub(crate) bulk: Option<(u64, usize)>,
    pub(crate) bulk_batch: u64,
    /// The bulk run's status-bar text, kept apart from the tabs' own so ending one never clears the other.
    pub(crate) bulk_message: Option<String>,
    /// Repository paths reserved by background fetch and bulk operations, including queued work.
    pub(crate) busy_repos: Vec<String>,
    /// Counts diff reads, so a read only fills the cache entry it was started for.
    pub(crate) diff_reads: u64,
    /// Counts file-history reads, so a page is added only by the latest read.
    pub(crate) history_reads: u64,
    pub(crate) shortcuts: Option<keys::ShortcutsUi>,
    /// The command whose new keys are being recorded.
    pub(crate) recording: Option<String>,
    /// Focus the commit summary of this tab next frame.
    pub(crate) focus_summary: Option<u64>,
    pub(crate) ai_requests: u64,
    /// AI requests in flight (their read ids, for Stop AI).
    pub(crate) ai_reads: Vec<String>,
    pending_commit_ai: std::collections::VecDeque<ai::PendingCommitMessage>,
    pub(crate) ai_label: Option<String>,
    /// The last few AI explanations (what was explained, title, text), newest first.
    pub(crate) explanations: std::collections::VecDeque<(String, String, String)>,
    /// Recompose with AI is waiting for its soft reset in this tab, to compose the changes after it.
    pub(crate) recompose_pending: Option<(u64, gitcraft_core::actions::RecomposeSource)>,
    /// The pull request being started stacks on another: its tab, branch and the note the form shows.
    pub(crate) pr_stack: Option<(u64, String, String)>,
    /// The preferences revision the backend last heard about.
    pub(crate) synced: u64,
    pub(crate) prefs: Option<prefs_ui::PrefsUi>,
    pub(crate) prefs_data: prefs_ui::PrefsData,
    vs_themes: vs_themes::Catalog,
    editor_samples: Vec<gitcraft_core::external::EditorSample>,
    pub(crate) terminals: gitcraft_core::terminal::Terminals,
    pub(crate) term_panels: HashMap<u64, terminal::Panel>,
    pub(crate) term_pending: terminal::Pending,
    pub(crate) term_exits: Arc<std::sync::Mutex<Vec<u32>>>,
    pub(crate) hosted: HashMap<u64, hosting::Hosted>,
    open_pr_queries: hosting::OpenPrQueries,
    pub(crate) launchpad: hosting::Launchpad,
    /// Counts the Launchpad resets, so a page requested before one is dropped.
    pub(crate) launchpad_generation: u64,
    /// What each open workspace tab is showing: search, filter and cached status reads.
    workspace_ui: HashMap<String, workspace::WorkspaceUi>,
    /// Counts each workspace's edits, so a slow clone cannot apply after a newer change.
    workspace_revision: HashMap<String, u64>,
    /// The Workspaces tab's search, new-workspace form and pending deletion.
    workspaces_page: workspaces::PageUi,
    /// The hosting repositories being chosen for a workspace, while that dialog is open.
    hosted_picker: Option<workspace::HostedPicker>,
    /// Repositories last listed by each hosting account, shown at once the next time.
    hosted_cache: HashMap<String, Vec<gitcraft_core::hosting_api::HostedRepo>>,
    /// The latest hosted-picker request, so an older reply cannot replace its cache.
    hosted_request: u64,
    /// A Start a Pull Request dialog waiting for AI text: tab, branch, target.
    /// The pull request form waiting for its AI text: the tab, branch, target, draft choice and the request's id.
    pub(crate) pr_waiting: Option<(u64, String, String, bool, u64)>,
    primary: Option<Box<crate::instance::Primary>>,
    /// Clone links waiting for the dialog in front to close.
    pending_clones: Vec<String>,
    pub(crate) update: crate::app::updater::UpdateState,
    fetching: bool,
    fetch_warned: std::collections::HashSet<String>,
    /// Whether the window had the focus on the last frame, and when it last got it back, with the
    /// tab that was in front then.
    window_focused: bool,
    focus_regained: Option<(std::time::Instant, u64)>,
}

/// The folder a dropped path points at: itself when it is a folder, its parent when it is a file.
fn dropped_folder(path: &Path) -> Option<PathBuf> {
    if path.is_dir() {
        Some(path.to_path_buf())
    } else if path.is_file() {
        path.parent().map(Path::to_path_buf)
    } else {
        None
    }
}

/// Temporary flag set while files are dragged over the terminal screen, where a drop types
/// their paths instead of opening a repository.
pub(super) fn terminal_drop_target_id() -> egui::Id {
    egui::Id::unique("gitcraft_terminal_drop_target")
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The interface language a Preferences value names: a language code, or "system" for the
/// first of the system's preferred languages GitCraft offers. Anything else is English.
pub(crate) fn chosen_language(setting: &str) -> gitcraft_l10n::Language {
    use gitcraft_l10n::Language;
    match setting {
        "system" => system_language::preferred().iter().find_map(|tag| Language::for_tag(tag)).unwrap_or(Language::English),
        code => Language::from_code(code).unwrap_or(Language::English),
    }
}
const DEFAULT_AUTO_FETCH_MINUTES: f64 = 1.0;
/// When the window comes back to the front, the open repository is fetched if its last fetch is
/// older than this (and auto-fetch is on): something may have changed on the remote while the
/// person was elsewhere, such as a pull request merged in the browser.
const FOCUS_FETCH_AFTER: Duration = Duration::from_secs(15);
/// How long after the window came back to the front its repository may be fetched for that reason.
const FOCUS_FETCH_WINDOW: Duration = Duration::from_secs(5);

impl App {
    /// Show the interface in the language Preferences names, from the next frame, once it
    /// changes. Fonts follow it, since the language decides which CJK forms are drawn.
    fn follow_language(&mut self, ctx: &egui::Context) {
        let wanted = self.language_override.unwrap_or_else(|| chosen_language(&self.settings.string("language", "en")));
        if wanted != gitcraft_l10n::language() {
            gitcraft_l10n::set_language(wanted);
            fonts::install(ctx, wanted.code());
            // Repository tabs show folder or custom names; the others are named by GitCraft.
            for tab in &mut self.tabs {
                let title = match tab.kind {
                    TabKind::Start => tr!("app-new-tab"),
                    TabKind::Launchpad => tr!("app-launchpad"),
                    TabKind::Workspaces => tr!("workspaces-workspaces"),
                    TabKind::Repo(_) => continue,
                };
                tab.title = title.into();
            }
            ctx.request_repaint();
        }
    }

    pub fn new(cc: &eframe::CreationContext<'_>, opts: StartOptions, settings: Store) -> App {
        bench::mark("app");
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let language = opts.language.unwrap_or_else(|| chosen_language(&settings.string("language", "en")));
        gitcraft_l10n::set_language(language);
        fonts::install(&cc.egui_ctx, language.code());
        let engine = opts.engine.clone().unwrap_or_default();
        let ctx = cc.egui_ctx.clone();
        let mut app = App {
            settings,
            language_override: opts.language,
            tabs: Vec::new(),
            active: 0,
            closed: Vec::new(),
            next_id: 1,
            toasts: Vec::new(),
            tab_drag: None,
            inbox: Inbox::default(),
            screenshot: opts.screenshot,
            shot_view: opts.shot_view,
            shot_at: 0,
            shot_since: Instant::now(),
            shot_wait: 40,
            screenshot_sent: false,
            frames: 0,
            movable: None,
            below_tabs: 0.0,
            ctx: ctx.clone(),
            engine: engine.clone(),
            repos: HashMap::new(),
            dialog: None,
            pickers: craft_dialogs::Dialogs::new(Arc::new({
                let ctx = ctx.clone();
                move || ctx.request_repaint()
            })),
            busy: None,
            sample_loading: false,
            guided_demo: None,
            jobs: Vec::new(),
            drafts: HashMap::new(),
            pending_drafts: Vec::new(),
            leaving: None,
            close_pending: false,
            discarding: false,
            bench: bench::Bench::from_env(),
            notices: Vec::new(),
            left_peek: false,
            focus_left_filter: std::cell::Cell::new(false),
            diffs: HashMap::new(),
            shown_tab: 0,
            palette: None,
            palette_files: None,
            palette_request: 0,
            bulk: None,
            bulk_batch: 0,
            bulk_message: None,
            busy_repos: Vec::new(),
            diff_reads: 0,
            history_reads: 0,
            shortcuts: None,
            recording: None,
            focus_summary: None,
            ai_requests: 0,
            ai_reads: Vec::new(),
            pending_commit_ai: Default::default(),
            ai_label: None,
            explanations: Default::default(),
            recompose_pending: None,
            pr_stack: None,
            synced: 0,
            prefs: None,
            prefs_data: Default::default(),
            vs_themes: Default::default(),
            editor_samples: Vec::new(),
            terminals: Default::default(),
            term_panels: HashMap::new(),
            term_pending: Default::default(),
            term_exits: Default::default(),
            hosted: HashMap::new(),
            open_pr_queries: hosting::OpenPrQueries::default(),
            launchpad: Default::default(),
            launchpad_generation: 0,
            workspace_ui: HashMap::new(),
            workspace_revision: HashMap::new(),
            workspaces_page: Default::default(),
            hosted_picker: None,
            hosted_cache: HashMap::new(),
            hosted_request: 0,
            pr_waiting: None,
            primary: None,
            pending_clones: Vec::new(),
            update: Default::default(),
            fetching: false,
            fetch_warned: Default::default(),
            window_focused: true,
            focus_regained: None,
        };
        app.drafts = app.settings.get_root("drafts").unwrap_or_default();
        // Long jobs report progress to the status bar.
        let inbox = app.inbox.clone();
        let wake = ctx.clone();
        engine.jobs.set_listener(Arc::new(move |id: &str, text: &str, percent: Option<u32>| {
            inbox.post(Msg::Job(Job { id: id.to_owned(), text: text.to_owned(), percent }));
            wake.request_repaint();
        }));
        let choice = opts.theme.unwrap_or_else(|| app.settings.theme());
        theme::choose(theme::Theme::from_id(&choice), &cc.egui_ctx);
        app.sync_vs_theme();
        cc.egui_ctx.set_zoom_factor(app.settings.zoom());
        // The zoom keys are commands of their own, so they step through the zoom levels and are saved.
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        if let Some(warning) = app.settings.warning.take() {
            app.toast(false, warning);
        }

        let (saved, active) = app.settings.tabs();
        let saved = if app.settings.flag("rememberTabs", true) && !opts.new_window { saved } else { Vec::new() };
        if opts.new_window {
            app.settings.shares_tabs = false;
        }
        for path in saved {
            let tab = app.repo_tab(path);
            app.tabs.push(tab);
        }
        if let Some(tab) = app.tabs.get(active.min(app.tabs.len().saturating_sub(1))) {
            app.active = tab.id;
        }
        app.primary = opts.primary;
        crate::instance::attach(&cc.egui_ctx);
        #[cfg(target_os = "macos")]
        if app.screenshot.is_none() {
            crate::macos::register_services();
        }
        app.launch(opts.launch);
        if app.tabs.is_empty() {
            app.new_tab();
        }
        if app.screenshot.is_none() {
            let git = app.settings.string("gitPath", "");
            app.spawn(move || {
                let r = gitcraft_core::git::check_version(&git);
                gitcraft_core::hosting::sync_git_credentials();
                Msg::Apply(Box::new(move |app: &mut App| {
                    if let Err(e) = r {
                        app.toast(false, e);
                    }
                }))
            });
        }
        app
    }

    /// Open what a launch asked for: repositories as tabs, clone links in the Clone dialog.
    pub(crate) fn launch(&mut self, intents: Vec<gitcraft_core::session::LaunchIntent>) {
        use gitcraft_core::session::LaunchIntent;
        for intent in intents {
            match intent {
                LaunchIntent::Repository { path } => self.open_repo(&path),
                LaunchIntent::Clone { url } => self.pending_clones.push(url),
            }
        }
    }

    /// Open dropped folders or files: each one that is (or is inside) a Git repository opens
    /// that repository, as File > Open Repo does. On the Workspaces tab, the repository is added
    /// to the selected workspace instead. A file is looked up from its parent folder. A terminal
    /// drop has already cleared its paths to type them into the shell instead.
    fn open_dropped_repositories(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect()
        });
        if dropped.is_empty() {
            return;
        }
        let folders: Vec<PathBuf> = dropped.into_iter().filter_map(|path| dropped_folder(&path)).collect();
        let mut valid = Vec::new();
        for folder in folders {
            if folder.to_str().is_none() {
                self.toast(false, tr!("panels-this-path-contains-bytes-outside-utf"));
                continue;
            }
            valid.push(folder);
        }
        let folders = valid;
        if folders.is_empty() {
            return;
        }
        let workspace = self.active_tab()
            .filter(|tab| tab.kind == TabKind::Workspaces)
            .and_then(|_| self.workspaces_page.selected.clone())
            .filter(|id| self.workspace_record(id).is_some());
        if let Some(workspace) = workspace {
            let profile = self.settings.profile_id();
            self.spawn(move || {
                let mut entries: Vec<gitcraft_core::workspace::WorkspaceRepo> = Vec::new();
                let mut failed = Vec::new();
                for folder in folders {
                    let Some(root) = gitcraft_core::git::repo_root(&folder) else {
                        failed.push(folder.to_string_lossy().into_owned());
                        continue;
                    };
                    let root = root.to_string_lossy().into_owned();
                    if entries.iter().any(|entry| same_folder(&entry.path, &root)) {
                        continue;
                    }
                    entries.push(gitcraft_core::workspace::entry(&root));
                }
                Msg::Apply(Box::new(move |app: &mut App| {
                    if app.settings.profile_id() != profile {
                        app.toast(false, tr!("workspaces-concurrent-edit"));
                        return;
                    }
                    app.workspace_dropped(&workspace, entries, failed);
                }))
            });
            return;
        }
        for folder in folders {
            let folder = folder.to_string_lossy().into_owned();
            self.open_repo_checked(&folder);
        }
    }

    fn due_fetches(&self, now: std::time::Instant, every: std::time::Duration) -> (Vec<(u64, String)>, Option<std::time::Duration>) {
        let mut next = None;
        let mut paths: Vec<(u64, String)> = Vec::new();
        for t in &self.tabs {
            if let (TabKind::Repo(p), Some(r)) = (&t.kind, self.repos.get(&t.id))
                && r.view.as_ref().is_some_and(|v| !v.data.remotes.is_empty()) && r.error.is_none()
            {
                let wait = r.last_fetch.map_or(std::time::Duration::ZERO, |last| every.saturating_sub(now.saturating_duration_since(last)));
                if !wait.is_zero() || self.repo_pull_busy(p) || self.busy.is_some() || !self.jobs.is_empty() {
                    let retry = wait.max(std::time::Duration::from_secs(1));
                    next = Some(next.map_or(retry, |delay: std::time::Duration| delay.min(retry)));
                } else if !paths.iter().any(|(_, other)| same_folder(other, p)) {
                    paths.push((t.id, p.clone()));
                }
            }
        }
        paths.sort_by_key(|(tab, _)| *tab != self.active);
        (paths, next)
    }

    /// Remember that the window had the focus (or not) on this frame. When it has just come back
    /// to the front, catch up with what changed meanwhile: the file lists now, the remote through
    /// the fetch `fetches_to_start` allows.
    fn note_focus(&mut self, focused: bool, now: std::time::Instant) -> bool {
        let regained = focused && !self.window_focused;
        if regained {
            self.focus_regained = Some((now, self.active));
        }
        self.window_focused = focused;
        regained
    }

    fn window_focus(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|input| input.focused);
        if self.note_focus(focused, std::time::Instant::now()) {
            self.refresh_status_after_focus(self.active);
        }
    }

    /// The repositories to fetch now: the ones due at the configured interval, and, just after
    /// the window came back to the front, the one that was open then if it was last fetched a
    /// while ago. Switching tabs afterwards does not make another one eligible.
    fn fetches_to_start(&self, now: std::time::Instant, every: Duration) -> (Vec<(u64, String)>, Option<Duration>) {
        let (mut paths, mut next) = self.due_fetches(now, every);
        let open = self.focus_regained
            .map(|(at, tab)| (FOCUS_FETCH_WINDOW.saturating_sub(now.saturating_duration_since(at)), tab))
            .filter(|(left, _)| !left.is_zero());
        if let Some((left, front)) = open {
            let (soon, wait) = self.due_fetches(now, every.min(FOCUS_FETCH_AFTER));
            // A repository that becomes due while the window is open needs a frame then: with no
            // input or animation nothing else would draw one before the window closes.
            if let Some(wait) = wait.filter(|wait| *wait < left) {
                next = Some(next.map_or(wait, |other| other.min(wait)));
            }
            for (tab, path) in soon {
                if tab == front && !paths.iter().any(|(_, other)| same_folder(other, &path)) {
                    paths.push((tab, path));
                }
            }
            paths.sort_by_key(|(tab, _)| *tab != self.active);
        }
        (paths, next)
    }

    fn group_fetches(&self, paths: &[(u64, String)]) -> Vec<Vec<String>> {
        let mut groups: Vec<Vec<String>> = Vec::new();
        let mut by_repository = HashMap::new();
        for (tab, path) in paths {
            let key = self.repo(*tab).and_then(|repo| repo.view.as_ref())
                .and_then(|view| view.data.worktrees.first()).map_or(path, |worktree| &worktree.path);
            let index = *by_repository.entry(key.as_str()).or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
            groups[index].push(path.clone());
        }
        groups
    }

    fn auto_fetch_interval(&self) -> Duration {
        let minutes = self.settings.num("autoFetchMin", DEFAULT_AUTO_FETCH_MINUTES).clamp(0.0, 60.0) as u64;
        Duration::from_secs(minutes * 60)
    }

    /// Fetch each open repository when it first loads and later at its configured interval.
    /// Only one batch runs at a time, and busy repositories keep their original due time.
    fn auto_fetch(&mut self, ctx: &egui::Context) {
        let every = self.auto_fetch_interval();
        if every.is_zero() || self.screenshot.is_some() || self.fetching {
            return;
        }
        let (paths, next) = self.fetches_to_start(std::time::Instant::now(), every);
        if let Some(next) = next {
            ctx.request_repaint_after(next);
        }
        if paths.is_empty() {
            return;
        }
        self.fetching = true;
        self.busy_repos.extend(paths.iter().map(|(_, p)| p.clone()));
        let groups = self.group_fetches(&paths);
        let prune = self.settings.flag("autoPrune", false);
        let engine = self.engine.clone();
        let inbox = self.inbox.clone();
        let repaint = ctx.clone();
        self.spawn(move || {
            for group in groups {
                // Linked worktrees normally share remote config and refs. Keep separate
                // fetches when Git enables worktree-specific config.
                let batches = if group.len() > 1 && {
                    let config = gitcraft_core::git::run(std::path::Path::new(&group[0]), &[
                        "config", "--bool", "--default", "false", "--get", "extensions.worktreeConfig",
                    ]);
                    !config.ok || config.stdout.trim() != "false"
                } {
                    group.into_iter().map(|path| vec![path]).collect()
                } else {
                    vec![group]
                };
                for paths in batches {
                    let result = engine.auto_fetch(std::path::Path::new(&paths[0]), prune);
                    let finished = std::time::Instant::now();
                    inbox.post(Msg::Apply(Box::new(move |app: &mut App| app.auto_fetch_done(paths, finished, result))));
                    repaint.request_repaint();
                }
            }
            Msg::Apply(Box::new(|app: &mut App| app.fetching = false))
        });
    }

    fn auto_fetch_done(&mut self, paths: Vec<String>, finished: std::time::Instant, result: gitcraft_core::actions::AutoFetchResult) {
        let mut refresh = Vec::new();
        let mut found_worktrees = false;
        let mut warn = false;
        for path in paths {
            self.finish_busy_repo(&path);
            if let Some(tab) = self.tab_of(&path)
                && let Some(repo) = self.repo_mut(tab)
            {
                repo.last_fetch = Some(finished);
                repo.fetch_history.record(None, result.error.is_none());
                if result.refs_changed {
                    if !found_worktrees && let Some(view) = &repo.view {
                        refresh.extend(view.data.worktrees.iter().map(|worktree| worktree.path.clone()));
                        found_worktrees = !view.data.worktrees.is_empty();
                    }
                    refresh.push(path.clone());
                    self.invalidate_open_prs(tab);
                }
            }
            if result.error.is_some() {
                warn |= self.fetch_warned.insert(path);
            } else {
                self.fetch_warned.remove(&path);
            }
        }
        // Every linked tab reads the shared refs. Background tabs defer their graph read
        // until activated. Unchanged fetches never request a history reload here.
        let tabs: std::collections::HashSet<_> = refresh.iter().filter_map(|path| self.tab_of(path)).collect();
        for tab in tabs {
            if let Some(path) = self.repo(tab).map(|repo| repo.path.clone()) {
                self.changed(&path, true);
            }
        }
        if warn && let Some(error) = result.error {
            self.toast_category(error, NoticeCategory::Git);
        }
    }

    fn repo_pull_busy(&self, path: &str) -> bool {
        repo::pull_busy(false, &self.busy_repos, path)
    }

    fn finish_busy_repo(&mut self, path: &str) {
        if let Some(i) = self.busy_repos.iter().position(|p| same_folder(p, path)) {
            self.busy_repos.remove(i);
        }
    }

    fn take_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn repo_tab(&mut self, path: String) -> Tab {
        let title = self.settings.alias(&path).unwrap_or_else(|| folder_name(&path));
        let id = self.take_id();
        self.ensure_repo(id, &path);
        Tab { id, kind: TabKind::Repo(path), title }
    }

    /// Bring a tab to the front.
    pub(crate) fn activate(&mut self, id: u64) {
        if let Some(tab) = self.tabs.iter().find(|t| t.id == id) {
            self.active = id;
            if tab.kind == TabKind::Workspaces {
                self.refresh_workspace_views();
            }
            self.remember_tabs();
        }
    }

    pub(crate) fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active)
    }

    pub(crate) fn new_tab(&mut self) {
        let tab = Tab { id: self.take_id(), kind: TabKind::Start, title: tr!("app-new-tab").into() };
        self.active = tab.id;
        self.tabs.push(tab);
        self.remember_tabs();
    }

    pub(crate) fn open_launchpad(&mut self) {
        if let Some(tab) = self.tabs.iter().find(|t| t.kind == TabKind::Launchpad) {
            self.active = tab.id;
            return;
        }
        let tab = Tab { id: self.take_id(), kind: TabKind::Launchpad, title: tr!("app-launchpad").into() };
        self.active = tab.id;
        self.tabs.push(tab);
    }

    /// Show the repository at `path`: its tab when one is open, otherwise in place of the start
    /// screen in front, otherwise in a new tab.
    pub(crate) fn open_repo(&mut self, path: &str) {
        // A folder already known under another spelling (a `\\?\` path on Windows, a trailing
        // separator) keeps the name its settings, drafts and aliases are stored under.
        let known = self.tabs.iter().filter_map(|t| t.path().map(str::to_owned)).chain(self.settings.recents()).find(|p| same_folder(p, path));
        let path = known.as_deref().unwrap_or(path);
        let mut recents = self.settings.recents();
        recents.retain(|r| !same_folder(r, path));
        recents.insert(0, path.to_owned());
        recents.truncate(20);
        self.settings.set("recents", recents);
        if let Some(tab) = self.tabs.iter().find(|t| t.path().is_some_and(|p| same_folder(p, path))) {
            self.active = tab.id;
            return self.remember_tabs();
        }
        let tab = self.repo_tab(path.to_owned());
        let id = tab.id;
        let active = self.active;
        match self.tabs.iter_mut().find(|t| t.id == active && t.kind == TabKind::Start) {
            Some(start) => *start = tab,
            None => self.tabs.push(tab),
        }
        self.active = id;
        self.remember_tabs();
    }

    /// The tab for `path`, opened in the background if it isn't open yet.
    pub(crate) fn repo_tab_id(&mut self, path: &str) -> u64 {
        if let Some(tab) = self.tabs.iter().find(|t| t.path().is_some_and(|p| same_folder(p, path))) {
            return tab.id;
        }
        let tab = self.repo_tab(path.to_owned());
        let id = tab.id;
        self.tabs.push(tab);
        self.remember_tabs();
        id
    }

    /// A missing repository was found at `path`: its tab shows that repository in the same place, without being
    /// counted as a closed tab. When the repository is already open in another tab, that tab is used instead.
    fn locate_tab(&mut self, tab: u64, path: &str) {
        let Some(at) = self.tabs.iter().position(|t| t.id == tab) else { return };
        let known = self.tabs.iter().filter_map(|t| t.path().map(str::to_owned)).chain(self.settings.recents()).find(|p| same_folder(p, path));
        let path = known.as_deref().unwrap_or(path).to_owned();
        let mut recents = self.settings.recents();
        recents.retain(|r| !same_folder(r, &path));
        recents.insert(0, path.clone());
        recents.truncate(20);
        self.settings.set("recents", recents);
        let existing = self.tabs.iter().find(|t| t.id != tab && t.path().is_some_and(|p| same_folder(p, &path))).map(|t| t.id);
        if let Some(path) = self.tabs[at].path() { self.engine.jobs.close_tab(std::path::Path::new(path)); }
        let replacement = existing.is_none().then(|| self.repo_tab(path.clone()));
        let old = match replacement {
            Some(new) => {
                if self.active == tab {
                    self.active = new.id;
                }
                std::mem::replace(&mut self.tabs[at], new)
            }
            None => {
                let old = self.tabs.remove(at);
                if self.active == tab {
                    self.active = existing.unwrap_or(0);
                }
                old
            }
        };
        if let Some(mut r) = self.repos.remove(&old.id) {
            r.cancel_reads();
        }
        if let Some(panel) = self.term_panels.remove(&old.id) {
            for s in panel.sessions {
                if let Some(t) = s.id {
                    self.terminals.close("main", t);
                }
            }
        }
        self.diffs.retain(|k, _| k.0 != old.id);
        self.remember_tabs();
    }

    pub(crate) fn close_tab(&mut self, id: u64) {
        self.close_tabs(vec![id]);
    }

    /// Close tabs, asking first when one has unsaved editor text.
    pub(crate) fn close_tabs(&mut self, ids: Vec<u64>) {
        if self.ask_unsaved(ids.clone(), true, Box::new({
            let ids = ids.clone();
            move |app: &mut App| app.close_tabs(ids)
        })) {
            return;
        }
        for id in ids {
            self.close_tab_now(id);
        }
    }

    fn close_tab_now(&mut self, id: u64) {
        let Some(at) = self.tabs.iter().position(|t| t.id == id) else { return };
        let tab = self.tabs.remove(at);
        if let Some(path) = tab.path() { self.engine.jobs.close_tab(std::path::Path::new(path)); }
        if let Some(mut r) = self.repos.remove(&id) {
            r.cancel_reads();
        }
        if let Some(panel) = self.term_panels.remove(&id) {
            for s in panel.sessions {
                if let Some(t) = s.id {
                    self.terminals.close("main", t);
                }
            }
        }
        self.diffs.retain(|k, _| k.0 != id);
        if tab.kind != TabKind::Launchpad {
            self.closed.push(tab);
            if self.closed.len() > 20 {
                self.closed.remove(0);
            }
        }
        if self.active == id {
            let next = self.tabs.get(at).or_else(|| self.tabs.get(at.wrapping_sub(1))).or(self.tabs.last());
            let next_workspaces = next.is_some_and(|tab| tab.kind == TabKind::Workspaces);
            self.active = next.map_or(0, |t| t.id);
            if next_workspaces {
                self.refresh_workspace_views();
            }
        }
        if self.tabs.iter().all(|t| t.kind == TabKind::Launchpad) {
            self.new_tab();
        }
        self.remember_tabs();
    }

    pub(crate) fn reopen_tab(&mut self) {
        if let Some(id) = self.closed.last().map(|tab| tab.id) {
            self.reopen_closed_tab(id);
        }
    }

    fn reopen_closed_tab(&mut self, id: u64) {
        let Some(index) = self.closed.iter().position(|tab| tab.id == id) else { return };
        let mut tab = self.closed.remove(index);
        // A repository opened again since its tab was closed: go to that tab, so one folder
        // never has two tabs (file changes refresh only one of them).
        if let Some(path) = tab.path()
            && let Some(open) = self.tabs.iter().find(|t| t.path().is_some_and(|p| same_folder(p, path)))
        {
            self.activate(open.id);
            return;
        }
        if tab.kind == TabKind::Workspaces
            && let Some(open) = self.tabs.iter().find(|open| open.kind == TabKind::Workspaces)
        {
            self.activate(open.id);
            return;
        }
        if let Some(path) = tab.path().map(str::to_owned) {
            tab = self.repo_tab(path);
        } else {
            tab.id = self.take_id();
        }
        self.active = tab.id;
        self.tabs.push(tab);
        if self.active_tab().is_some_and(|tab| tab.kind == TabKind::Workspaces) {
            self.refresh_workspace_views();
        }
        self.remember_tabs();
    }

    /// Move a tab `by` places among the tabs shown in the strip.
    pub(crate) fn shift_tab(&mut self, id: u64, by: isize) {
        // The Launchpad tab isn't in the strip, so it is no neighbour to swap with.
        let shown: Vec<usize> = self.tabs.iter().enumerate().filter(|(_, t)| t.kind != TabKind::Launchpad).map(|(i, _)| i).collect();
        let Some(at) = shown.iter().position(|&i| self.tabs[i].id == id) else { return };
        let to = at as isize + by;
        if to >= 0 && (to as usize) < shown.len() {
            self.tabs.swap(shown[at], shown[to as usize]);
            self.remember_tabs();
        }
    }

    /// Note the repository tabs and the one in front, for the next start.
    pub(crate) fn remember_tabs(&mut self) {
        let repos: Vec<&Tab> = self.tabs.iter().filter(|t| t.path().is_some()).collect();
        let active = repos.iter().position(|t| t.id == self.active).unwrap_or(0);
        let paths = repos.iter().filter_map(|t| t.path().map(str::to_owned)).collect();
        self.settings.set_tabs(paths, active);
    }

    pub(crate) fn toast(&mut self, ok: bool, text: impl Into<String>) {
        self.toast_with_context(ok, text, None);
    }

    pub(super) fn toast_category(&mut self, text: impl Into<String>, category: NoticeCategory) {
        let text = text.into();
        self.notify(&text, None, None, category);
        self.push_toast(false, text);
    }

    fn toast_with_context(&mut self, ok: bool, text: impl Into<String>, context: Option<(u64, &'static str)>) {
        let text = text.into();
        if !ok {
            let repository = context.and_then(|(tab, _)| self.tabs.iter().find(|t| t.id == tab))
                .and_then(|t| t.path().map(|path| (path.to_owned(), t.title.clone())));
            let category = if context.is_some() { NoticeCategory::Git } else { NoticeCategory::Other };
            self.notify(&text, repository, context.map(|(_, operation)| operation), category);
        }
        self.push_toast(ok, text);
    }

    fn push_toast(&mut self, ok: bool, text: String) {
        self.toasts.push(Toast { ok, text, until: Instant::now() + Duration::from_secs(if ok { 4 } else { 8 }) });
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
    }

    /// The zoom steps, smallest first, for the lists that offer them.
    pub(crate) fn zoom_steps() -> Vec<f32> {
        let mut steps = ZOOM_FACTORS.to_vec();
        steps.sort_by(f32::total_cmp);
        steps
    }

    /// Whether `zoom` is the step `step`, allowing for the rounding of a saved value.
    pub(crate) fn is_zoom(zoom: f32, step: f32) -> bool {
        (zoom - step).abs() < 0.001
    }

    /// A zoom factor as a percentage: "125%".
    pub(crate) fn zoom_label(zoom: f32) -> String {
        tr!("app-zoom-percent", percent = (zoom * 100.0).round() as i64)
    }

    pub(crate) fn set_zoom(&mut self, ctx: &egui::Context, zoom: f32) {
        ctx.set_zoom_factor(zoom);
        self.settings.set("zoom", zoom);
    }

    /// One step larger (`up`) or smaller through the zoom steps.
    pub(crate) fn step_zoom(&mut self, ctx: &egui::Context, up: bool) {
        let now = self.settings.zoom();
        let next = if up {
            ZOOM_FACTORS.iter().copied().filter(|z| *z > now + 0.001).fold(None, |m: Option<f32>, z| Some(m.map_or(z, |m| m.min(z))))
        } else {
            ZOOM_FACTORS.iter().copied().filter(|z| *z < now - 0.001).fold(None, |m: Option<f32>, z| Some(m.map_or(z, |m| m.max(z))))
        };
        if let Some(zoom) = next {
            self.set_zoom(ctx, zoom);
        }
    }

    fn drive_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else { return };
        if self.screenshot_sent {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(16));
        // Reserve a little time for rendering and bound the wait for each load in wall time.
        let timeout = Duration::from_secs(8);
        let reading = self.repos.values().any(|r| r.loading || r.page_loading || (r.view.is_none() && r.error.is_none()) || r.running.is_some());
        if self.frames < 30 || (reading && self.shot_since.elapsed() < timeout) {
            return;
        }
        if let Some(view) = self.shot_view.take() {
            self.show_for_picture(&view);
            self.shot_at = self.frames;
            self.shot_since = Instant::now();
            return;
        }
        let busy = self.diffs.values().any(|d| matches!(d.versions, Some(repo::Loaded::Loading)) || d.comparing.is_some())
            || self.repos.values().any(|r| r.history_ui.loading || matches!(r.conflict_ui.info, Some(repo::Loaded::Loading)));
        if self.shot_at > 0 && (self.frames < self.shot_at + self.shot_wait || (busy && self.shot_since.elapsed() < timeout)) {
            return;
        }
        self.screenshot_sent = true;
        let target = ctx.clone();
        ctx.request_screenshot(move |image| {
            let [w, h] = image.size;
            let mut rgba = Vec::with_capacity(w * h * 4);
            for c in &image.pixels {
                rgba.extend_from_slice(&c.to_srgba_unmultiplied());
            }
            match save_png(&path, w as u32, h as u32, &rgba) {
                Ok(()) => println!("Saved window picture to {}", path.display()),
                Err(e) => eprintln!("Could not save the window picture: {e}"),
            }
            target.send_viewport_cmd(egui::ViewportCommand::Close);
            target.request_repaint();
        });
    }
}

impl eframe::App for App {
    /// Pictures are taken without a mouse pointer, so no hover shows in them.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if let Some(b) = self.bench.as_mut() {
            b.input(_ctx, raw_input);
        }
        if self.screenshot.is_some() {
            raw_input.events.retain(|e| !matches!(e, egui::Event::PointerMoved(_) | egui::Event::PointerButton { .. }));
            raw_input.events.push(egui::Event::PointerGone);
        }
    }

    fn on_exit(&mut self) {
        if let Some(p) = self.primary.as_mut() {
            p.shutdown();
        }
        self.terminals.close_all();
        gitcraft_core::process_tree::shutdown();
        if let Err(e) = self.settings.flush() {
            eprintln!("Could not save preferences: {e}");
        }
        // Picture-taking runs leave the saved window geometry alone.
        if self.screenshot.is_none() {
            placement::save();
        }
    }

    /// Closing the window quits the way the system expects.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(windows)]
        if self.screenshot.is_none() {
            placement::position_window(ctx, _frame);
        }
        self.guard_close(ctx);
        craft_quit::on_close_request(ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if frame::rounded() { [0.0; 4] } else { theme::p().app.to_normalized_gamma_f32() }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let built = Instant::now();
        if self.frames == 0 {
            bench::mark("first-frame");
        }
        self.frames += 1;
        theme::follow_system(&ctx);
        // UI Customization > Display author initials … instead of avatars.
        avatars::enable(!self.settings.flag("authorInitials", false));
        self.follow_language(&ctx);
        for msg in self.inbox.take() {
            self.handle(msg);
        }
        for (path, draft) in std::mem::take(&mut self.pending_drafts) {
            self.set_draft(&path, draft);
        }
        if self.active != self.shown_tab {
            self.shown_tab = self.active;
            self.left_peek = false;
        }
        self.take_picks();
        let arrived = crate::instance::take();
        if !arrived.is_empty() {
            self.launch(arrived);
        }
        if self.dialog.is_none()
            && let Some(url) = self.pending_clones.first().cloned()
        {
            self.pending_clones.remove(0);
            self.clone_dialog(&url);
        }
        self.sync_backend();
        self.pump_terminals();
        self.window_focus(&ctx);
        self.auto_fetch(&ctx);
        self.schedule_updates(&ctx);
        ctx.data_mut(|d| d.insert_temp(egui::Id::NULL.with("dialog_open"), self.dialog.is_some()));
        if self.shortcuts.is_none() {
            self.dispatch_keys(&ctx);
        }

        // The menus share the title bar (as in VS Code) unless the preference says otherwise; a
        // system-drawn frame or full screen has no title bar, so they keep their own row there.
        let merged = self.settings.flag("menusInTitleBar", true);
        let drawn = if merged {
            frame::title_bar(ui, "GitCraft", Some(&mut |ui, _| self.menu_row(ui)))
        } else {
            frame::title_bar(ui, "GitCraft", None)
        };
        if !merged || !drawn {
            self.menu_bar(ui);
        }
        self.tabs_bar(ui);
        // Preferences cover everything below the tabs: what they hide isn't drawn, so it can't
        // take focus or be reached by screen readers.
        ctx.data_mut(|d| d.insert_temp(terminal_drop_target_id(), false));
        if self.prefs.is_none() {
            self.status_bar(ui);
            self.screen(ui);
        }
        self.open_dropped_repositories(&ctx);
        self.draw_drop_hint(&ctx);
        self.draw_toasts(&ctx);
        self.draw_prefs(&ctx);
        self.draw_palette(&ctx);
        self.draw_shortcuts(&ctx);
        // After everything that can open another file or close one, before the prompt it asks.
        self.guard_unsaved_moves();
        self.show_pending_commit_ai();
        self.draw_dialog(&ctx);

        frame::window_edges(&ctx);
        frame::after_ui(&ctx, &mut self.movable);
        if self.screenshot.is_none() {
            placement::track(&ctx);
        }
        if let Err(e) = self.settings.save_when_due(&ctx) {
            self.toast(false, tr!("app-could-not-save-preferences", error = e));
        }
        // A backup restored while saving an edit is announced like one restored at startup.
        if let Some(warning) = self.settings.warning.take() {
            self.toast(false, warning);
        }
        // Another window changed the preferences: follow its theme and zoom here too.
        if self.settings.take_reloaded() {
            theme::choose(theme::Theme::from_id(&self.settings.theme()), &ctx);
            self.sync_vs_theme();
            ctx.set_zoom_factor(self.settings.zoom());
        }
        self.drive_screenshot(&ctx);
        if let Some(b) = self.bench.as_mut() {
            let has_graph = self.repos.get(&self.active).and_then(|r| r.view.as_ref()).is_some_and(|v| !v.data.commits.is_empty());
            b.frame(&ctx, has_graph, built, _frame.info().cpu_usage);
        }
        // Last, so a file dialog asked for anywhere this frame shows now, over this window.
        self.pickers.show_pending(Some(&*_frame));
    }
}

impl App {
    /// Picture-taking runs: open a view of the first repository tab.
    pub(crate) fn show_for_picture(&mut self, view: &str) {
        // The palette needs no repository: it shows over the Start tab too.
        if view == "palette" {
            self.open_palette(keys::Picker::Root);
            return;
        }
        let tab = self.active;
        let Some(r) = self.repo_mut(tab) else { return };
        let Some(v) = r.view.as_ref() else { return };
        use gitcraft_core::git::DiffSource;
        let file = v.data.status.unstaged.first().map(|f| (f.path.clone(), f.status == '?', DiffSource::Unstaged)).or_else(|| v.data.status.staged.first().map(|f| (f.path.clone(), false, DiffSource::Staged)));
        let commit = v.data.commits.iter().find(|c| c.parents.len() == 1).map(|c| c.sha.clone());
        match view {
            "agents" => {
                self.settings.set("leftView", "agents");
                self.shot_wait = 60;
            }
            "launchpad" => {
                self.open_launchpad();
                self.shot_wait = 60;
            }
            "diff" | "file" | "inline" | "split" => {
                if let Some((path, untracked, source)) = file {
                    let target = repo::DiffTarget { source, file: path, untracked, parent: None };
                    let key = diff::diff_key(&target, false);
                    if r.diff_ui.key != key {
                        r.diff_ui = diff::DiffUi { key, target: Some(target.clone()), editor: unique_id(), ..Default::default() };
                    }
                    r.diff_ui.file_view = view == "file";
                    r.ui.history = None;
                    r.ui.diff = Some(target);
                }
                let mode = if matches!(view, "diff" | "file") { "hunk" } else { view };
                self.settings.set("diffMode", mode);
            }
            "history" | "blame" => {
                let tracked = gitcraft_core::files::tracked_files(std::path::Path::new(&r.path)).ok().and_then(|f| f.into_iter().next());
                if let Some(f) = tracked {
                    r.ui.diff = None;
                    r.ui.history = Some(repo::HistoryTarget { file: f, mode: if view == "blame" { repo::HistoryMode::Blame } else { repo::HistoryMode::History }, start: None, sha: None });
                }
            }
            "commit" => {
                if let Some(sha) = commit {
                    r.ui.select(repo::Selection::Commit(sha));
                }
            }
            "prefs" => self.open_prefs(None),
            "terminal" => {
                self.settings.set("showTerminal", true);
                self.shot_wait = 150;
            }
            "integrations" => self.open_prefs(Some("integrations")),
            "ai" => self.open_prefs(Some("ai")),
            "conflict" => {
                if let Some(f) = v.data.status.unstaged.iter().find(|f| f.status == 'U') {
                    r.ui.conflict = Some(f.path.clone());
                }
            }
            "rebase" => {
                let base = v.data.commits.get(3).map(|c| c.sha.clone()).unwrap_or_else(|| "--root".into());
                let onto: String = base.chars().take(6).collect();
                self.open_rebase(tab, &base, &onto, false);
            }
            _ => {}
        }
    }

    fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Nothing => {}
            Msg::Apply(f) => f(self),
            Msg::Toast(ok, text) => self.toast(ok, text),
            Msg::Copy(text) => self.copy(&text),
            Msg::OpenRepo(path) => self.open_repo(&path),
            Msg::Located { tab, path } => self.locate_tab(tab, &path),
            Msg::Repo { tab, generation, result } => self.repo_loaded(tab, generation, *result),
            Msg::Page { tab, generation, request, result } => self.page_loaded(tab, generation, &request, *result),
            Msg::Status { tab, generation, result } => self.status_loaded(tab, generation, result),
            Msg::Changed { path, full } => self.changed(&path, full),
            Msg::Watching { tab, result } => self.watching(tab, result),
            Msg::Acted { tab, path, action, quiet, dialog_token, result } => {
                self.finish_busy_repo(&path);
                let pull_integrated = matches!(&result, DesktopActionResult::PullIntegrated(_))
                    || matches!((&*action, &result), (Action::Pull { .. } | Action::StashAndPull { .. }, DesktopActionResult::StashConflicts { .. }));
                let (result, removed_worktree, prompt_handled) = match result {
                    DesktopActionResult::Performed(result) | DesktopActionResult::PullIntegrated(result) => (result, false, false),
                    DesktopActionResult::PullReview { result, review } => {
                        let handled = if !quiet && let Action::Pull { mode, .. } = &*action
                            && self.repo(tab).is_some_and(|repo| same_folder(&repo.path, &path)) {
                            self.offer_stash_and_pull(tab, mode.clone(), review, false);
                            true
                        } else { false };
                        (result, false, handled)
                    }
                    DesktopActionResult::CheckoutReview { result, snapshot } => {
                        let handled = !quiet && self.checkout_changes_dialog(tab, &action, &result.message, Some(snapshot));
                        (result, false, handled)
                    }
                    DesktopActionResult::StashConflicts { result, recovery } => {
                        if let Some(repo) = self.repo_mut(tab).filter(|repo| same_folder(&repo.path, &path)) {
                            repo.stash_recovery = Some(recovery);
                        }
                        (result, false, false)
                    }
                    DesktopActionResult::Rebased { result, review } => {
                        if let Some(repo) = self.repo_mut(tab).filter(|repo| same_folder(&repo.path, &path)) {
                            repo.rebase_review = Some(review);
                        }
                        (result, false, false)
                    }
                    DesktopActionResult::WorktreeRemoved(result) => (result, true, false),
                    DesktopActionResult::PushRejected { result, review } => {
                        let menu = matches!(*action, Action::PushBranch { .. });
                        (result, false, !quiet && self.offer_rejected_push(tab, &path, review, menu))
                    }
                    DesktopActionResult::UpstreamMissing { result, offer } => {
                        (result, false, !quiet && self.offer_missing_upstream(tab, &path, offer))
                    }
                    DesktopActionResult::OpenWorktree { path, action } => {
                        self.checkout_opened_worktree(tab, &path);
                        if let Some(action) = action {
                            let dest = self.repo_tab_id(&path);
                            self.act_quiet(dest, action, quiet);
                        }
                        return;
                    }
                };
                if pull_integrated && self.repo(tab).is_some_and(|repo| same_folder(&repo.path, &path)) {
                    self.invalidate_open_prs(tab);
                }
                if matches!(*action, Action::LfsInstall | Action::LfsTrack { .. } | Action::LfsUntrack { .. })
                    && let Some(p) = self.prefs.as_mut()
                {
                    p.lfs = None;
                }
                // The submodule list in Preferences is read again only after the change is in place, so a frame drawn
                // meanwhile can't fill the cache with the old list.
                if matches!(*action, Action::SubmoduleAdd { .. } | Action::SubmoduleSetUrl { .. } | Action::SubmoduleUpdate { .. } | Action::AutoUpdateSubmodules | Action::SubmoduleRemove { .. })
                    && let Some(p) = self.prefs.as_mut()
                {
                    p.submodules = None;
                }
                // General > Delete ".orig" files after merging: the backups a merge tool left during this operation.
                if result.ok
                    && matches!(*action, Action::Merge { .. } | Action::MergeSquash { .. } | Action::Rebase { .. } | Action::CherryPick { .. } | Action::CherryPickMany { .. } | Action::InteractiveRebase { .. } | Action::Commit { .. } | Action::ContinueRebase | Action::SkipRebase | Action::SaveResolved { .. })
                    && self.settings.flag("deleteOrigAfterMerge", true)
                {
                    self.clean_orig_files(tab);
                }
                if matches!(*action, Action::Reset { .. }) {
                    self.recompose_reset_done(tab, result.ok);
                }
                // A merge, rebase or squash merge shows the working changes it leaves behind.
                if result.ok
                    && matches!(*action, Action::Merge { .. } | Action::MergeSquash { .. } | Action::Rebase { .. })
                    && let Some(r) = self.repo_mut(tab)
                {
                    r.ui.select(repo::Selection::Wip);
                }
                // Keep submodules up to date: after a pull, checkout or squash merge, by the repository's choice or the global one.
                if result.ok
                    && matches!(*action, Action::Pull { .. } | Action::Checkout { .. } | Action::CheckoutRemote { .. } | Action::Merge { .. } | Action::MergeSquash { .. } | Action::Rebase { .. })
                    && self.repo(tab).is_some_and(|repo| same_folder(&repo.path, &path))
                {
                    self.update_submodules_after(tab);
                }
                if let Action::Stash { message } | Action::StashTracked { message } |
                    Action::StashKeepIndex { message } | Action::StashUntracked { message } = &*action
                    && result.ok
                    && let Some(r) = self.repo_mut(tab)
                    && r.work.stash_message == *message
                {
                    // Newer text typed while the stash ran is kept.
                    r.work.stash_message.clear();
                }
                if let Some(repo) = self.repo_mut(tab) {
                    match &*action {
                        Action::Fetch | Action::AutoFetch { .. } => {
                            repo.fetch_history.record(None, result.ok);
                            if result.ok && matches!(*action, Action::Fetch) {
                                repo.last_fetch = Some(std::time::Instant::now());
                            }
                        }
                        Action::FetchRemote { remote } => repo.fetch_history.record(Some(remote), result.ok),
                        Action::Pull { mode, .. } if mode == "fetch" => repo.fetch_history.record(None, result.ok),
                        _ => {}
                    }
                }
                if let Action::MergeSquash { branch, into, .. } = &*action
                    && result.ok && gitcraft_l10n::mentions!(&result.message, "core-git-squashed-review-and-commit-the-staged", ref_name)
                {
                    self.squash_done(tab, branch, into.as_deref());
                }
                if let Action::TakeSide { paths, .. } = &*action
                    && result.ok
                {
                    self.take_side_done(tab, paths);
                }
                let worktree = (removed_worktree || matches!(*action, Action::WorktreeAdd { .. } | Action::WorktreeRemove { .. }) && result.ok).then(|| (*action).clone());
                self.acted(tab, *action, quiet, dialog_token, result, prompt_handled);
                if let Some(action) = worktree {
                    self.worktree_done(tab, &action);
                }
            }
            Msg::PatchPreview { tab, token, file, result } => self.show_patch_preview(tab, token, file, result),
            Msg::CommitFiles { tab, sha, files, signature } => {
                if let Some(r) = self.repo_mut(tab) {
                    r.signatures.insert(sha.clone(), signature);
                    r.commit_files.insert(sha, repo::Loaded::Ready(files));
                }
            }
            Msg::CommitDetails { tab, sha, result } => {
                if let Some(r) = self.repo_mut(tab) {
                    r.commit_details.insert(sha, match result {
                        Ok(c) => repo::Loaded::Ready(c),
                        Err(e) => repo::Loaded::Failed(e),
                    });
                }
            }
            Msg::RangeFiles { tab, request, key, result } => {
                if let Some(r) = self.repo_mut(tab)
                    // Only the read the entry still waits for: one evicted or asked again meanwhile is dropped.
                    && matches!(r.range_files.get(&key), Some(repo::Loaded::Loading))
                    && r.range_requests.get(&key) == Some(&request)
                {
                    r.range_requests.remove(&key);
                    r.range_files.insert(key, match result {
                        Ok(f) => repo::Loaded::Ready(f),
                        Err(e) => repo::Loaded::Failed(e),
                    });
                }
            }
            Msg::Stats { tab, stats } => {
                if let Some(r) = self.repo_mut(tab) {
                    for s in stats {
                        r.stats.insert(s.sha.clone(), s);
                    }
                }
            }
            Msg::Side { tab, side } => self.side_loaded(tab, *side),
            Msg::Locks { tab, result } => {
                if let Some(r) = self.repo_mut(tab) {
                    r.side.locks = Some(result);
                    r.side.locks_loading = false;
                }
            }
            Msg::Plan { tab, result } => self.plan_ready(tab, result),
            Msg::QuickEdit { tab, result } => self.quick_ready(tab, result),
            Msg::Cloned { token, dir, result } => self.cloned(token, dir, result),
            Msg::Initialized(token, result) => self.initialized(token, result),
            Msg::Mono { title, result } => match result {
                Ok(text) => self.dialog = Some(dialogs::Dialog::new(&title, dialogs::Body::Mono(text)).width(820.0).cancel_label(tr!("app-close"))),
                Err(e) => self.toast(false, e),
            },
            Msg::Job(job) => {
                self.engine.jobs.acknowledge(&job.id);
                job.update(&mut self.jobs);
            }
            Msg::Tracked { request, result } => self.tracked_loaded(request, result),
            Msg::Diff { tab, key, generation, versions, lines, options, editorconfig } => self.diff_loaded(tab, key, generation, *versions, lines, options, *editorconfig),
            Msg::Saved { tab, file, editor, edits, token, result } => self.saved(tab, file, editor, edits, token, result),
            Msg::FileHistory { tab, file, request, result } => self.history_loaded(tab, file, request, result),
            Msg::ConflictInfo { tab, file, request, info } => self.conflict_loaded(tab, file, request, *info),
            Msg::ConflictSaved { tab, editor, result } => self.conflict_saved(tab, editor, result),
            Msg::Ai { id, commit_tab, result } => self.ai_done(id, commit_tab, *result),
            Msg::AiPreview { tab, kind, result } => self.ai_preview(tab, kind, result),
            Msg::Blame { tab, key, request, result } => {
                if let Some(r) = self.repo_mut(tab)
                    && r.history_ui.blame_reads.get(&key) == Some(&request)
                {
                    r.history_ui.blame_reads.remove(&key);
                    r.history_ui.blame.insert(key, match result {
                        Ok(l) => repo::Loaded::Ready(l),
                        Err(e) => repo::Loaded::Failed(e),
                    });
                }
            }
        }
    }
}

/// Whether a dialog covers the window this frame.
pub fn dialog_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::NULL.with("dialog_open"))).unwrap_or(false)
}

/// A number never handed out before in this run: tells apart editors and reads whose own state
/// is reset when a view opens again.
pub fn unique_id() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The last part of a path, as a tab title.
pub fn folder_name(path: &str) -> String {
    // A backslash separates names only on Windows; elsewhere it can be part of a folder's name.
    let name = if cfg!(windows) { path.split(['/', '\\']).rfind(|p| !p.is_empty()) } else { path.split('/').rfind(|p| !p.is_empty()) };
    name.unwrap_or(path).to_owned()
}

/// Whether two paths name the same folder, ignoring a trailing separator (and case on Windows).
pub fn same_folder(a: &str, b: &str) -> bool {
    // A backslash is a separator only on Windows; elsewhere it is part of a name. On Windows the
    // extended-length form (`\\?\C:\x`, `\\?\UNC\server\x`) names the same folder as the usual one.
    let trim = |p: &str| {
        if !cfg!(windows) {
            return p.trim_end_matches('/').to_owned();
        }
        let p = p.replace('/', "\\");
        let p = match p.strip_prefix("\\\\?\\UNC\\") {
            Some(rest) => format!("\\\\{rest}"),
            None => p.strip_prefix("\\\\?\\").map(str::to_owned).unwrap_or(p),
        };
        p.trim_end_matches('\\').to_owned()
    };
    if cfg!(windows) { trim(a).eq_ignore_ascii_case(&trim(b)) } else { Path::new(&trim(a)) == Path::new(&trim(b)) }
}

fn save_png(path: &Path, w: u32, h: u32, rgba: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_titles_are_the_folder_name() {
        assert_eq!(folder_name("/home/sam/code/gitcraft/"), "gitcraft");
        #[cfg(windows)]
        assert_eq!(folder_name(r"C:\src\app"), "app");
        #[cfg(not(windows))]
        assert_eq!(folder_name(r"/home/a\b"), r"a\b");
        assert!(same_folder("/a/b/", "/a/b"));
        assert!(!same_folder("/a/b", "/a/c"));
    }

    #[test]
    fn ui_scale_steps_are_the_common_sizes_and_an_old_size_steps_onto_them() {
        let percents: Vec<i64> = App::zoom_steps().iter().map(|z| (z * 100.0).round() as i64).collect();
        assert_eq!(percents, [75, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300]);
        assert_eq!(App::zoom_label(1.25), "125%");
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        // 120% was a zoom step before; it still works, and the keys move to the nearest common sizes.
        app.set_zoom(&cc.egui_ctx, 1.2);
        app.step_zoom(&cc.egui_ctx, true);
        assert!(App::is_zoom(app.settings.zoom(), 1.25), "{}", app.settings.zoom());
        app.set_zoom(&cc.egui_ctx, 1.2);
        app.step_zoom(&cc.egui_ctx, false);
        assert!(App::is_zoom(app.settings.zoom(), 1.1), "{}", app.settings.zoom());
        app.set_zoom(&cc.egui_ctx, 3.0);
        app.step_zoom(&cc.egui_ctx, true);
        assert!(App::is_zoom(app.settings.zoom(), 3.0), "the largest size stays put");
    }

    #[test]
    fn the_language_preference_applies_on_the_next_frame() {
        use gitcraft_l10n::Language;
        assert_eq!(chosen_language("es"), Language::Spanish);
        assert_eq!(chosen_language("zh-Hans"), Language::SimplifiedChinese);
        assert_eq!(chosen_language("zh-Hant"), Language::TraditionalChinese);
        assert_eq!(chosen_language("pseudo"), Language::Pseudo);
        assert_eq!(chosen_language("fr"), Language::French);
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        assert_eq!(gitcraft_l10n::language(), Language::English);
        app.open_launchpad();
        app.settings.set("language", serde_json::json!("pseudo"));
        app.follow_language(&cc.egui_ctx);
        assert_eq!(gitcraft_l10n::language(), Language::Pseudo);
        let titles: Vec<String> = app.tabs.iter().map(|tab| tab.title.clone()).collect();
        app.settings.set("language", serde_json::json!("en"));
        app.follow_language(&cc.egui_ctx);
        assert_eq!(gitcraft_l10n::language(), Language::English);
        assert!(titles.iter().all(|title| title.starts_with('⟦')), "{titles:?}");
        assert!(app.tabs.iter().any(|tab| tab.title == "Launchpad"));
        // --language wins over Preferences for the run.
        let options = StartOptions { language: Some(Language::Pseudo), ..Default::default() };
        let mut app = App::new(&cc, options, crate::settings::Store::in_memory());
        app.follow_language(&cc.egui_ctx);
        let pseudo = gitcraft_l10n::language();
        gitcraft_l10n::set_language(Language::English);
        assert_eq!(pseudo, Language::Pseudo);
    }

    #[test]
    fn carried_actions_find_a_background_tab_for_the_worktree() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let before = app.tabs.len();
        let path = std::env::temp_dir().join(format!("gitcraft-carried-tab-{}", std::process::id()));
        let path = path.to_string_lossy().to_string();
        let id = app.repo_tab_id(&path);
        assert_eq!(app.tabs.len(), before + 1);
        assert_eq!(app.repo_tab_id(&path), id);
        assert_eq!(app.tabs.len(), before + 1);
    }

    #[test]
    fn issue_small_unstaged_diff_loads_after_a_large_preview_request() {
        let folder = std::env::temp_dir().join(format!("gitcraft-diff-switch-{}-{}", std::process::id(), unique_id()));
        std::fs::create_dir(&folder).unwrap();
        let git = |args: &[&str]| {
            let out = gitcraft_core::git::run(&folder, args);
            assert!(out.ok, "{}", out.message());
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "core.autocrlf", "false"]);
        std::fs::write(folder.join("modify.txt"), "before\n").unwrap();
        git(&["add", "--", "modify.txt"]);
        std::fs::write(folder.join("modify.txt"), "after\n").unwrap();
        std::fs::write(folder.join("big.txt"), "a line\n".repeat(800_000)).unwrap();
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let path = folder.to_string_lossy();
        let tab = app.repo_tab_id(&path);
        app.ensure_repo(tab, &path);
        let target = |file: &str, untracked| repo::DiffTarget { source: gitcraft_core::git::DiffSource::Unstaged, file: file.into(), untracked, parent: None };
        let big = target("big.txt", true);
        let small = target("modify.txt", false);
        let key = diff::diff_key(&small, false);
        app.want_diff(tab, big.clone(), true);
        app.want_diff(tab, small, false);
        let mut small_ready = false;
        let mut large_ready = false;
        let start = Instant::now();
        while !(small_ready && large_ready) && start.elapsed() < Duration::from_secs(25) {
            for msg in app.inbox.take() { app.handle(msg); }
            small_ready = app.diffs.get(&(tab, key.clone())).is_some_and(|cache| {
                matches!(&cache.lines, Some(repo::Loaded::Ready(lines)) if lines.iter().any(|line| line.text == "after"))
            });
            large_ready = app.diffs.get(&(tab, diff::diff_key(&big, true))).is_some_and(|cache| matches!(&cache.versions, Some(repo::Loaded::Ready(_))));
            if !(small_ready && large_ready) { std::thread::sleep(Duration::from_millis(10)); }
        }
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(small_ready && large_ready);
    }

    #[test]
    fn headless_commit_ai_failure_keeps_the_reason_with_the_draft() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let path = std::env::temp_dir().join(format!("gitcraft-ai-notice-{}", std::process::id()));
        let path = path.to_str().unwrap();
        let tab = app.repo_tab_id(path);
        let draft = repo::Draft { summary: "My draft".into(), ..Default::default() };
        app.set_draft(path, draft.clone());
        app.ai_reads.push("ai-test".into());
        app.ai_label = Some("Writing a commit message".into());
        let reason = "Codex needs a model change in Preferences > AI.";
        app.handle(Msg::Ai { id: "ai-test".into(), commit_tab: Some(tab), result: Box::new(Err(reason.into())) });
        assert!(app.ai_label.is_none());
        assert!(app.prefs.is_none());
        assert!(app.draft(path) == draft);
        app.toasts.clear();
        assert_eq!(app.repo(tab).unwrap().work.commit_ai_error.as_deref(), Some(reason));

        app.ai_preview(tab, 0, Err("Could not read the staged files.".into()));
        assert_eq!(app.repo(tab).unwrap().work.commit_ai_error.as_deref(), Some("Could not read the staged files."));
    }

    #[test]
    fn headless_ref_dialog_keeps_input_after_git_rejects_a_tag() {
        use gitcraft_core::git::{GitRef, RefKind, RepoData};
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let path = std::env::temp_dir();
        let path = path.to_string_lossy().into_owned();
        let tab = app.repo_tab_id(&path);
        let tag = GitRef { name: "v1".into(), full: "refs/tags/v1".into(), sha: String::new(), kind: RefKind::Tag,
            upstream: String::new(), upstream_gone: false, ahead: 0, behind: 0 };
        let data = RepoData { refs: vec![tag], ..Default::default() };
        app.repo_mut(tab).unwrap().view = Some(gitcraft_core::session::RepoView {
            path, name: String::new(), data, graph: Default::default(), history_cursor: None, undo: Default::default(),
        });
        app.show_tag_form(tab, "Create annotated tag", true, "v1", "abc".into(), "Commit abc\nGit tag signing is off".into());
        let dialog = app.dialog.as_mut().unwrap();
        assert_eq!(dialog.check.as_ref().unwrap()(&dialog.values).as_deref(), Some("The tag v1 already exists."));
        dialog.values.0.insert("value".into(), dialogs::Value::Text("v2".into()));
        assert_eq!(dialog.check.as_ref().unwrap()(&dialog.values).as_deref(), Some("Enter an annotation message."));
        dialog.values.0.insert("extra".into(), dialogs::Value::Text("Release notes".into()));
        dialog.busy = Some("Working".into());
        let token = dialog.token;
        let failure = gitcraft_core::actions::ActionResult { ok: false, message: "fatal: tag 'v2' already exists".into() };
        assert!(!app.finish_ref_dialog(token + 1, &failure));
        assert!(app.finish_ref_dialog(token, &failure));
        let dialog = app.dialog.as_ref().unwrap();
        assert!(dialog.busy.is_none());
        assert_eq!(dialog.values.text("value"), "v2");
        assert_eq!(dialog.values.text("extra"), "Release notes");
        assert_eq!(dialog.error.as_deref(), Some("tag 'v2' already exists"));
        assert!(matches!(&dialog.body, dialogs::Body::Form { intro, fields, .. }
            if intro.contains("Commit abc") && matches!(fields[1].kind, dialogs::FieldKind::Multiline(5))));
    }

    #[test]
    fn headless_auto_fetch_checks_new_repos_and_retries_busy_repos_without_resetting_the_interval() {
        use std::time::{Duration, Instant};
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let dir = std::env::temp_dir().join(format!("gitcraft-auto-fetch-{}", std::process::id()));
        let path = dir.to_str().unwrap();
        let tab = app.repo_tab_id(path);
        let data = gitcraft_core::git::RepoData { remotes: vec!["origin".into()], ..Default::default() };
        let view = gitcraft_core::session::RepoView {
            path: path.into(), name: String::new(), data,
            graph: Default::default(), history_cursor: None, undo: Default::default(),
        };
        app.repo_mut(tab).unwrap().view = Some(view);
        let now = Instant::now();
        let interval = Duration::from_secs(300);
        assert_eq!(app.due_fetches(now, interval).0, vec![(tab, path.to_owned())]);
        app.busy_repos.push(path.into());
        let (due, next) = app.due_fetches(now, interval);
        assert!(due.is_empty());
        assert_eq!(next, Some(Duration::from_secs(1)));
        app.finish_busy_repo(path);
        assert_eq!(app.due_fetches(now, interval).0, vec![(tab, path.to_owned())]);
        app.repo_mut(tab).unwrap().last_fetch = Some(now);
        let (due, next) = app.due_fetches(now, interval);
        assert!(due.is_empty());
        assert_eq!(next, Some(interval));
        assert_eq!(app.due_fetches(now + interval, interval).0, vec![(tab, path.to_owned())]);

        let linked_path = dir.with_extension("linked");
        let linked_path = linked_path.to_str().unwrap();
        let linked_tab = app.repo_tab_id(linked_path);
        let worktree = |path: &str| gitcraft_core::git::Worktree {
            path: path.into(), head: String::new(), branch: String::new(), detached: false, locked: false, prunable: false,
        };
        let view = app.repo_mut(tab).unwrap().view.as_mut().unwrap();
        view.data.worktrees = vec![worktree(path), worktree(linked_path)];
        app.repo_mut(linked_tab).unwrap().view = Some(view.clone());
        app.activate(linked_tab);
        let (due, _) = app.due_fetches(now + interval, interval);
        assert_eq!(app.group_fetches(&due), vec![vec![linked_path.to_owned(), path.to_owned()]]);
        app.repo_mut(tab).unwrap().deferred = None;
        app.auto_fetch_done(vec![linked_path.into()], now, gitcraft_core::actions::AutoFetchResult {
            refs_changed: false, error: None,
        });
        assert!(app.repo(tab).unwrap().deferred.is_none());
        app.auto_fetch_done(vec![linked_path.into()], now, gitcraft_core::actions::AutoFetchResult {
            refs_changed: true, error: None,
        });
        assert_eq!(app.repo(tab).unwrap().deferred, Some(true));
    }

    #[test]
    fn headless_the_open_repository_is_fetched_when_the_window_comes_back_to_the_front() {
        use std::time::{Duration, Instant};
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let root = std::env::temp_dir().join(format!("gitcraft-focus-fetch-{}", std::process::id()));
        let mut open = |name: &str| {
            let path = root.join(name).to_string_lossy().into_owned();
            let tab = app.repo_tab_id(&path);
            let data = gitcraft_core::git::RepoData { remotes: vec!["origin".into()], ..Default::default() };
            let view = gitcraft_core::session::RepoView {
                path: path.clone(), name: String::new(), data,
                graph: Default::default(), history_cursor: None, undo: Default::default(),
            };
            app.repo_mut(tab).unwrap().view = Some(view);
            (tab, path)
        };
        let (front, front_path) = open("front");
        let (behind, _) = open("behind");
        app.activate(front);
        let now = Instant::now();
        let interval = Duration::from_secs(300);
        let fetched = |app: &mut App, ago: u64| {
            for tab in [front, behind] {
                app.repo_mut(tab).unwrap().last_fetch = Some(now - Duration::from_secs(ago));
            }
        };
        // Fetched 20 seconds ago: not due at the interval, and the window never left.
        fetched(&mut app, 20);
        assert!(app.fetches_to_start(now, interval).0.is_empty());
        app.note_focus(true, now);
        assert!(app.fetches_to_start(now, interval).0.is_empty());
        // Back at the front: the open repository is fetched, the one behind it is not.
        app.note_focus(false, now);
        app.note_focus(true, now);
        assert_eq!(app.fetches_to_start(now, interval).0, vec![(front, front_path.clone())]);
        // Switching tabs afterwards does not give the other one the same chance.
        app.activate(behind);
        assert_eq!(app.fetches_to_start(now, interval).0, vec![(front, front_path.clone())]);
        app.repo_mut(front).unwrap().last_fetch = Some(now);
        assert!(app.fetches_to_start(now, interval).0.is_empty());
        app.activate(front);
        fetched(&mut app, 20);
        // Fetched 14 seconds ago: it becomes due 1 second in, so a frame is asked for then, since
        // nothing else may draw one before the window closes. One that would only be due after the
        // window is left to the regular schedule.
        fetched(&mut app, 14);
        let (due, next) = app.fetches_to_start(now, interval);
        assert!(due.is_empty());
        assert_eq!(next, Some(Duration::from_secs(1)));
        fetched(&mut app, 10);
        assert!(app.fetches_to_start(now, interval).1.unwrap() > FOCUS_FETCH_WINDOW);
        // Fetched a moment ago, or the moment has passed: nothing to do.
        fetched(&mut app, 5);
        assert!(app.fetches_to_start(now, interval).0.is_empty());
        fetched(&mut app, 20);
        assert!(app.fetches_to_start(now + FOCUS_FETCH_WINDOW, interval).0.is_empty());
        // A repository due at the interval is still listed once, with the open one first.
        fetched(&mut app, 400);
        let (due, _) = app.fetches_to_start(now, interval);
        assert_eq!(due.iter().filter(|(tab, _)| *tab == front).count(), 1);
        assert_eq!(due.first().map(|(tab, _)| *tab), Some(front));
    }

    #[test]
    fn headless_dirty_worktree_refusal_requires_a_separate_force_confirmation() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let root = std::env::temp_dir().join(format!("gitcraft-remove-confirmation-{}", std::process::id()));
        let repo = root.to_string_lossy().into_owned();
        let worktree = root.join("topic").to_string_lossy().into_owned();
        let tab = app.repo_tab_id(&repo);
        let action = Action::WorktreeRemoveAndBranch {
            path: worktree.clone(), branch: "topic".into(), expected: "1".repeat(40),
            remote_branch: Some(gitcraft_core::actions::RemoteBranch {
                tracking: "refs/remotes/origin/topic".into(), remote: "origin".into(), reference: "refs/heads/topic".into(),
                oid: "1".repeat(40), config: String::new(),
            }),
            stale_only: false, force: false,
        };
        app.handle(Msg::Acted {
            tab, path: repo, action: Box::new(action), quiet: false, dialog_token: None,
            result: DesktopActionResult::Performed(gitcraft_core::actions::ActionResult {
                ok: false, message: format!("fatal: '{worktree}' contains modified or untracked files, use --force to delete it"),
            }),
        });
        let dialog = app.dialog.as_ref().expect("dirty removal has a separate confirmation");
        assert_eq!(dialog.title, "Force remove worktree?");
        assert!(dialog.cancel.is_some());
        assert!(dialog.choices.iter().any(|choice| choice.label == "Force Remove" && choice.kind == widgets::Kind::Danger));
        let dialogs::Body::Text(warning) = &dialog.body else { panic!("expected a warning"); };
        for text in [worktree.as_str(), "Staged changes", "unstaged changes", "untracked files", "ignored files", "origin/topic"] {
            assert!(warning.contains(text), "{warning}");
        }
        assert!(app.repo(tab).unwrap().running.is_none(), "the warning must not start force removal");
    }

    #[test]
    fn headless_stash_and_pull_does_not_queue_a_second_submodule_update() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        for (integrated, update_enabled) in [(true, true), (true, false), (false, true)] {
            let fixture = tempfile::tempdir().unwrap();
            std::fs::write(fixture.path().join(".gitmodules"), "").unwrap();
            let path = fixture.path().to_string_lossy().into_owned();
            let tab = app.repo_tab_id(&path);
            app.settings.set("autoUpdateSubmodules", serde_json::json!(update_enabled));
            app.repo_mut(tab).unwrap().running = Some("pull".into());
            let result = gitcraft_core::actions::ActionResult { ok: false, message: "Test pull result".into() };
            let result = if integrated { DesktopActionResult::PullIntegrated(result) } else { DesktopActionResult::Performed(result) };
            app.handle(Msg::Acted {
                tab, path: path.clone(), action: Box::new(Action::StashAndPull { mode: "ffonly".into(), initialize_submodules: false, review: None }),
                quiet: false, dialog_token: None, result,
            });
            assert!(!app.busy_repos.contains(&path));
        }
    }

    #[test]
    fn headless_dropped_folders_and_files_open_their_repository() {
        #[derive(Debug)]
        struct DroppedPath(std::path::PathBuf);
        impl egui::DroppedFile for DroppedPath {
            fn path(&self) -> &Path { &self.0 }
            fn bytes(&self) -> Result<Vec<u8>, String> { std::fs::read(&self.0).map_err(|e| e.to_string()) }
        }
        for (label, drop_file) in [("folder", false), ("file", true)] {
            let fixture = tempfile::tempdir().unwrap();
            let repo = fixture.path().join("repo");
            std::fs::create_dir_all(&repo).unwrap();
            assert!(gitcraft_core::git::run(&repo, &["init", "-q", "-b", "main"]).ok);
            let repo = repo.canonicalize().unwrap();
            let dropped_path = if drop_file {
                let file = repo.join("note.txt");
                std::fs::write(&file, "hello\n").unwrap();
                file
            } else {
                repo.clone()
            };
            let ctx = egui::Context::default();
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
            let dropped = egui::RawInput { dropped_files: vec![std::sync::Arc::new(DroppedPath(dropped_path))], ..Default::default() };
            let mut output = ctx.run_ui(dropped, |_ui| {});
            output.textures_delta.clear();
            app.open_dropped_repositories(&ctx);
            let expected = repo.to_string_lossy().into_owned();
            let start = Instant::now();
            while !app.tabs.iter().any(|t| t.path().is_some_and(|p| same_folder(p, &expected))) && start.elapsed() < Duration::from_secs(20) {
                for msg in app.inbox.take() { app.handle(msg); }
                std::thread::sleep(Duration::from_millis(10));
            }
            assert!(app.tabs.iter().any(|t| t.path().is_some_and(|p| same_folder(p, &expected))), "a dropped {label} should open its repository tab");
        }
    }

    #[test]
    fn headless_dropped_repository_on_workspaces_tab_joins_current_workspace() {
        #[derive(Debug)]
        struct DroppedPath(std::path::PathBuf);
        impl egui::DroppedFile for DroppedPath {
            fn path(&self) -> &Path { &self.0 }
            fn bytes(&self) -> Result<Vec<u8>, String> { std::fs::read(&self.0).map_err(|e| e.to_string()) }
        }
        for (label, drop_file) in [("folder", false), ("file", true)] {
            let fixture = tempfile::tempdir().unwrap();
            let repo = fixture.path().join("repo");
            std::fs::create_dir_all(&repo).unwrap();
            assert!(gitcraft_core::git::run(&repo, &["init", "-q", "-b", "main"]).ok);
            let repo = repo.canonicalize().unwrap();
            let dropped_path = if drop_file {
                let file = repo.join("note.txt");
                std::fs::write(&file, "hello\n").unwrap();
                file
            } else {
                repo.clone()
            };
            let ctx = egui::Context::default();
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
            app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": []}]));
            app.select_workspace("a");
            let dropped = egui::RawInput { dropped_files: vec![std::sync::Arc::new(DroppedPath(dropped_path))], ..Default::default() };
            let mut output = ctx.run_ui(dropped, |_ui| {});
            output.textures_delta.clear();
            app.open_dropped_repositories(&ctx);
            let expected = repo.to_string_lossy().into_owned();
            let start = Instant::now();
            let mut added = false;
            while !added && start.elapsed() < Duration::from_secs(20) {
                for msg in app.inbox.take() { app.handle(msg); }
                added = app.workspace_record("a").is_some_and(|record| {
                    gitcraft_core::workspace::repos(&record).iter().any(|repo| same_folder(&repo.path, &expected))
                });
                if !added { std::thread::sleep(Duration::from_millis(10)); }
            }
            assert!(added, "a dropped {label} should be added to the current workspace");
            assert!(!app.tabs.iter().any(|tab| tab.path().is_some_and(|path| same_folder(path, &expected))), "a dropped {label} on the Workspaces tab should not open a repository tab");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn headless_non_utf8_drop_path_is_rejected() {
        use std::os::unix::ffi::OsStringExt;
        #[derive(Debug)]
        struct DroppedPath(std::path::PathBuf);
        impl egui::DroppedFile for DroppedPath {
            fn path(&self) -> &Path { &self.0 }
            fn bytes(&self) -> Result<Vec<u8>, String> { std::fs::read(&self.0).map_err(|e| e.to_string()) }
        }
        let fixture = tempfile::tempdir().unwrap();
        let folder = fixture.path().join(std::ffi::OsString::from_vec(b"repo-\xff".to_vec()));
        std::fs::create_dir(&folder).unwrap();
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let dropped = egui::RawInput { dropped_files: vec![std::sync::Arc::new(DroppedPath(folder))], ..Default::default() };
        let mut output = ctx.run_ui(dropped, |_ui| {});
        output.textures_delta.clear();
        app.open_dropped_repositories(&ctx);
        assert!(app.toasts.iter().any(|toast| gitcraft_l10n::is_message!(&toast.text, "panels-this-path-contains-bytes-outside-utf")));
        assert!(app.tabs.iter().all(|tab| tab.path().is_none()));
    }

    #[test]
    fn headless_workspace_drop_is_rejected_after_a_profile_switch() {
        #[derive(Debug)]
        struct DroppedPath(std::path::PathBuf);
        impl egui::DroppedFile for DroppedPath {
            fn path(&self) -> &Path { &self.0 }
            fn bytes(&self) -> Result<Vec<u8>, String> { std::fs::read(&self.0).map_err(|e| e.to_string()) }
        }
        let fixture = tempfile::tempdir().unwrap();
        let repo = fixture.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        assert!(gitcraft_core::git::run(&repo, &["init", "-q", "-b", "main"]).ok);
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        app.settings.set_root("profiles", serde_json::json!([
            {"id": "p1", "name": "One"},
            {"id": "p2", "name": "Two"},
        ]));
        app.settings.set_root("activeProfile", "p1");
        app.settings.set("workspaces", serde_json::json!([{"id": "a", "name": "Alpha", "repos": []}]));
        app.select_workspace("a");
        let dropped = egui::RawInput { dropped_files: vec![std::sync::Arc::new(DroppedPath(repo))], ..Default::default() };
        let mut output = ctx.run_ui(dropped, |_ui| {});
        output.textures_delta.clear();
        app.open_dropped_repositories(&ctx);
        app.settings.set_root("activeProfile", "p2");
        app.toasts.clear();
        let start = Instant::now();
        while app.toasts.is_empty() && start.elapsed() < Duration::from_secs(20) {
            for msg in app.inbox.take() { app.handle(msg); }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(app.toasts.iter().any(|toast| gitcraft_l10n::is_message!(&toast.text, "workspaces-concurrent-edit")), "profile switch should reject the pending workspace drop: {:?}", app.toasts.iter().map(|t| &t.text).collect::<Vec<_>>());
        let repos = gitcraft_core::workspace::repos(&app.workspace_record("a").unwrap());
        assert!(repos.is_empty(), "the pending drop must not be added after the profile switch");
    }

    #[test]
    fn carried_action_reaches_an_inactive_destination_tab() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut app = App::new(&cc, StartOptions::default(), crate::settings::Store::in_memory());
        let source_path = std::env::temp_dir().join(format!("gitcraft-carried-source-{}", std::process::id()));
        std::fs::create_dir_all(&source_path).unwrap();
        let source_path = source_path.to_string_lossy().to_string();
        let source = app.repo_tab_id(&source_path);
        app.new_tab();
        assert_ne!(app.active, source, "the source tab must be inactive");
        let dest = std::env::temp_dir().join(format!("gitcraft-carried-action-{}", std::process::id()));
        let dest = dest.to_string_lossy().to_string();
        let action = Action::Merge { branch: "refs/heads/source".into(), into: Some("target".into()), changes: gitcraft_core::actions::CheckoutChanges::Ask };
        app.handle(Msg::Acted {
            tab: source,
            path: source_path,
            action: Box::new(action.clone()),
            quiet: false,
            dialog_token: None,
            result: DesktopActionResult::OpenWorktree { path: dest.clone(), action: Some(action) },
        });
        let tab = app.tabs.iter().find(|t| t.path().is_some_and(|p| same_folder(p, &dest))).expect("destination tab");
        let repo = app.repos.get(&tab.id).expect("destination repository");
        assert!(repo.running.is_some(), "the carried action must start in the destination");
    }
}
