//! One private, atomic snapshot per file. Only the owning editor writes or removes it.
use egui::Ui;
use gitcraft_core::files::{content_token, write_replacing};
use std::{
    fs, io,
    path::Path,
    sync::mpsc,
    time::{Duration, Instant},
};

#[derive(serde::Serialize, serde::Deserialize)]
struct Snapshot {
    repo: String,
    file: String,
    token: String,
    text: String,
}

enum Command {
    Save(String, String),
    Clear(mpsc::Sender<bool>),
}
enum Event {
    Ready(Option<Snapshot>),
    Saved,
    WriteFailed,
    Error,
}

#[derive(Default)]
pub struct Recovery {
    worker: Option<(mpsc::Sender<Command>, mpsc::Receiver<Event>)>,
    pending: Option<Snapshot>,
    loading: bool,
    writing: bool,
    failed: bool,
    cleanup_failed: bool,
    clearing: Option<mpsc::Receiver<bool>>,
    retry_write: bool,
    disabled: bool,
    saved: Option<(u64, String)>,
    due: Option<Instant>,
}

// Atomic replacement writes a temporary sibling. Only inspect this snapshot's
// private directory, under its lock, so another worker's staging file stays intact.
fn cleanup_staging(dir: &Path) -> io::Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        if item.file_name().to_string_lossy().starts_with(".tmp") && item.file_type()?.is_file() {
            fs::remove_file(item.path())?;
        }
    }
    Ok(())
}

