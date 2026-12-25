use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    sync::{atomic::{AtomicBool, Ordering}, Mutex},
    time::Duration,
};

const FILE: &str = "diagnostics.log";
const PREVIOUS: &str = "diagnostics.previous.log";
const LIMIT: u64 = 128 * 1024;
static ENABLED: AtomicBool = AtomicBool::new(false);
static LOCK: Mutex<()> = Mutex::new(());

pub fn install() {
    ENABLED.store(true, Ordering::Relaxed);
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(location) = info.location() {
            let file = Path::new(location.file()).file_name().and_then(|part| part.to_str()).unwrap_or("unknown");
            write(&format!("Panic in {file}:{}", location.line()));
        } else {
            write("Panic with no source location");
        }
        default(info);
    }));
}

fn write(event: &str) {
    if !ENABLED.load(Ordering::Relaxed) { return; }
    let Ok(_guard) = LOCK.try_lock() else { return; };
    let dir = crate::paths::state_dir();
    if fs::create_dir_all(&dir).is_err() { return; }
    let path = dir.join(FILE);
    if path.symlink_metadata().is_ok_and(|metadata| !metadata.is_file()) { return; }
    if path.metadata().is_ok_and(|metadata| metadata.len() >= LIMIT) {
        let previous = dir.join(PREVIOUS);
        if previous.exists() && fs::remove_file(&previous).is_err() { return; }
        if fs::rename(&path, previous).is_err() { return; }
    }
    if let Ok(mut log) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(log, "{} {}", chrono::Utc::now().to_rfc3339(), event);
    }
}

pub fn record_failure(command: &str, output: &str) {
    // GitCraft's own timeout and start-up errors are in the interface language.
    let timed_out = gitcraft_l10n::mentions!(output, "core-system-git-command-timed-out-review-the");
    let not_started = gitcraft_l10n::mentions!(output, "core-system-could-not-start-git", error);
    let cancelled = gitcraft_l10n::mentions!(output, "core-git-cancelled") || gitcraft_l10n::mentions!(output, "core-system-request-cancelled")
        || gitcraft_l10n::mentions!(output, "core-system-read-cancelled-or-timed-out") || gitcraft_l10n::mentions!(output, "core-system-git-read-cancelled-or-timed-out");
    let verb = command.strip_prefix("git ").and_then(|command| command.split_whitespace().next())
        .filter(|verb| matches!(*verb, "clone" | "fetch" | "pull" | "push" | "rebase" | "merge" | "commit" | "checkout" | "stash" | "bisect"))
        .unwrap_or("operation");
    let output = output.to_ascii_lowercase();
    let cause = if timed_out || output.contains("timed out") { "timeout" }
        else if cancelled || output.contains("cancelled") { "cancelled" }
        else if output.contains("authentication") || output.contains("permission denied") { "authentication or permissions" }
        else if output.contains("conflict") { "conflict" }
        else if not_started || output.contains("could not start") { "could not start Git" }
        else { "Git returned an error" };
    // Command arguments and raw Git output may contain repository text or credentials.
    write(&format!("Git {verb}: {cause}"));
}

/// Where the Git that GitCraft runs comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitSource {
    /// `git` found on the system PATH.
    Path,
    /// The executable chosen in Preferences.
    Configured,
}

impl GitSource {
    /// The source in the English diagnostics report.
    pub fn report_label(self) -> &'static str {
        match self {
            GitSource::Path => "System PATH",
            GitSource::Configured => "Configured executable in Preferences",
        }
    }
}

pub type GitVersion = (Option<String>, GitSource);

/// The version line of the Git GitCraft runs ("git version 2.47.1"), or None, and where that
/// Git comes from. It runs Git for up to five seconds, so call it away from the window.
pub fn git_version() -> GitVersion {
    let program = crate::prefs::git_program();
    let cwd = crate::paths::state_dir();
    let output = crate::read_jobs::run_bounded(crate::git::git_command(
        cwd.parent().filter(|path| path.is_dir()).unwrap_or_else(|| Path::new(".")), &["--version"],
    ), None, Duration::from_secs(5), "Git version check timed out.");
    let source = if program == "git" { GitSource::Path } else { GitSource::Configured };
    (version_line(&output.stdout).map(str::to_owned), source)
}

/// The first line of `git --version` output when it looks like one, so nothing else reaches a report.
fn version_line(stdout: &str) -> Option<&str> {
    let line = stdout.lines().next().filter(|line| line.len() < 80)?;
    let version = line.strip_prefix("git version ")?;
    // Apple adds a parenthesized build number. Only allow that specific suffix.
    let number = if let Some((number, suffix)) = version.split_once(" (Apple Git-") {
        let build = suffix.strip_suffix(')')?;
        if build.is_empty() || !build.bytes().all(|b| b.is_ascii_digit()) { return None; }
        number
    } else {
        version
    };
    (number.starts_with(|c: char| c.is_ascii_digit())
        && number.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))).then_some(line)
}

pub fn report(version: &str) -> String {
    let cwd = crate::paths::state_dir();
    let (version_line, source) = git_version();
    let version_line = version_line.as_deref().unwrap_or("Unavailable");
    let source = source.report_label();
    let recent = [PREVIOUS, FILE].into_iter().filter_map(|file| {
        let path = cwd.join(file);
        let metadata = path.symlink_metadata().ok()?;
        if !metadata.is_file() || metadata.len() > LIMIT + 1024 { return None; }
        fs::read_to_string(path).ok()
    }).collect::<Vec<_>>().join("");
    let lines: Vec<_> = recent.lines().rev().take(20).collect();
    let events = if lines.is_empty() { "No recent entries.".into() } else { lines.join("\n") };
    format!("GitCraft {version}\nPlatform: {} ({})\nGit: {version_line}\nGit executable source: {source}\nRecent diagnostic entries (newest first)\n{events}",
        std::env::consts::OS, std::env::consts::ARCH)
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_a_git_version_line_reaches_the_report() {
        assert_eq!(super::version_line("git version 2.47.1.windows.1\n"), Some("git version 2.47.1.windows.1"));
        let apple = "git version 2.39.5 (Apple Git-154)";
        assert_eq!(super::version_line(apple), Some(apple));
        assert_eq!(super::version_line("git version 2.39.5 (Apple Git-extra)"), None);
        assert_eq!(super::version_line("git version 2.39.5 extra text"), None);
        assert_eq!(super::version_line("fatal: not a git command\n"), None);
        assert_eq!(super::version_line(""), None);
    }
}
