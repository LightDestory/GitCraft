//! Preferences > External Tools: open a repository or file in the chosen editor, and a terminal in the chosen
//! terminal app (custom executables take arguments with $REPO_PATH and $FILE).

use std::{path::{Path, PathBuf}, process::Command};

fn spawn(mut c: Command) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c.spawn().map(|_| ()).map_err(|e| tr!("core-system-could-not-start", program = format!("{:?}", c.get_program()), error = e))
}

/// Split an argument string, keeping "quoted parts" together, then fill in $REPO_PATH and $FILE.
pub fn split_args(args: &str, repo: &str, file: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut any = false;
    for ch in args.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            c => cur.push(c),
        }
    }
    if any || !cur.is_empty() {
        out.push(cur);
    }
    out.into_iter().map(|argument| {
        let mut rest = argument.as_str(); let mut expanded = String::new();
        while let Some(position) = rest.find('$') {
            expanded.push_str(&rest[..position]); rest = &rest[position..];
            if let Some(tail) = rest.strip_prefix("$REPO_PATH") { expanded.push_str(repo); rest = tail; }
            else if let Some(tail) = rest.strip_prefix("$FILE") { expanded.push_str(file); rest = tail; }
            else { expanded.push('$'); rest = &rest[1..]; }
        }
        expanded.push_str(rest); expanded
    }).collect()
}

/// The command-line launcher of each known editor.
pub fn editor_command(tool: &str) -> Option<&'static str> {
    Some(match tool {
        "vscode" => "code",
        "cursor" => "cursor",
        "windsurf" => "windsurf",
        "zed" => "zed",
        "sublime" => "subl",
        "notepadpp" if cfg!(windows) => "notepad++",
        "idea" => if cfg!(windows) { "idea64" } else { "idea" },
        "webstorm" => if cfg!(windows) { "webstorm64" } else { "webstorm" },
        "rider" => if cfg!(windows) { "rider64" } else { "rider" },
        "vs" if cfg!(windows) => "devenv",
        _ => return None,
    })
}

/// The editors from `tools` whose program is installed (found on `PATH`), for "Open in â€¦" choices.
pub fn installed_editors<'a>(tools: &[&'a str]) -> Vec<&'a str> {
    tools.iter().copied().filter(|tool| editor_command(tool).is_some_and(|cmd| find_program(cmd).is_some())).collect()
}

fn is_executable(path: &Path) -> bool {
    path.metadata().is_ok_and(|metadata| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        metadata.is_file()
    })
}

