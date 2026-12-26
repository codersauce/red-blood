//! What the programs in red's terminals do in a recording. This isn't part of red: `tools/recorder/copy-terminals` puts
//! it at `src/editor/recorder/terminals.rs`. The stand-ins themselves are in `terminal_programs.rs`, and only a build
//! with the feature `terminal` has them.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::Editor;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Program {
    /// Text and escape sequences, for all of it that red reads at once.
    Prints(String),
    /// With this exit code. Nothing more comes from it.
    Ends(u32),
    /// The shell runs another program in front of itself.
    Starts,
    /// The shell is in front again.
    Returns,
    /// Another program takes the place of the first one, as with `exec`.
    Becomes(String),
    /// It reads key by key, as a shell does at its prompt.
    EditsLine(bool),
    MovesTo(String),
}

#[cfg(feature = "terminal")]
pub use crate::embedded_terminal::recorder::{act, asked, enable};

#[cfg(not(feature = "terminal"))]
pub fn enable() {}

#[cfg(not(feature = "terminal"))]
pub fn asked() -> Vec<(usize, Value)> {
    Vec::new()
}

#[cfg(not(feature = "terminal"))]
pub fn act(_: usize, _: Program) -> anyhow::Result<()> {
    anyhow::bail!("this build has no terminals")
}

impl Editor {
    /// Every open terminal, the last one used at the end. `Null` without any.
    pub(super) fn recorded_terminals(&self) -> Value {
        self.terminals.recorded(|id| self.preview_buffer_index(id))
    }
}
