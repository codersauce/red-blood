model: astra
effort: high
kind: translate
write: red/terminal/watch/effects.blood
write: red/terminal/watch/command.blood
write: red/terminal/watch/watch.blood
check: blood check && blood lint red/terminal/watch && blood test red/terminal/watch

# Port what Follow knows about the commands an agent runs

`red/terminal/watch/` keeps the commands an agent runs, their output and how they look at a given moment. Nothing in it knows the editor. The types and signatures are declared. Port the Rust at the end of this file into the three files, in place of every `todo.port`. The tests fail now, all at those.

- `effects.blood` is `src/editor/watch_effects.rs` without `tint` and `sparks`, which come with the painting.
- `command.blood` is `struct Command` and its `impl`. `watch.blood` is `struct Watch` and its `impl`. Leave out `has_screen`, `owned_session`, `title`, `release`, `set_asking` and `note_output`: the fields are public, and the editor will need no function for them.
- Times are `u64` nanoseconds of a monotonic clock, durations too. Subtract with `saturating_sub`.
- `Watch.find` and `Watch.current` return a position in `commands`, because Blood can't lend an element for changing as `find_mut` does.
- A `red.terminal.Session` (`red/terminal/session*.blood`) owns a screen, and nothing closes it by itself. **Wherever the Rust drops one, call `Session.close()`:** a command that is removed or replaced, a stream that is replaced by the full output, and `Watch.close`. The tests count the screens that stay open.
- `Command.prepare` returns the message where the Rust writes to its log. Ask `Session.take_problems` nothing here.
- `label` is `red.agent.plain_label`. Widths of `status` and the marks are the Rust's, character by character.

Follow `PORTING.md`. No improvement from `IMPROVEMENTS.md` applies. Split long functions as it says. Don't change any test. If one contradicts the Rust, say so instead.

Reply with every place where the Blood does something else than the Rust, and with anything in the Rust that looks like a bug. Port it as it is.

## Sources (the rule of this project, for you too)

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.

## The Rust: src/editor/watch_effects.rs

From red 881ac1915.