/// Resolve native programs and launcher scripts without asking a command shell to parse a file path.
pub(crate) fn find_program(name: &str) -> Option<PathBuf> {
    let path = Path::new(name);
    if path.is_absolute() { return is_executable(path).then(|| path.to_path_buf()); }
    if path.components().count() != 1 { return None; }
    let extensions: &[&str] = if cfg!(windows) && path.extension().is_none() { &["exe", "com", "cmd", "bat"] } else { &[""] };
    let folders = std::env::var_os("PATH")?;
    for folder in std::env::split_paths(&folders).filter(|path| path.is_absolute()) {
        for ext in extensions {
            let candidate = folder.join(if ext.is_empty() { name.to_owned() } else { format!("{name}.{ext}") });
            if is_executable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(windows)]
pub(crate) fn git_for_windows_program(relative: &str) -> Option<PathBuf> {
    let git = find_program(&crate::prefs::git_program())?;
    git.parent()?.ancestors().take(4).map(|root| root.join(relative)).find(|path| path.is_file())
}

fn editor_process(program: &std::path::Path, target: &str, repo: &str) -> Command {
    let mut command = Command::new(program);
    command.arg(target).current_dir(repo);
    command
}

/// The launcher that a file test will use. macOS may resolve an app through Launch Services.
pub fn editor_launcher(tool: &str, exe: &str) -> Result<String, String> {
    if tool == "custom" {
        let exe = exe.trim();
        if exe.is_empty() {
            return Err(tr!("core-system-choose-an-editor-executable").into());
        }
        return find_program(exe).map(|program| program.display().to_string())
            .ok_or_else(|| tr!("core-system-the-executable-was-not-found-browse").into());
    }
    let cmd = editor_command(tool).ok_or_else(|| tr!("core-system-this-editor-has-no-launcher-on").to_owned())?;
    if let Some(program) = find_program(cmd) {
        return Ok(program.display().to_string());
    }
    #[cfg(target_os = "macos")]
    if let Some(app) = mac_editor_name(tool) {
        return Ok(tr!("core-system-via-launch-services-use-open-sample", app = app));
    }
    Err(tr!("core-system-the-launcher-was-not-found-on", cmd = cmd))
}

/// Owns the temporary file for as long as the app may have it open in an editor.
pub struct EditorSample {
    _directory: tempfile::TempDir,
}

pub fn open_editor_sample(tool: &str, exe: &str, file_args: &str) -> Result<EditorSample, String> {
    let directory = tempfile::Builder::new().prefix("gitcraft-editor-").tempdir().map_err(|e| tr!("core-system-could-not-create-a-temporary-folder", error = e))?;
    let filename = "GitCraft editor sample.txt";
    std::fs::write(directory.path().join(filename), "GitCraft external editor test.\n\nThis temporary file is safe to edit.\n")
        .map_err(|e| tr!("core-system-could-not-write-the-sample-file", error = e))?;
    let folder = directory.path().to_str().ok_or_else(|| tr!("core-system-the-temporary-folder-path-is-not").to_owned())?;
    open_editor(folder, Some(filename), tool, exe, file_args, "")?;
    Ok(EditorSample { _directory: directory })
}

/// Open a repository (or one file in it) in the external editor.
pub fn open_editor(repo: &str, file: Option<&str>, tool: &str, exe: &str, file_args: &str, repo_args: &str) -> Result<(), String> {
    let full_file = file.map(|f| std::path::Path::new(repo).join(f).to_string_lossy().into_owned());
    if tool == "custom" {
        if exe.trim().is_empty() {
            return Err(tr!("core-system-choose-the-editor-executable-in-preferences").into());
        }
        let template = if full_file.is_some() { if file_args.trim().is_empty() { "\"$FILE\"" } else { file_args } } else if repo_args.trim().is_empty() { "\"$REPO_PATH\"" } else { repo_args };
        let mut c = Command::new(exe.trim());
        c.args(split_args(template, repo, full_file.as_deref().unwrap_or(""))).current_dir(repo);
        return spawn(c);
    }
    let cmd = editor_command(tool).ok_or_else(|| tr!("core-system-choose-a-supported-editor-in-preferences").to_owned())?;
    let target = full_file.unwrap_or_else(|| repo.into());
    if let Some(program) = find_program(cmd) { return spawn(editor_process(&program, &target, repo)); }
    #[cfg(target_os = "macos")]
    {
        let app = mac_editor_name(tool).ok_or_else(|| tr!("core-system-editor-launcher-wasnt-found", cmd = cmd))?;
        // Wait for Launch Services to confirm that the requested app was found.
        return open_mac_app(app, &target);
    }
    #[cfg(not(target_os = "macos"))]
    Err(tr!("core-system-editor-launcher-wasnt-found-choose-its", cmd = cmd))
}

#[cfg(target_os = "macos")]
fn mac_editor_name(tool: &str) -> Option<&'static str> {
    Some(match tool {
        "vscode" => "Visual Studio Code", "cursor" => "Cursor", "windsurf" => "Windsurf",
        "zed" => "Zed", "sublime" => "Sublime Text", "idea" => "IntelliJ IDEA",
        "webstorm" => "WebStorm", "rider" => "Rider", _ => return None,
    })
}

#[cfg(target_os = "macos")]
fn open_mac_app(app: &str, path: &str) -> Result<(), String> {
    let result = Command::new("/usr/bin/open").args(["-a", app, path]).output().map_err(|error| error.to_string())?;
    if result.status.success() { Ok(()) } else { Err(tr!("core-system-could-not-open", app = app, stderr = String::from_utf8_lossy(&result.stderr).trim())) }
}

fn spawn_terminal(mut command: Command) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0000_0010); // CREATE_NEW_CONSOLE
    }
    command.spawn().map(|_| ()).map_err(|error| tr!("core-system-could-not-start", program = format!("{:?}", command.get_program()), error = error))
}

/// Open a terminal app in the repository folder.
pub fn open_terminal(repo: &str, tool: &str, exe: &str, args: &str) -> Result<(), String> {
    if tool == "custom" {
        if exe.trim().is_empty() {
            return Err(tr!("core-system-choose-the-terminal-executable-in-preferences").into());
        }
        let mut command = Command::new(exe.trim());
        command.args(split_args(args, repo, "")).current_dir(repo);
        return spawn_terminal(command);
    }
    #[cfg(windows)]
    { spawn_terminal(windows_terminal(repo, tool)?) }
    #[cfg(target_os = "macos")]
    {
        return match tool {
            "default" => open_mac_app("Terminal", repo),
            "iterm" => open_mac_app("iTerm", repo),
            "warp" => open_mac_app("Warp", repo),
            "ghostty" => {
                let result = Command::new("/usr/bin/open").args(["-n", "-a", "Ghostty", "--args", &format!("--working-directory={repo}")]).output().map_err(|error| error.to_string())?;
                if result.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&result.stderr).trim().into()) }
            }
            _ => Err(tr!("core-system-choose-a-supported-terminal-in-preferences").into()),
        };
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if tool != "default" { return Err(tr!("core-system-choose-a-supported-terminal-in-preferences").into()); }
        let configured = std::env::var("TERMINAL").ok();
        let program = configured.as_deref().and_then(find_program).or_else(|| {
            ["xdg-terminal-exec", "x-terminal-emulator", "gnome-terminal", "konsole", "xfce4-terminal", "kitty", "alacritty", "wezterm", "xterm"].into_iter().find_map(find_program)
        }).ok_or(tr!("core-system-no-terminal-launcher-found-choose-one"))?;
        let mut command = Command::new(&program);
        match program.file_name().and_then(|name| name.to_str()) {
            Some("gnome-terminal" | "konsole" | "xfce4-terminal" | "alacritty") => { command.arg(format!("--working-directory={repo}")); }
            Some("kitty") => { command.args(["--directory", repo]); }
            Some("wezterm") => { command.args(["start", "--cwd", repo]); }
            _ => {}
        }
        command.current_dir(repo);
        spawn_terminal(command)
    }
}

