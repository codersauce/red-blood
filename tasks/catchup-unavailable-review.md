model: ada
effort: high
kind: review

# Check the notice for a command whose plugin is missing or stopped

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

A key such as `Space t` runs a plugin's command, which usually opens a picker, and people type its filter at once. If the plugin is missing, switched off or was stopped, those keys used to run as commands and changed the text. Now a notice opens in the picker's place and takes the keys until Escape. The newer Rust has this already. Its code is at the end of this task, because `rust/red` has an older version.

Look at commit f76849ed: `red/ui/unavailable.blood`, `red/editor/plugins/commands.blood`, `red/plugin/registry/commands.blood`, the changes in `red/editor/plugins/lifecycle.blood`, and `publish_resize` in `red/editor/run_loop.blood`. In the port, the editor and the plugin runtime are apart: `execute_plugin_command` works from a copy of the registry's facts and notes the command, and `deliver_plugin_command` runs it later in the turn (improvements 7 and 23 in `IMPROVEMENTS.md`). `red/fixtures/next/unavailable.jsonl` has 12 sessions of the newer Rust, and the port agrees with all of them.

Questions:

- Can a key or a paste that was typed for the missing interface still reach the text, a macro, the dot command or another dialog? Think of keys that arrive together, counts, mappings with several actions, `:` commands and the detached session.
- Can the notice open although a plugin provides the command, for example while plugins start or reload, or after a note that isn't delivered yet? Can it replace a dialog that the user needs, or leave a dialog's callbacks waiting?
- Is there a case where the newer Rust shows the notice and the port doesn't, or the other way round? Think of plugins that speak JSON-RPC and start on their first command.
- Every plugin command now asks for the background service before the next key. Can that loop, block the keys, or run something twice?
- Does the layout agree with the Rust for tiny windows, long words, wide letters and empty reasons?
- `Runtime.execute` still exists next to `execute_if_available`. Does each caller use the right one?
- The message on the last row now stays when the window changes size. Is anything else in `publish_resize` different from an action that tells the plugins?
- Which case do the tests leave out?

A small test that shows a finding helps. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## The newer Rust: src/ui/unavailable.rs

```rust
//! Modal notice for a command that could not open its interface.
//!
//! It takes the place of the missing interface: keys typed for a picker that never opened stay
//! here instead of running as editor commands, until Escape returns to the editor.

use super::{
    dialog::{Dialog, SurfaceRole},
    Component, SurfaceSource, UiAction,
};
use crate::{theme::Theme, ui::RenderBuffer, unicode_utils::display_width};

const MAX_WIDTH: usize = 64;

pub(crate) struct UnavailableNotice {
    reason: String,
    lines: Vec<String>,
    theme: Theme,
    dialog: Dialog,
}

impl UnavailableNotice {
    pub(crate) fn new(host: &(impl SurfaceSource + ?Sized), reason: impl Into<String>) -> Self {
        let view = host.surface_view();
        let title = Some("Command unavailable".to_string());
        let mut notice = Self {
            reason: reason.into(),
            lines: Vec::new(),
            theme: view.theme.clone(),
            dialog: Dialog::new(title, 0, 0, 0, 0, SurfaceRole::Dialog),
        };
        notice.dialog.set_actions(notice.surface_actions());
        notice.reflow(view.width, view.height);
        notice
    }

    fn reflow(&mut self, viewport_width: usize, viewport_height: usize) {
        let limit = viewport_width.saturating_sub(2).clamp(1, MAX_WIDTH);
        self.lines = self
            .reason
            .lines()
            .flat_map(|line| textwrap::wrap(line, limit))
            .map(|line| line.into_owned())
            .collect();
        let title = self.dialog.title().map_or(0, display_width) + 2;
        let width = self.lines.iter().map(|line| display_width(line)).max();
        let width = width.unwrap_or(0).max(title).min(limit);
        // One empty row separates the text from the footer.
        let height = (self.lines.len() + 2).min(viewport_height.saturating_sub(2));
        self.dialog.place(
            viewport_width.saturating_sub(width + 2) / 2,
            viewport_height.saturating_sub(height + 2) / 2,
            width,
            height,
        );
    }
}

impl Component for UnavailableNotice {
    fn shortcut_context(&self) -> &str {
        self.dialog.title().unwrap_or("Dialog")
    }

    fn surface_actions(&self) -> Vec<UiAction> {
        vec![UiAction::new("close", "Esc", "close")]
    }

    fn resize(&mut self, viewport_width: usize, viewport_height: usize) -> bool {
        self.reflow(viewport_width, viewport_height);
        true
    }

    fn set_theme(&mut self, theme: &Theme) {
        self.theme = theme.clone();
    }

    fn draw(&self, buffer: &mut RenderBuffer) -> anyhow::Result<()> {
        self.dialog.draw(buffer, &self.theme);
        let style = self
            .theme
            .ui_style
            .dialog
            .with_concrete_bg(self.theme.concrete_popup_bg());
        let rows = self.dialog.height.saturating_sub(1);
        for (row, line) in self.lines.iter().take(rows).enumerate() {
            buffer.set_text(self.dialog.x + 1, self.dialog.y + 1 + row, line, &style);
        }
        Ok(())
    }
}
```

