fn main() -> std::io::Result<()> {
    build_info();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Explorer and shortcuts read the executable's icon before the window exists.
        let icon = "../../icons/icon.ico";
        println!("cargo:rerun-if-changed={icon}");
        winresource::WindowsResource::new()
            .set_icon(icon)
            .set("ProductName", "GitCraft")
            .compile()?;
    }
    Ok(())
}

/// The build facts About GitCraft shows: the commit, the date, the target and the compiler. A value
/// that can't be found is left empty, and the app shows it as unknown.
fn build_info() {
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    // Local builds follow the checked-out commit.
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/refs/heads");

    let commit = std::env::var("GITHUB_SHA").ok().filter(|sha| !sha.is_empty())
        .or_else(|| run("git", &["rev-parse", "HEAD"]))
        .map(|sha| sha.chars().take(12).collect::<String>())
        .filter(|sha| sha.chars().all(|c| c.is_ascii_hexdigit()))
        .unwrap_or_default();
    println!("cargo:rustc-env=GITCRAFT_COMMIT={commit}");

    let seconds = std::env::var("SOURCE_DATE_EPOCH").ok().and_then(|s| s.trim().parse::<u64>().ok())
        .or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs()));
    println!("cargo:rustc-env=GITCRAFT_BUILD_DATE={}", seconds.map(date).unwrap_or_default());

    println!("cargo:rustc-env=GITCRAFT_TARGET={}", std::env::var("TARGET").unwrap_or_default());

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    println!("cargo:rustc-env=GITCRAFT_RUSTC={}", run(&rustc, &["--version"]).unwrap_or_default());
}

/// The first line a program prints, if it runs and succeeds.
fn run(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()?.lines().next().map(|line| line.trim().to_owned()).filter(|line| !line.is_empty())
}

/// A Unix time as a UTC `YYYY-MM-DD` date (Howard Hinnant's civil-from-days).
fn date(seconds: u64) -> String {
    let z = (seconds / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