```rust
//! Small effects for commands the agent runs, in the preview and in terminal windows.
//!
//! All of them are functions of the clock and of what happened. They never delay output
//! or move text.

use super::render_buffer::RenderBuffer;
use crate::{
    color::Color,
    theme::{Style, Theme},
};
use std::{
    ops::Range,
    time::{Duration, Instant},
};

pub(super) const STEP: Duration = Duration::from_millis(55);
/// Steps in every effect, as in the edit preview.
pub(super) const STEPS: u8 = 10;
const TYPING: Duration = Duration::from_millis(400);

pub(super) const GREEN: (u8, u8, u8) = (54, 192, 127);
pub(super) const RED: (u8, u8, u8) = (212, 82, 80);
/// How strongly a failure is tinted.
pub(super) const FAILURE: u8 = 44;

pub(super) fn step(since: Duration) -> u8 {
    (since.as_millis() / STEP.as_millis()).min(u128::from(STEPS)) as u8
}

/// Characters of a command typed so far. It types itself while it is already running,
/// never to delay it.
pub(super) fn typed(length: usize, since: Instant, now: Instant) -> usize {
    let spent = now.saturating_duration_since(since).min(TYPING);
    length * spent.as_millis() as usize / TYPING.as_millis() as usize
}

/// Row of a marker on its way to `target`, and of the dot behind it.
pub(super) fn glide(from: usize, target: usize, age: u8) -> (usize, Option<usize>) {
    if age >= 8 || from == target {
        return (target, None);
    }
    // Ease out: most of the way goes by at the start.
    let left = usize::from(8 - age);
    let distance = from.abs_diff(target) * left * left / 64;
    let (row, behind) = if from < target {
        (target - distance, (target - distance).checked_sub(1))
    } else {
        (target + distance, Some(target + distance + 1))
    };
    (row, behind.filter(|_| distance > 0))
}

/// Rows of output that just arrived and still stand out.
#[derive(Default)]
pub(super) struct Ink(Vec<(Range<usize>, Instant)>);

impl Ink {
    /// Marks the rows written since the cursor was on row `before`. A screen has `height`.
    pub fn wet(
        &mut self,
        before: usize,
        (row, column): (usize, usize),
        height: usize,
        now: Instant,
    ) {
        self.dry(now);
        let new = before..row + usize::from(column > 0);
        let recent: usize = self.0.iter().map(|(rows, _)| rows.len()).sum();
        if recent + new.len() > height {
            // A flood has no fresh lines, only motion.
            self.clear();
        } else if !new.is_empty() {
            self.0.push((new, now));
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn dry(&mut self, now: Instant) {
        self.0.retain(|(_, at)| fresh(now, *at) > 0);
    }

    /// Steps left for the freshest output.
    pub fn strength(&self, now: Instant) -> u8 {
        let steps = self.0.iter().map(|(_, at)| fresh(now, *at));
        steps.max().unwrap_or(0)
    }

    /// Each fresh row and how strongly to tint it.
    pub fn rows(&self, now: Instant) -> impl Iterator<Item = (usize, u8)> + '_ {
        self.0.iter().flat_map(move |(rows, at)| {
            let strength = fresh(now, *at) * 5;
            rows.clone().map(move |row| (row, strength))
        })
    }
}

/// Steps left before output that arrived at `at` stops standing out.
fn fresh(now: Instant, at: Instant) -> u8 {
    STEPS - step(now.saturating_duration_since(at))
}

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

## The Rust: src/editor/agent_watch.rs

Its constants, and lines 66 to 787.

```rust
/// Shorter commands stay in Activity, so listing files does not move the view.
const REVEAL_AFTER: Duration = Duration::from_millis(300);
/// How long a result stays before an edited file returns at the end of a turn.
const DWELL: Duration = Duration::from_millis(2500);
/// Output is painted at most this often.
const OUTPUT_FRAME: Duration = Duration::from_millis(33);
const BREATH: Duration = Duration::from_millis(900);
/// Output kept for a command nobody has looked at yet.
const PENDING_LIMIT: usize = 1024 * 1024;
const COMMANDS_KEPT: usize = 8;
const FAILURES_KEPT: usize = 64;
/// The title and the command line above the output.

/// Identifies a command by conversation and provider id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CommandKey {
    pub(super) session: String,
    pub(super) id: String,
}

#[derive(Default)]
pub(super) struct Watch {
    /// Oldest first.
    commands: Vec<Command>,
    /// The command Follow shows in place of an edited file.
    shown: Option<CommandKey>,
    /// The user asked for it, so it stays until the agent does something else.
    requested: bool,
    /// Failures in a row, by conversation, directory and command line.
    failures: HashMap<(String, String, String), u32>,
    /// Row of the marker when it was last painted, so it can glide from there.
    marker: Option<usize>,
    /// Running command mentioned in the title of an edited file.
    chip: Option<CommandKey>,
    painted_chip: Option<String>,
}

struct Command {
    key: CommandKey,
    line: String,
    cwd: String,
    /// It runs in a terminal of Red's, so it can outlast the turn.
    owned: bool,
    /// It waits for an answer only the user can give.
    asking: bool,
    /// When a turn ended and left it running.
    left: Option<Instant>,
    /// The screen changed since it was painted.
    dirty: bool,
    started: Instant,
    /// When it took over the preview.
    revealed: Option<Instant>,
    /// An edit or a newer command came first, so it must not take over.
    passed_over: bool,
    /// It was due for a window when there was none to have.
    had_no_room: bool,
    marker_from: Option<usize>,
    pending: String,
    received: usize,
    last_output: Option<Instant>,
    end: Option<End>,
    screen: Option<TerminalSession>,
    /// The screen could not be created. Do not retry on every frame.
    broken: bool,
    size: (usize, usize),
    colors: TerminalColors,
    ink: Ink,
    /// Rows of error lines, once the command failed and its output was drawn.
    errors: Option<Vec<usize>>,
    error: usize,
    painted: Option<(Look, Instant)>,
}

/// What the window of a command needs for its effects.
pub(super) struct Ending<'a> {
    pub line: &'a str,
    pub at: Option<Instant>,
    pub failed: bool,
    pub party: Option<u8>,
}