fn serve(
    dir: &Path,
    repo: String,
    file: String,
    rx: mpsc::Receiver<Command>,
    report: impl Fn(Event),
) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.recursive(true).create(dir)?;
    let id = content_token(Some(format!("{repo}\0{file}").as_bytes()));
    let folder = dir.join(format!("{id}.draft"));
    let path = folder.join("snapshot");
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(format!("{id}.lock")))?;
    lock.try_lock().map_err(io::Error::other)?;
    builder.create(&folder)?;
    cleanup_staging(&folder)?;
    let legacy = dir.join(&id);
    if legacy.try_exists()? {
        if path.try_exists()? {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        fs::rename(legacy, &path)?;
    }
    let pending = match fs::read(&path) {
        Ok(data) => {
            let s: Snapshot = serde_json::from_slice(&data)?;
            if s.repo != repo || s.file != file {
                return Err(io::ErrorKind::InvalidData.into());
            }
            Some(s)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    report(Event::Ready(pending));
    for command in rx {
        match command {
            Command::Save(token, text) => {
                let snapshot = Snapshot {
                    repo: repo.clone(),
                    file: file.clone(),
                    token,
                    text,
                };
                // Keep the lock and ownership of the previous snapshot across a
                // failed replacement. Retry must not load our own draft as pending.
                let result = serde_json::to_vec(&snapshot)
                    .map_err(io::Error::from)
                    .and_then(|bytes| write_replacing(&path, &bytes));
                report(if result.is_ok() {
                    Event::Saved
                } else {
                    Event::WriteFailed
                });
            }
            Command::Clear(reply) => {
                let removed = cleanup_staging(&folder).is_ok()
                    && match fs::remove_file(&path) {
                        Ok(()) => true,
                        Err(e) => e.kind() == io::ErrorKind::NotFound,
                    };
                let _ = reply.send(removed);
            }
        }
    }
    Ok(())
}

impl Recovery {
    // Explicit save/discard may close the process immediately. Wait for the worker's
    // acknowledgement, bounded in case the filesystem stalls.
    fn remove(&mut self) -> bool {
        let Some((tx, _)) = &self.worker else {
            return false;
        };
        if self.clearing.is_some() {
            return false;
        }
        let (reply, ack) = mpsc::channel();
        let ok = tx.send(Command::Clear(reply)).is_ok()
            && match ack.recv_timeout(Duration::from_secs(2)) {
                Ok(ok) => ok,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    self.clearing = Some(ack);
                    false
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => false,
            };
        self.cleanup_failed = !ok;
        ok
    }

    // Retain the worker while checking every tab. If another tab fails, tick
    // rewrites this draft without taking the lock again or losing its text.
    pub fn prepare_clear(&mut self) -> bool {
        self.poll();
        if self.clearing.is_some() {
            return false;
        }
        if self.pending.is_some() || self.loading || self.saved.is_none() {
            return true;
        }
        if !self.remove() {
            return false;
        }
        self.saved = None;
        self.due = Some(Instant::now());
        true
    }

    pub fn clear(&mut self) -> bool {
        if !self.prepare_clear() {
            return false;
        }
        *self = Self::default();
        true
    }

    fn retry(&mut self) {
        if self.retry_write {
            self.failed = false;
            self.due = Some(Instant::now());
        } else {
            *self = Self::default();
        }
    }

    pub fn ready(&self) -> bool {
        self.disabled
            || (self.worker.is_some() && !self.loading && self.pending.is_none() && !self.failed)
    }

    fn poll(&mut self) {
        // A timeout does not cancel a queued deletion. Never offer Restore
        // until the worker has definitively finished that request.
        if let Some(ack) = &self.clearing {
            match ack.try_recv() {
                Ok(true) => {
                    self.pending = None;
                    self.saved = None;
                    self.cleanup_failed = false;
                    self.clearing = None;
                    self.due = Some(Instant::now());
                }
                Ok(false) | Err(mpsc::TryRecvError::Disconnected) => {
                    self.cleanup_failed = true;
                    self.clearing = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let Some((_, events)) = &self.worker else {
            return;
        };
        loop {
            let event = match events.try_recv() {
                Ok(event) => event,
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    if self.loading || self.writing {
                        self.loading = false;
                        self.writing = false;
                        self.retry_write = false;
                        self.failed = true;
                    }
                    break;
                }
            };
            match event {
                Event::Ready(pending) => {
                    self.pending = pending;
                    self.loading = false;
                }
                Event::Saved => self.writing = false,
                Event::WriteFailed => {
                    self.writing = false;
                    self.failed = true;
                    self.retry_write = true;
                }
                Event::Error => {
                    self.loading = false;
                    self.failed = true;
                }
            }
        }
    }

    pub fn tick(
        &mut self,
        ctx: &egui::Context,
        token: &Option<String>,
        draft: &Option<String>,
        edits: u64,
    ) {
        self.poll();
        let Some((tx, _)) = &self.worker else { return };
        if self.pending.is_none()
            && !self.loading
            && !self.failed
            && !self.writing
            && self.clearing.is_none()
            && let (Some(text), Some(token)) = (draft.as_ref(), token.as_ref())
            && (self.retry_write
                || self
                    .saved
                    .as_ref()
                    .is_none_or(|(n, t)| *n != edits || t != token))
        {
            let due = *self
                .due
                .get_or_insert_with(|| Instant::now() + Duration::from_millis(600));
            if Instant::now() >= due {
                self.due = None;
                self.retry_write = false;
                self.writing = tx.send(Command::Save(token.clone(), text.clone())).is_ok();
                if self.writing {
                    self.saved = Some((edits, token.clone()));
                } else {
                    self.failed = true;
                }
            } else {
                ctx.request_repaint_after(due.saturating_duration_since(Instant::now()));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        settings: &crate::settings::Store,
        repo: &str,
        file: &str,
        token: &mut Option<String>,
        draft: &mut Option<String>,
        edits: &mut u64,
    ) -> bool {
        if self.worker.is_none() {
            let Some(dir) = settings.recovery_dir() else {
                self.disabled = true;
                return false;
            };
            let (tx, rx) = mpsc::channel();
            let (send, events) = mpsc::channel();
            self.worker = Some((tx, events));
            self.loading = true;
            let (ctx, repo, file) = (ui.ctx().clone(), repo.to_owned(), file.to_owned());
            std::thread::spawn(move || {
                let report = |event| {
                    let _ = send.send(event);
                    ctx.request_repaint();
                };
                if serve(&dir, repo, file, rx, report).is_err() {
                    report(Event::Error);
                }
            });
        }
        self.poll();
        if self.clearing.is_some() {
            ui.label(tr!("diff-recovery-loading"));
            ui.ctx().request_repaint_after(Duration::from_millis(100));
            return true;
        }
        if self.cleanup_failed {
            ui.label(tr!("diff-recovery-cleanup"));
        }
        if self.failed {
            ui.label(tr!("diff-recovery-unavailable"));
            if crate::app::widgets::small(ui, crate::app::widgets::Kind::Default, tr!("diff-recovery-retry")).clicked() {
                self.retry();
                ui.ctx().request_repaint();
                return true;
            }
            return false;
        }
        if self.loading {
            ui.label(tr!("diff-recovery-loading"));
            return true;
        }
        if let Some(s) = &self.pending {
            let matches = token.as_ref() == Some(&s.token) && draft.is_none();
            let mut restore = false;
            let mut remove = false;
            ui.horizontal_wrapped(|ui| {
                if matches {
                    ui.label(tr!("diff-recovery-found"));
                    restore = crate::app::widgets::small(ui, crate::app::widgets::Kind::Primary, tr!("diff-recovery-restore")).clicked();
                } else {
                    ui.label(tr!("diff-recovery-conflict"));
                }
                remove = crate::app::widgets::small(ui, crate::app::widgets::Kind::Default, tr!("diff-recovery-remove")).clicked();
            });
            if !matches {
                egui::ScrollArea::both().show(ui, |ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(&s.text).monospace()).selectable(true),
                    );
                });
            }
            if restore {
                *draft = self.pending.take().map(|s| s.text);
                *edits += 1;
                self.saved = Some((*edits, token.clone().unwrap_or_default()));
            } else if remove && self.remove() {
                self.pending = None;
            }
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_disconnected_worker_cannot_claim_a_snapshot_was_saved() {
        let (tx, rx) = mpsc::channel();
        let (_events, replies) = mpsc::channel();
        let mut recovery = Recovery { worker: Some((tx, replies)), due: Some(Instant::now()), ..Default::default() };
        drop(rx);
        recovery.tick(&egui::Context::default(), &Some("base".into()), &Some("draft".into()), 2);
        assert!(recovery.failed && !recovery.ready());
        assert!(recovery.saved.is_none());
    }

    #[test]
    fn a_write_retry_retains_ownership_and_uses_the_same_worker() {
        let (tx, rx) = mpsc::channel();
        let (events, replies) = mpsc::channel();
        let mut recovery = Recovery {
            worker: Some((tx, replies)),
            saved: Some((2, "base".into())),
            writing: true,
            ..Default::default()
        };
        events.send(Event::WriteFailed).unwrap();
        recovery.poll();
        recovery.retry();
        assert!(recovery.ready() && recovery.saved.is_some());
        recovery.tick(
            &egui::Context::default(),
            &Some("base".into()),
            &Some("new".into()),
            2,
        );
        assert!(matches!(rx.try_recv(), Ok(Command::Save(_, text)) if text == "new"));
        let t = std::thread::spawn(move || {
            let Command::Clear(reply) = rx.recv_timeout(Duration::from_secs(5)).unwrap() else {
                panic!()
            };
            reply.send(true).unwrap();
        });
        assert!(recovery.clear());
        t.join().unwrap();
    }

    #[test]
    fn a_late_delete_cannot_leave_a_restorable_draft() {
        let (reply, ack) = mpsc::channel();
        let mut recovery = Recovery {
            pending: Some(Snapshot {
                repo: "r".into(),
                file: "f".into(),
                token: "a".into(),
                text: "text".into(),
            }),
            clearing: Some(ack),
            ..Default::default()
        };
        assert!(!recovery.prepare_clear());
        assert!(recovery.clearing.is_some() && recovery.pending.is_some());
        reply.send(true).unwrap();
        recovery.poll();
        assert!(recovery.clearing.is_none() && recovery.pending.is_none());
    }

    #[test]
    fn failed_batch_cleanup_keeps_both_drafts_and_reschedules_the_first_backup() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app =
            crate::app::App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let mut drafts = Vec::new();
        let mut jobs = Vec::new();
        for (path, ok) in [("first", true), ("second", false)] {
            let tab = app.repo_tab_id(path);
            let d = &mut app.repo_mut(tab).unwrap().diff_ui;
            d.editing = true;
            d.draft = Some(path.into());
            let (tx, rx) = mpsc::channel();
            d.recovery = Recovery {
                worker: Some((tx, mpsc::channel().1)),
                saved: Some((0, "base".into())),
                ..Default::default()
            };
            drafts.push((tab, d.editor, d.edits));
            jobs.push(std::thread::spawn(move || {
                let Command::Clear(reply) = rx.recv_timeout(Duration::from_secs(5)).unwrap() else {
                    panic!()
                };
                reply.send(ok).unwrap();
            }));
        }
        app.finish_shutdown(&drafts);
        for job in jobs {
            job.join().unwrap();
        }
        assert!(!app.discarding);
        let first = &app.repo(drafts[0].0).unwrap().diff_ui;
        let second = &app.repo(drafts[1].0).unwrap().diff_ui;
        assert_eq!(first.draft.as_deref(), Some("first"));
        assert_eq!(second.draft.as_deref(), Some("second"));
        assert!(first.recovery.saved.is_none() && first.recovery.due.is_some());
        assert!(second.recovery.cleanup_failed);
    }

    #[test]
    fn failed_cleanup_can_be_retried_without_forgetting_the_backup() {
        let (tx, rx) = mpsc::channel();
        let mut r = Recovery {
            worker: Some((tx, mpsc::channel().1)),
            saved: Some((1, "token".into())),
            ..Default::default()
        };
        let t = std::thread::spawn(move || {
            for ok in [false, true] {
                let Command::Clear(reply) = rx.recv().unwrap() else {
                    panic!()
                };
                reply.send(ok).unwrap();
            }
        });
        assert!(!r.clear());
        assert!(r.saved.is_some());
        assert!(r.clear());
        assert!(r.worker.is_none());
        t.join().unwrap();
    }

    #[test]
    fn shutdown_removes_only_the_authorized_revision_after_success() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app =
            crate::app::App::new(&cc, Default::default(), crate::settings::Store::in_memory());
        let tab = app.repo_tab_id("shutdown-fixture");
        let (tx, rx) = mpsc::channel();
        let d = &mut app.repo_mut(tab).unwrap().diff_ui;
        d.editing = true;
        d.draft = Some("text".into());
        d.edits = 4;
        d.recovery = Recovery {
            worker: Some((tx, mpsc::channel().1)),
            saved: Some((4, "base".into())),
            ..Default::default()
        };
        app.discarding = true;
        let authorized = app.shutdown_drafts();
        app.discarding = false;
        assert_eq!(authorized.len(), 1);
        assert!(
            matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty)),
            "a failed install keeps the backup"
        );
        let t = std::thread::spawn(move || {
            let Command::Clear(reply) = rx.recv_timeout(Duration::from_secs(5)).unwrap() else {
                panic!()
            };
            reply.send(true).unwrap();
        });
        app.finish_shutdown(&authorized);
        t.join().unwrap();
        assert!(app.repo(tab).unwrap().diff_ui.recovery.worker.is_none());
    }

    #[test]
    fn background_tick_saves_without_drawing_the_tab() {
        let (tx, rx) = mpsc::channel();
        let mut r = Recovery {
            worker: Some((tx, mpsc::channel().1)),
            due: Some(Instant::now()),
            ..Default::default()
        };
        r.tick(
            &egui::Context::default(),
            &Some("base".into()),
            &Some("text".into()),
            4,
        );
        assert!(matches!(rx.try_recv(), Ok(Command::Save(_,text)) if text == "text"));
    }

    #[test]
    fn interrupted_session_recovers_latest_and_explicit_clear_removes_it() {
        let dir = tempfile::tempdir().unwrap();
        let run = |repo: &str, commands: Vec<Command>| {
            let (tx, rx) = mpsc::channel();
            for c in commands {
                tx.send(c).unwrap();
            }
            drop(tx);
            let found = std::cell::RefCell::new(None);
            serve(dir.path(), repo.into(), "a".into(), rx, |event| {
                if let Event::Ready(s) = event {
                    found.replace(s);
                }
            })
            .unwrap();
            found.into_inner()
        };
        assert!(
            run(
                "one",
                vec![
                    Command::Save("base".into(), "old".into()),
                    Command::Save("base".into(), "new".into())
                ]
            )
            .is_none()
        );
        assert!(run("two", vec![]).is_none());
        let folder = dir
            .path()
            .join(format!("{}.draft", content_token(Some(b"one\0a"))));
        let orphan = folder.join(".tmp-abandoned");
        fs::write(&orphan, "unfinished draft").unwrap();
        let recovered = run("one", vec![Command::Clear(mpsc::channel().0)]).unwrap();
        assert!(!orphan.exists());
        assert_eq!(recovered.text, "new");
        assert_eq!(recovered.token, "base");
        assert!(run("one", vec![]).is_none());
    }
}
