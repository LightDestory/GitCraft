//! Preferences, over the whole window below the menu bar: the sections on the left, the chosen
//! section on the right, each setting a row with its label, control and help, as in the desktop
//! app. Repo-Specific Preferences follow for the repository in front.

use super::widgets::Tip;
use super::App;
use super::icons::{self, Icon};
use super::repo::Loaded;
use super::theme::{ACCENT, GOOD, WARN, p, radius, size, space};
use super::widgets::{self, Kind, REMOVED};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use gitcraft_core::actions::Action;
use gitcraft_core::ai::{ENDPOINT_PRESETS, endpoint_preset};
use gitcraft_core::hosting::SecretStatus;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use crate::app::theme::text;

/// Where a preference is kept.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Setting(String),
    /// `repoPrefs[path][key]`.
    Repo(String, String),
    /// Git config: scope, repository (for local), key.
    Config(String, Option<String>, String),
    /// `ai[key]`.
    Ai(String),
    /// `integrations[key]`.
    Integration(String),
}

#[derive(Default)]
pub struct PrefsUi {
    pub section: String,
    search: String,
    /// What text fields hold while they are being edited.
    pub buffers: HashMap<String, String>,
    /// Fields edited but not saved yet (by buffer id): saved when the section changes or
    /// Preferences close, as they would be when the field loses focus.
    pub pending: HashMap<String, (Target, Pending)>,
    pub versions: Option<Loaded<gitcraft_core::prefs::Versions>>,
    /// The Git path `versions` was read for; General can change it too.
    versions_for: String,
    #[cfg(windows)]
    git_installations: Option<Loaded<Vec<String>>>,
    pub service: String,
    pub models: Option<(String, Loaded<Vec<gitcraft_core::ai_models::Model>>)>,
    pub test: Option<(String, bool, String)>,
    ai_connection: Option<(String, String)>,
    pub ai_key: Option<(String, Loaded<SecretStatus>)>,
    ai_key_request: u64,
    pub program: Option<(String, String, Result<String, String>)>,
    editor_launcher: Option<(String, String, Loaded<String>)>,
    pub gitflow: Option<gitcraft_core::manage::GitflowConfig>,
    pub lfs: Option<gitcraft_core::manage::LfsInfo>,
    pub sparse: Option<gitcraft_core::manage::SparseInfo>,
    pub submodules: Option<Vec<gitcraft_core::manage::Submodule>>,
    credential_presence: Option<Loaded<gitcraft_core::credential_status::Presence>>,
    theme_preview: Option<super::theme::Theme>,
}

/// What Preferences read and run, kept on the app rather than in [`PrefsUi`], which is taken out
/// while Preferences are drawn: reads asked for and tasks started while drawing land here.
#[derive(Default)]
pub struct PrefsData {
    pub config: HashMap<String, Loaded<HashMap<String, String>>>,
    pub account: Option<Loaded<gitcraft_core::accounts::AccountInfo>>,
    pub statuses: Option<Loaded<Vec<gitcraft_core::hosting::ServiceStatus>>>,
    /// The preferences task running, which turns its buttons off.
    /// The tasks running, by name: Find Automatically and Test Connection (and the rest) never share one flag.
    pub busy: Vec<String>,
}

/// How a field's edit is saved.
#[derive(Clone, Copy, Debug)]
pub enum Pending {
    Text,
    Number(f64, f64),
}

struct PrefSection {
    id: &'static str,
    label: &'static str,
    icon: Icon,
    tasks: &'static str,
}

const GENERAL_SECTIONS: [PrefSection; 14] = [
    PrefSection { id: "general", label: msg!("prefs-general"), icon: Icon::Cog, tasks: msg!("prefs-auto-fetch-interval-prune-deleted-branches") },
    PrefSection { id: "profiles", label: msg!("prefs-profiles"), icon: Icon::Users, tasks: msg!("prefs-profile-preferences-git-author-name-and") },
    PrefSection { id: "ssh", label: "SSH", icon: Icon::ShieldCheck, tasks: msg!("prefs-ssh-agent-ssh-keys-authentication-private") },
    PrefSection { id: "integrations", label: msg!("prefs-integrations"), icon: Icon::Plug, tasks: msg!("prefs-connect-a-hosting-account-github-gitlab") },
    PrefSection { id: "gpg", label: msg!("prefs-commit-signing"), icon: Icon::FileSignature, tasks: msg!("prefs-sign-commits-gpg-keys-ssh-signing") },
    PrefSection { id: "ui", label: msg!("prefs-ui-customization"), icon: Icon::Paintbrush, tasks: msg!("prefs-theme-zoom-title-bar-menus-graph") },
    PrefSection { id: "notifications", label: msg!("prefs-notifications"), icon: Icon::Bell, tasks: msg!("prefs-desktop-notifications-success-toasts-notificatio") },
    PrefSection { id: "editor", label: msg!("prefs-editor"), icon: Icon::Code, tasks: msg!("prefs-fonts-line-numbers-syntax-highlighting-editorconfig") },
    PrefSection { id: "cli", label: msg!("prefs-in-app-terminal"), icon: Icon::SquareTerminal, tasks: msg!("prefs-shell-terminal-font-line-height-cursor") },
    PrefSection { id: "tools", label: msg!("prefs-external-tools"), icon: Icon::Wrench, tasks: msg!("prefs-tools-editor-formatter-and-terminal") },
    PrefSection { id: "ai", label: msg!("prefs-ai"), icon: Icon::Sparkles, tasks: msg!("prefs-commit-message-generation-model-provider-github") },
    PrefSection { id: "agents", label: msg!("prefs-agents"), icon: Icon::Bot, tasks: msg!("prefs-agent-sidebar-worktree-activity-background-sessi") },
    PrefSection { id: "commit", label: msg!("prefs-commit"), icon: Icon::GitCommitHorizontal, tasks: msg!("prefs-commit-template-summary-description-hooks-signin") },
    PrefSection { id: "experimental", label: msg!("prefs-experimental"), icon: Icon::FlaskConical, tasks: msg!("prefs-preview-features-experimental-settings") },
];

const REPO_SECTIONS: [PrefSection; 9] = [
    PrefSection { id: "gitflow", label: "Gitflow", icon: Icon::ArrowLeftRight, tasks: msg!("prefs-production-and-development-branches-feature-pref") },
    PrefSection { id: "githooks", label: msg!("prefs-git-hooks"), icon: Icon::Brackets, tasks: msg!("prefs-hook-folder-hook-paths-git-scripts") },
    PrefSection { id: "lfs", label: "LFS", icon: Icon::FileText, tasks: msg!("prefs-large-file-storage-track-large-files") },
    PrefSection { id: "encoding", label: msg!("prefs-encoding"), icon: Icon::Type, tasks: msg!("prefs-character-encoding-utf-8-unicode-file") },
    PrefSection { id: "conflict", label: msg!("prefs-conflict-prevention"), icon: Icon::GitMerge, tasks: msg!("prefs-detect-conflicts-before-merging-conflict-base") },
    PrefSection { id: "issues", label: msg!("prefs-issue-tracker"), icon: Icon::ListTodo, tasks: msg!("prefs-issue-tracker-repository-project-jira-trello") },
    PrefSection { id: "sparse", label: msg!("prefs-sparse-checkout"), icon: Icon::FolderTree, tasks: msg!("prefs-select-folders-and-paths-in-the") },
    PrefSection { id: "pull", label: msg!("prefs-pull-and-checkout"), icon: Icon::GitMerge, tasks: msg!("prefs-default-pull-strategy-fast-forward-rebase") },
    PrefSection { id: "submodules", label: msg!("prefs-submodules"), icon: Icon::Layers, tasks: msg!("prefs-initialize-and-update-dependencies-after-pull") },
];

fn preference_matches(section: &PrefSection, scope: &str, query: &str) -> bool {
    // English names and tasks match too, as English guides call the settings.
    let text = format!("{} {} {scope} {} {}", gitcraft_l10n::text(section.label), gitcraft_l10n::text(section.tasks), gitcraft_l10n::english(section.label), gitcraft_l10n::english(section.tasks))
        .to_lowercase()
        .replace(['-', '.'], " ");
    query.to_lowercase().replace(['-', '.'], " ").split_whitespace().all(|term| text.contains(term))
}

const EDITORS: [(&str, &str); 11] = super::external_tools::EDITORS;

/// A table of (value, label) choices, its labels in the interface language (labels that are
/// names, such as a product's, stay as they are).
fn texts(options: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    options.iter().map(|(value, label)| (*value, gitcraft_l10n::text(label))).collect()
}
const AGENTS: [(&str, &str); 7] = [("claude", "Claude Code"), ("codex", "Codex"), ("copilot", "Copilot CLI"), ("opencode", "OpenCode"), ("gemini", "Gemini CLI"), ("cursor", "Cursor CLI"), ("none", msg!("prefs-none"))];
const DIFF_TOOLS: [&str; 19] = ["vscode", "meld", "kdiff3", "bc", "p4merge", "winmerge", "tortoisemerge", "vimdiff", "araxis", "deltawalker", "diffmerge", "ecmerge", "emerge", "examdiff", "guiffy", "opendiff", "smerge", "tkdiff", "xxdiff"];
const MONO_FONTS: [&str; 11] = ["Cascadia Code", "Cascadia Mono", "Consolas", "Courier New", "Fira Code", "JetBrains Mono", "Lucida Console", "Menlo", "Monaco", "Source Code Pro", "Ubuntu Mono"];
const OTHER_FONTS: [&str; 6] = ["Arial", "Calibri", "Open Sans", "Segoe UI", "Tahoma", "Verdana"];
const ENCODINGS: [(&str, &str); 14] = [
    ("", msg!("prefs-default-utf-8")),
    ("utf-8", "UTF-8"),
    ("utf-16le", "UTF-16 LE"),
    ("utf-16be", "UTF-16 BE"),
    ("windows-1252", msg!("prefs-western-windows-1252")),
    ("iso-8859-1", msg!("prefs-western-iso-8859-1")),
    ("iso-8859-2", msg!("prefs-central-european-iso-8859-2")),
    ("windows-1251", msg!("prefs-cyrillic-windows-1251")),
    ("koi8-r", msg!("prefs-cyrillic-koi8-r")),
    ("shift_jis", msg!("prefs-japanese-shift-jis")),
    ("euc-jp", msg!("prefs-japanese-euc-jp")),
    ("gbk", msg!("prefs-chinese-simplified-gbk")),
    ("big5", msg!("prefs-chinese-traditional-big5")),
    ("euc-kr", msg!("prefs-korean-euc-kr")),
];
const AI_FEATURES: [(&str, &str, &str); 6] = [
    ("commit", msg!("prefs-commit-message-generation"), msg!("prefs-the-model-gitcraft-will-use-to")),
    ("compose", msg!("prefs-commit-composer"), msg!("prefs-the-model-gitcraft-will-use-to-2")),
    ("stash", msg!("prefs-stash-message-generation"), msg!("prefs-the-model-gitcraft-will-use-to-3")),
    ("explain", msg!("prefs-explain-changes"), msg!("prefs-the-model-gitcraft-will-use-to-4")),
    ("pr", msg!("prefs-pull-request"), msg!("prefs-the-model-gitcraft-will-use-to-5")),
    ("conflict", msg!("prefs-conflict-resolution"), msg!("prefs-the-model-gitcraft-will-use-to-6")),
];

/// One service of Preferences > Integrations.
pub struct Service {
    pub id: &'static str,
    pub label: &'static str,
    pub hosting: bool,
    pub browser: bool,
    pub gh: bool,
    /// (integrations key, label, placeholder, help).
    pub fields: &'static [(&'static str, &'static str, &'static str, &'static str)],
    pub needs: &'static [&'static str],
    pub token_help: &'static str,
}

pub const SERVICES: [Service; 14] = [
    Service { id: "github", label: "GitHub", hosting: true, browser: true, gh: true, fields: &[], needs: &[], token_help: msg!("prefs-a-classic-token-with-the-repo") },
    Service { id: "github-enterprise", label: "GitHub Enterprise Server", hosting: true, browser: false, gh: false, fields: &[("githubEnterpriseHost", msg!("prefs-host-domain"), "github.mycompany.com", "")], needs: &["githubEnterpriseHost"], token_help: msg!("prefs-a-personal-access-token-with-the") },
    Service { id: "gitlab", label: "GitLab", hosting: true, browser: true, gh: false, fields: &[], needs: &[], token_help: msg!("prefs-a-personal-access-token-with-the-2") },
    Service { id: "gitlab-self", label: "GitLab Self-Managed", hosting: true, browser: false, gh: false, fields: &[("gitlabHost", msg!("prefs-host-domain"), "gitlab.mycompany.com", "")], needs: &["gitlabHost"], token_help: msg!("prefs-a-personal-access-token-with-the-2") },
    Service { id: "bitbucket", label: "Bitbucket", hosting: true, browser: true, gh: false, fields: &[("bitbucketUser", msg!("prefs-atlassian-account-email"), "you@example.com", msg!("prefs-enter-your-atlassian-account-email-for"))], needs: &[], token_help: msg!("prefs-use-a-scoped-bitbucket-api-token") },
    Service { id: "bitbucket-server", label: "Bitbucket Data Center", hosting: true, browser: false, gh: false, fields: &[("bitbucketServerHost", msg!("prefs-host-domain"), "bitbucket.mycompany.com", ""), ("bitbucketServerUser", msg!("prefs-username"), msg!("prefs-for-pushing-over-https"), "")], needs: &["bitbucketServerHost"], token_help: msg!("prefs-an-http-access-token-with-project") },
    Service { id: "azure", label: "Azure DevOps", hosting: true, browser: true, gh: false, fields: &[("azureOrg", msg!("prefs-azure-organization"), "mycompany", "")], needs: &["azureOrg"], token_help: msg!("prefs-a-personal-access-token-with-code") },
    Service { id: "azure-server", label: "Azure DevOps Server 2022", hosting: true, browser: false, gh: false, fields: &[("azureServerCollection", msg!("prefs-collection-url"), "https://dev.example.com/tfs/DefaultCollection", "")], needs: &["azureServerCollection"], token_help: msg!("prefs-a-collection-personal-access-token-with") },
    Service { id: "gitea", label: "Gitea", hosting: true, browser: false, gh: false, fields: &[("giteaHost", msg!("prefs-https-host"), "git.example.com", ""), ("giteaUser", msg!("prefs-username"), "", msg!("prefs-used-for-git-over-https"))], needs: &["giteaHost"], token_help: msg!("prefs-a-personal-access-token-with-repository") },
    Service { id: "forgejo", label: "Forgejo (Self-Hosted)", hosting: true, browser: false, gh: false, fields: &[("forgejoHost", msg!("prefs-instance-url"), "https://git.example.com/forgejo", msg!("prefs-enter-your-instances-public-https-url")), ("forgejoUser", msg!("prefs-username"), "", msg!("prefs-used-for-git-over-https"))], needs: &["forgejoHost"], token_help: msg!("prefs-a-personal-access-token-with-repository") },
    Service { id: "codeberg", label: "Codeberg", hosting: true, browser: false, gh: false, fields: &[("codebergUser", msg!("prefs-username"), "", msg!("prefs-used-for-git-over-https"))], needs: &[], token_help: msg!("prefs-a-personal-access-token-with-repository") },
    Service { id: "jira", label: "Jira Cloud", hosting: false, browser: false, gh: false, fields: &[("jiraSite", msg!("prefs-site"), "mycompany.atlassian.net", ""), ("jiraEmail", msg!("prefs-account-email"), "", "")], needs: &["jiraSite", "jiraEmail"], token_help: msg!("prefs-an-atlassian-api-token-for-the") },
    Service { id: "jira-server", label: "Jira Data Center", hosting: false, browser: false, gh: false, fields: &[("jiraServerHost", msg!("prefs-host-domain"), "jira.mycompany.com", "")], needs: &["jiraServerHost"], token_help: msg!("prefs-a-personal-access-token-profile-personal") },
    Service { id: "trello", label: "Trello", hosting: false, browser: false, gh: false, fields: &[("trelloKey", msg!("prefs-api-key"), msg!("prefs-from-trello-com-power-ups-admin"), msg!("prefs-create-a-power-up-to-get"))], needs: &["trelloKey"], token_help: msg!("prefs-press-the-link-to-authorise-gitcraft") },
];

fn host(h: &str) -> String {
    h.trim().trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_owned()
}

/// Where to make a token for a service.
pub fn token_url(id: &str, i: &Value) -> String {
    let g = |k: &str| i.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    match id {
        "github" => "https://github.com/settings/tokens/new?scopes=repo,read:org,workflow,write:public_key&description=GitCraft".into(),
        "github-enterprise" => format!("https://{}/settings/tokens/new?scopes=repo,read:org,write:public_key&description=GitCraft", host(&g("githubEnterpriseHost"))),
        "gitlab" => "https://gitlab.com/-/user_settings/personal_access_tokens?name=GitCraft&scopes=api,read_user".into(),
        "gitlab-self" => format!("https://{}/-/user_settings/personal_access_tokens?name=GitCraft&scopes=api,read_user", host(&g("gitlabHost"))),
        "bitbucket" => "https://id.atlassian.com/manage-profile/security/api-tokens".into(),
        "bitbucket-server" => format!("https://{}/plugins/servlet/access-tokens/manage", host(&g("bitbucketServerHost"))),
        "azure" => format!("https://dev.azure.com/{}/_usersSettings/tokens", g("azureOrg").trim()),
        "azure-server" => format!("https://{}/_usersSettings/tokens", host(&g("azureServerCollection"))),
        "gitea" => format!("https://{}/user/settings/applications", host(&g("giteaHost"))),
        "forgejo" => gitcraft_core::hosting::forgejo_base_url(&g("forgejoHost"))
            .map(|base| format!("{base}/user/settings/applications")).unwrap_or_default(),
        "codeberg" => "https://codeberg.org/user/settings/applications".into(),
        "jira" | "jira-server" if id == "jira" => "https://id.atlassian.com/manage-profile/security/api-tokens".into(),
        "jira-server" => format!("https://{}/secure/ViewProfile.jspa", host(&g("jiraServerHost"))),
        _ => format!("https://trello.com/1/authorize?expiration=never&scope=read,write&response_type=token&name=GitCraft&key={}", g("trelloKey").trim()),
    }
}

/// The settings GitCraft uses, with their defaults, for values not saved yet.
fn default_of(key: &str) -> Value {
    match key {
        "autoFetchMin" => json!(super::DEFAULT_AUTO_FETCH_MINUTES),
        "autoPrune" | "autoUpdateSubmodules" | "rememberTabs" | "lazyLoad" | "conflictDetection" | "autoUpdate" | "ghostRefs" | "highlightRowsOnHover" | "toolbarLabels" | "menusInTitleBar" | "showAgentsView" | "autogroupWorktreeTabs" | "spellcheck" | "notifySuccess" | "monospaceOnly" | "editorLineNumbers" | "editorMinimap" | "editorStickyScroll" | "editorIndentGuides" | "editorSyntax" | "editorConfig" | "termDim" | "useCommitTemplate" | "sshUseAgent" | "keepGitconfigUpdated" | "worktreeWipInGraph" => json!(true),
        "defaultBranch" => json!("main"),
        "initialCommits" => json!(2000),
        "pullMode" => json!("ff"),
        "theme" => json!("system"),
        "vscodeTheme" => json!(""),
        "vscodeWindow" => json!(false),
        "notificationLocation" => json!("bottom-left"),
        "language" => json!("en"),
        "dateFormat" => json!("MM/DD/YYYY"),
        "dateTimeFormat" => json!("MM/DD/YYYY @ h:mm A"),
        "dateVerboseFormat" => json!("MMMM D, YYYY h:mm A"),
        "editorFontSize" | "termFontSize" => json!(12),
        "editorTabSize" => json!(4),
        "editorEol" => json!(if cfg!(windows) { "crlf" } else { "lf" }),
        "editorWhitespace" => json!("none"),
        "termLineHeight" => json!(1.2),
        "termCursor" => json!("bar"),
        "externalEditor" => json!("vscode"),
        "externalTerminal" => json!("default"),
        "codingAgent" => json!("claude"),
        _ => Value::Null,
    }
}

fn effective_preference(ui: &mut Ui, value: &str, source: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(tr!("prefs-effective", value = value)).font(crate::app::fonts::semibold(text::CAPTION)));
        ui.label(egui::RichText::new(source).size(text::CAPTION).color(p().fg2));
    });
}

fn enabled_label(enabled: bool) -> &'static str {
    if enabled { tr!("prefs-enabled") } else { tr!("prefs-disabled") }
}

const PULL_MODES: [(&str, &str); 4] = [
    ("ff", msg!("prefs-fast-forward-if-possible")), ("ffonly", msg!("prefs-fast-forward-only")),
    ("rebase", msg!("prefs-rebase")), ("fetch", msg!("prefs-fetch-only")),
];

fn pull_mode_label(mode: &str) -> &str {
    gitcraft_l10n::text(PULL_MODES.iter().find_map(|(value, label)| (*value == mode).then_some(*label)).unwrap_or(PULL_MODES[0].1))
}

fn inherited_autostash(pull: Option<&str>, rebase: Option<&str>) -> (&'static str, &'static str) {
    let (setting, source) = if let Some(pull) = pull { (pull, tr!("prefs-git-pull-autostash")) }
        else if let Some(rebase) = rebase { (rebase, tr!("prefs-git-rebase-autostash")) }
        else { return (tr!("prefs-disabled"), tr!("prefs-git-default")) };
    let value = match setting.to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" => tr!("prefs-enabled"),
        "" | "false" | "no" | "off" => tr!("prefs-disabled"),
        number => match number.parse::<i64>() {
            Ok(number) => enabled_label(number != 0),
            Err(_) => tr!("prefs-check-git-configuration"),
        },
    };
    (value, source)
}

#[cfg(test)]
#[test]
fn a_present_empty_pull_autostash_overrides_rebase_autostash() {
    assert_eq!(inherited_autostash(Some(""), Some("true")), ("Disabled", "Git \u{b7} pull.autoStash"));
    assert_eq!(inherited_autostash(None, Some("true")), ("Enabled", "Git \u{b7} rebase.autoStash"));
}

impl App {
    fn profile_sets(&self, key: &str) -> bool {
        self.settings.get::<Value>(key).is_some_and(|value| !value.is_null())
    }

