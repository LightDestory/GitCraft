//! Every command GitCraft offers, in one place: the command palette lists them, the keyboard
//! handler runs them, and the Keyboard Shortcuts dialog changes their keys. Keys are saved as
//! text ("Ctrl+Shift+S"; Ctrl means ⌘ on a Mac for the defaults).

use super::widgets::Tip;
use super::App;
use std::collections::HashMap;
use super::icons::{self, Icon};
use super::repo::Selection;
use super::theme::{ACCENT, WARN, p};
use super::widgets::{self, Kind};
use craft_keymap::Chord;
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};
use gitcraft_core::actions::Action;
use crate::app::theme::text;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Repo,
    Navigation,
    Palette,
    Ui,
}

impl Group {
    pub fn title(self) -> &'static str {
        match self {
            Group::Repo => tr!("commands-repo-actions"),
            Group::Navigation => tr!("commands-navigation"),
            Group::Palette => tr!("commands-command-palette"),
            Group::Ui => tr!("commands-ui"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Picker {
    Root,
    OpenRepo,
    Checkout,
    BranchSource,
    BranchTarget,
    History,
    Blame,
    Theme,
    Profile,
    Workspace,
}

pub struct Command {
    pub id: &'static str,
    pub label: &'static str,
    pub group: Group,
    pub keys: &'static [&'static str],
    /// macOS keys when they differ from the defaults with Ctrl as ⌘.
    pub mac: Option<&'static [&'static str]>,
    pub keywords: &'static str,
    /// Needs an open repository.
    pub repo: bool,
    /// Also runs while typing in a text box.
    pub in_inputs: bool,
    pub picker: Option<Picker>,
}

const fn c(id: &'static str, label: &'static str, group: Group, keys: &'static [&'static str], repo: bool) -> Command {
    Command { id, label, group, keys, mac: None, keywords: "", repo, in_inputs: false, picker: None }
}

const fn inputs(mut cmd: Command) -> Command {
    cmd.in_inputs = true;
    cmd
}

const fn words(mut cmd: Command, keywords: &'static str) -> Command {
    cmd.keywords = keywords;
    cmd
}

const fn picker(mut cmd: Command, p: Picker) -> Command {
    cmd.picker = Some(p);
    cmd
}

const fn mac(mut cmd: Command, keys: &'static [&'static str]) -> Command {
    cmd.mac = Some(keys);
    cmd
}

use Group::{Navigation as N, Palette as P, Repo as R, Ui as U};

pub const COMMANDS: &[Command] = &[
    c("repo:fetch", msg!("commands-fetch-all"), R, &["Ctrl+L"], true),
    c("repo:pull", msg!("commands-pull"), R, &[], true),
    c("repo:push", msg!("commands-push"), R, &[], true),
    c("repo:createBranch", msg!("commands-create-branch"), R, &["Ctrl+B"], true),
    words(picker(c("repo:checkout", msg!("commands-checkout"), R, &[], true), Picker::Checkout), msg!("commands-switch-branch")),
    words(picker(c("repo:branchActions", msg!("commands-branch-actions"), R, &[], true), Picker::BranchSource), msg!("commands-merge-rebase-fast-forward-compare-branches")),
    c("repo:createTag", msg!("commands-create-tag"), R, &[], true),
    c("repo:stash", msg!("commands-stash"), R, &[], true),
    c("repo:stash-keep-index", msg!("commands-stash-and-keep-staged-changes"), R, &[], true),
    c("repo:stash-untracked", msg!("commands-stash-untracked-files-only"), R, &[], true),
    c("repo:pop", msg!("commands-pop-stash"), R, &[], true),
    c("repo:stageAll", msg!("commands-stage-all-changes"), R, &["Ctrl+Shift+S"], true),
    c("repo:unstageAll", msg!("commands-unstage-all-changes"), R, &["Ctrl+Shift+U"], true),
    words(c("repo:discardAll", msg!("commands-discard-all-changes"), R, &[], true), msg!("commands-reset-hard-all")),
    c("repo:undo", msg!("commands-undo"), R, &["Ctrl+Z"], true),
    c("repo:redo", msg!("commands-redo"), R, &["Ctrl+Y", "Ctrl+Shift+Z"], true),
    words(inputs(c("repo:focusCommit", msg!("commands-focus-commit-message"), R, &["Ctrl+Shift+M"], true)), msg!("commands-view-working-directory-changes-wip")),
    c("repo:searchCommits", msg!("commands-search-commits"), R, &["Ctrl+F"], true),
    c("repo:reviewCommitAi", msg!("commands-review-commit-ai-context"), R, &[], true),
    words(picker(c("repo:history", msg!("commands-history"), R, &["Ctrl+Shift+H"], true), Picker::History), msg!("commands-file-history")),
    picker(c("repo:blame", msg!("commands-blame"), R, &[], true), Picker::Blame),
    c("repo:openInEditor", msg!("commands-open-repo-in-vs-code"), R, &["Ctrl+Shift+E"], true),
    words(c("repo:terminal", msg!("commands-open-external-terminal"), R, &["Alt+T"], true), msg!("commands-command-line-console")),
    words(c("repo:fileManager", msg!("commands-open-in-file-manager"), R, &["Alt+O"], true), msg!("commands-folder-explorer-finder")),
    c("repo:externalDiff", msg!("commands-open-in-external-diff-merge-tool"), R, &["Ctrl+D"], true),
    c("repo:gitflow", msg!("commands-configure-gitflow"), R, &[], true),
    words(c("repo:lfs", msg!("commands-initialize-lfs-on-this-repo"), R, &[], true), msg!("commands-configure-lfs")),
    words(c("repo:lfs-cache", msg!("commands-review-git-lfs-cache-cleanup"), R, &[], true), msg!("commands-prune-lfs-storage")),
    words(c("repo:signing", msg!("commands-configure-commit-signing"), R, &[], false), msg!("commands-gpg-ssh-accounts-identity")),
    c("repo:addRemote", msg!("commands-add-remote"), R, &[], true),
    c("repo:setUpstream", msg!("commands-set-upstream"), R, &[], true),
    c("repo:addWorktree", msg!("commands-add-a-new-worktree"), R, &[], true),
    c("repo:addSubmodule", msg!("commands-add-submodule"), R, &[], true),
    c("repo:rangeDiff", msg!("commands-compare-commit-ranges"), R, &[], true),
    c("repo:maintenance", msg!("commands-repository-maintenance"), R, &[], true),
    c("repo:goToHead", msg!("commands-go-to-head"), R, &["Ctrl+Alt+Home"], true),
    // In text fields too, so it works from the file editor; ⌘G finds the next match on macOS.
    mac(inputs(c("repo:goToLine", msg!("commands-go-to-line"), R, &["Ctrl+G"], true)), &["Ctrl+G"]),
    // In text fields too: the file editors are text fields.
    inputs(c("repo:nextChange", msg!("commands-next-change"), R, &["F7"], true)),
    inputs(c("repo:previousChange", msg!("commands-previous-change"), R, &["Shift+F7"], true)),
    c("repo:fetchHistory", msg!("commands-fetch-more-repository-history"), R, &[], true),
    c("repo:reflog", msg!("commands-recover-commits-from-reflog"), R, &[], true),
    c("repo:cleanup", msg!("commands-clean-up-local-branches"), R, &[], true),
    words(c("ui:integrations", msg!("commands-integrations"), U, &[], false), msg!("commands-github-gitlab-bitbucket-azure-jira-trello")),
    c("repo:sparse", msg!("commands-sparse-checkout"), R, &[], true),
    inputs(c("nav:newTab", msg!("commands-new-tab"), N, &["Ctrl+T"], false)),
    inputs(c("nav:closeTab", msg!("commands-close-tab"), N, &["Ctrl+W"], false)),
    inputs(c("nav:reopenTab", msg!("commands-reopen-closed-tab"), N, &["Ctrl+Shift+T"], false)),
    inputs(c("nav:tabsList", msg!("commands-open-tabs-list"), N, &["Ctrl+Shift+A"], false)),
    mac(inputs(c("nav:nextTab", msg!("commands-jump-to-the-next-open-tab"), N, &["Ctrl+Tab"], false)), &["Ctrl+Tab", "Meta+Shift+]"]),
    mac(inputs(c("nav:prevTab", msg!("commands-jump-to-the-previous-open-tab"), N, &["Ctrl+Shift+Tab"], false)), &["Ctrl+Shift+Tab", "Meta+Shift+["]),
    words(inputs(c("nav:moveTabLeft", msg!("commands-move-tab-left"), N, &["Ctrl+Shift+PageUp"], false)), msg!("commands-reorder-rearrange")),
    words(inputs(c("nav:moveTabRight", msg!("commands-move-tab-right"), N, &["Ctrl+Shift+PageDown"], false)), msg!("commands-reorder-rearrange")),
    inputs(c("nav:tab1", msg!("commands-select-tab-1"), N, &["Ctrl+1"], false)),
    inputs(c("nav:tab2", msg!("commands-select-tab-2"), N, &["Ctrl+2"], false)),
    inputs(c("nav:tab3", msg!("commands-select-tab-3"), N, &["Ctrl+3"], false)),
    inputs(c("nav:tab4", msg!("commands-select-tab-4"), N, &["Ctrl+4"], false)),
    inputs(c("nav:tab5", msg!("commands-select-tab-5"), N, &["Ctrl+5"], false)),
    inputs(c("nav:tab6", msg!("commands-select-tab-6"), N, &["Ctrl+6"], false)),
    inputs(c("nav:tab7", msg!("commands-select-tab-7"), N, &["Ctrl+7"], false)),
    inputs(c("nav:tab8", msg!("commands-select-tab-8"), N, &["Ctrl+8"], false)),
    inputs(c("nav:tab9", msg!("commands-select-tab-9"), N, &["Ctrl+9"], false)),
    c("nav:openRepo", msg!("commands-open-repo"), N, &["Ctrl+O"], false),
    picker(c("nav:openRepoPalette", msg!("commands-search-for-a-repository-to-open"), N, &["Ctrl+Shift+O"], false), Picker::OpenRepo),
    c("nav:clone", msg!("commands-clone-repo"), N, &["Ctrl+N"], false),
    words(c("nav:init", msg!("commands-init-repo"), N, &["Ctrl+I"], false), msg!("commands-initialize-create")),
    picker(c("nav:workspaces", msg!("commands-open-workspaces"), N, &[], false), Picker::Workspace),
    words(c("nav:workspaceManager", msg!("commands-manage-workspaces"), N, &[], false), msg!("commands-workspace-group-repositories-create-delete-expor")),
    words(c("nav:repoManagement", msg!("commands-open-repo-management"), N, &["Ctrl+Alt+O"], false), msg!("commands-repositories-favorites-recent-fetch-all-pull")),
    c("nav:favorite1", msg!("commands-open-favorite-repo-1"), N, &[], false),
    c("nav:favorite2", msg!("commands-open-favorite-repo-2"), N, &[], false),
    c("nav:favorite3", msg!("commands-open-favorite-repo-3"), N, &[], false),
    c("nav:favorite4", msg!("commands-open-favorite-repo-4"), N, &[], false),
    c("nav:favorite5", msg!("commands-open-favorite-repo-5"), N, &[], false),
    c("nav:favorite6", msg!("commands-open-favorite-repo-6"), N, &[], false),
    c("nav:favorite7", msg!("commands-open-favorite-repo-7"), N, &[], false),
    c("nav:favorite8", msg!("commands-open-favorite-repo-8"), N, &[], false),
    c("nav:favorite9", msg!("commands-open-favorite-repo-9"), N, &[], false),
    inputs(c("palette:toggle", msg!("commands-toggle-command-palette"), P, &["Ctrl+Shift+P"], false)),
    c("ui:leftPanel", msg!("commands-toggle-left-panel"), U, &["Ctrl+J"], false),
    c("ui:detailPanel", msg!("commands-toggle-commit-details-panel"), U, &["Ctrl+K"], false),
    mac(words(inputs(c("ui:terminalPanel", msg!("commands-toggle-terminal-panel"), U, &["Ctrl+`"], false)), msg!("commands-in-app-terminal-command-line-console")), &["Ctrl+`"]),
    mac(inputs(c("term:new", msg!("commands-new-terminal-tab"), U, &["Ctrl+Shift+N"], false)), &["Meta+Alt+N"]),
    mac(inputs(c("term:close", msg!("commands-close-terminal-tab"), U, &["Ctrl+Shift+W"], false)), &["Meta+Alt+W"]),
    mac(inputs(c("term:next", msg!("commands-next-terminal-tab"), U, &["Ctrl+PageDown"], false)), &["Meta+Alt+ArrowRight"]),
    mac(inputs(c("term:prev", msg!("commands-previous-terminal-tab"), U, &["Ctrl+PageUp"], false)), &["Meta+Alt+ArrowLeft"]),
    mac(inputs(c("term:tab1", msg!("commands-select-terminal-tab-1"), U, &["Ctrl+Shift+1"], false)), &["Meta+Alt+1"]),
    mac(inputs(c("term:tab2", msg!("commands-select-terminal-tab-2"), U, &["Ctrl+Shift+2"], false)), &["Meta+Alt+2"]),
    mac(inputs(c("term:tab3", msg!("commands-select-terminal-tab-3"), U, &["Ctrl+Shift+3"], false)), &["Meta+Alt+3"]),
    mac(inputs(c("term:tab4", msg!("commands-select-terminal-tab-4"), U, &["Ctrl+Shift+4"], false)), &["Meta+Alt+4"]),
    mac(inputs(c("term:tab5", msg!("commands-select-terminal-tab-5"), U, &["Ctrl+Shift+5"], false)), &["Meta+Alt+5"]),
    mac(inputs(c("term:tab6", msg!("commands-select-terminal-tab-6"), U, &["Ctrl+Shift+6"], false)), &["Meta+Alt+6"]),
    mac(inputs(c("term:tab7", msg!("commands-select-terminal-tab-7"), U, &["Ctrl+Shift+7"], false)), &["Meta+Alt+7"]),
    mac(inputs(c("term:tab8", msg!("commands-select-terminal-tab-8"), U, &["Ctrl+Shift+8"], false)), &["Meta+Alt+8"]),
    mac(inputs(c("term:tab9", msg!("commands-select-terminal-tab-9"), U, &["Ctrl+Shift+9"], false)), &["Meta+Alt+9"]),
    inputs(c("ui:zoomIn", msg!("commands-increase-zoom"), U, &["Ctrl+="], false)),
    inputs(c("ui:zoomOut", msg!("commands-decrease-zoom"), U, &["Ctrl+-"], false)),
    inputs(c("ui:zoomReset", msg!("commands-reset-zoom"), U, &["Ctrl+0"], false)),
    c("ui:toolbarLabels", msg!("commands-toggle-toolbar-labels"), U, &[], false),
    c("ui:menusInTitleBar", msg!("commands-toggle-menus-in-title-bar"), U, &[], false),
    picker(c("ui:theme", msg!("commands-switch-theme"), U, &[], false), Picker::Theme),
    picker(c("ui:profile", msg!("commands-switch-to-profile"), U, &[], false), Picker::Profile),
    c("ui:shortcuts", msg!("commands-keyboard-shortcuts"), U, &["Ctrl+/"], false),
    words(c("ui:settings", msg!("commands-settings"), U, &["Ctrl+,"], false), msg!("commands-preferences-options")),
    words(c("ui:activityLog", msg!("commands-activity-log"), U, &[], false), msg!("commands-logs")),
    inputs(c("ui:filterLeft", msg!("commands-filter-the-left-panel"), U, &["Ctrl+Alt+F"], false)),
    inputs(c("ui:fullscreen", msg!("commands-toggle-full-screen"), U, &["F11"], false)),
];