#[derive(Clone, Copy)]
struct End {
    /// `None` when the turn ended first and Red stopped hearing about it.
    outcome: Option<CommandOutcome>,
    at: Instant,
    elapsed: Duration,
    /// Failures of the same command right before this run.
    failures: u32,
}

/// Everything animated in a frame. Nothing is painted while it stays the same.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Look {
    mark: &'static str,
    status: String,
    /// Characters of the command typed so far.
    typed: usize,
    marker: usize,
    trail: Option<usize>,
    /// Steps left for the freshest output.
    ink: u8,
    /// Step of the effect for a failure that turned into a pass.
    party: Option<u8>,
}

pub(super) fn seconds(elapsed: Duration, finished: bool) -> String {
    let total = elapsed.as_secs();
    match total {
        0..=9 if finished => format!("{:.1}s", elapsed.as_secs_f32()),
        0..=59 => format!("{total}s"),
        _ => format!("{}m {:02}s", total / 60, total % 60),
    }
}

impl Command {
    fn is_running(&self) -> bool {
        self.end.is_none()
    }

    fn outcome(&self) -> Option<CommandOutcome> {
        self.end.and_then(|end| end.outcome)
    }

    fn has_failed(&self) -> bool {
        matches!(self.outcome(), Some(CommandOutcome::Failed(_)))
    }

    fn receive(&mut self, text: &str, now: Instant) {
        self.pending.push_str(text);
        self.received += text.len();
        self.last_output = Some(now);
        if self.pending.len() > PENDING_LIMIT {
            let mut cut = self.pending.len() - PENDING_LIMIT / 2;
            while !self.pending.is_char_boundary(cut) {
                cut += 1;
            }
            // Resume at a whole line, which is also unlikely to split an escape.
            cut += self.pending[cut..].find('\n').map_or(0, |at| at + 1);
            self.pending.drain(..cut);
        }
    }

    fn status(&self, now: Instant) -> String {
        let Some(end) = self.end else {
            let elapsed = seconds(now.saturating_duration_since(self.started), false);
            if self.asking {
                return format!("Needs you · {elapsed}");
            }
            let progress = self.screen.as_ref().and_then(TerminalSession::progress);
            return match progress {
                Some(percent) => format!("Running · {elapsed} · {percent}%"),
                None => format!("Running · {elapsed}"),
            };
        };
        let elapsed = seconds(end.elapsed, true);
        match end.outcome {
            Some(CommandOutcome::Passed) if end.failures > 0 => {
                format!("Passed on try {} · {elapsed}", end.failures + 1)
            }
            Some(CommandOutcome::Passed) => format!("Passed · {elapsed}"),
            Some(CommandOutcome::Failed(Some(code))) => {
                format!("Failed with exit code {code} · {elapsed}")
            }
            Some(CommandOutcome::Failed(None)) => format!("Failed · {elapsed}"),
            Some(CommandOutcome::Cancelled) => "Stopped".to_string(),
            None => "Turn ended · May still be running".to_string(),
        }
    }