    fn profile_preference_source(&self, key: &str) -> &'static str {
        if self.profile_sets(key) {
            tr!("prefs-profile")
        } else {
            tr!("prefs-application-default")
        }
    }

    fn profile_preference_details(&mut self, ui: &mut Ui, key: &str, value: &str) {
        let source = self.profile_preference_source(key);
        effective_preference(ui, value, source);
        if self.profile_sets(key) && widgets::button(ui, widgets::Kind::Default, None, tr!("prefs-use-application-default"), crate::app::theme::size::CONTROL_XS, true).clicked() {
            self.settings.clear(key);
        }
    }
    pub(crate) fn open_prefs(&mut self, section: Option<&str>) {
        let mut ui = PrefsUi { section: section.unwrap_or("general").to_owned(), service: "github".into(), ..Default::default() };
        if section == Some("integrations") || section.is_none() {
            ui.service = "github".into();
        }
        // Fields edited on the screen being replaced are saved first, as when leaving it by the sidebar or Exit.
        if let Some(mut outgoing) = self.prefs.take() {
            self.save_pending(&mut outgoing);
        }
        self.prefs = Some(ui);
        self.prefs_data = PrefsData::default();
        self.invalidate_commit_identities();
    }

    /// Save fields edited but not saved yet (their focus is gone with the section or the screen).
    fn save_pending(&mut self, pui: &mut PrefsUi) {
        if pui.ai_connection.is_some() {
            self.bind_ai_edits(pui, &self.ai_config());
        }
        for (id, (t, kind)) in std::mem::take(&mut pui.pending) {
            let Some(v) = pui.buffers.remove(&id) else { continue };
            let current = self.pref(&t);
            match kind {
                Pending::Text => {
                    let now = match &current {
                        Value::String(s) => s.clone(),
                        Value::Null => String::new(),
                        v => v.to_string(),
                    };
                    if v != now {
                        self.commit_text(pui, &t, v);
                    }
                }
                Pending::Number(min, max) => {
                    let now = current.as_f64().unwrap_or(0.0);
                    let n = v.trim().parse::<f64>().unwrap_or(now).clamp(min, max);
                    if (n - now).abs() > f64::EPSILON {
                        self.set_pref(&t, json!(n));
                    }
                }
            }
        }
    }

    /// A preference's current value.
    fn pref(&self, t: &Target) -> Value {
        match t {
            Target::Setting(k) if k.contains('.') => {
                let mut parts = k.split('.');
                let root = parts.next().unwrap_or("");
                let mut v = if root == "ai" { serde_json::to_value(self.ai_config()).unwrap_or_default() } else { self.settings.get::<Value>(root).unwrap_or_default() };
                for part in parts {
                    v = v.get(part).cloned().unwrap_or(Value::Null);
                }
                v
            }
            Target::Setting(k) => self.settings.get::<Value>(k).unwrap_or_else(|| default_of(k)),
            Target::Repo(path, k) => self.repo_pref(path, k).unwrap_or(Value::Null),
            Target::Config(scope, path, k) => {
                let key = format!("{scope}|{}", path.clone().unwrap_or_default());
                match self.prefs_data.config.get(&key) {
                    Some(Loaded::Ready(m)) => m.get(k).map(|v| Value::String(v.clone())).unwrap_or(Value::Null),
                    _ => Value::Null,
                }
            }
            Target::Ai(k) => serde_json::to_value(self.ai_config()).ok().and_then(|v| v.get(k).cloned()).unwrap_or(Value::Null),
            Target::Integration(k) => self.settings.get::<Value>("integrations").and_then(|v| v.get(k).cloned()).unwrap_or(json!("")),
        }
    }

    /// Change a preference.
    /// Make a newly created GPG key the signing key, and say so only when Git's configuration took it.
    fn set_signing_key(&mut self, fingerprint: String) {
        self.spawn(move || {
            let r = gitcraft_core::accounts::set(Path::new("."), "global", "user.signingkey", &fingerprint);
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.prefs_data.config.clear();
                app.prefs_data.account = None;
                app.invalidate_commit_identities();
                match r {
                    Ok(()) => app.toast(true, tr!("prefs-gpg-key-created-successfully")),
                    Err(e) => app.toast(false, tr!("prefs-the-gpg-key-was-created-but", error = e)),
                }
            }))
        });
    }

    pub(crate) fn set_pref(&mut self, t: &Target, value: Value) {
        match t {
            Target::Setting(k) if k.contains('.') => {
                let parts: Vec<&str> = k.split('.').collect();
                let root = parts[0];
                let mut v = if root == "ai" { self.ai_settings() } else {
                    self.settings.get::<Value>(root).filter(Value::is_object).unwrap_or_else(|| json!({}))
                };
                {
                    let mut at = &mut v;
                    for part in &parts[1..parts.len() - 1] {
                        if !at.get(*part).is_some_and(Value::is_object) {
                            at[*part] = json!({});
                        }
                        at = &mut at[*part];
                    }
                    at[parts[parts.len() - 1]] = value;
                }
                if root == "ai" { self.set_ai_settings(v); } else { self.settings.set(root, v); }
            }
            Target::Setting(k) => {
                if k == "theme" {
                    if let Some(id) = value.as_str() {
                        self.set_theme(id);
                    }
                } else {
                    self.settings.set(k, value);
                    if k == "vscodeTheme" || k == "vscodeWindow" {
                        self.sync_vs_theme();
                    }
                }
            }
            Target::Repo(path, k) => {
                let mut all: Value = self.settings.get("repoPrefs").unwrap_or_else(|| json!({}));
                if !all.is_object() {
                    all = json!({});
                }
                let entry = all.as_object_mut().expect("object").entry(path.clone()).or_insert_with(|| json!({}));
                if value.is_null() {
                    if let Some(o) = entry.as_object_mut() {
                        o.remove(k);
                    }
                } else {
                    entry[k] = value;
                }
                self.settings.set("repoPrefs", all);
            }
            Target::Config(scope, path, k) => {
                let (scope, path, k) = (scope.clone(), path.clone(), k.clone());
                let v = value.as_str().unwrap_or("").to_owned();
                self.spawn(move || {
                    let dir = path.clone().unwrap_or_else(|| ".".into());
                    let r = gitcraft_core::accounts::set(Path::new(&dir), &scope, &k, &v);
                    super::Msg::Apply(Box::new(move |app: &mut App| {
                        if let Err(e) = r {
                            app.toast(false, e);
                        }
                        app.prefs_data.config.clear();
                        app.prefs_data.account = None;
                        app.invalidate_commit_identities();
                    }))
                });
            }
            Target::Ai(k) => {
                let mut ai = self.ai_settings();
                if k == "endpoint" && ai["originalEndpointHash"].is_null() {
                    ai["originalEndpointHash"] = json!(self.ai_config().endpoint_hash());
                }
                ai[k] = value;
                self.set_ai_settings(ai);
            }
            Target::Integration(k) => {
                let mut i: Value = self.settings.get("integrations").unwrap_or_else(|| json!({}));
                if !i.is_object() {
                    i = json!({});
                }
                if k == "gitlabHost" {
                    self.settings.set("gitlabHost", value.clone());
                }
                i[k] = value;
                self.settings.set("integrations", i);
                self.prefs_data.statuses = None;
            }
        }
    }

    fn want_config(&mut self, scope: &str, path: Option<String>, keys: &[&str]) {
        let key = format!("{scope}|{}", path.clone().unwrap_or_default());
        let p = &mut self.prefs_data;
        // Another page may have loaded this scope with other keys; read it again with both sets.
        let mut keys: Vec<String> = keys.iter().map(|s| s.to_string()).collect();
        match p.config.get(&key) {
            // config_get leaves out unset autostash keys, so their absence doesn't mean they weren't read.
            Some(Loaded::Ready(m)) if keys.iter().all(|k| m.contains_key(k) || k.to_lowercase().ends_with(".autostash")) => return,
            Some(Loaded::Ready(m)) => keys.extend(m.keys().filter(|k| !keys.contains(k)).cloned().collect::<Vec<_>>()),
            Some(_) => return,
            None => {}
        }
        p.config.insert(key.clone(), Loaded::Loading);
        let scope = scope.to_owned();
        self.spawn(move || {
            let m = gitcraft_core::prefs::config_get(path.as_deref().map(Path::new), &scope, &keys);
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.prefs_data.config.insert(key, Loaded::Ready(m));
            }))
        });
    }

    fn want_account(&mut self) {
        let p = &mut self.prefs_data;
        if p.account.is_some() {
            return;
        }
        p.account = Some(Loaded::Loading);
        self.spawn(|| {
            let info = gitcraft_core::accounts::info(Path::new("."));
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.prefs_data.account = Some(Loaded::Ready(info));
            }))
        });
    }

    fn want_statuses(&mut self) {
        let p = &mut self.prefs_data;
        if p.statuses.is_some() {
            return;
        }
        p.statuses = Some(Loaded::Loading);
        self.spawn(|| {
            let handles: Vec<_> = SERVICES.iter().map(|s| std::thread::spawn(move || gitcraft_core::hosting::status(s.id))).collect();
            let list: Vec<_> = handles.into_iter().filter_map(|h| h.join().ok()).collect();
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.prefs_data.statuses = Some(Loaded::Ready(list));
            }))
        });
    }

    /// Run a preferences task away from the window; `done` gets its answer.
    fn prefs_task<T: Send + 'static>(&mut self, busy: &str, job: impl FnOnce() -> Result<T, String> + Send + 'static, done: impl FnOnce(&mut App, T) + Send + 'static) {
        let name = busy.to_owned();
        if !self.prefs_data.busy.contains(&name) {
            self.prefs_data.busy.push(name.clone());
        }
        self.spawn(move || {
            let r = job();
            super::Msg::Apply(Box::new(move |app: &mut App| {
                app.prefs_data.busy.retain(|b| *b != name);
                match r {
                    Ok(v) => done(app, v),
                    Err(e) => app.toast(false, e),
                }
            }))
        });
    }

    fn external_editor_sample(&mut self, ui: &mut Ui, prefs: &mut PrefsUi) {
        let tool = self.settings.string("externalEditor", "vscode");
        let path = self.settings.string("editorPath", "");
        if !prefs.editor_launcher.as_ref().is_some_and(|(checked_tool, checked_path, _)| checked_tool == &tool && checked_path == &path) {
            let (checked_tool, checked_path) = (tool.clone(), path.clone());
            prefs.editor_launcher = Some((tool.clone(), path.clone(), Loaded::Loading));
            self.spawn(move || {
                let result = match gitcraft_core::external::editor_launcher(&checked_tool, &checked_path) {
                    Ok(launcher) => Loaded::Ready(launcher),
                    Err(error) => Loaded::Failed(error),
                };
                super::Msg::Apply(Box::new(move |app| {
                    if let Some(prefs) = app.prefs.as_mut()
                        && prefs.editor_launcher.as_ref().is_some_and(|(tool, path, _)| tool == &checked_tool && path == &checked_path)
                    {
                        prefs.editor_launcher = Some((checked_tool, checked_path, result));
                    }
                }))
            });
        }
        let busy = self.prefs_data.busy.iter().any(|job| job == "editor_sample");
        let (help, warning) = match prefs.editor_launcher.as_ref().map(|(_, _, result)| result) {
            Some(Loaded::Ready(launcher)) => (tr!("prefs-launcher", launcher = launcher), None),
            Some(Loaded::Failed(error)) => (String::new(), Some(error.clone())),
            _ => (tr!("prefs-finding-the-configured-editor").to_owned(), None),
        };
        row(ui, tr!("prefs-test-external-editor"), &help, warning.as_deref(), None, false, |ui| {
            ui.horizontal_wrapped(|ui| {
                if pbutton(ui, if busy { tr!("prefs-opening") } else { tr!("prefs-open-sample") }, Kind::Default, !busy) {
                    let args = self.settings.string("editorFileArgs", "");
                    self.prefs_task("editor_sample",
                        move || gitcraft_core::external::open_editor_sample(&tool, &path, &args),
                        |app, sample| {
                            app.toast(true, tr!("prefs-sent-a-temporary-sample-file-to"));
                            app.editor_samples.push(sample);
                        });
                }
                if widgets::button(ui, widgets::Kind::Default, None, tr!("prefs-check-again"), crate::app::theme::size::CONTROL_SM, true).clicked() {
                    prefs.editor_launcher = None;
                }
            });
        });
    }

    /// The Preferences screen, over everything below the tabs bar.
    pub(super) fn draw_prefs(&mut self, ctx: &egui::Context) {
        let Some(mut pui) = self.prefs.take() else { return };
        let c = p();
        let screen = ctx.content_rect();
        let rect = Rect::from_min_max(pos2(screen.left(), self.below_tabs.clamp(screen.top(), screen.bottom())), screen.max);
        let tab_path = self.active_tab().and_then(|t| t.path().map(str::to_owned));
        let tab_title = self.active_tab().map(|t| t.title.clone()).unwrap_or_default();
        let mut close = false;
        let mut jump = None;
        let section_before = pui.section.clone();
        // Not constrained to the screen: egui would move an area that ends up taller than the room
        // below the menu bar up over the menus.
        egui::Area::new(egui::Id::NULL.with("prefs")).order(egui::Order::Foreground).fixed_pos(rect.min).constrain(false).show(ctx, |ui| {
            ui.set_clip_rect(rect);
            let (area, _) = ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
            let corners = super::frame::bottom_corners(ctx);
            ui.painter().rect_filled(area, corners, c.app);
            let nav = Rect::from_min_size(area.min, vec2(250.0, area.height()));
            ui.painter().rect_filled(nav, CornerRadius { sw: corners.sw, ..CornerRadius::ZERO }, c.panel);
            ui.painter().line_segment([nav.right_top(), nav.right_bottom()], Stroke::new(1.0, c.black(0.3)));
            let mut nui = ui.new_child(egui::UiBuilder::new().max_rect(nav).layout(egui::Layout::top_down(egui::Align::Min)));
            let mut enter = false;
            egui::ScrollArea::vertical().id_salt("prefs_nav").auto_shrink([false, false]).show(&mut nui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let (exit, _) = ui.allocate_exact_size(vec2(250.0, 40.0), Sense::hover());
                let resp = widgets::clickable(ui, exit.shrink2(vec2(6.0, 1.0)), ui.auto_id_with("prefs_exit"), egui::Role::Button, tr!("prefs-exit-preferences"), CornerRadius::same(radius::MD));
                widgets::nav_row_bg(ui, exit, false, resp.hovered());
                icons::paint(ui, Rect::from_min_size(pos2(exit.left() + 12.0, exit.center().y - 8.0), Vec2::splat(16.0)), Icon::ArrowLeft, 16.0, c.white(1.0));
                let g = widgets::fit(ui, tr!("prefs-exit-preferences"), FontId::proportional(text::TITLE), c.white(1.0), exit.right() - crate::app::theme::space::MD - (exit.left() + 36.0));
                ui.painter().galley(pos2(exit.left() + 36.0, exit.center().y - g.size().y / 2.0), g, c.white(1.0));
                if resp.tip(tr!("prefs-exit-preferences-esc")).clicked() {
                    close = true;
                }
                ui.add_space(crate::app::theme::space::SM);
                ui.horizontal(|ui| {
                    ui.add_space(crate::app::theme::space::MD);
                    let search = widgets::field(ui, &mut pui.search, tr!("prefs-search-preferences"), 226.0, size::CONTROL, crate::app::theme::text::BODY);
                    if search.has_focus() || search.lost_focus() {
                        enter = ctx.input(|input| input.key_pressed(egui::Key::Enter));
                        if !pui.search.is_empty() && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                            pui.search.clear();
                            search.request_focus();
                        }
                    }
                });
                ui.add_space(crate::app::theme::space::SM);
                let heading = |ui: &mut Ui, t: &str, top: f32| {
                    ui.add_space(top);
                    ui.horizontal(|ui| {
                        ui.add_space(crate::app::theme::space::MD);
                        ui.label(egui::RichText::new(t).size(text::SMALL).color(c.fg2));
                    });
                    ui.add_space(crate::app::theme::space::XS);
                };
                heading(ui, tr!("prefs-current-profile"), 4.0);
                let (prow, _) = ui.allocate_exact_size(vec2(250.0, 32.0), Sense::hover());
                ui.painter().rect_filled(prow.shrink2(vec2(6.0, 1.0)), CornerRadius::same(radius::MD), c.white(0.04));
                icons::paint(ui, Rect::from_min_size(pos2(prow.left() + 16.0, prow.center().y - 7.5), Vec2::splat(15.0)), Icon::Users, 15.0, c.white(0.7));
                let g = widgets::fit(ui, &self.settings.active_profile().0, FontId::proportional(text::BODY), c.white(1.0), prow.right() - crate::app::theme::space::MD - (prow.left() + 42.0));
                ui.painter().galley(pos2(prow.left() + 42.0, prow.center().y - g.size().y / 2.0), g, c.white(1.0));
                heading(ui, tr!("prefs-preferences"), 16.0);
                let item = |ui: &mut Ui, id: &str, label: &str, icon: Icon, pui: &mut PrefsUi| {
                    let (r, resp) = ui.allocate_exact_size(vec2(250.0, 32.0), Sense::click());
                    let on = pui.section == id;
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, label));
                    widgets::nav_row_bg(ui, r, on, resp.hovered());
                    widgets::focus_ring(ui, &resp, r.shrink2(vec2(8.0, 3.0)), CornerRadius::same(radius::SM));
                    icons::paint(ui, Rect::from_min_size(pos2(r.left() + 16.0, r.center().y - 7.5), Vec2::splat(15.0)), icon, 15.0, c.white(0.7));
                    let ink = if on { c.white(1.0) } else { c.fg };
                    let g = widgets::fit(ui, label, FontId::proportional(text::BODY), ink, r.right() - crate::app::theme::space::MD - (r.left() + 42.0));
                    ui.painter().galley(pos2(r.left() + 42.0, r.center().y - g.size().y / 2.0), g, ink);
                    if resp.clicked() {
                        pui.section = id.to_owned();
                        pui.search.clear();
                    }
                };
                for PrefSection { id, label, icon, .. } in GENERAL_SECTIONS {
                    item(ui, id, gitcraft_l10n::text(label), icon, &mut pui);
                }
                if tab_path.is_some() {
                    heading(ui, tr!("prefs-repo-specific-preferences"), 20.0);
                    ui.horizontal(|ui| {
                        ui.add_space(crate::app::theme::space::LG);
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                        icons::paint(ui, r, Icon::Folder, 13.0, c.fg2);
                        ui.add_space(space::SM);
                        ui.label(egui::RichText::new(tr!("prefs-repo", name = tab_title)).size(text::SMALL).color(c.fg2));
                    });
                    ui.add_space(crate::app::theme::space::XS);
                    for PrefSection { id, label, icon, .. } in REPO_SECTIONS {
                        item(ui, id, gitcraft_l10n::text(label), icon, &mut pui);
                    }
                }
                ui.add_space(crate::app::theme::space::LG);
            });
            // Edits in the section left are saved, as a click elsewhere would save them.
            if pui.section != section_before {
                pui.credential_presence = None;
                self.save_pending(&mut pui);
            }
            let body = Rect::from_min_max(pos2(nav.right() + 1.0, area.top()), area.max);
            let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(egui::Layout::top_down(egui::Align::Min)));
            bui.set_clip_rect(body);
            super::frame::keep_scroll_bars_clear(&mut bui);
            egui::ScrollArea::both().id_salt(("prefs_body", pui.section.clone())).auto_shrink([false, false]).show(&mut bui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin { left: 32, right: 32, top: 24, bottom: 32 }).show(ui, |ui| {
                    ui.set_max_width(1000.0_f32.min(body.width() - 64.0));
                    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                    if !pui.search.trim().is_empty() {
                        let mut results: Vec<_> = GENERAL_SECTIONS.iter().map(|section| {
                            let scope = match section.id {
                                "general" => tr!("prefs-application-and-global-git"),
                                "gpg" => tr!("prefs-global-git"),
                                "profiles" => tr!("prefs-profile-and-global-git"),
                                _ => tr!("prefs-application"),
                            };
                            (section, scope)
                        }).chain(REPO_SECTIONS.iter().filter(|_| tab_path.is_some()).map(|section| (section, tr!("prefs-repository"))))
                            .filter(|(section, scope)| preference_matches(section, scope, &pui.search))
                            .collect();
                        results.sort_by_key(|(section, _)| !(gitcraft_l10n::text(section.label).eq_ignore_ascii_case(pui.search.trim()) || gitcraft_l10n::english(section.label).eq_ignore_ascii_case(pui.search.trim())));
                        h(ui, tr!("prefs-search-preferences"));
                        if results.is_empty() {
                            ui.label(egui::RichText::new(tr!("prefs-no-matching-preferences")).color(c.fg3));
                        }
                        for (index, (section, scope)) in results.into_iter().enumerate() {
                            if enter && index == 0 {
                                jump = Some(section.id);
                            }
                            egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.line))
                                .corner_radius(crate::app::theme::radius::LG).inner_margin(egui::Margin::same(crate::app::theme::space::MD as i8)).show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        if widgets::link(ui, gitcraft_l10n::text(section.label), crate::app::theme::text::TITLE).clicked() {
                                            jump = Some(section.id);
                                        }
                                        ui.label(egui::RichText::new(scope).size(text::CAPTION).color(c.fg3));
                                    });
                                    ui.add_space(crate::app::theme::space::XS);
                                    ui.add(egui::Label::new(egui::RichText::new(gitcraft_l10n::text(section.tasks)).size(text::SMALL).color(c.fg2)).wrap());
                                });
                            ui.add_space(crate::app::theme::space::SM);
                        }
                        return;
                    }
                    let section = pui.section.clone();
                    let is_repo = REPO_SECTIONS.iter().any(|entry| entry.id == section);
                    match (is_repo, &tab_path) {
                        (true, Some(path)) => self.repo_section(ui, &mut pui, &section, path),
                        _ => self.general_section(ui, &mut pui, &section),
                    }
                });
            });
        });
        if let Some(section) = jump {
            self.save_pending(&mut pui);
            pui.search.clear();
            pui.section = section.into();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape))
            && self.dialog.as_ref().is_none_or(|dialog| dialog.suspended_for_connection())
            && !ctx.egui_wants_keyboard_input()
        {
            close = true;
        }
        if close {
            self.save_pending(&mut pui);
        } else {
            self.prefs = Some(pui);
        }
    }
}