/// Escape a value for Windows Terminal's own `;` subcommand separator.
#[cfg_attr(not(windows), allow(dead_code))]
fn wt_literal(value: &str) -> String {
    value.replace(';', "\\;")
}

#[cfg(windows)]
fn windows_terminal(repo: &str, tool: &str) -> Result<Command, String> {
    let mut command = match tool {
        "default" | "wt" if tool == "wt" || find_program("wt.exe").is_some() => {
            let mut command = Command::new("wt.exe");
            // Windows Terminal splits its own command line at `;` (new tab or pane), even inside
            // a quoted argument. `\;` is its escape for a literal semicolon in a folder name.
            command.args(["-d", &wt_literal(repo)]);
            command
        }
        "powershell" | "pwsh" => {
            let mut command = Command::new(if tool == "pwsh" { "pwsh.exe" } else { "powershell.exe" });
            command.arg("-NoExit");
            command
        }
        "gitbash" => {
            let program = git_for_windows_program("git-bash.exe").ok_or(tr!("core-system-git-bash-wasnt-found-next-to"))?;
            let mut command = Command::new(program);
            command.arg(format!("--cd={repo}"));
            command
        }
        "default" | "cmd" => Command::new("cmd.exe"),
        _ => return Err(tr!("core-system-choose-a-supported-terminal-in-preferences").into()),
    };
    command.current_dir(repo);
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn windows_terminal_treats_the_repository_as_an_argument() {
        for folder in ["R&D", "a^b", "100%", "x|y", "has space", "x;calc"] {
            let path = format!(r"C:\repo\{folder}");
            let command = windows_terminal(&path, "wt").unwrap();
            assert_eq!(command.get_program(), "wt.exe");
            assert_eq!(command.get_args().collect::<Vec<_>>(), [std::ffi::OsStr::new("-d"), std::ffi::OsStr::new(&wt_literal(&path))]);
            assert_eq!(command.get_current_dir(), Some(Path::new(&path)));
        }
    }
    #[cfg(windows)]
    #[test]
    fn batch_editor_receives_shell_characters_as_one_literal_file_argument() {
        let folder = tempfile::tempdir().unwrap();
        let launcher = folder.path().join("editor.cmd");
        std::fs::write(&launcher, "@echo off\r\necho %1\r\n").unwrap();
        let target = r"C:\repo\file&ver&.txt";
        let output = editor_process(&launcher, target, &folder.path().to_string_lossy()).output().unwrap();
        assert!(output.status.success());
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(text.contains(target), "{text}");
        assert!(!text.contains("Microsoft Windows"), "Filename executed as a shell command: {text}");
    }

    #[test]
    fn windows_terminal_semicolons_stay_in_the_folder_argument() {
        assert_eq!(wt_literal(r"C:\repo\x;calc"), r"C:\repo\x\;calc");
        assert_eq!(wt_literal(r"C:\repo\plain"), r"C:\repo\plain");
    }

    #[test]
    fn custom_tool_arguments() {
        assert_eq!(split_args("--new-window \"$REPO_PATH\" -g", r"C:\My Repo", ""), vec!["--new-window", r"C:\My Repo", "-g"]);
        assert_eq!(split_args("\"$FILE\"", "r", r"C:\a b\x.txt"), vec![r"C:\a b\x.txt"]);
        assert_eq!(split_args("", "r", ""), Vec::<String>::new());
        assert_eq!(editor_command("cursor"), Some("cursor"));
    }

    #[test]
    fn editor_launcher_checks_a_configured_path_without_starting_it() {
        let executable = std::env::current_exe().unwrap();
        assert_eq!(editor_launcher("custom", executable.to_str().unwrap()).unwrap(), executable.display().to_string());
        let missing = executable.with_file_name("gitcraft-intentionally-missing-editor.exe");
        assert!(editor_launcher("custom", missing.to_str().unwrap()).unwrap_err().contains("not found"));
        assert!(open_editor_sample("custom", missing.to_str().unwrap(), "").is_err());
    }
}