/// What the palette searches besides a command's name: its group and keywords, and in another
/// language also its English name and keywords, as English guides and habits call it.
fn search_words(cmd: &Command) -> String {
    let mut words = format!("{} {}", cmd.group.title(), gitcraft_l10n::text(cmd.keywords));
    if gitcraft_l10n::language() != gitcraft_l10n::Language::English {
        words = format!("{words} {} {}", gitcraft_l10n::english(cmd.label), gitcraft_l10n::english(cmd.keywords));
    }
    words
}

pub fn command(id: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.id == id)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShortcutScope {
    Global,
    Repository,
    Terminal,
}

impl ShortcutScope {
    fn label(self) -> &'static str {
        match self {
            Self::Global => tr!("commands-global"),
            Self::Repository => tr!("commands-repository"),
            Self::Terminal => tr!("commands-terminal"),
        }
    }
}

fn shortcut_scope(cmd: &Command) -> ShortcutScope {
    if cmd.id.starts_with("term:") {
        ShortcutScope::Terminal
    } else if cmd.repo {
        ShortcutScope::Repository
    } else {
        ShortcutScope::Global
    }
}

fn default_bindings(cmd: &Command) -> Vec<String> {
    if cfg!(target_os = "macos") {
        if let Some(mac) = cmd.mac {
            return mac.iter().map(|key| key.to_string()).collect();
        }
        return cmd.keys.iter().map(|key| key.replacen("Ctrl+", "Meta+", 1)).collect();
    }
    cmd.keys.iter().map(|key| key.to_string()).collect()
}

/// A shortcut needs Ctrl, ⌘ or Alt, or is an F key, alone or with Shift (Shift+F7).
pub fn is_shortcut(combo: &str) -> bool {
    let key = combo.strip_prefix("Shift+").unwrap_or(combo);
    combo.starts_with("Ctrl+") || combo.starts_with("Meta+") || combo.starts_with("Alt+") || (key.starts_with('F') && key[1..].parse::<u8>().is_ok())
}

/// "⌘" or "Win" for Meta.
pub fn label(key: &str) -> String {
    key.split('+').map(|part| if part == "Meta" { if cfg!(target_os = "macos") { "⌘" } else { "Win" } } else { part }).collect::<Vec<_>>().join("+")
}

/// The key combination of a key press, in the saved form ("Ctrl+Shift+S").
fn is_modifier_key(key: egui::Key) -> bool {
    use egui::Key::*;
    matches!(key, ShiftLeft | ShiftRight | ControlLeft | ControlRight | AltLeft | AltRight | SuperLeft | SuperRight)
}

