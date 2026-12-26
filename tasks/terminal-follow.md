model: ada
effort: high
kind: translate
write: red/editor/terminals/watch_events.blood
write: red/editor/terminals/watch_events_tests.blood
write: red/editor/terminals/watch_view.blood
write: red/editor/terminals/watch_view_tests.blood
write: red/editor/terminals/watch_input.blood
write: red/editor/terminals/watch_input_tests.blood
write: red/editor/terminals/watch_helpers_tests.blood
write: red/editor/terminals/draw.blood
write: red/editor/terminals/keys.blood
write: red/editor/terminals/service.blood
write: red/editor/terminals/toggle.blood
write: red/terminal/windows/panes.blood
write: red/editor/agent/preview.blood
write: red/editor/agent/follow.blood
write: red/editor/agent/events.blood
write: red/editor/agent/manager.blood
write: red/editor/agent/pane_state.blood
write: red/editor/agent/service.blood
write: red/editor/agent/commands.blood
write: red/editor/agent/tool_calls.blood
write: red/editor/agent/write.blood
write: red/editor/agent/losses.blood
write: red/editor/agent/edit_decision.blood
write: red/editor/agent/pane_events.blood
write: red/editor/plugins/panel_keys.blood
write: red/editor/plugins/panel_requests.blood
write: red/editor/rendering/agent_preview.blood
write: red/editor/rendering/frame.blood
check: blood check && blood lint red/editor/terminals red/editor/agent red/editor/rendering

# Show the commands an agent runs in Follow

While the user watches the agent (Follow), red shows the command that the agent runs in place of the edited file, and Alt-t opens it as a terminal window. `red/terminal/watch/` already knows the commands (`Watch`, `Command`, `Ink`, `Look`). This task connects it with the editor. The Rust is at the end of this file: the `impl Editor` of `src/editor/agent_watch.rs`, what calls it, and its tests.

## What to write

- **`watch_events.blood`:** `agent_command_event`, `end_agent_commands`, `forget_agent_commands`, `end_agent_terminals`, `clear_agent_preview`, and the polling (`reveal_agent_command`, `poll_agent_watch`). Every one takes the time as an argument, as Rust's `_at` functions do.
- **`watch_view.blood`:** `agent_watch_window`, `agent_watch_size`, and the painting with `tint` and `sparks`.
- **`watch_input.blood`:** the keys, the mouse, `open_command` and what it opens a window with (`open_agent_terminal`, `focus_agent_terminal`, `show_agent_terminal`).
- **The tests:** port all of `agent_watch_tests.rs` with the same values, except `unwatched_output_keeps_its_end_and_its_characters` and `error_lines_are_recognized_across_tools`, which are in `red/terminal/watch` already. Write them first. `helpers_tests.blood` has the editor with stand-in programs and keys, and `red/editor/agent/preview_tests.blood` has an agent pane and an edit. The terminals' screens are `red.terminal.PlainEmulator`, which has no colors but keeps text. Every test closes what it opened and checks that no screen stays open, as `close_stage` does.
- **The state:** `watch: red.terminal.watch.Watch` in the editor's `terminals`. `Watch.close` runs wherever the Rust drops the watch, and when red exits.

## How it differs from the Rust here

- **Painting has no services and may only paint some of the rows.** `draw.blood` shows the pattern: `prepare_terminals` resizes and reads the screens while the frame is prepared, and `render_terminal_window` only paints what's kept. Do the same: prepare the command with its size, colors and output, and keep `Look`, runs, tinted rows and the marker for the painting. `red/editor/rendering/agent_preview.blood` has `prepare_agent_preview` and `PreviewFrame` for the edited file. `Command.painted` and `Watch.marker` are set where the frame is prepared.
- **A window names its buffer by its ID, not by its index.**
- `red.agent.CommandEvent` arrives as `TurnEventKind.Command(event)`. Its arm in `red/editor/agent/events.blood` does nothing yet. The turn's end, a new conversation and a lost agent call the functions here, where the Rust's callers do.
- `Pane` (`red/terminal/windows/panes.blood`) has `agent`, `owned`, `ending` and `frozen`. Its Rust methods `feed`, `end` and `settle` are at the end too. Port them there as methods of `Pane`.
- `agent_preview_window` is newer than what `red/editor/agent/preview.blood` does: it also borrows the largest window with a file, and never covers a terminal. Bring `agent_preview` up to it. The same goes for `load_agent_draft` with its shorter message, which both previews share.
- **No terminal of red's own runs an agent's command yet** (`agent_terminals.rs`, `terminal_control.rs`, `shared_terminals.rs` come later). `Command.owned` and `Pane.owned` are always false. In a branch that's only for those, call `todo.port("src/editor/FILE.rs:LINE name")`, so that nobody forgets it, but never where an unowned command gets to. Without them there's no question to answer (`latest_asking`, `is_asking`) and nothing left running (`latest_running`), so leave those lookups out.
- **`todo.port` in `red/editor/terminals` that an unowned agent's terminal reaches has to go:** a read-only terminal's keys (`read_only_key`, `explain_read_only`), its place in `service_terminals`, `next_own_terminal` and `toggle_terminal`. The Rust for them is at the end. Leave those for `owned`.
- **`busy_commands` joins `busy_terminals`.** Nothing is busy without owned commands.

- **Leave the five calls for terminals in `red/editor/agent/tool_calls.blood` failing as they do.**

- **Run the tests yourself:** `blood test red/editor/terminals/watch_view_tests.blood`, the two other new files, `red/editor/agent/preview_tests.blood` and `red/editor/terminals/toggle_tests.blood` if there is one. The check here only compiles, because each of them needs 16 GB. Say which ones ran and how they ended.

Follow `PORTING.md`: files below 500 lines, functions of about 40. No improvement from `IMPROVEMENTS.md` applies. Don't change a test that exists, also if it fails. If one contradicts the Rust, say so instead.

Reply with every place where the Blood does something else than the Rust, with every test that isn't the Rust's word for word and why, and with anything in the Rust that looks like a bug. Port it as it is.

## Sources (the rule of this project, for you too)

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.

## The Rust, from red 881ac1915

### src/editor/agent_watch.rs, lines 789 to 1284 (constants: DWELL and the others are in red/terminal/watch, MARGIN is 2)

