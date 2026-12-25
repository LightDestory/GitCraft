# Testing GitCraft across desktop platforms

Use automated tests on each OS, then test the installed app in a real desktop session. The release workflow builds packages for all three platforms; the test workflow runs the suites on each OS. Neither replaces interactive validation.

For Git LFS cache cleanup, use a disposable repository with an old cached LFS object. Run **Review Git LFS Cache Cleanup** from the command palette and check the estimate. Cancel and confirm the object is still present. Reopen the review and confirm that a missing or unreachable backup leaves the cache intact. Repeat with a backed-up object and check that the working file is still present and older content can be downloaded again.
To test saved history filters, open **Filter commit history** in a repository with several authors and enough commits for more than one page. Enter two authors on separate lines and a UTC committer date range, then save the filter. Check both date boundaries, clear the filter, reopen the app, and apply the saved filter again. Check that a reversed range keeps the input available for correction and that another repository has its own saved filters.
To test image comparison, edit a tracked PNG to change both its content and dimensions. Open its diff and check the before and after dimensions. At 100%, drag either panel and check that the other panel follows. Switch to Overlay, compare at 0%, 50%, and 100% opacity, and use Fit to reset the position. Also open an added or deleted image and verify that the missing side is labeled.
In the in-app terminal, type a unique filename prefix and press Tab to complete it with the selected shell. Repeat with PowerShell and Git Bash on Windows. Enable **Tab moves focus out of the terminal** in terminal preferences and check that Tab stops editing the command line, Shift+Tab moves backward, and returning focus preserves the typed command.
To verify private patch sharing, use disposable changes and a sandbox GitHub repository that you own or administer. From **Patches > Share a private patch**, review the exact repository, branch and affected files. Cancel once, then confirm the upload and check that GitHub created only the new patch file. Try a public repository, an existing patch name, and a branch that moved after review. Each must fail before overwriting or uploading anything.
From **Help > Guided Sample Workflows**, open each sample and follow its instructions. Verify that the merge pauses with settings.txt conflicted, the stash stays available when popping conflicts with notes.txt, and the commit review can open checklist.md from the full tree. Close a sample, resume it from Help, and start a new one to check that it has fresh history and no remote.

## Ubuntu on a Windows development machine

For quick Linux development, use a separate Ubuntu 24.04 WSL 2 distribution with WSLg. From an administrator PowerShell terminal:

```powershell
wsl --install -d Ubuntu-24.04
```