pub fn combo_of(key: egui::Key, mods: egui::Modifiers) -> Option<String> {
    if is_modifier_key(key) { return None; }
    let name = match key {
        egui::Key::Escape => "Esc".to_owned(),
        egui::Key::Space => "Space".to_owned(),
        egui::Key::Plus | egui::Key::Equals => "=".to_owned(),
        egui::Key::Minus => "-".to_owned(),
        egui::Key::Backtick => "`".to_owned(),
        egui::Key::OpenBracket => "[".to_owned(),
        egui::Key::CloseBracket => "]".to_owned(),
        // Arrows by name ("ArrowRight"), the form shortcut strings are parsed from.
        egui::Key::ArrowLeft | egui::Key::ArrowRight | egui::Key::ArrowUp | egui::Key::ArrowDown => key.name().to_owned(),
        egui::Key::Num0 | egui::Key::Num1 | egui::Key::Num2 | egui::Key::Num3 | egui::Key::Num4 | egui::Key::Num5 | egui::Key::Num6 | egui::Key::Num7 | egui::Key::Num8 | egui::Key::Num9 => key.name().trim_start_matches("Num").to_owned(),
        other => {
            let n = other.symbol_or_name().to_owned();
            if n.chars().count() == 1 { n.to_uppercase() } else { n }
        }
    };
    // "+" is Shift+= on many layouts and its own key on others: both are the "=" key.
    let mods = if key == egui::Key::Plus { egui::Modifiers { shift: false, ..mods } } else { mods };
    let mut parts = Vec::new();
    if mods.ctrl {
        parts.push("Ctrl".to_owned());
    }
    if mods.mac_cmd {
        parts.push("Meta".to_owned());
    }
    if mods.alt {
        parts.push("Alt".to_owned());
    }
    if mods.shift {
        parts.push("Shift".to_owned());
    }
    parts.push(name);
    Some(parts.join("+"))
}

fn shortcut_key(key: egui::Key, physical_key: Option<egui::Key>, mods: egui::Modifiers) -> egui::Key {
    use egui::Key::*;
    // The number row may arrive as punctuation with Shift or Option held.
    if (mods.ctrl || mods.mac_cmd) && (mods.shift || mods.alt)
        && let Some(digit @ (Num0 | Num1 | Num2 | Num3 | Num4 | Num5 | Num6 | Num7 | Num8 | Num9)) = physical_key
        && !matches!(key, Num0 | Num1 | Num2 | Num3 | Num4 | Num5 | Num6 | Num7 | Num8 | Num9)
    {
        return digit;
    }
    key
}

/// A saved key text as a chord craft-keymap matches.
pub fn chord(text: &str) -> Option<Chord> {
    let text = text.replace("Esc", "Escape").replace("Escapeape", "Escape");
    Chord::parse(&text).ok()
}

impl App {
    /// A command's keys, primary first: the user's choice, or the defaults.
    pub(crate) fn bindings(&self, cmd: &Command) -> Vec<String> {
        let custom: std::collections::HashMap<String, String> = self.settings.get("keybindings").unwrap_or_default();
        if let Some(k) = custom.get(cmd.id) {
            return if k.is_empty() { Vec::new() } else { vec![k.clone()] };
        }
        default_bindings(cmd)
    }

    pub(crate) fn keys_of(&self, id: &str) -> Option<String> {
        command(id).and_then(|c| self.bindings(c).into_iter().next())
    }

    /// Run a command by its id.
    pub(crate) fn run_command(&mut self, id: &str) {
        let Some(cmd) = command(id) else { return self.run(&self.ctx.clone(), id) };
        let tab = self.active;
        let repo_tab = self.active_tab().and_then(|t| t.path()).is_some();
        if cmd.repo && !repo_tab {
            return self.toast(false, tr!("commands-open-a-repository-first"));
        }
        if let Some(p) = cmd.picker {
            return self.open_palette(p);
        }
        let ctx = self.ctx.clone();
        let head_branch = self.repo(tab).and_then(|r| r.view.as_ref()).and_then(|v| v.data.head_branch.clone());
        match id {
            "repo:fetch" => self.act(tab, Action::Fetch),
            "repo:pull" => {
                let mode = self.repo(tab).map(|r| self.pull_mode(&r.path)).unwrap_or_else(|| "ff".into());
                let mode = if mode == "fetch" { "ff".into() } else { mode };
                self.act(tab, Action::Pull { mode, autostash: None })
            }
            "repo:push" => self.act(tab, Action::Push { force: false, lease: None, review: None }),
            "repo:createBranch" => self.prompt_branch(tab, None, true),
            "repo:createTag" => self.prompt_tag(tab, None, false, String::new()),
            "repo:stash" => self.prompt_stash(tab, "stash"),
            "repo:stash-keep-index" => self.prompt_stash(tab, "keep"),
            "repo:stash-untracked" => self.prompt_stash(tab, "untracked"),
            "repo:pop" => self.act(tab, Action::StashPop { index: 0, expected: None, without_index: false }),
            "repo:stageAll" => self.act_quiet(tab, Action::StageAll, true),
            "repo:unstageAll" => self.act_quiet(tab, Action::UnstageAll, true),
            "repo:discardAll" => self.confirm_discard_all(tab),
            "repo:undo" => self.act(tab, Action::Undo),
            "repo:redo" => self.act(tab, Action::Redo),
            "repo:focusCommit" => self.focus_commit_summary(tab),
            "repo:searchCommits" => self.open_search(tab),
            "repo:reviewCommitAi" => self.preview_commit_ai_context(tab),
            "repo:goToHead" => {
                if let Some(r) = self.repo_mut(tab)
                    && let Some(view) = &r.view
                    && !view.data.head_sha.is_empty()
                {
                    r.ui.select(super::repo::Selection::Commit(view.data.head_sha.clone()));
                    r.ui.reveal_more = r.ui.history_filter.is_none();
                    r.ui.reveal_center = true;
                }
            }
            "repo:goToLine" => self.open_go_to_line(tab),
            "repo:nextChange" => self.request_change(tab, true),
            "repo:previousChange" => self.request_change(tab, false),
            "repo:openInEditor" => self.open_in_editor(tab, None),
            "repo:terminal" => self.open_terminal(tab),
            "repo:fileManager" => self.run(&ctx, "repo.file_manager"),
            "repo:externalDiff" => {
                let Some(r) = self.repo(tab) else { return };
                if let Some(file) = r.ui.conflict.clone() {
                    let tool = self.settings.string("mergeTool", "");
                    return self.act(tab, Action::ExternalMerge { file, tool });
                }
                match r.ui.diff.clone() {
                    None => self.toast(false, tr!("commands-open-a-files-changes-first")),
                    Some(d) if matches!(d.source, gitcraft_core::git::DiffSource::Staged | gitcraft_core::git::DiffSource::Unstaged) => {
                        let tool = self.settings.string("diffTool", "");
                        self.act(tab, Action::ExternalDiff { file: d.file, staged: d.source == gitcraft_core::git::DiffSource::Staged, tool })
                    }
                    Some(_) => self.toast(false, tr!("commands-external-comparison-of-saved-commits-ranges")),
                }
            }
            "repo:gitflow" => self.init_gitflow(tab),
            "repo:lfs" => self.act(tab, Action::LfsInstall),
            "repo:lfs-cache" => self.review_lfs_cache(tab),
            "repo:signing" => self.open_prefs(Some("gpg")),
            "repo:addRemote" => self.add_remote(tab),
            "repo:setUpstream" => {
                if let Some(b) = head_branch {
                    self.prompt_upstream_for(tab, &b)
                }
            }
            "repo:addWorktree" => self.add_worktree(tab, None),
            "repo:addSubmodule" => self.add_submodule(tab),
            "repo:rangeDiff" => self.compare_ranges(tab),
            "repo:maintenance" => self.repository_maintenance(tab),
            "repo:fetchHistory" => self.fetch_more_history(tab),
            "repo:reflog" => self.reflog_dialog(tab),
            "repo:cleanup" => self.cleanup_dialog(tab),
            "ui:integrations" => self.open_prefs(Some("integrations")),
            "repo:sparse" => self.sparse_dialog(tab),
            "nav:newTab" => self.new_tab(),
            "nav:closeTab" => self.close_tab(self.active),
            "nav:reopenTab" => self.reopen_tab(),
            "nav:tabsList" => {
                if self.dialog.is_none() {
                    egui::Popup::toggle_id(&self.ctx, super::tabs::tabs_list_id());
                }
            }
            "nav:nextTab" => self.cycle_tab(1),
            "nav:prevTab" => self.cycle_tab(-1),
            "nav:moveTabLeft" => self.shift_tab(self.active, -1),
            "nav:moveTabRight" => self.shift_tab(self.active, 1),
            "nav:openRepo" => self.open_repo_dialog(),
            "nav:clone" => self.clone_dialog(""),
            "nav:init" => self.init_dialog(),
            "nav:repoManagement" => self.repo_management(),
            "nav:workspaceManager" => self.open_workspaces_tab(),
            "palette:toggle" => {
                if self.palette.is_some() {
                    self.palette = None;
                } else {
                    self.open_palette(Picker::Root);
                }
            }
            "ui:leftPanel" => self.settings.toggle("showLeft", true),
            "ui:detailPanel" => self.settings.toggle("showRight", true),
            "ui:terminalPanel" => self.settings.toggle("showTerminal", false),
            "term:new" | "term:close" | "term:next" | "term:prev" => self.terminal_command(id),
            t if t.starts_with("term:tab") => self.terminal_command(id),
            "ui:zoomIn" => self.step_zoom(&ctx, true),
            "ui:zoomOut" => self.step_zoom(&ctx, false),
            "ui:zoomReset" => self.set_zoom(&ctx, 1.0),
            "ui:toolbarLabels" => self.settings.toggle("toolbarLabels", true),
            "ui:menusInTitleBar" => self.settings.toggle("menusInTitleBar", true),
            "ui:shortcuts" => self.shortcuts_dialog(),
            "ui:settings" => self.open_prefs(None),
            "ui:activityLog" => self.log_dialog(),
            "ui:filterLeft" => self.focus_left_filter.set(true),
            "ui:fullscreen" => {
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
            }
            other => {
                if let Some(n) = other.strip_prefix("nav:tab").and_then(|n| n.parse::<usize>().ok()) {
                    let shown: Vec<u64> = self.tabs.iter().filter(|t| t.kind != super::TabKind::Launchpad).map(|t| t.id).collect();
                    if let Some(id) = shown.get(n - 1) {
                        self.activate(*id);
                    }
                } else if let Some(n) = other.strip_prefix("nav:favorite").and_then(|n| n.parse::<usize>().ok()) {
                    let favorites: Vec<String> = self.settings.get("favorites").unwrap_or_default();
                    match favorites.get(n - 1) {
                        Some(path) => self.open_repo(&path.clone()),
                        None => self.toast(false, tr!("commands-there-is-no-favorite-repository", number = n)),
                    }
                }
            }
        }
    }