## The newer Rust: src/editor.rs

```rust
    async fn execute_plugin_command(
        &mut self,
        render_buffer: &mut RenderBuffer,
        runtime: &mut Runtime,
        command: &str,
    ) -> anyhow::Result<()> {
        // The command may have asked for a picker or another dialog. Open it before the next
        // key, which was typed for that dialog and must not run as an editor command.
        self.service_background_before_next_input = true;
        if let Some(warning) = self
            .plugin_registry
            .quarantined_command_warning(runtime, command)
        {
            return self
                .show_unavailable_command(render_buffer, runtime, warning)
                .await;
        }
        let document = self.current_buffer().id();
        match self
            .plugin_registry
            .start_rpc_command(runtime, command, document)
            .await
        {
            Ok(Some(token)) => {
                if token.awaits_activation(&self.plugin_registry) {
                    let name = crate::command::split_invocation(command).0;
                    self.set_routine_foreground_message(
                        Severity::Info,
                        format!(
                            "plugin `{}` is starting; `{name}` runs once it is ready",
                            token.owner()
                        ),
                    );
                    self.draw_commandline(render_buffer);
                }
                self.rpc_commands.started(token);
            }
            Ok(None) => {
                let execution = self
                    .plugin_registry
                    .execute_if_available(runtime, command)
                    .await?;
                if let CommandExecution::Unavailable { stopped } = execution {
                    let reason =
                        stopped.unwrap_or_else(|| self.missing_plugin_command_reason(command));
                    return self
                        .show_unavailable_command(render_buffer, runtime, reason)
                        .await;
                }
            }
            // A refusal answers this keypress, so it must replace the foreground
            // "is starting" notice instead of queuing behind it until it expires.
            Err(error) => {
                self.set_routine_foreground_message(Severity::Warning, error.to_string());
                self.draw_commandline(render_buffer);
            }
        }
        Ok(())
    }

    /// Explains a key binding whose command no plugin provides.
    fn missing_plugin_command_reason(&self, command: &str) -> String {
        let name = crate::command::split_invocation(command).0;
        let mut disabled: Vec<_> = self.config.disabled_plugin_paths.keys().collect();
        disabled.sort_unstable();
        let cause = if self.config.plugins.is_empty() && !self.config_diagnostics.is_empty() {
            "Red started without plugins because the configuration has an error; \
             run :config-diagnostics to see it."
                .to_string()
        } else if disabled.is_empty() {
            "No loaded plugin provides it.".to_string()
        } else {
            let disabled: Vec<_> = disabled.iter().map(|name| format!("`{name}`")).collect();
            format!(
                "No loaded plugin provides it. Disabled in the configuration: {}.",
                disabled.join(", ")
            )
        };
        format!("`{name}` is unavailable. {cause}")
    }

    /// Reports a command that cannot run and keeps the keys typed for its interface out of the
    /// document until the notice is closed.
    async fn show_unavailable_command(
        &mut self,
        render_buffer: &mut RenderBuffer,
        runtime: &mut Runtime,
        reason: String,
    ) -> anyhow::Result<()> {
        self.set_routine_foreground_message(Severity::Warning, reason.clone());
        self.release_current_dialog_callbacks(runtime).await;
        self.current_dialog = Some(Box::new(UnavailableNotice::new(self, reason)));
        self.render(render_buffer)
    }
```