/// Parse quoted argument fields without running a shell or expanding variables.
pub fn argument_fields(text: &str) -> Result<Vec<String>, String> {
    let mut output=Vec::new();let mut current=String::new();let mut quote=None;let mut started=false;let mut chars=text.chars().peekable();
    while let Some(ch)=chars.next() {
        match ch {
            '\\' if quote != Some('\'') && chars.peek().is_some_and(|next| *next=='"' || *next=='\\' || (quote.is_none() && (next.is_whitespace() || *next=='\''))) => {
                current.push(chars.next().unwrap());started=true;
            },
            '\''|'"' if quote.is_none() => {quote=Some(ch);started=true;},
            '\''|'"' if quote==Some(ch) => {quote=None;},
            ch if ch.is_whitespace() && quote.is_none() => {if started {output.push(std::mem::take(&mut current));started=false;}},
            _ => {current.push(ch);started=true;},
        }
    }
    if quote.is_some() {return Err(tr!("core-system-custom-flags-contain-an-unclosed-quote").into());}
    if started {output.push(current);}Ok(output)
}


#[cfg(test)]
mod argument_field_tests {
    use super::*;
    #[test]
    fn quotes_windows_paths_and_values_without_a_shell() {
        assert_eq!(argument_fields(r#"--reference "C:\repos\reference repo.git" -c "user.name=Full Name" --no-tags"#).unwrap(),vec!["--reference",r"C:\repos\reference repo.git","-c","user.name=Full Name","--no-tags"]);
        assert_eq!(argument_fields(r#"--config='key=spaced value' --config "key=escaped \"quotes\"""#).unwrap(),vec!["--config=key=spaced value","--config","key=escaped \"quotes\""]);
        assert!(argument_fields("--reference \"unclosed").is_err());
    }
}


#[cfg(test)]
mod placeholder_tests {
    use super::*;
    #[test]
    fn inserted_paths_are_never_expanded_a_second_time() {
        let repo=r"C:\projects\$FILE workspace";let file=r"C:\files\$REPO_PATH document";
        assert_eq!(split_args("\"$REPO_PATH\" --file \"$FILE\"",repo,file),vec![repo,"--file",file]);
        assert_eq!(split_args("\"$REPO_PATH\"",repo,""),vec![repo]);
    }
}

/// Explicit stdin/stdout formatter. The caller supplies user preferences, never arguments
/// from the repository. No repository path or source file is passed to the process.
pub fn format_buffer(program: &str, args: &str, source: &str) -> Result<String, String> {
    let executable = Path::new(program);
    if !executable.is_absolute()
        || !is_executable(executable)
        || (cfg!(windows) && !executable.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")))
    {
        return Err(tr!("core-system-formatter-executable").into());
    }
    const LIMIT: usize = 1024 * 1024;
    if source.len() > LIMIT {
        return Err(tr!("core-system-formatter-input-limit").into());
    }
    let args = argument_fields(args)?;
    let dir = tempfile::tempdir().map_err(|error| error.to_string())?;
    let mut command = Command::new(executable);
    command.args(args).current_dir(dir.path());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let result = crate::read_jobs::run_formatter(
        command, source.as_bytes().to_vec(), LIMIT, std::time::Duration::from_secs(15),
    );
    if !result.ok {
        return Err(tr!(
            "core-system-formatter-failed",
            error = String::from_utf8_lossy(&result.stderr)
        ));
    }
    checked_output(source, result.stdout)
}

fn checked_output(source: &str, bytes: Vec<u8>) -> Result<String, String> {
    String::from_utf8(bytes)
        .ok()
        .filter(|out| !out.contains('\0') && (!out.trim().is_empty() || source.trim().is_empty()))
        .ok_or_else(|| tr!("core-system-formatter-invalid").into())
}

#[cfg(test)]
mod formatter_tests {
    use super::*;

    #[test]
    fn rejects_relative_programs_and_unusable_output() {
        assert!(format_buffer("formatter", "", "source").is_err());
        assert!(checked_output("source", b" \n".to_vec()).is_err());
        assert!(checked_output("source", vec![0xff]).is_err());
        assert!(checked_output("source", vec![0]).is_err());
        assert_eq!(checked_output("source", b"source\n".to_vec()).unwrap(), "source\n");
    }

    #[test]
    fn configured_formatter_reads_standard_input() {
        let program = if cfg!(windows) { "rustfmt.exe" } else { "rustfmt" };
        let Some(executable) = find_program(program) else { return };
        let source = "fn main(){let n=2;}";
        let formatted = format_buffer(executable.to_str().unwrap(), "--emit stdout", source).unwrap();
        assert!(formatted.contains("let n = 2;"));
    }
}