    pub(crate) fn cycle_tab(&mut self, dir: isize) {
        if self.tabs.is_empty() {
            return;
        }
        let i = self.tabs.iter().position(|t| t.id == self.active).unwrap_or(0) as isize;
        let n = self.tabs.len() as isize;
        let next = self.tabs[((i + dir) % n + n) as usize % n as usize].id;
        self.activate(next);
    }

    /// Run the command whose key was pressed. Text fields keep their own keys, a dialog keeps
    /// the repository behind it unchanged.
    pub(super) fn dispatch_keys(&mut self, ctx: &egui::Context) {
        if craft_menu::bar::leave_for_shortcut(ctx) || craft_menu::bar::is_open(ctx) || craft_menu::bar::is_focused(ctx) || self.recording.is_some() {
            return;
        }
        let typing = ctx.egui_wants_keyboard_input();
        let pressed: Vec<_> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key { key, physical_key, pressed: true, modifiers, repeat: false } => Some((*key, *physical_key, *modifiers)),
                    _ => None,
                })
                .collect()
        });
        for (key, physical_key, mods) in pressed {
            if self.file_editor_shortcut(ctx, key, mods) {
                continue;
            }
            if key == egui::Key::H && mods.matches_exact(egui::Modifiers::COMMAND)
                && self.dialog.is_none() && self.open_file_find(true)
            {
                ctx.input_mut(|input| input.consume_key(mods, key));
                continue;
            }
            let find = |key| {
                let combo = combo_of(key, mods).filter(|c| is_shortcut(c))?.to_uppercase();
                COMMANDS.iter().find(|c| self.bindings(c).iter().any(|b| b.to_uppercase() == combo))
            };
            let shortcut = shortcut_key(key, physical_key, mods);
            let Some(cmd) = find(key).or_else(|| if shortcut != key { find(shortcut) } else { None }) else { continue };
            if typing && !cmd.in_inputs && !(cmd.id == "repo:searchCommits" && self.editor_focused(ctx)) {
                continue;
            }
            // A dialog keeps the repository behind it, and the tab it belongs to, as they are.
            if self.dialog.is_some() && (cmd.repo || cmd.id == "nav:closeTab") {
                continue;
            }
            ctx.input_mut(|i| i.consume_key(mods, key));
            if cmd.id == "repo:searchCommits" && self.open_file_find(false) {
                continue;
            }
            self.run_command(cmd.id);
        }
    }

    pub(crate) fn open_palette(&mut self, mode: Picker) {
        let tab = self.active;
        self.palette_request += 1;
        let request = self.palette_request;
        self.palette_files = None;
        let mut tracked_requested = false;
        if matches!(mode, Picker::History | Picker::Blame)
            && let Some(path) = self.repo(tab).map(|r| r.path.clone())
        {
            tracked_requested = true;
            self.spawn(move || super::Msg::Tracked { request, result: gitcraft_core::files::tracked_files(std::path::Path::new(&path)) });
        }
        self.palette = Some(Palette { mode, query: String::new(), selected: 0, focus: true, tab, request, enter: false, tracked_requested, pair_source: None });
    }

    pub(super) fn branch_target_picker(&mut self, tab: u64, source: String) {
        self.open_palette(Picker::BranchTarget);
        if let Some(palette) = self.palette.as_mut() {
            palette.tab = tab;
            palette.pair_source = Some(source);
        }
    }

    /// The tracked files for the file picker; a list for an earlier picker is dropped.
    pub(super) fn tracked_loaded(&mut self, request: u64, result: Result<Vec<String>, String>) {
        if self.palette.as_ref().is_none_or(|p| p.request != request) {
            return;
        }
        match result {
            Ok(files) => self.palette_files = Some(files),
            Err(e) => {
                self.palette_files = Some(Vec::new());
                if self.palette.as_ref().is_some_and(|p| p.mode != Picker::Root) {
                    self.toast(false, e);
                }
            }
        }
        if let Some(p) = self.palette.as_mut() {
            p.selected = 0;
        }
    }

    /// The command palette and its pickers, over the window near the top.
    pub(super) fn draw_palette(&mut self, ctx: &egui::Context) {
        let Some(mut pal) = self.palette.take() else { return };
        let c = p();
        // The tab the palette was opened over.
        let tab = pal.tab;
        let path = self.active_tab().and_then(|t| t.path().map(str::to_owned));
        // (key, label, hint, shortcut, action)
        let mut items: Vec<(String, String, String, String, PaletteAction)> = Vec::new();
        match pal.mode {
            Picker::Root => {
                let ai_on = self.ai_on();
                for cmd in COMMANDS.iter().filter(|c| (!c.repo || path.is_some()) && (ai_on || c.id != "repo:reviewCommitAi")) {
                    let hint = search_words(cmd);
                    let action = match cmd.picker {
                        Some(p) => PaletteAction::Picker(p),
                        None => PaletteAction::Command(cmd.id),
                    };
                    let label = self.command_label(cmd);
                    items.push((cmd.id.to_owned(), label, hint, self.keys_of(cmd.id).map(|k| label_of(&k)).unwrap_or_default(), action));
                }
                // Every other editor found on this computer.
                if path.is_some() {
                    let preferred = self.settings.string("externalEditor", "vscode");
                    for tool in installed_editors().iter().copied().filter(|t| *t != preferred) {
                        let name = super::external_tools::editor_name(tool);
                        items.push((format!("open-in:{tool}"), tr!("commands-open-repo-in", name = name), tr!("commands-editor-ide", group = Group::Repo.title()), String::new(), PaletteAction::OpenIn(tool)));
                    }
                }
            }
            Picker::OpenRepo => {
                let mut all: Vec<String> = self.tabs.iter().filter_map(|t| t.path().map(str::to_owned)).collect();
                for r in self.settings.recents() {
                    if !all.contains(&r) {
                        all.push(r);
                    }
                }
                for p in all {
                    items.push((p.clone(), super::folder_name(&p), p.clone(), String::new(), PaletteAction::Open(p)));
                }
            }
            Picker::Checkout => {
                if let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) {
                    for r in v.data.refs.iter().filter(|r| r.kind != gitcraft_core::git::RefKind::Tag && !(r.kind == gitcraft_core::git::RefKind::Local && Some(&r.name) == v.data.head_branch.as_ref())) {
                        let remote = r.kind == gitcraft_core::git::RefKind::Remote;
                        items.push((r.full.clone(), r.name.clone(), if remote { tr!("commands-remote-branch").into() } else { tr!("commands-local-branch").into() }, String::new(), PaletteAction::Checkout(r.name.clone(), remote)));
                    }
                }
            }
            Picker::BranchSource | Picker::BranchTarget => {
                use gitcraft_core::git::RefKind;
                if let Some(v) = self.repo(tab).and_then(|r| r.view.as_ref()) {
                    let source = pal.pair_source.as_ref().and_then(|full| v.data.refs.iter().find(|reference| &reference.full == full));
                    for reference in &v.data.refs {
                        if !v.data.points_to_commit(reference) { continue; }
                        let action = match (pal.mode, source) {
                            (Picker::BranchSource, _) if reference.kind != RefKind::Tag => PaletteAction::BranchSource(reference.full.clone()),
                            (Picker::BranchTarget, Some(source)) if reference.full != source.full
                                && (source.kind == RefKind::Local || reference.kind == RefKind::Local) =>
                            {
                                PaletteAction::BranchPair(source.full.clone(), reference.full.clone())
                            }
                            _ => continue,
                        };
                        let hint = match reference.kind {
                            RefKind::Local => tr!("commands-local-branch"),
                            RefKind::Remote => tr!("commands-remote-branch"),
                            RefKind::Tag => tr!("commands-tag"),
                        };
                        items.push((reference.full.clone(), reference.name.clone(), hint.into(), String::new(), action));
                    }
                }
            }
            Picker::History | Picker::Blame => {
                for f in self.palette_files.iter().flatten() {
                    let name = f.rsplit('/').next().unwrap_or(f).to_owned();
                    items.push((f.clone(), name, f.clone(), String::new(), PaletteAction::History(f.clone(), pal.mode == Picker::Blame)));
                }
            }
            Picker::Theme => {
                let current = self.settings.theme();
                for t in super::theme::Theme::ALL {
                    items.push((t.id().into(), t.label().into(), if current == t.id() { tr!("commands-current-choice").into() } else { String::new() }, String::new(), PaletteAction::Theme(t.id())));
                }
            }
            Picker::Profile => {
                let active = self.settings.active_profile_index();
                for (i, name) in self.settings.profile_names().into_iter().enumerate() {
                    items.push((format!("p{i}"), name, if i == active { tr!("commands-current-choice").into() } else { String::new() }, String::new(), PaletteAction::Profile(i)));
                }
            }
            Picker::Workspace => {
                let ws: Vec<serde_json::Value> = self.settings.get("workspaces").unwrap_or_default();
                for (i, w) in ws.iter().enumerate() {
                    let name = w["name"].as_str().unwrap_or(tr!("commands-workspace")).to_owned();
                    let n = w["repos"].as_array().map_or(0, Vec::len);
                    items.push((format!("w{i}"), name, tr!("commands-workspace-repositories", count = n), String::new(), PaletteAction::Workspace(i)));
                }
            }
        }
        let q = pal.query.clone();
        let mut scored: Vec<(i64, usize)> = items.iter().enumerate().map(|(i, it)| {
            let score = if pal.mode == Picker::Root && q.trim().eq_ignore_ascii_case("terminal") && it.0 == "ui:terminalPanel" {
                10_000
            } else {
                (fuzzy(&q, &it.1) * 2).max(fuzzy(&q, &it.2))
            };
            (score, i)
        }).filter(|(score, _)| *score > 0).collect();
        let mut fallback = false;
        if pal.mode == Picker::Root && scored.is_empty() && !q.trim().is_empty()
            && let Some(repo) = self.repo(tab)
            && let Some(view) = &repo.view
        {
            fallback = true;
            let query = q.trim().to_lowercase();
            for reference in view.data.refs.iter().filter(|r| view.data.points_to_commit(r) && r.name.to_lowercase().contains(&query)) {
                use gitcraft_core::git::RefKind;
                let (group, action, priority) = match reference.kind {
                    RefKind::Tag => ("", PaletteAction::Reveal(reference.sha.clone()), 4_000),
                    RefKind::Local => (tr!("commands-local"), PaletteAction::Checkout(reference.name.clone(), false), 6_000),
                    RefKind::Remote => (tr!("commands-remote"), PaletteAction::Checkout(reference.name.clone(), true), 6_000),
                };
                scored.push((priority + fuzzy(&q, &reference.name), items.len()));
                items.push((reference.full.clone(), reference.name.clone(), group.into(), String::new(), action));
            }
            if !pal.tracked_requested {
                pal.tracked_requested = true;
                let (path, request) = (repo.path.clone(), pal.request);
                self.spawn(move || super::Msg::Tracked { request, result: gitcraft_core::files::tracked_files(std::path::Path::new(&path)) });
            }
            for file in self.palette_files.iter().flatten().filter(|file| file.to_lowercase().contains(&query)) {
                let name = file.rsplit('/').next().unwrap_or(file).to_owned();
                scored.push((2_000 + fuzzy(&q, file), items.len()));
                let location = if name == *file { String::new() } else { file.clone() };
                items.push((file.clone(), name, location, String::new(), PaletteAction::History(file.clone(), false)));
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        scored.truncate(200);
        let shown: Vec<usize> = scored.into_iter().map(|(_, i)| i).collect();
        let group = |i: usize| match &items[i].4 {
            PaletteAction::Checkout(..) => tr!("commands-branches"),
            PaletteAction::Reveal(..) => tr!("commands-tags"),
            PaletteAction::History(..) => tr!("commands-files"),
            _ => "",
        };
        let headings = if fallback && !shown.is_empty() {
            1 + shown.windows(2).filter(|pair| group(pair[0]) != group(pair[1])).count()
        } else {
            0
        };
        pal.selected = pal.selected.min(shown.len().saturating_sub(1));
        let placeholder = match pal.mode {
            Picker::Root => tr!("commands-search-for-commands-and-actions-e"),
            Picker::OpenRepo => tr!("commands-search-for-a-repository-to-open"),
            Picker::Checkout => tr!("commands-search-for-a-branch-to-checkout"),
            Picker::BranchSource => tr!("commands-choose-the-source-branch"),
            Picker::BranchTarget => tr!("commands-choose-the-target-branch-or-tag"),
            Picker::History => tr!("commands-search-for-a-file-to-view"),
            Picker::Blame => tr!("commands-search-for-a-file-to-view-2"),
            Picker::Theme => tr!("commands-search-for-a-theme-to-switch"),
            Picker::Profile => tr!("commands-search-for-a-profile-to-switch"),
            Picker::Workspace => tr!("commands-search-for-a-workspace-to-open"),
        };
        let screen = ctx.content_rect();
        let width = 560.0_f32.min(screen.width() * 0.9);
        let mut close = false;
        let mut run: Option<usize> = None;
        let mut back = false;
        egui::Area::new(egui::Id::NULL.with("palette_shade")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (_, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            if resp.clicked() {
                close = true;
            }
        });
        egui::Area::new(egui::Id::NULL.with("palette")).order(egui::Order::Tooltip).fixed_pos(pos2(screen.center().x - width / 2.0, screen.top() + 64.0)).show(ctx, |ui| {
            egui::Frame::new().fill(c.menu_bg).stroke(Stroke::new(1.0, c.white(0.15))).corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).shadow(egui::Shadow { offset: [0, 8], blur: 32, spread: 0, color: Color32::from_black_alpha(110) }).show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let (field, _) = ui.allocate_exact_size(vec2(width, 38.0), Sense::hover());
                ui.painter().rect_filled(field, CornerRadius { nw: crate::app::theme::radius::LG, ne: crate::app::theme::radius::LG, sw: 0, se: 0 }, c.field);
                ui.painter().line_segment([field.left_bottom(), field.right_bottom()], Stroke::new(1.0, c.white(0.1)));
                let resp = ui.put(field.shrink2(vec2(12.0, 0.0)), egui::TextEdit::singleline(&mut pal.query).frame(egui::Frame::NONE).font(FontId::proportional(text::BODY)).hint_text(egui::RichText::new(placeholder).color(c.fg3)).align(Align2::LEFT_CENTER).desired_width(width - 24.0));
                if pal.focus {
                    resp.request_focus();
                    pal.focus = false;
                }
                // The results shown were found before this frame's typing; an Enter typed with it
                // runs on the next frame, against the results for the new text.
                let pending = std::mem::take(&mut pal.enter);
                if resp.changed() {
                    pal.selected = 0;
                }
                let (up, down, enter, esc, backspace) = ui.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::Backspace)));
                if down {
                    pal.selected = (pal.selected + 1).min(shown.len().saturating_sub(1));
                }
                if up {
                    pal.selected = pal.selected.saturating_sub(1);
                }
                if (enter || pending) && resp.changed() {
                    pal.enter = true;
                } else if (enter || pending) && !shown.is_empty() {
                    run = Some(shown[pal.selected.min(shown.len() - 1)]);
                }
                if esc {
                    close = true;
                }
                if backspace && pal.query.is_empty() && pal.mode != Picker::Root && !resp.changed() {
                    back = true;
                }
                // The Area starts each frame at its last measured height. Give the scroll area
                // room for this query even when the previous result list was short.
                let cap = (screen.height() - 110.0).clamp(30.0, 360.0);
                let height = (shown.len().max(1) as f32 * 30.0 + headings as f32 * 22.0 + 8.0).min(cap);
                let mut results = egui::ScrollArea::vertical().id_salt(("palette_results", pal.request))
                    .max_height(height).min_scrolled_height(height).auto_shrink([false, true]);
                if resp.changed() {
                    results = results.vertical_scroll_offset(0.0);
                }
                results.show(ui, |ui| {
                    ui.add_space(crate::app::theme::space::XS);
                    if (matches!(pal.mode, Picker::History | Picker::Blame) || fallback && shown.is_empty()) && self.palette_files.is_none() {
                        ui.horizontal(|ui| {
                            ui.add_space(crate::app::theme::space::MD);
                            ui.label(egui::RichText::new(tr!("commands-loading-files")).size(text::SMALL).color(c.fg3));
                        });
                    } else if shown.is_empty() {
                        ui.horizontal(|ui| {
                            ui.add_space(crate::app::theme::space::MD);
                            ui.label(egui::RichText::new(tr!("commands-no-matches")).size(text::SMALL).color(c.fg3));
                        });
                    }
                    for (row, &i) in shown.iter().enumerate() {
                        let it = &items[i];
                        if fallback && (row == 0 || group(i) != group(shown[row - 1])) {
                            let (heading, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
                            ui.painter().text(pos2(heading.left() + 12.0, heading.center().y), Align2::LEFT_CENTER,
                                group(i), FontId::proportional(text::CAPTION), c.fg3);
                        }
                        let (rect, r) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
                        // Only a moving pointer picks a row, so the arrow keys work under a still one.
                        if r.hovered() && ui.input(|i| i.pointer.is_moving()) {
                            pal.selected = row;
                        }
                        let on = row == pal.selected;
                        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, &it.1));
                        if on {
                            ui.painter().rect_filled(rect.shrink2(vec2(6.0, 1.0)), CornerRadius::same(crate::app::theme::radius::MD), crate::app::theme::ACCENT_FILL);
                            if down || up {
                                r.scroll_to_me(None);
                            }
                        }
                        widgets::focus_ring(ui, &r, rect.shrink2(vec2(8.0, 3.0)), CornerRadius::same(crate::app::theme::radius::SM));
                        // White on the accent fill in every theme: the theme's "white" is dark in light themes.
                        let ink = if on { Color32::WHITE } else { c.fg };
                        let sub = if on { Color32::from_white_alpha(204) } else { c.fg3 };
                        let sc_w = if it.3.is_empty() { 0.0 } else { ui.painter().layout_no_wrap(it.3.clone(), FontId::monospace(text::CODE_SM), sub).size().x + 12.0 };
                        let g = widgets::fit(ui, &it.1, FontId::proportional(text::BODY), ink, width - 24.0 - sc_w);
                        let gw = g.size().x;
                        ui.painter().galley(pos2(rect.left() + 12.0, rect.center().y - g.size().y / 2.0), g, ink);
                        if (pal.mode != Picker::Root || fallback) && !it.2.is_empty() {
                            let h = widgets::fit(ui, &it.2, FontId::proportional(text::CAPTION), sub, width - 36.0 - gw - sc_w);
                            ui.painter().galley(pos2(rect.left() + 20.0 + gw, rect.center().y - h.size().y / 2.0), h, sub);
                        }
                        if !it.3.is_empty() {
                            ui.painter().text(pos2(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, &it.3, FontId::monospace(text::CODE_SM), sub);
                        }
                        if r.clicked() {
                            run = Some(i);
                        }
                    }
                    ui.add_space(crate::app::theme::space::XS);
                });
            });
        });
        if back {
            pal.mode = if pal.mode == Picker::BranchTarget { Picker::BranchSource } else { Picker::Root };
            pal.pair_source = None;
            pal.selected = 0;
        }
        // Dismissing wins over a selection made in the same frame.
        if let Some(i) = run.filter(|_| !close) {
            let action = items.swap_remove(i).4;
            match action {
                PaletteAction::Picker(p) => {
                    self.open_palette(p);
                    return;
                }
                // A dialog opened meanwhile owns the keyboard: the chosen command is dropped, not run behind it.
                PaletteAction::Command(id) => {
                    if self.dialog.is_none() {
                        self.run_command(id);
                    }
                }
                PaletteAction::Open(path) => self.open_repo(&path),
                PaletteAction::Checkout(name, remote) => self.act(tab, if remote { Action::CheckoutRemote { remote_branch: name, stash_if_needed: false, changes: gitcraft_core::actions::CheckoutChanges::Ask } } else { Action::Checkout { target: name, changes: gitcraft_core::actions::CheckoutChanges::Ask, branch: true } }),
                PaletteAction::BranchSource(source) => {
                    self.branch_target_picker(tab, source);
                }
                PaletteAction::BranchPair(source, target) => {
                    if self.dialog.is_none() {
                        self.branch_pair(tab, &source, &target);
                    }
                }
                PaletteAction::Reveal(sha) => {
                    if let Some(repo) = self.repo_mut(tab) {
                        repo.ui.select(super::repo::Selection::Commit(sha));
                        repo.ui.reveal_more = repo.ui.history_filter.is_none();
                        repo.ui.reveal_center = true;
                    }
                }
                PaletteAction::History(file, blame) => self.open_history(tab, &file, if blame { super::repo::HistoryMode::Blame } else { super::repo::HistoryMode::History }),
                PaletteAction::Theme(id) => self.set_theme(id),
                PaletteAction::Profile(i) => self.switch_profile(i),
                PaletteAction::Workspace(i) => self.open_workspace_dashboard(i),
                PaletteAction::OpenIn(tool) => {
                    if let Some(path) = self.repo(tab).map(|r| r.path.clone())
                        && let Err(e) = gitcraft_core::external::open_editor(&path, None, tool, "", "", "")
                    {
                        self.toast(false, e);
                    }
                }
            }
            return;
        }
        if !close {
            self.palette = Some(pal);
        }
    }

    /// A command's name as the menu shows it: the editor command names the editor chosen in Preferences.
    fn command_label(&self, cmd: &Command) -> String {
        if cmd.id == "repo:openInEditor" {
            tr!("commands-open-repo-in", name = super::external_tools::editor_name(&self.settings.string("externalEditor", "vscode")))
        } else {
            gitcraft_l10n::text(cmd.label).to_owned()
        }
    }

    pub(crate) fn shortcuts_dialog(&mut self) {
        self.shortcuts = Some(ShortcutsUi { first: true, ..Default::default() });
    }

    /// Keyboard Shortcuts: every command and its keys; click a key to record a new one.
    pub(super) fn draw_shortcuts(&mut self, ctx: &egui::Context) {
        let Some(mut s) = self.shortcuts.take() else { return };
        let c = p();
        // Recording takes the next key press.
        if let Some(id) = s.recording.clone() {
            let pressed = ctx.input(|i| i.events.iter().find_map(|e| match e {
                egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers }
                    if !is_modifier_key(*key) => Some((*key, *physical_key, *modifiers)),
                _ => None,
            }));
            if let Some((key, physical_key, mods)) = pressed {
                ctx.input_mut(|i| i.consume_key(mods, key));
                if key == egui::Key::Escape {
                    s.recording = None;
                } else if key == egui::Key::Backspace {
                    self.set_keys(&id, Some(String::new()));
                    s.recording = None;
                } else if let Some(combo) = combo_of(shortcut_key(key, physical_key, mods), mods).filter(|c| is_shortcut(c)) {
                    self.set_keys(&id, Some(combo));
                    s.recording = None;
                }
            }
        }
        self.recording = s.recording.clone();
        let screen = ctx.content_rect();
        let width = 600.0_f32.min(screen.width() - 32.0);
        let mut close = false;
        egui::Area::new(egui::Id::NULL.with("shortcuts_shade")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(rect, CornerRadius::ZERO, crate::app::theme::SCRIM);
            if resp.clicked() {
                close = true;
            }
        });
        let custom: std::collections::HashMap<String, String> = self.settings.get("keybindings").unwrap_or_default();
        let mut reset: Option<&'static str> = None;
        let mut record: Option<&'static str> = None;
        egui::Area::new(egui::Id::NULL.with("shortcuts")).order(egui::Order::Tooltip).fixed_pos(pos2(screen.center().x - width / 2.0, screen.top() + screen.height() * 0.18)).show(ctx, |ui| {
            egui::Frame::new().fill(c.panel).stroke(Stroke::new(1.0, c.white(0.12))).corner_radius(CornerRadius::same(crate::app::theme::radius::LG)).show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let (head, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
                ui.painter().text(pos2(head.left() + 16.0, head.center().y), Align2::LEFT_CENTER, tr!("commands-keyboard-shortcuts"), super::fonts::semibold(text::TITLE), c.white(1.0));
                ui.painter().line_segment([head.left_bottom(), head.right_bottom()], Stroke::new(1.0, c.line));
                let x = Rect::from_center_size(pos2(head.right() - 24.0, head.center().y), Vec2::splat(22.0));
                let xr = widgets::clickable(ui, x, ui.scope_id().with("close"), egui::Role::Button, tr!("commands-close"), CornerRadius::same(crate::app::theme::radius::SM));
                icons::paint(ui, x, Icon::X, 16.0, if xr.hovered() { c.white(1.0) } else { c.fg2 });
                if xr.clicked() {
                    close = true;
                }
                egui::Frame::new().inner_margin(egui::Margin::same(crate::app::theme::space::LG as i8)).show(ui, |ui| {
                    let w = ui.available_width();
                    let r = widgets::field(ui, &mut s.filter, &tr!("commands-filter-shortcuts-f", menu = super::menu::MOD), w, crate::app::theme::size::CONTROL_LG, crate::app::theme::text::BODY);
                    if s.first {
                        r.request_focus();
                        s.first = false;
                    }
                    ui.add_space(crate::app::theme::space::MD);
                    let f = s.filter.to_lowercase();
                    // Every command's keys once, and the commands each key combination is on.
                    let bound: HashMap<&str, Vec<String>> = COMMANDS.iter().map(|cmd| (cmd.id, self.bindings(cmd).iter().map(|b| b.to_uppercase()).collect())).collect();
                    let mut on_keys: HashMap<&str, Vec<&Command>> = HashMap::new();
                    for cmd in COMMANDS.iter() {
                        for b in &bound[cmd.id] {
                            on_keys.entry(b.as_str()).or_default().push(cmd);
                        }
                    }
                    egui::ScrollArea::vertical().max_height(screen.height() * 0.75 - 140.0).show(ui, |ui| {
                        for g in [Group::Repo, Group::Navigation, Group::Palette, Group::Ui] {
                            let list: Vec<&Command> = COMMANDS.iter().filter(|cmd| cmd.group == g && (f.is_empty() || self.command_label(cmd).to_lowercase().contains(&f) || self.keys_of(cmd.id).unwrap_or_default().to_lowercase().contains(&f))).collect();
                            if list.is_empty() {
                                continue;
                            }
                            ui.label(egui::RichText::new(g.title()).font(super::fonts::semibold(text::CAPTION)).color(c.fg2));
                            ui.add_space(crate::app::theme::space::XS);
                            for cmd in list {
                                let keys = self.keys_of(cmd.id).unwrap_or_default();
                                let is_custom = custom.contains_key(cmd.id);
                                let scope = shortcut_scope(cmd);
                                let mut clashes: Vec<_> = bound[cmd.id].iter().filter_map(|b| on_keys.get(b.as_str()))
                                    .flatten().copied().filter(|other| other.id != cmd.id).collect();
                                clashes.sort_unstable_by_key(|other| other.id);
                                clashes.dedup_by_key(|other| other.id);
                                let (row, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                                ui.painter().line_segment([row.left_bottom(), row.right_bottom()], Stroke::new(1.0, c.white(0.05)));
                                let reset_r = Rect::from_min_size(pos2(row.right() - 40.0, row.top()), vec2(40.0, 30.0));
                                if is_custom {
                                    let rr = ui.interact(reset_r, ui.scope_id().with(("reset", cmd.id)), Sense::click());
                                    rr.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("commands-preview-default-for", command = self.command_label(cmd))));
                                    widgets::focus_ring(ui, &rr, reset_r.shrink(4.0), CornerRadius::same(crate::app::theme::radius::SM));
                                    ui.painter().text(reset_r.center(), Align2::CENTER_CENTER, tr!("commands-reset"), FontId::proportional(text::CAPTION), c.link);
                                    if rr.clicked() {
                                        s.resetting = Some(cmd.id);
                                        s.recording = None;
                                    }
                                }
                                let rec = s.recording.as_deref() == Some(cmd.id);
                                let text = if rec { tr!("commands-press-keys").to_owned() } else if keys.is_empty() { "—".into() } else { label(&keys) };
                                let tw = ui.painter().layout_no_wrap(text.clone(), FontId::monospace(text::CODE_SM), c.fg).size().x.max(78.0) + 12.0;
                                let kr = Rect::from_min_size(pos2(reset_r.left() - 8.0 - tw, row.center().y - 10.0), vec2(tw, 20.0));
                                let kresp = ui.interact(kr, ui.scope_id().with(("keys", cmd.id)), Sense::click()).tip(tr!("commands-click-then-press-the-new-keys"));
                                kresp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} · {text}", self.command_label(cmd))));
                                widgets::focus_ring(ui, &kresp, kr, CornerRadius::same(crate::app::theme::radius::MD));
                                ui.painter().rect(kr, CornerRadius::same(crate::app::theme::radius::MD), if rec { ACCENT.gamma_multiply(0.2) } else { c.white(0.08) }, Stroke::new(1.0, if rec { ACCENT } else if kresp.hovered() { c.white(0.3) } else { c.white(0.1) }), StrokeKind::Inside);
                                ui.painter().text(kr.center(), Align2::CENTER_CENTER, text, FontId::monospace(text::CODE_SM), if rec { c.white(1.0) } else { c.fg });
                                if kresp.clicked() {
                                    record = Some(cmd.id);
                                }
                                let scope_caption = if clashes.is_empty() { scope.label() }
                                    else if clashes.iter().any(|other| shortcut_scope(other) == scope) { tr!("commands-same-scope-conflict") }
                                    else { tr!("commands-context-overlap") };
                                let use_hint = match scope {
                                    ShortcutScope::Global if cmd.in_inputs => tr!("commands-available-throughout-gitcraft-including-its-text"),
                                    ShortcutScope::Global => tr!("commands-available-throughout-gitcraft-when-a-text"),
                                    ShortcutScope::Repository => tr!("commands-requires-an-open-repository-editor-shortcuts"),
                                    ShortcutScope::Terminal => tr!("commands-controls-the-built-in-terminal-for"),
                                };
                                let tip = if clashes.is_empty() {
                                    use_hint.to_owned()
                                } else {
                                    let others = clashes.iter().map(|other| format!("{} · {}", self.command_label(other), shortcut_scope(other).label())).collect::<Vec<_>>().join("\n");
                                    tr!("commands-also-assigned-to", scope = scope.label(), hint = use_hint, others = others)
                                };
                                let scope_caption = if kr.left() - row.left() < 205.0 {
                                    if clashes.is_empty() { "" } else { "!" }
                                } else { scope_caption };
                                let tag = ui.painter().text(pos2(kr.left() - 8.0, row.center().y), Align2::RIGHT_CENTER, scope_caption, FontId::proportional(text::CAPTION),
                                    if clashes.is_empty() { c.fg3 } else { WARN });
                                ui.interact(tag, ui.scope_id().with(("scope", cmd.id)), Sense::hover()).tip(tip);
                                let command = self.command_label(cmd);
                                let command_text = widgets::fit(ui, &command, FontId::proportional(text::BODY), c.fg,
                                    (tag.left() - row.left() - 10.0).max(0.0));
                                let name_rect = Rect::from_min_max(row.left_top(), pos2(tag.left() - 4.0, row.bottom()));
                                ui.interact(name_rect, ui.scope_id().with(("command", cmd.id)), Sense::hover()).tip(&command);
                                ui.painter().galley(pos2(row.left(), row.center().y - command_text.size().y / 2.0), command_text, c.fg);
                                if s.resetting == Some(cmd.id) {
                                    let defaults = default_bindings(cmd);
                                    let default_label = if defaults.is_empty() { tr!("commands-no-shortcut").into() }
                                        else { defaults.iter().map(|key| label(key)).collect::<Vec<_>>().join(" or ") };
                                    let overlaps: Vec<_> = COMMANDS.iter().filter(|other| other.id != cmd.id && defaults.iter().any(|key| {
                                        bound[other.id].iter().any(|assigned| key.eq_ignore_ascii_case(assigned))
                                    })).map(|other| format!("{} · {}", self.command_label(other), shortcut_scope(other).label())).collect();
                                    ui.add_space(crate::app::theme::space::XS);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(tr!("commands-default", shortcut = default_label));
                                        if widgets::small(ui, Kind::Primary, tr!("commands-restore-default")).clicked() {
                                            reset = Some(cmd.id);
                                            s.resetting = None;
                                        }
                                        if widgets::small(ui, Kind::Default, tr!("commands-cancel")).clicked() {
                                            s.resetting = None;
                                        }
                                    });
                                    if !overlaps.is_empty() {
                                        ui.add(egui::Label::new(egui::RichText::new(tr!("commands-default-also-assigned-to", overlaps = overlaps.join(", "))).size(text::CAPTION).color(WARN)).wrap());
                                    }
                                    ui.add_space(crate::app::theme::space::XS);
                                }
                            }
                            ui.add_space(crate::app::theme::space::MD);
                        }
                        ui.label(egui::RichText::new(tr!("commands-built-in")).font(crate::app::fonts::semibold(text::BODY)));
                        for (keys, action) in [
                            (tr!("commands-arrow-keys-or-j-k"), tr!("commands-select-a-graph-row")),
                            (tr!("commands-home-end-keys"), tr!("commands-select-the-first-or-last-graph-row")),
                            ("Esc", tr!("commands-clear-the-graph-selection-or-close")),
                            ("S / U", tr!("commands-stage-or-unstage-the-file-in")),
                            (if cfg!(target_os = "macos") { "⌘ S" } else { "Ctrl+S" }, tr!("commands-save-file-edits")),
                            (if cfg!(target_os = "macos") { "⌘ Enter" } else { "Ctrl+Enter" }, tr!("commands-commit-from-the-summary-or-description")),
                            (if cfg!(target_os = "macos") { "⌘ L" } else { "Ctrl+L" }, tr!("commands-select-the-line-in-the-file-editor")),
                            (if cfg!(target_os = "macos") { "⌘ Enter / ⇧⌘ Enter" } else { "Ctrl+Enter / Ctrl+Shift+Enter" }, tr!("commands-insert-a-line-below-or-above-in-the")),
                            (if cfg!(target_os = "macos") { "⌘ ] / ⌘ [" } else { "Ctrl+] / Ctrl+[" }, tr!("commands-indent-or-outdent-lines-in-the-file")),
                            (if cfg!(target_os = "macos") { "⌃⇧⌘ → / ←" } else { "Shift+Alt+→ / ←" }, tr!("commands-expand-or-shrink-the-selection-in-the")),
                        ] {
                            ui.label(format!("{keys}   {action}"));
                        }
                        ui.add(egui::Label::new(egui::RichText::new(tr!("commands-custom-shortcuts-need-ctrl-alt-or")).size(text::SMALL).color(c.fg3)).wrap());
                    });
                });
            });
        });
        if let Some(id) = reset {
            self.set_keys(id, None);
        }
        if let Some(id) = record {
            s.recording = Some(id.to_owned());
            s.resetting = None;
        }
        if s.recording.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = s.resetting.take().is_none();
        }
        if !close {
            self.shortcuts = Some(s);
        } else {
            self.recording = None;
        }
    }

    fn set_keys(&mut self, id: &str, keys: Option<String>) {
        let mut kb: std::collections::HashMap<String, String> = self.settings.get("keybindings").unwrap_or_default();
        match keys {
            Some(k) => {
                kb.insert(id.to_owned(), k);
            }
            None => {
                kb.remove(id);
            }
        }
        self.settings.set("keybindings", kb);
    }
}