/// Section title.
fn h(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(super::fonts::semibold(text::PAGE)).color(p().white(0.95)));
    ui.add_space(crate::app::theme::space::LG);
}

fn sub(ui: &mut Ui, text: &str) {
    ui.add_space(crate::app::theme::space::XL);
    ui.label(egui::RichText::new(text).font(super::fonts::semibold(text::TITLE)).color(p().white(0.95)));
    ui.add_space(crate::app::theme::space::SM);
}

fn note(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).size(text::SMALL).color(p().fg2)).wrap());
    ui.add_space(crate::app::theme::space::MD);
}

/// One setting row: label on the left (260 px), the control on the right, help under it.
/// Rows narrower than this put the label above the controls.
const STACK_BELOW: f32 = 480.0;

fn label_width(w: f32) -> f32 {
    (w * 0.36).clamp(140.0, 260.0)
}

/// Where a row's controls start, for lines that line up under them.
fn controls_indent(w: f32) -> f32 {
    if w < STACK_BELOW { 0.0 } else { label_width(w) + 16.0 }
}

/// Help for a row that sets a global Git default. Git for Windows sets some of these in its system config,
/// so while the global value is unset the row names the value Git uses instead (#68).
fn global_default_help(key: &str, global: &Value, system: &Value) -> String {
    let set = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned);
    match (set(global), set(system)) {
        (None, Some(value)) => tr!("prefs-sets-in-your-global-git-config", key = key, value = value),
        _ => tr!("prefs-sets-in-your-global-git-config-2", key = key),
    }
}

fn row(ui: &mut Ui, label: &str, help: &str, warning: Option<&str>, error: Option<&str>, wide: bool, add: impl FnOnce(&mut Ui)) {
    let c = p();
    let w = ui.available_width();
    // In a narrow pane the label goes above its controls; otherwise beside them, its column
    // narrowing with the pane. The controls wrap onto more lines rather than run past the edge.
    let stacked = w < STACK_BELOW;
    let label_w = if stacked { w } else { label_width(w) };
    let cw = if stacked {
        w
    } else {
        let room = w - label_w - 16.0;
        if wide { room } else { room.min(460.0) }
    }
    .max(60.0);
    let controls = |ui: &mut Ui| {
        ui.vertical(|ui| {
            ui.set_width(cw);
            ui.horizontal_wrapped(|ui| {
                ui.set_min_height(size::CONTROL);
                ui.set_max_width(cw);
                ui.spacing_mut().item_spacing = vec2(space::SM, 6.0);
                // Combo boxes and egui buttons take the form height, so they line up with the fields.
                ui.spacing_mut().interact_size.y = size::CONTROL;
                add(ui);
            });
            let tiny = |ui: &mut Ui, t: &str, color: Color32| {
                ui.add_space(crate::app::theme::space::XS);
                ui.add(egui::Label::new(egui::RichText::new(t).size(text::SMALL).color(color)).wrap());
            };
            if !help.is_empty() {
                tiny(ui, help, c.fg3);
            }
            if let Some(t) = warning {
                tiny(ui, t, WARN);
            }
            if let Some(t) = error {
                tiny(ui, t, REMOVED);
            }
        });
    };
    let label_font = FontId::proportional(text::BODY);
    let line_h = ui.fonts_mut(|f| f.row_height(&label_font));
    let label_galley = ui.painter().layout(label.to_owned(), label_font, c.fg, label_w - 10.0);
    // The label's first line is centred on the first line of controls, which is one control tall.
    let label_top = ((size::CONTROL - line_h) / 2.0).max(0.0);
    let label_h = if stacked { label_galley.size().y + 6.0 } else { (label_galley.size().y + 2.0 * label_top).max(size::CONTROL) };
    if stacked {
        let (lr, _) = ui.allocate_exact_size(vec2(w, label_h), Sense::hover());
        ui.painter().galley(lr.left_top(), label_galley, c.fg);
        controls(ui);
    } else {
        ui.horizontal_top(|ui| {
            // Label, gap and controls add up to the row's width exactly, so rows don't widen
            // the page (which would push every following row further right).
            ui.spacing_mut().item_spacing.x = 0.0;
            let (lr, _) = ui.allocate_exact_size(vec2(label_w, label_h), Sense::hover());
            ui.painter().galley(pos2(lr.left(), lr.top() + label_top), label_galley, c.fg);
            ui.add_space(crate::app::theme::space::LG);
            controls(ui);
        });
    }
    ui.add_space(crate::app::theme::space::SM);
    let (line, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
    ui.painter().rect_filled(line, CornerRadius::ZERO, c.white(0.04));
    ui.add_space(crate::app::theme::space::SM);
}

// Reserve the actual translated button width. On narrow rows let the action
// wrap below the field instead of shrinking the field to a few characters.
fn field_before_button(ui: &Ui, icon: Option<Icon>, text: &str) -> f32 {
    let available = ui.available_width();
    let remaining = available - widgets::button_width(ui, icon, text, 28.0).ceil() - ui.spacing().item_spacing.x - 1.0;
    if remaining >= 140.0 { remaining } else { available }
}

/// One control line, `size::CONTROL` tall, with its contents centred on it: a checkbox in a stacked
/// column stays level with the row's label instead of rising to the top of the line.
fn control_line<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(vec2(size::CHECK, size::CONTROL), egui::Layout::left_to_right(egui::Align::Center), add).inner
}

fn pbutton(ui: &mut Ui, text: &str, kind: Kind, enabled: bool) -> bool {
    widgets::button(ui, kind, None, text, crate::app::theme::size::CONTROL, enabled).clicked()
}

impl App {
    fn toggle(&mut self, ui: &mut Ui, t: Target, enabled: bool) {
        let mut on = match self.pref(&t) {
            Value::Bool(b) => b,
            Value::String(s) => matches!(s.to_lowercase().as_str(), "true" | "yes" | "on" | "1"),
            _ => false,
        };
        let resp = control_line(ui, |ui| ui.add_enabled_ui(enabled, |ui| widgets::checkbox(ui, &mut on, "", crate::app::theme::text::BODY)).inner);
        if resp.clicked() && enabled {
            let v = match &t {
                Target::Config(..) => Value::String(if on { "true".into() } else { "false".into() }),
                _ => Value::Bool(on),
            };
            self.set_pref(&t, v);
        }
    }