    /// A pulse for output, a slow breath while quiet, then how it ended.
    fn mark(&self, now: Instant, still: bool) -> &'static str {
        if let Some(end) = self.end {
            let age = if still {
                STEPS
            } else {
                step(now.saturating_duration_since(end.at))
            };
            return match (end.outcome, age) {
                (Some(CommandOutcome::Passed), 0..=1 | 7..=8) => "✧",
                (Some(CommandOutcome::Passed), 2..=6) => "✦",
                (Some(CommandOutcome::Passed), _) => "✓",
                (Some(CommandOutcome::Failed(_)), _) => "✗",
                (Some(CommandOutcome::Cancelled), _) => "–",
                (None, _) => "◇",
            };
        }
        if still || self.asking {
            return "◆";
        }
        let quiet = self
            .last_output
            .map_or(Duration::MAX, |at| now.saturating_duration_since(at));
        if quiet < Duration::from_millis(150) {
            return "✦";
        }
        if quiet < Duration::from_millis(400) {
            return "✧";
        }
        let breath = now.saturating_duration_since(self.started).as_millis() / BREATH.as_millis();
        if breath.is_multiple_of(2) {
            "◆"
        } else {
            "◇"
        }
    }

    /// Where the marker rests: on the error it points at, or on the command.
    fn marker_target(&self) -> usize {
        let top = self
            .screen
            .as_ref()
            .map_or(0, |screen| screen.position().top);
        self.errors
            .as_ref()
            .and_then(|errors| errors.get(self.error)?.checked_sub(top))
            .filter(|row| *row < self.size.1)
            .map_or(1, |row| row + HEADER_ROWS)
    }

    /// Row of the marker on its way to `target`, and of the dot behind it.
    fn marker(&self, now: Instant, still: bool) -> (usize, Option<usize>) {
        let target = self.marker_target();
        // It leaves for the error when the command ends, and for the prompt before.
        let (from, since) = match (self.end, target) {
            (Some(end), row) if row != 1 => (1, Some(end.at)),
            _ => (self.marker_from.unwrap_or(target), self.revealed),
        };
        let age = since.map_or(STEPS, |at| step(now.saturating_duration_since(at)));
        glide(from, target, if still { STEPS } else { age })
    }

    fn look(&self, now: Instant, still: bool) -> Look {
        let length = self.line.chars().count();
        let typed = match self.revealed {
            Some(at) if !still && self.is_running() => typed(length, at, now),
            _ => length,
        };
        let (marker, trail) = self.marker(now, still);
        Look {
            mark: self.mark(now, still),
            status: self.status(now),
            typed,
            marker,
            trail,
            ink: self.ink.strength(now),
            party: self.party(now, still),
        }
    }

    /// Step of the effect for a failure that turned into a pass.
    fn party(&self, now: Instant, still: bool) -> Option<u8> {
        let end = self.end.filter(|end| {
            !still && end.failures > 0 && end.outcome == Some(CommandOutcome::Passed)
        })?;
        Some(step(now.saturating_duration_since(end.at))).filter(|step| *step < STEPS)
    }

    /// Brings the screen up to date with its size, colors and output.
    fn prepare(&mut self, options: ScreenOptions, now: Instant, still: bool) {
        if self.broken {
            return;
        }
        let size = (usize::from(options.cols), usize::from(options.rows));
        if self.screen.is_none() {
            match TerminalSession::screen(&options) {
                Ok(screen) => self.screen = Some(screen),
                Err(error) => {
                    log!("could not show the agent's command: {error}");
                    self.broken = true;
                    return;
                }
            }
            self.size = size;
            self.colors = options.colors.clone();
        }
        let Some(screen) = &mut self.screen else {
            return;
        };
        if self.colors != options.colors {
            screen.set_colors(&options.colors);
            self.colors = options.colors;
        }
        if self.size != size {
            screen.resize(options.cols, options.rows);
            self.size = size;
            // Wrapping moved every row.
            self.ink.clear();
            self.errors = None;
        }
        self.ink.dry(now);
        self.dirty = false;
        if !self.pending.is_empty() {
            let before = screen.position().cursor.0;
            screen.feed(&std::mem::take(&mut self.pending));
            self.wet_ink(before, now, still);
        }
        // Releases a synchronized frame that never ended.
        if let Some(screen) = self.screen.as_mut().filter(|_| !self.owned) {
            screen.pump();
        }
        if self.errors.is_none() && self.has_failed() {
            let screen = self.screen.as_ref();
            let errors = screen.map(|screen| screen.rows_where(is_error_line));
            self.errors = Some(errors.and_then(Result::ok).unwrap_or_default());
            self.error = 0;
            self.show_error();
        }
    }

    /// Marks the rows written since the cursor was on row `before`.
    fn wet_ink(&mut self, before: usize, now: Instant, still: bool) {
        match &self.screen {
            Some(_) if still => self.ink.clear(),
            Some(screen) => {
                let cursor = screen.position().cursor;
                self.ink.wet(before, cursor, self.size.1, now);
            }
            None => {}
        }
    }

    /// Scrolls to the current error unless it is already on screen.
    fn show_error(&mut self) {
        let row = self
            .errors
            .as_ref()
            .and_then(|errors| errors.get(self.error));
        if let (Some(row), Some(screen)) = (row, &mut self.screen) {
            let top = screen.position().top;
            if !(top..top + self.size.1).contains(row) {
                screen.scroll_to_row(row.saturating_sub(self.size.1 / 3));
            }
        }
    }

    fn next_error(&mut self, forward: bool) {
        let count = self.errors.as_ref().map_or(0, Vec::len);
        if count > 0 {
            let by = if forward { 1 } else { count - 1 };
            self.error = (self.error + by) % count;
            self.show_error();
        }
    }
}