```rust
impl Editor {
    /// Applies progress of a command the agent runs. Red never controls it.
    pub(super) fn agent_command_event(&mut self, session: &str, event: CommandEvent) {
        self.agent_command_event_at(session, event, Instant::now());
    }

    pub(super) fn agent_command_event_at(
        &mut self,
        session: &str,
        event: CommandEvent,
        now: Instant,
    ) {
        if !embedded_terminal::AVAILABLE {
            return;
        }
        let key = |id: String| CommandKey {
            session: session.to_string(),
            id,
        };
        match event {
            CommandEvent::Started { id, command, cwd } => {
                self.agent_watch.start(key(id), &command, cwd, now);
            }
            CommandEvent::Output { id, text } => {
                let key = key(id);
                if let Some(terminal) = self.terminals.agent_pane(&key) {
                    terminal.feed(&text);
                } else if let Some(command) = self.agent_watch.find_mut(&key) {
                    command.receive(&text, now);
                }
            }
            CommandEvent::Finished {
                id,
                output,
                outcome,
                elapsed,
            } => {
                let key = key(id);
                self.agent_watch.finish(&key, output, outcome, elapsed, now);
                self.end_agent_terminals(|other| *other == key);
            }
        }
    }

    pub(super) fn end_agent_commands(&mut self, session: &str) {
        self.agent_watch.end_turn(Some(session), Instant::now());
        self.end_agent_terminals(|key| key.session == session);
        self.announce_agent_runs(session);
    }

    /// The agent is gone. Windows opened from its commands keep what they have.
    pub(super) fn forget_agent_commands(&mut self) {
        self.forget_agent_runs();
        self.agent_watch.end_turn(None, Instant::now());
        self.end_agent_terminals(|_| true);
        self.agent_watch = Watch::default();
    }

    pub(super) fn agent_command_approved(&mut self, session: &str) {
        self.agent_watch.approved(session, Instant::now());
    }

    /// Tells windows opened from a command how it ended.
    fn end_agent_terminals(&mut self, matches: impl Fn(&CommandKey) -> bool) {
        let now = Instant::now();
        for command in &mut self.agent_watch.commands {
            if !matches(&command.key) || command.end.is_none() {
                continue;
            }
            // The full output replaces what was streamed only if the stream was cut.
            let output = std::mem::take(&mut command.pending);
            let line = label(&command.line, 48);
            let message = format!("{line} · {}", command.status(now));
            if let Some(terminal) = self.terminals.agent_pane(&command.key) {
                if !output.is_empty() {
                    // Clear the screen and history the streamed part left.
                    terminal.feed("\u{1b}[H\u{1b}[2J\u{1b}[3J");
                    terminal.feed(&output);
                }
                terminal.end(exit_status(command.outcome()), message);
            } else {
                command.pending = output;
            }
        }
    }

    pub(super) fn clear_agent_preview(&mut self) {
        self.agent_follow.clear();
        self.agent_watch.step_aside();
    }

    /// Advances the command preview. Returns whether it needs a new frame.
    pub(super) fn poll_agent_watch(&mut self) -> bool {
        self.poll_agent_watch_at(Instant::now())
    }

    /// Shows a command once it is worth watching. One in a terminal of the agent's own
    /// gets a split, without moving the focus. Returns whether the layout changed.
    pub(super) fn reveal_agent_command(&mut self) -> bool {
        self.reveal_agent_command_at(Instant::now())
    }

    pub(super) fn reveal_agent_command_at(&mut self, now: Instant) -> bool {
        if self.agent_watch.commands.is_empty() {
            return false;
        }
        // A command that waits for an approval is not running yet.
        let held = self.current_dialog.is_some() || self.agent_edit_decisions.is_waiting();
        if !self.config.agent.follow_tool_calls || held {
            return false;
        }
        let mut opened = false;
        // Several can start at once, and each gets its own.
        while self.is_following_agent() {
            let spot = self.terminal_spot(true, None);
            let placed = |key: &CommandKey| self.agent_terminals.was_placed(key);
            let mut due = self.agent_watch.commands.iter_mut().filter(|command| {
                command.owned
                    && command.screen.is_some()
                    && command.is_running()
                    && now.saturating_duration_since(command.started) >= REVEAL_AFTER
                    && !placed(&command.key)
            });
            let next = match spot {
                Some(Spot::Split { .. }) => due.next(),
                // One that was already in the preview would hide how the other ended.
                Some(Spot::Finished(_)) => due.find(|command| !command.had_no_room),
                None => {
                    due.for_each(|command| command.had_no_room = true);
                    None
                }
            };
            let Some(command) = next else {
                break;
            };
            command.passed_over = true;
            let key = command.key.clone();
            if self.agent_watch.shown.as_ref() == Some(&key) {
                self.agent_watch.shown = None;
            }
            self.open_command(key.clone(), Place::Behind);
            if !self.terminals.has_agent_pane(&key) {
                break;
            }
            opened = true;
        }
        self.agent_watch.reveal_due(now);
        opened
    }

    fn poll_agent_watch_at(&mut self, now: Instant) -> bool {
        if self.agent_watch.commands.is_empty() {
            return false;
        }
        if self.reveal_agent_command_at(now) {
            return true;
        }
        if self.agent_watch.is_showing()
            && !self.agent_manager.has_active_sessions()
            && self.agent_watch.is_over(now)
            && self.agent_follow.has_file()
        {
            self.agent_watch.shown = None;
            self.agent_follow.return_to_source();
            return true;
        }
        if self.agent_watch_window().is_some() {
            return self
                .agent_watch
                .wants_frame(now, self.config.agent.reduced_motion);
        }
        self.agent_preview().is_some()
            && self.agent_watch.chip(now) != self.agent_watch.painted_chip
    }

    /// Columns and rows of output the preview has room for.
    pub(super) fn agent_watch_size(&self) -> Option<(usize, usize)> {
        let window = self.agent_preview_window()?;
        Some((
            window.inner_width() - MARGIN,
            window.inner_height() - HEADER_ROWS,
        ))
    }

    /// The window that shows a command right now.
    pub(super) fn agent_watch_window(&self) -> Option<crate::window::Window> {
        self.agent_watch.current()?;
        self.agent_preview_window()
    }

    /// Paints the command over the active window. Returns whether there is one.
    pub(super) fn paint_agent_watch(&mut self, buffer: &mut RenderBuffer) -> bool {
        self.paint_agent_watch_at(buffer, Instant::now())
    }

    fn paint_agent_watch_at(&mut self, buffer: &mut RenderBuffer, now: Instant) -> bool {
        let Some(window) = self.agent_watch_window() else {
            return false;
        };
        let still = self.config.agent.reduced_motion;
        let (left, top) = (window.position.x, window.position.y);
        let (width, height) = (window.inner_width(), window.inner_height());
        let (cols, rows) = (width - MARGIN, height - HEADER_ROWS);
        let clamp = |size: usize| u16::try_from(size).unwrap_or(u16::MAX);
        let options = ScreenOptions {
            cols: clamp(cols),
            rows: clamp(rows),
            scrollback_lines: self.config.terminal.scrollback_lines,
            colors: self.terminal_colors(),
        };
        let base = self.theme.style.clone();
        let mut accent = self.theme.ui_style.popup_title.clone();
        accent.bold = true;
        let quiet = self.theme.gutter_style.clone();
        let theme = &self.theme;
        let Some(command) = self.agent_watch.current_mut() else {
            return false;
        };
        command.prepare(options, now, still);
        let look = command.look(now, still);

        buffer.fill_rect(left, top, width, height, ' ', &base, theme);
        let tint = |buffer: &mut RenderBuffer, row: usize, color, strength| {
            tint(
                buffer,
                left..left + width,
                top + row,
                color,
                strength,
                theme,
            );
        };

        // Title: how it is going, and what can be done about it.
        let mut title = if command.owned {
            format!(" {} {} · {}", look.mark, command.key.id, look.status)
        } else {
            format!(" {} Agent terminal · {}", look.mark, look.status)
        };
        let open = if command.asking {
            "  Alt-t answer"
        } else {
            "  Alt-t open"
        };
        let mut hints = vec![open, "  Alt-q ask"];
        if command.errors.as_ref().is_some_and(|rows| rows.len() > 1) {
            hints.push("  Alt-j/k errors");
        }
        for hint in hints {
            if display_width(&title) + hint.len() <= width {
                title.push_str(hint);
            }
        }
        let title_width = display_width(&title);
        buffer.set_text(left, top, &fit_display_width(&title, width), &accent);
        if command.has_failed() {
            tint(buffer, 0, RED, FAILURE);
        }
        if let Some(party) = look.party {
            let free = left + title_width.min(width)..left + width;
            sparks(buffer, free, top, party, &accent);
            tint(buffer, 0, GREEN, (STEPS - party) * 9);
        }

        let typed: String = command.line.chars().take(look.typed).collect();
        let typing = look.typed < command.line.chars().count();
        let room = cols.saturating_sub(2 + usize::from(typing));
        buffer.set_text(left + MARGIN, top + 1, "$", &quiet);
        let mut prompt = truncate_display_width(&typed, room);
        if typing {
            prompt.push('▌');
        }
        let bold = Style {
            bold: true,
            ..base.clone()
        };
        buffer.set_text(left + MARGIN + 2, top + 1, &prompt, &bold);
        if let Some(party) = look.party {
            tint(buffer, 1, GREEN, (STEPS - party) * 5);
        }

        let mut first = 0;
        if let Some(screen) = &mut command.screen {
            screen.draw(|x, y, text, style| {
                if x < cols && y < rows {
                    let style = Style {
                        fg: style.fg.or(base.fg),
                        bg: style.bg.or(base.bg),
                        ..style.clone()
                    };
                    buffer.set_text(left + MARGIN + x, top + HEADER_ROWS + y, text, &style);
                }
            });
            first = screen.position().top;
        }
        let on_screen = |row: usize| row.checked_sub(first).filter(|row| *row < rows);
        for (row, strength) in command.ink.rows(now) {
            if let Some(row) = on_screen(row) {
                tint(buffer, HEADER_ROWS + row, GREEN, strength);
            }
        }
        for row in command
            .errors
            .iter()
            .flatten()
            .copied()
            .filter_map(on_screen)
        {
            tint(buffer, HEADER_ROWS + row, RED, FAILURE);
        }
        if let Some(row) = look.trail.filter(|row| (1..height).contains(row)) {
            buffer.set_text(left, top + row, "·", &accent);
        }
        let marker = look.marker.min(height - 1);
        buffer.set_text(left, top + marker, "◆", &accent);

        command.painted = Some((look, now));
        self.agent_watch.set_marker(marker);
        true
    }

    /// Shortcuts of the command preview, pressed with Alt in the Agent pane.
    pub(super) fn handle_watch_key(&mut self, key: KeyCode) -> bool {
        if key == KeyCode::Char('t') {
            return self.agent_terminal_shortcut();
        }
        if self.agent_watch_window().is_none() {
            return false;
        }
        match key {
            KeyCode::Char('q') => {
                let Some(command) = self.agent_watch.current() else {
                    return false;
                };
                let line = label(&command.line, 200);
                let prompt = match command.outcome() {
                    Some(CommandOutcome::Failed(Some(code))) => {
                        format!("About `{line}` (exit code {code}): ")
                    }
                    _ => format!("About `{line}`: "),
                };
                self.load_agent_draft(&prompt);
            }
            KeyCode::Char('j' | 'k') => {
                if let Some(command) = self.agent_watch.current_mut() {
                    command.next_error(key == KeyCode::Char('j'));
                }
            }
            _ => return false,
        }
        true
    }

    /// Shows the latest command again, or opens the one on screen as a window.
    fn agent_terminal_shortcut(&mut self) -> bool {
        if !embedded_terminal::AVAILABLE {
            return false;
        }
        // A question comes first, and opens ready for the answer.
        if let Some(key) = self.agent_terminals.latest_asking().cloned() {
            self.answer_agent_terminal(&key);
            return true;
        }
        if self.agent_watch_window().is_none() {
            // Between turns, what the agent left running matters more than what is over.
            let left = self
                .agent_terminals
                .latest_running()
                .filter(|_| !self.agent_manager.has_active_sessions());
            let latest = self.agent_watch.commands.last().map(|command| &command.key);
            let Some(key) = left.or(latest).cloned() else {
                self.set_quiet_message(Some("The agent has not run a command yet".to_string()));
                return true;
            };
            // One in a terminal of its own opens right away.
            if self.agent_watch.has_screen(&key) || self.terminals.has_agent_pane(&key) {
                self.show_agent_terminal(&key);
                return true;
            }
            self.agent_watch.reveal(key, Instant::now());
            self.agent_watch.requested = true;
            // Without Follow there is no preview to show it in.
            if self.agent_watch_window().is_some() {
                return true;
            }
        }
        self.open_watched_command();
        true
    }

    /// Focuses the window of a command, and opens it if there is none.
    pub(super) fn show_agent_terminal(&mut self, key: &CommandKey) -> bool {
        if !self.focus_agent_terminal(key) {
            self.agent_watch.reveal(key.clone(), Instant::now());
            self.open_watched_command();
        }
        self.terminals.agent_pane(key).is_some()
    }

    fn open_watched_command(&mut self) {
        if let Some(key) = self.agent_watch.shown.take() {
            self.open_command(key, Place::Split);
        }
    }

    /// Opens a window on a command.
    pub(super) fn open_command(&mut self, key: CommandKey, place: Place) {
        let options = ScreenOptions {
            cols: 80,
            rows: 24,
            scrollback_lines: self.config.terminal.scrollback_lines,
            colors: self.terminal_colors(),
        };
        let now = Instant::now();
        let Some(at) = self.agent_watch.commands.iter().position(|c| c.key == key) else {
            return;
        };
        let command = &mut self.agent_watch.commands[at];
        if command.screen.is_none() {
            command.prepare(options, now, true);
        }
        if let Some(screen) = &mut command.screen {
            screen.feed(&std::mem::take(&mut command.pending));
        }
        let Some(session) = command.screen.take() else {
            self.set_legacy_message(Some("Could not open the agent's terminal".to_string()));
            return;
        };
        let line = label(&command.line, 48);
        let ending = command.end.map(|_| {
            let message = format!("{line} · {}", command.status(now));
            (exit_status(command.outcome()), message)
        });
        let colors = command.colors.clone();
        match self.open_agent_terminal(key.clone(), line, session, colors, place) {
            // The window owns the screen now, so the preview has nothing left to show.
            Ok(()) => {
                let owned = self.agent_watch.commands[at].owned;
                if let Some((status, message)) = ending {
                    if let Some(terminal) = self.terminals.agent_pane(&key) {
                        if owned {
                            terminal.settle(status);
                        } else {
                            terminal.end(status, message);
                        }
                    }
                    // The next command in a terminal of Red's own replaces it.
                    if !owned {
                        self.agent_watch.commands.remove(at);
                    }
                }
            }
            Err(session) => {
                self.agent_watch.commands[at].screen = Some(*session);
                if place != Place::Here {
                    self.agent_watch.shown = Some(key);
                }
            }
        }
    }

    /// Clicks and wheel events never reach the file under the preview.
    pub(super) fn handle_watch_mouse(&mut self, mouse: &MouseEvent) -> Option<KeyAction> {
        let window = self.agent_watch_window()?;
        if !window.contains_position(mouse.column.into(), mouse.row.into()) {
            return None;
        }
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let shown = self.agent_watch.shown.clone();
                match shown.filter(|key| self.agent_terminals.is_asking(key)) {
                    Some(key) => self.answer_agent_terminal(&key),
                    None => self.open_watched_command(),
                }
            }
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                let lines = isize::try_from(self.config.mouse_scroll_lines.unwrap_or(3))
                    .unwrap_or(isize::MAX);
                let up = mouse.kind == MouseEventKind::ScrollUp;
                if let Some(screen) = self.agent_watch.current_mut()?.screen.as_mut() {
                    screen.wheel(if up { -lines } else { lines });
                }
            }
            _ => return None,
        }
        Some(KeyAction::Single(Action::Refresh))
    }
}

fn exit_status(outcome: Option<CommandOutcome>) -> ExitStatus {
    ExitStatus {
        code: match outcome {
            Some(CommandOutcome::Passed) => 0,
            Some(CommandOutcome::Failed(Some(code))) => u32::try_from(code).unwrap_or(1),
            _ => 1,
        },
```