Which actions keep the message on the last row:

```rust
        // The LSP response sets the result message before closing the loading picker.
        let keeps_message = match action {
            Action::CloseDialog => self.code_action_picker_is_open(),
            // Language servers cause these at any time, not the user.
            Action::RefreshDiagnostics
            | Action::NotifyPlugins(..)
            | Action::ResolvePluginRequest(..) => true,
            _ => false,
        };
        if !keeps_message {
            self.set_legacy_message(None);
        }
        if self.intercept_learn_action(action, buffer, runtime).await? {
            return Ok(false);
```

## The newer Rust: the plugin runtime

```rust
// src/plugin/registry.rs
/// Whether a plugin command reached a plugin.
pub(crate) enum CommandExecution {
    /// An active plugin ran the command, even if its callback then failed.
    Ran,
    /// No active plugin provides the command.
    Unavailable {
        /// Why the plugin that provided the command was stopped, if one did.
        stopped: Option<String>,
    },
}

// src/plugin/registry.rs
    /// Returns the record for `command` if the plugin that owned it is still quarantined.
    fn quarantined_command(&self, command: &str) -> Option<&QuarantinedCommand> {
        [command, crate::command::split_invocation(command).0]
            .into_iter()
            .find_map(|name| self.quarantined_commands.get(name))
            .filter(|quarantined| {
                matches!(
                    self.statuses.get(&quarantined.plugin),
                    Some(PluginStatus::Quarantined { .. })
                )
            })
    }

// src/plugin/registry.rs
    /// Explains why `command` is unavailable when no active plugin provides it
    /// and the plugin that did is quarantined.
    pub(crate) fn quarantined_command_warning(
        &self,
        runtime: &Runtime,
        command: &str,
    ) -> Option<String> {
        if self.command_plugin(runtime, command).is_some() {
            return None;
        }
        let quarantined = self.quarantined_command(command)?;
        self.quarantine_explanation(command, &quarantined.plugin)
    }

// src/plugin/registry.rs
    /// Executes a plugin command and quarantines its owner on callback failure.
    pub async fn execute(&mut self, runtime: &mut Runtime, command: &str) -> anyhow::Result<()> {
        if let CommandExecution::Unavailable { stopped } =
            self.execute_if_available(runtime, command).await?
        {
            let warning = stopped.unwrap_or_else(|| format!("unknown plugin command `{command}`"));
            runtime.send_request(PluginRequest::Action(Action::PrintWarning(warning)));
        }
        Ok(())
    }

// src/plugin/registry.rs
fn quarantined_command_message(command: &str, plugin: &str, diagnostic: &str) -> String {
    format!(
        "`{command}` is unavailable because plugin `{plugin}` was stopped: {}",
        quarantine_reason(diagnostic)
    )
}

// src/plugin/registry.rs
    /// Like [`Self::execute`], but leaves it to the caller to report a command that no plugin
    /// provides.
    pub(crate) async fn execute_if_available(
        &mut self,
        runtime: &mut Runtime,
        command: &str,
    ) -> anyhow::Result<CommandExecution> {
        Box::pin(self.execute_inner(runtime, command)).await
    }
```
