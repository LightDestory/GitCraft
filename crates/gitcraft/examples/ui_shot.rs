//! Script the desktop interface without a window or GPU. Use a disposable repository:
//! steps are real UI input and can trigger Git operations.
#![allow(dead_code)] // The desktop modules also support native startup and window handoff.
#[macro_use]
extern crate gitcraft_l10n;
#[path = "../src/app/mod.rs"]
mod app;
#[path = "../src/instance.rs"]
mod instance;
#[cfg(target_os = "macos")]
#[path = "../src/macos.rs"]
mod macos;
#[path = "ui_shot/paint.rs"]
mod paint;
#[path = "../src/settings.rs"]
mod settings;
use app::StartOptions;
use eframe::App as _;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const WIDTH: u32 = 1440;
const HEIGHT: u32 = 900;
const USAGE: &str = "cargo run --locked --example ui_shot -- REPO OUT [--discard-edits] [--theme dark|light|dark-hc|light-hc] [click:x,y | rclick:x,y | move:x,y | key:Escape | type:text | wait:ms | view:palette | shot] ...";

enum Step {
    Click(Pos2, PointerButton),
    Move(Pos2),
    Key(Key, Modifiers),
    Type(String),
    Wait(Duration),
    View(String),
    Shot,
}

fn parse(s: &str) -> Option<Step> {
    if s == "shot" {
        return Some(Step::Shot);
    }
    let (verb, arg) = s.split_once(':')?;
    match verb {
        "click" | "rclick" | "move" => {
            let (x, y) = arg.split_once(',')?;
            let p = pos2(x.parse().ok()?, y.parse().ok()?);
            if !(0.0..WIDTH as f32).contains(&p.x) || !(0.0..HEIGHT as f32).contains(&p.y) {
                return None;
            }
            if verb == "move" {
                return Some(Step::Move(p));
            }
            Some(Step::Click(
                p,
                if verb == "click" {
                    PointerButton::Primary
                } else {
                    PointerButton::Secondary
                },
            ))
        }
        "key" => {
            let mut keys = arg.rsplit('+');
            let key = Key::from_name(keys.next()?)?;
            let mut mods = Modifiers::NONE;
            for m in keys {
                match m {
                    "Ctrl" => {
                        mods.ctrl = true;
                        mods.command = !cfg!(target_os = "macos");
                    }
                    "Cmd" => {
                        mods.command = true;
                        mods.mac_cmd = cfg!(target_os = "macos");
                        mods.ctrl = !mods.mac_cmd;
                    }
                    "Shift" => mods.shift = true,
                    "Alt" => mods.alt = true,
                    _ => return None,
                }
            }
            Some(Step::Key(key, mods))
        }
        "type" => Some(Step::Type(arg.into())),
        "wait" => Some(Step::Wait(Duration::from_millis(
            arg.parse::<u64>().ok().filter(|n| *n <= 60_000)?,
        ))),
        "view"
            if matches!(
                arg,
                "diff" | "file" | "inline" | "split" | "history" | "blame" | "palette"
            ) =>
        {
            Some(Step::View(arg.into()))
        }
        _ => None,
    }
}

struct Driver {
    app: app::App,
    paint: paint::Painter,
    frame: eframe::Frame,
    start: Instant,
}