### src/editor/watch_effects.rs, tint and sparks

```rust
pub(super) fn tint(
    buffer: &mut RenderBuffer,
    columns: Range<usize>,
    row: usize,
    (r, g, b): (u8, u8, u8),
    a: u8,
    theme: &Theme,
) {
    for column in columns {
        buffer.set_bg(column, row, &Color::Rgba { r, g, b, a }, theme);
    }
}

/// Sparks that drift apart over free columns, for a failure that turned into a pass.
pub(super) fn sparks(
    buffer: &mut RenderBuffer,
    free: Range<usize>,
    row: usize,
    party: u8,
    style: &Style,
) {
    let party = usize::from(party);
    for spark in 0..6 {
        let column = free.start + 2 + spark * 5 + party * (spark + 1) / 4;
        let glyph = ["·", "✧", "✦", "✧", "·"][(party + spark) % 5];
        if column < free.end {
            buffer.set_text(column, row, glyph, style);
        }
    }
}

/// Lines worth pointing at in the output of a failed command.
pub(super) fn is_error_line(line: &str) -> bool {
    let line = line.trim_start().to_lowercase();
    [
        "error:",
        "error[",
        "fatal:",
        "panic:",
        "traceback (most recent",
        "--- fail",
        "fail:",
        "fail ",
        "failed ",
        "failed:",
        "assertionerror",
        "npm err",
        "✗",
        "✘",
        "✕",
        "×",
    ]
    .iter()
    .any(|start| line.starts_with(start))
        || [" panicked at ", ": error:", ": error ", ": fatal error"]
            .iter()
            .any(|part| line.contains(part))
        || line.trim_end().ends_with("... failed")
}
```

### src/editor/agent_follow.rs, lines 20 to 320

