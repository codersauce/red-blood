//! A stand-in for Copilot's language server in recordings of the whole editor. Part of `tools/recorder`, not of red.
//! `copy-lsp` puts it at `src/copilot/recorder/scripted.rs`.
//!
//! There's no process and no task: `run` of `copilot.rs` happens here step by step, with red's own `Protocol`. Red's task
//! takes whatever is ready first. Here a cancelled request comes first, then what the user did, then the next request.
use futures::FutureExt;

use super::super::*;
use super::messages;
use crate::editor::recorder::plugins::clock;

pub(crate) struct Provider {
    protocol: Protocol<Vec<u8>>,
    requests: watch::Receiver<Option<CompletionRequest>>,
    controls: mpsc::Receiver<Control>,
    events: mpsc::Sender<Event>,
    initialized: bool,
    deferred: Vec<Control>,
    started: std::time::Instant,
    /// The request that waits for an answer, and since when.
    asked: Option<(u64, std::time::Instant)>,
    ended: bool,
}

/// Stands in for `Bridge::start`. No program is ever found in a folder called `/missing`.
pub(in crate::copilot) fn start(config: &CopilotConfig, root: &std::path::Path) -> Option<Bridge> {
    if !crate::lsp::client::recorder::scripted::enabled() {
        return None;
    }
    let (desired, requests) = watch::channel(None);
    let (controls, commands) = mpsc::channel(32);
    let (events_tx, events) = mpsc::channel(32);
    if config.command.starts_with("/missing/") {
        let missing = std::io::Error::from_raw_os_error(2);
        let _ = events_tx.try_send(Event::Stopped(format!("Copilot: {:#}", not_started::<()>(Err(missing), config).unwrap_err())));
    } else {
        let mut protocol = Protocol { writer: Vec::new(), next_id: 0, pending: HashMap::new(), completion: None, document: None };
        now(protocol.request("initialize", first_message(root).expect("a folder"), Pending::Initialize)).expect("a Vec takes everything");
        crate::lsp::client::recorder::scripted::add_copilot(Provider {
            protocol,
            requests,
            controls: commands,
            events: events_tx,
            initialized: false,
            deferred: Vec::new(),
            started: clock(),
            asked: None,
            ended: false,
        });
    }
    Some(Bridge { desired, controls, events, worker: tokio::spawn(std::future::pending()) })
}

/// Nothing here ever waits.
fn now<T>(work: impl std::future::Future<Output = T>) -> T {
    work.now_or_never().expect("a stand-in never waits")
}

impl Provider {
    /// How many requests red has sent.
    pub(crate) fn asked(&self) -> usize {
        self.protocol.next_id as usize
    }

    /// Copilot writes a message. `to` is the number of the request it answers, from 1.
    pub(crate) fn say(&mut self, mut message: Value, to: Option<usize>) {
        if let Some(to) = to {
            if to == 0 || to > self.asked() {
                return; // Red hasn't asked that much.
            }
            message["id"] = json!(to);
        }
        if self.ended {
            return;
        }
        match now(handle_message(&mut self.protocol, message, &self.events)) {
            Ok(true) => {
                self.initialized = true;
                for control in std::mem::take(&mut self.deferred) {
                    now(self.protocol.control(control)).expect("a Vec takes everything");
                }
            }
            Ok(false) => {}
            Err(error) => self.fail(&format!("{error:#}")),
        }
    }

    /// The program or the connection to it ends.
    pub(crate) fn fail(&mut self, reason: &str) {
        if !self.ended {
            self.ended = true;
            let _ = self.events.try_send(Event::Stopped(format!("Copilot: {reason}")));
        }
    }

    /// The clock went on.
    pub(crate) fn time_passes(&mut self) {
        if !self.initialized && clock() >= self.started + REQUEST_TIMEOUT {
            self.fail("initialization timed out");
        }
        if self.asked.is_some_and(|(_, since)| clock() >= since + REQUEST_TIMEOUT) {
            now(self.protocol.cancel()).expect("a Vec takes everything");
        }
    }

    /// Does what the editor asked for since the last look. Returns what that and the answers sent.
    pub(crate) fn sent(&mut self) -> Vec<Value> {
        let dropped = self.requests.has_changed().is_err();
        if !self.ended && !dropped {
            self.exchange().expect("a Vec takes everything");
        }
        let mut sent = now(messages(&std::mem::take(&mut self.protocol.writer))).expect("red sends JSON");
        for message in &mut sent {
            if message["method"] == "initialize" {
                message["params"]["processId"] = json!("red");
            }
        }
        if dropped && !self.ended {
            self.ended = true;
            sent.push(json!("killed"));
        }
        sent
    }

    fn exchange(&mut self) -> Result<()> {
        let changed = self.initialized && self.requests.has_changed()?;
        if changed {
            now(self.protocol.cancel())?;
        }
        while let Ok(control) = self.controls.try_recv() {
            if self.initialized {
                now(self.protocol.control(control))?;
            } else if self.deferred.len() < 32 {
                self.deferred.push(control);
            }
        }
        if changed {
            let request = self.requests.borrow_and_update().clone();
            if let Some(request) = request {
                now(self.protocol.complete(request))?;
            }
        }
        let current = self.protocol.completion.map(|(id, _)| id);
        if self.asked.map(|(id, _)| id) != current {
            self.asked = current.map(|id| (id, clock()));
        }
        Ok(())
    }
}