impl Watch {
    /// Returns the preview to files. Commands stay available, but none that already
    /// started will take the preview over again.
    pub fn step_aside(&mut self) {
        self.shown = None;
        self.requested = false;
        self.chip = None;
        for command in &mut self.commands {
            command.passed_over = true;
        }
    }

    /// An edit takes over. A command that still runs shrinks into its title.
    pub fn yield_to_edit(&mut self) {
        self.step_aside();
        self.chip = self
            .commands
            .iter()
            .rfind(|command| command.is_running())
            .map(|command| command.key.clone());
    }

    pub fn is_showing(&self) -> bool {
        self.shown.is_some()
    }

    pub fn set_marker(&mut self, row: usize) {
        self.marker = Some(row);
    }

    fn find(&self, key: &CommandKey) -> Option<&Command> {
        self.commands.iter().find(|command| command.key == *key)
    }

    fn find_mut(&mut self, key: &CommandKey) -> Option<&mut Command> {
        self.commands.iter_mut().find(|command| command.key == *key)
    }

    fn current(&self) -> Option<&Command> {
        self.find(self.shown.as_ref()?)
    }

    fn current_mut(&mut self) -> Option<&mut Command> {
        let key = self.shown.clone()?;
        self.find_mut(&key)
    }

    fn start(&mut self, key: CommandKey, command: &str, cwd: String, now: Instant) {
        if self.find(&key).is_some() {
            return;
        }
        if self.commands.len() >= COMMANDS_KEPT {
            let shown = self.shown.clone();
            // One in Red's own terminal keeps it for the next. Their number has a limit.
            let disposable = |command: &Command| {
                !command.owned && !command.is_running() && Some(&command.key) != shown.as_ref()
            };
            let at = self
                .commands
                .iter()
                .position(disposable)
                .or_else(|| self.commands.iter().position(|command| !command.owned));
            if let Some(at) = at {
                self.commands.remove(at);
            }
        }
        self.commands.push(Command {
            key,
            line: label(command, 1024),
            cwd,
            owned: false,
            asking: false,
            left: None,
            dirty: false,
            started: now,
            revealed: None,
            passed_over: false,
            had_no_room: false,
            marker_from: None,
            pending: String::new(),
            received: 0,
            last_output: None,
            end: None,
            screen: None,
            broken: false,
            size: (0, 0),
            colors: TerminalColors::default(),
            ink: Ink::default(),
            errors: None,
            error: 0,
            painted: None,
        });
    }

    /// Starts a command in a terminal of Red's own, in place of the last one there.
    /// Without a screen, a window shows it already.
    pub fn start_owned(
        &mut self,
        key: CommandKey,
        command: &str,
        cwd: String,
        screen: Option<(TerminalSession, TerminalColors)>,
        now: Instant,
    ) {
        let was_shown = self.shown.as_ref() == Some(&key);
        self.commands.retain(|command| command.key != key);
        self.start(key.clone(), command, cwd, now);
        let Some(command) = self.find_mut(&key) else {
            return;
        };
        command.owned = true;
        command.passed_over = screen.is_none();
        if let Some((screen, colors)) = screen {
            let (cols, rows) = screen.size();
            command.size = (cols.into(), rows.into());
            command.screen = Some(screen);
            command.colors = colors;
            // The preview is on this terminal already, so it shows the next one at once.
            command.revealed = was_shown.then_some(now);
        } else if was_shown {
            self.shown = None;
        }
    }

