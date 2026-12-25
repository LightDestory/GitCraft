//! Author and commit summaries for the visible lines of the modified file.
use super::{DiffSource, DiffTarget, FontId, Ui, WORKDIR, p, widgets};
use gitcraft_core::files::BlameLine;
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, mpsc},
};
use crate::app::theme::text;

#[derive(Default)]
pub struct InlineBlame {
    pub enabled: bool,
    generation: Option<u64>,
    pending: Option<mpsc::Receiver<Result<Vec<Arc<str>>, String>>>,
    result: Option<Result<Vec<Arc<str>>, String>>,
}

fn labels(lines: Vec<BlameLine>, text: &str) -> Result<Vec<Arc<str>>, String> {
    let mut shown = text.lines();
    let stale = || tr!("diff-inline-blame-stale").to_owned();
    let mut labels = Vec::with_capacity(lines.len());
    let mut summaries = HashMap::<String, Arc<str>>::new();
    for (i, line) in lines.into_iter().enumerate() {
        if line.line != i + 1 || shown.next() != Some(line.text.as_str()) {
            return Err(stale());
        }
        if let Some(label) = summaries.get(&line.sha) {
            labels.push(label.clone());
            continue;
        }
        let label = Arc::<str>::from(if line.sha.bytes().all(|b| b == b'0') {
            tr!("repo-blame-uncommitted").to_owned()
        } else {
            // Cap repeated metadata before retaining it for a long file.
            let author: String = line.author.chars().take(64).collect();
            let subject: String = line.summary.chars().take(120).collect();
            format!(
                "{author} · {} · {subject}",
                line.sha.get(..8).unwrap_or_default()
            )
        });
        summaries.insert(line.sha, label.clone());
        labels.push(label);
    }
    if shown.next().is_some() {
        return Err(stale());
    }
    Ok(labels)
}

impl InlineBlame {
    pub fn lines(&self, generation: u64, draft: bool) -> Option<&[Arc<str>]> {
        if !self.enabled || draft || self.generation != Some(generation) {
            return None;
        }
        self.result.as_ref()?.as_deref().ok()
    }

    pub fn load(
        &mut self,
        ui: &mut Ui,
        generation: u64,
        repo: &str,
        target: &DiffTarget,
        ignore: bool,
        text: &str,
    ) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.result = Some(result);
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.result = Some(Err(tr!("diff-inline-blame-stale").to_owned()));
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        // One in flight per editor. A newer read invalidates both successes and failures.
        if self.generation != Some(generation) && self.pending.is_none() {
            let rev = match &target.source {
                DiffSource::Staged => return,
                DiffSource::Commit(sha) => Some(sha.clone()),
                DiffSource::Range(_, to) if to != WORKDIR => Some(to.clone()),
                _ => None,
            };
            let (tx, rx) = mpsc::channel();
            self.generation = Some(generation);
            self.result = None;
            self.pending = Some(rx);
            let (repo, file, ctx, shown) = (
                repo.to_owned(),
                target.file.clone(),
                ui.ctx().clone(),
                text.to_owned(),
            );
            std::thread::spawn(move || {
                let result =
                    gitcraft_core::files::blame(Path::new(&repo), &file, rev.as_deref(), ignore)
                        .and_then(|lines| labels(lines, &shown));
                if tx.send(result).is_ok() {
                    ctx.request_repaint();
                }
            });
        }
        if let Some(Err(error)) = &self.result {
            ui.label(error);
        }
        if self.pending.is_some() {
            ui.label(tr!("repo-loading-blame"));
        }
    }
}

pub(super) fn paint(ui: &Ui, painter: &egui::Painter, label: &str, right: f32, y: f32) {
    let x = right + 18.0;
    let room = painter.clip_rect().right() - x - 4.0;
    if room < 48.0 {
        return;
    }
    let color = p().fg3;
    let g = widgets::fit(ui, label, FontId::proportional(text::CAPTION), color, room);
    painter.galley(egui::pos2(x, y - g.size().y / 2.0), g, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(line: usize, text: &str) -> BlameLine {
        BlameLine {
            sha: "abcd1234".into(),
            author: "Ada".into(),
            time: 0,
            summary: "Change".into(),
            line,
            text: text.into(),
            terminator: "\n",
            previous: None,
        }
    }

    #[test]
    fn annotations_require_matching_text_and_revision() {
        let result = labels(vec![row(1, "a"), row(2, "b")], "a\r\nb\r\n").unwrap();
        assert!(result[0].contains("abcd1234"));
        assert!(labels(vec![row(1, "a")], "a\nb").is_err());
        assert!(labels(vec![row(1, "b")], "a").is_err());
        assert!(labels(vec![row(2, "b")], "b").is_err());
        let view = InlineBlame {
            enabled: true,
            generation: Some(1),
            pending: None,
            result: Some(Ok(result)),
        };
        assert!(view.lines(1, false).is_some());
        assert!(view.lines(2, false).is_none());
        assert!(view.lines(1, true).is_none());
    }
}
