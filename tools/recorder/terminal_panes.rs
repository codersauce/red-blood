//! The parts of red's terminal panes that a recording compares. This isn't part of red: `tools/recorder/copy-terminals`
//! puts it at `src/editor/terminal_windows/recorder.rs`.
use serde_json::{json, Value};

use super::*;

impl TerminalManager {
    pub(in crate::editor) fn recorded(&self, place: impl Fn(BufferId) -> Option<usize>) -> Value {
        if self.panes.is_empty() {
            return Value::Null;
        }
        let panes = self.panes.iter().map(|pane| {
            json!({
                "buffer": place(pane.buffer_id),
                "handle": pane.handle,
                "command": pane.command,
                "label": pane.label,
                "frozen": pane.frozen.is_some(),
                "exit": pane.exit.map(|exit| json!([exit.status.code, exit.keep, exit.announced])),
                "busy": pane.session.is_busy(),
                "size": pane.session.size(),
                "title": pane.session.title(),
            })
        });
        json!(panes.collect::<Vec<_>>())
    }
}