    /// The screen of a terminal between two commands.
    pub fn take_owned(&mut self, key: &CommandKey) -> Option<TerminalSession> {
        self.find_mut(key)
            .filter(|command| command.owned)?
            .screen
            .take()
    }

    pub fn has_screen(&self, key: &CommandKey) -> bool {
        self.find(key)
            .is_some_and(|command| command.owned && command.screen.is_some())
    }

    /// How a command is doing, in one still character.
    pub fn sign(&self, key: &CommandKey) -> &'static str {
        match self.find(key) {
            Some(command) if command.asking => "?",
            Some(command) if command.is_running() => "●",
            Some(command) => match command.outcome() {
                Some(CommandOutcome::Passed) => "✓",
                Some(CommandOutcome::Failed(_)) => "✗",
                _ => "–",
            },
            None => "–",
        }
    }

    /// Gives a terminal another name.
    pub fn rename(&mut self, from: &CommandKey, to: &CommandKey) {
        if let Some(command) = self.find_mut(from) {
            command.key = to.clone();
        }
        for key in [&mut self.shown, &mut self.chip].into_iter().flatten() {
            if key == from {
                *key = to.clone();
            }
        }
    }

    /// Red has no more use for this terminal. What it shows can stay until then.
    pub fn release(&mut self, key: &CommandKey) {
        if let Some(command) = self.find_mut(key) {
            command.owned = false;
        }
    }

    pub fn owned_session(&mut self, key: &CommandKey) -> Option<&mut TerminalSession> {
        self.find_mut(key)
            .filter(|command| command.owned)?
            .screen
            .as_mut()
    }

    /// Reads what a command printed. Returns its exit and the time of its last output,
    /// or `None` if its terminal is gone.
    pub fn pump_owned(
        &mut self,
        key: &CommandKey,
        now: Instant,
        still: bool,
    ) -> Option<(Option<ExitStatus>, Option<Instant>)> {
        let command = self.find_mut(key).filter(|command| command.owned)?;
        let screen = command.screen.as_mut()?;
        let before = screen.position().cursor.0;
        let pumped = screen.pump();
        if pumped.changed {
            command.dirty = true;
            command.last_output = Some(now);
            command.wet_ink(before, now, still);
        }
        Some((pumped.exited, command.last_output))
    }

    /// Running commands of Red's own that no window has taken over.
    pub fn busy_commands(&self) -> impl Iterator<Item = String> + '_ {
        self.commands
            .iter()
            .filter(|command| command.owned && command.is_running() && command.screen.is_some())
            .map(|command| label(&command.line, 48))
    }

    /// How a command is doing, for the title of its window.
    pub fn title(
        &self,
        key: &CommandKey,
        now: Instant,
        still: bool,
    ) -> Option<(&'static str, String)> {
        let command = self.find(key)?;
        Some((command.mark(now, still), command.status(now)))
    }

    /// The command line, and how it ended if it did.
    pub fn ending(&self, key: &CommandKey, now: Instant, still: bool) -> Option<Ending<'_>> {
        let command = self.find(key)?;
        Some(Ending {
            line: &command.line,
            at: command.end.map(|end| end.at),
            failed: command.has_failed(),
            party: command.party(now, still),
        })
    }

    /// Output that a window has already read.
    pub fn note_output(&mut self, key: &CommandKey, at: Instant) {
        if let Some(command) = self.find_mut(key) {
            command.last_output = Some(at);
        }
    }

    pub fn set_asking(&mut self, key: &CommandKey, asking: bool) {
        if let Some(command) = self.find_mut(key) {
            command.asking = asking;
        }
    }

    fn finish(
        &mut self,
        key: &CommandKey,
        output: Option<String>,
        outcome: CommandOutcome,
        elapsed: Option<Duration>,
        now: Instant,
    ) {
        let Some(command) = self.commands.iter_mut().find(|c| c.key == *key) else {
            return;
        };
        if command.end.is_some() {
            return;
        }
        // Providers limit how much they stream, but repeat the end of it here.
        if let Some(output) = output.filter(|output| output.len() > command.received) {
            command.pending.clear();
            command.screen = None;
            command.ink.clear();
            command.receive(&output, now);
        }
        let attempt = (
            key.session.clone(),
            command.cwd.clone(),
            command.line.clone(),
        );
        let failures = match outcome {
            CommandOutcome::Passed => self.failures.remove(&attempt).unwrap_or(0),
            CommandOutcome::Failed(_) => {
                if self.failures.len() >= FAILURES_KEPT && !self.failures.contains_key(&attempt) {
                    self.failures.clear();
                }
                *self.failures.entry(attempt).or_default() += 1;
                0
            }
            CommandOutcome::Cancelled => 0,
        };
        command.end = Some(End {
            outcome: Some(outcome),
            at: now,
            elapsed: elapsed.unwrap_or_else(|| now.saturating_duration_since(command.started)),
            failures,
        });
    }

    /// The provider stops reporting on commands once their turn is over. Without a
    /// session, all of them are, and nothing it ran for Red is left.
    fn end_turn(&mut self, session: Option<&str>, now: Instant) {
        for command in &mut self.commands {
            let ended = session.is_none_or(|session| command.key.session == session);
            if ended && command.owned && session.is_some() {
                command.left = Some(now);
            } else if ended && command.end.is_none() {
                command.end = Some(End {
                    outcome: command.owned.then_some(CommandOutcome::Cancelled),
                    at: now,
                    elapsed: now.saturating_duration_since(command.started),
                    failures: 0,
                });
            }
        }
    }

    /// Time spent on an approval is not running time.
    fn approved(&mut self, session: &str, now: Instant) {
        for command in &mut self.commands {
            if command.key.session == session && command.is_running() && command.received == 0 {
                command.started = now;
                command.revealed = command.revealed.map(|_| now);
            }
        }
    }

    fn reveal(&mut self, key: CommandKey, now: Instant) {
        let marker = self.marker;
        self.step_aside();
        if let Some(command) = self.find_mut(&key) {
            command.revealed = Some(now);
            command.marker_from = marker;
            command.painted = None;
            self.shown = Some(key);
        }
    }

    /// Lets a command take over once it has run long enough to be worth watching.
    fn reveal_due(&mut self, now: Instant) -> bool {
        let due = self.commands.iter().rfind(|command| {
            !command.passed_over
                && command.revealed.is_none()
                && match command.end {
                    None => now.saturating_duration_since(command.started) >= REVEAL_AFTER,
                    // However quick, a fix is worth seeing.
                    Some(end) => end.failures > 0,
                }
        });
        let Some(key) = due.map(|command| command.key.clone()) else {
            return false;
        };
        self.reveal(key, now);
        true
    }

    /// Whether a command that is done, or left running, should make way for the edited
    /// file. A failure stays.
    fn is_over(&self, now: Instant) -> bool {
        self.current().is_none_or(|command| {
            !self.requested
                && !command.has_failed()
                && command
                    .end
                    .map(|end| end.at)
                    .or(command.left)
                    .is_some_and(|at| now.saturating_duration_since(at) >= DWELL)
        })
    }

    fn wants_frame(&self, now: Instant, still: bool) -> bool {
        let Some(command) = self.current() else {
            return false;
        };
        let Some((look, at)) = &command.painted else {
            return true;
        };
        let output = (command.dirty || !command.pending.is_empty())
            && !command.broken
            && now.saturating_duration_since(*at) >= OUTPUT_FRAME;
        output || *look != command.look(now, still)
    }

    /// The command an edit took over from, for the title of the edited file.
    pub fn chip(&self, now: Instant) -> Option<String> {
        let command = self.find(self.chip.as_ref()?)?;
        let name = label(&command.line, 24);
        Some(match command.outcome() {
            Some(CommandOutcome::Passed) => format!(" · ✓ {name}"),
            Some(CommandOutcome::Failed(_)) => format!(" · ✗ {name}"),
            Some(CommandOutcome::Cancelled) => return None,
            None if command.end.is_some() => return None,
            None => {
                let elapsed = now.saturating_duration_since(command.started);
                format!(" · ◇ {name} {}", seconds(elapsed, false))
            }
        })
    }

    pub fn painted_chip(&mut self, chip: Option<String>) {
        self.painted_chip = chip;
    }
}
```