```rust
#[derive(Default)]
pub(super) struct Follow {
    // Show the latest edit briefly, then return to the first source file.
    current: Option<Target>,
    primary: Option<Target>,
    start: Option<Instant>,
    pub frame: u8,
}

impl Follow {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// Whether there is an edited file to show.
    pub fn has_file(&self) -> bool {
        self.current.is_some() || self.primary.is_some()
    }
    /// Shows the main edited file without repeating its animation.
    pub fn return_to_source(&mut self) {
        if let Some(primary) = self.primary.take() {
            self.current = Some(primary);
        }
        self.start = None;
        self.frame = 10;
    }
    fn record(&mut self, target: Target, now: Instant, reduce: bool) {
        if self
            .primary
            .as_ref()
            .is_none_or(|p| p.id == target.id || (supporting(&p.name) && !supporting(&target.name)))
        {
            self.primary = Some(target.clone());
        }
        self.current = Some(target);
        self.frame = if reduce { 10 } else { 0 };
        self.start = Some(now);
    }
    fn poll(&mut self, now: Instant, finished: bool) -> bool {
        let Some(start) = self.start else {
            return false;
        };
        let elapsed = now.saturating_duration_since(start).as_millis();
        if elapsed >= 1100 && finished {
            self.start = None;
            self.frame = 10;
            self.current = self.primary.take();
            return true;
        }
        let frame = self.frame.max((elapsed / 55).min(10) as u8);
        let changed = frame != self.frame;
        self.frame = frame;
        changed
    }
}

fn supporting(name: &str) -> bool {
    let path = Path::new(name);
    let leaf = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    leaf.starts_with("readme")
        || leaf.starts_with("test_")
        || leaf.ends_with("_test.go")
        || matches!(
            leaf.as_str(),
            "cargo.toml" | "cargo.lock" | "package.json" | "package-lock.json" | "tests.rs"
        )
        || path.iter().any(|part| part == "tests" || part == "test")
}

impl Editor {
    pub(super) fn agent_edit_effect(
        &mut self,
        path: &Path,
        change: &agent_changes::FileChange,
        hunks: &[LineHunk],
    ) {
        let buffer = self.current_buffer();
        let name = path
            .strip_prefix(self.agent_manager.root().unwrap_or(Path::new("")))
            .unwrap_or(path);
        let target = Target {
            id: buffer.id(),
            revision: buffer.revision(),
            name: crate::agent_tools::presentation::label(&name.to_string_lossy(), 512),
            created: change.created,
            saved: change.saved,
            anchor: change.lines[0],
            lines: hunks
                .iter()
                .take(256)
                .map(|h| h.new_lines.clone())
                .collect(),
            added: change.added,
            removed: change.removed,
        };
        self.agent_watch.yield_to_edit();
        self.agent_follow
            .record(target, Instant::now(), self.config.agent.reduced_motion);
    }

    /// Never forward a preview click or wheel event to the file underneath.
    pub(super) fn handle_preview_mouse(&mut self, mouse: &MouseEvent) -> Option<KeyAction> {
        if self.agent_watch.is_showing() {
            return self.handle_watch_mouse(mouse);
        }
        let (window, target) = self.agent_preview()?;
        if !window.contains_position(mouse.column.into(), mouse.row.into()) {
            return None;
        }
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let file = self.buffer_manager[window.buffer_index].file.clone()?;
                let top = window.position.y + self.window_content_top(&window).max(1);
                let line = usize::from(mouse.row)
                    .checked_sub(top)
                    .and_then(|row| {
                        self.layout_for_window(&window)
                            .row(row)
                            .map(|segment| segment.line)
                    })
                    .unwrap_or(target.anchor);
                self.panel_manager.focus_editor();
                Some(KeyAction::Single(Action::OpenLocation(
                    plugin::PluginLocation {
                        path: file,
                        line,
                        column: 0,
                        column_encoding: plugin::LocationColumnEncoding::Utf8Byte,
                    },
                    plugin::OpenLocationTarget::Current,
                )))
            }
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                let count = self.buffer_manager[window.buffer_index].navigable_line_count();
                let step = self.config.mouse_scroll_lines.unwrap_or(3);
                let line = if mouse.kind == MouseEventKind::ScrollUp {
                    target.anchor.saturating_sub(step)
                } else {
                    target
                        .anchor
                        .saturating_add(step)
                        .min(count.saturating_sub(1))
                };
                if let Some(item) = self.agent_follow.current.as_mut() {
                    item.anchor = line;
                }
                self.agent_follow.start = None;
                self.agent_follow.frame = 10;
                Some(KeyAction::Single(Action::Refresh))
            }
            _ => None,
        }
    }

    pub(super) fn handle_follow_key(&mut self, key: KeyCode) -> bool {
        if key == KeyCode::Char('f') {
            self.toggle_agent_follow();
            return true;
        }
        if self.handle_watch_key(key) {
            return true;
        }
        let Some((preview, target)) = self.agent_preview() else {
            return false;
        };
        match key {
            KeyCode::Char('q') => {
                let prompt = format!("About {} at line {}: ", target.name, target.anchor + 1);
                self.load_agent_draft(&prompt);
            }
            KeyCode::Char('j' | 'k') => {
                let limit = self.buffer_manager[preview.buffer_index].last_navigable_line();
                let Some(item) = self.agent_follow.current.as_mut() else {
                    return false;
                };
                let mut starts = item.lines.iter().map(|line| line.start);
                let next = if key == KeyCode::Char('j') {
                    starts
                        .find(|&start| start > item.anchor)
                        .or_else(|| item.lines.first().map(|r| r.start))
                } else {
                    starts
                        .rev()
                        .find(|&start| start < item.anchor)
                        .or_else(|| item.lines.last().map(|r| r.start))
                };
                if let Some(next) = next {
                    item.anchor = next.min(limit);
                }
                self.agent_follow.start = None;
                self.agent_follow.frame = 10;
            }
            _ => return false,
        }
        true
    }

    /// Starts a question about what the preview shows, unless a draft is in the way.
    pub(super) fn load_agent_draft(&mut self, prompt: &str) {
        if !matches!(
            self.panel_manager
                .load_text_panel_draft("agent-conversation", prompt, None),
            Ok(plugin::panel::TextPanelReuseOutcome::Loaded)
        ) {
            self.set_quiet_message(Some(
                "Current draft kept. Clear it before asking about this.".into(),
            ));
        }
    }

    pub(super) fn sync_follow_label(&mut self) {
        let label = if self.config.agent.follow_tool_calls {
            "Detach"
        } else {
            "Follow"
        };
        self.panel_manager
            .set_header_action_label("agent-conversation", "agent_follow", label);
    }

    pub(super) fn toggle_agent_follow(&mut self) {
        self.config.agent.follow_tool_calls = !self.config.agent.follow_tool_calls;
        self.sync_follow_label();
        self.set_quiet_message(Some(
            if self.config.agent.follow_tool_calls {
                "Following the agent · Alt-f to detach"
            } else {
                "Follow off · Agent continues in the background"
            }
            .to_owned(),
        ));
    }

    pub(super) fn poll_agent_preview(&mut self) -> bool {
        self.agent_follow
            .poll(Instant::now(), !self.agent_manager.has_active_sessions())
            && self.agent_preview().is_some()
    }

    /// Whether the user watches the agent, so Follow may use the windows.
    pub(super) fn is_following_agent(&self) -> bool {
        self.config.agent.follow_tool_calls
            && self.panel_manager.focused_panel_id() == Some("agent-conversation")
            && self.current_dialog.is_none()
            && !self.workspace_manager.is_active()
    }

    /// The window Follow may borrow: the active one, or else the largest with a file. It
    /// never covers a terminal.
    pub(super) fn agent_preview_window(&self) -> Option<crate::window::Window> {
        if !self.is_following_agent() {
            return None;
        }
        let fits = |w: &&crate::window::Window| {
            self.window_manager.is_presented(w.id)
                && w.inner_width() >= 25
                && w.inner_height() >= 4
                && self.window_terminal(w).is_none()
        };
        let active = self.window_manager.active_window().filter(fits);
        active
            .or_else(|| {
                let windows = self.window_manager.windows().into_iter();
                windows.filter(fits).max_by_key(|w| w.size.0 * w.size.1)
            })
            .cloned()
    }

    pub(super) fn agent_preview(&self) -> Option<(crate::window::Window, &Target)> {
        if self.agent_watch.is_showing() {
            return None;
        }
        let mut w = self.agent_preview_window()?;
        let target = self.agent_follow.current.as_ref()?;
        let index = self
            .buffer_manager
            .iter()
            .position(|b| b.id() == target.id && b.revision() == target.revision)?;
        w.buffer_index = index;
        w.active = false;
        w.cx = 0;
        w.vleft = 0;
        w.skipcol = 0;
        w.wrap = false;
        w.vtop = target
            .anchor
            .saturating_sub(self.window_content_height(&w) / 3);
        w.cy = target.anchor - w.vtop;
        Some((w, target))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(id: u64, name: &str) -> Target {
        Target {
```

### src/editor/rendering.rs, paint_agent_preview: its start, and the lines that know the watch

```rust

    /// Draw a separate viewport from the actual edited buffer. Reuse Red's syntax
    /// and layout engine without activating this window or changing the user's view.
    fn paint_agent_preview(&mut self, buffer: &mut RenderBuffer) -> anyhow::Result<()> {
        if self.paint_agent_watch(buffer) {
            return Ok(());
        }
        let Some((mut window, target)) = self.agent_preview() else {
            return Ok(());
        };
        let target = target.clone();
        // The preview takes the place of what the window shows.
        self.drop_window_images(window.id);
        let width = window.inner_width();
        let x = window.position.x;
        let y = window.position.y;
        let frame = self.agent_follow.frame;
        // ...
            }
        }
        if let Some(row) = marker_row {
            let start = self.window_to_terminal_y(&window, 0);
            let at = row
                .saturating_sub(usize::from(5u8.saturating_sub(frame)))
                .max(start);
            if frame < 8 && at > start {
                buffer.set_text(x, at - 1, "·", &accent);
            }
            buffer.set_text(x, at, "◆", &accent);
            self.agent_watch.set_marker(at - y);
        }
        let icon = if target.created && target.saved {
            match frame {
                0..=1 => "·",
                2..=3 => "✧",
                4..=6 => "✦",
                7..=8 => "✧",
                _ => "+",
            }
        } else {
            "◆"
        };
        let state = if !target.saved {
            "Unsaved"
        } else if target.created {
            "Created"
        } else {
            "Saved"
        };
        let chip = self.agent_watch.chip(Instant::now());
        let mut summary = format!(" · {state} +{} −{}", target.added, target.removed);
        summary.push_str(chip.as_deref().unwrap_or_default());
        self.agent_watch.painted_chip(chip);
        let mut title = format!(
```

### src/editor.rs, callers: shutdown, a lost agent, a tool that navigates, a round of background work, the pane's buttons

```rust
        cleanup_result
    }

    async fn shutdown_services(&mut self, runtime: &mut Runtime) {
        let _shutdown = perf::PerfSpan::start("shutdown:services");
        self.shell_commands.cancel_all();
        self.terminals.clear();
        self.forget_agent_commands();
        // Closing the command channel starts agent shutdown immediately. Its
        // process can exit while we persist state and deactivate plugins.
// ...
    }

    /// Forgets what the editor tracked about an agent that is not running.
    fn reset_agent_state(&mut self, reason: &str) {
        self.agent_follow.clear();
        self.forget_agent_commands();
        self.stop_inline_agent_outcomes(reason);
        self.agent_manager.clear_active_sessions();
        self.agent_manager.clear_turns();
// ...
        runtime: &mut Runtime,
    ) -> Result<Value, String> {
        let navigation = matches!(
            pending.request.call,
            EditorToolCall::OpenFile { .. }
                | EditorToolCall::SelectText { .. }
                | EditorToolCall::RunEditorAction { .. }
        );
        if navigation {
            self.clear_agent_preview();
        }
// ...
        }
        let panel_animation_changed = self.panel_manager.poll_animation();
        let panel_notice_changed = self.panel_manager.poll_text_panel_notice(Instant::now());
        let overlay_animation_changed = self.overlay_manager.poll_animation();
        let inline_activity_changed = self.poll_inline_activity_animation(Instant::now());
        let inline_notice_changed = self.poll_inline_completion_notice(Instant::now());
        let agent_terminal_opened = self.reveal_agent_command();
        let full_animation_changed = self.poll_agent_preview()
            || agent_terminal_opened
            || signature_help_changed
            || inline_notice_changed
            || completion_changed
            || startup_release_changed
            || dialog_changed
            || keymap_hints_changed
            || panel_animation_changed
            || panel_notice_changed
            || overlay_animation_changed
            || inline_completion_changed;
        if full_animation_changed {
            self.render(buffer)?;
            if startup_release_changed {
                self.mark_whats_new_presented();
            }
        } else if self.poll_agent_watch() {
            self.render_editor_windows_frame(buffer)?;
        }

// ...
                        self.service_background_before_next_input = true;
                    }
                    if method == "panel:event:agent-conversation" {
                        match params["action"].as_str() {
                            Some("agent_follow") => self.toggle_agent_follow(),
                            Some("new" | "clear" | "sessions") => self.clear_agent_preview(),
                            Some("activate_block")
                                if params["text"]
                                    .as_str()
                                    .is_some_and(|id| id.starts_with("change:")) =>
                            {
                                self.clear_agent_preview()
                            }
                            _ => {}
                        }
                    }
```

### src/editor/agent_edit_decision.rs, agent_events.rs and agent_commands.rs, more callers