impl Driver {
    fn frame(&mut self, events: Vec<Event>, shot: Option<&Path>) -> Result<(), String> {
        let ctx = self.app.ctx.clone();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(WIDTH as f32, HEIGHT as f32) / ctx.pixels_per_point(),
            )),
            time: Some(self.start.elapsed().as_secs_f64()),
            events,
            focused: true,
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| self.app.ui(ui, &mut self.frame));
        self.paint.update(&ctx, output, shot)
    }

    fn wait(&mut self, duration: Duration) -> Result<(), String> {
        let start = Instant::now();
        loop {
            self.frame(Vec::new(), None)?;
            let remaining = duration.saturating_sub(start.elapsed());
            if remaining.is_zero() {
                return Ok(());
            }
            std::thread::sleep(remaining.min(Duration::from_millis(16)));
        }
    }

    fn run(&mut self, dir: &Path, steps: Vec<Step>) -> Result<(), String> {
        let mut count = 0;
        loop {
            self.frame(Vec::new(), None)?;
            if let Some(r) = self.app.repos.get(&self.app.active) {
                if let Some(error) = &r.error {
                    return Err(error.clone());
                }
                if !r.loading && r.view.is_some() {
                    break;
                }
            }
            if self.start.elapsed() > Duration::from_secs(30) {
                return Err("Repository did not load within 30 seconds".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        self.wait(Duration::from_millis(150))?;
        for step in steps {
            match step {
                Step::Move(pos) => {
                    let pos = pos / self.app.ctx.pixels_per_point();
                    self.frame(vec![Event::PointerMoved(pos)], None)?;
                }
                Step::Click(pos, button) => {
                    let pos = pos / self.app.ctx.pixels_per_point();
                    self.frame(vec![Event::PointerMoved(pos)], None)?;
                    for pressed in [true, false] {
                        self.frame(
                            vec![Event::PointerButton {
                                pos,
                                button,
                                pressed,
                                modifiers: Modifiers::NONE,
                            }],
                            None,
                        )?;
                    }
                }
                Step::Key(key, modifiers) => {
                    for pressed in [true, false] {
                        self.frame(
                            vec![
                                Event::ModifiersChanged(modifiers),
                                Event::Key {
                                    key,
                                    physical_key: Some(key),
                                    modifiers,
                                    pressed,
                                    repeat: false,
                                },
                            ],
                            None,
                        )?;
                    }
                    self.frame(vec![Event::ModifiersChanged(Modifiers::NONE)], None)?;
                }
                Step::Type(text) => self.frame(vec![Event::Text(text)], None)?,
                Step::Wait(duration) => self.wait(duration)?,
                Step::View(view) => {
                    if self.app.has_unsaved(None) && view != "palette" {
                        return Err("Cannot switch presets with unsaved editor changes".into());
                    }
                    self.app.show_for_picture(&view);
                    self.wait(Duration::from_millis(100))?;
                }
                Step::Shot => {
                    count += 1;
                    let path = dir.join(format!("shot-{count:03}.png"));
                    self.wait(Duration::from_millis(100))?;
                    self.frame(Vec::new(), Some(&path))?;
                    println!("{}", path.display());
                }
            }
        }
        Ok(())
    }
}

fn main() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or(USAGE)?)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let dir = PathBuf::from(args.next().ok_or(USAGE)?);
    let mut args = args.peekable();
    let discard = args.next_if(|s| s == "--discard-edits").is_some();
    let theme = match args.next_if(|s| s == "--theme") {
        Some(_) => args.next().filter(|t| matches!(t.as_str(), "dark" | "light" | "dark-hc" | "light-hc")).ok_or(USAGE)?,
        None => "dark".into(),
    };
    let steps = args
        .map(|s| parse(&s).ok_or_else(|| format!("Invalid step. {USAGE}")))
        .collect::<Result<Vec<_>, _>>()?;
    if !steps.iter().any(|s| matches!(s, Step::Shot)) {
        return Err(USAGE.into());
    }
    if !root.is_dir() {
        return Err("Expected a repository directory".into());
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let opts = StartOptions {
        launch: vec![gitcraft_core::session::LaunchIntent::Repository {
            path: plain_path(&root.to_string_lossy()),
        }],
        screenshot: Some(dir.clone()),
        theme: Some(theme),
        ..Default::default()
    };
    let mut prefs = settings::Store::in_memory();
    prefs.set("authorInitials", true);
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx);
    let mut app = app::App::new(&cc, opts, prefs);
    app.screenshot_sent = true;
    let mut driver = Driver {
        app,
        paint: Default::default(),
        frame: eframe::Frame::_new_kittest(),
        start: Instant::now(),
    };
    let result = driver.run(&dir, steps);
    let dirty = driver.app.has_unsaved(None);
    driver.app.on_exit();
    if dirty && !discard {
        let reason = result.err().map(|s| format!("{s}. ")).unwrap_or_default();
        return Err(format!(
            "{reason}Script ended with unsaved edits. Changes in memory were lost. Save during replay or explicitly pass --discard-edits."
        ));
    }
    result
}

#[test]
fn parses_steps_with_embedded_delimiters() {
    assert!(matches!(parse("type:a:b"),Some(Step::Type(s)) if s=="a:b"));
    assert!(matches!(
        parse("rclick:5,8"),
        Some(Step::Click(_, PointerButton::Secondary))
    ));
    assert!(matches!(
        parse("key:Escape"),
        Some(Step::Key(Key::Escape, _))
    ));
    assert!(matches!(parse("key:Cmd+Shift+P"),Some(Step::Key(Key::P,m)) if m.command && m.shift));
    for bad in [
        "wait:60001",
        "click:NaN,2",
        "click:1440,0",
        "click:2",
        "key:unknown",
    ] {
        assert!(parse(bad).is_none());
    }
}
#[path = "../src/desktop.rs"]
mod desktop;
use desktop::plain_path;

fn window_icon() -> egui::IconData {
    desktop::window_icon()
}