fn label_of(key: &str) -> String {
    label(key)
}

pub enum PaletteAction {
    Picker(Picker),
    Command(&'static str),
    Open(String),
    Checkout(String, bool),
    BranchSource(String),
    BranchPair(String, String),
    History(String, bool),
    Reveal(String),
    Theme(&'static str),
    Profile(usize),
    Workspace(usize),
    /// Open the repository in this editor (one found installed), whatever the preferred editor is.
    OpenIn(&'static str),
}

/// The editors found installed, looked for once per run.
fn installed_editors() -> &'static [&'static str] {
    static FOUND: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    FOUND.get_or_init(|| {
        let tools: Vec<&'static str> = super::external_tools::EDITORS.iter().map(|(id, _)| *id).collect();
        gitcraft_core::external::installed_editors(&tools)
    })
}

pub struct Palette {
    pub mode: Picker,
    pub query: String,
    pub selected: usize,
    pub focus: bool,
    /// The tab it was opened over, and which opening this is.
    pub tab: u64,
    pub request: u64,
    /// Enter was pressed with new text; run the choice when its results are in.
    pub enter: bool,
    tracked_requested: bool,
    pair_source: Option<String>,
}

#[derive(Default)]
pub struct ShortcutsUi {
    pub filter: String,
    pub recording: Option<String>,
    resetting: Option<&'static str>,
    first: bool,
}

/// Every query character in order; earlier and adjacent matches score higher.
pub fn fuzzy(query: &str, text: &str) -> i64 {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return 1;
    }
    let t = text.to_lowercase();
    if let Some(score) = t.match_indices(&q).map(|(i, _)| {
        let preceding = &t[..i];
        let word_start = preceding.chars().next_back().is_none_or(|ch| !ch.is_alphanumeric());
        1000 + if word_start { 100 } else { 0 } - (preceding.chars().count() as i64).min(999)
    }).max() {
        return score;
    }
    let chars: Vec<char> = t.chars().collect();
    let mut score = 0;
    let mut last: isize = -1;
    for ch in q.chars().filter(|c| *c != ' ') {
        let Some(i) = chars.iter().enumerate().skip((last + 1) as usize).find(|(_, c)| **c == ch).map(|(i, _)| i as isize) else { return 0 };
        score += if i == last + 1 { 5 } else { 1 };
        last = i;
    }
    score
}

impl App {
    /// Show the working changes with the commit box, the cursor in its summary.
    pub(crate) fn focus_commit_summary(&mut self, tab: u64) {
        self.activate(tab);
        self.settings.set("showRight", true);
        if let Some(r) = self.repo_mut(tab) {
            r.ui.select(Selection::Wip);
            r.ui.rebase = None;
            r.ui.conflict = None;
            r.ui.pr = None;
            r.ui.issue = None;
            r.work.tab = super::right::WorkTab::Commit;
        }
        self.ctx.memory_mut(|m| m.request_focus(egui::Id::NULL.with(("summary", tab))));
        self.focus_summary = Some(tab);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_repository_tab_and_terminal_shortcuts() {
        use egui::{Event, Key, Modifiers, RawInput};
        // Both Git and the cached application directories need process-wide
        // isolation. Never change the runner's environment while other tests run.
        const CHILD: &str = "GITCRAFT_SHORTCUT_FIXTURE";
        let Some(root) = std::env::var_os(CHILD) else {
            let scratch = tempfile::Builder::new().prefix("gitcraft-shortcuts-").tempdir().unwrap();
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            for (name, _) in std::env::vars_os() {
                if name.to_string_lossy().to_ascii_uppercase().starts_with("GIT_") {
                    child.env_remove(name);
                }
            }
            for name in [CHILD, "HOME", "USERPROFILE", "LOCALAPPDATA", "APPDATA", "XDG_RUNTIME_DIR"] {
                child.env(name, scratch.path());
            }
            for name in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME"] {
                child.env(name, scratch.path().join(name));
            }
            let config = scratch.path().join("empty.gitconfig");
            std::fs::write(&config, "").unwrap();
            let status = child.current_dir(scratch.path())
                .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", config)
                .args(["--exact", "app::keys::tests::sample_repository_tab_and_terminal_shortcuts", "--nocapture"])
                .status().unwrap();
            assert!(status.success() && scratch.path().join("passed").is_file());
            return;
        };
        let root = std::path::PathBuf::from(root);
        // An inherited child marker alone must never select a real app profile.
        assert!(root.is_absolute());
        assert!(root.file_name().unwrap().to_string_lossy().starts_with("gitcraft-shortcuts-"));
        assert_eq!(root.canonicalize().unwrap(), std::env::current_dir().unwrap().canonicalize().unwrap());
        let config = root.join("empty.gitconfig");
        assert_eq!(std::env::var_os("GIT_CONFIG_GLOBAL").as_deref(), Some(config.as_os_str()));
        assert_eq!(std::env::var("GIT_CONFIG_NOSYSTEM").unwrap(), "1");
        assert!(std::fs::read(config).unwrap().is_empty());
        for (name, _) in std::env::vars_os() {
            let key = name.to_string_lossy().to_ascii_uppercase();
            assert!(!key.starts_with("GIT_") || matches!(key.as_str(), "GIT_CONFIG_GLOBAL" | "GIT_CONFIG_NOSYSTEM"));
        }
        for dir in [gitcraft_core::paths::state_dir(), gitcraft_core::paths::data_dir(), gitcraft_core::paths::config_dir()] {
            assert!(dir.starts_with(&root) && !dir.try_exists().unwrap());
        }
        let sample = gitcraft_core::sample::ensure_sample().unwrap();
        assert!(sample.join(".git").is_dir());
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        // Picture mode skips native service registration and credential sync.
        // Only dispatch_keys runs here. No screenshot frame is requested.
        let options = super::super::StartOptions {
            screenshot: Some(root.join("unused.png")),
            ..Default::default()
        };
        let mut app = App::new(&cc, options, crate::settings::Store::in_memory());
        app.tabs.clear();
        let sample_path = sample.to_str().unwrap();
        let view = gitcraft_core::session::open_repo(&app.engine, sample_path, None, None).unwrap();
        assert!(!view.data.commits.is_empty());
        let first = app.repo_tab_id(sample_path);
        app.repo_mut(first).unwrap().view = Some(view);
        // Three tabs distinguish forward, backward and wraparound.
        let mut add = |name: &str| {
            let path = root.join(name);
            assert!(gitcraft_core::git::run(&root, &["init", "-q", name]).ok);
            app.repo_tab_id(path.to_str().unwrap())
        };
        let second = add("second");
        let third = add("third");
        app.activate(first);

        let press = |app: &mut App, key: Key, modifiers: Modifiers| {
            let events = [true, false].map(|pressed| Event::Key {
                key, physical_key: Some(key), pressed, repeat: false, modifiers,
            });
            let mut output = ctx.run_ui(RawInput { events: events.into(), ..Default::default() }, |_| {
                app.dispatch_keys(&ctx);
            });
            output.textures_delta.clear();
        };
        let ctrl = Modifiers { ctrl: true, ..Default::default() };
        let prev = Modifiers { shift: true, ..ctrl };
        press(&mut app, Key::Tab, ctrl);
        assert_eq!(app.active, second);
        press(&mut app, Key::Tab, prev);
        assert_eq!(app.active, first);
        press(&mut app, Key::Tab, prev);
        assert_eq!(app.active, third);
        press(&mut app, Key::Tab, ctrl);
        assert_eq!(app.active, first);

        #[cfg(target_os = "macos")]
        {
            let labels = |id| app.bindings(command(id).unwrap()).iter().map(|key| label(key)).collect::<Vec<_>>();
            assert_eq!(labels("nav:nextTab"), ["Ctrl+Tab", "\u{2318}+Shift+]"]);
            assert_eq!(labels("nav:prevTab"), ["Ctrl+Shift+Tab", "\u{2318}+Shift+["]);
            assert_eq!(labels("ui:terminalPanel"), ["Ctrl+\u{60}"]);
            let command_shift = Modifiers { mac_cmd: true, command: true, shift: true, ..Default::default() };
            press(&mut app, Key::CloseBracket, command_shift);
            assert_eq!(app.active, second);
            press(&mut app, Key::OpenBracket, command_shift);
            assert_eq!(app.active, first);
        }
        for visible in [true, false] {
            press(&mut app, Key::Backtick, ctrl);
            assert_eq!(app.settings.flag("showTerminal", false), visible);
            assert_eq!(app.active, first);
        }
        std::fs::write(root.join("passed"), "").unwrap();
    }

