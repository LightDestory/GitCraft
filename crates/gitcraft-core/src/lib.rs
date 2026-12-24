//! GitCraft back end: Git, hosting, AI, terminal and watcher services that do not
//! depend on a user interface toolkit. Each desktop shell calls into these modules.

// Interface text: `tr!` and `msg!` in every module (see crates/gitcraft-l10n).
#[macro_use]
extern crate gitcraft_l10n;

pub mod accounts;
pub mod actions;
pub mod agent_status;
pub mod agents;
pub mod avatars;
pub mod ai_cli;
pub mod ai_context;
pub mod ai_models;
pub mod ai;
pub mod diagnostics;
pub mod discard_backups;
pub mod editorconfig;
pub mod external;
pub mod extras;
pub mod files;
pub mod git;
pub mod graph;
pub mod hosting_api;
pub mod hosting;
pub mod jobs;
pub mod lfs_preview;
pub mod licenses;
pub mod manage;
pub mod metrics;
pub mod operation;
pub mod pagination;
pub mod paths;
pub mod prefs;
pub mod credential_status;
pub mod process_tree;
pub mod publishing;
pub mod read_jobs;
pub mod rewrite;
pub mod sample;
pub mod session;
pub mod settings_file;
#[cfg(target_os = "linux")]
mod storage;
#[cfg(target_os = "linux")]
mod migration;
pub mod shell;
mod stash_log;
pub mod terminal;
pub mod toml_compare;
pub mod updates;
pub mod watch_plan;
pub mod watch;
pub mod workspace;
pub mod workspace_import;
pub mod worktrees;
#[cfg(test)]
mod regressions;

/// The shared async runtime for network work done from blocking calls.
/// Desktop shells hand this to their own async layer so everything runs on one runtime.
pub fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread().enable_all().thread_name("gitcraft-async")
            .build().expect("could not start the async runtime")
    })
}
