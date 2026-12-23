//! Asks red's private code and writes the answers down. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/recorder/mod.rs`.
mod config;
mod editing;
mod syntax;
mod text;
mod ui;

use std::path::Path;

/// Writes the fixtures below the port's root.
pub fn run(root: &Path) -> anyhow::Result<()> {
    // Some questions end red, which is an answer too.
    if std::env::var_os("RED_SHOW_PANICS").is_none() {
        std::panic::set_hook(Box::new(|_| ()));
    }
    let done = std::panic::catch_unwind(|| parts(root));
    let _ = std::panic::take_hook();
    done.unwrap_or_else(|_| anyhow::bail!("a recorder ended early"))
}

fn parts(root: &Path) -> anyhow::Result<()> {
    crate::theme::recorder::run(&root.join("red/theme/fixtures"))?;
    text::run(&root.join("red/text/fixtures"))?;
    editing::run(&root.join("red/editing/fixtures"))?;
    ui::run(&root.join("red/ui/fixtures"))?;
    syntax::run(&root.join("red/syntax/fixtures"))?;
    config::run(&root.join("red/config/fixtures"))
}

fn lines(values: impl IntoIterator<Item = serde_json::Value>) -> String {
    values.into_iter().map(|value| format!("{value}\n")).collect()
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % limit
    }
}
