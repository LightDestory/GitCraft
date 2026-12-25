//! Pull requests, issues and checks from the hosting services: the PULL REQUESTS and ISSUES
//! sections of the left panel, the pull request and issue views, CI checks, starting a pull
//! request, and the Launchpad across every connected service.

use super::widgets::Tip;
use super::App;
use super::ctxmenu::{self, Later, item};
use super::dialogs::{Dialog, Field, FieldKind};
use super::icons::{self, Icon};
use super::repo::{Loaded, RepoTab};
use super::theme::{BAD, GOOD, p};
use super::widgets::{self, Kind, REMOVED};
use egui::{CornerRadius, FontId, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use gitcraft_core::actions::Action;
use gitcraft_core::git::{self, GitRef, RefKind};
use gitcraft_core::hosting::{self, RemoteRepo};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::app::theme::text;

/// A list read page by page.
#[derive(Default, Clone)]
pub struct List {
    pub items: Vec<Value>,
    pub cursor: Option<String>,
    pub loading: bool,
    pub error: Option<String>,
    pub started: bool,
    /// Counts the requests, so only the latest one's answer changes the list.
    pub request: u64,
}

#[derive(PartialEq)]
struct IssueSource {
    profile: String,
    path: String,
    tracker: Option<Value>,
    gitlab: String,
    integrations: Option<Value>,
}

/// What the hosting service holds for one repository tab.
#[derive(Default)]
pub struct Hosted {
    pub remote: Option<Loaded<Option<Value>>>,
    pub prs: List,
    pub filter: String,
    pub issues: List,
    issue_source: Option<IssueSource>,
    pub pr: HashMap<u64, Loaded<Value>>,
    pub comments: HashMap<String, List>,
    pub checks: HashMap<String, Loaded<Vec<Value>>>,
    pub review: HashMap<u64, Loaded<Value>>,
    /// The source commit each review's patch was read for: a pull request that moved on needs a new read.
    review_key: HashMap<u64, ReviewKey>,
    /// Recently merged pull requests (number, source branch, source commit, URL), for the Merged pills.
    pub merged: Option<Loaded<Vec<MergedPr>>>,
    /// Open pull requests used by graph branch labels.
    open: Option<OpenPrCache>,
}

enum OpenPrCache {
    Loading { request: u64, previous: Option<OpenPrList> },
    Cached { until: Instant, list: Option<OpenPrList> },
}

impl OpenPrCache {
    fn list(&self) -> Option<&OpenPrList> {
        match self {
            Self::Loading { previous, .. } => previous.as_ref(),
            Self::Cached { list, .. } => list.as_ref(),
        }
    }

    fn expire(self) -> Option<Self> {
        let list = match self {
            Self::Loading { previous, .. } => previous,
            Self::Cached { list, .. } => list,
        }?;
        Some(Self::Cached { until: Instant::now(), list: Some(list) })
    }
}

#[derive(Default)]
pub(super) struct OpenPrList {
    items: Arc<[OpenPr]>,
    remotes: HashMap<String, RemoteRepo>,
    query: String,
}

#[derive(Clone)]
struct OpenPr {
    number: u64,
    branch: String,
    sha: String,
    remote: Option<RemoteRepo>,
    url: String,
}

const OPEN_PR_PAGES: usize = 4;
const OPEN_PR_REFRESH: Duration = Duration::from_secs(300);
const OPEN_PR_RETRY: Duration = Duration::from_secs(30);

#[derive(Clone)]
struct OpenPrQueryResult {
    until: Instant,
    items: Option<Arc<[OpenPr]>>,
    cursor: Option<OpenPrCursor>,
    resume_failed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OpenPrCursor {
    next: String,
    visited: std::collections::HashSet<String>,
}

#[derive(Debug, PartialEq, Eq)]
enum OpenPrNext {
    Complete,
    Resume(OpenPrCursor),
    Restart,
}

type OpenPrSlot = Arc<Mutex<Option<OpenPrQueryResult>>>;

#[derive(Default)]
struct OpenPrQueryCache {
    slots: HashMap<String, OpenPrSlot>,
    invalidated: HashMap<String, u64>,
    all_invalidated: u64,
}

#[derive(Clone, Default)]
pub(super) struct OpenPrQueries {
    queries: Arc<Mutex<OpenPrQueryCache>>,
}

impl OpenPrQueries {
    fn read(&self, key: &str, request: u64, fetch: impl FnOnce(Option<&OpenPrCursor>) -> Option<(Vec<OpenPr>, OpenPrNext)>) -> Option<OpenPrQueryResult> {
        let slot = {
            let mut queries = self.queries.lock().unwrap_or_else(|err| err.into_inner());
            if !queries.is_current(request, Some(key)) { return None; }
            let now = Instant::now();
            queries.slots.retain(|query, slot| {
                query == key || Arc::strong_count(slot) > 1
                    || slot.try_lock().is_ok_and(|cached| cached.as_ref().is_some_and(|cached| cached.until + OPEN_PR_REFRESH > now))
            });
            queries.slots.entry(key.into()).or_default().clone()
        };
        // A linked worktree that reaches the same provider repository shares this request.
        // Other repositories use different locks and can continue loading independently.
        let mut slot = slot.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(cached) = slot.as_ref().filter(|cached| cached.until > Instant::now()) {
            return Some(cached.clone());
        }
        let previous_cursor = slot.as_ref().and_then(|previous| previous.cursor.as_ref());
        let mut resume_failed = false;
        let (items, cursor, complete) = match fetch(previous_cursor) {
            Some((page, next)) => {
                let mut items = if previous_cursor.is_some() {
                    slot.as_ref().and_then(|previous| previous.items.as_ref()).map_or_else(Vec::new, |items| items.to_vec())
                } else {
                    Vec::new()
                };
                let mut seen: std::collections::HashSet<_> = items.iter().map(|pr| pr.number).collect();
                items.extend(page.into_iter().filter(|pr| seen.insert(pr.number)));
                let complete = next == OpenPrNext::Complete;
                let cursor = match next {
                    OpenPrNext::Resume(cursor) => Some(cursor),
                    _ => None,
                };
                (Some(items.into()), cursor, complete)
            }
            None => {
                // Give a transient continuation failure one retry. A persistently
                // unusable cursor must eventually yield to a fresh scan.
                resume_failed = previous_cursor.is_some() && !slot.as_ref().is_some_and(|previous| previous.resume_failed);
                let cursor = previous_cursor.filter(|_| resume_failed).cloned();
                (slot.as_ref().and_then(|previous| previous.items.clone()), cursor, false)
            }
        };
        let until = Instant::now() + if complete { OPEN_PR_REFRESH } else { OPEN_PR_RETRY };
        let resolved = OpenPrQueryResult { until, items, cursor, resume_failed };
        *slot = Some(resolved.clone());
        Some(resolved)
    }

    fn has_queries(&self) -> bool {
        !self.queries.lock().unwrap_or_else(|err| err.into_inner()).slots.is_empty()
    }

    fn invalidate(&self, key: Option<&str>) {
        let mut queries = self.queries.lock().unwrap_or_else(|err| err.into_inner());
        let epoch = super::unique_id();
        match key {
            Some(key) => {
                queries.slots.remove(key);
                queries.invalidated.insert(key.to_owned(), epoch);
            }
            None => {
                queries.slots.clear();
                queries.invalidated.clear();
                queries.all_invalidated = epoch;
            }
        }
    }

    fn is_current(&self, request: u64, key: Option<&str>) -> bool {
        let queries = self.queries.lock().unwrap_or_else(|err| err.into_inner());
        queries.is_current(request, key)
    }
}

impl OpenPrQueryCache {
    fn is_current(&self, request: u64, key: Option<&str>) -> bool {
        request > self.all_invalidated
            && key.and_then(|key| self.invalidated.get(key)).is_none_or(|epoch| request > *epoch)
    }
}

fn open_pr_pages(
    start: Option<&OpenPrCursor>,
    mut page: impl FnMut(Option<&str>) -> Result<gitcraft_core::pagination::Page<Vec<hosting::PullRequest>>, String>,
) -> Option<(Vec<hosting::PullRequest>, OpenPrNext)> {
    let mut cursor = start.map(|cursor| cursor.next.clone());
    let mut items = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut visited = start.map_or_else(Default::default, |cursor| cursor.visited.clone());
    for index in 0..OPEN_PR_PAGES {
        match page(cursor.as_deref()) {
            Ok(page) => {
                visited.extend(cursor.take());
                items.extend(page.items.into_iter().filter(|pr| seen.insert(pr.number)));
                let Some(next) = page.cursor else { return Some((items, OpenPrNext::Complete)); };
                if visited.contains(&next) { return Some((items, OpenPrNext::Restart)); }
                cursor = Some(next);
            }
            Err(error) if cursor.is_some() && matches!(error.split_once(':').map(|(status, _)| status), Some("400" | "404" | "410" | "422")) => {
                return Some((items, OpenPrNext::Restart));
            }
            Err(_) if index == 0 => return None,
            Err(_) => return Some((items, OpenPrNext::Resume(OpenPrCursor { next: cursor?, visited }))),
        }
    }
    Some((items, OpenPrNext::Resume(OpenPrCursor { next: cursor?, visited })))
}

fn open_pr_query_key(remote: &RemoteRepo) -> String {
    format!("{}\0{}\0{}", remote.service, remote.host, remote.path)
}

/// Whether a pull request's source commit is `tip`. Bitbucket Cloud lists it abbreviated to 12 characters, the
/// shortest prefix accepted.
fn same_tip(pr_sha: &str, tip: &str) -> bool {
    !pr_sha.is_empty() && (pr_sha == tip || pr_sha.len() >= 12 && tip.len() > pr_sha.len() && tip.is_char_boundary(pr_sha.len()) && tip[..pr_sha.len()].eq_ignore_ascii_case(pr_sha))
}

impl OpenPrList {
    pub(super) fn for_ref(&self, view: &gitcraft_core::session::RepoView, reference: &GitRef) -> Option<u64> {
        let tracking = match reference.kind {
            RefKind::Remote => Some(reference.name.as_str()),
            RefKind::Local if !reference.upstream_gone && !reference.upstream.is_empty() => Some(reference.upstream.as_str()),
            RefKind::Local => None,
            RefKind::Tag => return None,
        };
        let route = tracking.and_then(|name| ctxmenu::split_remote(view, name));
        let (remote, branch) = route.as_ref().map_or((None, reference.name.as_str()), |(name, branch)| {
            (self.remotes.get(name), branch.as_str())
        });
        let same_branch = |pr: &&OpenPr| pr.branch == branch;
        // A branch can have open pull requests into several destinations (a hotfix into its environment branch
        // and into the main branch): use the newest, so the mark and the menu link always name the same one.
        if let Some(remote) = remote
            && let Some(pr) = self.items.iter().filter(same_branch).filter(|pr| {
                pr.remote.as_ref().is_some_and(|source| source == remote)
            }).max_by_key(|pr| pr.number)
        {
            return Some(pr.number);
        }
        // Some hosting APIs omit the source clone URL. Use the exact tip when the
        // source repository is unknown and omit ambiguous matches.
        let mut candidates = self.items.iter().filter(same_branch).filter(|pr| {
            same_tip(&pr.sha, &reference.sha) && (remote.is_none() || pr.remote.is_none())
        });
        let first = candidates.next()?;
        candidates.next().is_none().then_some(first.number)
    }

    /// The open pull request of `reference` (see `for_ref`): its number and web address.
    pub(super) fn link_for_ref(&self, view: &gitcraft_core::session::RepoView, reference: &GitRef) -> Option<(u64, String)> {
        let number = self.for_ref(view, reference)?;
        let url = self.items.iter().find(|pr| pr.number == number).map(|pr| pr.url.clone())?;
        (!url.is_empty()).then_some((number, url))
    }

    /// The link for a branch's menu: the branch's own pull request, or the one its label's paired
    /// branch matches (a local branch and the remote branch shown with it), as the graph's mark does.
    pub(super) fn link_for_branch(&self, view: &gitcraft_core::session::RepoView, reference: &GitRef) -> Option<(u64, String)> {
        if let Some(link) = self.link_for_ref(view, reference) {
            return Some(link);
        }
        let same_commit: Vec<&GitRef> = view.data.refs.iter().filter(|r| r.sha == reference.sha).collect();
        let paired = super::graph::group_refs(&same_commit).into_iter().find_map(|(first, pair)| {
            if first.full == reference.full { pair } else if pair.is_some_and(|p| p.full == reference.full) { Some(first) } else { None }
        })?;
        self.link_for_ref(view, paired)
    }
}

/// A merged pull request: its number, source branch, source commit and URL.
pub type MergedPr = (u64, String, String, String);

/// The pull request view's own state.
#[derive(Default)]
pub struct PrUi {
    pub number: u64,
    pub comment: String,
    pub method: String,
    pub squash: String,
    pub busy: bool,
    pub merged: Option<(u64, String, String)>,
    pub remote_deleted: bool,
    pub review_open: bool,
    pub review_text: String,
    pub reviewers: String,
    pub review_note: Option<(bool, String)>,
    /// File review: the changed file shown, the line picked for a comment and the comment.
    pub review_file: String,
    pub review_line: Option<ReviewLine>,
    pub inline_text: String,
    /// Local progress belongs to one pull request and one source revision.
    pub progress: ReviewProgress,
    pub inline_drafts: HashMap<(String, &'static str, u64), String>,
}

impl PrUi {
    fn pick_review_line(&mut self, line: Option<ReviewLine>) {
        if let Some(prev) = self.review_line.take() && !self.inline_text.is_empty() {
            self.inline_drafts.insert((self.review_file.clone(), prev.side, prev.number), std::mem::take(&mut self.inline_text));
        }
        self.inline_text = line.as_ref().and_then(|new| self.inline_drafts.remove(&(self.review_file.clone(), new.side, new.number))).unwrap_or_default();
        self.review_line = line;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ReviewKey {
    url: String,
    target: String,
    sha: String,
    updated: String,
}

impl ReviewKey {
    fn from_pr(pr: &Value) -> Self {
        Self { url: s(pr, "url"), target: s(pr, "target"), sha: s(pr, "source_sha"), updated: s(pr, "updated") }
    }

    fn accepts(&self, remote: &RemoteRepo, number: u64) -> bool {
        url::Url::parse(&self.url).is_ok_and(|url| launchpad_pr_matches(remote, &url, number))
    }
}

#[derive(Default)]
pub struct ReviewProgress {
    comparison: String,
    settings_revision: Option<u64>,
    reviewed: std::collections::HashSet<String>,
}

impl ReviewProgress {
    /// Refresh on comparison changes and settings reloads. A steady frame does
    /// no hashing, settings deserialization or rebuilding of the path set.
    fn update(&mut self, comparison: &str, files: &[Value], settings: &crate::settings::Store) -> bool {
        let changed = self.comparison != comparison;
        if !changed && self.settings_revision == Some(settings.revision) {
            return false;
        }
        self.comparison = comparison.to_owned();
        self.settings_revision = Some(settings.revision);
        self.reviewed.clear();
        if !comparison.is_empty() && let Some(marks) = settings.reviewed_files() {
            for file in files {
                let (Some(path), Some(digest)) = (file["path"].as_str(), file["patch_digest"].as_str()) else { continue };
                let key = hosting::review_progress_id(comparison, path, digest);
                if marks.get(&key).is_some_and(Value::is_u64) {
                    self.reviewed.insert(path.to_owned());
                }
            }
        }
        changed
    }

}

/// Match both side and number. A removed line can share its number with the replacement.
/// Context rows have two coordinates, and older or truncated comments stay below the patch.
fn inline_comments<'a>(lines: &[ReviewLine], comments: &'a [Value], file: &str) -> (HashMap<usize, Vec<&'a Value>>, Vec<&'a Value>) {
    if comments.is_empty() { return (HashMap::new(), Vec::new()); }
    let mut positions = HashMap::new();
    for (i, line) in lines.iter().enumerate() {
        positions.insert((line.side, line.number), i);
        if let Some(old) = line.previous {
            positions.insert(("LEFT", old), i);
        }
    }
    let mut inline = HashMap::<usize, Vec<_>>::new();
    let mut other = Vec::new();
    for comment in comments {
        if !file.is_empty() && comment["path"].as_str() != Some(file) {
            continue;
        }
        let at = comment["side"].as_str().zip(comment["line"].as_u64());
        if !file.is_empty() && comment["outdated"] != true && let Some(i) = at.and_then(|key| positions.get(&key)) {
            inline.entry(*i).or_default().push(comment);
        } else {
            other.push(comment);
        }
    }
    (inline, other)
}

fn review_comment(ui: &mut Ui, cm: &Value, url: &str, later: &mut Vec<Later>) {
    let path = cm["path"].as_str().unwrap_or("");
    let at = cm["line"].as_u64().map(|l| format!(" {}", tr!("hosting-comment-line-number", line = l))).unwrap_or_default();
    ui.add_space(crate::app::theme::space::XS);
    ui.label(egui::RichText::new(format!("{} · {path}{at}", cm["author"].as_str().unwrap_or(""))).size(text::SMALL).color(p().fg2));
    if let Some(link) = super::markdown::show(ui, cm["body"].as_str().unwrap_or(""), url) {
        later.push(Box::new(move |app| app.open_url(&link)));
    }
}

/// A line of a changed file's patch, as a review comment addresses it.
#[derive(Clone, Debug, PartialEq)]
pub struct ReviewLine {
    /// "LEFT" (the old version) or "RIGHT" (the new one).
    pub side: &'static str,
    pub number: u64,
    pub text: String,
    /// A context line's number in the old version.
    pub previous: Option<u64>,
}

/// The commentable lines of a unified patch: removed lines on the left, added and context lines
/// on the right.
pub fn review_lines(patch: &str) -> Vec<ReviewLine> {
    let mut out = Vec::new();
    let (mut left, mut right) = (0u64, 0u64);
    for text in patch.split('\n') {
        if let Some(rest) = text.strip_prefix("@@ -") {
            let mut parts = rest.split(' ');
            let num = |p: Option<&str>| p.and_then(|p| p.trim_start_matches(['-', '+']).split(',').next()).and_then(|n| n.parse::<u64>().ok());
            if let (Some(l), Some(r)) = (num(parts.next()), num(parts.next())) {
                (left, right) = (l, r);
            }
        } else if text.starts_with('+') {
            out.push(ReviewLine { side: "RIGHT", number: right, text: text.to_owned(), previous: None });
            right += 1;
        } else if text.starts_with('-') {
            out.push(ReviewLine { side: "LEFT", number: left, text: text.to_owned(), previous: None });
            left += 1;
        } else if text.starts_with(' ') {
            out.push(ReviewLine { side: "RIGHT", number: right, text: text.to_owned(), previous: Some(left) });
            right += 1;
            left += 1;
        }
    }
    out
}

/// What a review request was sent from: the review message or the reviewers field.
pub enum Sent {
    Message(String),
    Reviewers(String),
    /// An inline comment: its text, and the line it was on.
    Inline(String, String, ReviewLine),
}

#[derive(Default)]
pub struct Launchpad {
    pub statuses: Option<Loaded<Vec<gitcraft_core::hosting::ServiceStatus>>>,
    pub pages: HashMap<String, List>,
    checking_connections: bool,
    checking_provider: std::collections::HashSet<&'static str>,
    pending_refresh: std::collections::HashSet<&'static str>,
    search: String,
    scope: LaunchpadScope,
    provider: String,
    role: String,
    workspace: String,
    workspace_remotes: Option<Loaded<WorkspaceRemotes>>,
    workspace_request: u64,
    opening_pr: Option<u64>,
    pub(super) show_local_work: bool,
    pub(super) local_search: String,
    pub(super) local_reads: HashMap<u64, super::local_work::LocalRead>,
    group: LaunchpadGroup,
    density: LaunchpadDensity,
    selected_view: Option<String>,
    show_snoozed: bool,
}

struct WorkspaceRemotes {
    remotes: Vec<RemoteRepo>,
    errors: Vec<String>,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum LaunchpadTriage {
    Pinned,
    SnoozedUntil(i64),
    SnoozedUntilUpdate(i64),
}

impl LaunchpadTriage {
    fn is_snoozed(&self, now: i64, updated: Option<i64>) -> bool {
        match self {
            Self::Pinned => false,
            Self::SnoozedUntil(until) => now < *until,
            Self::SnoozedUntilUpdate(previous) => updated.is_none_or(|value| value <= *previous),
        }
    }
}

fn launchpad_triage_key(row: &Value) -> Option<String> {
    let url = url::Url::parse(row["url"].as_str()?).ok()?;
    if !matches!(url.scheme(), "https" | "http") || url.host_str().is_none()
        || !url.username().is_empty() || url.password().is_some()
    {
        return None;
    }
    Some(format!("{}:{}", row["provider"].as_str().unwrap_or_default(), &url[..url::Position::AfterPath]))
}

fn launchpad_updated(row: &Value) -> Option<i64> {
    if row["update_snooze"] == false {
        return None;
    }
    chrono::DateTime::parse_from_rfc3339(row["updated"].as_str()?).ok().map(|time| time.timestamp())
}

enum LaunchpadOpen {
    Accounts,
    ProviderAccount(&'static str),
    Browser(String),
    CopyLink(String),
    Triage { key: String, value: Option<LaunchpadTriage> },
    PullRequest { url: String, number: u64 },
    CheckoutPullRequest { url: String, number: u64 },
    Stack(String),
}

#[derive(Clone)]
struct StackRequest {
    url: String,
    number: u64,
    title: String,
    provider: String,
    repository: String,
    source: String,
    source_sha: String,
    target: String,
    can_retarget: bool,
}

#[derive(Default)]
struct PullRequestStack {
    parent: Option<usize>,
    dependents: Vec<usize>,
}

fn launchpad_stacks(rows: &[Value]) -> (Vec<StackRequest>, HashMap<String, PullRequestStack>) {
    let requests: Vec<_> = rows.iter().filter_map(|row| {
        if row["same_repository"] != true {
            return None;
        }
        let mut request = StackRequest {
            url: s(row, "url"),
            number: row["number"].as_u64()?,
            title: s(row, "title"),
            provider: s(row, "provider"),
            repository: s(row, "repo"),
            source: s(row, "source"),
            source_sha: s(row, "source_sha"),
            target: s(row, "target"),
            can_retarget: row["can_retarget"] == true,
        };
        if matches!(request.provider.as_str(), "github" | "github-enterprise") {
            request.repository.make_ascii_lowercase();
        }
        if request.url.is_empty() || request.repository.is_empty() || request.source.is_empty()
            || request.target.is_empty() || request.source == request.target || request.number == 0
        {
            return None;
        }
        Some(request)
    }).collect();
    let mut sources = HashMap::new();
    for (index, request) in requests.iter().enumerate() {
        sources.entry((request.provider.as_str(), request.repository.as_str(), request.source.as_str()))
            .and_modify(|entry| *entry = None).or_insert(Some(index));
    }
    let mut stacks: HashMap<String, PullRequestStack> = HashMap::new();
    for (index, request) in requests.iter().enumerate() {
        let key = (request.provider.as_str(), request.repository.as_str(), request.target.as_str());
        if let Some(Some(parent)) = sources.get(&key) {
            let parent = *parent;
            stacks.entry(request.url.clone()).or_default().parent = Some(parent);
            stacks.entry(requests[parent].url.clone()).or_default().dependents.push(index);
        }
    }
    (requests, stacks)
}

struct LaunchpadProblem {
    service: &'static str,
    error: String,
    connection: bool,
    has_results: bool,
}

impl LaunchpadProblem {
    fn access_issue(&self) -> bool {
        self.error.lines().any(|line| line.split(':').take(2).any(|part| matches!(part.trim(), "401" | "403")))
    }

    fn heading(&self) -> &'static str {
        if self.access_issue() {
            tr!("hosting-check-permissions-or-reconnect")
        } else if self.connection {
            tr!("hosting-connection-check-failed")
        } else if self.has_results {
            tr!("hosting-some-results-are-unavailable")
        } else {
            tr!("hosting-results-unavailable")
        }
    }
}

fn same_review_request(left: &Value, right: &Value) -> bool {
    left["url"] == right["url"] && left["number"] == right["number"] && left["repo"] == right["repo"]
}

fn retain_partial_results(fresh: &mut Value, previous: &[Value]) {
    for key in ["pull_requests", "issues"] {
        let Some(rows) = fresh[key].as_array_mut() else { continue };
        for row in previous.iter().filter_map(|page| page[key].as_array()).flatten() {
            let exists = rows.iter().any(|current| {
                if key == "issues" { issue_identity(current) == issue_identity(row) } else { same_review_request(current, row) }
            });
            if !exists {
                rows.push(row.clone());
            }
        }
    }
}

fn launchpad_pr_matches(remote: &RemoteRepo, pr: &url::Url, number: u64) -> bool {
    use hosting::Provider;
    let Ok(repo) = url::Url::parse(&remote.web) else { return false };
    if pr.scheme() != "https" || !pr.username().is_empty() || pr.password().is_some() || repo.origin() != pr.origin() {
        return false;
    }
    let (section, case_sensitive) = match remote.provider {
        Provider::Github => ("pull", false),
        Provider::Gitlab => ("-/merge_requests", true),
        Provider::Bitbucket => ("pull-requests", false),
        Provider::Azure => ("pullrequest", false),
        _ => return false,
    };
    let repo_path = repo.path().trim_end_matches('/');
    let target = pr.path().trim_end_matches('/');
    let target = match remote.provider {
        Provider::Bitbucket => target.strip_suffix("/overview").unwrap_or(target),
        _ => target,
    };
    let suffix = format!("/{section}/{number}");
    target.strip_suffix(&suffix).is_some_and(|path| {
        if case_sensitive { path == repo_path } else { path.eq_ignore_ascii_case(repo_path) }
    })
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Deserialize, Serialize)]
enum LaunchpadScope {
    #[default]
    All,
    PullRequests,
    Issues,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Deserialize, Serialize)]
enum LaunchpadGroup {
    #[default]
    Attention,
    Repository,
    Reviewer,
    Flat,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Deserialize, Serialize)]
enum LaunchpadDensity {
    #[default]
    Comfortable,
    Compact,
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
struct LaunchpadView {
    scope: LaunchpadScope,
    search: String,
    provider: String,
    role: String,
    workspace: String,
    group: LaunchpadGroup,
    density: LaunchpadDensity,
}

#[derive(Clone, Deserialize, Serialize)]
struct NamedLaunchpadView {
    name: String,
    view: LaunchpadView,
}

impl Launchpad {
    fn view(&self) -> LaunchpadView {
        LaunchpadView {
            scope: self.scope,
            search: self.search.clone(),
            provider: self.provider.clone(),
            role: self.role.clone(),
            workspace: self.workspace.clone(),
            group: self.group,
            density: self.density,
        }
    }

    fn apply_view(&mut self, view: LaunchpadView) {
        self.scope = view.scope;
        self.search = view.search;
        self.provider = view.provider;
        self.role = view.role;
        if self.workspace != view.workspace {
            self.workspace_remotes = None;
        }
        self.workspace = view.workspace;
        self.group = view.group;
        self.density = view.density;
    }

    pub(super) fn reset_view(&mut self) {
        self.apply_view(LaunchpadView::default());
        self.show_snoozed = false;
        self.selected_view = None;
        self.local_search.clear();
    }
}

enum LaunchpadViewAction {
    Save,
    Rename(String),
    Delete(String),
}

fn launchpad_matches(row: &Value, search: &str) -> bool {
    search.is_empty() || ["title", "repo", "author", "source", "target", "key", "provider", "role", "number"]
        .iter().any(|key| s(row, key).to_lowercase().contains(search))
        || ["labels", "requested_reviewers"].into_iter().flat_map(|key| row[key].as_array().into_iter().flatten())
            .any(|value| value.as_str().is_some_and(|value| value.to_lowercase().contains(search)))
        || format!("#{}", s(row, "number")) == search
}

const PR_ATTENTION: [(&str, &str); 7] = [
    ("changes_requested", msg!("hosting-changes-requested")),
    ("review_needed", msg!("hosting-review-needed")),
    ("checks_blocked", msg!("hosting-checks-blocked")),
    ("merge_blocked", msg!("hosting-merge-blocked")),
    ("ready", msg!("hosting-ready")),
    ("draft", msg!("hosting-drafts")),
    ("unknown", msg!("hosting-status-unavailable")),
];

fn launchpad_attention(row: &Value) -> &str {
    row["attention"].as_str().filter(|status| PR_ATTENTION.iter().any(|(id, _)| id == status))
        .unwrap_or_else(|| if row["draft"] == true { "draft" } else { "unknown" })
}

fn launchpad_repository_groups(rows: &[Value]) -> std::collections::BTreeMap<&str, Vec<&Value>> {
    let mut groups = std::collections::BTreeMap::<&str, Vec<&Value>>::new();
    for row in rows {
        let name = row["repo"].as_str().filter(|name| !name.is_empty()).unwrap_or(tr!("hosting-unknown-repository"));
        groups.entry(name).or_default().push(row);
    }
    groups
}

fn launchpad_reviewer_groups(rows: &[Value]) -> std::collections::BTreeMap<String, Vec<&Value>> {
    let mut groups = std::collections::BTreeMap::<String, Vec<&Value>>::new();
    for row in rows {
        let Some(reviewers) = row["requested_reviewers"].as_array() else {
            groups.entry(tr!("hosting-reviewer-unavailable").into()).or_default().push(row);
            continue;
        };
        let reviewers: std::collections::BTreeSet<_> = reviewers.iter().filter_map(Value::as_str)
            .map(str::trim).filter(|name| !name.is_empty()).map(str::to_lowercase).collect();
        if reviewers.is_empty() {
            groups.entry(tr!("hosting-no-reviewers-requested").into()).or_default().push(row);
        }
        for reviewer in reviewers {
            groups.entry(format!("@{reviewer}")).or_default().push(row);
        }
    }
    groups
}

fn launchpad_workspace_matches(remotes: &[RemoteRepo], row: &Value, issue: bool) -> bool {
    let Ok(url) = url::Url::parse(&s(row, "url")) else { return false };
    remotes.iter().any(|remote| {
        if s(row, "provider") != remote.service {
            return false;
        }
        if !issue {
            return launchpad_pr_matches(remote, &url, row["number"].as_u64().unwrap_or(0));
        }
        let Ok(repo) = url::Url::parse(&remote.web) else { return false };
        let path = url.path().trim_end_matches('/');
        let folder = repo.path().trim_end_matches('/');
        repo.origin() == url.origin() && path.get(..folder.len()).is_some_and(|prefix| prefix.eq_ignore_ascii_case(folder))
            && path.get(folder.len()..).is_some_and(|suffix| suffix.starts_with('/'))
    })
}

const LAUNCHPAD_SERVICES: [&str; 10] = ["github", "github-enterprise", "gitlab", "gitlab-self", "bitbucket", "bitbucket-server", "azure", "jira", "jira-server", "trello"];

fn s(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn iso_age(iso: &str) -> (String, egui::Color32) {
    match chrono::DateTime::parse_from_rfc3339(iso) {
        Ok(t) => super::history::time_since(t.timestamp(), chrono::Local::now().timestamp()),
        Err(_) => (String::new(), p().fg3),
    }
}

pub fn issue_identity(i: &Value) -> String {
    let key = s(i, "key");
    serde_json::json!([s(i, "tracker"), s(i, "repo"), if key.is_empty() { Value::from(i["number"].as_u64().unwrap_or(0)) } else { Value::String(key) }]).to_string()
}

impl App {
    fn show_pull_request_stack(&mut self, current: StackRequest, parent: Option<StackRequest>, dependents: Vec<StackRequest>) {
        use super::dialogs::{Body, Dialog};
        let candidate = parent.as_ref().filter(|parent| current.can_retarget
            && matches!(current.provider.as_str(), "github" | "github-enterprise")
            && parent.target != current.source && !current.source_sha.is_empty()).map(|parent| parent.target.clone());
        let title = tr!("hosting-pull-request-stack", number = current.number);
        self.dialog = Some(Dialog::new(&title, Body::Custom(Box::new(move |app, ui| {
            let c = p();
            ui.label(egui::RichText::new(&current.title).font(crate::app::fonts::semibold(text::TITLE)));
            ui.add(egui::Label::new(egui::RichText::new(format!("{} → {}", current.source, current.target)).monospace().size(text::CODE).color(c.fg2)).wrap());
            for (label, entries) in [(tr!("hosting-parent"), parent.as_slice()), (tr!("hosting-dependents"), dependents.as_slice())] {
                if entries.is_empty() {
                    continue;
                }
                ui.add_space(crate::app::theme::space::MD);
                ui.label(egui::RichText::new(label).font(crate::app::fonts::semibold(text::SMALL)));
                for entry in entries {
                    if widgets::link(ui, &format!("#{}  {}", entry.number, entry.title), crate::app::theme::text::BODY).clicked() {
                        app.open_launchpad_pr(entry.url.clone(), entry.number, false);
                        return true;
                    }
                    ui.add(egui::Label::new(egui::RichText::new(format!("{} → {}", entry.source, entry.target)).monospace().size(text::CODE).color(c.fg2)).wrap());
                }
            }
            if let Some(target) = &candidate {
                ui.add_space(crate::app::theme::space::MD);
                if widgets::small(ui, Kind::Default, tr!("hosting-review-base-change")).clicked() {
                    app.review_pull_request_base(current.clone(), target.clone());
                    return true;
                }
            }
            false
        }))).width(540.0).cancel_label(tr!("hosting-close")));
    }

    fn review_pull_request_base(&mut self, current: StackRequest, target: String) {
        let active = self.active;
        self.spawn(move || {
            let review = hosting::review_stack_retarget(&current.provider, &current.repository, current.number, &target);
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if app.active != active || app.dialog.is_some() {
                    return;
                }
                let reviewed = match review {
                    Ok(reviewed) if reviewed.source == current.source && reviewed.source_sha == current.source_sha && reviewed.current_base == current.target => reviewed,
                    Ok(_) => return app.toast(false, tr!("hosting-the-pull-request-changed-refresh-launchpad")),
                    Err(error) => return app.toast(false, error),
                };
                let title = tr!("hosting-change-the-base-of-pull-request", number = current.number);
                let details = tr!("hosting-source-current-base-new-base", title = current.repository, source = reviewed.source, source_sha = reviewed.source_sha, current_base = reviewed.current_base, current_base_sha = reviewed.current_base_sha, requested_base = reviewed.requested_base, requested_base_sha = reviewed.requested_base_sha);
                app.dialog = Some(Dialog::confirm_with(&title, &details, tr!("hosting-change-base"), false, move |app, _| {
                    app.spawn(move || {
                        let result = hosting::apply_stack_retarget(&reviewed);
                        super::Msg::Apply(Box::new(move |app: &mut App| match result {
                            Ok(confirmed) => {
                                let note = if confirmed { tr!("hosting-pull-request-base-updated") }
                                    else { tr!("hosting-github-accepted-the-base-update-launchpad") };
                                app.toast(true, note);
                                if let Some(service) = LAUNCHPAD_SERVICES.iter().copied().find(|service| *service == current.provider) {
                                    app.want_launchpad(service, false, true);
                                }
                            }
                            Err(error) => app.toast(false, error),
                        }))
                    });
                }));
            }))
        });
    }
    fn named_launchpad_views(&self) -> Vec<NamedLaunchpadView> {
        let mut saved: Vec<NamedLaunchpadView> = self.settings.get("launchpadViews").unwrap_or_default();
        saved.sort_by_cached_key(|view| view.name.to_lowercase());
        saved
    }

    fn launchpad_view_menu(&mut self, ui: &mut Ui) -> Option<LaunchpadViewAction> {
        let mut action = None;
        let views = widgets::small(ui, widgets::Kind::Default, tr!("hosting-saved-views"));
        egui::Popup::menu(&views).show(|ui| {
            let saved = self.named_launchpad_views();
            let selected = saved.iter().find(|view| self.launchpad.selected_view.as_ref() == Some(&view.name));
            let current = self.launchpad.view();
            for view in &saved {
                let on = selected.is_some_and(|selected| selected.name == view.name) && view.view == current;
                if crate::app::ctxmenu::check_row(ui, &view.name, Some(on), true).clicked() {
                    self.launchpad.apply_view(view.view.clone());
                    self.launchpad.selected_view = Some(view.name.clone());
                    ui.close();
                }
            }
            if !saved.is_empty() {
                ui.separator();
            }
            if crate::app::ctxmenu::check_row(ui, tr!("hosting-save-current-view"), None, false).clicked() {
                action = Some(LaunchpadViewAction::Save);
                ui.close();
            }
            if let Some(selected) = selected {
                if crate::app::ctxmenu::check_row(ui, &tr!("hosting-rename", name = selected.name), None, false).clicked() {
                    action = Some(LaunchpadViewAction::Rename(selected.name.clone()));
                    ui.close();
                }
                if crate::app::ctxmenu::check_row(ui, &tr!("hosting-delete", name = selected.name), None, false).clicked() {
                    action = Some(LaunchpadViewAction::Delete(selected.name.clone()));
                    ui.close();
                }
            }
        });
        action
    }

    fn manage_launchpad_view(&mut self, action: LaunchpadViewAction) {
        let rename = match action {
            LaunchpadViewAction::Save => None,
            LaunchpadViewAction::Rename(name) => Some(name),
            LaunchpadViewAction::Delete(name) => {
                let summary = tr!("hosting-delete-the-saved-launchpad-view", name = name);
                self.dialog = Some(Dialog::confirm_with(tr!("hosting-delete-saved-view"), &summary, tr!("hosting-delete-view"), true, move |app, _| {
                    let mut views = app.named_launchpad_views();
                    views.retain(|view| view.name != name);
                    app.settings.set("launchpadViews", views);
                    if app.launchpad.selected_view.as_ref() == Some(&name) {
                        app.launchpad.selected_view = None;
                    }
                }));
                return;
            }
        };
        let filters = self.launchpad.view();
        let prefill = rename.as_deref().unwrap_or("").to_owned();
        let label = if rename.is_some() { tr!("hosting-rename-view") } else { tr!("hosting-save-view") };
        let existing: Vec<_> = self.named_launchpad_views().into_iter()
            .filter(|view| rename.as_ref() != Some(&view.name)).map(|view| view.name.to_lowercase()).collect();
        self.dialog = Some(Dialog::prompt(label, tr!("hosting-view-name"), &prefill, label, move |app, values| {
            let name = values.text("value").trim().to_owned();
            let mut saved = app.named_launchpad_views();
            if saved.iter().any(|view| rename.as_ref() != Some(&view.name) && view.name.to_lowercase() == name.to_lowercase()) {
                app.toast(false, tr!("hosting-a-saved-view-already-uses-this"));
                return;
            }
            if let Some(previous) = rename {
                let Some(view) = saved.iter_mut().find(|view| view.name == previous) else {
                    app.toast(false, tr!("hosting-this-saved-view-is-no-longer"));
                    return;
                };
                view.name = name.clone();
            } else {
                saved.push(NamedLaunchpadView { name: name.clone(), view: filters });
            }
            app.settings.set("launchpadViews", saved);
            app.launchpad.selected_view = Some(name);
        }).checked(move |values| {
            let text = values.text("value");
            let name = text.trim();
            if name.is_empty() {
                Some(String::new())
            } else if name.chars().count() > 48 || name.chars().any(char::is_control) {
                Some(tr!("hosting-use-up-to-48-characters-on").into())
            } else if existing.contains(&name.to_lowercase()) {
                Some(tr!("hosting-a-saved-view-already-uses-this").into())
            } else {
                None
            }
        }));
    }

    fn gitlab(&self) -> String {
        self.settings.string("gitlabHost", "")
    }

    /// Read the repository's recently merged pull requests once, for the Merged pills.
    pub(crate) fn want_merged_prs(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let h = self.hosted_mut(tab);
        if h.merged.is_some() {
            return;
        }
        h.merged = Some(Loaded::Loading);
        self.spawn(move || {
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| gitcraft_core::hosting::pull_requests_page(&remote, None, gitcraft_core::hosting::PullFilter::Merged));
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.hosted_mut(tab).merged = Some(match r {
                    Ok(page) => Loaded::Ready(page.items.into_iter().map(|pr| (pr.number, pr.source, pr.source_sha, pr.url)).collect()),
                    Err(e) => Loaded::Failed(e),
                });
            }))
        });
    }

    fn want_open_prs(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let h = self.hosted_mut(tab);
        match &h.open {
            Some(OpenPrCache::Loading { .. }) => return,
            Some(OpenPrCache::Cached { until, .. }) if *until > Instant::now() => return,
            _ => {}
        }
        let request = super::unique_id();
        let previous = match h.open.take() {
            Some(OpenPrCache::Cached { list, .. }) => list,
            _ => None,
        };
        h.open = Some(OpenPrCache::Loading { request, previous });
        let queries = self.open_pr_queries.clone();
        self.spawn(move || {
            let resolved = (|| {
                let repo = gitcraft_core::session::remote_of(&path, &gitlab).ok()?;
                let query = open_pr_query_key(&repo);
                let result = queries.read(&query, request, |cursor| {
                    let (items, next) = open_pr_pages(cursor, |cursor| hosting::pull_requests_page(&repo, cursor, hosting::PullFilter::Open))?;
                    let items = items.into_iter().map(|pr| OpenPr {
                        number: pr.number,
                        branch: pr.source,
                        sha: pr.source_sha,
                        remote: hosting::parse_remote(&pr.source_url, &gitlab),
                        url: pr.url,
                    }).collect();
                    Some((items, next))
                });
                let Some(result) = result else { return Some((Instant::now(), Some(query), None)); };
                let remotes = git::run(Path::new(&path), &["remote", "-v"]).stdout.lines()
                    .filter_map(|line| line.split_once('\t'))
                    .filter_map(|(name, url)| {
                        let remote = hosting::parse_remote(url.strip_suffix(" (fetch)")?, &gitlab)?;
                        Some((name.to_owned(), remote))
                    }).collect();
                let list = result.items.map(|items| OpenPrList { items, remotes, query: query.clone() });
                Some((result.until, Some(query), list))
            })();
            let (until, query, list) = resolved.unwrap_or_else(|| (Instant::now() + OPEN_PR_RETRY, None, None));
            super::Msg::Apply(Box::new(move |app: &mut App| app.open_prs_loaded(tab, request, until, query.as_deref(), list)))
        });
    }

    fn open_prs_loaded(&mut self, tab: u64, request: u64, until: Instant, query: Option<&str>, list: Option<OpenPrList>) {
        let current_query = self.open_pr_queries.is_current(request, query);
        let Some(h) = self.hosted.get_mut(&tab) else { return };
        if !matches!(h.open, Some(OpenPrCache::Loading { request: current, .. }) if current == request) {
            return;
        }
        let previous = match h.open.take() {
            Some(OpenPrCache::Loading { previous, .. }) => previous.filter(|list| query.is_some_and(|query| list.query == query)),
            _ => None,
        };
        h.open = Some(if current_query {
            OpenPrCache::Cached { until, list: list.or(previous) }
        } else {
            OpenPrCache::Cached { until: Instant::now(), list: previous }
        });
    }

    pub(super) fn invalidate_open_prs(&mut self, tab: u64) {
        let query = self.hosted.get(&tab).and_then(|hosted| {
            hosted.open.as_ref().and_then(OpenPrCache::list).map(|list| list.query.clone()).or_else(|| {
                let Some(Loaded::Ready(Some(remote))) = &hosted.remote else { return None; };
                Some(format!("{}\0{}\0{}", remote["service"].as_str()?, remote["host"].as_str()?, remote["path"].as_str()?))
            })
        });
        if let Some(hosted) = self.hosted.get_mut(&tab) {
            hosted.open = hosted.open.take().and_then(OpenPrCache::expire);
        }
        if let Some(query) = query {
            self.invalidate_open_pr_query(&query);
        } else if self.open_pr_queries.has_queries() || self.hosted.values().any(|hosted| hosted.open.is_some()) {
            let Some(path) = self.repo(tab).map(|repo| repo.path.clone()) else { return; };
            let gitlab = self.gitlab();
            self.spawn(move || {
                let remote = gitcraft_core::session::try_remote_of(&path, &gitlab).ok().flatten();
                super::Msg::Apply(Box::new(move |app: &mut App| {
                    if let Some(remote) = remote {
                        app.invalidate_open_pr_query(&open_pr_query_key(&remote));
                    }
                }))
            });
        }
    }

    fn invalidate_open_pr_query(&mut self, query: &str) {
        self.open_pr_queries.invalidate(Some(query));
        for hosted in self.hosted.values_mut() {
            if hosted.open.as_ref().and_then(OpenPrCache::list).is_some_and(|list| list.query == query) {
                hosted.open = hosted.open.take().and_then(OpenPrCache::expire);
            }
        }
    }

    /// The open pull requests read for `tab`'s current remote, without asking for them again (for menus). Only a
    /// current list counts: the previous list kept while a reload runs, or one expired by a remote change, may
    /// belong to another remote.
    pub(super) fn cached_open_prs(&self, tab: u64) -> Option<&OpenPrList> {
        match self.hosted.get(&tab).and_then(|h| h.open.as_ref()) {
            Some(OpenPrCache::Cached { until, list }) if *until > Instant::now() => list.as_ref(),
            _ => None,
        }
    }

    pub(super) fn graph_open_prs(&self, tab: u64, ui: &Ui, later: &mut Vec<Later>) -> Option<&OpenPrList> {
        match self.hosted.get(&tab).and_then(|h| h.open.as_ref()) {
            Some(OpenPrCache::Loading { previous, .. }) => previous.as_ref(),
            Some(OpenPrCache::Cached { until, list }) if *until > Instant::now() => {
                ui.ctx().request_repaint_after(until.saturating_duration_since(Instant::now()));
                list.as_ref()
            }
            previous => {
                later.push(Box::new(move |app| app.want_open_prs(tab)));
                previous.and_then(OpenPrCache::list)
            }
        }
    }

    /// The merged pull request whose source was `branch` or ended at commit `sha`: its number and URL. Asks for the
    /// list the first time.
    pub(crate) fn merged_pr(&self, tab: u64, branch: Option<&str>, sha: Option<&str>, later: &mut Vec<Later>) -> Option<(u64, String)> {
        match self.hosted.get(&tab).and_then(|h| h.merged.as_ref()) {
            None => {
                later.push(Box::new(move |app| app.want_merged_prs(tab)));
                None
            }
            Some(Loaded::Ready(list)) => list
                .iter()
                .find(|(_, source, source_sha, _)| branch.is_some_and(|b| !b.is_empty() && source == b) || sha.is_some_and(|s| !s.is_empty() && source_sha == s))
                .map(|(n, _, _, url)| (*n, url.clone())),
            _ => None,
        }
    }

    /// A "Merged #N" pill for `branch` (or commit `sha`) when its pull request was merged; it opens the pull request.
    pub(crate) fn merged_pill(&self, ui: &mut Ui, tab: u64, branch: Option<&str>, sha: Option<&str>, later: &mut Vec<Later>) {
        let Some((number, url)) = self.merged_pr(tab, branch, sha, later) else { return };
        let label = tr!("hosting-merged", number = number);
        let galley = widgets::badge_galley(ui, &label, widgets::Tone::Merged);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(widgets::badge_width(&galley), 16.0), Sense::hover());
        let resp = widgets::clickable(ui, rect, ui.scope_id().with(("merged_pill", number)), egui::Role::Link, &label, CornerRadius::same(crate::app::theme::radius::pill(rect.height())));
        widgets::paint_badge(ui.painter(), rect.left_center(), galley, widgets::Tone::Merged);
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.tip(tr!("hosting-its-pull-request-was-merged-click")).clicked() {
            later.push(Box::new(move |app| app.open_url(&url)));
        }
    }

    fn hosted_mut(&mut self, tab: u64) -> &mut Hosted {
        self.hosted.entry(tab).or_default()
    }

    /// A service was connected or disconnected: read the hosted lists again.
    pub(crate) fn hosting_changed(&mut self) {
        self.hosted.clear();
        self.hosted_cache.clear();
        self.hosted_request = super::unique_id();
        self.open_pr_queries.invalidate(None);
        self.reset_launchpad();
    }

    /// A workspace's repositories changed: reload the Launchpad filter built from it.
    pub(super) fn workspace_members_changed(&mut self, id: &str) {
        if self.launchpad.workspace == id {
            self.launchpad.workspace_remotes = None;
            // Reject replies for the previous membership before the next draw requests a reload.
            self.launchpad.workspace_request = 0;
        }
    }

    fn want_remote(&mut self, tab: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let h = self.hosted_mut(tab);
        if h.remote.is_some() {
            return;
        }
        h.remote = Some(Loaded::Loading);
        self.spawn(move || {
            let r = gitcraft_core::session::remote_of(&path, &gitlab).ok().and_then(|r| serde_json::to_value(r).ok());
            super::Msg::Apply(Box::new(move |app: &mut App| app.hosted_mut(tab).remote = Some(Loaded::Ready(r))))
        });
    }

    fn want_prs(&mut self, tab: u64, more: bool) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let h = self.hosted_mut(tab);
        if h.prs.loading || (h.prs.started && !more) {
            return;
        }
        h.prs.loading = true;
        h.prs.started = true;
        h.prs.request = super::unique_id();
        let request = h.prs.request;
        let cursor = if more { h.prs.cursor.clone() } else { None };
        let filter = if h.filter.is_empty() { "open".to_owned() } else { h.filter.clone() };
        let wanted = filter.clone();
        self.spawn(move || {
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| {
                let f: gitcraft_core::hosting::PullFilter = serde_json::from_value(Value::String(filter)).unwrap_or_default();
                gitcraft_core::hosting::pull_requests_page(&remote, cursor.as_deref(), f)
            });
            super::Msg::Apply(Box::new(move |app: &mut App| {
                let h = app.hosted_mut(tab);
                if (if h.filter.is_empty() { "open" } else { h.filter.as_str() }) != wanted || h.prs.request != request {
                    return;
                }
                h.prs.loading = false;
                match r {
                    Ok(page) => {
                        for pr in page.items {
                            let v = serde_json::to_value(pr).unwrap_or_default();
                            if !h.prs.items.iter().any(|x| x["number"] == v["number"]) {
                                h.prs.items.push(v);
                            }
                        }
                        h.prs.cursor = page.cursor;
                        h.prs.error = None;
                    }
                    Err(e) => h.prs.error = Some(e),
                }
            }))
        });
    }

    fn issue_source(&self, tab: u64) -> Option<IssueSource> {
        let path = self.repo(tab)?.path.clone();
        Some(IssueSource {
            profile: self.settings.active_profile_id().to_owned(),
            tracker: self.repo_pref(&path, "tracker"),
            path,
            gitlab: self.gitlab(),
            integrations: self.settings.get("integrations"),
        })
    }

    pub(super) fn invalidate_stale_issues(&mut self) {
        let stale: Vec<_> = self.hosted.iter().filter_map(|(&tab, h)| {
            (h.issue_source.is_some() && h.issue_source != self.issue_source(tab)).then_some(tab)
        }).collect();
        for tab in stale {
            let h = self.hosted_mut(tab);
            h.issues = List::default();
            h.issue_source = None;
        }
    }

    fn want_issues(&mut self, tab: u64, more: bool) {
        self.sync_backend();
        let Some(source) = self.issue_source(tab) else { return };
        let config = self.hosting_config();
        let path = source.path.clone();
        let gitlab = source.gitlab.clone();
        let tracker: Option<gitcraft_core::hosting::Tracker> = source.tracker.clone().and_then(|v| serde_json::from_value(v).ok());
        let h = self.hosted_mut(tab);
        if h.issue_source.as_ref() != Some(&source) {
            h.issues = List::default();
            h.issue_source = Some(source);
        }
        if h.issues.loading || (h.issues.started && !more) {
            return;
        }
        let request = super::unique_id();
        h.issues.request = request;
        h.issues.loading = true;
        h.issues.started = true;
        let cursor = if more { h.issues.cursor.clone() } else { None };
        self.spawn(move || {
            // Never override process-wide hosting or token synchronization with
            // an older endpoint. Drop queued work after a provider change.
            if gitcraft_core::hosting::config() != config {
                return super::Msg::Apply(Box::new(move |app: &mut App| {
                    if let Some(h) = app.hosted.get_mut(&tab) && h.issues.request == request {
                        h.issues = List::default();
                        h.issue_source = None;
                    }
                }));
            }
            let r = gitcraft_core::pagination::one_page(cursor, || match tracker.filter(|t| !t.kind.is_empty()) {
                Some(t) => gitcraft_core::hosting::tracker_issues(&t, false),
                None => gitcraft_core::hosting::issues(&gitcraft_core::session::remote_of(&path, &gitlab)?),
            });
            super::Msg::Apply(Box::new(move |app: &mut App| {
                let source = app.issue_source(tab);
                let Some(h) = app.hosted.get_mut(&tab) else { return };
                if h.issues.request != request || h.issue_source != source { return; }
                h.issues.loading = false;
                match r {
                    Ok(page) => {
                        for i in page.items {
                            let v = serde_json::to_value(i).unwrap_or_default();
                            if !h.issues.items.iter().any(|x| issue_identity(x) == issue_identity(&v)) {
                                h.issues.items.push(v);
                            }
                        }
                        h.issues.cursor = page.cursor;
                        h.issues.error = None;
                    }
                    Err(e) => h.issues.error = Some(e),
                }
            }))
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn hosted_section(&self, show_issues: bool, ui: &mut Ui, tab: u64, r: &RepoTab, open: bool, filter: &str, later: &mut Vec<Later>) -> bool {
        let c = p();
        let h = self.hosted.get(&tab);
        if h.and_then(|h| h.remote.as_ref()).is_none() {
            later.push(Box::new(move |app| app.want_remote(tab)));
        }
        let remote = h.and_then(|h| match &h.remote {
            Some(Loaded::Ready(r)) => r.clone(),
            _ => None,
        });
        let on = remote.is_some();
        let provider = remote.as_ref().map(|r| s(r, "provider")).unwrap_or_default();
        let service = remote.as_ref().map(|r| s(r, "service")).unwrap_or_default();
        let service_label = match provider.as_str() {
            "gitlab" => "GitLab",
            "bitbucket" => "Bitbucket",
            "azure" => "Azure DevOps",
            "gitea" if service == "codeberg" => "Codeberg",
            "gitea" if service == "forgejo" => "Forgejo",
            "gitea" => "Gitea",
            _ => "GitHub",
        };
        let empty = List::default();
        let prs = h.map_or(&empty, |h| &h.prs);
        let issues = h.map_or(&empty, |h| &h.issues);
        let head = r.view.as_ref().and_then(|v| v.data.head_branch.clone());
        // The panel's filter narrows the loaded rows too, as it does the other sections.
        let needle = filter.trim().to_lowercase();
        let matches = |text: String| needle.is_empty() || text.to_lowercase().contains(&needle);
        let note = |ui: &mut Ui, list: &List| {
            if !on {
                super::left::section_note(ui, tr!("hosting-this-repositorys-remote-is-outside-the"));
            } else if list.loading && list.items.is_empty() {
                super::left::section_note(ui, tr!("hosting-loading"));
            } else if let Some(e) = &list.error {
                super::left::section_note(ui, e);
            }
        };
        // Both workers resolve the remote themselves, so an explicit open
        // can start immediately even while sidebar discovery is in flight.
        let discovering = matches!(h.and_then(|h| h.remote.as_ref()), None | Some(Loaded::Loading));
        let requested = |clicked: bool, refresh: bool, list: &List| !list.loading && ((!list.started && !open && clicked && (on || discovering)) || refresh);
        let (clicked, refresh);
        if !show_issues {
            let title = if provider == "gitlab" { tr!("hosting-merge-requests-heading") } else { tr!("hosting-pull-requests-heading") };
            let mut action = |ui: &mut Ui| {
                if let Some(b) = head.clone() {
                    later.push(Box::new(move |app| app.start_pull_request(tab, &b)));
                }
                let _ = ui;
            };
            let pr_action = (on && head.is_some()).then_some((Icon::Plus, tr!("hosting-start-a-pull-request")));
            let refresh_tip = if provider == "gitlab" { tr!("hosting-refresh-merge-requests") } else { tr!("hosting-refresh-pull-requests") };
            (clicked, _, refresh) = super::left::section_head(ui, title, Icon::GitPullRequest, Some(prs.items.len()), open, (open && on).then_some((refresh_tip, prs.loading)), pr_action, &mut action);
            if requested(clicked, refresh, prs) {
                later.push(Box::new(move |app| {
                    app.hosted_mut(tab).prs = List::default();
                    app.want_prs(tab, false);
                }));
            }
            if open {
                if on {
                    // A child of the section: a gap under the header, the rows' indent and height.
                    ui.add_space(crate::app::theme::space::XS);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().interact_size.y = crate::app::theme::size::CONTROL_SM;
                        ui.add_space(super::left::child_indent(1));
                        let current = h.map(|h| h.filter.clone()).filter(|f| !f.is_empty()).unwrap_or_else(|| "open".into());
                        let options = [("open", tr!("hosting-open")), ("closed", tr!("hosting-closed")), ("merged", tr!("hosting-merged-2")), ("mine", tr!("hosting-created-by-me")), ("reviewRequested", tr!("hosting-review-requested"))];
                        let shown = options.iter().find(|(v, _)| *v == current).map_or(tr!("hosting-open"), |(_, l)| *l);
                        let mut selected = current.clone();
                        let width = (ui.available_width() - super::left::ROW_PAD).max(80.0);
                        crate::app::widgets::combo(("pr_filter", tab)).selected_text(shown).width(width).show_ui(ui, |ui| {
                            for (v, l) in options {
                                ui.selectable_value(&mut selected, v.to_owned(), l);
                            }
                        });
                        let chosen = (selected != current).then_some(selected);
                        if let Some(f) = chosen {
                            later.push(Box::new(move |app| {
                                let h = app.hosted_mut(tab);
                                h.filter = f;
                                h.prs = List::default();
                                app.want_prs(tab, false);
                            }));
                        }
                    });
                    ui.add_space(crate::app::theme::space::XS);
                }
                note(ui, prs);
                for pr in prs.items.iter().filter(|pr| matches(format!("{} #{} {} {} {}", s(pr, "title"), pr["number"].as_u64().unwrap_or(0), s(pr, "author"), s(pr, "source"), s(pr, "target")))) {
                    let number = pr["number"].as_u64().unwrap_or(0);
                    let draft = pr["draft"].as_bool().unwrap_or(false);
                    let label = s(pr, "title");
                    let resp = super::left::section_row(ui, 1, Icon::GitPullRequest, &label, Some(&format!("#{number}")), Some(if draft { c.fg3 } else { GOOD })).tip(tr!("hosting-pull-request-tip", source = s(pr, "source"), target = s(pr, "target"), author = s(pr, "author")));
                    if resp.clicked() {
                        later.push(Box::new(move |app| app.open_pr(tab, number)));
                    }
                    let url = s(pr, "url");
                    let sl = service_label;
                    ctxmenu::attach_row(ui, &resp, false, later, || vec![item(tr!("hosting-view-pull-request"), move |app| app.open_pr(tab, number)), item(tr!("hosting-view-on", service = sl), move |app| app.open_url(&url))]);
                }
                if prs.cursor.is_some() {
                    let label = if prs.loading { tr!("hosting-loading-more") } else { tr!("hosting-load-more-pull-requests") };
                    if ui.add_enabled_ui(!prs.loading, |ui| super::left::section_action_row(ui, 1, Icon::ArrowDown, label)).inner.clicked() {
                        later.push(Box::new(move |app| app.want_prs(tab, true)));
                    }
                }
                if on && prs.started && !prs.loading && prs.error.is_none() && prs.items.is_empty() {
                    super::left::section_note(ui, if prs.cursor.is_some() { tr!("hosting-no-matching-pull-requests-on-the") } else { tr!("hosting-no-matching-pull-requests") });
                }
            }
        } else {
            (clicked, _, refresh) = super::left::section_head(ui, tr!("hosting-issues-heading"), Icon::CircleDot, Some(issues.items.len()), open, (open && on).then_some((tr!("hosting-refresh-issues"), issues.loading)), None, &mut |_| {});
            // A restored expansion is layout state, not a request to contact
            // the tracker. An explicit open or Refresh starts the first read.
            if requested(clicked, refresh, issues) {
                later.push(Box::new(move |app| {
                    app.hosted_mut(tab).issues = List::default();
                    app.want_issues(tab, false);
                }));
            }
            if open {
                note(ui, issues);
                for i in issues.items.iter().filter(|i| matches(format!("{} #{} {} {}", s(i, "title"), i["number"].as_u64().unwrap_or(0), s(i, "key"), i["labels"].as_array().map(|l| l.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")).unwrap_or_default()))) {
                    let key = s(i, "key");
                    let label = if key.is_empty() { format!("#{}", i["number"].as_u64().unwrap_or(0)) } else { key };
                    let resp = super::left::section_row(ui, 1, Icon::CircleDot, &s(i, "title"), Some(&label), Some(GOOD)).tip(i["labels"].as_array().map(|l| l.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default());
                    let id = issue_identity(i);
                    if resp.clicked() {
                        let id = id.clone();
                        later.push(Box::new(move |app| app.open_issue(tab, &id)));
                    }
                    let (url, issue) = (s(i, "url"), i.clone());
                    let sl = service_label;
                    ctxmenu::attach_row(ui, &resp, false, later, || {
                        let id2 = id.clone();
                        let (number, title) = (if s(&issue, "key").is_empty() { issue["number"].as_u64().unwrap_or(0).to_string() } else { s(&issue, "key") }, s(&issue, "title"));
                        vec![
                            item(tr!("hosting-view-issue"), move |app| app.open_issue(tab, &id2)),
                            item(tr!("hosting-start-an-agent-session"), move |app| app.start_agent_for_issue(tab, &number, &title)),
                            item(tr!("hosting-create-branch-for-this-issue"), move |app| app.branch_from_issue(tab, &issue)),
                            item(tr!("hosting-view-issue-in", service = sl), move |app| app.open_url(&url)),
                        ]
                    });
                }
                if issues.cursor.is_some() {
                    let label = if issues.loading { tr!("hosting-loading-more") } else { tr!("hosting-load-more-issues") };
                    if ui.add_enabled_ui(!issues.loading, |ui| super::left::section_action_row(ui, 1, Icon::ArrowDown, label)).inner.clicked() {
                        later.push(Box::new(move |app| app.want_issues(tab, true)));
                    }
                }
                if on && issues.started && !issues.loading && issues.error.is_none() && issues.items.is_empty() {
                    super::left::section_note(ui, tr!("hosting-no-open-issues"));
                }
            }
        }
        clicked
    }

    pub(crate) fn open_pr(&mut self, tab: u64, number: u64) {
        if let Some(r) = self.repo_mut(tab) {
            r.ui.pr = Some(number);
            r.ui.issue = None;
            r.ui.diff = None;
            r.ui.history = None;
        }
    }

    pub(crate) fn open_issue(&mut self, tab: u64, id: &str) {
        if let Some(r) = self.repo_mut(tab) {
            r.ui.issue = Some(id.to_owned());
            r.ui.pr = None;
            r.ui.diff = None;
            r.ui.history = None;
        }
    }

    pub(crate) fn branch_from_issue(&mut self, tab: u64, issue: &Value) {
        let key = s(issue, "key");
        let title = s(issue, "title");
        let number = issue["number"].as_u64().unwrap_or(0);
        let name = if key.is_empty() {
            gitcraft_core::hosting::branch_for_issue(number, &title)
        } else {
            let slug: String = title.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
            let slug: String = slug.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-").chars().take(45).collect();
            format!("{}-{slug}", key.to_lowercase())
        };
        let label = if key.is_empty() { format!("#{number}") } else { key };
        let mut d = Dialog::prompt(&tr!("hosting-create-a-branch-for", issue = label), tr!("hosting-branch-name"), &name, tr!("hosting-create-and-checkout"), move |app, v| app.act(tab, Action::CreateBranch { name: v.text("value").trim().to_owned(), at: None, checkout: true }));
        d.check = Some(Box::new(|v| v.text("value").trim().is_empty().then(String::new)));
        self.dialog = Some(d);
    }

    fn want_pr(&mut self, tab: u64, number: u64, again: bool) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let h = self.hosted_mut(tab);
        if h.pr.contains_key(&number) && !again {
            return;
        }
        h.pr.entry(number).or_insert(Loaded::Loading);
        self.spawn(move || {
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| gitcraft_core::hosting::pull_request_details(&remote, number)).map(|d| serde_json::to_value(d).unwrap_or_default());
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.hosted_mut(tab).pr.insert(number, match r {
                    Ok(v) => Loaded::Ready(v),
                    Err(e) => Loaded::Failed(e),
                });
            }))
        });
    }

    fn want_comments(&mut self, tab: u64, key: String, more: bool, issue: bool, number: u64) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let list = self.hosted_mut(tab).comments.entry(key.clone()).or_default();
        if list.loading || (list.started && !more) {
            return;
        }
        list.loading = true;
        list.started = true;
        let cursor = if more { list.cursor.clone() } else { None };
        self.spawn(move || {
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| gitcraft_core::pagination::one_page(cursor, || if issue { gitcraft_core::hosting::issue_comments(&remote, number) } else { gitcraft_core::hosting::comments(&remote, number) }));
            super::Msg::Apply(Box::new(move |app: &mut App| {
                let list = app.hosted_mut(tab).comments.entry(key).or_default();
                list.loading = false;
                match r {
                    Ok(page) => {
                        list.items.extend(page.items.into_iter().map(|c| serde_json::to_value(c).unwrap_or_default()));
                        list.cursor = page.cursor;
                        list.error = None;
                    }
                    Err(e) => list.error = Some(e),
                }
            }))
        });
    }

    /// CI checks for a commit (folded until opened).
    pub(crate) fn commit_checks(&self, ui: &mut Ui, tab: u64, _path: &str, sha: &str, later: &mut Vec<Later>) {
        self.checks_ui(ui, tab, sha, None, None, later);
    }

    fn checks_ui(&self, ui: &mut Ui, tab: u64, sha: &str, number: Option<u64>, remote: Option<String>, later: &mut Vec<Later>) {
        let c = p();
        let key = format!("{sha}|{number:?}|{remote:?}");
        let open_id = ui.scope_id().with(("checks_open", &key));
        let mut open: bool = ui.data(|d| d.get_temp(open_id)).unwrap_or(false);
        let state = self.hosted.get(&tab).and_then(|h| h.checks.get(&key));
        let count = match state {
            Some(Loaded::Ready(l)) if !l.is_empty() => format!(" ({})", l.len()),
            _ => String::new(),
        };
        ui.add_space(crate::app::theme::space::XS);
        ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::click());
            widgets::chevron(ui, r, open, 12.0, c.fg2);
            let l = ui.add(egui::Label::new(egui::RichText::new(format!("{}{count}", tr!("hosting-checks"))).size(text::SMALL).color(c.fg2)).sense(Sense::click()));
            if resp.clicked() || l.clicked() {
                open = !open;
            }
        });
        ui.data_mut(|d| d.insert_temp(open_id, open));
        if !open {
            return;
        }
        match state {
            None => {
                let (k, sha, remote) = (key.clone(), sha.to_owned(), remote.clone());
                later.push(Box::new(move |app| app.want_checks(tab, k, sha, number, remote)));
                ui.label(egui::RichText::new(tr!("hosting-loading-checks")).size(text::SMALL).color(c.fg2));
            }
            Some(Loaded::Loading) => {
                ui.label(egui::RichText::new(tr!("hosting-loading-checks")).size(text::SMALL).color(c.fg2));
            }
            Some(Loaded::Failed(e)) => {
                ui.add(egui::Label::new(egui::RichText::new(e).size(text::SMALL).color(c.fg2)).wrap());
            }
            Some(Loaded::Ready(list)) => {
                if list.is_empty() {
                    ui.label(egui::RichText::new(tr!("hosting-no-checks-were-reported")).size(text::SMALL).color(c.fg2));
                }
                for check in list {
                    ui.horizontal(|ui| {
                        let state = s(check, "state");
                        let color = match state.as_str() {
                            "passed" => GOOD,
                            "failed" => BAD,
                            _ => c.fg3,
                        };
                        ui.label(egui::RichText::new(&state).size(text::SMALL).color(color));
                        let url = s(check, "url");
                        let name = s(check, "name");
                        let ok_url = url::Url::parse(&url).ok().filter(|u| u.scheme() == "https" && u.username().is_empty() && u.password().is_none());
                        if let Some(u) = ok_url {
                            if widgets::link(ui, &name, crate::app::theme::text::SMALL).clicked() {
                                let u = u.to_string();
                                later.push(Box::new(move |app| app.open_url(&u)));
                            }
                        } else {
                            ui.label(egui::RichText::new(&name).size(text::SMALL).color(c.fg2));
                        }
                    });
                }
            }
        }
        if !matches!(state, None | Some(Loaded::Loading)) && widgets::button(ui, widgets::Kind::Default, None, tr!("hosting-refresh-checks"), crate::app::theme::size::CONTROL_SM, true).clicked() {
            let k = key.clone();
            later.push(Box::new(move |app| {
                app.hosted_mut(tab).checks.remove(&k);
            }));
        }
    }

    fn want_checks(&mut self, tab: u64, key: String, sha: String, number: Option<u64>, remote_name: Option<String>) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let h = self.hosted_mut(tab);
        if h.checks.contains_key(&key) {
            return;
        }
        h.checks.insert(key.clone(), Loaded::Loading);
        self.spawn(move || {
            let r = (|| {
                let remote = match remote_name {
                    Some(name) => {
                        let o = gitcraft_core::git::run(Path::new(&path), &["remote", "get-url", "--", &name]);
                        if !o.ok {
                            return Err(o.message());
                        }
                        gitcraft_core::hosting::parse_remote(o.stdout.trim(), &gitlab).ok_or(tr!("hosting-this-branchs-remote-is-outside-the"))?
                    }
                    None => gitcraft_core::session::remote_of(&path, &gitlab)?,
                };
                gitcraft_core::hosting::commit_checks(&remote, &sha, number)
            })()
            .map(|l| l.into_iter().map(|c| serde_json::to_value(c).unwrap_or_default()).collect::<Vec<_>>());
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.hosted_mut(tab).checks.insert(key, match r {
                    Ok(l) => Loaded::Ready(l),
                    Err(e) => Loaded::Failed(e),
                });
            }))
        });
    }

    pub(crate) fn pr_view(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, number: u64, later: &mut Vec<Later>) {
        let c = p();
        if r.pr_ui.number != number {
            r.pr_ui = PrUi { number, ..Default::default() };
        }
        let h = self.hosted.get(&tab);
        let pr = match h.and_then(|h| h.pr.get(&number)) {
            Some(Loaded::Ready(v)) => Some(v.clone()),
            None => {
                later.push(Box::new(move |app| app.want_pr(tab, number, false)));
                None
            }
            _ => None,
        };
        if h.and_then(|h| h.remote.as_ref()).is_none() {
            later.push(Box::new(move |app| app.want_remote(tab)));
        }
        let service = h.and_then(|h| match &h.remote {
            Some(Loaded::Ready(Some(r))) => Some(s(r, "service")),
            _ => None,
        }).unwrap_or_default();
        let w = ui.available_width();
        let (bar, _) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::BAR), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, c.toolbar.gamma_multiply(0.6));
        ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        icons::paint(ui, Rect::from_min_size(pos2(bar.left() + 12.0, bar.center().y - 7.0), Vec2::splat(14.0)), Icon::GitPullRequest, 14.0, GOOD);
        let title = format!("#{number} {}", pr.as_ref().map(|p| s(p, "title")).unwrap_or_default());
        let g = widgets::fit(ui, &title, super::fonts::semibold(text::BODY), c.white(1.0), w - 110.0);
        ui.painter().galley(pos2(bar.left() + 34.0, bar.center().y - g.size().y / 2.0), g, c.white(1.0));
        let mut close = false;
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(8.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        if widgets::icon_button(&mut right, Icon::X, 16.0, tr!("hosting-close-esc")).clicked() {
            close = true;
        }
        if let Some(prv) = &pr
            && widgets::icon_button(&mut right, Icon::ExternalLink, 14.0, tr!("hosting-open-in-browser")).clicked()
        {
            let u = s(prv, "url");
            later.push(Box::new(move |app| app.open_url(&u)));
        }
        if !ui.ctx().egui_wants_keyboard_input() && !super::dialog_open(ui.ctx()) && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }
        if close {
            r.ui.pr = None;
            return;
        }
        let Some(pr) = pr else {
            let text = match h.and_then(|h| h.pr.get(&number)) {
                Some(Loaded::Failed(e)) => e.clone(),
                _ => tr!("hosting-loading").into(),
            };
            ui.add_space(crate::app::theme::space::LG);
            ui.horizontal(|ui| {
                ui.add_space(crate::app::theme::space::LG);
                ui.label(egui::RichText::new(text).size(text::BODY).color(c.fg3));
            });
            return;
        };
        let v = r.view.as_ref().expect("view");
        let pu = &mut r.pr_ui;
        let methods: Vec<String> = pr["merge_methods"].as_array().map(|a| a.iter().filter_map(|m| m.as_str().map(str::to_owned)).collect()).filter(|m: &Vec<String>| !m.is_empty()).unwrap_or_else(|| if service == "bitbucket-server" { vec!["default".into()] } else { Vec::new() });
        let selected = if methods.contains(&pu.method) { pu.method.clone() } else { methods.first().cloned().unwrap_or_default() };
        let method_label = |m: &str| match m {
            "default" => tr!("hosting-server-default"),
            "unsquashed" => tr!("hosting-merge-without-squashing"),
            "merge" => tr!("hosting-merge-commit"),
            "squash" => tr!("hosting-squash-and-merge"),
            "rebase" => tr!("hosting-rebase-and-merge"),
            "fast_forward" => tr!("hosting-fast-forward"),
            "rebase_merge" => tr!("hosting-rebase-with-merge-commit"),
            other => if other.is_empty() { "" } else { tr!("hosting-merge") },
        };
        let draft = pr["draft"].as_bool().unwrap_or(false);
        let merge_status = pr["merge_status"].as_str().map(str::to_owned).or_else(|| draft.then(|| tr!("hosting-draft-pull-requests-cannot-be-merged").into()));
        let source_sha = s(&pr, "source_sha");
        let (source, target) = (s(&pr, "source"), s(&pr, "target"));
        let state = s(&pr, "state").to_lowercase();
        let merged_source = match &pu.merged {
            Some((n, src, sha)) if *n == number => Some((src.clone(), sha.clone())),
            _ if !source_sha.is_empty() && (state == "merged" || state == "completed") => Some((source.clone(), source_sha.clone())),
            _ => None,
        };
        let local_source = merged_source.as_ref().is_some_and(|(src, sha)| v.data.head_branch.as_ref() != Some(src) && v.data.refs.iter().any(|x| x.kind == gitcraft_core::git::RefKind::Local && &x.name == src && &x.sha == sha));
        let url = s(&pr, "url");
        egui::ScrollArea::vertical().id_salt(("pr", tab, number)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::same(crate::app::theme::space::LG as i8)).show(ui, |ui| {
                ui.set_width(w - 32.0);
                ui.spacing_mut().item_spacing = vec2(crate::app::theme::space::SM, crate::app::theme::space::SM);
                ui.horizontal_wrapped(|ui| {
                    widgets::avatar_url(ui, 20.0, &s(&pr, "author"), &s(&pr, "avatar"), &service);
                    ui.label(egui::RichText::new(s(&pr, "author")).size(text::SMALL).color(c.white(1.0)));
                    ui.label(egui::RichText::new(tr!("hosting-wants-to-merge")).size(text::SMALL).color(c.fg2));
                    let pill = |ui: &mut Ui, t: &str| {
                        egui::Frame::new().fill(c.white(0.1)).corner_radius(CornerRadius::same(crate::app::theme::radius::SM)).inner_margin(egui::Margin::symmetric(6, 1)).show(ui, |ui| {
                            ui.label(egui::RichText::new(t).monospace().size(text::CODE).color(c.white(1.0)));
                        });
                    };
                    pill(ui, &source);
                    ui.label(egui::RichText::new(tr!("hosting-into-target-branch")).size(text::SMALL).color(c.fg2));
                    pill(ui, &target);
                    if draft {
                        widgets::badge(ui, tr!("hosting-draft"), widgets::Tone::Neutral);
                    }
                    let (age, color) = iso_age(&s(&pr, "updated"));
                    ui.label(egui::RichText::new(tr!("hosting-updated")).size(text::SMALL).color(c.fg2));
                    ui.label(egui::RichText::new(age).size(text::SMALL).color(color));
                });
                ui.add_space(crate::app::theme::space::SM);
                ui.horizontal_wrapped(|ui| {
                    if widgets::small(ui, Kind::Default, &tr!("hosting-checkout", source = source)).tip(tr!("hosting-check-out-this-pull-request-s")).clicked() && !pu.busy {
                        later.push(Box::new(move |app| app.checkout_pr(tab, number)));
                    }
                    if merged_source.is_none() && !methods.is_empty() {
                        crate::app::widgets::combo(("merge_method", number)).selected_text(method_label(&selected)).show_ui(ui, |ui| {
                            for m in &methods {
                                if ui.selectable_label(*m == selected, method_label(m)).clicked() {
                                    pu.method = m.clone();
                                }
                            }
                        });
                    }
                    if merged_source.is_none() {
                        let enabled = !pu.busy && merge_status.is_none() && !selected.is_empty();
                        if widgets::button(ui, Kind::Success, None, tr!("hosting-merge-pull-request"), crate::app::theme::size::CONTROL_SM, enabled).tip(merge_status.clone().unwrap_or_default()).clicked() {
                            let (m, sha, squash, src, tgt) = (selected.clone(), source_sha.clone(), pu.squash.trim().to_owned(), source.clone(), target.clone());
                            let label = if m == "default" { tr!("hosting-server-default-strategy").to_owned() } else { method_label(&m).to_owned() };
                            later.push(Box::new(move |app| {
                                app.dialog = Some(Dialog::confirm_with(&tr!("hosting-merge-2", number = number), &tr!("hosting-this-merges-into-on-the-server", source = src, target = tgt, method = label), tr!("hosting-merge"), true, move |app, _| app.merge_pr(tab, number, m, sha, squash, src)));
                            }));
                        }
                    }
                    if widgets::button(ui, Kind::Default, None, tr!("hosting-refresh-merge-status"), crate::app::theme::size::CONTROL_SM, !pu.busy).clicked() {
                        later.push(Box::new(move |app| app.want_pr(tab, number, true)));
                    }
                    if let Some((src, sha)) = &merged_source {
                        if !pu.remote_deleted && widgets::button(ui, Kind::Default, None, tr!("hosting-delete-remote-source-branch"), crate::app::theme::size::CONTROL_SM, !pu.busy).clicked() {
                            let (src, sha) = (src.clone(), sha.clone());
                            later.push(Box::new(move |app| app.delete_merged_source(tab, number, src, sha, true)));
                        }
                        if local_source && widgets::button(ui, Kind::Default, None, tr!("hosting-delete-local-source-branch"), crate::app::theme::size::CONTROL_SM, !pu.busy).clicked() {
                            let (src, sha) = (src.clone(), sha.clone());
                            later.push(Box::new(move |app| app.delete_merged_source(tab, number, src, sha, false)));
                        }
                    }
                });
                if merged_source.is_none() && selected == "squash" && merge_status.is_none() {
                    ui.label(egui::RichText::new(tr!("hosting-squash-commit-message")).size(text::SMALL).color(c.fg2));
                    widgets::text_area(ui, &mut pu.squash, tr!("hosting-leave-blank-to-use-the-server"), ui.available_width(), 2, false);
                }
                if merged_source.is_some() {
                    ui.label(egui::RichText::new(tr!("hosting-merged-2")).size(text::SMALL).color(GOOD));
                } else if merge_status.is_some() || selected.is_empty() {
                    ui.label(egui::RichText::new(merge_status.clone().unwrap_or_else(|| tr!("hosting-the-hosting-service-did-not-provide").into())).size(text::SMALL).color(c.fg2));
                }
                ui.add_space(crate::app::theme::space::SM);
                egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.white(0.1))).corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(egui::Margin::same(crate::app::theme::space::MD as i8)).show(ui, |ui| {
                    ui.set_width(w - 56.0);
                    let body = s(&pr, "body");
                    if body.trim().is_empty() {
                        ui.label(egui::RichText::new(tr!("hosting-no-description")).size(text::BODY).color(c.fg3));
                    } else if let Some(link) = super::markdown::show(ui, &body, &url) {
                        later.push(Box::new(move |app| app.open_url(&link)));
                    }
                });
                if !source_sha.is_empty() {
                    self.checks_ui(ui, tab, &source_sha, Some(number), None, later);
                    if ["github", "github-enterprise", "gitlab", "gitlab-self"].contains(&service.as_str()) {
                        self.review_ui(ui, tab, number, &pr, pu, later);
                    }
                }
                ui.add_space(crate::app::theme::space::MD);
                ui.label(egui::RichText::new(tr!("hosting-comments-heading")).font(super::fonts::semibold(text::SMALL)).color(c.fg2));
                self.comments_ui(ui, tab, number, false, &url, &service, later);
                widgets::text_area(ui, &mut pu.comment, tr!("hosting-leave-a-comment"), ui.available_width(), 4, false);
                if widgets::button(ui, Kind::Primary, None, tr!("hosting-comment"), crate::app::theme::size::CONTROL_SM, !pu.busy && !pu.comment.trim().is_empty()).clicked() {
                    let draft = pu.comment.clone();
                    pu.busy = true;
                    later.push(Box::new(move |app| app.send_pr_comment(tab, number, draft)));
                }
            });
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn comments_ui(&self, ui: &mut Ui, tab: u64, number: u64, issue: bool, url: &str, service: &str, later: &mut Vec<Later>) {
        let c = p();
        let key = format!("{}{number}", if issue { "i" } else { "p" });
        let list = self.hosted.get(&tab).and_then(|h| h.comments.get(&key));
        let Some(list) = list else {
            later.push(Box::new(move |app| app.want_comments(tab, key, false, issue, number)));
            ui.label(egui::RichText::new(tr!("hosting-loading-comments")).size(text::SMALL).color(c.fg3));
            return;
        };
        if list.loading && list.items.is_empty() {
            ui.label(egui::RichText::new(tr!("hosting-loading-comments")).size(text::SMALL).color(c.fg3));
        } else if list.items.is_empty() && list.error.is_none() {
            ui.label(egui::RichText::new(tr!("hosting-no-comments-yet")).size(text::SMALL).color(c.fg3));
        }
        for cm in &list.items {
            ui.horizontal_top(|ui| {
                widgets::avatar_url(ui, 24.0, &s(cm, "author"), &s(cm, "avatar"), service);
                ui.vertical(|ui| {
                    let (age, color) = iso_age(&s(cm, "created"));
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(s(cm, "author")).size(text::SMALL).color(c.white(1.0)));
                        ui.label(egui::RichText::new("·").size(text::SMALL).color(c.fg2));
                        ui.label(egui::RichText::new(age).size(text::SMALL).color(color));
                    });
                    if let Some(link) = super::markdown::show(ui, &s(cm, "body"), url) {
                        later.push(Box::new(move |app| app.open_url(&link)));
                    }
                });
            });
            ui.add_space(crate::app::theme::space::SM);
        }
        if let Some(e) = &list.error {
            ui.label(egui::RichText::new(e).size(text::SMALL).color(REMOVED));
        }
        if list.cursor.is_some() && widgets::button(ui, widgets::Kind::Default, None, tr!("hosting-load-more-comments"), crate::app::theme::size::CONTROL_SM, true).clicked() {
            later.push(Box::new(move |app| app.want_comments(tab, key, true, issue, number)));
        } else if list.cursor.is_none() && list.started && !list.loading && list.error.is_some() && widgets::button(ui, widgets::Kind::Default, None, tr!("hosting-retry"), crate::app::theme::size::CONTROL_SM, true).clicked() {
            // The first page failed: start the list over (a later page's failure keeps its cursor instead).
            later.push(Box::new(move |app| {
                app.hosted_mut(tab).comments.remove(&key);
                app.want_comments(tab, key, false, issue, number);
            }));
        }
    }

    fn review_ui(&self, ui: &mut Ui, tab: u64, number: u64, pr: &Value, pu: &mut PrUi, later: &mut Vec<Later>) {
        let c = p();
        ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::click());
            widgets::chevron(ui, r, pu.review_open, 12.0, c.fg2);
            if resp.clicked() || ui.add(egui::Label::new(egui::RichText::new(tr!("hosting-review")).size(text::SMALL).color(c.fg2)).sense(Sense::click())).clicked() {
                pu.review_open = !pu.review_open;
            }
        });
        if !pu.review_open {
            return;
        }
        let key = ReviewKey::from_pr(pr);
        let current = self.hosted.get(&tab).and_then(|h| h.review_key.get(&number)) == Some(&key);
        let data = self.hosted.get(&tab).and_then(|h| h.review.get(&number)).filter(|_| current);
        let sha = s(pr, "source_sha");
        let Some(data) = data else {
            later.push(Box::new(move |app| app.want_review(tab, number, key)));
            ui.label(egui::RichText::new(tr!("hosting-loading-review")).size(text::SMALL).color(c.fg2));
            return;
        };
        match data {
            Loaded::Loading => {
                ui.label(egui::RichText::new(tr!("hosting-loading-review")).size(text::SMALL).color(c.fg2));
            }
            Loaded::Failed(e) => {
                ui.label(egui::RichText::new(e).size(text::SMALL).color(REMOVED));
            }
            Loaded::Ready(d) => {
                if let Some((ok, text)) = &pu.review_note {
                    ui.label(egui::RichText::new(text).size(text::SMALL).color(if *ok { GOOD } else { REMOVED }));
                }
                let reviewers: Vec<String> = d["reviewers"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default();
                ui.label(egui::RichText::new(if reviewers.is_empty() { tr!("hosting-no-reviewers-requested-2").to_owned() } else { tr!("hosting-requested-reviewers", reviewers = reviewers.join(", ")) }).size(text::SMALL).color(c.fg2));
                for rv in d["reviews"].as_array().cloned().unwrap_or_default() {
                    let a = rv.as_array().cloned().unwrap_or_default();
                    let (author, state, body) = (a.first().and_then(Value::as_str).unwrap_or(""), a.get(1).and_then(Value::as_str).unwrap_or(""), a.get(2).and_then(Value::as_str).unwrap_or(""));
                    ui.label(egui::RichText::new(format!("{author} · {}", state.replace('_', " ").to_lowercase())).size(text::SMALL).color(c.fg2));
                    if !body.is_empty()
                        && let Some(link) = super::markdown::show(ui, body, &s(pr, "url"))
                    {
                        later.push(Box::new(move |app| app.open_url(&link)));
                    }
                }
                let open = ["open", "opened"].contains(&s(pr, "state").as_str());
                if open {
                    ui.horizontal(|ui| {
                        let w = ui.available_width() - 130.0;
                        widgets::field(ui, &mut pu.reviewers, tr!("hosting-comma-separated-usernames"), w, crate::app::theme::size::CONTROL_SM, crate::app::theme::text::SMALL);
                        if widgets::button(ui, Kind::Default, None, tr!("hosting-request-review"), crate::app::theme::size::CONTROL_SM, !pu.busy && !pu.reviewers.trim().is_empty()).clicked() {
                            let names: Vec<String> = pu.reviewers.split(',').map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()).collect();
                            let (sha2, sent) = (sha.clone(), Sent::Reviewers(pu.reviewers.clone()));
                            later.push(Box::new(move |app| app.submit_review(tab, number, sha2, serde_json::json!({"kind": "requestReviewers", "reviewers": names}), sent)));
                        }
                    });
                    widgets::text_area(ui, &mut pu.review_text, tr!("hosting-review-message"), ui.available_width(), 3, false);
                    ui.horizontal(|ui| {
                        if widgets::button(ui, Kind::Default, None, tr!("hosting-approve"), crate::app::theme::size::CONTROL_SM, !pu.busy).clicked() {
                            let body = pu.review_text.clone();
                            let (sha2, sent) = (sha.clone(), Sent::Message(body.clone()));
                            later.push(Box::new(move |app| app.submit_review(tab, number, sha2, serde_json::json!({"kind": "approve", "body": body}), sent)));
                        }
                        if widgets::button(ui, Kind::Default, None, tr!("hosting-request-changes"), crate::app::theme::size::CONTROL_SM, !pu.busy && !pu.review_text.trim().is_empty()).clicked() {
                            let body = pu.review_text.clone();
                            let (sha2, sent) = (sha.clone(), Sent::Message(body.clone()));
                            later.push(Box::new(move |app| app.submit_review(tab, number, sha2, serde_json::json!({"kind": "requestChanges", "body": body}), sent)));
                        }
                    });
                }
                self.file_review(ui, tab, number, &sha, &s(pr, "url"), open, d, pu, later);
            }
        }
    }

    /// The changed files of a review: a file's patch lines, a line picked for an inline
    /// comment, and the comments on the file.
    #[allow(clippy::too_many_arguments)]
    fn file_review(&self, ui: &mut Ui, tab: u64, number: u64, sha: &str, url: &str, open: bool, d: &Value, pu: &mut PrUi, later: &mut Vec<Later>) {
        let c = p();
        let files = d["files"].as_array().map_or(&[][..], Vec::as_slice);
        if pu.progress.update(d["comparison"].as_str().unwrap_or_default(), files, &self.settings) {
            pu.review_line = None;
            pu.inline_text.clear();
            pu.inline_drafts.clear();
        }
        if !files.is_empty() {
            ui.add_space(crate::app::theme::space::SM);
            let shown = if pu.review_file.is_empty() { tr!("hosting-choose-a-file").to_owned() } else { pu.review_file.clone() };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(tr!("hosting-changed-file")).size(text::SMALL).color(c.fg2));
                crate::app::widgets::combo(("review_file", tab, number)).selected_text(shown).width(ui.available_width().min(420.0)).show_ui(ui, |ui| {
                    for f in files {
                        let path = f["path"].as_str().unwrap_or("");
                        // A reviewed file is marked with a green check, as the review list marks it.
                        let reviewed = pu.progress.reviewed.contains(path);
                        let mark = egui::Atom::paint(Vec2::splat(crate::app::theme::size::CHECK), move |ui, args| {
                            if reviewed {
                                crate::app::icons::paint(ui, args.rect, Icon::CheckCircle2, crate::app::theme::size::ICON, crate::app::theme::GOOD);
                            }
                        });
                        let row = ui.add(egui::Button::selectable(pu.review_file == path, (mark, path)));
                        if reviewed {
                            row.ctx.accesskit_node_builder(row.id, |node| node.set_description(tr!("hosting-file-reviewed")));
                        }
                        if row.clicked() && pu.review_file != path {
                            pu.pick_review_line(None);
                            pu.review_file = path.to_owned();
                        }
                    }
                });
            });
        }
        let selected = files.iter().find(|f| f["path"].as_str() == Some(pu.review_file.as_str()));
        let patch = selected.and_then(|f| f["patch"].as_str());
        let comparison = &pu.progress.comparison;
        let reviewed = &mut pu.progress.reviewed;
        const MAX: usize = 1500;
        let lines = patch.map(review_lines).unwrap_or_default();
        let comments = d["comments"].as_array().map_or(&[][..], Vec::as_slice);
        let (inline, other) = inline_comments(&lines[..lines.len().min(MAX)], comments, &pu.review_file);
        if !files.is_empty() {
            ui.horizontal_wrapped(|ui| {
                if patch.is_some() {
                    let mut checked = reviewed.contains(&pu.review_file);
                    if widgets::checkbox(ui, &mut checked, tr!("hosting-reviewed-file"), crate::app::theme::text::SMALL).changed() {
                        if checked { reviewed.insert(pu.review_file.clone()); } else { reviewed.remove(&pu.review_file); }
                        if !comparison.is_empty() && let Some(digest) = selected.and_then(|file| file["patch_digest"].as_str()) {
                            let key = hosting::review_progress_id(comparison, &pu.review_file, digest);
                            let profile = self.settings.active_profile_id().to_owned();
                            later.push(Box::new(move |app| app.settings.set_reviewed(profile, key, checked)));
                        }
                    }
                }
                ui.label(tr!("hosting-saved-review-count", reviewed = reviewed.len(), total = files.len()));
            });
        }
        if patch.is_some() {
            egui::Frame::new().stroke(Stroke::new(1.0, c.line)).show(ui, |ui| {
                egui::ScrollArea::both().id_salt(("review_lines", tab, number, &pu.review_file)).max_height(210.0).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, line) in lines.iter().take(MAX).enumerate() {
                        let picked = pu.review_line.as_ref() == Some(line);
                        let color = match line.text.chars().next() {
                            Some('+') => GOOD,
                            Some('-') => REMOVED,
                            _ => c.fg,
                        };
                        let text = egui::RichText::new(format!("{:>5} {}", line.number, line.text)).font(FontId::monospace(text::CODE)).color(color);
                        let resp = ui.add_enabled(open, egui::Button::selectable(picked, text).frame_when_inactive(false));
                        let resp = if open { resp.tip(tr!("hosting-select-this-line-for-an-inline")) } else { resp };
                        if resp.clicked() {
                            pu.pick_review_line(Some(line.clone()));
                        }
                        if let Some(thread) = inline.get(&i) {
                            ui.push_id(("inline", i), |ui| {
                                ui.set_max_width(ui.clip_rect().width().max(80.0));
                                for cm in thread { review_comment(ui, cm, url, later); }
                                ui.add_space(crate::app::theme::space::XS);
                            });
                        }
                    }
                    if lines.len() > MAX {
                        ui.label(egui::RichText::new(tr!("hosting-showing-the-first-1-500-diff")).size(text::SMALL).color(c.fg3));
                    }
                });
            });
        }
        if open && let Some(line) = pu.review_line.clone() {
            ui.add_space(crate::app::theme::space::SM);
            ui.label(egui::RichText::new(tr!("hosting-comment-on-line", number = line.number, side = line.side)).size(text::SMALL).color(c.fg2));
            widgets::text_area(ui, &mut pu.inline_text, tr!("hosting-inline-comment"), ui.available_width(), 2, false);
            if widgets::button(ui, Kind::Default, None, tr!("hosting-post-inline-comment"), crate::app::theme::size::CONTROL_SM, !pu.busy && !pu.inline_text.trim().is_empty()).clicked() {
                let body = pu.inline_text.clone();
                let action = serde_json::json!({"kind": "inline", "path": pu.review_file, "side": line.side, "line": line.number, "body": body, "old_line": line.previous});
                let (sha2, sent) = (sha.to_owned(), Sent::Inline(body, pu.review_file.clone(), line));
                later.push(Box::new(move |app| app.submit_review(tab, number, sha2, action, sent)));
            }
        }
        for cm in other {
            review_comment(ui, cm, url, later);
        }
    }

    fn want_review(&mut self, tab: u64, number: u64, key: ReviewKey) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let h = self.hosted_mut(tab);
        if h.review.contains_key(&number) && h.review_key.get(&number) == Some(&key) {
            return;
        }
        h.review.insert(number, Loaded::Loading);
        h.review_key.insert(number, key.clone());
        self.spawn(move || {
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| {
                if !key.accepts(&remote, number) {
                    return Err(tr!("hosting-the-repository-s-destination-remote-changed").into());
                }
                gitcraft_core::hosting::review_data(&remote, number, &key.sha)
            }).map(|d| serde_json::to_value(d).unwrap_or_default());
            super::Msg::Apply(Box::new(move |app: &mut App| {
                let h = app.hosted_mut(tab);
                if h.review_key.get(&number) != Some(&key) {
                    return;
                }
                h.review.insert(number, match r {
                    Ok(v) => Loaded::Ready(v),
                    Err(e) => Loaded::Failed(e),
                });
                // A provider refresh may return different available patches for the same revision.
                if let Some(repo) = app.repo_mut(tab).filter(|repo| repo.pr_ui.number == number) {
                    repo.pr_ui.progress.settings_revision = None;
                }
            }))
        });
    }

    /// Send a review. The field it came from is cleared only once it was sent, and only if it
    /// still holds what was sent, so a failure or newer typing keeps the text.
    fn submit_review(&mut self, tab: u64, number: u64, sha: String, action: Value, sent: Sent) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        let Some(hosted) = self.hosted.get(&tab) else { return };
        let Some(key) = hosted.review_key.get(&number).filter(|key| key.sha == sha).cloned() else { return };
        let Some(Loaded::Ready(review)) = hosted.review.get(&number) else { return };
        let Some(comparison) = review["comparison"].as_str().map(str::to_owned) else { return };
        let Ok(action) = serde_json::from_value::<gitcraft_core::hosting::ReviewAction>(action) else { return };
        if let Some(r) = self.repo_mut(tab) {
            r.pr_ui.busy = true;
        }
        self.spawn(move || {
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| {
                if !key.accepts(&remote, number) {
                    return Err(tr!("hosting-the-repository-s-destination-remote-changed").into());
                }
                gitcraft_core::hosting::submit_review(&remote, number, &sha, &comparison, action)
            });
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if let Some(t) = app.repo_mut(tab) {
                    t.pr_ui.busy = false;
                    if r.is_ok() && t.pr_ui.number == number {
                        match &sent {
                            Sent::Message(text) if t.pr_ui.review_text == *text => t.pr_ui.review_text.clear(),
                            Sent::Reviewers(text) if t.pr_ui.reviewers == *text => t.pr_ui.reviewers.clear(),
                            Sent::Inline(text, file, line) if t.pr_ui.progress.comparison == comparison && t.pr_ui.review_file == *file && t.pr_ui.inline_text == *text && t.pr_ui.review_line.as_ref() == Some(line) => {
                                t.pr_ui.inline_text.clear();
                                t.pr_ui.review_line = None;
                            }
                            Sent::Inline(text, file, line) if t.pr_ui.progress.comparison == comparison => {
                                let key = (file.clone(), line.side, line.number);
                                if t.pr_ui.inline_drafts.get(&key) == Some(text) { t.pr_ui.inline_drafts.remove(&key); }
                            }
                            _ => {}
                        }
                    }
                    t.pr_ui.review_note = Some(match &r {
                        Ok(()) => (true, tr!("hosting-review-updated").into()),
                        Err(e) => (false, e.clone()),
                    });
                }
                let h = app.hosted_mut(tab);
                h.review.remove(&number);
                h.review_key.remove(&number);
                h.pr.remove(&number);
                h.prs = List::default();
            }))
        });
    }

    fn checkout_pr(&mut self, tab: u64, number: u64) {
        self.queue_pr_checkout(tab, number, None);
    }

    fn queue_pr_checkout(&mut self, tab: u64, number: u64, reviewed: Option<url::Url>) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        self.spawn(move || {
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| {
                if reviewed.as_ref().is_some_and(|url| !launchpad_pr_matches(&remote, url, number)) {
                    return Err(tr!("hosting-the-repository-s-destination-remote-changed").into());
                }
                let pr = gitcraft_core::hosting::pull_request(&remote, number)?;
                gitcraft_core::hosting::pr_checkout(&remote, &pr)
            });
            super::Msg::Apply(Box::new(move |app: &mut App| match r {
                Ok(t) => app.act(tab, Action::CheckoutPullRequest { url: t.url, reference: t.reference, expected: t.expected }),
                Err(e) => app.toast(false, e),
            }))
        });
    }

    fn merge_pr(&mut self, tab: u64, number: u64, method: String, sha: String, squash: String, source: String) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        if let Some(r) = self.repo_mut(tab) {
            r.pr_ui.busy = true;
        }
        self.spawn(move || {
            let expected = (!sha.is_empty()).then_some(sha.clone());
            let squash_message = (method == "squash" && !squash.is_empty()).then_some(squash);
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| gitcraft_core::hosting::merge_pr(&remote, number, &method, expected.as_deref(), squash_message.as_deref()));
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if let Some(t) = app.repo_mut(tab) {
                    t.pr_ui.busy = false;
                }
                match r {
                    Ok(()) => {
                        if let Some(t) = app.repo_mut(tab)
                            && !sha.is_empty()
                        {
                            t.pr_ui.merged = Some((number, source, sha));
                        }
                        app.toast(true, tr!("hosting-merged", number = number));
                        let h = app.hosted_mut(tab);
                        h.prs = List::default();
                        h.pr.remove(&number);
                        app.invalidate_open_prs(tab);
                        app.reset_launchpad();
                        app.act_quiet(tab, Action::Fetch, true);
                    }
                    Err(e) => app.toast(false, e),
                }
            }))
        });
    }

    fn delete_merged_source(&mut self, tab: u64, number: u64, source: String, sha: String, remote: bool) {
        let text = if remote {
            tr!("hosting-delete-merged-source-remote", branch = source)
        } else {
            tr!("hosting-delete-merged-source-local", branch = source)
        };
        self.dialog = Some(Dialog::confirm_with(tr!("hosting-delete-merged-branch"), &text, tr!("hosting-delete-branch"), true, move |app, _| {
            if !remote {
                app.act(tab, Action::DeleteMergedLocal { name: source, expected: sha });
                return;
            }
            let Some(path) = app.repo(tab).map(|r| r.path.clone()) else { return };
            let gitlab = app.gitlab();
            app.spawn(move || {
                let r = (|| {
                    let target = gitcraft_core::session::remote_of(&path, &gitlab)?;
                    let pr = gitcraft_core::hosting::merged_source(&target, number, &sha)?;
                    let src = gitcraft_core::hosting::parse_remote(&pr.source_url, &gitlab).filter(|x| x.service == target.service && x.host == target.host).ok_or(tr!("hosting-the-hosting-service-did-not-return"))?;
                    let dir = Path::new(&path);
                    let reference = format!("refs/heads/{}", pr.source);
                    if !gitcraft_core::git::run(dir, &["check-ref-format", &reference]).ok {
                        return Err(tr!("hosting-the-source-branch-name-is-invalid").to_owned());
                    }
                    let head = gitcraft_core::git::run(dir, &["ls-remote", "--symref", "--", &pr.source_url, "HEAD"]);
                    if !head.ok {
                        return Err(head.message());
                    }
                    let default = head.stdout.lines().find_map(|l| l.strip_prefix("ref: ").and_then(|l| l.split_once('\t')).filter(|(_, n)| *n == "HEAD").map(|(r, _)| r.to_owned()));
                    if default.is_none() || default.as_deref() == Some(reference.as_str()) {
                        return Err(tr!("hosting-could-not-confirm-that-is-safe", source = pr.source, repository = src.web));
                    }
                    let guard = format!("--force-with-lease={reference}:{sha}");
                    let refspec = format!(":{reference}");
                    let o = gitcraft_core::git::run(dir, &["push", &guard, "--", &pr.source_url, &refspec]);
                    if o.ok { Ok(pr.source) } else { Err(o.message()) }
                })();
                super::Msg::Apply(Box::new(move |app: &mut App| match r {
                    Ok(name) => {
                        if let Some(t) = app.repo_mut(tab) {
                            t.pr_ui.remote_deleted = true;
                        }
                        app.toast(true, tr!("hosting-deleted-from-the-source-repository", name = name));
                        app.act_quiet(tab, Action::Fetch, true);
                    }
                    Err(e) => app.toast(false, e),
                }))
            });
        }));
    }

    /// Post `draft` (trimmed) on the pull request; the box is cleared only if it still holds it.
    fn send_pr_comment(&mut self, tab: u64, number: u64, draft: String) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let gitlab = self.gitlab();
        self.spawn(move || {
            let body = draft.trim();
            let r = gitcraft_core::session::remote_of(&path, &gitlab).and_then(|remote| gitcraft_core::hosting::add_comment(&remote, number, body));
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if let Some(t) = app.repo_mut(tab) {
                    t.pr_ui.busy = false;
                    // Cleared only on the pull request it was posted to, if not edited since.
                    if r.is_ok() && t.pr_ui.number == number && t.pr_ui.comment == draft {
                        t.pr_ui.comment.clear();
                    }
                }
                match r {
                    Ok(()) => {
                        app.hosted_mut(tab).comments.remove(&format!("p{number}"));
                    }
                    Err(e) => app.toast(false, e),
                }
            }))
        });
    }

    pub(crate) fn issue_view(&self, ui: &mut Ui, tab: u64, r: &mut RepoTab, id: &str, later: &mut Vec<Later>) {
        let c = p();
        let h = self.hosted.get(&tab);
        let service = h.and_then(|h| match &h.remote {
            Some(Loaded::Ready(Some(r))) => Some(s(r, "service")),
            _ => None,
        }).unwrap_or_default();
        if !h.is_some_and(|h| h.issues.started) {
            later.push(Box::new(move |app| app.want_issues(tab, false)));
        }
        let issue = h.and_then(|h| h.issues.items.iter().find(|i| issue_identity(i) == id)).cloned();
        let w = ui.available_width();
        let (bar, _) = ui.allocate_exact_size(vec2(w, crate::app::theme::size::BAR), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, c.toolbar.gamma_multiply(0.6));
        ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0, c.black(0.3)));
        icons::paint(ui, Rect::from_min_size(pos2(bar.left() + 12.0, bar.center().y - 7.0), Vec2::splat(14.0)), Icon::CircleDot, 14.0, GOOD);
        let label = issue.as_ref().map(|i| {
            let key = s(i, "key");
            format!("{} {}", if key.is_empty() { format!("#{}", i["number"].as_u64().unwrap_or(0)) } else { key }, s(i, "title"))
        }).unwrap_or_else(|| tr!("hosting-issue").into());
        let g = widgets::fit(ui, &label, super::fonts::semibold(text::BODY), c.white(1.0), w - 110.0);
        ui.painter().galley(pos2(bar.left() + 34.0, bar.center().y - g.size().y / 2.0), g, c.white(1.0));
        let mut close = false;
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(8.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        if widgets::icon_button(&mut right, Icon::X, 16.0, tr!("hosting-close-esc")).clicked() {
            close = true;
        }
        if let Some(i) = &issue
            && widgets::icon_button(&mut right, Icon::ExternalLink, 14.0, tr!("hosting-open-in-browser")).clicked()
        {
            let u = s(i, "url");
            later.push(Box::new(move |app| app.open_url(&u)));
        }
        if !ui.ctx().egui_wants_keyboard_input() && !super::dialog_open(ui.ctx()) && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }
        if close {
            r.ui.issue = None;
            return;
        }
        let Some(issue) = issue else {
            ui.add_space(crate::app::theme::space::LG);
            ui.horizontal(|ui| {
                ui.add_space(crate::app::theme::space::LG);
                ui.label(egui::RichText::new(if h.is_some_and(|h| h.issues.loading) { tr!("hosting-loading") } else { tr!("hosting-this-issue-is-no-longer-open") }).size(text::BODY).color(c.fg3));
            });
            return;
        };
        let url = s(&issue, "url");
        let tracker = s(&issue, "tracker");
        let avatar_service = if matches!(tracker.as_str(), "jira" | "jira-server" | "trello" | "azure" | "azure-server") { tracker } else { service.clone() };
        egui::ScrollArea::vertical().id_salt(("issue", tab, id)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::same(crate::app::theme::space::LG as i8)).show(ui, |ui| {
                ui.set_width(w - 32.0);
                ui.spacing_mut().item_spacing = vec2(crate::app::theme::space::SM, crate::app::theme::space::SM);
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(tr!("hosting-opened-by")).size(text::SMALL).color(c.fg2));
                    widgets::avatar_url(ui, 18.0, &s(&issue, "author"), &s(&issue, "avatar"), &avatar_service);
                    ui.label(egui::RichText::new(s(&issue, "author")).size(text::SMALL).color(c.white(1.0)));
                    for l in issue["labels"].as_array().cloned().unwrap_or_default() {
                        widgets::badge(ui, l.as_str().unwrap_or(""), widgets::Tone::Accent);
                    }
                });
                if widgets::small(ui, Kind::Primary, tr!("hosting-create-branch-for-this-issue")).clicked() {
                    let i2 = issue.clone();
                    later.push(Box::new(move |app| app.branch_from_issue(tab, &i2)));
                }
                if widgets::small(ui, Kind::Default, tr!("hosting-start-an-agent-session")).clicked() {
                    let number = if s(&issue, "key").is_empty() { issue["number"].as_u64().unwrap_or(0).to_string() } else { s(&issue, "key") };
                    let title = s(&issue, "title");
                    later.push(Box::new(move |app| app.start_agent_for_issue(tab, &number, &title)));
                }
                ui.add_space(crate::app::theme::space::SM);
                egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.white(0.1))).corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(egui::Margin::same(crate::app::theme::space::MD as i8)).show(ui, |ui| {
                    ui.set_width(w - 56.0);
                    let body = s(&issue, "body");
                    if body.trim().is_empty() {
                        ui.label(egui::RichText::new(tr!("hosting-no-description")).size(text::BODY).color(c.fg3));
                    } else if let Some(link) = super::markdown::show(ui, &body, &url) {
                        later.push(Box::new(move |app| app.open_url(&link)));
                    }
                });
                if ["github", "gitlab", "bitbucket", "gitea", "forgejo", "codeberg"].contains(&s(&issue, "tracker").as_str()) {
                    ui.add_space(crate::app::theme::space::MD);
                    ui.label(egui::RichText::new(tr!("hosting-comments-heading")).font(super::fonts::semibold(text::SMALL)).color(c.fg2));
                    self.comments_ui(ui, tab, issue["number"].as_u64().unwrap_or(0), true, &url, &avatar_service, later);
                }
            });
        });
    }

    /// Start a pull request from `branch`: a template, the target, title and description, and
    /// pushing the branch first when the remote doesn't have it.
    pub(crate) fn start_pull_request(&mut self, tab: u64, branch: &str) {
        self.start_pull_request_into(tab, branch, None);
    }

    /// Start a pull request from `branch`, into `into` when given (else the default or the stacked-on branch).
    pub(crate) fn start_pull_request_into(&mut self, tab: u64, branch: &str, into: Option<String>) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let branch = branch.to_owned();
        let gitlab = self.gitlab();
        self.spawn(move || {
            let dir = Path::new(&path);
            let templates = gitcraft_core::extras::pr_templates(dir);
            let target = gitcraft_core::extras::default_branch_for(dir, &branch).map(|(_, b)| b);
            let mut templates: Vec<(String, String)> = templates.into_iter().map(|t| (t.name, t.body)).collect();
            // A repository without a template of its own uses its GitHub organization's default one.
            let remote = gitcraft_core::session::remote_of(&path, &gitlab).ok();
            if templates.is_empty()
                && let Some(t) = remote.as_ref().and_then(gitcraft_core::hosting::org_pr_template)
            {
                templates.push(t);
            }
            // Stacked pull requests: a branch made from another open pull request's branch targets that branch, so it
            // shows only its own changes; the form says which pull request it stacks on.
            let open = remote.as_ref().and_then(|r| gitcraft_core::hosting::pull_requests(r).ok()).unwrap_or_default();
            let below = open.iter().filter(|pr| pr.source != branch && !pr.source_sha.is_empty())
                .filter(|pr| gitcraft_core::git::run(dir, &["merge-base", "--is-ancestor", &pr.source_sha, &branch]).ok)
                // The nearest: the one with the fewest commits between it and this branch.
                .min_by_key(|pr| gitcraft_core::git::run(dir, &["rev-list", "--count", &format!("{}..{branch}", pr.source_sha)]).stdout.trim().parse::<u64>().unwrap_or(u64::MAX))
                .cloned();
            let stack = if into.is_some() { None } else { below.as_ref().map(|pr| tr!("hosting-this-pull-request-stacks-on-so", number = pr.number, title = pr.title, source = pr.source)) };
            let target = into.or_else(|| below.as_ref().map(|pr| pr.source.clone())).or(target);
            let stack_key = (tab, branch.clone());
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.pr_stack = stack.map(|note| (stack_key.0, stack_key.1, note));
                app.pull_request_form(tab, branch, target, templates)
            }))
        });
    }

    fn pull_request_form(&mut self, tab: u64, branch: String, target: Option<String>, templates: Vec<(String, String)>) {
        if templates.len() >= 2 {
            let mut options: Vec<(String, String)> = templates.iter().map(|(n, _)| (n.clone(), n.clone())).collect();
            options.push((String::new(), tr!("hosting-no-template").into()));
            let first = templates[0].0.clone();
            let d = Dialog::form(tr!("hosting-choose-a-pull-request-template"), vec![Field::new("template", tr!("hosting-template"), FieldKind::Select(options))], tr!("hosting-continue"), move |app, v| {
                let body = templates.iter().find(|(n, _)| *n == v.text("template")).map(|(_, b)| b.clone());
                app.pull_request_dialog(tab, branch, target, body, None);
            })
            .text_value("template", &first);
            self.dialog = Some(d);
            return;
        }
        let body = templates.first().map(|(_, b)| b.clone());
        self.pull_request_dialog(tab, branch, target, body, None);
    }

    /// `text`: the title, description and draft choice to start from (after Write with AI).
    fn pull_request_dialog(&mut self, tab: u64, branch: String, target: Option<String>, template: Option<String>, text: Option<(String, String, bool)>) {
        let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) else { return };
        let r = v.data.refs.iter().find(|x| x.kind == gitcraft_core::git::RefKind::Local && x.name == branch).cloned();
        let head = r.as_ref().and_then(|r| v.data.commits.iter().find(|c| c.sha == r.sha)).cloned();
        let needs_push = r.as_ref().is_none_or(|r| r.upstream.is_empty() || r.ahead > 0);
        let fields = vec![
            Field::new("target", tr!("hosting-into-branch"), FieldKind::Text),
            Field::new("title", tr!("hosting-title"), FieldKind::Text),
            Field::new("body", tr!("hosting-description"), FieldKind::Multiline(8)),
            Field::new("draft", tr!("hosting-create-as-a-draft"), FieldKind::Check),
        ];
        let body = [head.as_ref().map(|h| h.body.clone()).filter(|b| !b.is_empty()), template].into_iter().flatten().collect::<Vec<_>>().join("\n\n");
        let b2 = branch.clone();
        let (title, body, draft) = text.unwrap_or_else(|| (head.map(|h| h.summary).unwrap_or_else(|| branch.clone()), body, false));
        let mut intro = tr!("hosting-the-branch-is-pushed-first-if").to_owned();
        if let Some((_, _, note)) = self.pr_stack.as_ref().filter(|(t, b, _)| *t == tab && *b == branch) {
            intro = format!("{note}\n{intro}");
        }
        let d = Dialog::new(&tr!("hosting-start-a-pull-request-from", branch = branch), super::dialogs::Body::Form { intro, fields, grid: false })
            .width(560.0)
            .text_value("target", &target.unwrap_or_else(|| "main".into()))
            .text_value("title", &title)
            .text_value("body", &body)
            .flag_value("draft", draft);
        let d = if self.ai_on() {
            d.choice(tr!("hosting-write-with-ai"), Kind::Ai, move |app, v| {
                let target = v.text("target").trim().to_owned();
                let request = super::unique_id();
                app.pr_waiting = Some((tab, b2.clone(), target.clone(), v.flag("draft"), request));
                app.ai_pull_request(tab, request, b2, target);
            })
        } else {
            d
        };
        let d = d
            .choice(tr!("hosting-create-pull-request"), Kind::Primary, move |app, v| {
                let (target, title, body, draft) = (v.text("target").trim().to_owned(), v.text("title").trim().to_owned(), v.text("body"), v.flag("draft"));
                app.create_pull_request(tab, branch, target, title, body, draft, needs_push);
            });
        let mut d = d;
        d.stay_open = false;
        self.dialog = Some(d);
    }

    /// "Write with AI" filled the title and description.
    pub(crate) fn pr_text_ready(&mut self, tab: u64, request: u64, title: String, body: String) {
        // Only the request the form is waiting for fills it; an older one's text is dropped without touching the wait.
        if self.pr_waiting.as_ref().is_none_or(|w| w.0 != tab || w.4 != request) {
            return;
        }
        match self.pr_waiting.take() {
            Some((t, branch, target, draft, _)) if self.dialog.is_none() => {
                debug_assert_eq!(t, tab);
                self.pull_request_dialog(tab, branch, Some(target), None, Some((title, body, draft)));
            }
            other => self.pr_waiting = other,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn create_pull_request(&mut self, tab: u64, branch: String, target: String, title: String, body: String, draft: bool, push: bool) {
        let Some(path) = self.repo(tab).map(|r| r.path.clone()) else { return };
        let (engine, gitlab) = (self.engine.clone(), self.gitlab());
        self.busy = Some(tr!("hosting-creating-pull-request").into());
        let credentials = engine.jobs.tab_job(std::path::Path::new(&path));
        self.spawn(move || {
            let r = (|| {
                if push {
                    let out = credentials.run(|| engine.perform(&path, Action::PushBranch { branch: branch.clone() }));
                    if !out.ok {
                        return Err(out.message);
                    }
                }
                let (remote, source) = gitcraft_core::hosting::pull_request_destination(Path::new(&path), &branch, &gitlab)?;
                gitcraft_core::hosting::create_pr(&remote, &source, &target, &title, &body, draft)
            })();
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.busy = None;
                match r {
                    Ok(pr) => {
                        app.toast(true, tr!("hosting-created", number = pr.number, title = pr.title));
                        app.hosted_mut(tab).prs = List::default();
                        app.invalidate_open_prs(tab);
                        app.open_pr(tab, pr.number);
                    }
                    Err(e) => app.toast(false, e),
                }
            }))
        });
    }

    fn launchpad_load(&mut self) {
        if self.launchpad.statuses.is_none() {
            self.launchpad_connections(false);
        }
        let connected = self.launchpad_connected();
        for svc in LAUNCHPAD_SERVICES {
            if connected.iter().any(|c| c == svc) && !self.launchpad.pages.contains_key(svc) {
                self.want_launchpad(svc, false, false);
            }
        }
    }

    fn launchpad_connections(&mut self, refresh: bool) {
        if self.launchpad.checking_connections || !self.launchpad.checking_provider.is_empty() { return }
        self.launchpad.checking_connections = true;
        let generation = self.launchpad_generation;
        self.spawn(move || {
            let handles: Vec<_> = super::prefs_ui::SERVICES.iter().map(|s| std::thread::spawn(move || hosting::status(s.id))).collect();
            let list: Vec<_> = handles.into_iter().filter_map(|h| h.join().ok()).collect();
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if app.launchpad_generation != generation { return }
                app.launchpad.statuses = Some(Loaded::Ready(list));
                app.launchpad.checking_connections = false;
                if refresh {
                    let connected = app.launchpad_connected();
                    for service in LAUNCHPAD_SERVICES.iter().copied().filter(|service| connected.iter().any(|id| id == *service)) {
                        app.want_launchpad(service, false, true);
                    }
                }
            }))
        });
    }

    fn launchpad_connected(&self) -> Vec<String> {
        match &self.launchpad.statuses {
            Some(Loaded::Ready(s)) => s.iter().filter(|s| s.connected && s.error.is_none()).map(|s| s.id.clone()).collect(),
            _ => Vec::new(),
        }
    }

    /// Pull requests and issues across the connected services, newest first.
    fn launchpad_items(&self) -> (Vec<Value>, Vec<Value>) {
        let connected = self.launchpad_connected();
        let mut prs: Vec<Value> = Vec::new();
        let mut issues: Vec<Value> = Vec::new();
        for (k, l) in &self.launchpad.pages {
            if !connected.contains(k) {
                continue;
            }
            for page in &l.items {
                for mut pr in page["pull_requests"].as_array().cloned().unwrap_or_default() {
                    if !prs.iter().any(|x| same_review_request(x, &pr)) {
                        pr["provider"] = k.as_str().into();
                        prs.push(pr);
                    }
                }
                for mut i in page["issues"].as_array().cloned().unwrap_or_default() {
                    if !issues.iter().any(|x| issue_identity(x) == issue_identity(&i)) {
                        i["provider"] = k.as_str().into();
                        i["role"] = "assignee".into();
                        issues.push(i);
                    }
                }
            }
        }
        prs.sort_by_cached_key(|item| std::cmp::Reverse(s(item, "updated")));
        issues.sort_by_cached_key(|item| std::cmp::Reverse(s(item, "updated")));
        (prs, issues)
    }

    fn launchpad_problems(&self) -> Vec<LaunchpadProblem> {
        let statuses = match self.launchpad.statuses.as_ref() {
            Some(Loaded::Ready(statuses)) => statuses,
            _ => return Vec::new(),
        };
        LAUNCHPAD_SERVICES.iter().filter_map(|&service| {
            let status = statuses.iter().find(|status| status.id == service)?;
            let page = self.launchpad.pages.get(service);
            let error = status.error.as_ref().or_else(|| page.and_then(|page| page.error.as_ref()))?;
            let has_results = page.is_some_and(|page| page.items.iter().any(|item| {
                ["pull_requests", "issues"].into_iter().any(|key| item[key].as_array().is_some_and(|list| !list.is_empty()))
            }));
            Some(LaunchpadProblem { service, error: git::redact_diagnostic(error), connection: status.error.is_some(), has_results })
        }).collect()
    }

    fn retry_launchpad_provider(&mut self, service: &'static str, connection: bool) {
        if !connection {
            self.want_launchpad(service, false, true);
            return;
        }
        if self.launchpad.checking_connections || !self.launchpad.checking_provider.insert(service) {
            return;
        }
        let generation = self.launchpad_generation;
        self.spawn(move || {
            let status = hosting::status(service);
            super::Msg::Apply(Box::new(move |app| {
                if app.launchpad_generation != generation { return; }
                app.launchpad.checking_provider.remove(service);
                let ready = status.connected && status.error.is_none();
                if let Some(Loaded::Ready(all)) = &mut app.launchpad.statuses
                    && let Some(item) = all.iter_mut().find(|item| item.id == service) {
                        *item = status;
                    }
                if ready {
                    app.want_launchpad(service, false, true);
                }
            }))
        });
    }

    fn open_launchpad_pr(&mut self, url: String, number: u64, checkout: bool) {
        let Ok(parsed) = url::Url::parse(&url) else { return };
        if number == 0 {
            self.open_url(&url);
            return;
        }
        let dashboard = self.active;
        let request = super::unique_id();
        self.launchpad.opening_pr = Some(request);
        let gitlab = self.gitlab();
        let paths: Vec<_> = self.tabs.iter().filter_map(|tab| {
            let repo = self.repo(tab.id)?;
            repo.view.as_ref().filter(|view| !view.data.remotes.is_empty())?;
            Some((tab.id, repo.path.clone()))
        }).collect();
        self.spawn(move || {
            let matched = paths.into_iter().find(|(_, path)| {
                gitcraft_core::session::remote_of(path, &gitlab)
                    .is_ok_and(|remote| launchpad_pr_matches(&remote, &parsed, number))
            });
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if app.launchpad.opening_pr != Some(request) { return }
                app.launchpad.opening_pr = None;
                if app.active != dashboard { return }
                if let Some((id, path)) = matched
                    && app.repo(id).is_some_and(|repo| repo.path == path)
                {
                    if checkout {
                        let repository = path.clone();
                        app.dialog = Some(Dialog::confirm_with(
                            &tr!("hosting-check-out-pull-request", number = number),
                            &tr!("hosting-gitcraft-will-check-out-the-pull", path = path),
                            tr!("hosting-check-out"), false, move |app, _| {
                                if !app.repo(id).is_some_and(|repo| repo.path == repository) {
                                    app.toast(false, tr!("hosting-the-selected-repository-is-no-longer"));
                                    return;
                                }
                                app.open_repo(&repository);
                                app.queue_pr_checkout(id, number, Some(parsed));
                            },
                        ));
                    } else {
                        app.open_repo(&path);
                        app.open_pr(id, number);
                    }
                } else if checkout {
                    app.toast(false, tr!("hosting-open-the-pull-request-s-destination"));
                } else {
                    app.open_url(&url);
                }
            }))
        });
    }

    fn want_launchpad_workspace(&mut self, workspaces: &[Value]) {
        let workspace = self.launchpad.workspace.clone();
        if workspace.is_empty() || self.launchpad.workspace_remotes.is_some() {
            return;
        }
        let Some(record) = workspaces.iter().find(|record| record["id"] == workspace) else {
            self.launchpad.workspace.clear();
            return;
        };
        let repos = gitcraft_core::workspace::repos(record);
        let paths: Vec<String> = repos.iter().filter(|repo| !repo.path.is_empty() && repo.remote.is_empty()).map(|repo| repo.path.clone()).collect();
        let remotes: Vec<String> = repos.iter().filter(|repo| !repo.remote.is_empty()).map(|repo| repo.remote.clone()).collect();
        let total = paths.len() + remotes.len();
        self.launchpad.workspace_remotes = Some(Loaded::Loading);
        let request = super::unique_id();
        self.launchpad.workspace_request = request;
        let generation = self.launchpad_generation;
        let gitlab = self.gitlab();
        self.spawn(move || {
            let mut result = WorkspaceRemotes { remotes: Vec::new(), errors: Vec::new() };
            for url in &remotes {
                if let Some(remote) = gitcraft_core::hosting::parse_remote(url, &gitlab) {
                    result.remotes.push(remote);
                }
            }
            for path in &paths {
                match gitcraft_core::session::try_remote_of(path, &gitlab) {
                    Ok(Some(remote)) => result.remotes.push(remote),
                    Ok(None) => {}
                    Err(error) => result.errors.push(format!("{path}: {error}")),
                }
            }
            let mut seen = std::collections::HashSet::new();
            result.remotes.retain(|remote| seen.insert((remote.service.clone(), remote.host.clone(), remote.path.clone())));
            let state = if total > 0 && result.errors.len() == total {
                Loaded::Failed(result.errors.join("\n"))
            } else {
                Loaded::Ready(result)
            };
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if app.launchpad_generation == generation && app.launchpad.workspace == workspace
                    && app.launchpad.workspace_request == request
                {
                    app.launchpad.workspace_remotes = Some(state);
                }
            }))
        });
    }

    /// The Launchpad: pull requests and issues that involve you, across every connected service.
    pub(crate) fn launchpad(&mut self, ui: &mut Ui) {
        if self.launchpad.show_local_work {
            self.local_work_dashboard(ui);
            return;
        }
        let c = p();
        self.launchpad_load();
        let statuses = match &self.launchpad.statuses {
            Some(Loaded::Ready(s)) => Some(s.clone()),
            _ => None,
        };
        let connected = self.launchpad_connected();
        let workspaces: Vec<Value> = self.settings.get("workspaces").unwrap_or_default();
        if !self.launchpad.workspace.is_empty() && !workspaces.iter().any(|workspace| workspace["id"] == self.launchpad.workspace) {
            self.launchpad.workspace.clear();
            self.launchpad.workspace_remotes = None;
        }
        self.want_launchpad_workspace(&workspaces);
        let (mut prs, mut issues) = self.launchpad_items();
        let (stack_requests, stacks) = launchpad_stacks(&prs);
        let mut triage: HashMap<String, LaunchpadTriage> = self.settings.get("launchpadTriage").unwrap_or_default();
        let now = chrono::Local::now().timestamp();
        let next_wake = triage.values().filter_map(|entry| match *entry {
            LaunchpadTriage::SnoozedUntil(until) if until > now => Some(until - now),
            _ => None,
        }).min();
        if let Some(seconds) = next_wake {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(seconds as u64));
        }
        let problems = self.launchpad_problems();
        let pages: Vec<&List> = self.launchpad.pages.iter().filter(|(k, _)| connected.contains(k)).map(|(_, v)| v).collect();
        let loading = self.launchpad.checking_connections || !self.launchpad.checking_provider.is_empty() || pages.iter().any(|l| l.loading);
        let has_more = pages.iter().any(|l| l.cursor.is_some());
        let mut open = None;
        let mut view_action = None;
        let mut retry_provider = None;
        let mut refresh = false;
        let mut more = false;
        super::frame::keep_scroll_bars_clear(ui);
        egui::ScrollArea::vertical().id_salt("launchpad").auto_shrink([false, false]).show(ui, |ui| {
            let w = (ui.available_width() - 48.0).clamp(0.0, 860.0);
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.add_space(crate::app::theme::space::XL);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                        icons::paint(ui, r, Icon::Rocket, 22.0, c.link);
                        ui.label(egui::RichText::new(tr!("hosting-launchpad")).font(super::fonts::semibold(text::PAGE)).color(c.white(1.0)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let tip = if loading { tr!("hosting-refreshing") } else { tr!("hosting-refresh") };
                            if ui.add_enabled_ui(!loading, |ui| widgets::icon_button(ui, Icon::RotateCcw, crate::app::theme::size::ICON, tip)).inner.clicked() {
                                refresh = true;
                            }
                            if widgets::small(ui, super::widgets::Kind::Default, tr!("hosting-local-work")).clicked() {
                                self.launchpad.show_local_work = true;
                            }
                        });
                    });
                    ui.add_space(crate::app::theme::space::LG);
                    ui.horizontal_wrapped(|ui| {
                        let scopes = [(LaunchpadScope::All, tr!("hosting-all")), (LaunchpadScope::PullRequests, tr!("hosting-pull-requests")), (LaunchpadScope::Issues, tr!("hosting-issues"))];
                        let items: Vec<(Option<crate::app::icons::Icon>, &str)> = scopes.iter().map(|(_, label)| (None, *label)).collect();
                        let selected = scopes.iter().position(|(scope, _)| *scope == self.launchpad.scope).unwrap_or(0);
                        ui.spacing_mut().interact_size.y = crate::app::theme::size::CONTROL_SM;
                        if let Some(i) = crate::app::widgets::segmented(ui, ui.scope_id().with("launchpad_scope"), None, crate::app::theme::size::CONTROL_SM, &items, selected) {
                            self.launchpad.scope = scopes[i].0;
                        }
                        view_action = self.launchpad_view_menu(ui);
                    });
                    ui.add_space(crate::app::theme::space::SM);
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - crate::app::theme::size::CONTROL - crate::app::theme::space::SM).max(80.0);
                        widgets::field(ui, &mut self.launchpad.search, tr!("hosting-search-title-repository-person-label-or"), width, crate::app::theme::size::CONTROL, text::BODY);
                        if !self.launchpad.search.is_empty() && widgets::icon_button(ui, Icon::X, crate::app::theme::size::ICON, tr!("hosting-clear")).clicked() {
                            self.launchpad.search.clear();
                        }
                    });
                    ui.add_space(crate::app::theme::space::SM);
                    ui.horizontal_wrapped(|ui| {
                        crate::app::widgets::combo("launchpad_provider")
                            .selected_text(if self.launchpad.provider.is_empty() { tr!("hosting-all-providers") } else { hosting::label(&self.launchpad.provider) })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.launchpad.provider, String::new(), tr!("hosting-all-providers"));
                                for provider in LAUNCHPAD_SERVICES.iter().filter(|provider| connected.iter().any(|id| id == **provider)) {
                                    ui.selectable_value(&mut self.launchpad.provider, (*provider).into(), hosting::label(provider));
                                }
                            });
                        crate::app::widgets::combo("launchpad_role")
                            .selected_text(match self.launchpad.role.as_str() {
                                "author" => tr!("hosting-authored-by-me"),
                                "requested reviewer" => tr!("hosting-review-requested-from-me"),
                                "assignee" => tr!("hosting-assigned-to-me"),
                                _ => tr!("hosting-any-role"),
                            }).show_ui(ui, |ui| {
                                for (value, label) in [("", tr!("hosting-any-role")), ("author", tr!("hosting-authored-by-me")), ("requested reviewer", tr!("hosting-review-requested-from-me")), ("assignee", tr!("hosting-assigned-to-me"))] {
                                    ui.selectable_value(&mut self.launchpad.role, value.into(), label);
                                }
                            });
                        if !workspaces.is_empty() {
                            let workspace = workspaces.iter().find(|row| row["id"] == self.launchpad.workspace);
                            let label = workspace.and_then(|row| row["name"].as_str()).unwrap_or(tr!("hosting-all-workspaces"));
                            let previous = self.launchpad.workspace.clone();
                            crate::app::widgets::combo("launchpad_workspace").selected_text(label).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.launchpad.workspace, String::new(), tr!("hosting-all-workspaces"));
                                for record in &workspaces {
                                    ui.selectable_value(&mut self.launchpad.workspace, s(record, "id"), s(record, "name"));
                                }
                            });
                            if self.launchpad.workspace != previous {
                                self.launchpad.workspace_remotes = None;
                            }
                        }
                        let group = match self.launchpad.group {
                            LaunchpadGroup::Attention => tr!("hosting-by-attention"),
                            LaunchpadGroup::Repository => tr!("hosting-by-repository"),
                            LaunchpadGroup::Reviewer => tr!("hosting-by-reviewer"),
                            LaunchpadGroup::Flat => tr!("hosting-flat-list"),
                        };
                        crate::app::widgets::combo("launchpad_group").selected_text(group).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.launchpad.group, LaunchpadGroup::Attention, tr!("hosting-by-attention"));
                            ui.selectable_value(&mut self.launchpad.group, LaunchpadGroup::Repository, tr!("hosting-by-repository"));
                            ui.selectable_value(&mut self.launchpad.group, LaunchpadGroup::Reviewer, tr!("hosting-by-reviewer"));
                            ui.selectable_value(&mut self.launchpad.group, LaunchpadGroup::Flat, tr!("hosting-flat-list"));
                        });
                        let density = if self.launchpad.density == LaunchpadDensity::Compact { tr!("hosting-compact") } else { tr!("hosting-comfortable") };
                        crate::app::widgets::combo("launchpad_density").selected_text(density).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.launchpad.density, LaunchpadDensity::Comfortable, tr!("hosting-comfortable"));
                            ui.selectable_value(&mut self.launchpad.density, LaunchpadDensity::Compact, tr!("hosting-compact"));
                        });
                    });
                    let needle = self.launchpad.search.trim().to_lowercase();
                    let provider = &self.launchpad.provider;
                    let role = &self.launchpad.role;
                    let workspace = match &self.launchpad.workspace_remotes {
                        Some(Loaded::Ready(result)) if !self.launchpad.workspace.is_empty() => Some(result.remotes.as_slice()),
                        _ => None,
                    };
                    let filtered = !needle.is_empty() || !provider.is_empty() || !role.is_empty() || workspace.is_some();
                    let count = |prs: usize, issues: usize| match self.launchpad.scope {
                        LaunchpadScope::All => prs + issues,
                        LaunchpadScope::PullRequests => prs,
                        LaunchpadScope::Issues => issues,
                    };
                    let loaded_total = count(prs.len(), issues.len());
                    if !self.launchpad.workspace.is_empty() && workspace.is_none() {
                        prs.clear();
                        issues.clear();
                    }
                    if filtered {
                        let matches = |row: &Value| launchpad_matches(row, &needle)
                            && (provider.is_empty() || row["provider"] == provider.as_str())
                            && (role.is_empty() || row["role"] == role.as_str()
                                || row["roles"].as_array().is_some_and(|roles| roles.iter().any(|value| value == role.as_str())));
                        prs.retain(|row| matches(row) && workspace.is_none_or(|remotes| launchpad_workspace_matches(remotes, row, false)));
                        issues.retain(|row| matches(row) && workspace.is_none_or(|remotes| launchpad_workspace_matches(remotes, row, true)));
                    }
                    let snoozed = |row: &Value| launchpad_triage_key(row)
                        .and_then(|key| triage.get(&key))
                        .is_some_and(|entry| {
                            if matches!(entry, LaunchpadTriage::SnoozedUntilUpdate(_)) && row["update_snooze"] == false {
                                return false;
                            }
                            entry.is_snoozed(now, launchpad_updated(row))
                        });
                    let snoozed_count = count(
                        prs.iter().filter(|row| snoozed(row)).count(),
                        issues.iter().filter(|row| snoozed(row)).count(),
                    );
                    if snoozed_count > 0 || self.launchpad.show_snoozed {
                        ui.add_space(crate::app::theme::space::XS);
                        let label = if self.launchpad.show_snoozed { tr!("hosting-back-to-active").to_owned() } else { tr!("hosting-snoozed", count = snoozed_count) };
                        if widgets::small(ui, Kind::Default, &label).clicked() {
                            self.launchpad.show_snoozed = !self.launchpad.show_snoozed;
                        }
                    }
                    prs.retain(|row| snoozed(row) == self.launchpad.show_snoozed);
                    issues.retain(|row| snoozed(row) == self.launchpad.show_snoozed);
                    if let Some(Loaded::Ready(result)) = &self.launchpad.workspace_remotes
                        && !self.launchpad.workspace.is_empty() && !result.errors.is_empty()
                    {
                        ui.label(egui::RichText::new(tr!("hosting-some-workspace-repositories-could-not-be")).size(text::SMALL).color(super::theme::WARN))
                            .tip(result.errors.join("\n"));
                    } else if !self.launchpad.workspace.is_empty() && workspace.is_none() {
                        if let Some(Loaded::Failed(error)) = &self.launchpad.workspace_remotes {
                            ui.label(egui::RichText::new(tr!("hosting-could-not-read-this-workspace-refresh")).size(text::SMALL).color(super::theme::WARN)).tip(error);
                        } else {
                            ui.label(egui::RichText::new(tr!("hosting-matching-workspace-repositories")).size(text::SMALL).color(c.fg3));
                        }
                    }
                    if !connected.is_empty() {
                        ui.label(egui::RichText::new(tr!("hosting-loaded-results-shown", shown = count(prs.len(), issues.len()), total = loaded_total)).size(text::SMALL).color(c.fg3));
                    }
                    let disconnected = statuses.is_some() && connected.is_empty() && problems.is_empty();
                    if disconnected {
                        egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.white(0.1))).corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(egui::Margin::same(crate::app::theme::space::LG as i8)).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new(tr!("hosting-connect-a-hosting-or-issue-tracking")).size(text::BODY).color(c.fg2));
                                if widgets::link(ui, tr!("hosting-open-accounts"), crate::app::theme::text::BODY).clicked() {
                                    open = Some(LaunchpadOpen::Accounts);
                                }
                            });
                        });
                        ui.add_space(crate::app::theme::space::LG);
                    }
                    for problem in &problems {
                        let service = problem.service;
                        let busy = self.launchpad.checking_connections || self.launchpad.checking_provider.contains(service)
                            || self.launchpad.pages.get(service).is_some_and(|page| page.loading);
                        ui.add_space(crate::app::theme::space::SM);
                        egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.white(0.10))).corner_radius(CornerRadius::same(crate::app::theme::radius::LG))
                            .inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(egui::RichText::new(hosting::label(service)).font(crate::app::fonts::semibold(text::BODY)));
                                    ui.label(egui::RichText::new(problem.heading()).size(text::SMALL).color(super::theme::WARN));
                                });
                                ui.add(egui::Label::new(egui::RichText::new(&problem.error).size(text::SMALL).color(c.fg2)).wrap());
                                ui.horizontal_wrapped(|ui| {
                                    if widgets::button_labeled(ui, Kind::Default, None, if busy { tr!("hosting-retrying") } else { tr!("hosting-retry") },
                                        &tr!("hosting-retry-2", service = hosting::label(service)), crate::app::theme::size::CONTROL_SM, !busy).clicked()
                                    {
                                        retry_provider = Some((service, problem.connection));
                                    }
                                    if problem.access_issue() && widgets::link(ui, tr!("hosting-account-settings"), crate::app::theme::text::SMALL).clicked() {
                                        open = Some(LaunchpadOpen::ProviderAccount(service));
                                    }
                                });
                            });
                    }
                    let list = |ui: &mut Ui, title: &str, rows: &[&Value], issue: bool, open: &mut Option<LaunchpadOpen>| {
                        ui.add_space(crate::app::theme::space::MD);
                        ui.label(egui::RichText::new(format!("{title} ({})", rows.len())).font(super::fonts::semibold(text::SMALL)).color(c.fg2));
                        ui.add_space(crate::app::theme::space::XS);
                        egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.white(0.08))).corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).show(ui, |ui| {
                            ui.set_width(w);
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            if rows.is_empty() {
                                ui.add_space(crate::app::theme::space::SM);
                                ui.horizontal(|ui| {
                                    ui.add_space(crate::app::theme::space::MD);
                                    let empty = if self.launchpad.show_snoozed { tr!("hosting-no-snoozed-items-match-this-view") }
                                        else if loading { tr!("hosting-loading-results") }
                                        else if filtered { tr!("hosting-no-loaded-results-match-these-filters") }
                                        else if !problems.is_empty() { tr!("hosting-some-connected-services-could-not-return") }
                                        else if issue { tr!("hosting-no-open-issues-assigned-to-you") }
                                        else { tr!("hosting-nothing-needs-you-right-now") };
                                    ui.label(egui::RichText::new(empty).size(text::SMALL).color(c.fg3));
                                });
                                ui.add_space(crate::app::theme::space::SM);
                            }
                            for row in rows {
                                let url = s(row, "url");
                                let number = row["number"].as_u64().unwrap_or(0);
                                let stack = (!issue).then(|| stacks.get(&url)).flatten();
                                let triage_key = launchpad_triage_key(row);
                                let marked = triage_key.as_ref().and_then(|key| triage.get(key));
                                let row_actions = triage_key.is_some();
                                let compact = w < 592.0;
                                let height = match (compact, self.launchpad.density) {
                                    (true, LaunchpadDensity::Comfortable) => 46.0,
                                    (true, LaunchpadDensity::Compact) => 39.0,
                                    (false, LaunchpadDensity::Comfortable) => 36.0,
                                    (false, LaunchpadDensity::Compact) => 29.0,
                                };
                                let (r, resp) = ui.allocate_exact_size(vec2(w, height), Sense::click());
                                if resp.hovered() {
                                    ui.painter().rect_filled(r, CornerRadius::ZERO, c.hoverrow);
                                }
                                ui.painter().line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, c.white(0.05)));
                                let tone = match launchpad_attention(row) {
                                    "checks_blocked" | "changes_requested" | "merge_blocked" => BAD,
                                    "ready" => GOOD,
                                    "review_needed" => c.link,
                                    _ => c.fg3,
                                };
                                let (row_icon, icon_tone) = if stack.is_some() {
                                    (Icon::GitFork, c.link)
                                } else if matches!(marked, Some(LaunchpadTriage::Pinned)) {
                                    (Icon::Pin, c.link)
                                } else if issue {
                                    (Icon::CircleDot, c.link)
                                } else {
                                    (Icon::GitPullRequest, tone)
                                };
                                let icon_rect = Rect::from_center_size(pos2(r.left() + 19.0, r.center().y), Vec2::splat(24.0));
                                icons::paint(ui, icon_rect, row_icon, 14.0, icon_tone);
                                let opened_stack = stack.is_some() && {
                                    let link = ui.interact(icon_rect, resp.id.with("stack"), Sense::click()).tip(tr!("hosting-view-pull-request-stack"));
                                    link.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("hosting-view-pull-request-stack")));
                                    link.clicked()
                                };
                                if opened_stack {
                                    *open = Some(LaunchpadOpen::Stack(url.clone()));
                                }
                                let key = s(row, "key");
                                let num = if issue && !key.is_empty() { key } else { format!("#{}", row["number"].as_u64().unwrap_or(0)) };
                                let (age, color) = iso_age(&s(row, "updated"));
                                let age = ui.painter().layout_no_wrap(age, FontId::proportional(text::CAPTION), color);
                                let title = s(row, "title");
                                let meta = format!("{}  {num}", s(row, "repo"));
                                let left = r.left() + 34.0;
                                let age_x = r.right() - if row_actions { 36.0 } else { 12.0 } - age.size().x;
                                let text_y = if compact { r.top() + 13.0 } else { r.center().y };
                                let meta_y = if compact { r.bottom() - 13.0 } else { r.center().y };
                                let (checks, check_tone) = match row["checks"].as_str() {
                                    Some("passing") => (tr!("hosting-checks-passed"), GOOD),
                                    Some("pending") => (tr!("hosting-checks-pending"), super::theme::WARN),
                                    Some("failing") => (tr!("hosting-checks-failed"), BAD),
                                    _ => (tr!("hosting-checks-unavailable"), c.fg3),
                                };
                                let check_url = row["checks_url"].as_str();
                                let mut badge_left = age_x;
                                let mut opened_check = false;
                                if !issue {
                                    // A badge in the checks' status colour; it opens the checks when they have a page.
                                    let caption = widgets::fit(ui, checks, super::fonts::semibold(text::MICRO), check_tone,
                                        (age_x - left - 20.0).clamp(0.0, 116.0));
                                    let size = vec2(caption.size().x + 2.0 * crate::app::theme::space::CHIP.x, 16.0);
                                    let badge = Rect::from_min_size(pos2(age_x - 10.0 - size.x, meta_y - size.y / 2.0), size);
                                    if badge.left() >= left {
                                        badge_left = badge.left();
                                        let corner = CornerRadius::same(crate::app::theme::radius::pill(size.y));
                                        let badge_resp = if check_url.is_some() {
                                            widgets::clickable(ui, badge, resp.id.with("checks"), egui::Role::Link, checks, corner)
                                        } else {
                                            let r = ui.interact(badge, resp.id.with("checks"), Sense::hover());
                                            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, checks));
                                            r
                                        };
                                        widgets::paint_badge_frame(ui.painter(), badge, check_tone, false);
                                        if badge_resp.hovered() && check_url.is_some() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        ui.painter().galley(badge.center() - caption.size() / 2.0, caption, check_tone);
                                        let badge_resp = badge_resp.tip(if check_url.is_some() { tr!("hosting-open-check-details", checks = checks) } else { checks.to_owned() });
                                        if let Some(url) = check_url.filter(|_| badge_resp.clicked()) {
                                            *open = Some(LaunchpadOpen::Browser(url.to_owned()));
                                            opened_check = true;
                                        }
                                    }
                                }
                                let meta_width = if compact { badge_left - left - 12.0 } else { 176.0 };
                                let meta = widgets::fit(ui, &meta, FontId::proportional(text::CAPTION), c.fg3, meta_width.max(0.0));
                                let mut title_right = age_x - 12.0;
                                if !compact && !issue {
                                    title_right = badge_left - 12.0;
                                    let author = widgets::fit(ui, &s(row, "author"), FontId::proportional(text::CAPTION), c.fg2, 110.0);
                                    title_right -= author.size().x;
                                    ui.painter().galley(pos2(title_right, text_y - author.size().y / 2.0), author, c.fg2);
                                    title_right -= 12.0;
                                }
                                let title_x = if compact { left } else { left + meta_width + 12.0 };
                                let tg = widgets::fit(ui, &title, FontId::proportional(text::BODY), c.white(0.9), (title_right - title_x).max(0.0));
                                ui.painter().galley(pos2(title_x, text_y - tg.size().y / 2.0), tg, c.white(0.9));
                                ui.painter().galley(pos2(left, meta_y - meta.size().y / 2.0), meta, c.fg3);
                                ui.painter().galley(pos2(age_x, meta_y - age.size().y / 2.0), age, color);
                                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &title));
                                let resp = resp.tip(if issue { title } else { format!("{title}\n{checks}") });
                                let mut opened_menu = false;
                                if row_actions {
                                    let menu_rect = Rect::from_center_size(
                                        pos2(r.right() - 16.0, r.center().y), vec2(24.0, height - 4.0));
                                    let menu_label = if issue { tr!("hosting-issue-actions") } else { tr!("hosting-pull-request-actions") };
                                    let menu = ui.interact(menu_rect, resp.id.with("actions"), Sense::click()).tip(menu_label);
                                    menu.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, menu_label));
                                    if menu.hovered() {
                                        ui.painter().rect_filled(menu_rect, CornerRadius::same(crate::app::theme::radius::SM), c.white(0.08));
                                    }
                                    icons::paint(ui, menu_rect, Icon::EllipsisVertical, 15.0, c.fg2);
                                    opened_menu = menu.clicked();
                                    let mut actions = |ui: &mut Ui| {
                                        let mut actions = vec![
                                            (tr!("hosting-copy-link"), LaunchpadOpen::CopyLink(url.clone())),
                                            (tr!("hosting-open-in-browser-2"), LaunchpadOpen::Browser(url.clone())),
                                        ];
                                        if !issue && number != 0 {
                                            actions.insert(0, (tr!("hosting-open-pull-request"), LaunchpadOpen::PullRequest { url: url.clone(), number }));
                                            actions.insert(1, (tr!("hosting-check-out-2"), LaunchpadOpen::CheckoutPullRequest { url: url.clone(), number }));
                                        }
                                        if stack.is_some() {
                                            actions.insert(1, (tr!("hosting-view-stack"), LaunchpadOpen::Stack(url.clone())));
                                        }
                                        for (label, action) in actions {
                                            if ui.button(label).clicked() {
                                                *open = Some(action);
                                                ui.close();
                                            }
                                        }
                                        if let Some(key) = &triage_key {
                                            let mut set = |ui: &mut Ui, label: &str, value| {
                                                if ui.button(label).clicked() {
                                                    *open = Some(LaunchpadOpen::Triage { key: key.clone(), value });
                                                    ui.close();
                                                }
                                            };
                                            ui.separator();
                                            if self.launchpad.show_snoozed {
                                                set(ui, tr!("hosting-move-to-active"), None);
                                            } else if matches!(marked, Some(LaunchpadTriage::Pinned)) {
                                                set(ui, tr!("hosting-unpin"), None);
                                            } else {
                                                set(ui, tr!("hosting-pin"), Some(LaunchpadTriage::Pinned));
                                                set(ui, tr!("hosting-snooze-for-24-hours"), Some(LaunchpadTriage::SnoozedUntil(now + 86_400)));
                                                set(ui, tr!("hosting-snooze-for-7-days"), Some(LaunchpadTriage::SnoozedUntil(now + 604_800)));
                                                if let Some(updated) = launchpad_updated(row) {
                                                    set(ui, tr!("hosting-snooze-until-updated"), Some(LaunchpadTriage::SnoozedUntilUpdate(updated)));
                                                }
                                            }
                                        }
                                    };
                                    egui::Popup::menu(&menu).show(&mut actions);
                                    resp.context_menu(actions);
                                }
                                if resp.clicked() && !opened_check && !opened_menu && !opened_stack {
                                    *open = Some(if issue { LaunchpadOpen::Browser(url.clone()) } else {
                                        LaunchpadOpen::PullRequest { url, number }
                                    });
                                }
                            }
                        });
                    };
                    let pinned = |row: &Value| launchpad_triage_key(row)
                        .and_then(|key| triage.get(&key))
                        .is_some_and(|entry| matches!(entry, LaunchpadTriage::Pinned));
                    let (pinned_prs, prs): (Vec<_>, Vec<_>) = prs.into_iter().partition(pinned);
                    let (pinned_issues, issues): (Vec<_>, Vec<_>) = issues.into_iter().partition(pinned);
                    if self.launchpad.scope != LaunchpadScope::Issues && !pinned_prs.is_empty() {
                        list(ui, tr!("hosting-pinned-pull-requests"), &pinned_prs.iter().collect::<Vec<_>>(), false, &mut open);
                    }
                    if self.launchpad.scope != LaunchpadScope::PullRequests && !pinned_issues.is_empty() {
                        list(ui, tr!("hosting-pinned-issues"), &pinned_issues.iter().collect::<Vec<_>>(), true, &mut open);
                    }
                    if !connected.is_empty() && self.launchpad.scope != LaunchpadScope::Issues {
                        if prs.is_empty() {
                            if pinned_prs.is_empty() {
                                list(ui, tr!("hosting-pull-requests-2"), &[], false, &mut open);
                            }
                        } else {
                            match self.launchpad.group {
                                LaunchpadGroup::Attention => for (status, label) in PR_ATTENTION {
                                    let group: Vec<_> = prs.iter().filter(|row| launchpad_attention(row) == status).collect();
                                    if !group.is_empty() {
                                        list(ui, gitcraft_l10n::text(label), &group, false, &mut open);
                                    }
                                },
                                LaunchpadGroup::Repository => for (repo, rows) in launchpad_repository_groups(&prs) {
                                    list(ui, &tr!("hosting-pull-requests-3", repository = repo), &rows, false, &mut open);
                                },
                                LaunchpadGroup::Reviewer => for (reviewer, rows) in launchpad_reviewer_groups(&prs) {
                                    list(ui, &reviewer, &rows, false, &mut open);
                                },
                                LaunchpadGroup::Flat => {
                                    let rows: Vec<_> = prs.iter().collect();
                                    list(ui, tr!("hosting-pull-requests-2"), &rows, false, &mut open);
                                }
                            }
                        }
                    }
                    if !connected.is_empty() && self.launchpad.scope != LaunchpadScope::PullRequests
                        && (!issues.is_empty() || pinned_issues.is_empty())
                    {
                        if self.launchpad.group == LaunchpadGroup::Repository && !issues.is_empty() {
                            for (repo, rows) in launchpad_repository_groups(&issues) {
                                list(ui, &tr!("hosting-repository-issues", repository = repo), &rows, true, &mut open);
                            }
                        } else {
                            let issues: Vec<_> = issues.iter().collect();
                            list(ui, tr!("hosting-issues-assigned-to-you"), &issues, true, &mut open);
                        }
                    }
                    if loading {
                        ui.add_space(crate::app::theme::space::MD);
                        let label = if statuses.is_none() { tr!("hosting-checking-account-connections") } else { tr!("hosting-loading-results-from-connected-services") };
                        ui.label(egui::RichText::new(label).size(text::BODY).color(c.fg3));
                    }
                    if self.launchpad.opening_pr.is_some() {
                        ui.label(egui::RichText::new(tr!("hosting-looking-for-a-matching-repository")).size(text::SMALL).color(c.fg3));
                    }
                    if has_more {
                        ui.add_space(crate::app::theme::space::MD);
                        if widgets::button(ui, widgets::Kind::Default, None, tr!("hosting-load-more-results"), crate::app::theme::size::CONTROL, true).clicked() {
                            more = true;
                        }
                    }
                    ui.add_space(crate::app::theme::space::XL);
                });
            });
        });
        if let Some(action) = view_action {
            self.manage_launchpad_view(action);
        }
        match open {
            Some(LaunchpadOpen::Accounts) => self.open_prefs(Some("integrations")),
            Some(LaunchpadOpen::ProviderAccount(service)) => {
                self.open_prefs(Some("integrations"));
                if let Some(prefs) = &mut self.prefs {
                    prefs.service = service.into();
                }
            }
            Some(LaunchpadOpen::Browser(url)) => {
                self.launchpad.opening_pr = None;
                self.open_url(&url);
            }
            Some(LaunchpadOpen::CopyLink(url)) => self.copy(&url),
            Some(LaunchpadOpen::Triage { key, value }) => {
                match value {
                    Some(value) => { triage.insert(key, value); }
                    None => { triage.remove(&key); }
                }
                self.settings.set("launchpadTriage", triage);
            }
            Some(LaunchpadOpen::PullRequest { url, number }) => self.open_launchpad_pr(url, number, false),
            Some(LaunchpadOpen::CheckoutPullRequest { url, number }) => self.open_launchpad_pr(url, number, true),
            Some(LaunchpadOpen::Stack(url)) => {
                if let Some(stack) = stacks.get(&url)
                    && let Some(current) = stack_requests.iter().find(|request| request.url == url)
                {
                    let parent = stack.parent.map(|index| stack_requests[index].clone());
                    let dependents = stack.dependents.iter().map(|index| stack_requests[*index].clone()).collect();
                    self.show_pull_request_stack(current.clone(), parent, dependents);
                }
            }
            None => {}
        }
        if refresh {
            match &self.launchpad.workspace_remotes {
                Some(Loaded::Failed(_)) => self.launchpad.workspace_remotes = None,
                Some(Loaded::Ready(result)) if !result.errors.is_empty() => self.launchpad.workspace_remotes = None,
                _ => {}
            }
        }
        self.want_launchpad_workspace(&workspaces);
        if let Some((service, connection)) = retry_provider {
            self.retry_launchpad_provider(service, connection);
        }
        if refresh {
            self.launchpad_connections(true);
        }
        if more {
            for svc in LAUNCHPAD_SERVICES {
                if self.launchpad.pages.get(svc).is_some_and(|l| l.cursor.is_some() && !l.loading) {
                    self.want_launchpad(svc, true, false);
                }
            }
        }
    }

    /// Reload provider data while keeping the current view. Earlier requests are discarded by generation.
    pub(super) fn reset_launchpad(&mut self) {
        self.launchpad.statuses = None;
        self.launchpad.pages.clear();
        self.launchpad.checking_connections = false;
        self.launchpad.checking_provider.clear();
        self.launchpad.pending_refresh.clear();
        self.launchpad.workspace_remotes = None;
        self.launchpad.opening_pr = None;
        self.launchpad_generation += 1;
    }

    fn want_launchpad(&mut self, service: &'static str, more: bool, refresh: bool) {
        let generation = self.launchpad_generation;
        let list = self.launchpad.pages.entry(service.to_owned()).or_default();
        if list.loading {
            if refresh { self.launchpad.pending_refresh.insert(service); }
            return;
        }
        if list.started && !more && !refresh { return; }
        list.loading = true;
        list.started = true;
        let cursor = if more { list.cursor.clone() } else { None };
        self.spawn(move || {
            let r = gitcraft_core::hosting::launchpad_page(service, cursor.as_deref());
            super::Msg::Apply(Box::new(move |app: &mut App| {
                if app.launchpad_generation != generation {
                    return;
                }
                let list = app.launchpad.pages.entry(service.to_owned()).or_default();
                list.loading = false;
                let error = match r {
                    Ok(page) => {
                        let errors = (!page.items.errors.is_empty()).then(|| page.items.errors.join("\n"));
                        let mut entries = serde_json::to_value(page.items).unwrap_or_default();
                        if refresh {
                            if errors.is_some() {
                                retain_partial_results(&mut entries, &list.items);
                            }
                            list.items.clear();
                        }
                        list.items.push(entries);
                        list.cursor = page.cursor;
                        let changed = errors.is_some() && list.error != errors;
                        list.error = errors;
                        changed
                    }
                    Err(e) => {
                        let changed = list.error.as_deref() != Some(e.as_str());
                        list.error = Some(e);
                        changed
                    }
                };
                if error {
                    let text = tr!("hosting-could-not-load-all-launchpad-results", service = hosting::label(service));
                    if !app.notices.iter().any(|notice| !notice.read && notice.category == super::NoticeCategory::Hosting && notice.text == text) {
                        app.notify(&text, None, None, super::NoticeCategory::Hosting);
                    }
                }
                if app.launchpad.pending_refresh.remove(service) {
                    app.want_launchpad(service, false, true);
                }
            }))
        });
    }

    /// The status bar's hint and whether it opens the Launchpad (otherwise Accounts): a nudge
    /// to connect, or the first draft pull request that involves you.
    pub(crate) fn integration_hint(&mut self) -> Option<(String, bool)> {
        self.launchpad_load();
        let Some(Loaded::Ready(statuses)) = &self.launchpad.statuses else { return None };
        let connected: Vec<String> = statuses.iter().filter(|s| s.connected).map(|s| s.id.clone()).collect();
        if connected.is_empty() {
            return Some((tr!("hosting-connect-an-integration").into(), false));
        }
        let tab = self.active;
        self.repo(tab)?;
        if self.hosted.get(&tab).and_then(|h| h.remote.as_ref()).is_none() {
            self.want_remote(tab);
        }
        let service = match self.hosted.get(&tab).and_then(|h| h.remote.as_ref()) {
            Some(Loaded::Ready(Some(r))) => s(r, "service"),
            Some(Loaded::Ready(None)) => String::new(),
            _ => return None,
        };
        if !connected.contains(&service) {
            return Some((tr!("hosting-select-an-integration").into(), false));
        }
        let pages = self.launchpad.pages.get(&service)?;
        if pages.items.is_empty() {
            return None;
        }
        let (prs, _) = self.launchpad_items();
        Some((prs.iter().find(|p| p["draft"].as_bool().unwrap_or(false)).map(|p| tr!("hosting-is-in-draft", repository = s(p, "repo"), number = p["number"].as_u64().unwrap_or(0))).unwrap_or_else(|| tr!("hosting-no-pull-requests").into()), true))
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;

    #[test]
    fn workspace_membership_change_invalidates_the_launchpad_request() {
        let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&ctx, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        app.launchpad.workspace = "a".into();
        app.launchpad.workspace_request = 7;
        app.launchpad.workspace_remotes = Some(Loaded::Loading);
        app.workspace_members_changed("a");
        assert!(app.launchpad.workspace_remotes.is_none());
        assert_eq!(app.launchpad.workspace_request, 0);
        app.launchpad.workspace_request = 7;
        app.workspace_members_changed("b");
        assert_eq!(app.launchpad.workspace_request, 7);
    }

    #[test]
    fn partial_provider_reload_keeps_old_rows_and_takes_fresh_versions() {
        let previous = serde_json::json!({
            "pull_requests": [
                {"url":"https://example.invalid/pull/5","number":5,"repo":"demo/app","title":"Old title"},
                {"url":"https://example.invalid/pull/6","number":6,"repo":"demo/app","title":"Previous result"},
            ],
            "issues": []
        });
        let mut fresh = serde_json::json!({
            "pull_requests": [
                {"url":"https://example.invalid/pull/5","number":5,"repo":"demo/app","title":"New title"}
            ],
            "issues": []
        });
        retain_partial_results(&mut fresh, &[previous]);
        assert_eq!(fresh["pull_requests"].as_array().unwrap().len(), 2);
        assert_eq!(fresh["pull_requests"][0]["title"], "New title");
        assert_eq!(fresh["pull_requests"][1]["title"], "Previous result");
    }

    #[test]
    fn launchpad_reviewer_groups_distinguish_missing_assignments_and_deduplicate_people() {
        let rows = [
            serde_json::json!({"requested_reviewers":["riley","Riley","example/ui"]}),
            serde_json::json!({"requested_reviewers":[]}),
            serde_json::json!({}),
        ];
        let groups = launchpad_reviewer_groups(&rows);
        for label in ["@riley", "@example/ui", "No reviewers requested", "Reviewer unavailable"] {
            assert_eq!(groups[label].len(), 1);
        }
        assert!(launchpad_matches(&rows[0], "example/ui"));
    }

    #[test]
    fn launchpad_stacks_ignore_forks_other_repositories_and_ambiguous_parents() {
        let request = |number, repo, source, target, local| serde_json::json!({
            "url": format!("https://github.com/{repo}/pull/{number}"), "number": number, "repo": repo,
            "provider": "github", "source": source, "target": target, "same_repository": local
        });
        let mut rows = vec![
            request(1, "example/app", "infra", "main", true),
            request(2, "example/app", "ui", "infra", true),
            request(3, "example/app", "tests", "ui", true),
            request(4, "example/another", "infra", "main", true),
            request(5, "example/app", "infra", "main", false),
        ];
        let key = "https://github.com/example/app/pull/2";
        let (requests, stacks) = launchpad_stacks(&rows);
        assert_eq!(requests[stacks[key].parent.unwrap()].number, 1);
        assert_eq!(requests[stacks[key].dependents[0]].number, 3);
        rows.push(request(6, "example/app", "infra", "other", true));
        let (_, stacks) = launchpad_stacks(&rows);
        assert!(stacks[key].parent.is_none());
    }

    #[test]
    fn launchpad_snooze_wakes_only_on_its_deadline_or_a_newer_provider_update() {
        let deadline = LaunchpadTriage::SnoozedUntil(10);
        assert!(deadline.is_snoozed(9, Some(200)));
        assert!(!deadline.is_snoozed(10, None));
        let update = LaunchpadTriage::SnoozedUntilUpdate(200);
        assert!(update.is_snoozed(999, None));
        assert!(update.is_snoozed(999, Some(199)));
        assert!(update.is_snoozed(999, Some(200)));
        assert!(!update.is_snoozed(999, Some(201)));
    }

    #[test]
    fn headless_launchpad_keeps_rows_visible_beside_a_provider_access_error() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        let status = |id: &str| hosting::ServiceStatus { id: id.into(), connected: true, ..Default::default() };
        app.launchpad.statuses = Some(Loaded::Ready(vec![status("github"), status("gitlab")]));
        app.launchpad.pages.insert("github".into(), List {
            items: vec![serde_json::json!({
                "pull_requests": [{"title":"Successful provider result","repo":"demo/app","number":4}],
                "issues": []
            })],
            started: true, ..Default::default()
        });
        app.launchpad.pages.insert("gitlab".into(), List {
            error: Some("GitLab: 403: token lacks a required scope".into()),
            started: true, ..Default::default()
        });
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.launchpad(ui));
        output.textures_delta.clear();
        let visible: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        }).collect();
        for label in ["Successful provider result", "GitLab", "Check permissions or reconnect", "Retry", "Account Settings"] {
            assert!(visible.contains(&label), "missing {label}");
        }
        assert!(!visible.iter().any(|label| label.contains("Connect a hosting")));
    }

    #[test]
    fn headless_restored_hosted_sections_wait_for_an_explicit_request() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let repo = RepoTab::new("/repo");
        app.hosted_mut(10).remote = Some(Loaded::Ready(Some(serde_json::json!({"provider":"github"}))));
        let mut later = Vec::new();
        ctx.run_ui(egui::RawInput::default(), |ui| {
            app.hosted_section(true, ui, 10, &repo, true, "", &mut later);
            app.hosted_section(false, ui, 10, &repo, true, "", &mut later);
        }).textures_delta.clear();
        assert!(later.is_empty(), "restoring an expanded section queued a remote request");
    }

    #[test]
    fn tracker_change_discards_loaded_issues_and_outstanding_requests() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        app.repos.insert(10, crate::app::repo::RepoTab::new("/repo"));
        let source = app.issue_source(10).unwrap();
        let h = app.hosted_mut(10);
        h.issue_source = Some(source);
        h.issues.items.push(serde_json::json!({"title":"old"}));
        h.issues.started = true;
        h.issues.request = 42;
        app.settings.set("repoPrefs", serde_json::json!({"/repo":{"tracker":{"kind":"jira"}}}));
        app.invalidate_stale_issues();
        let list = &app.hosted[&10].issues;
        assert!(list.items.is_empty() && !list.started);
        assert_ne!(list.request, 42);
    }

    #[test]
    fn saved_launchpad_views_round_trip_and_are_scoped_to_the_profile_settings() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let expected = LaunchpadView {
            scope: LaunchpadScope::Issues,
            search: "documentation".into(),
            provider: "github".into(),
            role: "assignee".into(),
            workspace: "project".into(),
            group: LaunchpadGroup::Repository,
            density: LaunchpadDensity::Compact,
        };
        app.launchpad.apply_view(expected.clone());
        app.manage_launchpad_view(LaunchpadViewAction::Save);
        let mut dialog = app.dialog.take().unwrap().text_value("value", "Documentation");
        (dialog.choices.remove(0).then)(&mut app, &dialog.values);
        let saved = app.named_launchpad_views();
        assert_eq!(saved[0].view, expected);

        let profile = app.settings.settings_value();
        app.settings.replace_settings(serde_json::json!({}));
        app.launchpad.reset_view();
        assert!(app.named_launchpad_views().is_empty());
        assert_eq!(app.launchpad.view(), LaunchpadView::default());
        app.settings.replace_settings(profile);
        app.launchpad.apply_view(app.named_launchpad_views()[0].view.clone());
        assert_eq!(app.launchpad.view(), expected);
        app.reset_launchpad();
        assert_eq!(app.launchpad.view(), expected);

        app.manage_launchpad_view(LaunchpadViewAction::Rename("Documentation".into()));
        let mut dialog = app.dialog.take().unwrap().text_value("value", "Docs queue");
        (dialog.choices.remove(0).then)(&mut app, &dialog.values);
        assert_eq!(app.named_launchpad_views()[0].name, "Docs queue");
        assert_eq!(app.named_launchpad_views()[0].view, expected);
        app.manage_launchpad_view(LaunchpadViewAction::Delete("Docs queue".into()));
        let mut dialog = app.dialog.take().unwrap();
        (dialog.choices.remove(0).then)(&mut app, &dialog.values);
        assert!(app.named_launchpad_views().is_empty());
    }

    #[test]
    fn launchpad_search_matches_loaded_metadata() {
        let row = serde_json::json!({"title": "Fix desktop layout", "repo": "owner/GitCraft", "author": "Contributor", "number": 117, "source": "graph/columns", "labels": ["UI polish"]});
        for query in ["layout", "owner/gitcraft", "contrib", "#117", "graph/", "ui polish"] {
            assert!(launchpad_matches(&row, query));
        }
        assert!(!launchpad_matches(&row, "#11"));
        assert!(!launchpad_matches(&row, "unrelated"));
    }

    #[test]
    fn launchpad_routes_only_a_matching_native_repository() {
        let repo = hosting::parse_remote("git@github.com:Example/Main.git", "").unwrap();
        let matches = |address| launchpad_pr_matches(&repo, &url::Url::parse(address).unwrap(), 31);
        assert!(matches("https://github.com/example/main/pull/31"));
        assert!(!matches("https://other.example/example/main/pull/31"));
        assert!(!matches("https://github.com/fork/main/pull/31"));
        assert!(!matches("https://github.com/example/main/pull/30"));
        let row = serde_json::json!({"url":"https://github.com/example/main/issues/12", "provider":"github"});
        assert!(launchpad_workspace_matches(std::slice::from_ref(&repo), &row, true));
        let external = serde_json::json!({"url":"https://github.com/example/main-next/issues/12", "provider":"github"});
        assert!(!launchpad_workspace_matches(&[repo], &external, true));
    }

    #[test]
    fn headless_launchpad_filters_loaded_rows_and_keeps_the_view_on_refresh() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        app.launchpad.statuses = Some(Loaded::Ready(vec![hosting::ServiceStatus {
            id: "github".into(), label: "GitHub".into(), host: "github.com".into(),
            connected: true, account: None, error: None,
        }]));
        app.launchpad.pages.insert("github".into(), List {
            items: vec![serde_json::json!({
                "pull_requests": [{"title":"Graph PR","repo":"demo/app","number":4}],
                "issues": [{"title":"Graph issue","repo":"demo/app","number":5},{"title":"Other issue","repo":"demo/app","number":6}],
            })],
            started: true, ..Default::default()
        });
        app.launchpad.search = "graph".into();
        app.launchpad.scope = LaunchpadScope::Issues;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.launchpad(ui));
        output.textures_delta.clear();
        let visible: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        }).collect();
        assert!(visible.contains(&"Graph issue"));
        assert!(!visible.contains(&"Other issue") && !visible.contains(&"Graph PR"));
        app.reset_launchpad();
        assert_eq!(app.launchpad.search, "graph");
        assert!(app.launchpad.scope == LaunchpadScope::Issues);
    }

    #[test]
    fn headless_launchpad_separates_ready_and_unknown_checks() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        app.launchpad.statuses = Some(Loaded::Ready(vec![hosting::ServiceStatus {
            id: "github".into(), label: "GitHub".into(), host: "github.com".into(),
            connected: true, account: None, error: None,
        }]));
        app.launchpad.pages.insert("github".into(), List {
            items: vec![serde_json::json!({
                "pull_requests": [
                    {"title":"Needs a review","repo":"demo/app","number":4,"attention":"review_needed"},
                    {"title":"Verified","repo":"demo/app","number":5,"attention":"ready","checks":"passing"},
                    {"title":"Status not provided","repo":"demo/app","number":6,"attention":"unknown"},
                ]
            })],
            started: true, ..Default::default()
        });
        for width in [500.0, 1000.0] {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 780.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| app.launchpad(ui));
            output.textures_delta.clear();
            let labels: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text()),
                _ => None,
            }).collect();
            for label in ["Review needed (1)", "Ready (1)", "Status unavailable (1)", "Checks passed", "Checks unavailable"] {
                assert!(labels.contains(&label), "missing {label} at {width}");
            }
        }
    }

    #[test]
    fn open_pr_uses_the_tracking_branch_and_distinguishes_forks() {
        let fork = |owner| hosting::parse_remote(&format!("https://github.com/{owner}/app.git"), "").unwrap();
        let list = OpenPrList {
            items: vec![
                OpenPr { number: 2, branch: "topic".into(), sha: "shared".into(), remote: Some(fork("other")), url: "https://github.com/other/app/pull/2".into() },
                OpenPr { number: 3, branch: "topic".into(), sha: "shared".into(), remote: Some(fork("mine")), url: "https://github.com/other/app/pull/3".into() },
                OpenPr { number: 4, branch: "merge-request".into(), sha: "exact".into(), remote: None, url: String::new() },
            ].into(),
            remotes: HashMap::from([("team".into(), fork("other")), ("team/fork".into(), fork("mine"))]),
            ..Default::default()
        };
        let view = gitcraft_core::session::RepoView {
            path: String::new(), name: String::new(),
            data: git::RepoData { remotes: vec!["team".into(), "team/fork".into()], ..Default::default() },
            graph: gitcraft_core::graph::GraphLayout { width: 0, rows: Vec::new() },
            history_cursor: None, undo: Default::default(),
        };
        let reference = |kind, name: &str, sha: &str, upstream: &str| GitRef {
            name: name.into(), full: String::new(), sha: sha.into(), kind,
            upstream: upstream.into(), upstream_gone: false, ahead: 0, behind: 0,
        };
        assert_eq!(list.for_ref(&view, &reference(RefKind::Remote, "team/fork/topic", "shared", "")), Some(3));
        assert_eq!(list.for_ref(&view, &reference(RefKind::Local, "local-topic", "ahead", "team/fork/topic")), Some(3));
        assert_eq!(list.for_ref(&view, &reference(RefKind::Local, "topic", "shared", "")), None);
        assert_eq!(list.for_ref(&view, &reference(RefKind::Local, "merge-request", "exact", "")), Some(4));
        // Bitbucket Cloud lists the source commit abbreviated to 12 characters.
        let abbreviated = OpenPrList { items: vec![OpenPr { number: 959, branch: "hotfix/fix".into(), sha: "ab277b5ffa2c".into(), remote: None, url: String::new() }].into(), ..Default::default() };
        let full = "ab277b5ffa2c0123456789abcdef0123456789ab";
        assert_eq!(abbreviated.for_ref(&view, &reference(RefKind::Local, "hotfix/fix", full, "")), Some(959));
        assert_eq!(abbreviated.for_ref(&view, &reference(RefKind::Local, "hotfix/fix", "0000000000000000000000000000000000000000", "")), None);
        assert!(same_tip("ab277b5ffa2c", full) && !same_tip("ab277b5", full) && !same_tip("", full));
        // Pull requests from one branch into several destinations: the newest is the branch's.
        let two = OpenPrList { items: vec![
            OpenPr { number: 7, branch: "topic".into(), sha: "a".into(), remote: Some(fork("mine")), url: String::new() },
            OpenPr { number: 9, branch: "topic".into(), sha: "a".into(), remote: Some(fork("mine")), url: String::new() },
            OpenPr { number: 8, branch: "topic".into(), sha: "a".into(), remote: Some(fork("mine")), url: String::new() },
        ].into(), remotes: HashMap::from([("team/fork".into(), fork("mine"))]), ..Default::default() };
        assert_eq!(two.for_ref(&view, &reference(RefKind::Remote, "team/fork/topic", "a", "")), Some(9));
        assert_eq!(list.for_ref(&view, &reference(RefKind::Tag, "merge-request", "exact", "")), None);
        // The branch menu's "View pull request" and "Copy link" use the same match, with its web address.
        assert_eq!(list.link_for_ref(&view, &reference(RefKind::Local, "local-topic", "ahead", "team/fork/topic")), Some((3, "https://github.com/other/app/pull/3".into())));
        assert_eq!(list.link_for_ref(&view, &reference(RefKind::Local, "topic", "shared", "")), None);
        // Without a web address from the hosting service there is nothing to open.
        assert_eq!(list.link_for_ref(&view, &reference(RefKind::Local, "merge-request", "exact", "")), None);
        // A branch the graph shows with a paired remote branch gets that pair's pull request in its menu.
        let mut paired_view = view;
        paired_view.data.refs = vec![
            GitRef { full: "refs/heads/topic".into(), ..reference(RefKind::Local, "topic", "shared", "") },
            GitRef { full: "refs/remotes/team/topic".into(), ..reference(RefKind::Remote, "team/topic", "shared", "") },
        ];
        assert_eq!(list.link_for_ref(&paired_view, &paired_view.data.refs[0]), None);
        assert_eq!(list.link_for_branch(&paired_view, &paired_view.data.refs[0]), Some((2, "https://github.com/other/app/pull/2".into())));
    }

    #[test]
    fn headless_stash_and_pull_expires_open_pull_requests_only_after_integration() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        let fixture = tempfile::tempdir().unwrap();
        let path = fixture.path().to_string_lossy().into_owned();
        let tab = app.repo_tab_id(&path);
        for integrated in [false, true] {
            app.hosted_mut(tab).open = Some(OpenPrCache::Loading { request: 1, previous: None });
            let result = gitcraft_core::actions::ActionResult { ok: false, message: "Test pull result".into() };
            let result = if integrated {
                gitcraft_core::actions::DesktopActionResult::PullIntegrated(result)
            } else {
                gitcraft_core::actions::DesktopActionResult::Performed(result)
            };
            app.handle(super::super::Msg::Acted {
                tab, path: path.clone(), action: Box::new(Action::StashAndPull { mode: "ffonly".into(), initialize_submodules: false, review: None }),
                quiet: false, dialog_token: None, result,
            });
            assert_eq!(app.hosted_mut(tab).open.is_none(), integrated);
        }
    }

    #[test]
    fn open_pr_cache_ignores_invalidated_requests() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        let tab = 12;
        let expires = Instant::now() + OPEN_PR_REFRESH;
        app.hosted_mut(tab).open = Some(OpenPrCache::Loading { request: 1, previous: None });
        app.invalidate_open_prs(tab);
        app.open_prs_loaded(tab, 1, expires, None, Some(OpenPrList::default()));
        assert!(app.hosted_mut(tab).open.is_none());
        app.hosted_mut(tab).open = Some(OpenPrCache::Loading { request: 2, previous: None });
        app.open_prs_loaded(tab, 1, expires, None, Some(OpenPrList::default()));
        assert!(matches!(app.hosted_mut(tab).open, Some(OpenPrCache::Loading { request: 2, .. })));
        app.open_prs_loaded(tab, 2, expires, None, Some(OpenPrList::default()));
        assert!(matches!(app.hosted_mut(tab).open, Some(OpenPrCache::Cached { list: Some(_), .. })));

        let stale = super::super::unique_id();
        app.hosted_mut(tab).open = Some(OpenPrCache::Loading { request: stale, previous: None });
        app.open_pr_queries.invalidate(Some("example/repo"));
        app.open_prs_loaded(tab, stale, expires, Some("example/repo"), Some(OpenPrList::default()));
        assert!(matches!(app.hosted_mut(tab).open, Some(OpenPrCache::Cached { list: None, .. })));

        let independent = super::super::unique_id();
        app.hosted_mut(tab).open = Some(OpenPrCache::Loading { request: independent, previous: None });
        app.open_pr_queries.invalidate(Some("example/repo"));
        app.open_prs_loaded(tab, independent, expires, Some("example/other"), Some(OpenPrList::default()));
        assert!(matches!(app.hosted_mut(tab).open, Some(OpenPrCache::Cached { list: Some(_), .. })));

        let failed = super::super::unique_id();
        let previous = Some(OpenPrList { query: "example/other".into(), items: vec![OpenPr {
            number: 3, branch: "dev".into(), sha: "tip".into(), remote: None, url: String::new(),
        }].into(), remotes: HashMap::new() });
        app.hosted_mut(tab).open = Some(OpenPrCache::Loading { request: failed, previous });
        app.open_prs_loaded(tab, failed, expires, Some("example/other"), None);
        assert_eq!(app.hosted_mut(tab).open.as_ref().unwrap().list().unwrap().items.len(), 1);
        let unresolved = super::super::unique_id();
        let previous = app.hosted_mut(tab).open.take().and_then(|cache| match cache {
            OpenPrCache::Cached { list, .. } => list,
            _ => None,
        });
        app.hosted_mut(tab).open = Some(OpenPrCache::Loading { request: unresolved, previous });
        app.open_prs_loaded(tab, unresolved, expires, None, None);
        assert!(app.hosted_mut(tab).open.as_ref().unwrap().list().is_none());

        // Branch menus use only a current list: not the previous one kept during a reload, nor an expired one.
        let menu_list = || Some(OpenPrList { query: "example/repo".into(), items: vec![OpenPr {
            number: 4, branch: "dev".into(), sha: "tip".into(), remote: None, url: "https://example.test/pr/4".into(),
        }].into(), remotes: HashMap::new() });
        app.hosted_mut(tab).open = Some(OpenPrCache::Loading { request: super::super::unique_id(), previous: menu_list() });
        assert!(app.cached_open_prs(tab).is_none());
        app.hosted_mut(tab).open = Some(OpenPrCache::Cached { until: std::time::Instant::now() - std::time::Duration::from_secs(1), list: menu_list() });
        assert!(app.cached_open_prs(tab).is_none());
        app.hosted_mut(tab).open = Some(OpenPrCache::Cached { until: std::time::Instant::now() + std::time::Duration::from_secs(60), list: menu_list() });
        assert!(app.cached_open_prs(tab).is_some());
    }

    #[test]
    fn open_pr_pages_keep_later_results_and_deduplicate_with_a_fixed_budget() {
        let mut read = 0;
        let (items, next) = open_pr_pages(None, |cursor| {
            if read == 0 {
                assert!(cursor.is_none());
            } else {
                assert_eq!(cursor, Some(read.to_string().as_str()));
            }
            read += 1;
            Ok(gitcraft_core::pagination::Page {
                items: vec![
                    hosting::PullRequest { number: 1, ..Default::default() },
                    hosting::PullRequest { number: 10 + read as u64, ..Default::default() },
                ],
                cursor: Some(read.to_string()),
            })
        }).unwrap();
        let OpenPrNext::Resume(next) = next else { panic!("Four pages should leave a continuation"); };
        assert_eq!(next.next, "4");
        assert_eq!(open_pr_pages(Some(&next), |cursor| {
            assert_eq!(cursor, Some("4"));
            Ok(gitcraft_core::pagination::Page { items: Vec::new(), cursor: None })
        }).unwrap().1, OpenPrNext::Complete);
        let expired = open_pr_pages(Some(&next), |_| Err("410: Continuation expired".into())).unwrap();
        assert_eq!(expired.1, OpenPrNext::Restart);
        let looping = open_pr_pages(Some(&next), |_| {
            Ok(gitcraft_core::pagination::Page { items: Vec::new(), cursor: Some("1".into()) })
        }).unwrap();
        assert_eq!(looping.1, OpenPrNext::Restart);
        assert_eq!(read, OPEN_PR_PAGES);
        assert_eq!(items.iter().map(|pr| pr.number).collect::<Vec<_>>(), [1, 11, 12, 13, 14]);
        let early = open_pr_pages(None, |cursor| if cursor.is_some() { Err("Unavailable".into()) } else {
            Ok(gitcraft_core::pagination::Page {
                items: vec![hosting::PullRequest { number: 1, ..Default::default() }],
                cursor: Some("next".into()),
            })
        }).unwrap();
        assert_eq!(early.0.len(), 1);
        assert!(matches!(early.1, OpenPrNext::Resume(cursor) if cursor.next == "next"));
    }

    #[test]
    fn open_pr_cache_shares_concurrent_reads_and_refreshes_when_invalidated() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let queries = OpenPrQueries::default();
        let calls = AtomicUsize::new(0);
        let read = || queries.read("github\0github.com\0owner/repo", super::super::unique_id(), |_| {
            calls.fetch_add(1, Ordering::Relaxed);
            Some((Vec::new(), OpenPrNext::Complete))
        }).unwrap();
        std::thread::scope(|scope| {
            let linked = scope.spawn(read);
            assert!(read().items.is_some());
            assert!(linked.join().unwrap().items.is_some());
        });
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        queries.invalidate(Some("github\0github.com\0owner/repo"));
        assert!(read().items.is_some());
        assert_eq!(calls.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn inline_drafts_follow_their_file_and_patch_side() {
        let mut ui = PrUi { review_file: "a".into(), ..PrUi::default() };
        let lines = review_lines("@@ -1 +1 @@\n-old\n+new");
        ui.pick_review_line(Some(lines[0].clone()));
        ui.inline_text = "first".into();
        ui.pick_review_line(Some(lines[1].clone()));
        assert!(ui.inline_text.is_empty());
        ui.pick_review_line(None);
        ui.review_file = "b".into();
        ui.pick_review_line(Some(lines[0].clone()));
        assert!(ui.inline_text.is_empty());
        ui.pick_review_line(None);
        ui.review_file = "a".into();
        ui.pick_review_line(Some(lines[0].clone()));
        assert_eq!(ui.inline_text, "first");
    }

    #[test]
    fn review_cache_tracks_the_destination_and_target_even_at_the_same_head() {
        let mut pr = serde_json::json!({"url":"https://github.com/owner/name/pull/3","source_sha":"same","target":"main"});
        let key = ReviewKey::from_pr(&pr);
        let mut remote = hosting::parse_remote("https://github.com/owner/name", "").unwrap();
        assert!(key.accepts(&remote, 3));
        remote.web = "https://github.com/other/name".into();
        assert!(!key.accepts(&remote, 3));
        pr["target"] = serde_json::json!("release");
        assert_ne!(key, ReviewKey::from_pr(&pr));
    }

    #[test]
    fn review_progress_survives_restart_and_stays_local_to_the_patch_revision() {
        use crate::settings::Store;
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("settings.json");
        let files = [serde_json::json!({"path":"private-a.rs","patch_digest":"first-patch"}), serde_json::json!({"path":"private-b.rs"})];
        let key = hosting::review_progress_id("repo/one@first", "private-a.rs", "first-patch");
        let mut settings = Store::open_at(file.clone());
        settings.set_reviewed("default".into(), key.clone(), true);
        settings.flush().unwrap();
        drop(settings);
        let saved = std::fs::read_to_string(&file).unwrap();
        assert!(!saved.contains("private-a.rs") && !saved.contains("repo/one"));
        let mut settings = Store::open_at(file.clone());
        let mut different = ReviewProgress::default();
        different.update("repo/one@first", &[serde_json::json!({"path":"private-a.rs","patch_digest":"other-patch"})], &settings);
        assert!(different.reviewed.is_empty());
        let mut progress = ReviewProgress::default();
        assert!(progress.update("repo/one@first", &files, &settings));
        assert_eq!(progress.reviewed.len(), 1);
        assert!(progress.reviewed.contains("private-a.rs"));
        assert!(!progress.update("repo/one@first", &files, &settings));
        for other in ["repo/two@first", "repo/one@second"] {
            assert!(progress.update(other, &files, &settings));
            assert!(progress.reviewed.is_empty());
        }
        assert!(progress.update("repo/one@first", &files[1..], &settings));
        assert!(progress.reviewed.is_empty());
        settings.set_reviewed("default".into(), key, false);
        settings.flush().unwrap();
        let mut reopened = ReviewProgress::default();
        reopened.update("repo/one@first", &files, &Store::open_at(file));
        assert!(reopened.reviewed.is_empty());
    }

    #[test]
    fn review_progress_merges_under_the_limit_and_survives_stale_profile_switches() {
        use crate::settings::Store;
        use gitcraft_core::settings_file::MAX_REVIEW_MARKS;
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("settings.json");
        let mut initial = Store::open_at(file.clone());
        let profiles = serde_json::json!([{"id":"default","settings":{}},{"id":"b","settings":{}}]);
        initial.set_root("profiles", profiles.clone());
        let existing: HashMap<_, _> = (0..MAX_REVIEW_MARKS-1).map(|i| (i.to_string(), i)).collect();
        initial.set_root("reviewedFiles", serde_json::json!({"default": existing}));
        initial.flush().unwrap();
        let mut first = Store::open_at(file.clone());
        let mut second = Store::open_at(file.clone());
        let mut switcher = Store::open_at(file.clone());
        first.set_reviewed("default".into(), "first".into(), true);
        second.set_reviewed("default".into(), "second".into(), true);
        first.flush().unwrap();
        switcher.set_root("profiles", profiles);
        switcher.set_root("activeProfile", "b");
        switcher.replace_settings(serde_json::json!({}));
        switcher.set_reviewed("b".into(), "second".into(), true);
        switcher.flush().unwrap();
        second.flush().unwrap();
        let mut reopened = Store::open_at(file.clone());
        assert_eq!(reopened.reviewed_files().unwrap().len(), 1);
        reopened.set_root("activeProfile", "default");
        let saved = reopened.reviewed_files().unwrap();
        assert_eq!(saved.len(), MAX_REVIEW_MARKS);
        assert!(!saved.contains_key("0"));
        assert!(saved.contains_key("first") && saved.contains_key("second"));
        second.set_reviewed("default".into(), "second".into(), false);
        second.flush().unwrap();
        let mut after = Store::open_at(file);
        assert!(after.reviewed_files().unwrap().contains_key("second"));
        after.set_root("activeProfile", "default");
        assert!(!after.reviewed_files().unwrap().contains_key("second"));
    }

    #[test]
    fn inline_comments_disambiguate_replacements_and_keep_unmatched_notes() {
        let lines = review_lines("@@ -1,2 +1,3 @@\n-old\n+new\n+extra\n context");
        let comments = [
            serde_json::json!({"path":"a", "side":"LEFT", "line":1}),
            serde_json::json!({"path":"a", "side":"RIGHT", "line":1}),
            serde_json::json!({"path":"a", "side":"LEFT", "line":2}),
            serde_json::json!({"path":"a", "side":"RIGHT", "line":10}),
            serde_json::json!({"path":"a", "side":"RIGHT", "line":1, "outdated":true}),
            serde_json::json!({"path":"b", "side":"RIGHT", "line":1}),
        ];
        let (inline, other) = inline_comments(&lines,&comments,"a");
        assert_eq!(inline[&0], [&comments[0]]);
        assert_eq!(inline[&1], [&comments[1]]);
        assert_eq!(inline[&3], [&comments[2]]);
        assert_eq!(other,[&comments[3], &comments[4]]);
    }

    #[test]
    fn patch_lines_get_their_side_and_number() {
        let lines = review_lines("@@ -10,3 +20,4 @@ fn x\n keep\n-old\n+new\n+more\n\\ No newline at end of file");
        let got: Vec<(&str, u64, Option<u64>)> = lines.iter().map(|l| (l.side, l.number, l.previous)).collect();
        assert_eq!(got, [("RIGHT", 20, Some(10)), ("LEFT", 11, None), ("RIGHT", 21, None), ("RIGHT", 22, None)]);
        assert!(review_lines("").is_empty());
    }
}