Complete Ubuntu's first-run account setup. Follow Microsoft's [WSL GUI setup](https://learn.microsoft.com/en-us/windows/wsl/tutorials/gui-apps) if Linux windows do not open. Keep the checkout inside the Linux filesystem, such as `~/src/GitCraft`, rather than `/mnt/c`, for Linux filesystem behavior and file-watch performance. Install tools within Ubuntu; Windows installations of Rust do not replace Linux installations.

In Ubuntu:

```bash
sudo apt update
sudo apt install -y build-essential pkg-config curl git \
  libgtk-3-dev libxkbcommon-dev libwayland-dev libdbus-1-dev
mkdir -p ~/src
cd ~/src
git clone https://github.com/MystifiedSky/GitCraft.git
cd GitCraft
```

Use Git 2.38 or later. Install stable Rust using the [official Rust installer](https://www.rust-lang.org/tools/install), and Node.js 22.12 or later if you work on the release scripts. Reopen the terminal, verify `cargo --version` and `git --version`, then run the commands below from the cloned repository root. GitCraft draws with the GPU through Vulkan, Metal, DirectX 12 or OpenGL; under WSLg it uses OpenGL.

WSLg is useful for everyday development. Also test packaged releases in a full Ubuntu Desktop VM or physical Linux desktop to check menus, file dialogs, notifications, credential storage, terminal behavior, and desktop installation. Use a disposable VM with a snapshot for package and updater testing. CI currently uses Ubuntu 22.04 as the Linux release build baseline; testing 24.04 additionally checks a newer desktop environment.

## macOS

Use a Mac, a remote Mac you can access interactively, or a macOS VM hosted on Apple hardware. GitHub's macOS runners provide automated build/test feedback; an interactive Mac session is still needed for desktop checks.

Install Apple's command-line developer tools:

```bash
xcode-select --install
```

Install stable Rust, clone the repository, and use the same build/test commands below. Verify Apple silicon and Intel separately before declaring both fully validated. The release pipeline compiles a universal app, while the test job runs on the runner's native architecture.

## Build and run the checks

From the directory containing `Cargo.toml` on each OS:

```bash
cargo test --locked --workspace -- --test-threads=1
cargo test --locked -p gitcraft headless_ -- --test-threads=1
node --test scripts/changelog-release.test.mjs scripts/changelog-fragments.test.mjs
cargo run --locked
```

The `headless_` filter runs the native UI regressions used by the required GitHub check named
`Headless browser regressions`. On Linux that job covers the headless cases and the rest of the
Linux suite skips them. Windows and macOS CI use `cargo nextest run --locked --workspace --test-threads 4`
to give each test its own process, then run Rust documentation tests separately.

The app is in [crates/gitcraft](crates/gitcraft), its back end in [crates/gitcraft-core](crates/gitcraft-core) and its interface text in [crates/gitcraft-l10n](crates/gitcraft-l10n). Take a picture of the window without touching your preferences with `cargo run --locked -- --screenshot shot.png --theme light`; `--shot-view` shows a particular view first and `--language` shows another interface language (see `--help`).

#### Scripted screenshots without a display

Use a disposable local repository with sample history, an edited file and no private data. The example runs the real interface with in-memory preferences. Input can edit files or trigger Git operations. Review scripts before running them. Automatic graph pull request lookups, avatars and auto-fetch are disabled for this run. A script can still explicitly start network operations.

Screenshots capture the display and never save editor text. Save changes during replay if needed. Unsaved edits block switching file presets and cause a nonzero exit at shutdown. Pass `--discard-edits` immediately after the output directory to explicitly allow losing temporary edits at exit. Pass `--theme light` (or `dark-hc`, `light-hc`) after that to capture another theme; the default is `dark`.

```sh
cargo run --locked --example ui_shot -- ./demo ./pictures shot view:palette type:open wait:150 shot key:Escape view:split wait:500 shot
```

Each `shot` writes a new 1440 by 900 PNG in the output directory, starting with `shot-001.png`. Use a fresh directory each run. To refresh the README, inspect the first image and copy it to `docs/images/gitcraft-desktop.png`. For the README comparison, use `view:split wait:500 shot` on a changed file and save the result as `docs/images/gitcraft-split.png`. For `docs/images/gitcraft-blame.png`, ensure the first unstaged change is a tracked text file with committed lines, then use `view:file wait:500 shot` and locate **Inline Blame** in the capture. Replay the script with a click on that button followed by `wait:500 shot`. Check the final capture for annotations before copying it; if they are missing, increase the post-click wait and try again. Check all three images for private data. The CPU renderer draws egui meshes and skips native window decorations. Font rendering can differ from a GPU capture.

- Use `click:100,80` or `rclick:100,80` in screenshot pixels from the top left, even after zooming. Use `move:100,80` to move the pointer without clicking, for example to capture a hover state.
- Use `key:Escape`, `key:Cmd+Shift+P` or `type:text` to send input. Quote a whole step containing spaces.
- Use `wait:500` for a half-second of frames when loading data. A wait can last up to 60 seconds.
- Use `view:palette`, `view:history`, `view:blame`, `view:file`, `view:diff`, `view:inline` or `view:split` for preset views. History and blame need a tracked file. File and diff views need a working change.

The Rust suite uses disposable repositories. Run it serially because some tests change process-wide runtime preferences. Live AI tests are ignored by default and require explicit local setup. Fixtures must not depend on your Git configuration: to check, run the suite with `GIT_CONFIG_GLOBAL` pointing at a file that sets `core.autocrlf = true`, as many Windows machines do.

In **Preferences → AI**, select **OpenAI-compatible endpoint** and enter a custom URL. Switch among Ollama, LM Studio and llama.cpp and verify that each shows its own default address. Use **Fetch Models** with a running test server. Change a model, switch to ChatGPT and back, then confirm that the selected server, URL and model are restored. Check that ChatGPT retains its CLI path, configuration folder and model and shows no server presets. On Linux, save an API key, restart GitCraft and the desktop session, and verify test connection still succeeds without entering the key again. With a signed-in Codex CLI, run `cargo test --locked -p gitcraft-core live_codex_models -- --ignored` to check model discovery without sending a prompt.

When checking rollback, use a disposable operating system account with a test credential store and mock servers. A separate GitCraft profile alone does not isolate system credentials. Record the original Custom URL (A), then select LM Studio or llama.cpp. An older version should see an empty Custom URL. Do not fetch models or send requests while testing the downgrade. Switching back without editing the URL should recover the preset. If you enter another Custom URL (B) in the older version, B should stay selected on return and the preset should remain available.

**Before reconnecting after a downgrade**, pause AI use in every window. Older versions share one key per provider across its URLs. The current version still uses that shared key for the original URL and keeps separate keys for edited URLs. A change in an older version can therefore affect A even when B was selected.

1. If you changed a key in an older version, clear the shared key there with **Remove Key** before leaving that version. Wait for confirmation and close the older version. On Linux, an older build clears only the kernel keyring and cannot remove AI or integration keys already moved to the Secret Service; remove those keys in the current build before returning to the older one.
2. In the current version, select the original provider and URL A. Remove its key or save a key intended only for A. Wait for confirmation. If you cannot identify the original URL or verify that the shared key was cleared, keep AI disabled until you can verify it.
3. Separately select B and each other affected URL or preset in the current version. Remove its saved key or save the correct key for that destination. Confirm each action. Never copy B’s key to A.
4. Only after checking both the shared and separate keys, use **Fetch Models** or **Test Connection**. In the disposable test, verify that each mock server receives only its own test credentials.

**If a key change fails or is interrupted**, the URL may already have changed while that destination’s previously saved key remains active. Pause AI use in all windows. Check the destination, repeat Save or Remove Key there and wait for confirmation before reconnecting. To test this with disposable settings, change the server in one window while another has a key edit pending. Verify that a stale save warns you and that retrying against the intended URL succeeds.

To smoke-test GitHub Copilot, install the current Copilot CLI, select **GitHub Copilot subscription** under **Preferences → AI**, and use **Sign in with GitHub**. Fetch the model list, then run **Test Connection**. With the signed-in CLI on `PATH`, `cargo test --locked -p gitcraft-core live_copilot_connection -- --ignored` checks discovery, model listing, and a small structured request that uses your Copilot allowance.

Only one GitCraft window runs per user: a second launch hands its folder or `gitcraft://clone?url=` link to the running one and exits. Build first (`cargo build --locked`), then use the same disposable profile for both launches of the built program, first with `repo-a` and then `repo-b`. On Linux, isolate `HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `XDG_DATA_HOME`, and a private `XDG_RUNTIME_DIR` as described in [Linux XDG storage and migration](#linux-xdg-storage-and-migration); the private runtime also keeps the test separate from your usual running instance. On Windows use a disposable `LOCALAPPDATA`, and on macOS a disposable `HOME` with `LOCALAPPDATA` unset (it takes precedence when set), with the usual application closed. Don't use `cargo run` with a changed `HOME`: rustup cannot find the installed toolchain unless `RUSTUP_HOME` and `CARGO_HOME` still point at their original locations. The second launch exits at once and `repo-b` opens as a tab in the first window. `--new-window` opens a separate window instead.

To package the app locally, install the packager once with `cargo install cargo-packager --locked --version 0.11.8`, then run `cargo build --release --locked -p gitcraft` and `cargo packager --release -p gitcraft --formats <formats>` (after a `--target` build, pass the same `--target` to the packager: 0.11.8 ignores `--binaries-dir`, and a relative `--out-dir` is read from `crates/gitcraft`): `nsis` or `wix` on Windows, `app` or `dmg` on macOS, `deb` or `appimage` on Linux. For an RPM, install `cargo install cargo-generate-rpm --locked --version 0.21.1` and run `cargo generate-rpm -p crates/gitcraft`. Published updater artifacts are built separately by the signed release pipeline; a local build alone does not verify the published update flow.

On Windows, run `./scripts/check-windows-icon.ps1 -Executable target/debug/gitcraft.exe` after a
debug build to verify that Windows can extract the executable icon used by shortcuts and Explorer.
The release workflow checks this for both Windows architectures.

On Windows, run `./scripts/check-msi-upgrade.ps1 -Directory <msi-output-directory>` to verify
that a newly packaged MSI recognizes the existing GitCraft MSI. In a disposable Windows VM,
install the previous public MSI, then run the new MSI with a higher version and verify that
GitCraft launches and Windows lists one installation.

### Benchmarks

`GITCRAFT_BENCH=<file>` turns on a probe that writes when the first populated graph is drawn, and `GITCRAFT_BENCH_SCROLL=<frames>` then scrolls the graph and writes frame times ([bench.rs](crates/gitcraft/src/app/bench.rs)). [scripts/benchmark.py](scripts/benchmark.py) runs a build against a repository made with [scripts/benchmark-repo.py](scripts/benchmark-repo.py), each launch with an empty `HOME`:

```sh
python3 scripts/benchmark-repo.py /tmp/gc-large 50000
cargo build --release --locked -p gitcraft
python3 scripts/benchmark.py native 7 /tmp/gc-large -- target/release/gitcraft
python3 scripts/benchmark.py scroll native 1500 /tmp/gc-large -- target/release/gitcraft
```

To compare with another build, give the runner that build's command; it needs the same probe lines. Compare builds on the same machine, with the same repository, after a warm-up launch.

The runner also works on Windows (`python scripts\benchmark.py native 7 C:\gc-large -- target\release\gitcraft.exe`). Each launch there gets empty `LOCALAPPDATA`, `APPDATA` and `HOME` folders and runs in a job object, so it also reports how many processes the build started (Git and its helpers included) and their CPU time until the graph was ready. Memory is the working set and private bytes; PSS is Linux only.

For other shapes of repository, give `benchmark-repo.py` a profile (`small`, `medium`, `large`, `huge`, `history-stress`, `wide-tree`, `many-refs`, `binary` or `dirty`) and change any part of it with an option, such as `--files`, `--depth`, `--branches`, `--tags`, `--skew` (commits dated before their parent) or `--dirty`. The same options and `--seed` give the same history. `python3 scripts/benchmark-repo.py --help` lists them all.

```sh
python3 scripts/benchmark-repo.py /tmp/gc-stress --profile history-stress --commits 100000
```

### Large editor and diff checks

Run `cargo test --locked -p gitcraft --bin gitcraft editor_scale_ -- --test-threads=1 --nocapture` on Windows, Linux or macOS. These tests are part of the normal desktop suite. They generate their own inputs in memory and need no working repository.

- The index fixture covers one million UTF-8 lines with alternating LF and CRLF endings and no final newline. It checks the number of sparse anchors and verifies 10,006 lookups, including the end of the file and the first stride boundary.
- The comparison fixture changes three of 100,000 lines. It checks the split row indexes, navigation and folded regions on both sides.

For a timing comparison, run once to warm up, then record the median of five runs on the same idle machine and build profile. Compare index construction, verified lookups, diff construction and folding separately. These timings exclude fixture construction and do not measure rendering. CI checks the results and storage bounds without depending on runner speed.

### Back-end benchmarks

[backend_bench](crates/gitcraft-core/examples/backend_bench.rs) times the Git back end without a window, on Windows, macOS and Linux. Each workflow makes the calls the window makes for it: `open` (opening a tab, or a full refresh after a branch moves), `status` (a refresh after a file edit), `page` (the next page of history), `select` (clicking a commit), `details`, `stats` (the CHANGES column for a screen of rows), `diff-commit` and `diff-unstaged` (opening a file's diff), `blame`, `file-history`, and the Rust-only `layout` and `parse`. For each it prints the latency (median, p95, p99 from 50 samples, mean and standard deviation), the Git commands it started (from `GIT_TRACE2_EVENT`), and, where the platform allows, every process started including console hosts and hooks, the CPU time of all of them and peak memory (a job object on Windows, `/proc` on Linux).

```sh
cargo build --release --locked -p gitcraft-core --example backend_bench
target/release/examples/backend_bench /path/to/repository --runs 20 --warmup 3
```

[scripts/benchmark-backend.py](scripts/benchmark-backend.py) compares builds: build the example in each checkout (to measure an older checkout, copy the file into it and build it with `RUSTFLAGS="--cfg backend_bench_old_core"`; there it can't wait for the housekeeping an open starts, or report trace lines it couldn't write), then run the builds in turns, in a shuffled order each round, and pool the samples. The first build is the baseline:

```sh
python scripts/benchmark-backend.py --out results/my-change --repo /path/to/repository \
    --build main=../main/target/release/examples/backend_bench --build change=target/release/examples/backend_bench
```

The output folder gets every raw record (`raw.jsonl`), `summary.csv` and a Markdown table for the PR (`comparison.md`). Run nothing else on the machine meanwhile, and don't treat small differences on shared CI machines as evidence. Every `open` the runner times is a refresh of a repository already read; each record's `first_open_ms` is the benchmark's own first open, in a process that has read nothing yet, so run the benchmark several times (`--runs 1 --warmup 0`) to compare cold opens.

To see where one Git process spends its time, set `GITCRAFT_GIT_TRACE=<file>` for GitCraft or the benchmark: every Git process started through `git::run`, the read limit or the fetch, push and clone jobs appends a JSON line with its command, the time it waited for the read limit (`queued_us`), took to start (`spawn_us`), ran until its exit was noticed (`run_us`) and took to hand over its output (`drain_us`). Jobs never wait for the read limit, so their `queued_us` is 0. A few short checks that start Git directly, such as the credential helper probe and the discard safety hash, are not recorded. The lines name folders and redacted commands, so keep the file private (on macOS and Linux a new file is readable by its owner only). A separate thread writes them: if the file stops accepting data, lines are dropped rather than holding up Git, and the next line written counts them in `dropped`.

Benchmark a repository no GitCraft window has open: like any GitCraft open, the benchmark's opens clean up replay files GitCraft left behind, and they can't tell whether another GitCraft process is starting a rebase in that repository.

## Choose the right checks

| Change | Start with | Evidence to include in the PR |
| --- | --- | --- |
| Git reads or writes | An existing Rust fixture near the operation or in [crates/gitcraft-core/src/regressions.rs](crates/gitcraft-core/src/regressions.rs) | The starting repo state, the action, and the resulting refs, staged changes, or working files that matter to the fix |
| Interface logic or layout | The nearest test in [crates/gitcraft](crates/gitcraft), and a `--screenshot` picture in the dark and light themes | The test and outcome, with before and after screenshots for visible changes |
| Native windows, file dialogs, launchers, credential storage, or updater behavior | A [desktop smoke test](#desktop-smoke-test) on the affected platform | The OS, architecture, package or build tested, and repeatable steps |
| Interface text | `cargo test --locked -p gitcraft-l10n -- --test-threads=1`, then the changed screen with `--language pseudo` to see text that didn't come from a catalog | The test outcome and the screen you checked |
| Documentation or translations | Follow the steps, or run `cargo run --locked -- --language <code>` and open the changed screens. See [docs/TRANSLATING.md](docs/TRANSLATING.md#translate) | The command, screens, or links you checked |

For a bug fix, reproduce the original failure when practical and keep the fixture as small as possible. Prefer a disposable repository with synthetic files and a local remote. For example, the [stash regression](crates/gitcraft-core/src/regressions.rs) checks the live index and unselected work after a stash. If you cannot reproduce a platform-specific report, state the gap in the PR so a reviewer can verify it.

## Desktop smoke test

### Linux XDG storage and migration

Run `cargo test --locked -p gitcraft-core paths:: -- --test-threads=1` for directory selection, destination precedence, backup recovery, interrupted imports, concurrent processes, and private runtime directories. Run `cargo test --locked -p gitcraft-core --test xdg_storage -- --test-threads=1` to verify the production storage paths across separate launches: imported Undo followed by Redo after restart, settings edits, agent-hook events read by another process, and new sample repositories with a working local origin.

The same suites cover ordered/deduplicated destination locks, source ownership/write permissions, no-source decisions, source-alias retargeting, concurrent first imports, and interruption between journal/config/state phases. Undo coverage includes restart, rename/alias, a reused pathname, full copies containing the owner ID, simultaneous owner creation, corrupt IDs/snapshots, and preserved objects after Git GC. Run `cargo test --locked -p gitcraft-core agent_status:: -- --test-threads=1` for hook rebinding and comment preservation. Benchmark comparisons with `GCBENCH_SETTINGS` seed identical documents at both the XDG and pre-XDG locations inside the disposable home.

Run `cargo test --locked -p gitcraft --test startup -- --test-threads=1` for real CLI forwarding with an unusable unused profile, a blocked primary with a live waiting secondary, and failed preparation releasing its reservation without acknowledging the launch. `GITCRAFT_TEST_EXECUTABLE` can select a previous built executable for before/after reproduction. Unit tests in `instance.rs` cover explicit publication after successful preparation; settings tests cover bounded GUI recovery and preservation of current/in-memory documents and unreadable on-disk pairs.

After `cargo build --locked -p gitcraft`, test `target/debug/gitcraft` from the checkout root in a disposable profile. Set `HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `XDG_DATA_HOME`, and `XDG_RUNTIME_DIR` to separate absolute paths beneath a temporary directory; unset `LOCALAPPDATA`. Create the runtime directory and a separate `TMPDIR` beneath that fixture with mode `0700`, and pass the same environment to the GUI and hook processes. Use `--new-window` so an existing desktop instance cannot take over the launch.

Allocate a fresh disposable profile for each independent import scenario below; it must start without previous `.legacy-*-migrated`, `.legacy-import-*.json`, or old development `.legacy-*-selected` records. Reuse a profile only for a deliberate relaunch/resume check. Give legacy directories mode `0700` and preference/history files mode `0600`, independently of the shell's umask. Close older GitCraft versions before importing; their lock files are not a migration coordination mechanism.

1. Seed `HOME/GitCraft/settings.json` with synthetic preferences, profiles, drafts and an unknown JSON field, and keep a byte-for-byte copy. Include a valid `settings.json.bak`, window placement, and undo history from a disposable repository.
2. Launch and close GitCraft. Verify settings and their backup under the XDG config directory, placement and undo history under the state directory, and unchanged legacy files. Confirm preferences and window placement are restored and Undo still works in the disposable repository.
3. In that same profile, modify the new preferences, relaunch, and verify the old files do not replace them. Then use two fresh profiles for destination precedence: seed existing destination preferences in one, and only a destination backup in the other, before either first launch. Both must take precedence over their legacy fixtures.
4. Use a fresh profile for a damaged legacy primary with a valid backup, and another fresh profile for a legacy backup without a primary. Verify recovery and preservation of the original bytes.
5. In a fresh profile, open the bundled sample and verify it uses the XDG data directory without creating `HOME/GitCraft`.
6. Open the disposable repository in the GUI and set `REPO` to its absolute path. Send an event using that path and the same built executable/environment:

   ```sh
   payload=$(python3 -c 'import json,os,sys; print(json.dumps({"session_id":"xdg-check","cwd":os.path.realpath(sys.argv[1]),"hook_event_name":"UserPromptSubmit"}))' "$REPO")
   target/debug/gitcraft --agent-event claude "$payload"
   ```

   Verify the event is under the private runtime directory and is visible for that repository in the GUI. For the fallback check, restart both the GUI and the hook with `XDG_RUNTIME_DIR` unset and the same private `TMPDIR`; verify the shared per-user fallback reported on stderr.
7. Use a fresh profile for each of the unset, empty, and relative persistent XDG-variable cases. Verify the standard paths beneath the disposable `HOME`. Keep the runtime variable valid for these checks.

Run the integration suite with both umask `0022` and `0002`. The fixtures set their own safe permissions; production validation stays enabled. The suite also exercises the explicit legacy-pin retirement procedure from the storage guide and verifies that active Undo and another legacy owner's objects survive garbage collection.

See [storage and migration](docs/STORAGE.md) for the expected layout and rollback behavior. Screenshot mode intentionally skips preference migration.

### Self-hosted Forgejo

1. In Preferences > Integrations > Forgejo (Self-Hosted), enter a disposable instance's public HTTPS URL with a reverse-proxy path. Generate a token and confirm the token page stays under that path. Save the token and enter the account username for HTTPS Git operations.
2. Clone a repository from the hosted list and open its pull requests and issues. Verify the repository, branch, and tag links use the same instance path. Repeat with the SSH clone URL if SSH is enabled.
3. Create a disposable repository under the same integration and verify its HTTPS remote keeps the proxy path.

### macOS repository tabs and terminal

1. Open the sample project and two more repository tabs. Try **Ctrl+Tab** and **Ctrl+Shift+Tab** to move forward and back. Also try **⌘+Shift+]** and **⌘+Shift+[**.
2. Return to the sample and press **Ctrl+&#96;** twice. Check that the built-in terminal opens and hides. Restore default bindings before testing if you customized them.
3. Record the GitCraft version, macOS version, keyboard layout and result for each shortcut. The automated `sample_repository_tab_and_terminal_shortcuts` test sends egui key events to the app dispatcher. Physical keyboard and operating system behavior need a separate manual check.

[Automated check on macOS 26.7.3 (25G342)](https://github.com/ThyMystifiedSky/GitCraft/actions/runs/49081932839/job/150978709814) passed with GitCraft 0.1.0 (source build `d901909`). Both tab shortcut pairs cycled the open repositories and the terminal shortcut opened and hid the panel. The runner used simulated key events with no physical keyboard layout.

### Mixed-DPI commit graph

1. Use two displays with different scaling values. Open a repository with enough commits to scroll. Note a commit subject and short ID. Record the GitCraft build, operating system and both display scales. Leave app zoom unchanged throughout.
2. Keep the graph open. Perform **all** the checks in step 3 on display A, then move the window fully onto display B and repeat step 3 there. Move it back to A and repeat step 3 once more.
3. Let the window settle. Inspect text, commit markers and graph lines at native resolution for blur. After scrolling, hover the middle of a known row. Compare the highlighted subject with the one under the pointer. Repeat near the top and bottom. Click a row and compare its ID and subject with Commit Details.
4. Report sharpness and hover alignment separately for each direction. A simulated resize alone cannot verify a physical display change.

On Windows 11 Pro, GitCraft `8c2f5a46` ran on two physical displays at 100% and 150% with a 48-commit fixture. The check used native window moves and synthetic Windows pointer messages. The following results cover middle rows in repeated runs.

| Display | Graph sharpness | Hover alignment |
| --- | --- | --- |
| 100% before moving | Pass | Pass, Update garden 36 |
| 150% after moving | Pass | Pass, Update garden 37 |
| 100% after returning | Pass | Pass, Update garden 30 |

Commit Details matched `1088cd` for Update garden 30 on return. The automated clicks did not consistently open Commit Details at 150%, so that additional click check remains unverified.

### Linux file reveal

1. In a disposable repository, change a tracked file inside a subfolder. Right-click it under **Unstaged Files** and choose **Open in File Manager**. On a desktop with an `org.freedesktop.FileManager1` handler, check that the file manager reveals and selects the file.
2. Repeat on a disposable desktop environment with no FileManager1 handler and a working default directory opener. Check that GitCraft opens the file’s containing folder.
3. Record the distribution, desktop environment, file manager, whether FileManager1 was available, and what appeared in each case.

Recorded results:

| Date | GitCraft | Distribution and desktop | File manager | FileManager1 | Result |
| --- | --- | --- | --- | --- | --- |
| 2026-12-03 | 0.1.0 debug build | Ubuntu 24.04.5 LTS, Xvfb with Xfwm4 | Thunar 4.18.8 | Yes (D-Bus activated) | Thunar opened `docs/guide/` with `notes.txt` selected. |
| 2026-12-03 | 0.1.0 debug build | Ubuntu 24.04.5 LTS, Xvfb with Xfwm4 | Thunar 4.18.8 through `xdg-open` | No (session bus without the service) | Thunar opened `docs/guide/` with nothing selected. |

### Deleting a branch and its remote branch

1. In a disposable repository with a disposable remote (a local bare repository works), push a branch with an upstream. Right-click it in the graph or the left panel and choose **Delete <branch> and <remote>/<branch>…**, then **Delete Both**. Check that the local and remote branches are gone and that **Undo** restores the local branch.
2. Make that remote's `HEAD` point at a second pushed branch (`git --git-dir <remote> symbolic-ref HEAD refs/heads/<branch>`) while the clone's `refs/remotes/<remote>/HEAD` still names another branch. Choosing the combined deletion for the second branch must refuse and leave both branches.
3. Open the menu, change the branch's upstream from a terminal, then confirm. Nothing must be deleted. Repeat with the remote unreachable: nothing must be deleted either.

### Git and SSH authentication dialogs

- Run `cargo test --locked -p gitcraft --bin gitcraft askpass` and `cargo test --locked -p gitcraft-core askpass`. These use synthetic prompts and dummy data. No server or credentials are needed.
- In a disposable environment with test accounts, check that prompting is limited to foreground network jobs. Cancel an HTTPS prompt and verify the operation stops without replay. With a credential helper configured, confirm Git can use the helper as usual. Without one, check the password field is masked. On a Git installation with credential-cache support, repeat a successful fetch in the same tab and verify there is no second prompt. Close and reopen the tab or forget all passwords and verify Git asks again. Run `cargo test --locked -p gitcraft-core tab_cache` for an offline check with dummy answers. Add `-- --include-ignored` to exercise a 32-second delay before the first approval. GitCraft only offers HTTPS entry when the prompt unambiguously matches an origin derived from the explicit clone or network URL or the effective Git remotes.
- In an isolated SSH fixture, compare the new host fingerprint with an independent trusted source before accepting it. Verify Cancel leaves the host untrusted, and a changed key is refused under OpenSSH's normal host checking. Do not modify production known hosts or use live credentials for testing.
- Check that the server challenge warns against entering a private key passphrase. A challenge with no trailing punctuation is supported when OpenSSH supplies the user and host. Unattributed challenges and local key-unlock prompts are declined. Verify that submitting a blank SSH response differs from cancelling. Check that a host with "fingerprint" in its name can request a password.
- Overlap a manual clone and a workspace clone using disposable fixtures. Cancel one from the status bar and confirm the other continues and can still be cancelled.

### Repository, history, and diff workflows
- In a public GitHub repository with a commit attributed to a work email, check the graph shows the matching author picture. For GitLab check an uploaded user picture and a user without an upload. The latter should show initials if Gravatar has no real picture. Restart offline to check cached pictures. Enable **Display author initials and generic remote icons instead of avatars** and verify initials replace all pictures.

- In a disposable repository, start with two committed lines, `unchanged` and `old`. Replace `old` with `staged` and stage the file. Replace `staged` with `changed` and insert `inserted` at the top. Keep the original `unchanged` line between the insertion and the replacement so Git reports two edit blocks. Open File view with the minimap enabled. Check the replacement has a blue left marker and both right lanes. The insertion should have a green left marker and only the outer right lane. Start a draft and confirm the Git lanes disappear. Scroll a long file and verify the markers follow the text.

- In Launchpad, verify the signed-out state. Load results from two test providers and make one return a permission error. Confirm the successful rows remain visible, the error names the affected provider, and **Retry** reloads that provider. Apply a search for an absent title to verify the filtered empty state.
- Load pull requests with passing, pending, failing, and unavailable checks. Confirm the check labels remain visible in a narrow window. Click a label with a check details URL and verify it opens the check. Click the title and verify it opens the pull request.
- Open a review with a replacement and comments on both sides. Check each comment appears once beside its line, while older or unavailable lines remain below the patch. Type a draft without posting and switch between lines and files. Check the draft follows its line. Mark two files as reviewed, unmark one and verify the local counter. Close GitCraft, reopen the same review and verify only the marked file is checked. Check a different repository with the same PR number and file name starts unchecked. Unmark the file and reopen to verify the mark stays cleared. Refresh after the PR source changes and verify the counter resets. Repeat after retargeting to a different base at the same source SHA. Confirm the old inline draft is no longer attached. Check a GitLab note with missing or older diff references appears below the patch.
- Load three stacked pull requests, a similar branch in another repository, and a fork. Verify **View Stack** lists only the matching parent and dependents. Review a GitHub base change, cancel it, then advance one of the reviewed branches before confirming to check stale-data handling. Use a disposable repository for any applied base change.
- In Launchpad, group by reviewer with fixture rows covering two people, a team, an empty reviewer list, and unavailable reviewer data. Search by reviewer name and verify the resulting rows. Select a workspace to limit the same groups to its repositories.
- Open the Launchpad row actions with the ellipsis or a right-click. Verify **Copy Link** copies the pull request URL, **Check Out** names the destination repository, and Cancel preserves the current branch. Change the destination remote while confirming and verify checkout stops. Use the pull request review view to review the target before merging.
- Pin a pull request and snooze an issue from their row menus. Verify the pinned group and Snoozed list after restarting. Move the issue back to Active. Snooze a pull request until updated and load a newer timestamp to bring it back.

- In Launchpad, set a search, choose repository grouping and compact density, and save the view. Change the controls, reopen the saved view after restarting GitCraft, and check that all controls are restored. Rename it and verify another profile has its own saved views. Delete it and confirm other views remain.

- Open two disposable repositories, including one with a linked worktree and staged plus unstaged changes. In Launchpad, choose **Local Work** while signed out. Verify counts, branch filtering, and navigation back to the working changes. Use a local remote to verify successful, overdue and failed fetch states.

- In Launchpad with a connected GitHub account, verify review requests, requested changes, blocked checks, and ready PRs appear in their groups. Confirm missing check data appears under **Status unavailable**. Filter by provider, workspace, role, and label, then refresh. Rows should remain visible during refresh. Open a PR for an open matching repository and verify the native review view. Try a PR for a repository without an open tab and verify it opens in the browser.
- Create successful and failed actions in two disposable repos, then open **Activity Log**. Filter by repository, operation, and result. Verify **Copy Summary** contains only matching timestamps, operation names, and outcomes. Run `cargo test -p gitcraft shareable_activity` and `cargo test -p gitcraft-core log_` to check the export and existing log behavior.

- Pull upstream changes with an overlapping local edit and choose **Stash and Pull**. In **Activity Log**, verify the stash, pull, and reapply steps appear in order. **Open Conflict** should open the unresolved file. After saving a resolution, reopen Activity Log and use **Review Stash** to open the retained stash.
- In a disposable clone, create an untracked file with the same path as a file just committed upstream. Pull and choose **Stash and Pull**. Verify the branch advances and the working file contains the upstream version. In **Activity Log**, choose **Review Stash**, then **Create Branch from Stash**. Verify the recovery branch starts from the original commit, contains the local version, and leaves the saved copy in Stashes. Repeat with an ignored local path also occupied upstream and verify the retry stops with the ignored content intact. With `submodule.recurse=true`, verify a newly added submodule initializes when automatic submodule updates are enabled. Run `cargo test --locked -p gitcraft-core stash_and_pull` for the collision, restoration, submodule and failed-fetch cases.
- Fetch a local fixture remote and hover the toolbar branch and its graph badge. Verify the tooltip distinguishes local tracking status from fetch results. Temporarily move the fixture remote out of reach, try Fetch again, and check the new failure appears without replacing the last successful fetch time.
- With a branch checked out in a linked worktree, open **Branch Actions** from the command palette. Choose the source and target using only the keyboard. Verify merge and rebase describe the affected worktree and canceling leaves both refs unchanged. Drag the same branch onto the same target and check that the same operations and worktree details are offered.
- Open **Add a remote**. Attach an existing disposable bare repository and confirm Git only adds its URL. Select an unlinked hosting service and verify it offers **Connect Account**. With a connected test account, review the namespace, visibility, branch and exact commit before creation. Change the branch tip after opening the review and verify the create request is refused.

- Open Clone and Create at a narrow window size using a long parent path. Verify the path ends stay visible and hovering shows the full destination. In Clone, switch Shallow Clone between Commit depth and Since date, try a zero depth, then enable Blobless clone with Sparse Checkout off. Verify the fields, Browse button, and Clone Repository stay reachable.
- Set a profile pull mode, then select a different mode in Repo-Specific Preferences under **Pull and Checkout**. Verify the source and effective value, restore inheritance, and confirm the profile value is used. Remove that profile override and confirm the application default. For autostash, set `pull.autoStash=false` and `rebase.autoStash=true` in a disposable repo and verify the effective value and the source.

- Open Preferences and start editing a field. Use **Search preferences** to find `auto fetch`, `global signing`, and `rebase autostash` with a repository open. Follow a result using Enter and verify the earlier edit is retained when you return.
- Stage one file, edit a second tracked file, and create a new file. Check the staged and unstaged counts near the Commit button. Type drafts in Commit and Stash and switch tabs to verify they remain separate. Stash **Tracked changes only**, confirm the new file stays, and pop the stash to check the index is restored. With only the new file remaining, check that the Patch button is disabled.

- Set a repository-local author, SSH signing format, and test signing key in a disposable repo. Expand **Commit options** and verify they match Git. Toggle **Amend previous commit** and check that it shows the previous commit author. Leave signing enabled for the preview without attempting a signed commit with the test key.
- Run `cargo test -p gitcraft-core repository_scan`. In Repository Management, use **Scan Folder** on a disposable tree with nested repos, linked checkouts, and a filesystem link. Verify the primary repo is offered once, the link target is skipped, and clearing a row keeps it out of Favorites. Cancel a scan and confirm it does not update Favorites.

- Open Repository Management with a clean repo, a repo with changes, and a missing saved folder. Confirm the work counts, last check time, and the missing-folder explanation. Change a fixture file, click **Refresh status**, and verify the count updates. During a pull or fetch, verify the corresponding row shows that Git is busy.
- Run `cargo test -p gitcraft open_pr_` to verify the graph can reach pull requests beyond the first provider page, shares concurrent reads for one provider repository, limits requests, and ignores invalidated replies. With a connected repository and a linked worktree, open both graphs and verify existing PR badges remain while a refresh runs.
- Run `cargo test -p gitcraft closing_comparison`. Select a commit, Ctrl-click another, and close the comparison using Escape from the graph. Then right-click another commit and compare it with the working directory. Open a file in that comparison, close the comparison from the details pane, and confirm the original commit is selected.
- Run `cargo test -p gitcraft merge_parent_switch`. In a disposable two-parent merge with different changes on each side, open a file changed against both parents. Switch **Compare with** in the details pane and verify the file stays open and its old content and the changed-file list update. Repeat with **Include unchanged files** selected.
- Run `cargo test -p gitcraft commit_search_traverses`. In a repo with matches on both sides of the initial history page, scroll partway down and open Search Commits. Press Enter to reach a match on the next page, then Shift+Enter to go back. Verify the match count and that Escape restores the earlier graph viewport.
- Open a tracked text file with committed and uncommitted lines. Turn on Inline Blame in File, Inline and Split views. Compare the modified lines against Git blame and check removed lines have no modified-side attribution. Edit the file, verify annotations pause, and cancel the edit. Check a commit diff uses its own revision. Scroll with wrapping enabled and check narrow lines of text never overlap the annotations.
- Run `cargo test -p gitcraft-core blame`. In a disposable repository, rename a text file and add a line in the same commit. Open Blame and the revision menu for that line. Verify **View previous revision** opens the file at its old path, **Copy commit SHA** matches the line's origin, and **View originating commit** shows that commit.

- Run `cargo test -p gitcraft-core file_history_keeps_its_tip`. Rename a file between two folders in a disposable repo. Open its commit diff and File History, then use both copy buttons. Verify the previous and current paths match Git's rename detection, including when the history crosses a page boundary.
- Open a changed binary file and check the before and after sizes. In a disposable Git LFS clone with smudge skipped, open a committed file and download its object. Verify the working file remains a pointer until **Restore working file** is selected, and that a second placeholder and unrelated edits remain untouched.
- In a disposable repo with `core.autocrlf=false`, commit a text file with CRLF endings, then convert it to LF without other edits. In the Inline and Split views, a note says only the line endings changed, from CRLF to LF, and no line is marked. Change one line too: every changed line is marked again and the note is gone. Run `cargo test --locked -p gitcraft textdiff` for the regression.
- Open a changed text file in the hunk view and press Ctrl+G (Control+G on macOS). The file view opens with the **Go to Line** field. Type a line past the end and press Enter: the field explains the range and keeps the keyboard. Type `40:5` and press Enter: the caret is on line 40, column 5, and typing edits there in edit mode. Press Ctrl+G again and Escape: the field closes and the diff stays open. Run `cargo test -p gitcraft go_to` for the regression.
- Open a file with several changes in the Hunk, Inline and Split views and press F7 and Shift+F7, also after clicking into an editor: each moves to the next or previous change as the arrow buttons do, and the buttons' tips name the keys. Rebind **Next Change** in Keyboard Shortcuts and check the tip follows. In the file view, F7 does nothing.
- Edit a code file. Press Ctrl+L twice: the caret's line, then the next one, is selected. Put the caret in a word inside a call and press Shift+Alt+Right repeatedly (Control+Shift+Command+Right on macOS): the word, the arguments, the parentheses, the statement, the line, the block and the file are selected in turn; Shift+Alt+Left steps back. Press Ctrl+Enter and Ctrl+Shift+Enter: a new line below or above, indented as the caret's line. Press Ctrl+] and Ctrl+[ to indent and outdent. In a read-only file view only the selection keys work. With the editor not focused, Ctrl+L still fetches.
- In a disposable repo, add a `.editorconfig` with `root = true`, then `[*.go]` with `indent_style = tab`, and `[*.txt]` with `trim_trailing_whitespace = true`, `insert_final_newline = true` and `end_of_line = lf`. Edit a `.go` file: Tab and Enter after `{` insert tab characters. Edit a `.txt` file with CRLF endings, add spaces at a line end and save: the file has LF endings, no trailing spaces and a final line break. Turn off **Follow EditorConfig Files** in Preferences > Editor and check that Tab inserts spaces again. Turn on **Trim Trailing Whitespace on Save** and check that a Markdown file keeps its two-space line breaks. Run `cargo test -p gitcraft-core editorconfig` for the parser regressions.

- Open a working-file diff with multiple hunks in a narrow window. Check that the back button and previous/next change controls stay visible. Open **Display**, choose **Split View**, then reopen Display and press Escape. The menu should close and the diff should stay open. Use **Back to working changes** and confirm the selected file is still available in the list.
- Make a merge conflict where both branches modify an existing text file, and another where both add the same path. Open the first conflict, choose **Show Base**, and compare the read-only text with `git show :1:path`. Narrow the editor and verify the inputs and output remain visible. Open the add/add conflict and verify the reason a base is unavailable.
- Run `cargo test -p gitcraft-core extras::tests`. In a disposable repository, choose **Apply a Patch**, review the file list and hunks, then cancel and check that the worktree is unchanged. Retry with a conflicting patch to see the failed direct check. Apply a compatible patch and verify that editing the patch after preview requires a fresh review. For a mailbox patch, verify **Import Commits** retains authorship and messages.
- In a disposable repo with URL rewriting, two push URLs, and a local tracking branch, open **Remote details** from the remote's context menu. Compare the displayed values with `git remote get-url origin` and `git remote get-url --push --all origin`. Open **Edit Remote** and save the unchanged configuration. Run `cargo test -p gitcraft-core editing_a_remote` to check that aliases and extra push URLs survive the save.
- Open **Create annotated tag** on a commit. Check the exact SHA, signing mode and multiline annotation. In a disposable fixture, enable SSH tag signing without a usable key and submit. After Git reports the failure, verify both fields remain editable. Correct the fixture configuration, retry, and confirm the tag points to the displayed commit and contains the annotation.
- In a disposable repository with a configured upstream, make the local and remote-tracking tips diverge, Fetch, and choose **Compare with upstream** from the local branch menu. Verify both branch names, SHAs, and the fetch time. Open a changed file, swap endpoints, then close the comparison. Check that the original selection returns and Git refs stay unchanged.
- Rebase a disposable branch onto a branch with an independent file edit. Verify that the result shows both tips and **Compare** opens the expected file changes, with the old tip on the left. Repeat in a conflict fixture and check that the result appears only once the rebase is finished.

- Run `cargo test -p gitcraft closing_comparison`. Select a commit, Ctrl-click another, and close the comparison using Escape from the graph. Then right-click another commit and compare it with the working directory. Open a file in that comparison, close the comparison from the details pane, and confirm the original commit is selected.
- Fetch a local fixture remote and hover the toolbar branch and its graph badge. Verify the tooltip distinguishes local tracking status from fetch results. Temporarily move the fixture remote out of reach, try Fetch again, and check the new failure appears without replacing the last successful fetch time.
- Open the Workspaces tab with the Layers button in the tab bar, then with File > Manage Workspaces. The list is on the left and the selected workspace's repositories appear on the right without opening another tab. Create a workspace in the inline form, select repositories, and verify the new workspace is selected. Export one, then delete another and confirm it disappears while its repositories stay on disk. Narrow the window and verify the Back button returns to the list. Check that the tab bar has no separate workspace badge and that the New Tab page no longer lists workspaces. Create a workspace containing an open repository, confirm its tab shows a small Layers logo matching the workspace's colour, and hover the tab to read the workspace name. Click the Layers logo beside the selected workspace name, choose another colour, and verify the list icon and repository tabs change with it. Double-click a cloned repository in the detail and verify it opens in its own tab.

- In **Workspaces**, use **Import > Editor workspace file…** with a .code-workspace file containing comments, two different repos, a duplicate subfolder, and a missing path. Verify the preview, remove one selection, and import. Open the saved workspace and confirm the detail lists its repositories in file order. Use an explicit open action to check repository navigation. Run `cargo test -p gitcraft-core editor_workspace` for the parsing and resolution regression.

- In a workspace dashboard, add a repository by local folder and another by remote URL without cloning it. Check the summary counts, filter by Missing, and clone the remote-only repository into a disposable folder. Verify its row changes to the clone with a branch and status. Rename the cloned folder, reopen the dashboard, and use **Locate…** to point the row back at the repository. Export the workspace, import the file, and confirm the imported dashboard lists the same remotes. Run `cargo test -p gitcraft workspace` and `cargo test -p gitcraft-core workspace`.

- Open the Workspaces tab and verify there is one shared tab titled **Workspaces**, with the layers icon, and that selecting another workspace reuses it. Close and reopen it from the tab list and confirm no duplicate Workspaces tab appears. With a connected hosting account, choose **Add repositories** then **Browse Hosted Repositories…**, search the list, select two repositories, uncheck **Clone after adding**, and verify both appear as missing. Choose SSH on one row and HTTPS on another, then reopen the picker and check the last global choice was remembered. Add two repositories with **Clone after adding** checked, choose a destination, and confirm they clone and appear with status. Add another with it unchecked, then remove that not-cloned row with its trash button. In a separate test with all hosting accounts disconnected, check that **Open Integrations** reaches Preferences.
- Open **Customize sidebar sections** beside the branch count. Move Remote above Local, hide Patches and Issues, and verify the layout is saved for the current profile. Focus Worktrees and restore the section view. A predicted conflict still exposes the Teams section when hidden. Reset to Default restores the original order.

- Hover the branch, remote, worktree, tag, stash, submodule and pull request rows in the left panel and open each menu with its **⋮** button; it must show the same items as a right-click and must not select or check out the row. The current branch and main worktree keep the button visible, and Tab then Enter reaches it. Run `cargo test -p gitcraft a_row_actions_button_opens_the_row_menu`.

- Open Local and Remote in a repository with enough branches to scroll. Use the focus button on the Local header and scroll its branch list. Keep the other section headers in view, switch focus to Remote, and exit focus to confirm the original expanded sections and scroll position return.

- Create two local branches with different committed edits to the same line. Set the other branch as a base in the repository conflict-prevention preferences. Open **Teams**, check the merge target and time, and select the predicted conflict. Confirm the preview compares the two committed versions while the checked-out branch, index, and working file stay unchanged.
- Inspect a submodule with a custom name, a path with spaces, and local edits. Review and cancel a URL change, then apply it. Check the new URL in `.gitmodules` and local Git config, and check that the submodule revision and dirty files remain the same. Change `.gitmodules` while a second review is open and verify the update is rejected.

- Fetch a local fixture remote and hover the toolbar branch and its graph badge. Verify the tooltip distinguishes local tracking status from fetch results. Temporarily move the fixture remote out of reach, try Fetch again, and check the new failure appears without replacing the last successful fetch time.
- Compare TOML with reordered keys and one changed value. Only the changed path should appear. In a JSON Lines file, change the second record and check the path starts with /1. In a Rust file, swap two top-level functions and edit one body. **Compare Declarations** should report the order change and line ranges for the edited function. Close the summary and confirm the Git patch is unchanged.
- Open a working file containing both LF and CRLF. Choose **Edit This File** and **Review Format**, then preview UTF-8 with BOM and LF. Confirm the preview reports the old and new formats and byte counts. Cancel and compare the original bytes. Repeat and save, then verify the BOM and line endings. Change the file on disk after preview to verify the reviewed save is refused. An explicit Git working-tree encoding in `.gitattributes` blocks UTF-8 conversion.
- In a disposable Gitflow repository, finish a release and verify the review shows the configured production and development branches, tag and deletion choice. Cancel once, then change a branch tip while reviewing and verify the stale confirmation is rejected. Resolve a paused development merge and reopen the preview to verify it reuses the existing release tag.
- In External Tools select the absolute path of rustfmt with --emit stdout. Edit Rust code and choose Format with External Tool. Cancel the preview and verify the draft is untouched. Apply a second preview, check Undo and verify the working file stays unchanged until Save. Compare the LF and CRLF counts and final newline status in both versions. Verify a failed formatter, an edit during formatting, and a refresh that replaces the loaded file before Apply cannot overwrite the active text.
- With a slow trusted formatter, cancel the edit and reopen the same file. Check that a new formatting request is available immediately and the first result never reaches the new draft. Enable Git process tracing and verify the formatter executable and arguments stay out of the trace.
- In AI preferences, create a named commit-message instruction preset. Stage one of two changed files and right-click the commit message AI button to review the request. Verify the selected instructions and staged file are included and that the preview opens without calling a model. Use a disposable mock provider to verify review mode preserves the draft until **Use generated message**.

- In the sample project, follow the [quickstart](docs/quickstart.md) from the Start screen through the commit, diff, and file views. The path was verified on GitCraft 0.1.56 on Windows 11.
- Select a commit, open the toolbar branch picker, and press Escape. The branch picker closes and the commit stays selected. Filter the picker and choose a branch. From the command palette, run **Go to HEAD** and check the selected row.
- In a disposable repo, open an unstaged diff and press S, then U. Check that the diff follows the file. Compare a staged rename and hover its file row to find the original path. Open **History** and **Blame** on a file that exists only at an older commit.
- In a disposable repository, stage a change in the middle of a tracked file. Insert an unstaged line at the start and edit another near the end. In File view, verify the staged marker follows the shifted line and the unstaged markers use the other lane. Right-click each lane, cancel a discard and compare staging results with Git's cached and working diffs. Verify actions disappear while editing an unsaved draft and when ignoring whitespace.
- Edit a file in three well-separated places. In Hunk View, stage the changed lines in the middle hunk and check that the same file opens at the nearest remaining hunk. Verify the file appears as **Partially staged** in both sections. Reduce the panel width and check that the marker and its tooltip remain available. With multiple hunks staged, repeat using **Unstage Lines**.
- In a disposable repo with a conflicting stash, use **Create branch from stash**. Confirm that it starts from the stash’s base and the restored changes appear on the new branch. For a modify/delete conflict, verify both **Keep deletion** and **Keep modified file** on separate fixtures.
- Abort a conflicting merge after GitCraft prefills the commit message. Check that the generated message clears when the repository refreshes. Repeat after typing a custom message and check that it remains.
- Try an existing name in **Create Branch** and **Create Tag**. Check that the dialog flags the name inline. Create a ref outside GitCraft after opening the dialog and verify that a rejected submission preserves the form and its annotation.
- Change one line in the middle of a long file and open it in the Inline view, then in Split. Long unchanged runs above and below show as one row each, such as **Show 46 unchanged lines**, with three unchanged lines next to the change. Use the next and previous change buttons and, in both Inline and Split, the overview ruler, and check they still land on the change. Click a fold row and check its lines appear. Search for text in a folded line and check the fold opens. Turn off **Collapse Unchanged Lines** in the toolbar and check every line shows. Turn off synchronized scrolling in Split and check that folding is unavailable. Run `cargo test --locked -p gitcraft collapse::` and `cargo test --locked -p gitcraft headless_unchanged_lines_fold` for the regressions.
- Open a long source file with nested blocks in File View and scroll into a function inside a class or module. The first lines of the blocks around the top of the editor stay there, outermost first, with their line numbers and colours, and change as you scroll past each block's end. Click one: the caret goes to that line and it scrolls to the top. Repeat with word wrap on, with a block folded above, and in a Markdown file with nested headings. Turn off **Preferences > Editor > Sticky Scroll** and check that nothing stays. Run `cargo test -p gitcraft sticky` and `cargo test -p gitcraft enclosing_regions` for the regressions.
- Open a file with nested indentation and blank lines inside blocks in File View. Check that a faint guide marks each indentation level and runs through the blank lines, and that **Preferences > Editor > Show Indent Guides** turns them off. Set **Show Whitespace** to **At line starts and ends**, then **All**, and check that spaces show as dots and tabs as arrows: only at the start and end of lines for the first, and everywhere for All, including in wrapped lines. Run `cargo test --locked -p gitcraft display_aids` for the painting regressions, and take a picture with `--screenshot shot.png --shot-view file`.
- Open a file with web addresses in File View: one in a comment, one in a string, one in Markdown link syntax followed by a full stop, and one wrapped over two rows. Hold Ctrl (Cmd on macOS) over each: it is underlined without its trailing punctuation or quotes and the pointer becomes a hand. Click it and check the browser opens that address; a click without Ctrl only moves the caret. Run `cargo test --locked -p gitcraft links::` and `cargo test --locked -p gitcraft headless_ctrl_click` for the regressions.
- In a disposable repo, change two lines far apart in a long source file and open it in the Hunk view. Click the arrow in the second hunk's header: 20 unchanged lines appear above its lines with both line numbers and syntax colours, including inside a block comment that starts higher up. Click again until the arrow disappears. Click **Show 20 more unchanged lines** after the last hunk until the end of the file. Pick a changed line, then stage the hunk and the picked line: only Git's lines are staged. Run `cargo test -p gitcraft hunk_context` and `cargo test -p gitcraft headless_hunk_view_shows` for the regressions.

### General checks

- In **External Tools**, set the editor to a missing executable and check that Preferences reports it. Set a valid editor and use **Open sample**. Verify it opens the temporary file and that the same custom arguments, including quoting for a path with spaces, are used.
- With a VS Code color theme installed, open UI Customization and choose it for syntax colors. Check the same file in File, Inline, Split and Hunk views, including expanded context. Toggle window colors and compare the background, sidebar and selection. Switch back to GitCraft colors without closing the diff. Check that the selection survives a restart. With no extensions, the built-in defaults stay available. Use Rescan installed themes after installing or removing an extension. With two copies of the same theme, check that removing the selected copy restores GitCraft colors until you choose another. Check that turning off window colors immediately restores native selection colors. With a Unicode warning visible, switch themes while viewing an Inline or Split comparison and confirm the comparison and warning stay visible. Try a global-only TextMate theme and one referenced from JSON.
- In UI Customization, pick Dark, Light and both High Contrast themes in the preview. Verify that the sample colors switch independently of the main window's Theme setting. Narrow the window and verify the selected row and warning wrap without clipping.
- In Keyboard Shortcuts, assign the same key to two global commands, then assign it to a terminal command. Check the same-scope and context-overlap labels and hover for the affected command names. Click Reset, cancel once, then restore the displayed default and verify the assignment.
- Trigger a failed fetch in a disposable repository. Open the notification inbox and follow the error's **Activity Log** link. In Preferences, turn off Git job notices and verify the failure still appears beside the action. Check a hosting error and an update error with their respective categories enabled and disabled.
- Open Agents with a main checkout and a linked worktree nested inside it. Send a hook event from a directory in the linked worktree and verify it appears only on that card. Hover the report time for its exact timestamp and working folder. End the fixture session and check the recovery link opens Agent Preferences.

Use a disposable repository with a local bare remote. Record the app version, OS version, architecture, package format, and results.

- Edit a tracked file with CRLF line endings and repeated identifiers. Fold a function, find text inside it, edit repeated selections, and undo once. Switch among File, Inline, and Split views, then save and check that the file contains only the intended edits.
- In a split diff with insertions and deletions, scroll from each pane and drag or keyboard-navigate the overview ruler. Repeat in an inline diff, checking additions are green, removals red and moved lines in the link colour, with click, drag and keyboard navigation moving the view. Repeat with a file over 512 KiB, Word Wrap enabled, and the divider off center. In edit mode, use Ctrl+U (Command+U on macOS) after a selection change, then verify regular text undo still works.
- Cut a function of a few lines from near the top of a long file and paste it near the bottom. In the Hunk, Inline and Split views, check that both copies are tinted as moved rather than red and green, and that the first line of each has a label such as **Moved to line 101**. Click each label and check the view goes to the other copy. Repeat with unchanged lines expanded above the destination hunk and check that picking the moved line selects the right patch line. Narrow the pane until the label moves to the gutter and verify the code stays readable. Change one line inside the pasted copy and check that only the unchanged lines stay marked. Moving a lone `}` or a blank line shouldn't be marked. Run `cargo test --locked -p gitcraft moved` for the regressions.
- Turn on Word Wrap in Hunk View for a long changed line. Verify its continuation is visible and clicking it selects the same logical line for staging. For a patch beyond the hunk limit, confirm that the full comparison opens and file-level actions are available.
- In a read-only split diff, drag across several original lines and copy them. Use Ctrl+A and Ctrl+C in the modified pane and verify that each copy preserves its side's line endings and Unicode characters.
- Open a UTF-8 file in File, Inline, and Split views with a Cyrillic lookalike (U+0430 in a Latin identifier), a zero-width space (U+200B), and a bidirectional control (U+202E). Check the markers and hover labels. Verify that café, decomposed accents, and emoji such as 👩🏽‍💻 and 1️⃣ have no markers. Repeat with syntax colors off and a file over 512 KiB.
- Open a Rust file and click Outline. Filter by part of a function name, click a result and check that the file scrolls to the function and the caret moves to the function name. Check that an example inside a block comment is skipped and that a TypeScript class method appears without calls from its body. Add a declaration without saving and verify the outline refreshes. Click a Rust `let mut count` declaration and verify the caret reaches `count`. Check that fenced Markdown examples are skipped.
- Open files named `index.ts`, `view.tsx`, `App.swift`, `config.toml`, `style.scss`, `CMakeLists.txt` and `Dockerfile` in File, Inline and Split views and the Hunk view. Verify their keywords, strings, comments and numbers are coloured. Toggle line comments in each file, and verify a hunk that starts inside a multiline comment keeps the comment colour. Verify an unknown extension such as `.txt` remains plain.
- Type a misspelling in the commit summary and description. Check the underlines, apply a suggestion, and undo it. Toggle spellcheck off in Preferences and verify that the fields continue to accept edits.

- Install, launch, close, and reopen the packaged app. Launch it again with a folder while it runs: the folder opens as a tab.
- Open a `gitcraft://clone?url=` link and "Open in GitCraft" from Explorer or the Finder.
- Open, clone, and initialize repositories, including paths with spaces and Unicode.
- In **Create Repository**, select an unlinked hosting service, choose **Connect Account**, and verify Preferences opens on that service. Connect a test account, exit Preferences, and verify the draft name and folder are preserved. Create a private test repository with a README and a custom branch. Confirm the correct hosted destination, the first commit, and the local `origin` tracking branch. Use a disposable account or workspace for live provider tests.
- On Windows, open a repository from a Git-reported path (with forward slashes). Use **Open in File Manager** from the File menu, toolbar Actions, and Repository Management, and verify Explorer opens the repository root. Use the same action from a nested changed file's context menu and verify Explorer selects the file.
- Set a two-space indent. Type an if header with a trailing comment in a Python file, a mapping key in YAML, a Ruby method and a shell loop ending in do. Press Enter after each and check the indentation. A comment that ends in a colon should leave indentation unchanged.
- In a disposable repository, change two distant blocks in a tracked file. In Inline and Split, select one added line and right-click it to stage it. Check `git diff --cached` and unstage the line from the staged view. Right-click without selecting to stash a hunk or cancel a discard. Check Revert on a commit diff. Confirm that ignoring whitespace hides patch actions and selecting only unchanged text offers no patch action.
- Stage a file, hunk, and line; commit; amend; verify the index and working tree.
- Select an older commit and enable **Include unchanged files**. Expand two folders, filter the visible files and open an unchanged file. Verify File View shows the selected commit's contents, including when the working copy differs. Verify the file stays highlighted in Blame and History. Collapse and reopen the parent folder, then disable the checkbox to return to changed files. At a narrow window width, verify file actions wrap without covering the File View or Diff View controls.
- Select two commits, open a changed file and choose **Swap endpoints**. Verify additions and deletions switch sides, the selected file stays open, and a rename follows its original path in the reversed diff.
- In a Rust file, place the caret inside a string containing a comma in a function call. Expand Selection repeatedly and check the quoted string and its enclosing argument become separate steps. Shrink Selection to retrace them. In `run(|a, b| a + b, last);` select the first `a` and expand once. Verify the selection covers `|a, b| a + b` and stops before the comma preceding `last`. Repeat with a move closure and an async move closure, then a Python lambda with two parameters. Check an ordinary bitwise OR stays separate from the next argument.
- With uncommitted changes, open a file from a commit or comparison and click **View Changes**. Open a working diff, then click **Back to History**. Verify the original commit or comparison and file return. Repeat with an unsaved editor draft and verify canceling the save prompt keeps the draft visible.
- With `core.autocrlf=true`, change two lines in a CRLF working file whose index copy uses LF. Verify the inline and split counts match `git diff --numstat`, stage one replacement from the hunk view, and confirm the working file still uses CRLF. Repeat with a `-text` attribute to verify that a real line-ending change remains visible.
- In Working Changes, filter a mix of staged, unstaged and renamed files by path. Ensure the selected diff stays open, batch actions still describe their full scope, and a filtered-out staged file still counts toward committing. Open Discard All from the header and the command palette and verify the same counts and recovery instructions before cancelling.
- On Windows, hold a changed fixture file open with read sharing only and open **Discard All**. Verify GitCraft names the file and leaves the index, working changes, and stash list intact. Close the file handle, click **Check Again**, and verify the normal preview opens.
- In Launchpad, filter loaded fixture pull requests and issues by title, repository and issue number. Switch list type, clear the search, and verify the scope and search survive a refresh.
- On Windows in a disposable repository, start an untracked executable and edit a tracked file. Choose **Discard All** and verify the error names the executable, the tracked edit remains, and no stash was created. Close the executable, retry, and use Undo to confirm both files are restored.
- Create and switch branches; merge, resolve a conflict, rebase, and exercise guarded undo/redo.
- In a disposable repository, add a worktree and try adding the same branch at a new path. Verify **Open Worktree** navigates to the existing checkout and **Edit Details** keeps the entered values. Try a nonempty folder and verify the form keeps the inputs and explains the error.
- In a disposable repository, remove the `.git` link file from a linked worktree, leave a test file in its folder, and use **Remove worktree**. Verify that the preview offers **Remove Registration**, only the selected entry disappears, and the file is preserved. Verify a locked worktree needs to be unlocked before removal. In a valid worktree with uncommitted changes, verify the preview shows the file counts and ordinary removal opens a separate **Force Remove** confirmation. Cancel and verify the folder, files, and both branches remain. Repeat, select the branch deletion option, confirm **Force Remove**, and verify only the requested worktree and branch are removed.
- In a disposable repository, remove the `.git` link file from a linked worktree, leave a test file in its folder, and use **Remove worktree**. Verify that only the selected entry disappears and the file is preserved. In a valid worktree with uncommitted changes, verify that ordinary removal opens a separate **Force Remove** confirmation. Cancel and verify the folder, files, and both branches remain. Repeat, confirm **Force Remove**, and verify only the requested worktree and branches are removed.
- In **Clean Up Local Branches**, expand **Show excluded** and check the default branch and the checkout location of each protected worktree branch. Select a branch and change a filter so it disappears. Verify the branch no longer counts toward deletion. At a short window height, scroll through the candidates and confirm the footer stays visible.
- Stash and restore work; fetch, pull, and push against the local remote.
- Stash a staged edit and commit a different edit to the same line. Pop the stash, open the conflicted file in Working Changes, and save a resolution. Verify the file is staged and the stash is still available. Repeat with a dirty local edit and a remote change to the same line. Choose **Stash and Pull**, then verify the branch advanced and the automatic stash survived the conflict.
- With GitCraft on a topic branch and auto-fetch enabled, push a new commit to the remote's main branch from a second clone. Verify `origin/main` advances in the graph after the scheduled fetch while the topic branch remains checked out and local `main` stays put.
- Verify graph scrolling, author images, diffs, file watching, and multiple repository tabs.
- Open a history with more lanes than fit in the Graph column. Narrow the column and verify that clipped lanes connect to their pinned nodes, the working-changes connector aligns with its node, and commit messages stay visible. Double-click the Graph divider to reset its width.
- In a wide history, enable Author, Commit Date / Time, SHA, and Changes and widen the Author and Date columns. Narrow the app window or increase GitCraft's zoom. Verify branch names and commit messages remain readable with the horizontal scroll position at the left edge, and that scrolling right still reveals the metadata.
- In the graph's column menu, choose **Repository graph presets** and **Customize this repository**. Resize columns, toggle Smart Branch Visibility, and save a named layout. Switch layouts, reopen the app, and verify the widths and branch visibility. Confirm another repository keeps its profile settings. Use **Use profile defaults** to clear the active override while keeping the saved layout.
- Hover the current branch picker and local branch labels in the graph. Verify the descriptions distinguish no upstream, a missing upstream, matching refs, and ahead or behind counts.
- Create several refs on one commit. Open the graph's overflow badge with a click or Tab and Enter. Filter by a local name, remote name, or tag and move through the results with Up and Down. Enter moves focus to Check Out, and a second Enter confirms the displayed ref. Escape closes the picker and returns focus to the trigger. Narrow the ref column until the badge becomes a branch icon and verify that the icon still opens the picker. Confirm a tag with Check Out Detached. Verify that hovering the overflow or a branch label and dragging a branch over a stack still show the ref list.
- In a disposable repository, pop a stash containing a change that conflicts and another file that applies cleanly. Verify the recovery panel names the retained stash, counts affected paths, and offers Review Stash. Resolve the conflict and verify the staged count and explicit review and deletion confirmation. Repeat with Stash and Pull and verify the retained automatic stash is identified when Git reports it. Confirm a stash conflict has no Abort Merge action. Start a separate merge and rebase to check the operation-specific abort confirmations and post-abort status.
- Reject a non-fast-forward push to a local bare remote. Verify Fetch Remote updates that destination's tracking refs without touching the working tree. Move the remote tip after the force-push review and verify the stale action offers a fresh fetch. Use a rejecting server hook and verify GitCraft shows its reason and opens the terminal from the recovery dialog.
- Open a source file with a merge conflict. Use **Find in Output** before editing, then click **Edit**. Check that Ctrl+G goes to a line and column without inserting a newline, Ctrl+F finds text, Ctrl+H replaces it and Escape returns focus to the output. Verify that Ctrl+Z undoes a replacement and that Reset followed by Edit starts with fresh undo history. Confirm the outline, folding and multi-cursor commands work. Open another file and cancel the unsaved changes prompt, then confirm the output is intact and the index remains unchanged. Run `cargo test --locked -p gitcraft headless_conflict_output`.
- Open a merge with multiple unresolved files, change one conflict choice, and choose Next Unresolved File. Cancel the unsaved prompt and check the draft remains intact. Confirm the move and verify the next file opens. Narrow the window and verify that both sides' controls, chunk navigation, and Save Output remain reachable.
- Open the terminal, external editor, and native file dialogs. Verify preferences persist.
- Edit a file without saving, then open another file, close the tab, close the window, and restart for an update: each asks to Save, Discard, or Cancel, and Cancel keeps the text. Do the same with conflict picks.
- In the terminal, drag, double-click, and triple-click to select, copy with Ctrl+Shift+C (Cmd+C on macOS), and check that wide characters such as `漢字` and combined accents keep the caret and selection on their columns.
- Check credential storage, notifications, and optional AI integrations in a real signed-in desktop session.
- Generate an AI commit message for a disposable change set with a large patch and changes in several folders. The draft should summarize the main themes. Run the `a_large_commit` and `a_persistent_size_limit` regressions to check the smaller retry and local fallback against a simulated provider.
- Set up a private update feed in a disposable VM. In a throwaway checkout, point `ENDPOINT` in `crates/gitcraft-core/src/updates.rs` at your HTTPS `latest.json` and set `PUBLIC_KEY` to the base64 encoding of a disposable Minisign public key file. Keep both overrides local. Build with `cargo build --locked --release -p gitcraft` (debug builds skip automatic checks) and use a supported installation type, such as a Windows setup installation. Use the published manifest as a template. For each test version above the running version, point the matching platform entry at your HTTPS test installer and set its signature to the base64-encoded `.minisig` file created with the test key and trusted comment `version:<version>`. Match the manifest version exactly.
- With an older signed update already ready, switch the test feed to a newer stable build. Verify that the hourly check, File → Check for Update and the versioned restart button each refresh the older download. The restart path should install the newest version directly. Repeat with the network disconnected, a missing installer and a bad signature. A failed refresh should leave GitCraft open. Edit a file during the download and confirm the unsaved-changes prompt appears before restart. Start a Git operation while the prompt is open and confirm that GitCraft asks you to retry. Leave the prompt open through a failed hourly check and confirm that choosing Discard cannot start the old installer. Finally, roll the feed back to a signed build between the running and downloaded versions. Only File → Check for Update should fetch that replacement. Repeat the manual check with a missing feed (HTTP 404), then a manifest matching the running version. The first should retain the download and the second should clear the update button.
- Install a previous published version, check for updates, restart into the new version, and verify the displayed version. On Windows x64 do this with the NSIS installer and with the MSI: each must update in place (one entry in Installed apps) and reopen with the earlier window size and position. Repeat from a build with the new updater while another GitCraft window is open. Verify the update waits, lets you save and close the other window, and continues when you choose Retry. On Linux, repeat with a DEB and an RPM that already include this update support: each offers the matching package, asks for administrator permission, updates in place and restarts. If the starting package predates this support, install the release manually once first, then update to a later signed stable release. Repeat with an AppImage and confirm it replaces itself without a password prompt.

Report failures with reproduction steps and sanitized logs. Keep platform validation marked as in progress until the packaged desktop flows have been exercised.

### Column selection

In an unfolded file with short and long lines, Alt-drag down three rows. Type a character and verify all three selections change. Undo once, then Alt-drag straight up to place a column of carets. Check Alt-click still toggles one caret.

### Checkout and discard safety

Use a disposable repository with two branches and run `cargo test --locked -p gitcraft-core --lib regressions::audit_ -- --test-threads=1`.

- Open Discard All or Discard and switch. In a terminal, change the same file again without changing its staged status. Confirm and verify the newer bytes remain.
- Switch branches using GitCraft, then switch to another branch in a terminal. Undo should refuse. Return to the recorded branch and commit and retry. Repeat with Redo after moving the destination branch.
- Keep staged, unstaged and untracked changes. Try switching to a branch that tracks an ignored file present locally. Verify the ignored file, index and working files are unchanged after the failure.
- Stage a rename, edit the renamed file again, and stage an unrelated file. Discard the renamed file's working edit. Undo should restore only the working edit. Redo should preserve both staged entries.
- Discard in one branch, restart GitCraft and switch to a different branch at the same commit in a terminal. Undo must leave that branch untouched. Switch back and retry.

### Editor saves and job cancellation

- Edit a file with a merge conflict. Resolve and stage it outside GitCraft, leaving the same working bytes. Saving the older resolution must refuse to replace the staged result.
- Run the following checks for writes during a save, recovery worker failure, stale editor callbacks and overlapping Git jobs.

```sh
cargo test --locked -p gitcraft-core --lib editor_publication_rejects
cargo test --locked -p gitcraft-core --lib a_duplicate_job
cargo test --locked -p gitcraft --bin gitcraft -- previous_file_save disconnected_worker --test-threads=1
```