```rust
    pub(super) fn answer_native_approval(&mut self, id: uuid::Uuid, accept: bool) {
        if let Some((_, tool)) = self
            .agent_edit_decisions
            .approval
            .take_if(|(current, _)| *current == id)
        {
            let accept = accept
                && self
                    .agent_manager
                    .tool_is_live(&tool.request, &tool.response);
            if accept {
                self.agent_command_approved(tool.request.session_id.as_str());
            }
            let _ = tool.response.send(Ok(json!({"approved": accept})));
        }
    }
// ...
                self.agent_manager.turn_id(session_id).map(str::to_string)
            }
            _ => None,
        };
        let mut next_prompt = None;
        match &event.kind {
            TurnEventKind::End(_) => {
                next_prompt = self
                    .agent_manager
                    .finish_turn(session_id)
                    .map(|prompt| (session_id.to_string(), prompt));
            }
            TurnEventKind::StopFailed { .. } => {
                self.agent_manager.interrupt_rejected(session_id);
            }
            _ => {}
        }
        if matches!(event.kind, TurnEventKind::End(_)) {
            self.end_agent_commands(session_id);
        }
        if matches!(
            event.kind,
            TurnEventKind::Delta(_)
                | TurnEventKind::MessageDone(_)
                | TurnEventKind::Activity(_)
                | TurnEventKind::Command(_)
        ) && !self.agent_manager.is_session_active(session_id)
        {
            return Ok(());
        }
        // Raw output stays in the editor. Plugins get the bounded activity instead.
        if let TurnEventKind::Command(command) = event.kind {
            self.agent_command_event(event.session.as_str(), command);
            return Ok(());
        }
        let turn_elapsed_ms = match &event.kind {
            TurnEventKind::End(TurnEnd::Completed(_) | TurnEnd::Stopped) => self
                .agent_manager
                .elapsed_turn_duration(session_id)
                .map(|elapsed| elapsed.as_millis() as u64),
// ...
                LossNotice::Prompt {
                    session_id,
                    prompt: text,
                },
            );
            self.settle_agent_loss(runtime, site).await?;
            return Ok(false);
        }
        if !self.agent_manager.is_running() {
            self.reset_agent_state("Agent session closed.");
            let message = self.agent_not_running_message();
            self.notify_agent(
                runtime,
                "agent:session_lost",
                json!({
                    "session_id": session_id,
                    "prompt": text,
                    "message": message
                }),
            )
            .await?;
            return Ok(false);
        }
        if self.agent_manager.is_session_busy(&session_id) {
            // A cancelled turn keeps running until the agent confirms the stop;
            // holding the prompt avoids racing that turn's terminal event.
            self.agent_manager.queue_prompt(
                session_id,
                agent_manager::QueuedAgentPrompt { text, context },
            );
            return Ok(false);
        }
        self.clear_agent_preview();
        let turn = TurnId::mint();
        let turn_id = turn.to_string();
        self.begin_inline_agent_outcome(&session_id, &turn_id, &text)?;
        self.agent_manager
```

### src/editor/terminal_windows.rs, functions that these reach