    /// A text box that saves when it loses focus or on Enter.
    fn text(&mut self, ui: &mut Ui, pui: &mut PrefsUi, t: Target, placeholder: &str, mono: bool) {
        let id = format!("{t:?}");
        let current = match self.pref(&t) {
            Value::String(s) => s,
            Value::Null => String::new(),
            v => v.to_string(),
        };
        let buf = pui.buffers.entry(id.clone()).or_insert_with(|| current.clone());
        let w = ui.available_width();
        let font = if mono { FontId::monospace(text::CODE) } else { FontId::proportional(text::BODY) };
        let resp = field(ui, buf, placeholder, w, TextVisibility::Visible, font, &id);
        let commit = resp.lost_focus() || (resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        if !resp.has_focus() && !commit && *buf != current {
            *buf = current.clone();
        }
        if resp.has_focus() && *buf != current {
            pui.pending.insert(id.clone(), (t.clone(), Pending::Text));
        }
        if commit {
            let v = buf.clone();
            pui.buffers.remove(&id);
            pui.pending.remove(&id);
            if v != current {
                self.commit_text(pui, &t, v);
            }
        }
    }

    fn commit_text(&mut self, pui: &mut PrefsUi, target: &Target, value: String) {
        if matches!(target, Target::Ai(k) if k == "endpoint")
            && let Some((_, endpoint)) = &mut pui.ai_connection {
            endpoint.clone_from(&value);
        }
        self.set_pref(target, Value::String(value));
    }

    fn area(&mut self, ui: &mut Ui, pui: &mut PrefsUi, t: Target, placeholder: &str, rows: usize, mono: bool) {
        let id = format!("{t:?}");
        let current = self.pref(&t).as_str().unwrap_or("").to_owned();
        let buf = pui.buffers.entry(id.clone()).or_insert_with(|| current.clone());
        let width = ui.available_width();
        let r = widgets::text_area_with_id(ui, egui::Id::NULL.with(("pref_area", &id)), buf, placeholder, width, rows, mono);
        let (lost, focused) = (r.lost_focus(), r.has_focus());
        if !focused && !lost && *buf != current {
            *buf = current.clone();
        }
        if focused && *buf != current {
            pui.pending.insert(id.clone(), (t.clone(), Pending::Text));
        }
        if lost {
            let v = buf.clone();
            pui.buffers.remove(&id);
            pui.pending.remove(&id);
            if v != current {
                self.set_pref(&t, Value::String(v));
            }
        }
    }

    fn num(&mut self, ui: &mut Ui, pui: &mut PrefsUi, t: Target, min: f64, max: f64, width: f32) {
        let id = format!("{t:?}");
        let current = self.pref(&t).as_f64().unwrap_or(0.0);
        let shown = if current.fract() == 0.0 { format!("{}", current as i64) } else { format!("{current}") };
        let buf = pui.buffers.entry(id.clone()).or_insert_with(|| shown.clone());
        let resp = field(ui, buf, "", width, TextVisibility::Visible, FontId::proportional(text::BODY), &id);
        let commit = resp.lost_focus() || (resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        if !resp.has_focus() && !commit && *buf != shown {
            *buf = shown.clone();
        }
        if resp.has_focus() && *buf != shown {
            pui.pending.insert(id.clone(), (t.clone(), Pending::Number(min, max)));
        }
        if commit {
            let n = buf.trim().parse::<f64>().unwrap_or(current).clamp(min, max);
            pui.buffers.remove(&id);
            pui.pending.remove(&id);
            if (n - current).abs() > f64::EPSILON {
                self.set_pref(&t, json!(n));
            }
        }
    }

    fn select(&mut self, ui: &mut Ui, t: Target, options: &[(&str, &str)]) {
        let current = match self.pref(&t) {
            Value::String(s) => s,
            Value::Bool(b) => b.to_string(),
            Value::Null => String::new(),
            v => v.to_string(),
        };
        let shown = options.iter().find(|(v, _)| *v == current).map(|(_, l)| l.to_string()).unwrap_or_else(|| if current.is_empty() { options.first().map(|o| o.1.to_owned()).unwrap_or_default() } else { current.clone() });
        let mut chosen: Option<String> = None;
        let w = ui.available_width();
        crate::app::widgets::combo(format!("{t:?}")).selected_text(shown).width(w - 8.0).show_ui(ui, |ui| {
            for (v, l) in options {
                if ui.selectable_label(*v == current, *l).clicked() {
                    chosen = Some(v.to_string());
                }
            }
        });
        if let Some(v) = chosen {
            let value = match &t {
                Target::Repo(_, k) if (k == "pullAutostash" || k == "pullCheckoutSubmodules") => {
                    if v.is_empty() { Value::Null } else { Value::Bool(v == "true") }
                }
                Target::Repo(_, k) if k == "pullMode" && v.is_empty() => Value::Null,
                _ => Value::String(v),
            };
            self.set_pref(&t, value);
        }
    }

    /// A path with a Browse button (file or folder).
    fn path(&mut self, ui: &mut Ui, pui: &mut PrefsUi, t: Target, placeholder: &str, folder: bool, title: &str) {
        let w = field_before_button(ui, Some(Icon::FolderOpen), tr!("prefs-browse"));
        ui.allocate_ui(vec2(w, 28.0), |ui| self.text(ui, pui, t.clone(), placeholder, true));
        if widgets::button(ui, Kind::Default, Some(Icon::FolderOpen), tr!("prefs-browse"), crate::app::theme::size::CONTROL, true).clicked() {
            let dialog = if folder { craft_dialogs::FileDialog::folder() } else { craft_dialogs::FileDialog::open() }.title(title);
            self.pickers.ask(dialog, super::dialogs::Pick::Pref(t));
        }
    }

    #[cfg(windows)]
    fn git_installation_picker(&mut self, ui: &mut Ui, pui: &mut PrefsUi) {
        if pui.git_installations.is_none() {
            pui.git_installations = Some(Loaded::Loading);
            self.spawn(|| {
                let installations = gitcraft_core::prefs::windows_git_installations();
                super::Msg::Apply(Box::new(move |app: &mut App| {
                    if let Some(prefs) = app.prefs.as_mut() {
                        prefs.git_installations = Some(Loaded::Ready(installations));
                    }
                }))
            });
        }

        let mut options = vec![("", tr!("prefs-use-git-on-path"))];
        if let Some(Loaded::Ready(installations)) = &pui.git_installations {
            options.extend(installations.iter().map(|path| (path.as_str(), path.as_str())));
        }
        row(ui, tr!("prefs-git-executable"), tr!("prefs-choose-an-installed-git-or-browse"), None, None, false, |ui| {
            let target = Target::Setting("gitPath".into());
            let dropdown_w = (ui.available_width() - 100.0).max(60.0);
            ui.allocate_ui(vec2(dropdown_w, 28.0), |ui| self.select(ui, target.clone(), &options));
            if widgets::button(ui, Kind::Default, Some(Icon::FolderOpen), tr!("prefs-browse"), crate::app::theme::size::CONTROL, true).clicked() {
                let dialog = craft_dialogs::FileDialog::open().title(tr!("prefs-git-executable-2")).filter(tr!("prefs-executable"), &["exe"]);
                self.pickers.ask(dialog, super::dialogs::Pick::Pref(target));
            }
        });
    }

    fn general_section(&mut self, ui: &mut Ui, pui: &mut PrefsUi, section: &str) {
        let s = |k: &str| Target::Setting(k.into());
        let c = p();
        match section {
            "general" => {
                h(ui, tr!("prefs-general"));
                self.want_config("global", None, &["core.autocrlf", "core.longpaths"]);
                self.want_config("system", None, &["core.autocrlf"]);
                row(ui, tr!("prefs-auto-fetch-interval"), tr!("prefs-fetches-when-a-repository-opens-then"), None, None, false, |ui| self.num(ui, pui, s("autoFetchMin"), 0.0, 60.0, 90.0));
                row(ui, tr!("prefs-auto-prune"), "", None, None, false, |ui| self.toggle(ui, s("autoPrune"), true));
                row(ui, tr!("prefs-keep-submodules-up-to-date"), tr!("prefs-automatically-update-all-submodules-after-perfor"), None, None, false, |ui| {
                    ui.vertical(|ui| {
                        self.toggle(ui, s("autoUpdateSubmodules"), true);
                        self.profile_preference_details(ui, "autoUpdateSubmodules", enabled_label(self.settings.flag("autoUpdateSubmodules", true)));
                    });
                });
                let b = self.settings.string("defaultBranch", "main");
                let bad = b.chars().any(|ch| ch.is_whitespace() || "~^:?*[\\".contains(ch)).then_some(tr!("prefs-that-isnt-a-valid-branch-name"));
                row(ui, tr!("prefs-default-branch-name"), tr!("prefs-sets-the-default-branch-name-when"), None, bad, false, |ui| self.text(ui, pui, s("defaultBranch"), "main", false));
                row(ui, tr!("prefs-delete-orig-files-after-merging"), "", None, None, false, |ui| self.toggle(ui, s("deleteOrigAfterMerge"), true));
                #[cfg(windows)]
                self.git_installation_picker(ui, pui);
                let autocrlf = |scope: &str| Target::Config(scope.into(), None, "core.autocrlf".into());
                // Name the system value only once the global value is known to be unset.
                let global_read = matches!(self.prefs_data.config.get("global|"), Some(Loaded::Ready(m)) if m.contains_key("core.autocrlf"));
                let system = if global_read { self.pref(&autocrlf("system")) } else { Value::Null };
                let autocrlf_help = global_default_help("core.autocrlf", &self.pref(&autocrlf("global")), &system);
                row(ui, tr!("prefs-git-config-default-core-autocrlf"), &autocrlf_help, None, None, false, |ui| self.select(ui, autocrlf("global"), &[("", tr!("prefs-not-set")), ("true", "true"), ("input", "input"), ("false", "false")]));
                if cfg!(windows) {
                    row(ui, tr!("prefs-longpaths"), tr!("prefs-sets-core-longpaths-in-your-global"), None, None, false, |ui| self.toggle(ui, Target::Config("global".into(), None, "core.longpaths".into()), true));
                }
                row(ui, tr!("prefs-use-in-app-terminal-instead"), tr!("prefs-use-the-built-in-terminal-for"), None, None, false, |ui| self.toggle(ui, s("useInAppTerminal"), true));
                row(ui, tr!("prefs-remember-tabs"), "", None, None, false, |ui| self.toggle(ui, s("rememberTabs"), true));
                row(ui, tr!("prefs-initial-commits-in-graph"), tr!("prefs-minimum-500-higher-values-use-more"), None, None, false, |ui| self.num(ui, pui, s("initialCommits"), 500.0, 100000.0, 90.0));
                row(ui, tr!("prefs-lazy-load-commits-in-graph"), "", None, None, false, |ui| self.toggle(ui, s("lazyLoad"), true));
                row(ui, tr!("prefs-show-all-commits-in-graph"), tr!("prefs-loading-the-entire-history-can-use"), None, None, false, |ui| self.toggle(ui, s("showAllCommits"), true));
                row(ui, tr!("prefs-use-extended-logging-in-activity-log"), tr!("prefs-the-activity-log-keeps-gits-full"), None, None, false, |ui| self.toggle(ui, s("extendedLog"), true));
                row(ui, tr!("prefs-enable-proactive-conflict-detection-with-target"), tr!("prefs-unchecking-this-will-disable-proactive-conflict"), None, None, false, |ui| {
                    ui.vertical(|ui| {
                        self.toggle(ui, s("conflictDetection"), true);
                        self.profile_preference_details(ui, "conflictDetection", enabled_label(self.settings.flag("conflictDetection", true)));
                    });
                });
                row(ui, tr!("prefs-automatically-download-gitcraft-updates"), tr!("prefs-checks-github-releases-and-installs-on"), None, None, false, |ui| self.toggle(ui, s("autoUpdate"), true));
                row(ui, tr!("prefs-default-folder-for-clone-and-init"), "", None, None, false, |ui| self.path(ui, pui, s("defaultCloneFolder"), "", true, tr!("prefs-default-folder")));
                row(ui, tr!("prefs-default-pull-behaviour"), "", None, None, false, |ui| {
                    ui.vertical(|ui| {
                        self.select(ui, s("pullMode"), &texts(&PULL_MODES));
                        let key = self.settings.string("pullMode", "ff");
                        self.profile_preference_details(ui, "pullMode", pull_mode_label(&key));
                    });
                });
                self.credential_cleanup(ui, pui);
                row(ui, tr!("prefs-usage-data-and-bug-reports"), tr!("prefs-gitcraft-doesnt-send-usage-data-or"), None, None, false, |ui| {
                    ui.label(egui::RichText::new(tr!("prefs-nothing-is-sent")).size(text::SMALL).color(c.fg3));
                });
            }
            "profiles" => self.profiles_section(ui, pui),
            "ssh" => {
                h(ui, "SSH");
                note(ui, tr!("prefs-used-when-a-remotes-address-starts"));
                self.want_account();
                let acc = match &self.prefs_data.account {
                    Some(Loaded::Ready(a)) => Some((a.ssh_keygen, a.gcm, a.credential_helper.clone(), a.email.clone(), a.ssh_keys.iter().map(|k| (k.path.clone(), k.kind.clone(), k.public.clone())).collect::<Vec<_>>())),
                    _ => None,
                };
                row(ui, tr!("prefs-use-local-ssh-agent"), "", None, None, false, |ui| self.toggle(ui, s("sshUseAgent"), true));
                row(ui, tr!("prefs-ssh-private-key"), "", None, None, false, |ui| self.path(ui, pui, s("sshPrivateKey"), "~/.ssh/id_ed25519", false, tr!("prefs-ssh-private-key")));
                row(ui, tr!("prefs-ssh-public-key"), "", None, None, false, |ui| self.path(ui, pui, s("sshPublicKey"), "~/.ssh/id_ed25519.pub", false, tr!("prefs-ssh-public-key")));
                row(ui, tr!("prefs-generate-new-private-public-key"), tr!("prefs-this-will-create-new-keys-and"), None, None, false, |ui| {
                    if pbutton(ui, tr!("prefs-generate"), Kind::Default, acc.as_ref().is_some_and(|a| a.0)) {
                        let email = acc.as_ref().map(|a| a.3.clone()).filter(|e| !e.is_empty()).unwrap_or_else(|| "gitcraft".into());
                        self.ssh_key_dialog(email);
                    }
                });
                row(ui, tr!("prefs-use-default-git-credential-manager"), tr!("prefs-select-this-to-have-git-use"), None, None, false, |ui| {
                    let mut on = acc.as_ref().is_some_and(|a| a.2 == "manager");
                    let enabled = acc.as_ref().is_some_and(|a| a.1);
                    if ui.add_enabled_ui(enabled, |ui| widgets::checkbox(ui, &mut on, "", crate::app::theme::text::BODY)).inner.clicked() && enabled {
                        self.set_pref(&Target::Config("global".into(), None, "credential.helper".into()), json!(if on { "manager" } else { "" }));
                    }
                });
                if let Some(keys) = acc.as_ref().map(|a| a.4.clone()).filter(|k| !k.is_empty()) {
                    row(ui, tr!("prefs-keys-on-this-computer"), "", None, None, true, |ui| {
                        ui.vertical(|ui| {
                            for (path, kind, public) in keys {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&path).monospace().size(text::CODE).color(c.fg));
                                    ui.label(egui::RichText::new(kind).size(text::SMALL).color(c.fg3));
                                    if pbutton(ui, tr!("prefs-copy-public-key"), Kind::Default, true) {
                                        self.ctx.copy_text(public.clone());
                                        self.toast(true, tr!("prefs-public-key-copied"));
                                    }
                                    if pbutton(ui, tr!("prefs-use"), Kind::Default, true) {
                                        let private = path.trim_end_matches(".pub").to_owned();
                                        let public_path = if path.ends_with(".pub") { path.clone() } else { format!("{path}.pub") };
                                        self.settings.set("sshUseAgent", false);
                                        self.settings.set("sshPrivateKey", private);
                                        self.settings.set("sshPublicKey", public_path);
                                    }
                                });
                            }
                        });
                    });
                }
            }
            "integrations" => self.integrations_section(ui, pui),
            "gpg" => self.signing_section(ui, pui),
            "ui" => {
                h(ui, tr!("prefs-ui-customization"));
                let themes: Vec<(&str, &str)> = super::theme::Theme::ALL.iter().map(|t| (t.id(), t.label())).collect();
                row(ui, tr!("prefs-theme"), "", None, None, false, |ui| self.select(ui, s("theme"), &themes));
                theme_preview(ui, &mut pui.theme_preview);
                // The same setting as View > Increase and Decrease Zoom and the zoom level in the status bar.
                row(ui, tr!("prefs-ui-scale"), tr!("prefs-ui-scale-help"), None, None, false, |ui| {
                    let now = self.settings.zoom();
                    let steps = super::App::zoom_steps();
                    let shown = if steps.iter().any(|z| super::App::is_zoom(now, *z)) {
                        super::App::zoom_label(now)
                    } else {
                        tr!("prefs-ui-scale-custom", percent = (now * 100.0).round() as i64)
                    };
                    let mut pick = None;
                    crate::app::widgets::combo("ui_scale").selected_text(shown).width(ui.available_width().min(220.0)).show_ui(ui, |ui| {
                        for z in steps {
                            if ui.selectable_label(super::App::is_zoom(now, z), super::App::zoom_label(z)).clicked() {
                                pick = Some(z);
                            }
                        }
                    });
                    if let Some(z) = pick {
                        let ctx = ui.ctx().clone();
                        self.set_zoom(&ctx, z);
                    }
                });
                if self.vs_themes.entries.is_none() {
                    self.scan_vs_themes();
                }
                let entries = self.vs_themes.entries.clone();
                let mut options = vec![("", tr!("prefs-vscode-default"))];
                if let Some(entries) = entries.as_ref() {
                    options.extend(entries.iter().map(|entry| (entry.id.as_str(), entry.label.as_str())));
                }
                let help = if self.vs_themes.missing { tr!("prefs-vscode-missing") }
                    else if options.len() == 1 && entries.is_some() { tr!("prefs-vscode-empty") }
                    else { tr!("prefs-vscode-help") };
                row(ui, tr!("prefs-vscode-theme"), help, None, None, false, |ui| self.select(ui, s("vscodeTheme"), &options));
                let enabled = !self.settings.string("vscodeTheme", "").is_empty();
                row(ui, tr!("prefs-vscode-window"), tr!("prefs-vscode-window-help"), None, None, false, |ui| self.toggle(ui, s("vscodeWindow"), enabled));
                if widgets::small(ui, Kind::Default, tr!("prefs-vscode-rescan")).clicked() {
                    self.scan_vs_themes();
                }
                row(ui, tr!("prefs-notification-location"), "", None, None, false, |ui| self.select(ui, s("notificationLocation"), &[("top-left", tr!("prefs-top-left")), ("top-right", tr!("prefs-top-right")), ("bottom-left", tr!("prefs-bottom-left")), ("bottom-right", tr!("prefs-bottom-right"))]));
                // Each language is named in itself, so anyone can find their own.
                let mut languages = vec![("system", tr!("prefs-language-system"))];
                languages.extend(gitcraft_l10n::Language::OFFERED.iter().map(|language| (language.code(), language.name())));
                row(ui, tr!("prefs-language"), tr!("prefs-language-help"), None, None, false, |ui| self.select(ui, s("language"), &languages));
                sub(ui, tr!("prefs-date-time"));
                let example = chrono::Local.with_ymd_and_hms(2026, 11, 9, 14, 23, 5).single().map(|d| d.timestamp()).unwrap_or(0);
                for (k, label) in [("dateFormat", tr!("prefs-date-format")), ("dateTimeFormat", tr!("prefs-date-time-format")), ("dateVerboseFormat", tr!("prefs-date-verbose-format"))] {
                    let fmt = self.pref(&s(k)).as_str().unwrap_or("").to_owned();
                    let help = tr!("prefs-example-tokens-yyyy-mm-m-dd", example = widgets::format_date(example, &fmt));
                    row(ui, label, &help, None, None, false, |ui| self.text(ui, pui, s(k), "", true));
                }
                sub(ui, tr!("prefs-graph"));
                let mut visibility_help = tr!("prefs-smart-branch-visibility-shows-the-checked").to_owned();
                if let Some(repo) = self.repo(self.active)
                    && let Some(smart) = super::graph::branch_visibility_override(&self.settings, &repo.path)
                {
                    visibility_help.push_str(if smart { tr!("prefs-the-active-graph-layout-uses-smart") } else { tr!("prefs-the-active-graph-layout-shows-all") });
                }
                row(ui, tr!("prefs-default-branch-visibility"), &visibility_help, None, None, false, |ui| {
                    let smart = self.settings.flag("smartBranches", false);
                    let mut chosen = None;
                    let w = ui.available_width();
                    crate::app::widgets::combo("smart").selected_text(if smart { tr!("prefs-smart-branch-visibility") } else { tr!("prefs-all") }).width(w - 8.0).show_ui(ui, |ui| {
                        if ui.selectable_label(!smart, tr!("prefs-all")).clicked() {
                            chosen = Some(false);
                        }
                        if ui.selectable_label(smart, tr!("prefs-smart-branch-visibility")).clicked() {
                            chosen = Some(true);
                        }
                    });
                    if let Some(v) = chosen {
                        self.settings.set("smartBranches", v);
                        self.reload_all();
                    }
                });
                for (k, label) in [("refs", tr!("prefs-show-branches-and-tags-in-graph")), ("graph", tr!("prefs-show-commit-tree-in-graph")), ("description", tr!("prefs-show-commit-description-in-graph")), ("author", tr!("prefs-show-commit-author-in-graph")), ("date", tr!("prefs-show-commit-date-time-in-graph")), ("sha", tr!("prefs-show-commit-sha-in-graph")), ("changes", tr!("prefs-show-commit-changes-in-graph"))] {
                    row(ui, label, "", None, None, false, |ui| {
                        let mut cols: Value = serde_json::to_value(self.settings.get::<super::graph::Columns>("columns").unwrap_or_default()).unwrap_or_default();
                        let mut on = cols[k].as_bool().unwrap_or(false);
                        if widgets::checkbox(ui, &mut on, "", crate::app::theme::text::BODY).clicked() {
                            cols[k] = json!(on);
                            self.settings.set("columns", cols);
                        }
                    });
                }
                row(ui, tr!("prefs-compact-graph-column"), "", None, None, false, |ui| {
                    if pbutton(ui, tr!("prefs-reset-columns-to-default-layout"), Kind::Default, true) {
                        self.settings.set("columns", super::graph::Columns::default());
                    }
                    if pbutton(ui, tr!("prefs-reset-columns-to-compact-layout"), Kind::Default, true) {
                        self.settings.set("columns", super::graph::Columns { description: false, ..Default::default() });
                    }
                });
                row(ui, tr!("prefs-display-author-initials-and-generic-remote"), tr!("prefs-avatar-lookup-help"), None, None, false, |ui| self.toggle(ui, s("authorInitials"), true));
                row(ui, tr!("prefs-show-ghost-branch-tag-when-hovering"), "", None, None, false, |ui| self.toggle(ui, s("ghostRefs"), true));
                row(ui, tr!("prefs-highlight-associated-rows-when-hovering-over"), "", None, None, false, |ui| self.toggle(ui, s("highlightRowsOnHover"), true));
                row(ui, tr!("prefs-show-markers-beside-the-graph-scrollbar"), tr!("prefs-coloured-ticks-for-branches-tags-the"), None, None, false, |ui| self.toggle(ui, s("scrollMarkers"), true));
                sub(ui, tr!("prefs-panels"));
                row(ui, tr!("prefs-show-menus-in-the-title-bar"), tr!("prefs-as-in-vs-code-the-title"), None, None, false, |ui| self.toggle(ui, s("menusInTitleBar"), true));
                row(ui, tr!("prefs-show-toolbar-icon-labels"), "", None, None, false, |ui| self.toggle(ui, s("toolbarLabels"), true));
                row(ui, tr!("prefs-show-agents-view-in-left-panel"), "", None, None, false, |ui| {
                    self.toggle(ui, s("showAgentsView"), true);
                    if !self.settings.flag("showAgentsView", true) && self.settings.string("leftView", "list") != "list" {
                        self.settings.set("leftView", "list");
                    }
                });
                row(ui, tr!("prefs-automatically-group-worktree-tabs-together"), "", None, None, false, |ui| self.toggle(ui, s("autogroupWorktreeTabs"), true));
                row(ui, tr!("prefs-enable-spell-checking"), "", None, None, false, |ui| self.toggle(ui, s("spellcheck"), true));
            }
            "notifications" => {
                h(ui, tr!("prefs-notifications"));
                row(ui, tr!("prefs-enable-desktop-notifications"), tr!("prefs-allow-gitcraft-to-send-desktop-notifications"), None, None, false, |ui| {
                    let before = self.settings.flag("desktopNotifications", false);
                    self.toggle(ui, s("desktopNotifications"), true);
                    if !before && self.settings.flag("desktopNotifications", false) {
                        super::platform::desktop_notification("GitCraft", tr!("prefs-desktop-notifications-enabled"));
                    }
                });
                row(ui, tr!("prefs-show-a-notice-after-successful-actions"), tr!("prefs-errors-are-always-shown"), None, None, false, |ui| self.toggle(ui, s("notifySuccess"), true));
                sub(ui, tr!("prefs-notification-categories"));
                for (category, label, help) in [
                    (super::NoticeCategory::Git, tr!("prefs-git-job-failures"), tr!("prefs-record-failed-operations-in-the-notification")),
                    (super::NoticeCategory::Hosting, tr!("prefs-hosting-errors"), tr!("prefs-show-when-a-connected-provider-cannot")),
                    (super::NoticeCategory::Updates, tr!("prefs-application-updates"), tr!("prefs-show-update-progress-and-errors-in")),
                ] {
                    if let Some(key) = category.preference() {
                        row(ui, label, help, None, None, false, |ui| {
                            let mut enabled = self.notice_enabled(category);
                            if widgets::checkbox(ui, &mut enabled, "", crate::app::theme::text::BODY).clicked() {
                                self.settings.set(key, enabled);
                            }
                        });
                    }
                }
            }
            "editor" => {
                h(ui, tr!("prefs-editor"));
                let mono_only = self.settings.flag("monospaceOnly", true);
                let mut fonts: Vec<&str> = MONO_FONTS.to_vec();
                if !mono_only {
                    fonts.extend(OTHER_FONTS);
                }
                fonts.sort();
                let mut options: Vec<(&str, &str)> = vec![("", tr!("prefs-default"))];
                options.extend(fonts.iter().map(|f| (*f, *f)));
                row(ui, tr!("prefs-font"), "", None, None, false, |ui| self.select(ui, s("editorFontFamily"), &options));
                row(ui, tr!("prefs-show-only-monospace-fonts"), "", None, None, false, |ui| self.toggle(ui, s("monospaceOnly"), true));
                row(ui, tr!("prefs-font-size"), "", None, None, false, |ui| self.num(ui, pui, s("editorFontSize"), 8.0, 32.0, 90.0));
                row(ui, tr!("prefs-tab-size"), "", None, None, false, |ui| self.num(ui, pui, s("editorTabSize"), 1.0, 16.0, 90.0));
                row(ui, tr!("prefs-end-of-line-character"), tr!("prefs-used-for-new-lines-you-type"), None, None, false, |ui| self.select(ui, s("editorEol"), &[("lf", "LF"), ("crlf", "CRLF")]));
                row(ui, tr!("prefs-trim-trailing-whitespace-on-save"), tr!("prefs-removes-spaces-and-tabs-at-line-ends"), None, None, false, |ui| self.toggle(ui, s("editorTrimWhitespace"), true));
                row(ui, tr!("prefs-follow-editorconfig-files"), tr!("prefs-use-the-indentation-line-endings-and"), None, None, false, |ui| self.toggle(ui, s("editorConfig"), true));
                row(ui, tr!("prefs-show-line-numbers"), "", None, None, false, |ui| self.toggle(ui, s("editorLineNumbers"), true));
                row(ui, tr!("prefs-show-minimap"), "", None, None, false, |ui| self.toggle(ui, s("editorMinimap"), true));
                row(ui, tr!("prefs-sticky-scroll"), tr!("prefs-keeps-the-first-line-of-each-block"), None, None, false, |ui| self.toggle(ui, s("editorStickyScroll"), true));
                row(ui, tr!("prefs-show-indent-guides"), "", None, None, false, |ui| self.toggle(ui, s("editorIndentGuides"), true));
                let whitespace = [("none", tr!("prefs-whitespace-none")), ("boundary", tr!("prefs-whitespace-at-line-starts-and-ends")), ("all", tr!("prefs-whitespace-all"))];
                row(ui, tr!("prefs-show-whitespace"), tr!("prefs-marks-spaces-with-dots-and-tabs"), None, None, false, |ui| self.select(ui, s("editorWhitespace"), &whitespace));
                row(ui, tr!("prefs-syntax-highlighting"), "", None, None, false, |ui| self.toggle(ui, s("editorSyntax"), true));
                row(ui, tr!("prefs-word-wrap"), "", None, None, false, |ui| self.toggle(ui, s("wordWrap"), true));
            }
            "cli" => {
                h(ui, tr!("prefs-in-app-terminal"));
                let shells: Vec<(&str, &str)> = if cfg!(windows) {
                    vec![("powershell", "Windows PowerShell"), ("pwsh", "PowerShell 7"), ("cmd", tr!("prefs-command-prompt")), ("gitbash", "Git Bash"), ("wsl", "WSL")]
                } else {
                    vec![("default", tr!("prefs-default-shell")), ("bash", "bash"), ("zsh", "zsh"), ("fish", "fish")]
                };
                row(ui, tr!("prefs-default-in-app-terminal"), tr!("prefs-changes-to-this-setting-will-only"), None, None, false, |ui| self.select(ui, s("termShell"), &shells));
                row(ui, tr!("prefs-tab-moves-focus-out-of-the"), tr!("prefs-turn-off-to-use-tab-and"), None, None, false, |ui| self.toggle(ui, s("termTabMovesFocus"), true));
                let mut options: Vec<(&str, &str)> = vec![("", tr!("prefs-default"))];
                let mut fonts = MONO_FONTS.to_vec();
                fonts.sort();
                options.extend(fonts.iter().map(|f| (*f, *f)));
                row(ui, tr!("prefs-font"), "", None, None, false, |ui| self.select(ui, s("termFontFamily"), &options));
                row(ui, tr!("prefs-font-size"), "", None, None, false, |ui| self.num(ui, pui, s("termFontSize"), 8.0, 32.0, 90.0));
                row(ui, tr!("prefs-line-height"), "", None, None, false, |ui| self.num(ui, pui, s("termLineHeight"), 1.0, 2.0, 90.0));
                row(ui, tr!("prefs-cursor-style"), "", None, None, false, |ui| self.select(ui, s("termCursor"), &[("block", tr!("prefs-block")), ("underline", tr!("prefs-underline")), ("bar", tr!("prefs-bar"))]));
                row(ui, tr!("prefs-dim-terminal-when-unfocused"), "", None, None, false, |ui| self.toggle(ui, s("termDim"), true));
            }
            "tools" => {
                h(ui, tr!("prefs-external-tools"));
                let mut tools: Vec<(&str, &str)> = vec![("", tr!("prefs-gits-configured-tool"))];
                tools.extend(DIFF_TOOLS.iter().map(|t| (*t, *t)));
                sub(ui, tr!("prefs-merge-tool"));
                row(ui, tr!("prefs-external-merge-tool"), tr!("prefs-opened-with-ctrl-d-on-a"), None, None, false, |ui| self.select(ui, s("mergeTool"), &tools));
                sub(ui, tr!("prefs-diff-tool"));
                row(ui, tr!("prefs-external-diff-tool"), tr!("prefs-opened-with-ctrl-d-on-a-2"), None, None, false, |ui| self.select(ui, s("diffTool"), &tools));
                sub(ui, tr!("prefs-editor"));
                row(ui, tr!("prefs-formatter"), tr!("prefs-formatter-help"), None, None, false, |ui| self.path(ui, pui, s("formatterPath"), "", false, tr!("prefs-formatter")));
                row(ui, tr!("prefs-formatter-args"), tr!("prefs-formatter-args-help"), None, None, false, |ui| self.text(ui, pui, s("formatterArgs"), "", true));
                row(ui, tr!("prefs-external-editor"), tr!("prefs-file-open-repo-in-and-open"), None, None, false, |ui| self.select(ui, s("externalEditor"), &texts(&EDITORS)));
                if self.settings.string("externalEditor", "vscode") == "custom" {
                    row(ui, tr!("prefs-editor-executable"), "", None, None, false, |ui| self.path(ui, pui, s("editorPath"), "", false, tr!("prefs-select-an-editor-executable-to-use")));
                    row(ui, tr!("prefs-open-file-command"), tr!("prefs-arguments-file-is-the-file-repo"), None, None, false, |ui| self.text(ui, pui, s("editorFileArgs"), "\"$FILE\"", true));
                    row(ui, tr!("prefs-open-repo-command"), tr!("prefs-arguments-repo-path-is-the-repository"), None, None, false, |ui| self.text(ui, pui, s("editorRepoArgs"), "\"$REPO_PATH\"", true));
                }
                self.external_editor_sample(ui, pui);
                sub(ui, "Terminal");
                let terms: Vec<(&str, &str)> = if cfg!(windows) {
                    vec![("default", tr!("prefs-default-windows-terminal-if-installed")), ("wt", "Windows Terminal"), ("powershell", "Windows PowerShell"), ("pwsh", "PowerShell 7"), ("cmd", tr!("prefs-command-prompt")), ("gitbash", "Git Bash"), ("custom", tr!("prefs-other-custom"))]
                } else if cfg!(target_os = "macos") {
                    vec![("default", "Terminal"), ("iterm", "iTerm"), ("warp", "Warp"), ("ghostty", "Ghostty"), ("custom", tr!("prefs-other-custom"))]
                } else {
                    vec![("default", tr!("prefs-default")), ("custom", tr!("prefs-other-custom"))]
                };
                row(ui, tr!("prefs-external-terminal"), "", None, None, false, |ui| self.select(ui, s("externalTerminal"), &terms));
                if self.settings.string("externalTerminal", "default") == "custom" {
                    row(ui, tr!("prefs-terminal-executable"), "", None, None, false, |ui| self.path(ui, pui, s("terminalPath"), "", false, tr!("prefs-terminal-executable-2")));
                    row(ui, tr!("prefs-terminal-arguments"), tr!("prefs-repo-path-is-the-repository-folder"), None, None, false, |ui| self.text(ui, pui, s("terminalArgs"), "", true));
                }
                sub(ui, tr!("prefs-coding-agent"));
                row(ui, tr!("prefs-coding-agent"), tr!("prefs-started-from-the-agents-view-in"), None, None, false, |ui| self.select(ui, s("codingAgent"), &texts(&AGENTS)));
                self.agent_hook_settings(ui);
            }
            "ai" => self.ai_section(ui, pui),
            "agents" => {
                h(ui, tr!("prefs-agents"));
                self.agent_hook_settings(ui);
                row(ui, tr!("prefs-setup-commands"), tr!("prefs-setup-commands-help"), None, None, true, |ui| self.area(ui, pui, s("agentSetup"), "npm install\npnpm build", 4, true));
                row(ui, tr!("prefs-cli-arguments"), tr!("prefs-arguments-appended-to-the-agent-command"), None, None, false, |ui| self.text(ui, pui, s("agentArgs"), "", true));
                row(ui, tr!("prefs-show-other-worktrees-changes-in-the"), tr!("prefs-a-pill-on-the-commit-each"), None, None, false, |ui| self.toggle(ui, s("worktreeWipInGraph"), true));
            }
            "commit" => {
                h(ui, tr!("prefs-commit"));
                note(ui, tr!("prefs-create-and-apply-a-default-initial"));
                row(ui, tr!("prefs-apply-this-template-to-commit-messages"), "", None, None, false, |ui| self.toggle(ui, s("useCommitTemplate"), true));
                row(ui, tr!("prefs-summary"), "", None, None, false, |ui| self.text(ui, pui, s("templateSummary"), "e.g. feat: ", false));
                row(ui, tr!("prefs-description"), "", None, None, true, |ui| self.area(ui, pui, s("templateDescription"), "", 4, false));
                row(ui, tr!("prefs-remove-comments-from-commit-messages"), tr!("prefs-lines-starting-with-are-left-out"), None, None, false, |ui| self.toggle(ui, s("stripComments"), true));
                row(ui, tr!("prefs-push-after-each-commit"), "", None, None, false, |ui| self.toggle(ui, s("pushAfterCommit"), true));
                row(ui, tr!("prefs-skip-git-hooks-by-default-when"), "", None, None, false, |ui| self.toggle(ui, s("skipHooks"), true));
                sub(ui, tr!("prefs-merge-behavior"));
                row(ui, tr!("prefs-squash"), tr!("prefs-when-enabled-merging-branches-locally-will"), None, None, false, |ui| self.toggle(ui, s("squashMerge"), true));
            }
            _ => {
                h(ui, tr!("prefs-experimental"));
                note(ui, tr!("prefs-gitcraft-always-uses-the-git-executable"));
                sub(ui, tr!("prefs-git-executable"));
                let git_path = self.settings.string("gitPath", "");
                if pui.versions_for != git_path {
                    pui.versions = None;
                    pui.versions_for = git_path;
                }
                if pui.versions.is_none() {
                    pui.versions = Some(Loaded::Loading);
                    let requested_for = pui.versions_for.clone();
                    self.spawn(move || {
                        let v = gitcraft_core::prefs::versions("gpg");
                        super::Msg::Apply(Box::new(move |app: &mut App| {
                            // A slower check for a previous Git path must not replace the current one.
                            if let Some(p) = app.prefs.as_mut().filter(|p| p.versions_for == requested_for) {
                                p.versions = Some(Loaded::Ready(v));
                            }
                        }))
                    });
                }
                let (help, warning) = match &pui.versions {
                    Some(Loaded::Ready(v)) => {
                        let ver = v.git.split(|c: char| !c.is_ascii_digit() && c != '.').find(|s| s.matches('.').count() >= 2).unwrap_or("").to_owned();
                        let old = !ver.is_empty() && super::left::natural_cmp(&ver, "2.40.0") == std::cmp::Ordering::Less;
                        let help = tr!("prefs-git-executable-details", git = if v.git.is_empty() { tr!("prefs-not-found") } else { &v.git }, path = v.git_path, ssh = if v.ssh.is_empty() { tr!("prefs-not-found") } else { &v.ssh });
                        let warning = if old {
                            Some(tr!("prefs-selected-git-executable-version-is-lower", version = ver))
                        } else if v.ssh.is_empty() {
                            Some(tr!("prefs-openssh-not-detected-interacting-with-ssh").into())
                        } else {
                            None
                        };
                        (help, warning)
                    }
                    _ => (tr!("prefs-checking").into(), None),
                };
                row(ui, tr!("prefs-git-executable"), &help, warning.as_deref(), None, false, |ui| {
                    let before = self.settings.string("gitPath", "");
                    self.path(ui, pui, s("gitPath"), tr!("prefs-git-on-your-path"), false, tr!("prefs-git-executable-2"));
                    if self.settings.string("gitPath", "") != before {
                        pui.versions = None;
                    }
                });
            }
        }
    }

    fn credential_cleanup(&mut self, ui: &mut Ui, prefs: &mut PrefsUi) {
        use gitcraft_core::credential_status::{self, Presence};

        let hosts = |settings: &crate::settings::Store| {
            let integrations: Value = settings.get("integrations").unwrap_or_default();
            ["github.com", "gitlab.com", "bitbucket.org", "dev.azure.com"].into_iter().map(str::to_owned)
                .chain(["githubEnterpriseHost", "gitlabHost", "bitbucketServerHost", "forgejoHost", "giteaHost"].iter()
                    .filter_map(|key| integrations.get(*key).and_then(Value::as_str))
                    .filter(|host| !host.is_empty()).map(str::to_owned))
                .collect::<Vec<_>>()
        };
        if prefs.credential_presence.is_none() {
            let requested_hosts = hosts(&self.settings);
            prefs.credential_presence = Some(Loaded::Loading);
            self.spawn(move || {
                let presence = credential_status::for_hosts(&requested_hosts);
                super::Msg::Apply(Box::new(move |app: &mut App| {
                    if let Some(prefs) = app.prefs.as_mut() {
                        prefs.credential_presence = Some(Loaded::Ready(presence));
                    }
                }))
            });
        }
        let busy = self.prefs_data.busy.iter().any(|job| job == "forget");
        let tabs_only = matches!(prefs.credential_presence.as_ref(), Some(Loaded::Ready(Presence::Empty)));
        let (enabled, help) = match prefs.credential_presence.as_ref() {
            Some(Loaded::Ready(Presence::Present)) => (true, tr!("prefs-asks-the-configured-git-credential-helper")),
            Some(Loaded::Ready(Presence::Empty)) => (true, tr!("prefs-forget-tab-sign-ins")),
            Some(Loaded::Ready(Presence::Unknown) | Loaded::Failed(_)) => (true, tr!("prefs-gitcraft-couldnt-check-your-configured-credentia")),
            _ => (false, tr!("prefs-checking-for-saved-https-credentials")),
        };
        row(ui, tr!("prefs-forget-all-usernames-and-passwords"), help, None, None, false, |ui| {
            if pbutton(ui, if busy { tr!("prefs-forgetting") } else { tr!("prefs-forget-all") }, Kind::Default, enabled && !busy) {
                let hosts = hosts(&self.settings);
                self.engine.jobs.forget_tab_credentials();
                if tabs_only {
                    self.toast(true, tr!("prefs-tab-sign-ins-cleared"));
                    return;
                }
                self.prefs_task("forget", move || Ok(gitcraft_core::prefs::forget_credentials(&hosts)), |app, processed| {
                    if let Some(prefs) = app.prefs.as_mut() {
                        prefs.credential_presence = None;
                    }
                    if processed == 0 {
                        app.toast(false, tr!("prefs-git-could-not-process-the-credential"));
                    } else {
                        app.toast(true, tr!("prefs-asked-git-to-forget-credentials", count = processed));
                    }
                });
            }
        });
    }

    fn profiles_section(&mut self, ui: &mut Ui, pui: &mut PrefsUi) {
        let c = p();
        h(ui, tr!("prefs-profiles"));
        note(ui, tr!("prefs-profiles-store-preferences-and-git-author"));
        self.want_account();
        egui::Frame::new().fill(c.white(0.04)).corner_radius(CornerRadius::same(crate::app::theme::radius::SM)).inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.set_width(750.0_f32.min(ui.available_width()));
            ui.label(egui::RichText::new(tr!("prefs-my-profiles")).font(crate::app::fonts::semibold(text::TITLE)).color(c.white(1.0)));
            ui.add_space(crate::app::theme::space::XS);
            let mut keep = self.settings.flag("keepGitconfigUpdated", true);
            if widgets::checkbox(ui, &mut keep, tr!("prefs-keep-my-gitconfig-updated-with-my"), crate::app::theme::text::SMALL).clicked() {
                self.settings.set("keepGitconfigUpdated", keep);
            }
            ui.label(egui::RichText::new(tr!("prefs-when-enabled-switching-to-a-profile")).size(text::CAPTION).color(c.fg3));
        });
        ui.add_space(crate::app::theme::space::LG);
        if pbutton(ui, tr!("prefs-add-a-profile"), Kind::Default, true) {
            self.add_profile_dialog();
        }
        ui.add_space(crate::app::theme::space::LG);
        let mut profiles: Vec<Value> = self.settings.get_root("profiles").unwrap_or_default();
        let active = self.settings.active_profile_index();
        if profiles.is_empty() {
            profiles.push(json!({"name": tr!("prefs-default-profile"), "icon": 0}));
        }
        let mut sorted: Vec<(usize, Value)> = profiles.into_iter().enumerate().collect();
        sorted.sort_by(|a, b| a.1["name"].as_str().unwrap_or("").cmp(b.1["name"].as_str().unwrap_or("")));
        let account = match &self.prefs_data.account {
            Some(Loaded::Ready(a)) => Some((a.name.clone(), a.email.clone())),
            _ => None,
        };
        let w = 890.0_f32.min(ui.available_width());
        let cols = [w * 0.4, w * 0.27, w * 0.27];
        let (head, _) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
        let mut x = head.left() + 12.0;
        for (i, t) in [tr!("prefs-profile-name"), tr!("prefs-author-name"), tr!("prefs-author-email")].iter().enumerate() {
            ui.painter().text(pos2(x, head.center().y), Align2::LEFT_CENTER, *t, FontId::proportional(text::SMALL), c.fg2);
            x += cols[i];
        }
        ui.painter().line_segment([head.left_bottom(), head.right_bottom()], Stroke::new(1.0, c.white(0.1)));
        let count = sorted.len();
        for (index, prof) in sorted {
            let is_active = active == index;
            let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
            if is_active {
                ui.painter().rect(r, CornerRadius::ZERO, c.selrow, Stroke::new(1.0, ACCENT), StrokeKind::Inside);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, CornerRadius::ZERO, c.hoverrow);
            }
            let mut x = r.left() + 12.0;
            let color = super::tabs::profile_color(prof["icon"].as_u64().unwrap_or(0) as usize);
            super::tabs::profile_mark(ui, Rect::from_min_size(pos2(x, r.center().y - 9.0), Vec2::splat(18.0)), color);
            let name = prof["name"].as_str().unwrap_or(tr!("prefs-profile")).to_owned();
            // Each cell ends with an ellipsis inside its column, so long names and emails never run into
            // the next column or the options button.
            let gap = crate::app::theme::space::MD;
            let badge = is_active.then(|| crate::app::widgets::badge_galley(ui, tr!("app-profile-in-use-badge"), crate::app::widgets::Tone::Accent));
            let badge_w = badge.as_ref().map_or(0.0, |b| crate::app::widgets::badge_width(b) + crate::app::theme::space::SM);
            let name_x = x + 24.0;
            let ng = crate::app::widgets::fit(ui, &name, FontId::proportional(text::BODY), c.fg, (x + cols[0] - gap - badge_w - name_x).max(0.0));
            let nw = ng.size().x;
            ui.painter().galley(pos2(name_x, r.center().y - ng.size().y / 2.0), ng, c.fg);
            if let Some(badge) = badge {
                crate::app::widgets::paint_badge(ui.painter(), pos2(name_x + nw + crate::app::theme::space::SM, r.center().y), badge, crate::app::widgets::Tone::Accent);
            }
            x += cols[0];
            let (gn, ge) = if is_active && account.is_some() { account.clone().unwrap_or_default() } else { (prof["gitName"].as_str().unwrap_or("").to_owned(), prof["gitEmail"].as_str().unwrap_or("").to_owned()) };
            let g = crate::app::widgets::fit(ui, &gn, FontId::proportional(text::BODY), c.fg2, (cols[1] - gap).max(0.0));
            ui.painter().galley(pos2(x, r.center().y - g.size().y / 2.0), g, c.fg2);
            x += cols[1];
            let email_right = r.right() - 32.0 - crate::app::theme::space::SM;
            let g = crate::app::widgets::fit(ui, &ge, FontId::proportional(text::BODY), c.fg2, (email_right - x).max(0.0));
            ui.painter().galley(pos2(x, r.center().y - g.size().y / 2.0), g, c.fg2);
            let mr = Rect::from_min_size(pos2(r.right() - 32.0, r.center().y - 12.0), Vec2::splat(24.0));
            // A detached child, so the button doesn't move the table's cursor and the next row starts below this one.
            let mut menu_ui = ui.new_child(egui::UiBuilder::new().max_rect(mr).id_salt(("profile_menu", index)));
            let m = crate::app::widgets::icon_button(&mut menu_ui, Icon::EllipsisVertical, crate::app::theme::size::ICON, tr!("prefs-profile-options"));
            egui::Popup::menu(&m).show(|ui| {
                if ui.button(tr!("prefs-edit-profile")).clicked() {
                    self.edit_profile_dialog(index);
                }
                if ui.add_enabled(!is_active, egui::Button::new(tr!("prefs-switch-to-this-profile"))).clicked() {
                    self.switch_profile(index);
                }
                if ui.add_enabled(!is_active && count > 1, egui::Button::new(egui::RichText::new(tr!("prefs-delete-profile")).color(REMOVED))).clicked() {
                    self.remove_profile(index);
                }
            });
        }
        ui.add_space(crate::app::theme::space::XL);
        ui.label(egui::RichText::new(tr!("prefs-current-profile-identity-global-git-config")).size(text::SMALL).color(c.fg2));
        ui.add_space(crate::app::theme::space::SM);
        self.want_config("global", None, &["user.name", "user.email"]);
        row(ui, tr!("prefs-author-name"), "", None, None, false, |ui| self.text(ui, pui, Target::Config("global".into(), None, "user.name".into()), "", false));
        row(ui, tr!("prefs-author-email"), "", None, None, false, |ui| self.text(ui, pui, Target::Config("global".into(), None, "user.email".into()), "", false));
    }

    fn integrations_section(&mut self, ui: &mut Ui, pui: &mut PrefsUi) {
        let c = p();
        h(ui, tr!("prefs-integrations"));
        note(ui, tr!("prefs-connect-your-services-to-see-pull"));
        self.want_statuses();
        self.want_account();
        let statuses: Vec<gitcraft_core::hosting::ServiceStatus> = match &self.prefs_data.statuses {
            Some(Loaded::Ready(s)) => s.clone(),
            _ => Vec::new(),
        };
        let loading = matches!(self.prefs_data.statuses, Some(Loaded::Loading));
        ui.horizontal_top(|ui| {
            let (list, _) = ui.allocate_exact_size(vec2(230.0, 520.0), Sense::hover());
            ui.painter().rect(list, CornerRadius::same(crate::app::theme::radius::MD), c.white(0.02), Stroke::new(1.0, c.white(0.08)), StrokeKind::Inside);
            let mut y = list.top() + 4.0;
            for kind in [true, false] {
                ui.painter().text(pos2(list.left() + 12.0, y + 12.0), Align2::LEFT_CENTER, if kind { tr!("prefs-hosting-services-heading") } else { tr!("prefs-issue-trackers-heading") }, super::fonts::semibold(text::CAPTION), c.fg3);
                y += 24.0;
                for s in SERVICES.iter().filter(|s| s.hosting == kind) {
                    let r = Rect::from_min_size(pos2(list.left() + 1.0, y), vec2(228.0, 30.0));
                    let resp = ui.interact(r, ui.scope_id().with(("svc", s.id)), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, pui.service == s.id, s.label));
                    if pui.service == s.id {
                        ui.painter().rect_filled(r, CornerRadius::ZERO, c.selrow);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, CornerRadius::ZERO, c.hoverrow);
                    }
                    widgets::focus_ring(ui, &resp, r.shrink(2.0), CornerRadius::same(radius::SM));
                    let st = statuses.iter().find(|x| x.id == s.id);
                    let (icon, color) = match st {
                        Some(x) if x.connected && x.error.is_some() => (Icon::TriangleAlert, WARN),
                        Some(x) if x.connected => (Icon::CheckCircle2, GOOD),
                        _ => (Icon::CircleDashed, c.fg3),
                    };
                    icons::paint(ui, Rect::from_min_size(pos2(r.left() + 12.0, r.center().y - 6.5), Vec2::splat(13.0)), icon, 13.0, color);
                    ui.painter().text(pos2(r.left() + 32.0, r.center().y), Align2::LEFT_CENTER, s.label, FontId::proportional(text::BODY), if pui.service == s.id { c.white(1.0) } else { c.fg });
                    if resp.clicked() {
                        pui.service = s.id.into();
                    }
                    y += 30.0;
                }
            }
            ui.add_space(crate::app::theme::space::LG);
            let detail_w = ui.available_width();
            ui.vertical(|ui| {
                ui.set_width(detail_w);
                let svc = SERVICES.iter().find(|s| s.id == pui.service).unwrap_or(&SERVICES[0]);
                let st = statuses.iter().find(|x| x.id == svc.id).cloned();
                let integrations: Value = self.settings.get("integrations").unwrap_or_default();
                let forgejo_address = integrations.get("forgejoHost").and_then(Value::as_str).unwrap_or("");
                let invalid_forgejo_address = svc.id == "forgejo" && !forgejo_address.trim().is_empty()
                    && gitcraft_core::hosting::forgejo_base_url(forgejo_address).is_none();
                let ready = !invalid_forgejo_address
                    && svc.needs.iter().all(|k| !integrations.get(*k).and_then(Value::as_str).unwrap_or("").trim().is_empty());
                let connection_error = st.as_ref().and_then(|status| status.error.as_deref());
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(svc.label).font(super::fonts::semibold(text::PAGE)).color(c.white(1.0)));
                    if connection_error.is_some() { return; }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (t, color) = if loading {
                            (tr!("prefs-checking").to_owned(), c.fg3)
                        } else {
                            match &st {
                                Some(x) if x.connected => (x.account.as_ref().map_or_else(|| tr!("prefs-connected").to_owned(), |account| tr!("prefs-connected-as", account = account)), GOOD),
                                _ => (tr!("prefs-is-not-connected", service = svc.label), c.fg3),
                            }
                        };
                        ui.label(egui::RichText::new(t).size(text::SMALL).color(color));
                    });
                });
                if let Some(error) = connection_error {
                    ui.label(egui::RichText::new(error).size(text::SMALL).color(WARN));
                }
                ui.add_space(crate::app::theme::space::MD);
                for (k, label, placeholder, help) in svc.fields {
                    let error = (*k == "forgejoHost" && invalid_forgejo_address).then_some(tr!("prefs-enter-an-https-url-without-credentials"));
                    let (label, placeholder, help) = (gitcraft_l10n::text(label), gitcraft_l10n::text(placeholder), gitcraft_l10n::text(help));
                    row(ui, label, help, None, error, false, |ui| self.text(ui, pui, Target::Integration(k.to_string()), placeholder, false));
                }
                let connected = st.as_ref().is_some_and(|x| x.connected);
                let busy = !self.prefs_data.busy.is_empty();
                if !connected && (svc.browser || svc.gh) {
                    row(ui, tr!("prefs-connect"), if svc.browser { tr!("prefs-opens-your-browser-to-sign-in") } else { "" }, None, None, false, |ui| {
                        let id = svc.id;
                        let label = svc.label;
                        if svc.browser && pbutton(ui, &if self.prefs_data.busy.iter().any(|b| b == "browser") { tr!("prefs-waiting-for-the-browser").to_owned() } else { tr!("prefs-connect-2", service = label) }, Kind::Primary, !busy && ready) {
                            self.sign_in(id, "browser", label);
                        }
                        if svc.gh && pbutton(ui, tr!("prefs-use-github-cli-sign-in"), Kind::Default, !busy) {
                            self.sign_in(id, "gh", label);
                        }
                    });
                }
                let token_id = format!("token:{}", svc.id);
                let url = token_url(svc.id, &integrations);
                row(ui, if connected { tr!("prefs-replace-token") } else { tr!("prefs-personal-access-token") }, gitcraft_l10n::text(svc.token_help), None, None, false, |ui| {
                    let buf = pui.buffers.entry(token_id.clone()).or_default();
                    let w = ui.available_width() - 110.0;
                    field(ui, buf, tr!("prefs-paste-token"), w, TextVisibility::Masked, FontId::proportional(text::BODY), &token_id);
                    let token = buf.trim().to_owned();
                    if pbutton(ui, tr!("prefs-save-token"), Kind::Default, !token.is_empty() && ready && !busy) {
                        pui.buffers.remove(&token_id);
                        let id = svc.id;
                        self.set_token(id, token, tr!("prefs-token-saved"));
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_space(controls_indent(ui.available_width()));
                    if ui.add_enabled_ui(ready, |ui| widgets::link(ui, tr!("prefs-generate-a-token-here"), text::SMALL)).inner.clicked() {
                        self.open_url(&url);
                    }
                });
                ui.add_space(crate::app::theme::space::MD);
                if connected {
                    row(ui, tr!("prefs-connection"), "", None, None, false, |ui| {
                        if pbutton(ui, tr!("prefs-disconnect"), Kind::Danger, !busy) {
                            self.set_token(svc.id, String::new(), &tr!("prefs-disconnected-from", service = svc.label));
                        }
                    });
                }
                if svc.hosting {
                    let key = self.public_key();
                    let help = match &key {
                        Some((path, _)) => tr!("prefs-this-computers-key", path = path),
                        None => tr!("prefs-no-ssh-settings-detected-you-can").into(),
                    };
                    row(ui, tr!("prefs-ssh-key"), &help, None, None, true, |ui| {
                        let label = svc.label;
                        let id = svc.id;
                        if pbutton(ui, &tr!("prefs-add-key-to", service = label), Kind::Default, connected && key.is_some() && !busy)
                            && let Some((_, public)) = key.clone()
                        {
                            let title = format!("GitCraft ({})", std::env::consts::OS);
                            self.prefs_task("ssh", move || gitcraft_core::hosting_api::add_ssh_key(id, &title, &public), move |app, ()| app.toast(true, tr!("prefs-ssh-key-added-to", service = label)));
                        }
                        if pbutton(ui, &tr!("prefs-copy-public-key-and-open", service = label), Kind::Default, key.is_some() && ready)
                            && let Some((_, public)) = key.clone()
                        {
                            self.ctx.copy_text(public);
                            self.open_url(&gitcraft_core::hosting_api::ssh_keys_page(id));
                            self.toast(true, tr!("prefs-public-key-copied-paste-it-on"));
                        }
                    });
                }
            });
        });
    }

    fn public_key(&self) -> Option<(String, String)> {
        let Some(Loaded::Ready(acc)) = &self.prefs_data.account else { return None };
        let chosen = self.settings.string("sshPublicKey", "");
        if !chosen.is_empty() {
            if let Ok(public) = gitcraft_core::accounts::read_public_key(&chosen) {
                return Some((chosen, public));
            }
            if let Some(k) = acc.ssh_keys.iter().find(|k| k.path.trim_end_matches(".pub") == chosen.trim_end_matches(".pub")) {
                return Some((k.path.clone(), k.public.clone()));
            }
        }
        acc.ssh_keys.iter().find(|k| k.path.contains("id_ed25519")).or(acc.ssh_keys.first()).map(|k| (k.path.clone(), k.public.clone()))
    }

    fn sign_in(&mut self, id: &'static str, method: &'static str, label: &'static str) {
        self.prefs_task(method, move || {
            let token = if method == "gh" { gitcraft_core::hosting::gh_cli_token()? } else { gitcraft_core::hosting::browser_sign_in(id)? };
            gitcraft_core::hosting::save_sign_in(id, &token, method != "gh")?;
            gitcraft_core::hosting::sync_git_credentials();
            gitcraft_core::hosting::whoami_id(id)
        }, move |app, _| {
            app.toast(true, if method == "gh" { tr!("prefs-connected-to-with-the-github-cli", service = label) } else { tr!("prefs-connected-to", service = label) });
            app.prefs_data.statuses = None;
            app.hosting_changed();
            app.refresh_init_connection(id);
        });
    }

    fn set_token(&mut self, id: &'static str, token: String, ok: &str) {
        let ok = ok.to_owned();
        let integrations: Value = self.settings.get("integrations").unwrap_or_default();
        let forgejo_address = integrations["forgejoHost"].as_str().unwrap_or_default().to_owned();
        self.prefs_task("token", move || {
            if id == "forgejo" && !token.trim().is_empty() {
                gitcraft_core::hosting::verify_forgejo_token(&forgejo_address, token.trim())?;
            }
            gitcraft_core::hosting::save_secret_manually(&gitcraft_core::hosting::secret_name(id), token.trim())?;
            gitcraft_core::hosting::sync_git_credentials();
            Ok(())
        }, move |app, ()| {
            app.toast(true, ok);
            app.prefs_data.statuses = None;
            app.hosting_changed();
            app.refresh_init_connection(id);
        });
    }

    fn signing_section(&mut self, ui: &mut Ui, pui: &mut PrefsUi) {
        h(ui, tr!("prefs-commit-signing"));
        let keys = ["gpg.program", "gpg.format", "user.signingkey", "commit.gpgsign", "tag.gpgSign", "gpg.ssh.program", "gpg.ssh.allowedSignersFile"];
        self.want_config("global", None, &keys);
        self.want_account();
        let path = self.active_tab().and_then(|t| t.path().map(str::to_owned));
        if let Some(p) = &path {
            self.want_config("local", Some(p.clone()), &["gpg.ssh.allowedSignersFile"]);
        }
        let g = |k: &str| Target::Config("global".into(), None, k.into());
        let val = |app: &App, k: &str| app.pref(&g(k)).as_str().unwrap_or("").to_owned();
        let ssh = val(self, "gpg.format") == "ssh";
        let program = Some(val(self, "gpg.program")).filter(|p| !p.is_empty()).unwrap_or_else(|| "gpg".into());
        let signing = val(self, "user.signingkey");
        let acc = match &self.prefs_data.account {
            Some(Loaded::Ready(a)) => Some((a.gpg, a.name.clone(), a.email.clone(), a.gpg_keys.iter().map(|k| (k.id.clone(), k.fingerprint.clone(), k.uid.clone())).collect::<Vec<_>>())),
            _ => None,
        };
        row(ui, tr!("prefs-gpg-format"), "", None, None, false, |ui| {
            let mut chosen = None;
            let w = ui.available_width();
            crate::app::widgets::combo("gpg_format").selected_text(if ssh { "SSH" } else { "OPENPGP" }).width(w - 8.0).show_ui(ui, |ui| {
                if ui.selectable_label(!ssh, "OPENPGP").clicked() {
                    chosen = Some("");
                }
                if ui.selectable_label(ssh, "SSH").clicked() {
                    chosen = Some("ssh");
                }
            });
            if let Some(v) = chosen {
                self.set_pref(&g("gpg.format"), json!(v));
            }
        });
        if !ssh {
            let no_gpg = acc.as_ref().is_some_and(|a| !a.0).then_some(tr!("prefs-select-a-gpg-program-to-sign"));
            row(ui, tr!("prefs-gpg-program"), tr!("prefs-this-is-usually-gpg-or-gpg2"), no_gpg, None, false, |ui| self.path(ui, pui, g("gpg.program"), "gpg", false, tr!("prefs-path-to-gpg")));
            let no_key = signing.is_empty().then_some(tr!("prefs-a-key-is-required-for-gpg"));
            row(ui, tr!("prefs-signing-key"), "", no_key, None, false, |ui| {
                let mut options: Vec<(String, String)> = vec![(String::new(), tr!("prefs-select").into())];
                if let Some(a) = &acc {
                    options.extend(a.3.iter().map(|(id, fpr, uid)| (if fpr.is_empty() { id.clone() } else { fpr.clone() }, format!("{uid} ({id})"))));
                }
                if !signing.is_empty() && !options.iter().any(|(v, _)| *v == signing) {
                    options.push((signing.clone(), signing.clone()));
                }
                let shown = options.iter().find(|(v, _)| *v == signing).map(|(_, l)| l.clone()).unwrap_or_default();
                let mut chosen = None;
                let w = ui.available_width() - 130.0;
                crate::app::widgets::combo("signing_key").selected_text(shown).width(w).show_ui(ui, |ui| {
                    for (v, l) in &options {
                        if ui.selectable_label(*v == signing, l).clicked() {
                            chosen = Some(v.clone());
                        }
                    }
                });
                if let Some(v) = chosen {
                    self.set_pref(&g("user.signingkey"), json!(v));
                }
                if pbutton(ui, tr!("prefs-reload-gpg-keys"), Kind::Default, true) {
                    self.prefs_data.account = None;
                }
            });
            row(ui, tr!("prefs-copy-gpg-public-key"), "", None, None, false, |ui| {
                if pbutton(ui, tr!("prefs-copy"), Kind::Default, !signing.is_empty()) {
                    let (prog, key) = (program.clone(), signing.clone());
                    self.prefs_task("export", move || gitcraft_core::prefs::gpg_export(&prog, &key), |app, text| {
                        app.ctx.copy_text(text);
                        app.toast(true, tr!("prefs-public-gpg-key-copied-successfully"));
                    });
                }
            });
            row(ui, tr!("prefs-generate-new-gpg-key"), tr!("prefs-this-will-create-a-4096-bit"), None, None, false, |ui| {
                let buf = pui.buffers.entry("gpg_pass".into()).or_default();
                field(ui, buf, tr!("prefs-passphrase-optional"), 200.0, TextVisibility::Masked, FontId::proportional(text::BODY), "gpg_pass");
                let busy = self.prefs_data.busy.iter().any(|b| b == "gpg");
                if pbutton(ui, if busy { tr!("prefs-generating") } else { tr!("prefs-generate") }, Kind::Default, !busy && acc.as_ref().is_some_and(|a| a.0)) {
                    let pass = pui.buffers.remove("gpg_pass").unwrap_or_default();
                    let (prog, name, email) = (program.clone(), acc.as_ref().map(|a| a.1.clone()).unwrap_or_default(), acc.as_ref().map(|a| a.2.clone()).unwrap_or_default());
                    self.prefs_task("gpg", move || gitcraft_core::prefs::gpg_generate(&prog, &name, &email, &pass), |app, fpr| {
                        // Reported once Git has really stored the signing key (see `set_signing_key`).
                        app.set_signing_key(fpr);
                    });
                }
            });
        } else {
            let no_key = signing.is_empty().then_some(tr!("prefs-a-key-is-required-for-ssh"));
            row(ui, tr!("prefs-signing-key"), tr!("prefs-the-private-key-will-be-used"), no_key, None, false, |ui| self.path(ui, pui, g("user.signingkey"), "~/.ssh/id_ed25519.pub", false, tr!("prefs-path-to-signing-key")));
            row(ui, tr!("prefs-gpg-ssh-program"), tr!("prefs-usually-empty-ssh-keygen"), None, None, false, |ui| self.path(ui, pui, g("gpg.ssh.program"), "", false, tr!("prefs-path-to-gpg-ssh-program")));
            let local = path.as_ref().map(|p| self.pref(&Target::Config("local".into(), Some(p.clone()), "gpg.ssh.allowedSignersFile".into()))).and_then(|v| v.as_str().map(str::to_owned)).filter(|v| !v.is_empty());
            let w = local.map(|l| tr!("prefs-a-local-gpg-ssh-allowedsignersfile-config", value = l));
            row(ui, tr!("prefs-allowed-signers-file"), tr!("prefs-file-used-for-ssh-signature-verification"), w.as_deref(), None, false, |ui| self.path(ui, pui, g("gpg.ssh.allowedSignersFile"), "", false, tr!("prefs-path-to-allowed-signers-file")));
        }
        row(ui, tr!("prefs-sign-commits-by-default"), "", None, None, false, |ui| self.toggle(ui, g("commit.gpgsign"), true));
        row(ui, tr!("prefs-sign-tags-by-default"), "", None, None, false, |ui| self.toggle(ui, g("tag.gpgSign"), true));
    }

    fn ai_section(&mut self, ui: &mut Ui, pui: &mut PrefsUi) {
        let c = p();
        h(ui, tr!("prefs-ai"));
        note(ui, tr!("prefs-commit-and-stash-messages-commit-composition"));
        let ai = self.ai_config();
        self.bind_ai_edits(pui, &ai);
        let a = |k: &str| Target::Ai(k.into());
        let provider = ai.provider.clone();
        let cli = gitcraft_core::ai_cli::Agent::from_provider(&provider).is_some();
        let (cli_name, cli_login, cli_folder, cli_var, cli_docs) = match provider.as_str() {
            "codex" => ("Codex CLI", "codex login", "~/.codex", "CODEX_HOME", "https://developers.openai.com/codex/cli"),
            "copilot" => ("GitHub Copilot CLI", "copilot login", "~/.copilot", "COPILOT_HOME", "https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/authenticate-copilot-cli"),
            _ => ("Claude Code", "claude auth login", "~/.claude", "CLAUDE_CONFIG_DIR", "https://code.claude.com/docs/en/quickstart"),
        };
        let label = match provider.as_str() {
            "anthropic" => "Anthropic",
            "openai" => "OpenAI",
            "codex" => "ChatGPT",
            "claude_code" => "Claude",
            "copilot" => "GitHub Copilot",
            "google" => "Google",
            _ => tr!("prefs-ai-endpoint"),
        };
        row(ui, tr!("prefs-enable-ai"), "", None, None, false, |ui| self.toggle(ui, a("enabled"), true));
        let preset = endpoint_preset(&provider);
        let selected = if preset.is_some() { "custom" } else { provider.as_str() };
        let mut chosen = None;
        row(ui, tr!("prefs-provider"), tr!("prefs-ai-provider-requests"), None, None, true, |ui| {
            let options = [
                ("anthropic", tr!("prefs-anthropic-api-claude")),
                ("openai", "OpenAI API"),
                ("codex", tr!("prefs-chatgpt-subscription-codex-cli")),
                ("claude_code", tr!("prefs-claude-subscription-claude-code")),
                ("copilot", tr!("prefs-github-copilot-subscription-copilot-cli")),
                ("google", tr!("prefs-google-gemini")),
                ("custom", tr!("prefs-ai-endpoint")),
            ];
            let shown = options.iter().find(|(v, _)| *v == selected).map(|(_, l)| *l).unwrap_or("");
            let w = ui.available_width();
            crate::app::widgets::combo("ai_provider").selected_text(shown).width(w.min(460.0) - 8.0).show_ui(ui, |ui| {
                for (v, l) in options {
                    if ui.selectable_label(v == selected, l).clicked() && v != selected {
                        chosen = Some(if v == "custom" { self.last_endpoint() } else { v });
                    }
                }
            });
        });
        if let Some(current) = preset {
            sub(ui, tr!("prefs-ai-endpoint-setup"));
            row(ui, tr!("prefs-ai-server"), tr!("prefs-ai-server-help"), None, None, true, |ui| {
                let names: Vec<(Option<crate::app::icons::Icon>, &str)> = ENDPOINT_PRESETS.iter().map(|server| (None, server.product.unwrap_or_else(|| tr!("prefs-ai-custom-url")))).collect();
                let selected = ENDPOINT_PRESETS.iter().position(|server| server.id == current.id).unwrap_or(0);
                if let Some(i) = crate::app::widgets::segmented(ui, ui.scope_id().with("ai_server"), None, crate::app::theme::size::CONTROL, &names, selected)
                    && i != selected
                {
                    chosen = Some(ENDPOINT_PRESETS[i].id);
                }
            });
        } else {
            sub(ui, &tr!("prefs-ai-provider-setup", service = label));
        }
        if let Some(next) = chosen {
            self.choose_provider(pui, next);
            ui.ctx().request_repaint();
            return;
        }
        if cli {
            let sign_in_help = if provider == "copilot" {
                tr!("prefs-install-github-copilot-cli-then-sign").into()
            } else {
                tr!("prefs-install-then-run-in-a-terminal", program = cli_name, command = cli_login, service = label)
            };
            row(ui, tr!("prefs-ai-sign-in"), &sign_in_help, None, None, true, |ui| {
                if provider == "copilot" {
                    let waiting = self.prefs_data.busy.iter().any(|b| b == "copilot_sign_in");
                    if pbutton(ui, if waiting { tr!("prefs-waiting-for-github") } else { tr!("prefs-sign-in-with-github") }, Kind::Primary, !waiting) {
                        let config = self.ai_config();
                        pui.test = None;
                        self.prefs_task("copilot_sign_in", move || gitcraft_core::ai_cli::sign_in_copilot(&config.cli_path, &config.cli_config_dir), |app, ()| {
                            app.toast(true, tr!("prefs-signed-in-to-github-copilot"));
                        });
                    }
                }
                if pbutton(ui, tr!("prefs-setup-guide"), Kind::Default, true) {
                    self.open_url(cli_docs);
                }
            });
            let (help, err) = match &pui.program {
                Some((pv, path, r)) if *pv == provider && *path == ai.cli_path => match r {
                    Ok(v) => (tr!("prefs-found-and-verified", version = v), None),
                    Err(e) => (tr!("prefs-find-on-this-computer-or-browse", program = cli_name), Some(e.clone())),
                },
                _ => (tr!("prefs-find-on-this-computer-or-browse", program = cli_name), None),
            };
            row(ui, tr!("prefs-program"), &help, None, err.as_deref(), true, |ui| {
                let finding = self.prefs_data.busy.iter().any(|b| b == "find");
                let find = if finding { tr!("prefs-finding") } else { tr!("prefs-find-automatically") };
                let w = field_before_button(ui, None, find);
                ui.allocate_ui(vec2(w, 28.0), |ui| self.path(ui, pui, a("cliPath"), tr!("prefs-program-path"), false, &tr!("prefs-choose-the-executable", program = cli_name)));
                if pbutton(ui, find, Kind::Default, !finding) {
                    let prov = provider.clone();
                    self.prefs_task("find", move || {
                        let agent = gitcraft_core::ai_cli::Agent::from_provider(&prov).ok_or(tr!("prefs-this-provider-does-not-use-a"))?;
                        gitcraft_core::ai_cli::detect_program(agent).map(|d| (prov, d.path, d.version))
                    }, |app, (prov, path, version)| {
                        // Saved only for the provider that was asked about: another one may be selected by now.
                        if app.ai_config().provider == prov {
                            app.set_pref(&Target::Ai("cliPath".into()), json!(path.clone()));
                        }
                        if let Some(p) = app.prefs.as_mut() {
                            p.program = Some((prov, path, Ok(version)));
                        }
                    });
                }
            });
            row(ui, &tr!("prefs-cli-folder", program = cli_name), &tr!("prefs-optional-choose-the-folder-you-used", variable = cli_var), None, None, true, |ui| self.path(ui, pui, a("cliConfigDir"), cli_folder, true, &tr!("prefs-choose-the-config-folder", program = cli_name)));
        } else {
            let optional = preset.is_some();
            if let Some(server) = preset {
                let placeholder = if server.base.is_empty() { "https://example.com/v1" } else { server.base };
                let help = if server.base.is_empty() {
                    tr!("prefs-ai-custom-url-help").to_owned()
                } else {
                    tr!("prefs-ai-preset-url-help", url = server.base)
                };
                row(ui, tr!("prefs-api-endpoint-url"), &help, None, None, true, |ui| self.text(ui, pui, a("endpoint"), placeholder, true));
            } else {
                let help = if provider == "anthropic" { tr!("prefs-optional-api-base-or-full-messages") } else { tr!("prefs-enter-a-server-address-a-v1") };
                row(ui, tr!("prefs-api-endpoint-url"), help, None, None, false, |ui| self.text(ui, pui, a("endpoint"), tr!("prefs-provider-default"), true));
            }
            let key_page = match provider.as_str() {
                "anthropic" => Some("https://console.anthropic.com/settings/keys"),
                "openai" => Some("https://platform.openai.com/api-keys"),
                "google" => Some("https://aistudio.google.com/app/apikey"),
                _ => None,
            };
            let key_name = ai.credential_name();
            self.want_ai_key(pui, &key_name);
            let (key_state, key_error) = match pui.ai_key.as_ref() {
                Some((name, Loaded::Ready(state))) if *name == key_name => (Some(*state), None),
                Some((name, Loaded::Failed(error))) if *name == key_name => (None, Some(error.clone())),
                _ => (None, None),
            };
            let key_present = key_state.is_some_and(|state| state.present);
            let key_saved = key_state.is_some_and(|state| state.persisted);
            let help = if key_saved {
                tr!("prefs-a-key-is-saved-in-the-system").to_owned()
            } else if optional {
                tr!("prefs-leave-empty-for-a-local-server").to_owned()
            } else {
                tr!("prefs-your-api-key-stays-in-the").to_owned()
            };
            let mut key_edit = None;
            row(ui, if optional { tr!("prefs-api-key-optional") } else { tr!("prefs-provider-api-key") }, &help, None, key_error.as_deref(), false, |ui| {
                let save_label = if key_saved { tr!("prefs-replace-key") } else { tr!("prefs-save") };
                let remove_label = tr!("prefs-remove-key");
                let buttons = widgets::button_width(ui, None, save_label, 28.0).ceil()
                    + widgets::button_width(ui, None, remove_label, 28.0).ceil();
                let w = (ui.available_width() - buttons - 2.0 * ui.spacing().item_spacing.x - 1.0).max(120.0);
                let placeholder = if key_saved {
                    tr!("prefs-saved-key")
                } else if optional {
                    tr!("prefs-optional-key")
                } else {
                    tr!("prefs-paste-key")
                };
                let buf = pui.buffers.entry("ai_key".into()).or_default();
                let saving = self.prefs_data.busy.iter().any(|b| b == "key");
                field(ui, buf, placeholder, w, TextVisibility::Masked, FontId::proportional(text::BODY), "ai_key");
                let ready = provider != "custom" || !self.ai_config().endpoint.trim().is_empty();
                if pbutton(ui, save_label, Kind::Default, ready && !buf.trim().is_empty() && !saving) {
                    key_edit = Some(buf.trim().to_owned());
                }
                if pbutton(ui, remove_label, Kind::Default, key_present && !saving) {
                    key_edit = Some(String::new());
                }
                if key_error.is_some() && widgets::link(ui, tr!("prefs-check-again"), 12.0).clicked() {
                    pui.ai_key = None;
                }
            });
            if let Some(value) = key_edit {
                // Commit the URL before resolving the key for either operation.
                self.save_pending(pui);
                if self.ai_config().credential_name() != key_name {
                    pui.ai_key = None;
                    self.toast(false, tr!("prefs-ai-concurrent-edit"));
                } else {
                    self.save_ai_key(value);
                }
            }
            if let Some(page) = key_page {
                ui.horizontal(|ui| {
                    ui.add_space(controls_indent(ui.available_width()));
                    if widgets::link(ui, &tr!("prefs-get-an-api-key-for", service = label), crate::app::theme::text::SMALL).clicked() {
                        self.open_url(page);
                    }
                });
                ui.add_space(crate::app::theme::space::SM);
            }
        }
        // Models.
        let source = format!("{}|{}|{}|{}", ai.provider, ai.endpoint, ai.cli_path, ai.cli_config_dir);
        let (models, models_err, models_loading) = match &pui.models {
            Some((s, Loaded::Ready(m))) if *s == source => (m.clone(), None, false),
            Some((s, Loaded::Failed(e))) if *s == source => (Vec::new(), Some(e.clone()), false),
            Some((s, Loaded::Loading)) if *s == source => (Vec::new(), None, true),
            _ => (Vec::new(), None, false),
        };
        let fallback = if cli { tr!("prefs-use-default", program = cli_name) } else if provider == "anthropic" { tr!("prefs-use-anthropic-default").into() } else { tr!("prefs-select-a-model").into() };
        let mut model_help = tr!("prefs-fetch-the-models-available-on-this").to_owned();
        if matches!(&pui.models, Some((s, Loaded::Ready(_))) if *s == source) {
            model_help += &if models.is_empty() { format!("\n{}", tr!("prefs-no-models-were-listed")) } else { format!("\n{}", tr!("prefs-models-found", count = models.len())) };
        }
        row(ui, if cli { tr!("prefs-default-model-optional") } else { tr!("prefs-default-model") }, &model_help, None, models_err.as_deref(), true, |ui| {
            let fetch = if models_loading { tr!("prefs-fetching") } else if models.is_empty() { tr!("prefs-fetch-models") } else { tr!("prefs-refresh-models") };
            let w = field_before_button(ui, None, fetch);
            ui.allocate_ui(vec2(w, 28.0), |ui| self.model_field(ui, pui, a("defaultModel"), &models, &fallback));
            if pbutton(ui, fetch, Kind::Default, !models_loading) {
                let config = self.ai_config();
                pui.models = Some((source.clone(), Loaded::Loading));
                let s2 = source.clone();
                self.spawn(move || {
                    let r = gitcraft_core::ai_models::list(&config);
                    super::Msg::Apply(Box::new(move |app: &mut App| {
                        if let Some(p) = app.prefs.as_mut() {
                            p.models = Some((s2, match r {
                                Ok(m) => Loaded::Ready(m),
                                Err(e) => Loaded::Failed(e),
                            }));
                        }
                    }))
                });
            }
        });
        if provider != "anthropic" && !cli {
            row(ui, tr!("prefs-response-mode"), tr!("prefs-automatic-tries-structured-output-then-json"), None, None, false, |ui| self.select(ui, a("responseFormat"), &[("auto", tr!("prefs-automatic-recommended")), ("json_schema", tr!("prefs-structured-output")), ("json_object", tr!("prefs-json-mode")), ("text", tr!("prefs-json-prompt-only-maximum-compatibility"))]));
        }
        // Settings as a value first, so equal settings always give the same text whatever order a map held its keys in.
        let signature = serde_json::to_value(&ai).and_then(|v| serde_json::to_string(&v)).unwrap_or_default();
        let (help, err) = match &pui.test {
            Some((sig, ok, text)) if *sig == signature => (text.clone(), (!ok).then_some(tr!("prefs-connection-test-failed-check-the-settings"))),
            _ => (if cli { tr!("prefs-checks-your-subscription-sign-in-and").into() } else { tr!("prefs-tests-the-default-model-with-the").into() }, None),
        };
        row(ui, tr!("prefs-connection"), &help, None, err, true, |ui| {
            let testing = self.prefs_data.busy.iter().any(|b| b == "test");
            if pbutton(ui, if testing { tr!("prefs-testing") } else { tr!("prefs-test-connection") }, Kind::Default, !testing && ai.enabled) {
                let config = self.ai_config();
                let sig = signature.clone();
                self.prefs_task("test", move || Ok(gitcraft_core::ai::with_config(config, gitcraft_core::ai::test_connection)), move |app, r: Result<String, String>| {
                    let (ok, text) = match r {
                        Ok(t) => (true, t),
                        Err(e) => (false, e),
                    };
                    app.toast(ok, text.clone());
                    if let Some(p) = app.prefs.as_mut() {
                        p.test = Some((sig, ok, text));
                    }
                });
            }
            if testing && pbutton(ui, tr!("prefs-stop-ai"), Kind::Default, true) {
                self.stop_ai();
            }
        });
        sub(ui, tr!("prefs-global-instructions"));
        row(ui, tr!("prefs-custom-instructions"), tr!("prefs-applied-to-every-ai-feature-together"), None, None, true, |ui| self.area(ui, pui, a("instructions"), "", 3, false));
        row(ui, tr!("prefs-review-generated-commit-messages"), tr!("prefs-show-the-suggested-message-before-replacing"), None, None, false, |ui| self.toggle(ui, a("reviewCommitMessage"), true));
        let presets = self.ai_config().instruction_presets;
        for (id, title, help) in AI_FEATURES {
            let (title, help) = (gitcraft_l10n::text(title), gitcraft_l10n::text(help));
            sub(ui, title);
            row(ui, tr!("prefs-model-override-optional"), &tr!("prefs-leave-empty-to-use-the-default", help = help), None, None, true, |ui| {
                let t = Target::Setting(format!("ai.models.{id}"));
                self.model_field(ui, pui, t, &models, tr!("prefs-use-default-model"));
            });
            row(ui, tr!("prefs-custom-instructions"), "", None, None, true, |ui| {
                let t = Target::Setting(format!("ai.featureInstructions.{id}"));
                self.area(ui, pui, t, "", 2, false);
            });
            row(ui, tr!("prefs-instruction-preset"), tr!("prefs-adds-the-selected-instructions-for-this"), None, None, true, |ui| {
                ui.vertical(|ui| {
                    let t = Target::Setting(format!("ai.activeInstructionPresets.{id}"));
                    let mut options = vec![("", tr!("prefs-no-preset"))];
                    if let Some(names) = presets.get(id) {
                        options.extend(names.keys().map(|name| (name.as_str(), name.as_str())));
                    }
                    self.select(ui, t.clone(), &options);
                    let active = self.pref(&t).as_str().filter(|active| !active.is_empty()).map(str::to_owned);
                    ui.horizontal_wrapped(|ui| {
                        if pbutton(ui, tr!("prefs-new-preset"), Kind::Default, true) {
                            self.edit_ai_instruction_preset(id, None);
                        }
                        if pbutton(ui, tr!("prefs-edit-preset"), Kind::Default, active.is_some()) {
                            self.edit_ai_instruction_preset(id, active);
                        }
                    });
                });
            });
        }
        let _ = c;
    }

    fn model_field(&mut self, ui: &mut Ui, pui: &mut PrefsUi, t: Target, models: &[gitcraft_core::ai_models::Model], fallback: &str) {
        let t = self.nested_ai(t);
        let manual_id = format!("manual:{t:?}");
        let manual = pui.buffers.contains_key(&manual_id);
        if !models.is_empty() && !manual {
            let current = self.pref(&t).as_str().unwrap_or("").to_owned();
            let mut options: Vec<(String, String)> = vec![(String::new(), fallback.to_owned())];
            options.extend(models.iter().map(|m| (m.id.clone(), if m.name == m.id { m.name.clone() } else { format!("{} ({})", m.name, m.id) })));
            if !current.is_empty() && !models.iter().any(|m| m.id == current) {
                options.push((current.clone(), tr!("prefs-saved-model", model = current)));
            }
            let shown = options.iter().find(|(v, _)| *v == current).map(|(_, l)| l.clone()).unwrap_or_default();
            let mut chosen = None;
            let w = ui.available_width() - 90.0;
            crate::app::widgets::combo(format!("{t:?}")).selected_text(shown).width(w).show_ui(ui, |ui| {
                for (v, l) in &options {
                    if ui.selectable_label(*v == current, l).clicked() {
                        chosen = Some(v.clone());
                    }
                }
            });
            if let Some(v) = chosen {
                self.set_pref(&t, json!(v));
            }
        } else {
            let w = ui.available_width() - if models.is_empty() { 0.0 } else { 90.0 };
            ui.allocate_ui(vec2(w, 28.0), |ui| self.text(ui, pui, t.clone(), fallback, true));
        }
        if !models.is_empty() && pbutton(ui, if manual { tr!("prefs-use-list") } else { tr!("prefs-enter-id") }, Kind::Default, true) {
            if manual {
                pui.buffers.remove(&manual_id);
            } else {
                pui.buffers.insert(manual_id, String::new());
            }
        }
    }

    /// `ai.models.<id>` and `ai.featureInstructions.<id>` live inside the AI settings.
    fn nested_ai(&self, t: Target) -> Target {
        t
    }

    // Another window can change the connection while a field still has focus.
    // Clear even unedited buffers, since a later lost-focus event commits them.
    fn bind_ai_edits(&mut self, pui: &mut PrefsUi, ai: &gitcraft_core::ai::AiConfig) {
        if pui.ai_connection.as_ref().is_some_and(|(provider, endpoint)| *provider == ai.provider && *endpoint == ai.endpoint) {
            return;
        }
        if pui.ai_connection.replace((ai.provider.clone(), ai.endpoint.clone())).is_none() {
            return;
        }
        let mut discarded = pui.buffers.remove("ai_key").is_some_and(|key| !key.is_empty());
        for target in super::ai::CONNECTION_FIELDS.into_iter().map(|k| Target::Ai(k.into()))
            .chain(AI_FEATURES.iter().map(|(id, ..)| Target::Setting(format!("ai.models.{id}"))))
        {
            let id = format!("{target:?}");
            pui.buffers.remove(&id);
            pui.buffers.remove(&format!("manual:{id}"));
            discarded |= pui.pending.remove(&id).is_some();
        }
        pui.test = None;
        pui.ai_key = None;
        pui.ai_key_request = pui.ai_key_request.wrapping_add(1);
        if discarded {
            self.toast(false, tr!("prefs-ai-concurrent-edit"));
        }
    }

    fn want_ai_key(&mut self, pui: &mut PrefsUi, name: &str) {
        if pui.ai_key.as_ref().is_some_and(|(checked, _)| checked == name) {
            return;
        }
        let key_name = name.to_owned();
        pui.ai_key_request = pui.ai_key_request.wrapping_add(1);
        let request = pui.ai_key_request;
        pui.ai_key = Some((key_name.clone(), Loaded::Loading));
        self.spawn(move || {
            let result = gitcraft_core::hosting::secret_status(&key_name);
            super::Msg::Apply(Box::new(move |app| {
                if app.ai_config().credential_name() != key_name {
                    return;
                }
                if let Some(p) = app.prefs.as_mut()
                    && p.ai_key_request == request
                    && p.ai_key.as_ref().is_some_and(|(name, state)| *name == key_name && matches!(state, Loaded::Loading))
                {
                    p.ai_key = Some((key_name, match result {
                        Ok(status) => Loaded::Ready(status),
                        Err(error) => Loaded::Failed(error),
                    }));
                }
            }))
        });
    }

    fn last_endpoint(&self) -> &'static str {
        self.settings.get::<Value>("ai")
            .and_then(|ai| endpoint_preset(ai.get("lastEndpoint")?.as_str()?))
            .map_or("custom", |server| server.id)
    }

    fn choose_provider(&mut self, pui: &mut PrefsUi, provider: &str) {
        // Commit edits to the outgoing connection before switching field targets.
        self.bind_ai_edits(pui, &self.ai_config());
        self.save_pending(pui);
        pui.buffers.remove("ai_key");
        pui.test = None;
        let previous_endpoint = self.last_endpoint();
        let mut ai: Value = serde_json::to_value(self.ai_config()).unwrap_or_else(|_| json!({}));
        let old = ai["provider"].as_str().unwrap_or("anthropic").to_owned();
        let keys = super::ai::CONNECTION_FIELDS;
        let mut connections = self.ai_settings().get("connections").filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}));
        let mut current = json!({});
        for k in keys {
            current[k] = ai[k].clone();
        }
        connections[&old] = current;
        let saved = connections.get(provider).cloned().unwrap_or_else(|| json!({}));
        let defaults = json!({"endpoint": "", "cliPath": "", "cliConfigDir": "", "defaultModel": "", "responseFormat": "auto", "models": {}});
        for k in keys {
            ai[k] = saved.get(k).cloned().unwrap_or_else(|| defaults[k].clone());
        }
        let last = endpoint_preset(provider).or_else(|| endpoint_preset(&old));
        ai["lastEndpoint"] = json!(last.map_or(previous_endpoint, |server| server.id));
        // The binding for the incoming provider is read from connections.
        ai.as_object_mut().unwrap().remove("originalEndpointHash");
        ai["provider"] = json!(provider);
        ai["connections"] = connections;
        self.set_ai_settings(ai);
        self.bind_ai_edits(pui, &self.ai_config());
    }

    fn save_ai_key(&mut self, value: String) {
        let (path, expected) = match self.settings.prepare_ai_key_change() {
            Ok(snapshot) => snapshot,
            Err(e) => {
                self.toast(false, e);
                return;
            }
        };
        let name = self.ai_config().credential_name();
        let removed = value.is_empty();
        self.prefs_task("key", move || {
            gitcraft_core::settings_file::with_current_ai(&path, &expected, || {
                gitcraft_core::hosting::save_secret_manually(&name, value.trim())
            })?;
            Ok((name, value))
        }, move |app, (name, submitted)| {
            app.toast(true, if removed { tr!("prefs-saved-api-key-removed") } else { tr!("prefs-saved-to-the-system-credential-store") });
            if app.ai_config().credential_name() == name && let Some(p) = app.prefs.as_mut() {
                if !removed && p.buffers.get("ai_key").is_some_and(|draft| draft.trim() == submitted) {
                    p.buffers.remove("ai_key");
                }
                p.ai_key = Some((name, Loaded::Ready(SecretStatus { present: !removed, persisted: !removed })));
                p.ai_key_request = p.ai_key_request.wrapping_add(1);
                p.models = None;
            }
        });
    }

    fn agent_hook_settings(&mut self, ui: &mut Ui) {
        let c = p();
        sub(ui, tr!("prefs-live-status-hooks"));
        // Hooks that let the agents report their status (and Claude Code its permission requests) to the Agents view.
        for (agent, label) in [("claude", "Claude Code"), ("codex", "Codex")] {
            let installed = if agent == "claude" { gitcraft_core::agent_status::claude_installed(None) } else { gitcraft_core::agent_status::codex_installed(None) };
            let help = if agent == "claude" {
                tr!("prefs-adds-gitcrafts-hooks-to-claude-codes")
            } else {
                tr!("prefs-makes-gitcraft-codexs-notify-program-so")
            };
            row(ui, &tr!("prefs-agent-status", agent = label), help, None, None, false, |ui| {
                ui.label(egui::RichText::new(if installed { tr!("prefs-reporting-to-gitcraft") } else { tr!("prefs-not-set-up") }).size(text::SMALL).color(if installed { GOOD } else { c.fg3 }));
                if pbutton(ui, if installed { tr!("prefs-remove") } else { tr!("prefs-set-up") }, Kind::Default, true) {
                    let result = match (agent, installed) {
                        ("claude", false) => gitcraft_core::agent_status::install_claude(None),
                        ("claude", true) => gitcraft_core::agent_status::uninstall_claude(None),
                        (_, false) => gitcraft_core::agent_status::install_codex(None),
                        (_, true) => gitcraft_core::agent_status::uninstall_codex(None),
                    };
                    match result {
                        Ok(()) => self.toast(true, if installed { tr!("prefs-no-longer-reports-to-gitcraft", agent = label) } else { tr!("prefs-now-reports-its-status-to-gitcraft", agent = label) }),
                        Err(e) => self.toast(false, e),
                    }
                }
            });
        }
    }

    fn repo_section(&mut self, ui: &mut Ui, pui: &mut PrefsUi, section: &str, path: &str) {
        let c = p();
        let rp = |k: &str| Target::Repo(path.to_owned(), k.to_owned());
        let tab = self.active;
        let dir = path.to_owned();
        match section {
            "gitflow" => {
                h(ui, "Gitflow");
                note(ui, tr!("prefs-gitflow-keeps-feature-release-and-hotfix"));
                let cfg = pui.gitflow.get_or_insert_with(|| gitcraft_core::manage::gitflow_config(Path::new(&dir))).clone();
                row(ui, tr!("prefs-status"), "", None, None, false, |ui| {
                    ui.label(egui::RichText::new(if cfg.initialized { tr!("prefs-initialized") } else { tr!("prefs-not-initialized") }).size(text::BODY).color(if cfg.initialized { GOOD } else { c.fg3 }));
                });
                if cfg.initialized {
                    for (l, v) in [(tr!("prefs-production-branch"), &cfg.master), (tr!("prefs-development-branch"), &cfg.develop), (tr!("prefs-feature-prefix"), &cfg.feature), (tr!("prefs-release-prefix"), &cfg.release), (tr!("prefs-hotfix-prefix"), &cfg.hotfix), (tr!("prefs-version-tag-prefix"), &cfg.versiontag)] {
                        row(ui, l, "", None, None, false, |ui| {
                            ui.label(egui::RichText::new(if v.is_empty() { tr!("prefs-none-set") } else { v }).monospace().size(text::CODE).color(c.fg));
                        });
                    }
                }
                row(ui, if cfg.initialized { tr!("prefs-change-the-settings") } else { tr!("prefs-initialize-gitflow") }, "", None, None, false, |ui| {
                    if pbutton(ui, if cfg.initialized { tr!("prefs-edit-gitflow") } else { tr!("prefs-initialize-gitflow") }, Kind::Primary, true) {
                        self.init_gitflow(tab);
                        pui.gitflow = None;
                    }
                });
            }
            "githooks" => {
                h(ui, tr!("prefs-git-hooks"));
                note(ui, tr!("prefs-git-hooks-are-shell-scripts-that"));
                self.want_config("local", Some(dir.clone()), &["core.hooksPath"]);
                row(ui, tr!("prefs-git-hooks-directory"), tr!("prefs-the-directory-that-git-hooks-will"), None, None, false, |ui| self.path(ui, pui, Target::Config("local".into(), Some(dir.clone()), "core.hooksPath".into()), ".git/hooks", true, tr!("prefs-select-a-directory-to-use")));
            }
            "lfs" => {
                h(ui, "LFS");
                let info = pui.lfs.get_or_insert_with(|| gitcraft_core::manage::lfs_info(Path::new(&dir))).clone();
                if !info.available {
                    note(ui, tr!("prefs-git-lfs-isnt-installed-git-for"));
                    return;
                }
                row(ui, tr!("prefs-git-lfs"), &info.version, None, None, false, |ui| {
                    if info.enabled {
                        ui.label(egui::RichText::new(tr!("prefs-initialized-for-this-repository")).size(text::BODY).color(GOOD));
                    } else if pbutton(ui, tr!("prefs-initialize-lfs"), Kind::Primary, true) {
                        self.act(tab, Action::LfsInstall);
                    }
                });
                row(ui, tr!("prefs-tracked-patterns"), "", None, None, true, |ui| {
                    ui.vertical(|ui| {
                        if info.patterns.is_empty() {
                            ui.label(egui::RichText::new(tr!("prefs-none")).size(text::SMALL).color(c.fg3));
                        }
                        for pat in &info.patterns {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(pat).monospace().size(text::CODE).color(c.fg));
                                if pbutton(ui, tr!("prefs-untrack"), Kind::Default, true) {
                                    self.act(tab, Action::LfsUntrack { pattern: pat.clone() });
                                }
                            });
                        }
                    });
                });
                row(ui, tr!("prefs-track-a-pattern"), "", None, None, false, |ui| {
                    let buf = pui.buffers.entry("lfs_track".into()).or_default();
                    let w = ui.available_width();
                    let r = field(ui, buf, "*.psd", w, TextVisibility::Visible, FontId::monospace(text::CODE), "lfs_track");
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !buf.trim().is_empty() {
                        let pattern = buf.trim().to_owned();
                        pui.buffers.remove("lfs_track");
                        self.act(tab, Action::LfsTrack { pattern, lockable: false });
                    }
                });
                row(ui, tr!("prefs-lfs-files"), "", None, None, false, |ui| {
                    if pbutton(ui, tr!("prefs-pull-lfs-files"), Kind::Default, true) {
                        self.act(tab, Action::LfsPull);
                    }
                });
            }
            "encoding" => {
                h(ui, tr!("prefs-encoding"));
                row(ui, tr!("prefs-default-encoding"), tr!("prefs-default-encoding-when-reading-or-writing"), None, None, false, |ui| self.select(ui, rp("encoding"), &texts(&ENCODINGS)));
            }
            "conflict" => {
                h(ui, tr!("prefs-conflict-prevention"));
                note(ui, tr!("prefs-gitcraft-can-automatically-compare-your-branch"));
                self.want_config("local", Some(dir.clone()), &["rerere.enabled"]);
                self.want_config("global", None, &["rerere.enabled"]);
                row(ui, tr!("prefs-reuse-recorded-conflict-resolutions"), tr!("prefs-remember-how-you-resolve-conflicts-and"), None, None, false, |ui| {
                    let local = self.pref(&Target::Config("local".into(), Some(dir.clone()), "rerere.enabled".into()));
                    let global = self.pref(&Target::Config("global".into(), None, "rerere.enabled".into()));
                    let v = local.as_str().filter(|s| !s.is_empty()).or(global.as_str()).unwrap_or("").to_lowercase();
                    let mut on = matches!(v.as_str(), "true" | "yes" | "on" | "1");
                    if widgets::checkbox(ui, &mut on, "", crate::app::theme::text::BODY).clicked() {
                        self.set_pref(&Target::Config("local".into(), Some(dir.clone()), "rerere.enabled".into()), json!(on.to_string()));
                    }
                });
                let global = self.settings.flag("conflictDetection", true);
                row(ui, tr!("prefs-enable-proactive-conflict-detection-with-target"), tr!("prefs-unchecking-this-will-disable-proactive-conflict-2"), (!global).then_some(tr!("prefs-globally-disabled-for-all-repositories-to")), None, false, |ui| {
                    ui.vertical(|ui| {
                        let mut override_value = self.repo_pref(&dir, "conflictDetection").and_then(|v| v.as_bool());
                        let mut on = override_value.unwrap_or(true);
                        if control_line(ui, |ui| ui.add_enabled_ui(global, |ui| widgets::checkbox(ui, &mut on, "", crate::app::theme::text::BODY)).inner).clicked() && global {
                            self.set_pref(&rp("conflictDetection"), json!(on));
                            override_value = Some(on);
                        }
                        let source = if global && override_value.is_some() { tr!("prefs-repository-override") }
                            else { self.profile_preference_source("conflictDetection") };
                        effective_preference(ui, enabled_label(global && on), source);
                        if override_value.is_some() && widgets::button(ui, widgets::Kind::Default, None, tr!("prefs-use-profile-default"), crate::app::theme::size::CONTROL_XS, true).clicked() {
                            self.set_pref(&rp("conflictDetection"), Value::Null);
                        }
                    });
                });
                row(ui, tr!("prefs-base-branches"), tr!("prefs-one-pattern-per-line-gitcraft-compares"), None, None, true, |ui| self.area(ui, pui, rp("baseBranches"), "origin/main\norigin/develop", 4, true));
                row(ui, tr!("prefs-branches-excluded-from-conflict-prevention"), tr!("prefs-no-conflict-warnings-while-one-of"), None, None, true, |ui| self.area(ui, pui, rp("excludedBranches"), "", 3, true));
            }
            "issues" => {
                h(ui, tr!("prefs-issue-tracker"));
                note(ui, tr!("prefs-which-issues-the-issues-section-shows"));
                let tracker = self.repo_pref(&dir, "tracker").unwrap_or_else(|| json!({"kind": "", "project": ""}));
                let kind = tracker["kind"].as_str().unwrap_or("").to_owned();
                let project = tracker["project"].as_str().unwrap_or("").to_owned();
                row(ui, tr!("prefs-issue-tracker-2"), "", None, None, false, |ui| {
                    let kinds = [("", tr!("prefs-the-repositorys-hosting-service-github-gitlab")), ("jira", "Jira Cloud"), ("jira-server", "Jira Data Center"), ("trello", "Trello"), ("azure", tr!("prefs-azure-boards-azure-devops"))];
                    let shown = kinds.iter().find(|(v, _)| *v == kind).map(|(_, l)| *l).unwrap_or("");
                    let mut chosen = None;
                    let w = ui.available_width();
                    crate::app::widgets::combo("tracker").selected_text(shown).width(w - 8.0).show_ui(ui, |ui| {
                        for (v, l) in kinds {
                            if ui.selectable_label(v == kind, l).clicked() {
                                chosen = Some(v);
                            }
                        }
                    });
                    if let Some(v) = chosen {
                        self.set_pref(&rp("tracker"), json!({"kind": v, "project": project}));
                    }
                });
                if !kind.is_empty() {
                    let (label, placeholder, help) = match kind.as_str() {
                        "trello" => (tr!("prefs-board-id"), "abc123XY", tr!("prefs-the-id-in-the-boards-address")),
                        "azure" => (tr!("prefs-project"), "MyProject", tr!("prefs-empty-shows-the-issues-assigned-to")),
                        _ => (tr!("prefs-project-key"), "ABC", tr!("prefs-empty-shows-the-issues-assigned-to")),
                    };
                    row(ui, label, help, None, None, false, |ui| {
                        // One draft per repository, so one repository's text is never shown or committed in another's.
                        let id = format!("tracker_project:{dir}");
                        let buf = pui.buffers.entry(id.clone()).or_insert_with(|| project.clone());
                        let w = ui.available_width();
                        let r = field(ui, buf, placeholder, w, TextVisibility::Visible, FontId::proportional(text::BODY), &id);
                        if r.lost_focus() {
                            let v = buf.trim().to_owned();
                            pui.buffers.remove(&id);
                            self.set_pref(&rp("tracker"), json!({"kind": kind, "project": v}));
                        }
                    });
                }
            }
            "sparse" => {
                h(ui, tr!("prefs-sparse-checkout"));
                note(ui, tr!("prefs-keep-only-some-folders-of-a"));
                let info = pui.sparse.get_or_insert_with(|| gitcraft_core::manage::sparse_info(Path::new(&dir))).clone();
                row(ui, tr!("prefs-status"), "", None, None, false, |ui| {
                    if info.enabled {
                        ui.label(egui::RichText::new(tr!("prefs-on", patterns = info.patterns.join(", "))).size(text::BODY).color(GOOD));
                    } else {
                        ui.label(egui::RichText::new(tr!("prefs-off")).size(text::BODY).color(c.fg3));
                    }
                });
                row(ui, tr!("prefs-folders"), "", None, None, false, |ui| {
                    if pbutton(ui, tr!("prefs-choose-folders"), Kind::Primary, true) {
                        self.sparse_dialog(tab);
                        pui.sparse = None;
                    }
                    if info.enabled && pbutton(ui, tr!("prefs-turn-off"), Kind::Danger, true) {
                        self.act(tab, Action::SparseDisable);
                        pui.sparse = None;
                    }
                });
            }
            "pull" => {
                h(ui, tr!("prefs-pull-and-checkout"));
                self.want_config("", Some(dir.clone()), &["pull.autoStash", "rebase.autoStash"]);
                row(ui, tr!("prefs-pull-mode"), "", None, None, false, |ui| {
                    ui.vertical(|ui| {
                        let mut modes = vec![("", tr!("prefs-inherit-profile-or-application-default"))];
                        modes.extend(texts(&PULL_MODES));
                        self.select(ui, rp("pullMode"), &modes);
                        let source = if self.repo_pref(&dir, "pullMode").is_some_and(|value| value.is_string()) {
                            tr!("prefs-repository-override")
                        } else { self.profile_preference_source("pullMode") };
                        effective_preference(ui, pull_mode_label(&self.pull_mode(&dir)), source);
                    });
                });
                row(ui, tr!("prefs-autostash-when-rebasing-a-pull"), tr!("prefs-temporarily-stash-tracked-working-changes-and"), None, None, false, |ui| {
                    ui.vertical(|ui| {
                        self.select(ui, rp("pullAutostash"), &[("", tr!("prefs-use-git-configuration")), ("true", tr!("prefs-enabled")), ("false", tr!("prefs-disabled"))]);
                        if let Some(override_value) = self.repo_pref(&dir, "pullAutostash").and_then(|value| value.as_bool()) {
                            effective_preference(ui, enabled_label(override_value), tr!("prefs-repository-override"));
                        } else if let Some(Loaded::Ready(values)) = self.prefs_data.config.get(&format!("|{dir}")) {
                            let get = |key| values.get(key).map(String::as_str);
                            let (value, source) = inherited_autostash(get("pull.autoStash"), get("rebase.autoStash"));
                            effective_preference(ui, value, source);
                        } else {
                            effective_preference(ui, tr!("prefs-reading-git-configuration"), "Git");
                        }
                    });
                });
                row(ui, tr!("prefs-update-submodules-after-pull-or-checkout"), "", None, None, false, |ui| {
                    ui.vertical(|ui| {
                        self.select(ui, rp("pullCheckoutSubmodules"), &[("", tr!("prefs-inherit-profile-or-application-default")), ("true", tr!("prefs-initialize-and-update-recursively")), ("false", tr!("prefs-disabled"))]);
                        let (enabled, source) = self.update_submodules_override(&dir).map_or_else(
                            || (self.settings.flag("autoUpdateSubmodules", true), self.profile_preference_source("autoUpdateSubmodules")),
                            |enabled| (enabled, tr!("prefs-repository-override")),
                        );
                        effective_preference(ui, enabled_label(enabled), source);
                    });
                });
            }
            _ => {
                h(ui, tr!("prefs-submodules"));
                let list = pui.submodules.get_or_insert_with(|| gitcraft_core::manage::submodules(Path::new(&dir))).clone();
                if list.is_empty() {
                    note(ui, tr!("prefs-this-repository-has-no-submodules"));
                }
                for m in &list {
                    let state = match m.state.as_str() {
                        "in-sync" => tr!("prefs-in-sync"),
                        "out-of-sync" => tr!("prefs-out-of-sync"),
                        "uninitialized" => tr!("prefs-not-initialized-2"),
                        _ => "conflict",
                    };
                    row(ui, &m.path, &m.url, None, None, false, |ui| {
                        ui.label(egui::RichText::new(state).size(text::SMALL).color(c.fg2));
                        if pbutton(ui, tr!("prefs-details"), Kind::Default, true) {
                            self.inspect_submodule(tab, &m.path);
                        }
                        if pbutton(ui, tr!("prefs-update"), Kind::Default, true) {
                            self.act(tab, Action::SubmoduleUpdate { paths: vec![m.path.clone()] });
                        }
                        if pbutton(ui, tr!("prefs-remove"), Kind::Danger, true) {
                            self.act(tab, Action::SubmoduleRemove { path: m.path.clone() });
                        }
                    });
                }
                row(ui, tr!("prefs-submodules"), "", None, None, false, |ui| {
                    if pbutton(ui, tr!("prefs-add-submodule"), Kind::Default, true) {
                        self.add_submodule(tab);
                    }
                    if !list.is_empty() && pbutton(ui, tr!("prefs-update-all"), Kind::Default, true) {
                        self.act(tab, Action::SubmoduleUpdate { paths: Vec::new() });
                    }
                });
            }
        }
    }

    /// Read every open repository again (a preference changed what the graph shows).
    pub(crate) fn reload_all(&mut self) {
        let tabs: Vec<u64> = self.repos.keys().copied().collect();
        for t in tabs {
            self.load_repo(t);
        }
    }
}

