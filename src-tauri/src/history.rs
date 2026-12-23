//! When each bot was up or failing during the last 24 hours (`history.json`).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::supervisor::BotState;

pub const WINDOW_MS: i64 = 24 * 60 * 60 * 1000;
/// Open spans are written this often, so a killed host loses at most this much.
pub const SAVE_EVERY: Duration = Duration::from_secs(60);

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub from: i64,
    pub to: i64,
    /// Running, as opposed to waiting to restart after a failure.
    pub up: bool,
}

#[derive(Default)]
struct Inner {
    spans: HashMap<String, Vec<Span>>,
    /// Bots whose last span is still going on.
    open: HashMap<String, bool>,
}

pub struct History {
    path: PathBuf,
    inner: Mutex<Inner>,
}

impl History {
    /// A missing or unreadable file only means an empty strip.
    pub fn load(path: PathBuf) -> Self {
        let spans = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { path, inner: Mutex::new(Inner { spans, open: HashMap::new() }) }
    }

    /// Feed every state change; repeats of the same state are fine.
    pub fn record(&self, id: &str, state: &BotState, now: i64) {
        let up = match state {
            BotState::Running { .. } => Some(true),
            BotState::Backoff { .. } => Some(false),
            BotState::Stopped | BotState::Starting | BotState::Stopping => None,
        };
        let mut inner = self.inner.lock().unwrap();
        if inner.open.get(id).copied() == up {
            return;
        }
        inner.extend_open(now);
        match up {
            Some(up) => {
                inner.open.insert(id.to_string(), up);
                inner.spans.entry(id.to_string()).or_default().push(Span { from: now, to: now, up });
            }
            None => {
                inner.open.remove(id);
            }
        }
        inner.prune(now);
        self.save(&inner);
    }

    /// Call every `SAVE_EVERY`.
    pub fn tick(&self, now: i64) {
        let mut inner = self.inner.lock().unwrap();
        if inner.open.is_empty() {
            return;
        }
        inner.extend_open(now);
        inner.prune(now);
        self.save(&inner);
    }

    pub fn spans(&self, id: &str, now: i64) -> Vec<Span> {
        let mut inner = self.inner.lock().unwrap();
        inner.extend_open(now);
        inner.prune(now);
        inner.spans.get(id).cloned().unwrap_or_default()
    }

    pub fn forget(&self, id: &str) {
        let mut inner = self.inner.lock().unwrap();
        inner.open.remove(id);
        inner.spans.remove(id);
        self.save(&inner);
    }

    /// Losing this file costs a picture, never a bot, so errors are ignored.
    fn save(&self, inner: &Inner) {
        let tmp = self.path.with_extension("json.tmp");
        if let Ok(bytes) = serde_json::to_vec(&inner.spans) {
            let _ = std::fs::write(&tmp, bytes).and_then(|()| std::fs::rename(&tmp, &self.path));
        }
    }
}

impl Inner {
    fn extend_open(&mut self, now: i64) {
        for id in self.open.keys() {
            if let Some(last) = self.spans.get_mut(id).and_then(|s| s.last_mut()) {
                last.to = now;
            }
        }
    }

    fn prune(&mut self, now: i64) {
        self.spans.retain(|_, spans| {
            spans.retain(|s| s.to >= now - WINDOW_MS);
            !spans.is_empty()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: BotState = BotState::Running { pid: 1, since_ms: 0 };
    const WAIT: BotState = BotState::Backoff { until_ms: 0, attempt: 0 };

    #[test]
    fn spans_follow_the_states_and_survive_a_reload() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        let h = History::load(path.clone());
        h.record("a", &UP, 1000);
        h.record("a", &UP, 1500);
        h.record("a", &WAIT, 2000);
        h.record("a", &BotState::Starting, 3000);
        h.record("a", &UP, 3100);
        let expect = |end| {
            vec![
                Span { from: 1000, to: 2000, up: true },
                Span { from: 2000, to: 3000, up: false },
                Span { from: 3100, to: end, up: true },
            ]
        };
        assert_eq!(h.spans("a", 4000), expect(4000));
        h.tick(5000);

        // Killed here: the reloaded span ends at the last tick, not at "now".
        let again = History::load(path);
        assert_eq!(again.spans("a", 9000), expect(5000));
        again.forget("a");
        assert!(again.spans("a", 9000).is_empty());
    }

    #[test]
    fn old_spans_drop_out() {
        let dir = tempfile::tempdir().unwrap();
        let h = History::load(dir.path().join("history.json"));
        h.record("a", &UP, 0);
        h.record("a", &BotState::Stopped, 10);
        h.record("b", &UP, 0);
        assert!(h.spans("a", WINDOW_MS + 11).is_empty());
        assert_eq!(h.spans("b", WINDOW_MS + 11).len(), 1, "a span still going on stays");
    }
}