```rust
    pub(super) fn feed(&mut self, text: &str) {
        self.session.feed(text);
    }

    /// The program ended before this window opened.
    pub(super) fn settle(&mut self, status: ExitStatus) {
        self.exit = Some(Exit {
            status,
            keep: true,
            announced: true,
        });
    }

    pub(super) fn end(&mut self, status: ExitStatus, message: String) {
        self.session.finish(status);
        self.ending = Some(message);
    }

    /// The window opened from a command the agent runs.
    pub(super) fn agent_pane(&mut self, key: &CommandKey) -> Option<&mut TerminalPane> {
        self.panes
            .iter_mut()
            .find(|pane| pane.agent.as_ref() == Some(key))
    }

    pub(super) fn has_agent_pane(&self, key: &CommandKey) -> bool {
        self.panes
            .iter()
            .any(|pane| pane.agent.as_ref() == Some(key))
    }

    /// Nothing can be typed into the agent's commands, so keys read the output instead.
    /// Where the user could take control, typing says how.
    fn read_only_key(&mut self, key: &KeyEvent, name: &str) -> Option<KeyAction> {
        let types = matches!(
            key.code,
            KeyCode::Char(_) | KeyCode::Backspace | KeyCode::Tab
        ) && !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER);
        if matches!(name, "i" | "a" | "I" | "A" | "Enter")
            || types && self.active_terminal_control() == Some(Control::Agent)
        {
            self.explain_read_only();
            return Some(KeyAction::Single(Action::Refresh));
        }
        let mut actions = vec![Action::FreezeTerminal];
        match self.normal_keys().get(name)? {
            KeyAction::Single(action) => actions.push(action.clone()),
            KeyAction::Multiple(more) => actions.extend(more.iter().cloned()),
            // The rest of a sequence works once the output is frozen.
            _ => {}
        }
        Some(KeyAction::Multiple(actions))
    }

    fn explain_read_only(&mut self) {
        let (prefix, _) = self.terminal_prefix();
        let message = match self.active_terminal_control() {
            Some(Control::Agent) if self.active_shared_terminal().is_some() => {
                format!("The agent has your shell · {prefix} Enter takes it back")
            }
            Some(Control::Idle) => {
                format!("Nothing runs here · {prefix} Enter opens your shell in it")
            }
            Some(_) => {
                format!(
                    "The agent has control · {prefix} Enter takes it · {prefix} [ copies output"
                )
            }
            None => "The agent runs this command · Move, search and yank its output".to_string(),
        };
        self.set_legacy_message(Some(message));
    }

    /// Where another terminal goes. Each gets a split while there is room, first beside
    /// other terminals. Then it takes the window of one that has finished, and only then
    /// more from a file. The agent leaves the user's terminals alone.
    pub(super) fn terminal_spot(&self, of_agent: bool, command: Option<&str>) -> Option<Spot> {
        let windows: Vec<_> = (0..self.window_manager.window_count())
            .filter_map(|at| Some((at, self.window_manager.window_at_index(at)?)))
            .filter(|(_, window)| self.window_manager.is_presented(window.id))
            .map(|(at, window)| (at, window, self.window_terminal(window)))
            .collect();
        let pane = |id: &Option<BufferId>| id.and_then(|id| self.terminals.pane(id));
        let area = |window: &Window| window.size.0 * window.size.1;
        let fits_below = |window: &Window, id: &Option<BufferId>| {
            let kept = if id.is_some() {
                MIN_ROWS
            } else {
                MIN_FILE_ROWS
            };
            // The divider takes a row too.
            window.size.1 > kept + MIN_ROWS
        };
        let below = |at: usize| Spot::Split { at, beside: false };

        // The user's own opens where they are.
        let active = self.window_manager.active_window_id();
        let mut here = windows.iter().filter(|(at, ..)| !of_agent && *at == active);
        if here.any(|(_, window, id)| fits_below(window, id)) {
            return Some(below(active));
        }
        let shared = windows
            .iter()
            .filter(|(_, _, id)| pane(id).is_some_and(|pane| !of_agent || pane.agent.is_some()))
            .max_by_key(|(_, window, _)| area(window))
            .and_then(|(at, window, id)| {
                let beside = window.size.0 >= 2 * MIN_COLUMNS;
                let has_room = beside || fits_below(window, id);
                has_room.then_some(Spot::Split { at: *at, beside })
            });
        if shared.is_some() {
            return shared;
        }
        let finished = self
            .terminals
            .panes
            .iter()
            .filter(|pane| pane.is_finished() && (!of_agent || pane.agent.is_some()));
        let window_of = |pane: &TerminalPane| {
            let shows = |id: &Option<BufferId>| *id == Some(pane.buffer_id);
            windows
                .iter()
                .find(|(_, _, id)| shows(id))
                .map(|(at, ..)| *at)
        };
        // Another run of a command replaces the one before.
        let is_other = |pane: &&TerminalPane| {
            pane.agent.is_some() || command.is_none() || pane.command.as_deref() != command
        };
        let mut finished: Vec<_> = finished.collect();
        finished.sort_by_key(is_other);
        if let Some(at) = finished.into_iter().find_map(window_of) {
            return Some(Spot::Finished(at));
        }
        windows
            .iter()
            .filter(|(_, _, id)| id.is_none())
            .max_by_key(|(_, window, _)| area(window))
            .filter(|(_, window, id)| fits_below(window, id))
            .map(|(at, ..)| below(*at))
    }

    pub(super) fn open_agent_terminal(
        &mut self,
        key: CommandKey,
        label: String,
        session: TerminalSession,
        colors: TerminalColors,
        place: Place,
    ) -> Result<(), Box<TerminalSession>> {
        let origin = self.current_focus_target();
        let Some(buffer_id) = self.show_new_terminal(&label, place, None) else {
            if let Some(origin) = origin {
                self.focus_target(&origin);
            }
            return Err(Box::new(session));
        };
        let mut pane = TerminalPane::new(buffer_id, session, Some(label.clone()), label, colors);
        pane.owned = self.agent_terminals.has(&key);
        self.agent_terminals.note_placed(&key);
        pane.agent = Some(key);
        self.terminals.panes.push(pane);
        self.name_terminal(buffer_id);
        if place == Place::Split {
            self.terminals.return_to = origin;
        }
        Ok(())
    }

    /// Returns to the terminal opened from a command, even if its window was closed.
    pub(super) fn focus_agent_terminal(&mut self, key: &CommandKey) -> bool {
        let Some(id) = self.terminals.agent_pane(key).map(|pane| pane.buffer_id) else {
            return false;
        };
        let origin = self.current_focus_target();
        self.panel_manager.focus_editor();
        if let Some((window, _)) = self.terminal_window(id) {
            self.focus_target(&FocusTarget::Window(window.id));
        } else if !self
            .preview_buffer_index(id)
            .is_some_and(|index| self.place_terminal(index, /*of_agent*/ true, false, None))
        {
            self.set_legacy_message(Some("No room for a terminal window".to_string()));
        }
        self.terminals.return_to = origin;
        true
    }

    /// Shows the user's next terminal in this window. Hidden ones come first.
    pub(super) fn next_own_terminal(&mut self) {
        let here = self.current_buffer().id();
        let own = self.terminals.panes.iter();
        let mut others: Vec<_> = own
            .filter(|pane| pane.agent.is_none() && pane.buffer_id != here)
            .map(|pane| (self.terminal_window(pane.buffer_id), pane.buffer_id))
            .collect();
        others.sort_by_key(|(window, _)| window.is_some());
        match others.into_iter().next() {
            Some((Some((window, _)), _)) => {
                self.focus_target(&FocusTarget::Window(window.id));
            }
            Some((None, id)) => {
                if let Some(index) = self.preview_buffer_index(id) {
                    self.select_buffer(index);
                }
            }
            None => self.set_legacy_message(Some("There is no other terminal".to_string())),
        }
    }

    /// Jumps to the last used terminal, or back to where the last jump started.
    pub(super) async fn toggle_terminal(
        &mut self,
        screen: &mut RenderBuffer,
        runtime: &mut Runtime,
    ) -> anyhow::Result<()> {
        let in_terminal = self.current_buffer().terminal && !self.panel_manager.has_focused_panel();
        if in_terminal {
            self.leave_terminal();
            self.request_diagnostics().await?;
            return self.render(screen);
        }
        // The agent's output is not something to jump to and type in.
        let own = |pane: &&TerminalPane| pane.agent.is_none();
        let last = self.terminals.panes.iter().rfind(own);
        let Some(id) = last.map(|pane| pane.buffer_id) else {
            return self.open_terminal(None, screen).await;
        };
        let origin = self.current_focus_target();
        self.panel_manager.focus_editor();
        if let Some((window, _)) = self.terminal_window(id) {
            self.focus_target(&FocusTarget::Window(window.id));
        } else if let Some(index) = self.preview_buffer_index(id) {
            if self.place_terminal(index, /*of_agent*/ false, false, None) {
                self.say_what_is_covered(id);
            } else {
                self.set_current_buffer(screen, index).await?;
            }
        }
        self.terminals.return_to = origin;
        // Jumping to a terminal means typing in it, even if it was left frozen.
        self.resume_terminal(screen, runtime).await
    }

    /// Feeds output to every terminal and repaints the visible ones.
    pub(super) async fn service_terminals(
        &mut self,
        screen: &mut RenderBuffer,
    ) -> anyhow::Result<()> {
        if self.terminals.panes.is_empty() {
            return Ok(());
        }
        self.reconcile_terminals();
        let focused = self.focused_terminal().filter(|_| self.is_focused);
        // The most recently focused terminal is the one the toggle returns to.
        if let Some(at) = focused.and_then(|id| {
            self.terminals
                .panes
                .iter()
                .position(|pane| pane.buffer_id == id)
        }) {
            self.terminals.panes[at..].rotate_left(1);
        }

        // Someone who went elsewhere by themselves needs no way back.
        let here = match self.current_focus_target() {
            Some(FocusTarget::Window(_)) => Some(self.current_buffer().id()),
            _ => None,
        };
        let mut clipboard = None;
        let mut names = Vec::new();
        let mut changed = Vec::new();
        let now = Instant::now();
        let still = self.config.agent.reduced_motion;
        for pane in &mut self.terminals.panes {
            pane.answering &= here == Some(pane.buffer_id);
            pane.session
                .set_focused(focused == Some(pane.buffer_id) && pane.frozen.is_none());
            // What the user types is no news to them.
            let shines = pane.owned && !still && pane.frozen.is_none() && !pane.user_has_control();
            let before = shines.then(|| pane.session.position().cursor.0);
            let pumped = pane.session.pump();
            if pumped.title_changed || pumped.exited.is_some() && pane.owned {
                names.push(pane.buffer_id);
            }
            if pumped.changed {
                pane.last_output = Some(now);
                match before {
                    Some(before) => {
                        let cursor = pane.session.position().cursor;
                        let height = pane.session.size().1.into();
                        pane.ink.wet(before, cursor, height, now);
                    }
                    None => pane.ink.clear(),
                }
                if pane.frozen.is_none() {
                    changed.push(pane.buffer_id);
                }
            }
            if let Some(status) = pumped.exited {
                let failed_start = status.code != 0 && pane.started.elapsed() < FAILED_START;
                pane.exit = Some(Exit {
                    status,
                    keep: pane.command.is_some() || failed_start,
                    announced: false,
                });
            }
            // The user's clipboard is not the agent's to write.
            clipboard = pumped.clipboard.filter(|_| pane.may_copy()).or(clipboard);
        }
        if let Some(text) = clipboard {
            self.write_system_clipboard(&text);
        }
        for pane in &mut self.terminals.panes {
            let key = pane.agent.as_ref().filter(|_| pane.owned);
            let ending = key.and_then(|key| self.agent_watch.ending(key, now, still));
            if pane.errors.is_none() && ending.is_some_and(|ending| ending.failed) {
                let rows = pane.session.rows_where(is_error_line);
                pane.errors = Some(rows.unwrap_or_default());
            }
        }
        for id in names {
            self.name_terminal(id);
            self.terminals.frame_owed = true;
        }
        self.terminals.frame_owed |=
            self.agent_titles_changed(Instant::now()) || self.is_typing_in_terminal();
        self.terminals.frame_owed |= changed
            .into_iter()
            .any(|id| self.terminal_window(id).is_some());

        self.settle_exited_terminals(screen).await?;

        let due = self
            .terminals
            .last_frame
            .is_none_or(|at| at.elapsed() >= FRAME_INTERVAL);
        if self.terminals.frame_owed && due {
            self.terminals.frame_owed = false;
            self.render_editor_windows_frame(screen)?;
            self.terminals.last_frame = Some(Instant::now());
        }
        Ok(())
    }

    async fn settle_exited_terminals(&mut self, screen: &mut RenderBuffer) -> anyhow::Result<()> {
        // Closing the window under a prompt would move what the prompt acts on.
        if self.has_term() || self.current_dialog.is_some() || self.waiting_key_action.is_some() {
            return Ok(());
        }
        let exited: Vec<_> = self
            .terminals
            .panes
            .iter()
            .filter_map(|pane| Some((pane.buffer_id, pane.frozen.is_some(), pane.exit?)))
            .filter(|(_, _, exit)| !exit.announced)
            .collect();
        for (id, frozen, exit) in exited {
            if !exit.keep {
                // Someone is reading the frozen output. Resuming will close it.
                if !frozen {
                    self.close_terminal(id, screen).await?;
                }
                continue;
            }
            self.keep_finished_output(id, frozen, exit.status);
            self.render(screen)?;
        }
        Ok(())
    }

    /// Forgets terminals whose buffer was deleted, and finished ones nobody can see.
    fn reconcile_terminals(&mut self) {
        let ids: Vec<_> = self
            .terminals
            .panes
            .iter()
            .map(|pane| {
                let key = pane.agent.as_ref().filter(|_| pane.owned);
                let kept = key.is_some_and(|key| self.agent_terminals.has(key));
                let finished = pane.exit.is_some_and(|exit| exit.announced);
                (pane.buffer_id, finished && !kept)
            })
            .collect();
        for (id, finished) in ids {
            let gone = self.terminal_window(id).is_none() && !self.guide_can_bring_back(id);
            if finished && gone {
                self.drop_hidden_buffer(id);
            }
            if self.preview_buffer_index(id).is_none() {
                self.terminals.panes.retain(|pane| pane.buffer_id != id);
            }
        }
    }

    /// Terminals that quitting or deleting would interrupt.
    pub(super) fn busy_terminals(&self) -> Vec<String> {
        self.terminals
            .panes
            .iter()
            .filter_map(|pane| self.busy_terminal_name(pane.buffer_id))
            .chain(self.agent_watch.busy_commands())
            .collect()
    }
```

### src/editor/agent_watch_tests.rs