fn theme_preview(ui: &mut Ui, preview: &mut Option<super::theme::Theme>) {
    use super::theme::{Palette, Theme};
    ui.add_space(crate::app::theme::space::SM);
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(tr!("prefs-theme-preview")).font(crate::app::fonts::semibold(text::BODY)));
        crate::app::widgets::combo("theme-preview").selected_text(preview.map_or(tr!("prefs-current-theme"), Theme::label))
            .show_ui(ui, |ui| {
                ui.selectable_value(preview, None, tr!("prefs-current-theme"));
                for theme in [Theme::Dark, Theme::Light, Theme::DarkHc, Theme::LightHc] {
                    ui.selectable_value(preview, Some(theme), theme.label());
                }
            });
    });
    let c = preview.map_or_else(p, Palette::of);
    egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.line2))
        .corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).inner_margin(egui::Margin::same(crate::app::theme::space::SM as i8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::Frame::new().fill(c.selrow).corner_radius(CornerRadius::same(crate::app::theme::radius::SM))
                .inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(tr!("prefs-selected-commit")).color(c.link).font(crate::app::fonts::semibold(text::CAPTION)));
                        ui.label(egui::RichText::new(tr!("prefs-fix-keyboard-navigation")).color(c.white(0.95)).size(text::BODY));
                    });
                });
            ui.add_space(crate::app::theme::space::XS);
            ui.horizontal_wrapped(|ui| {
                let (warning, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                icons::paint(ui, warning, Icon::AlertTriangle, 15.0, WARN);
                ui.label(egui::RichText::new(tr!("prefs-conflicts-need-attention")).color(c.fg).size(text::SMALL));
                egui::Frame::new().stroke(Stroke::new(1.0, REMOVED)).corner_radius(CornerRadius::same(crate::app::theme::radius::SM))
                    .inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                        ui.label(egui::RichText::new(tr!("prefs-discard-changes")).color(c.fg).size(text::SMALL));
                    });
            });
        });
    ui.add_space(crate::app::theme::space::SM);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TextVisibility {
    Visible,
    Masked,
}