    #[test]
    fn headless_palette_grows_after_a_short_query() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = App::new(&cc, super::super::StartOptions::default(), crate::settings::Store::in_memory());
        let tab = app.repo_tab_id("palette-layout-fixture");
        app.activate(tab);
        app.open_palette(Picker::Root);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 650.0));
        let id = egui::Id::NULL.with("palette");
        let mut height = |query: &str| {
            app.palette.as_mut().unwrap().query = query.to_owned();
            for _ in 0..3 {
                let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |_| {
                    app.draw_palette(&ctx);
                });
                output.textures_delta.clear();
            }
            egui::AreaState::load(&ctx, id).unwrap().rect().height()
        };
        let full = height("");
        let short = height("chk");
        let long = height("terminal");
        assert!(short < full);
        assert!(long >= short + 60.0, "palette height stayed at {long} after a {short}-point list");
    }

    #[test]
    fn every_default_key_parses() {
        for cmd in COMMANDS {
            for k in cmd.keys.iter().chain(cmd.mac.unwrap_or(&[]).iter()) {
                assert!(chord(k).is_some(), "{}: {k}", cmd.id);
                assert!(is_shortcut(k), "{}: {k}", cmd.id);
            }
        }
        assert!(is_shortcut("Shift+F7") && is_shortcut("F7") && !is_shortcut("Shift+A") && !is_shortcut("Shift+F"));
        let mut ids: Vec<&str> = COMMANDS.iter().map(|c| c.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), COMMANDS.len());
    }

    #[test]
    fn fuzzy_prefers_substrings() {
        assert!(fuzzy("open", "Open Repo") > fuzzy("opr", "Open Repo"));
        assert_eq!(fuzzy("xyz", "Open Repo"), 0);
        assert!(fuzzy("", "anything") > 0);
    }

    #[test]
    fn key_presses_read_as_saved() {
        let mods = egui::Modifiers { ctrl: true, shift: true, ..Default::default() };
        assert_eq!(combo_of(egui::Key::S, mods).as_deref(), Some("Ctrl+Shift+S"));
        assert_eq!(combo_of(egui::Key::Num1, egui::Modifiers { ctrl: true, ..Default::default() }).as_deref(), Some("Ctrl+1"));
        let shifted = shortcut_key(egui::Key::Exclamationmark, Some(egui::Key::Num1), mods);
        assert_eq!(combo_of(shifted, mods).as_deref(), Some("Ctrl+Shift+1"));
        assert_eq!(combo_of(egui::Key::ControlLeft, mods), None);
        assert_eq!(shortcut_key(egui::Key::Exclamationmark, Some(egui::Key::Num1), egui::Modifiers::SHIFT), egui::Key::Exclamationmark);
        let ctrl = egui::Modifiers { ctrl: true, ..Default::default() };
        assert_eq!(combo_of(egui::Key::Minus, ctrl).as_deref(), Some("Ctrl+-"));
        assert_eq!(combo_of(egui::Key::Plus, egui::Modifiers { shift: true, ..ctrl }).as_deref(), Some("Ctrl+="));
    }
}