```rust
use super::*;
use crate::{
    config::Config,
    lsp::LspManager,
    plugin::{PanelConfig, PanelSide, TextPanelComposerConfig},
    theme::Theme,
};

const WIDTH: usize = 130;
const HEIGHT: usize = 24;
const SESSION: &str = "chat";

struct Harness {
    editor: Editor,
    screen: RenderBuffer,
    now: Instant,
}

impl Harness {
    fn new() -> Self {
        let mut config: Config = toml::from_str(include_str!("../../default_config.toml")).unwrap();
        config.lsp.servers.clear();
        config.clipboard.enabled = false;
        config.agent.follow_tool_calls = true;
        config.agent.reduced_motion = false;
        let lsp = Box::new(LspManager::new(config.lsp.clone()));
        let source = Buffer::new(Some("source.txt".into()), "my draft\nsecond\n".into());
        let mut editor =
            Editor::with_size(lsp, WIDTH, HEIGHT, config, Theme::default(), vec![source]).unwrap();
        editor.test_disable_terminal_output();
        editor.test_create_text_panel(
            "agent-conversation",
            PanelConfig {
                title: Some("Agent".into()),
                side: PanelSide::Left,
                width: 40,
                composer: Some(TextPanelComposerConfig {
                    placeholder: String::new(),
                    rows: 3,
                }),
                ..Default::default()
            },
        );
        editor.test_focus_text_panel_composer("agent-conversation");
        editor.agent_manager.mark_session_active(SESSION);
        Self {
            editor,
            screen: RenderBuffer::new(WIDTH, HEIGHT, &Style::default()),
            now: Instant::now(),
        }
    }

    fn event(&mut self, event: CommandEvent) {
        self.editor.agent_command_event_at(SESSION, event, self.now);
    }

    fn start(&mut self, id: &str, command: &str) {
        self.event(CommandEvent::Started {
            id: id.into(),
            command: command.into(),
            cwd: "/work".into(),
        });
    }

    fn output(&mut self, id: &str, text: &str) {
        self.event(CommandEvent::Output {
            id: id.into(),
            text: text.into(),
        });
    }

    fn finish(&mut self, id: &str, outcome: CommandOutcome) {
        self.event(CommandEvent::Finished {
            id: id.into(),
            output: None,
            outcome,
            elapsed: None,
        });
    }

    /// Moves the clock, then does what the main loop does. Returns whether it painted.
    fn wait(&mut self, ms: u64) -> bool {
        self.now += Duration::from_millis(ms);
        if !self.editor.poll_agent_watch_at(self.now) {
            return false;
        }
        self.screen = RenderBuffer::new(WIDTH, HEIGHT, &Style::default());
        self.editor.paint_agent_watch_at(&mut self.screen, self.now);
        true
    }

    fn rows(&self) -> Vec<String> {
        let row = |row: &[crate::editor::render_buffer::Cell]| -> String {
            row.iter().map(|cell| cell.c).collect()
        };
        self.screen
            .cells
            .chunks(WIDTH)
            .map(|cells| row(cells).trim_end().to_string())
            .collect()
    }

    /// The preview without what is left of the active window.
    fn preview(&self) -> Vec<String> {
        let left = self.editor.window().position.x;
        let top = self.editor.window().position.y;
        self.rows()[top..]
            .iter()
            .map(|row| row.chars().skip(left).collect())
            .collect()
    }

    fn shown(&self) -> Option<&str> {
        Some(self.editor.agent_watch.shown.as_ref()?.id.as_str())
    }

    fn background(&self, row: usize) -> Option<Color> {
        let window = self.editor.window();
        let at = (window.position.y + row) * WIDTH + window.position.x + 40;
        self.screen.cells[at].style.bg
    }
}

#[test]
fn a_command_takes_over_only_after_running_for_a_moment() {
    let mut h = Harness::new();
    h.start("a", "cargo test");
    assert!(!h.wait(200));
    assert_eq!(h.shown(), None);
    h.output("a", "running 3 tests\n");
    assert!(h.wait(100));
    assert_eq!(h.shown(), Some("a"));
    h.wait(600);
    let preview = h.preview();
    assert!(
        preview[0].contains("Agent terminal · Running · 0s"),
        "{preview:?}"
    );
    assert!(preview[0].contains("Alt-t open"), "{preview:?}");
    assert_eq!(preview[1], "◆ $ cargo test");
    assert_eq!(preview[2], "  running 3 tests");
}

#[test]
fn quick_commands_stay_in_activity_but_can_be_shown_on_request() {
    let mut h = Harness::new();
    h.start("a", "rg needle");
    h.output("a", "src/a.rs: needle\n");
    h.wait(100);
    h.finish("a", CommandOutcome::Passed);
    h.wait(1000);
    assert_eq!(h.shown(), None);
    assert!(h.editor.handle_follow_key(KeyCode::Char('t')));
    assert_eq!(h.shown(), Some("a"));
    h.wait(1000);
    assert_eq!(h.preview()[2], "  src/a.rs: needle");
}

#[test]
fn the_command_types_itself_without_waiting_for_output() {
    let mut h = Harness::new();
    h.start("a", "make all");
    h.output("a", "compiling\n");
    h.wait(300);
    assert_eq!(h.preview()[2], "  compiling");
    assert!(h.preview()[1].contains("$ ▌"));
    h.wait(200);
    assert!(h.preview()[1].contains("$ make▌"), "{:?}", h.preview()[1]);
    h.wait(300);
    assert!(h.preview()[1].ends_with("$ make all"));
}

#[test]
fn an_idle_command_only_repaints_for_its_clock_and_breath() {
    let mut h = Harness::new();
    h.start("a", "sleep 100");
    h.wait(300);
    h.wait(1000);
    let painted = (0..100).filter(|_| h.wait(10)).count();
    assert!(painted <= 3, "{painted}");
    h.finish("a", CommandOutcome::Passed);
    h.wait(1000);
    // Nothing moves once it is done.
    assert_eq!((0..100).filter(|_| h.wait(10)).count(), 0);
}

#[test]
fn fresh_output_is_tinted_until_it_dries() {
    let mut h = Harness::new();
    h.start("a", "make");
    h.wait(300);
    let plain = h.background(2);
    h.output("a", "one\n");
    h.wait(40);
    let fresh = h.background(2);
    assert_ne!(fresh, plain);
    assert_eq!(h.background(3), plain);
    h.wait(700);
    assert_eq!(h.background(2), plain);

    // A flood is motion enough.
    h.output("a", &"line\n".repeat(500));
    h.wait(40);
    assert!((2..20).all(|row| h.background(row) == plain));
}

#[test]
fn a_failure_points_at_its_first_error_and_steps_through_the_rest() {
    let mut h = Harness::new();
    h.start("a", "cargo build");
    h.wait(300);
    let filler = "   Compiling something\n".repeat(30);
    h.output(
        "a",
        &format!("error[E0425]: first\n{filler}error: second\n"),
    );
    h.wait(1000);
    h.finish("a", CommandOutcome::Failed(Some(101)));
    h.wait(50);
    let row = |h: &Harness, text: &str| h.preview().iter().position(|row| row.contains(text));
    assert!(h.preview()[0].contains("✗ Agent terminal · Failed with exit code 101"));
    // The marker leaves the command line for the error.
    let target = row(&h, "first").unwrap();
    h.wait(1000);
    assert!(h.preview()[target].starts_with("◆ error[E0425]: first"));
    assert!(h.editor.handle_follow_key(KeyCode::Char('j')));
    h.wait(1000);
    let second = row(&h, "error: second").unwrap();
    assert!(h.preview()[second].starts_with("◆"), "{:?}", h.preview());
    assert!(h.editor.handle_follow_key(KeyCode::Char('j')));
    h.wait(1000);
    assert!(row(&h, "first").is_some());
}

#[test]
fn red_to_green_celebrates_even_a_quick_pass() {
    let mut h = Harness::new();
    for id in ["a", "b"] {
        h.start(id, "cargo test");
        h.wait(400);
        h.finish(id, CommandOutcome::Failed(Some(1)));
    }
    h.start("c", "cargo test");
    h.wait(50);
    h.finish("c", CommandOutcome::Passed);
    h.wait(10);
    assert_eq!(h.shown(), Some("c"));
    h.wait(200);
    assert!(
        h.preview()[0].contains("Passed on try 3"),
        "{:?}",
        h.preview()[0]
    );
    let title = &h.preview()[0];
    assert!(title.matches(['·', '✧', '✦']).count() > 6, "{title:?}");
    let party = h.background(0);
    // The sparks sit on the tint.
    let window = h.editor.window();
    let start = window.position.y * WIDTH + window.position.x;
    let cells = &h.screen.cells[start..start + window.inner_width()];
    assert!(cells.iter().all(|cell| cell.style.bg == party));
    h.wait(1000);
    assert_ne!(h.background(0), party);
    assert!(h.preview()[0].starts_with(" ✓"));

    // The streak is over, and another conversation or folder has its own.
    h.start("d", "cargo test");
    h.wait(400);
    h.finish("d", CommandOutcome::Passed);
    h.wait(1000);
    assert!(h.preview()[0].contains("✓ Agent terminal · Passed · "));
}

#[test]
fn reduced_motion_shows_the_same_facts_without_effects() {
    let mut h = Harness::new();
    h.editor.config.agent.reduced_motion = true;
    h.start("a", "cargo test");
    h.output("a", "error: no\n");
    h.wait(300);
    assert_eq!(h.preview()[1], "◆ $ cargo test");
    let plain = h.background(10);
    assert_eq!(h.background(2), plain);
    h.finish("a", CommandOutcome::Failed(None));
    h.wait(10);
    assert_eq!(h.preview()[2], "◆ error: no");
    h.start("b", "cargo test");
    h.finish("b", CommandOutcome::Passed);
    h.wait(10);
    let title = h.preview()[0].clone();
    assert!(title.starts_with(" ✓ Agent terminal · Passed on try 2 · "));
    assert!(!h.wait(500));
}

#[test]
fn a_stream_cut_short_is_replaced_by_the_full_output() {
    let mut h = Harness::new();
    h.start("a", "make");
    h.output("a", "one\n");
    h.wait(400);
    h.event(CommandEvent::Finished {
        id: "a".into(),
        output: Some("one\ntwo\nthree\n".into()),
        outcome: CommandOutcome::Passed,
        elapsed: Some(Duration::from_millis(2100)),
    });
    h.wait(1000);
    let preview = h.preview();
    assert_eq!(preview[2..6], ["  one", "  two", "  three", ""]);
    assert!(preview[0].contains("Passed · 2.1s"), "{preview:?}");
}

#[test]
fn a_command_still_running_when_the_turn_ends_says_so() {
    let mut h = Harness::new();
    h.start("a", "npm run dev");
    h.wait(400);
    h.editor.end_agent_commands(SESSION);
    h.wait(100);
    assert!(h.preview()[0].contains("Turn ended · May still be running"));
}

#[test]
fn waiting_for_an_approval_is_not_running_time() {
    let mut h = Harness::new();
    h.start("a", "npm install");
    h.now += Duration::from_secs(20);
    h.editor.agent_watch.approved(SESSION, h.now);
    assert!(!h.wait(100));
    h.wait(300);
    assert!(h.preview()[0].contains("Running · 0s"));
}

#[test]
fn unwatched_output_keeps_its_end_and_its_characters() {
    let mut command = Harness::new();
    command.start("a", "yes");
    let watch = &mut command.editor.agent_watch;
    let now = Instant::now();
    for _ in 0..300 {
        watch.commands[0].receive(&"é—line\n".repeat(1000), now);
    }
    watch.commands[0].receive("the end\n", now);
    let pending = &watch.commands[0].pending;
    assert!(pending.len() <= PENDING_LIMIT);
    assert!(pending.starts_with("é—line\n") && pending.ends_with("the end\n"));

    for id in 0..20 {
        command.start(&format!("n{id}"), "ls");
    }
    assert_eq!(command.editor.agent_watch.commands.len(), COMMANDS_KEPT);
}

#[test]
fn opening_a_command_keeps_following_it_in_a_read_only_window() {
    let mut h = Harness::new();
    h.start("a", "cargo test");
    h.output("a", "one\n");
    h.wait(400);
    assert!(h.editor.handle_follow_key(KeyCode::Char('t')));
    assert_eq!(h.shown(), None);
    assert!(h.editor.current_buffer().terminal);
    assert!(!h.editor.panel_manager.has_focused_panel());
    // It is the provider's process, so quitting Red does not stop it.
    assert!(h.editor.busy_terminals().is_empty());

    h.output("a", "two\n");
    let mut screen = RenderBuffer::new(WIDTH, HEIGHT, &Style::default());
    h.editor.render(&mut screen).unwrap();
    h.screen = screen;
    let text = h.rows().join("\n");
    assert!(text.contains("one") && text.contains("two"), "{text}");

    // Asking again goes to the window instead of opening another one.
    h.editor
        .test_focus_text_panel_composer("agent-conversation");
    let windows = h.editor.window_manager.window_count();
    assert!(h.editor.handle_follow_key(KeyCode::Char('t')));
    assert_eq!(h.editor.window_manager.window_count(), windows);
    assert!(h.editor.current_buffer().terminal);

    // Closing the window only hides a command that still runs.
    h.editor.update_window_layout(WindowManager::close_window);
    assert!(!h.editor.current_buffer().terminal);
    h.editor
        .test_focus_text_panel_composer("agent-conversation");
    assert!(h.editor.handle_follow_key(KeyCode::Char('t')));
    assert!(h.editor.current_buffer().terminal);
    assert_eq!(h.editor.window_manager.window_count(), windows);
}

#[tokio::test]
async fn an_opened_command_can_be_read_but_not_typed_into() {
    let mut h = Harness::new();
    let mut runtime = Runtime::new();
    h.start("a", "cargo test");
    h.output("a", "one\ntwo\n");
    h.wait(400);
    h.editor.handle_follow_key(KeyCode::Char('t'));
    let key = |code| Event::Key(KeyEvent::new(code, KeyModifiers::NONE));
    let typed = h.editor.terminal_key_event(&key(KeyCode::Char('i')));
    assert_eq!(typed, Some(Some(KeyAction::Single(Action::Refresh))));
    let moved = h.editor.terminal_key_event(&key(KeyCode::Char('k')));
    assert_eq!(
        moved,
        Some(Some(KeyAction::Multiple(vec![
            Action::FreezeTerminal,
            Action::MoveUp
        ])))
    );
    h.editor
        .freeze_terminal(&mut h.screen, &mut runtime)
        .await
        .unwrap();
    assert_eq!(h.editor.current_buffer().contents(), "one\ntwo\n");

    // What arrives after freezing is there once the command is done.
    h.output("a", "three\n");
    h.finish("a", CommandOutcome::Failed(Some(1)));
    h.editor.service_terminals(&mut h.screen).await.unwrap();
    assert_eq!(h.editor.current_buffer().contents(), "one\ntwo\n");
    h.editor
        .resume_terminal(&mut h.screen, &mut runtime)
        .await
        .unwrap();
    assert_eq!(h.editor.current_buffer().contents(), "one\ntwo\nthree\n");
}

#[test]
fn the_preview_needs_follow_and_the_agent_pane() {
    let mut h = Harness::new();
    h.editor.config.agent.follow_tool_calls = false;
    h.start("a", "cargo test");
    assert!(!h.wait(1000));
    assert_eq!(h.shown(), None);
    h.editor.config.agent.follow_tool_calls = true;
    h.wait(10);
    assert_eq!(h.shown(), Some("a"));
    h.editor.panel_manager.focus_editor();
    assert!(!h.wait(1000));
    assert!(!h.editor.paint_agent_watch_at(&mut h.screen, h.now));
}

#[test]
fn error_lines_are_recognized_across_tools() {
    for line in [
        "error[E0308]: mismatched types",
        "  error: could not compile",
        "test a::b ... FAILED",
        "thread 'main' panicked at src/main.rs:1:1:",
        "src/a.c:3:1: error: expected ';'",
        "src/a.ts(1,2): error TS2322: no",
        "FAILED tests/test_a.py::test_b - assert 1 == 2",
        "--- FAIL: TestThing (0.00s)",
        "Traceback (most recent call last):",
        "fatal: not a git repository",
        "✗ renders",
    ] {
        assert!(is_error_line(line), "{line}");
    }
    for line in [
        "test result: ok. 3 passed; 0 failed",
        "   Compiling error-chain v0.1",
        "Finished in 2s",
        "test failed_login_is_logged ... ok",
        "",
    ] {
        assert!(!is_error_line(line), "{line}");
    }
}

impl Harness {
    /// Writes a file the way the agent does.
    async fn edit(&mut self, root: &Path) {
        self.editor.test_set_agent_root(root);
        let (reply, mut receiver) = tokio::sync::oneshot::channel();
        let pending = PendingEditorTool {
            request: EditorToolRequest {
                session_id: crate::agent_backend::ids::SessionId::from_raw(SESSION.into()),
                turn: None,
                call: EditorToolCall::WriteFile {
                    path: "garden.txt".into(),
                    expected_revision: 0,
                    content: "seed\nplants\n".into(),
                },
            },
            response: reply.into(),
        };
        let mut runtime = Runtime::new();
        self.editor
            .run_staged_agent_tool(pending, None, &mut self.screen, &mut runtime)
            .await
            .unwrap();
        receiver.try_recv().unwrap().unwrap();
    }

    fn render(&mut self) -> String {
        self.screen = RenderBuffer::new(WIDTH, HEIGHT, &Style::default());
        self.editor.render(&mut self.screen).unwrap();
        self.rows().join("\n")
    }
}

#[tokio::test]
async fn edits_and_commands_take_turns_without_moving_the_user() {
    let root = tempfile::tempdir().unwrap();
    let mut h = Harness::new();
    let own = h.editor.current_buffer().id();
    h.start("a", "npm run dev");
    h.wait(400);
    assert_eq!(h.shown(), Some("a"));

    h.edit(root.path()).await;
    assert_eq!(h.shown(), None);
    let text = h.render();
    assert!(
        text.contains("garden.txt") && text.contains("◇ npm run dev"),
        "{text}"
    );
    // It does not fight the edit for the window.
    h.wait(5000);
    assert_eq!(h.shown(), None);

    h.start("b", "cargo test");
    h.wait(400);
    h.finish("b", CommandOutcome::Passed);
    h.wait(10);
    assert_eq!(h.shown(), Some("b"));
    // The result waits for the turn to end, then for a moment to read it.
    h.wait(60_000);
    assert_eq!(h.shown(), Some("b"));
    h.editor.agent_manager.clear_active_sessions();
    h.wait(10);
    assert_eq!(h.shown(), None);
    assert!(h.render().contains("garden.txt"));

    // A command the user asks for stays, and opens in a window the second time.
    assert!(h.editor.handle_follow_key(KeyCode::Char('t')));
    h.wait(60_000);
    assert_eq!(h.shown(), Some("b"));
    assert_eq!(h.editor.current_buffer().id(), own);
    assert!(h.editor.handle_follow_key(KeyCode::Char('t')));
    assert!(h.editor.current_buffer().terminal);
}

#[tokio::test]
async fn a_failure_stays_after_the_turn() {
    let root = tempfile::tempdir().unwrap();
    let mut h = Harness::new();
    h.edit(root.path()).await;
    h.start("a", "cargo test");
    h.wait(400);
    h.finish("a", CommandOutcome::Failed(Some(1)));
    h.editor.agent_manager.clear_active_sessions();
    h.wait(60_000);
    assert_eq!(h.shown(), Some("a"));
}

#[tokio::test]
async fn an_opened_command_settles_when_the_agent_goes_away() {
    let mut h = Harness::new();
    let mut runtime = Runtime::new();
    h.start("a", "npm run dev");
    h.output("a", "listening\n");
    h.wait(400);
    h.editor.handle_follow_key(KeyCode::Char('t'));
    h.editor.forget_agent_commands();
    h.editor.service_terminals(&mut h.screen).await.unwrap();
    assert_eq!(h.editor.current_buffer().contents(), "listening\n");
    let text = h.render();
    assert!(text.contains("May still be running"), "{text}");
    h.editor
        .resume_terminal(&mut h.screen, &mut runtime)
        .await
        .unwrap();
    assert!(h.render().contains("No more output from npm run dev"));
}
```