/// A one-line field in the preferences' look.
fn field(ui: &mut Ui, text: &mut String, hint: &str, width: f32, visibility: TextVisibility, font: FontId, id: &str) -> egui::Response {
    widgets::field_with_font(ui, egui::Id::NULL.with(("pref_field", id)), text, hint, width.max(40.0), size::CONTROL, font, visibility == TextVisibility::Masked)
}

use chrono::TimeZone;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_preference_search_opens_the_section_and_saves_pending_edits() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        app.open_prefs(Some("editor"));
        let prefs = app.prefs.as_mut().unwrap();
        prefs.search = "auto fetch".into();
        prefs.buffers.insert("sample".into(), "19".into());
        prefs.pending.insert("sample".into(), (Target::Setting("editorFontSize".into()), Pending::Number(6.0, 48.0)));
        let render = |app: &mut App, events| {
            let mut output = ctx.run_ui(egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000.0, 700.0))), events,
                ..Default::default()
            }, |_| app.draw_prefs(&ctx));
            output.textures_delta.clear();
            output.shapes
        };
        render(&mut app, vec![]);
        let shapes = render(&mut app, vec![]);
        let pos = shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "General" && text.pos.x > 250.0 => Some(text.visual_bounding_rect().center()),
            _ => None,
        }).expect("the auto-fetch result links to General");
        let click = |pressed| egui::Event::PointerButton {
            pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
        };
        render(&mut app, vec![egui::Event::PointerMoved(pos), click(true)]);
        render(&mut app, vec![click(false)]);
        assert_eq!(app.prefs.as_ref().unwrap().section, "general");
        assert_eq!(app.settings.num("editorFontSize", 12.0), 19.0);
    }

    #[test]
    fn headless_autocrlf_names_the_system_value_while_the_global_one_is_unset() {
        // Git for Windows sets core.autocrlf=true in its system config, so "(not set)" alone read as off (#68).
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        app.open_prefs(Some("general"));
        let config = |pairs: &[(&str, &str)]| {
            Loaded::Ready(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<HashMap<String, String>>())
        };
        let texts = |app: &mut App| {
            let mut output = ctx.run_ui(egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000.0, 4000.0))),
                ..Default::default()
            }, |_| app.draw_prefs(&ctx));
            output.textures_delta.clear();
            output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            }).collect::<Vec<_>>()
        };
        let note = "so Git uses \"true\" from your system Git Config";
        app.prefs_data.config.insert("system|".into(), config(&[("core.autocrlf", "true")]));
        app.prefs_data.config.insert("global|".into(), config(&[("core.autocrlf", ""), ("core.longpaths", "")]));
        texts(&mut app);
        assert!(texts(&mut app).iter().any(|t| t.contains(note)), "with no global value, the row names the system value Git uses");
        app.prefs_data.config.insert("global|".into(), config(&[("core.autocrlf", "input"), ("core.longpaths", "")]));
        assert!(!texts(&mut app).iter().any(|t| t.contains("system Git Config")), "a global value overrides the system one");
        app.prefs_data.config.insert("global|".into(), Loaded::Loading);
        assert!(!texts(&mut app).iter().any(|t| t.contains("system Git Config")), "no claim while the global value is still loading");
        // Profiles loads the global scope with only its own keys; General must read core.autocrlf again.
        app.prefs_data.config.insert("global|".into(), config(&[("user.name", "Ada"), ("user.email", "ada@example.com")]));
        assert!(!texts(&mut app).iter().any(|t| t.contains("system Git Config")), "no claim before core.autocrlf is read");
        assert!(matches!(app.prefs_data.config.get("global|"), Some(Loaded::Loading)), "General reloads the global scope");
    }

    #[test]
    fn headless_copilot_preferences_show_sign_in_and_models() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, crate::app::StartOptions::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        app.choose_provider(&mut prefs, "copilot");
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.ai_section(ui, &mut prefs));
        output.textures_delta.clear();
        let painted: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        }).collect();
        assert!(painted.contains(&"Sign in with GitHub"));
        assert!(painted.contains(&"Fetch Models"));
        assert!(!painted.contains(&"Provider API Key"));
    }

    #[test]
    fn headless_ai_presets_follow_provider_changes() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        for provider in ["codex", "ollama", "openai", "custom", "claude_code", "lm_studio", "google", "llama_cpp", "anthropic", "copilot"] {
            app.choose_provider(&mut prefs, provider);
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.ai_section(ui, &mut prefs));
            output.textures_delta.clear();
            let painted: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text()),
                _ => None,
            }).collect();
            for item in [tr!("prefs-ai-endpoint"), tr!("prefs-ai-custom-url"), "Ollama", "LM Studio", "llama.cpp", tr!("prefs-ai-server-help")] {
                assert_eq!(painted.contains(&item), matches!(provider, "ollama" | "custom" | "lm_studio" | "llama_cpp"), "{provider} / {item}");
            }
        }
    }

    #[test]
    fn headless_ai_key_row_shows_whether_a_key_is_saved() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        app.choose_provider(&mut prefs, "custom");
        app.set_pref(&Target::Ai("endpoint".into()), json!("https://example.test/v1"));
        app.bind_ai_edits(&mut prefs, &app.ai_config());
        let name = app.ai_config().credential_name();
        let texts = |app: &mut App, prefs: &mut PrefsUi| {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.ai_section(ui, prefs));
            output.textures_delta.clear();
            output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            }).collect::<Vec<_>>()
        };
        let status = |present, persisted| SecretStatus { present, persisted };
        prefs.ai_key = Some((name.clone(), Loaded::Ready(status(true, true))));
        let saved = texts(&mut app, &mut prefs);
        assert!(saved.contains(&tr!("prefs-replace-key").to_owned()));
        assert!(saved.contains(&tr!("prefs-a-key-is-saved-in-the-system").to_owned()));
        assert!(saved.contains(&tr!("prefs-saved-key").to_owned()));
        assert!(!saved.contains(&tr!("prefs-save").to_owned()));
        prefs.ai_key = Some((name.clone(), Loaded::Ready(status(false, false))));
        let missing = texts(&mut app, &mut prefs);
        assert!(missing.contains(&tr!("prefs-save").to_owned()));
        assert!(missing.contains(&tr!("prefs-optional-key").to_owned()));
        assert!(!missing.contains(&tr!("prefs-replace-key").to_owned()));
        assert!(!missing.contains(&tr!("prefs-a-key-is-saved-in-the-system").to_owned()));
        prefs.ai_key = Some((name.clone(), Loaded::Ready(status(true, false))));
        let legacy = texts(&mut app, &mut prefs);
        assert!(legacy.contains(&tr!("prefs-save").to_owned()));
        assert!(!legacy.contains(&tr!("prefs-a-key-is-saved-in-the-system").to_owned()));
        prefs.ai_key = Some((name, Loaded::Failed("store unavailable".into())));
        let failed = texts(&mut app, &mut prefs);
        assert!(failed.contains(&tr!("prefs-check-again").to_owned()));
        assert!(failed.contains(&"store unavailable".to_owned()));
    }

    #[test]
    fn switching_endpoints_keeps_codex_and_saved_connections_independent() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        app.settings.set("ai", json!({
            "provider": "codex", "cliPath": "codex.exe", "cliConfigDir": "home",
            "defaultModel": "codex-model", "models": {"commit": "override"},
            "connections": {"ollama": {"endpoint": "http://example.test:11434/api", "defaultModel": "saved"}}
        }));
        let codex = serde_json::to_value(app.ai_config()).unwrap();
        assert_eq!(app.last_endpoint(), "custom");
        app.choose_provider(&mut prefs, "custom");
        let target = Target::Ai("endpoint".into());
        let id = format!("{target:?}");
        prefs.pending.insert(id.clone(), (target, Pending::Text));
        prefs.buffers.insert(id, "https://example.test/v1".into());
        prefs.buffers.insert("ai_key".into(), "unsaved".into());
        app.choose_provider(&mut prefs, "ollama");
        assert!(!prefs.buffers.contains_key("ai_key"));
        assert_eq!(app.ai_config().endpoint, "http://example.test:11434/api");
        assert_eq!(app.ai_config().default_model, "saved");
        app.choose_provider(&mut prefs, "lm_studio");
        assert!(app.ai_config().default_model.is_empty());
        app.set_pref(&Target::Ai("defaultModel".into()), json!("studio"));
        let disk = app.settings.value("ai").unwrap();
        assert_eq!(disk["provider"], "custom");
        assert_eq!(disk["endpoint"], "");
        assert_eq!(disk["connections"]["custom"]["endpoint"], "https://example.test/v1");
        assert_eq!(disk["connections"]["lm_studio"]["defaultModel"], "studio");
        let field = format!("{:?}", Target::Ai("endpoint".into()));
        prefs.buffers.insert(field.clone(), "old-url".into());
        app.choose_provider(&mut prefs, "llama_cpp");
        assert!(!prefs.buffers.contains_key(&field));
        assert!(app.ai_config().default_model.is_empty());
        app.choose_provider(&mut prefs, "codex");
        assert_eq!(serde_json::to_value(app.ai_config()).unwrap(), codex);
        assert_eq!(app.last_endpoint(), "llama_cpp");
        app.choose_provider(&mut prefs, "custom");
        assert_eq!(app.ai_config().endpoint, "https://example.test/v1");
        app.choose_provider(&mut prefs, "lm_studio");
        assert_eq!(app.ai_config().default_model, "studio");
    }

    #[test]
    fn legacy_provider_switch_cannot_erase_the_custom_connection() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        app.choose_provider(&mut prefs, "custom");
        app.set_pref(&Target::Ai("endpoint".into()), json!("https://custom.test/v1"));
        app.set_pref(&Target::Ai("defaultModel".into()), json!("custom-model"));
        let key = app.ai_config().credential_name();
        app.choose_provider(&mut prefs, "lm_studio");
        let mut raw = app.settings.get::<Value>("ai").unwrap();
        raw["connections"]["custom"] = json!({"endpoint":"","defaultModel":""});
        raw["provider"] = json!("codex");
        raw.as_object_mut().unwrap().remove("activePreset");
        app.settings.set("ai", raw);
        app.choose_provider(&mut prefs, "custom");
        assert_eq!(app.ai_config().endpoint, "https://custom.test/v1");
        assert_eq!(app.ai_config().default_model, "custom-model");
        assert_eq!(app.ai_config().credential_name(), key);
    }

    #[test]
    fn legacy_round_trip_keeps_the_active_preset_and_edited_url_binding() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        app.settings.set("ai", json!({"provider":"custom","endpoint":"https://first.test"}));
        app.set_pref(&Target::Ai("endpoint".into()), json!("https://second.test"));
        let key = app.ai_config().credential_name();
        assert_ne!(key, "custom-ai-key");
        let mut legacy = app.settings.get::<Value>("ai").unwrap();
        legacy["connections"]["custom"] = json!({"endpoint":"https://second.test"});
        legacy.as_object_mut().unwrap().remove("originalEndpointHash");
        app.settings.set("ai", legacy);
        assert_eq!(app.ai_config().credential_name(), key);
        app.choose_provider(&mut prefs, "lm_studio");
        let mut legacy = app.settings.get::<Value>("ai").unwrap();
        legacy["connections"]["custom"] = json!({"endpoint":"","defaultModel":""});
        legacy.as_object_mut().unwrap().remove("activePreset");
        app.settings.set("ai", legacy);
        assert_eq!(app.ai_config().provider, "lm_studio");
        app.choose_provider(&mut prefs, "codex");
        app.choose_provider(&mut prefs, "custom");
        assert_eq!(app.ai_config().endpoint, "https://second.test");
        assert_eq!(app.ai_config().credential_name(), key);
    }

    #[test]
    fn older_versions_can_edit_custom_without_overwriting_newer_presets() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        app.choose_provider(&mut prefs, "llama_cpp");
        app.set_pref(&Target::Ai("endpoint".into()), json!("http://localhost:8181"));
        let mut raw = app.settings.get::<Value>("ai").unwrap();
        assert_eq!(raw["provider"], "custom");
        assert_eq!(raw["endpoint"], "");
        raw["endpoint"] = json!("https://custom.example.test/v1");
        app.settings.set("ai", raw);
        assert_eq!(app.ai_config().provider, "custom");
        assert_eq!(app.ai_config().endpoint, "https://custom.example.test/v1");
        app.choose_provider(&mut prefs, "llama_cpp");
        assert_eq!(app.ai_config().endpoint, "http://localhost:8181");
    }

    #[test]
    fn saving_a_local_endpoint_on_navigation_keeps_the_key_draft() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        app.choose_provider(&mut prefs, "custom");
        let target = Target::Ai("endpoint".into());
        let id = format!("{target:?}");
        prefs.pending.insert(id.clone(), (target, Pending::Text));
        prefs.buffers.insert(id, "https://example.test/v1".into());
        prefs.buffers.insert("ai_key".into(), "unsaved".into());
        app.save_pending(&mut prefs);
        app.bind_ai_edits(&mut prefs, &app.ai_config());
        assert_eq!(prefs.buffers["ai_key"], "unsaved");
        assert_eq!(app.ai_config().endpoint, "https://example.test/v1");
        assert_ne!(app.ai_config().credential_name(), "custom-ai-key");
    }

    #[test]
    fn external_ai_switch_invalidates_pending_and_unedited_fields_before_save() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut prefs = PrefsUi::default();
        app.choose_provider(&mut prefs, "lm_studio");
        let target = Target::Ai("endpoint".into());
        let id = format!("{target:?}");
        prefs.pending.insert(id.clone(), (target, Pending::Text));
        prefs.buffers.insert(id, "old-url".into());
        prefs.buffers.insert("ai_key".into(), "unsaved".into());
        prefs.buffers.insert(format!("{:?}", Target::Ai("defaultModel".into())), "old-model".into());
        app.choose_provider(&mut PrefsUi::default(), "llama_cpp");
        app.save_pending(&mut prefs);
        assert!(prefs.buffers.is_empty());
        assert!(prefs.pending.is_empty());
        assert!(app.ai_config().endpoint.is_empty());
        assert_eq!(app.ai_config().provider, "llama_cpp");
    }

    #[test]
    fn headless_preference_fields_mask_only_credentials() {
        let ctx = egui::Context::default();
        let mut ordinary = String::from("ordinary value");
        let mut credential = String::from("fixture value");
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let font = FontId::proportional(text::BODY);
            field(ui, &mut ordinary, "", 220.0, TextVisibility::Visible, font.clone(), "ordinary");
            field(ui, &mut credential, "", 220.0, TextVisibility::Masked, font, "masked");
        });
        output.textures_delta.clear();
        let painted: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        }).collect();
        assert!(painted.contains(&ordinary.as_str()));
        assert!(!painted.contains(&credential.as_str()));
        let mask = "•".repeat(credential.chars().count());
        assert!(painted.contains(&mask.as_str()));
        assert_eq!(credential, "fixture value");
    }
}
    #[test]
    fn effective_values_fit_below_the_repository_preference_controls() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        app.prefs_data.config.insert("|/repo".into(), Loaded::Ready(HashMap::from([
            ("pull.autoStash".into(), "false".into()), ("rebase.autoStash".into(), "true".into()),
        ])));
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(500.0, 640.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.repo_section(ui, &mut PrefsUi::default(), "pull", "/repo"));
        output.textures_delta.clear();
        for label in ["Effective · Fast-forward if possible", "Effective · Disabled", "Effective · Enabled", "Git · pull.autoStash"] {
            let shape = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text),
                _ => None,
            }).unwrap_or_else(|| panic!("missing {label}"));
            assert!(shape.galley.size().y < 42.0, "{label} wrapped into a column");
            assert!(shape.pos.y + shape.galley.size().y < 550.0);
        }
    }
