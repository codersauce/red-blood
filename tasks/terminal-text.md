model: astra
effort: high
kind: translate
write: red/terminal/sgr.blood
write: red/terminal/input.blood
check: blood check && blood lint red/terminal && blood test red/terminal

# Port the terminal's colored text and its input queue

Fill in the bodies in `red/terminal/sgr.blood` and `red/terminal/input.blood`. The signatures, their comments and the tests are final. Private helpers and private fields are yours to change.

The Rust is at the end of this file, because `rust/red` is still at an older commit without terminals. Work from it, and from nothing else in `rust/`.

- **`sgr.blood`:** keep the order of the Rust and its odd cases, such as numbers that don't fit, `38` without a color, or an empty colorspace. Rust's `char::is_control` also covers U+007F to U+009F. A number such as `+5` parses in Rust, and `-5` or an empty text doesn't. `palette` always has 256 colors. A transcript can have 100,000 lines, so plain text must not be copied character by character unless it holds a control character, and nothing may be quadratic.
- **`input.blood`:** Rust red blocks a thread in `write_all`. Here the caller writes what `next_piece` returns, and tells with `wrote` how much the system took. The comments say what each function has to do. Somebody can type into a program that never reads, so the queue may hold millions of small chunks: no operation may be linear in their number, except `clear`.

Improvements: none.

If a test looks wrong, or the Rust does something you think is a mistake, port it as it is and say so in your reply.

## Sources (the rule of this project, for you too)

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.

## src/embedded_terminal/sgr.rs

```rust
//! Turns Ghostty's VT-formatted text into plain text plus style ranges.
//!
//! Only SGR changes the result. Other escape sequences are dropped, so a transcript
//! never contains control characters a program chose.

use std::ops::Range;

use crate::{color::Color, theme::Style};

/// Attributes that resolve to a Red style once the cell's colors are known.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Attributes {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub faint: bool,
    pub inverse: bool,
    pub invisible: bool,
}

impl Attributes {
    /// `default` supplies the colors behind an inverted, faint or hidden cell.
    pub fn resolve(&self, default: (Color, Color)) -> Style {
        let (mut fg, mut bg) = (self.fg, self.bg);
        if self.inverse {
            (fg, bg) = (Some(bg.unwrap_or(default.1)), Some(fg.unwrap_or(default.0)));
        }
        if self.faint {
            fg = Some(midpoint(fg.unwrap_or(default.0), bg.unwrap_or(default.1)));
        }
        if self.invisible {
            fg = Some(bg.unwrap_or(default.1));
        }
        Style {
            fg,
            bg,
            bold: self.bold,
            italic: self.italic,
            underline: self.underline,
        }
    }
}

fn midpoint(a: Color, b: Color) -> Color {
    let channels = |color| match color {
        Color::Rgb { r, g, b } | Color::Rgba { r, g, b, .. } => [r, g, b],
    };
    let ([ar, ag, ab], [br, bg, bb]) = (channels(a), channels(b));
    Color::Rgb {
        r: ar.midpoint(br),
        g: ag.midpoint(bg),
        b: ab.midpoint(bb),
    }
}

/// `palette` resolves indexed colors. Unstyled text gets no span.
#[cfg_attr(not(feature = "terminal"), allow(dead_code))]
pub(super) fn parse(
    input: &str,
    default: (Color, Color),
    palette: impl Fn(u8) -> Color,
) -> (String, Vec<(Range<usize>, Style)>) {
    let mut text = String::with_capacity(input.len());
    let mut spans: Vec<(Range<usize>, Style)> = Vec::new();
    let mut attributes = Attributes::default();
    let mut rest = input;
    while !rest.is_empty() {
        let plain = rest.find('\x1b').unwrap_or(rest.len());
        let start = text.len();
        text.extend(
            rest[..plain]
                .chars()
                .filter(|c| *c == '\n' || !c.is_control()),
        );
        if text.len() > start && attributes != Attributes::default() {
            let style = attributes.resolve(default);
            match spans.last_mut() {
                Some((range, last)) if range.end == start && *last == style => {
                    range.end = text.len();
                }
                _ => spans.push((start..text.len(), style)),
            }
        }
        rest = &rest[plain..];
        if rest.is_empty() {
            break;
        }
        let (length, sgr) = escape_sequence(rest);
        if let Some(parameters) = sgr {
            apply(&mut attributes, parameters, &palette);
        }
        rest = &rest[length..];
    }
    (text, spans)
}

/// Length of the escape sequence at the start of `input`, and its SGR parameters.
fn escape_sequence(input: &str) -> (usize, Option<&str>) {
    let bytes = input.as_bytes();
    match bytes.get(1) {
        Some(b'[') => {
            let Some(end) = bytes[2..].iter().position(|b| (0x40..=0x7e).contains(b)) else {
                return (input.len(), None);
            };
            let parameters = &input[2..2 + end];
            (3 + end, (bytes[2 + end] == b'm').then_some(parameters))
        }
        // Strings (OSC, DCS, APC, PM, SOS) run to BEL or ST.
        Some(b']' | b'P' | b'_' | b'^' | b'X') => {
            let bell = input.find('\x07').map(|at| at + 1);
            let st = input[2..].find("\x1b\\").map(|at| at + 4);
            (
                [bell, st]
                    .into_iter()
                    .flatten()
                    .min()
                    .unwrap_or(input.len()),
                None,
            )
        }
        // Intermediate bytes, as in the charset selection `ESC ( B`, then a final one.
        Some(0x20..=0x2f) => {
            let end = bytes[2..].iter().position(|b| !(0x20..=0x2f).contains(b));
            match end {
                Some(end) if bytes[2 + end].is_ascii() => (3 + end, None),
                Some(end) => (2 + end, None),
                None => (input.len(), None),
            }
        }
        Some(byte) if byte.is_ascii() => (2, None),
        _ => (1, None),
    }
}

fn apply(attributes: &mut Attributes, parameters: &str, palette: &impl Fn(u8) -> Color) {
    let mut groups = parameters.split(';');
    while let Some(group) = groups.next() {
        let mut parts = group.split(':');
        let code = parts.next().unwrap_or_default();
        let value: u16 = if code.is_empty() {
            0
        } else {
            code.parse().unwrap_or(u16::MAX)
        };
        match value {
            0 => *attributes = Attributes::default(),
            1 => attributes.bold = true,
            2 => attributes.faint = true,
            3 => attributes.italic = true,
            4 => attributes.underline = parts.next() != Some("0"),
            7 => attributes.inverse = true,
            8 => attributes.invisible = true,
            21 => attributes.underline = true,
            22 => (attributes.bold, attributes.faint) = (false, false),
            23 => attributes.italic = false,
            24 => attributes.underline = false,
            27 => attributes.inverse = false,
            28 => attributes.invisible = false,
            30..=37 => attributes.fg = Some(palette((value - 30) as u8)),
            40..=47 => attributes.bg = Some(palette((value - 40) as u8)),
            90..=97 => attributes.fg = Some(palette((value - 82) as u8)),
            100..=107 => attributes.bg = Some(palette((value - 92) as u8)),
            39 => attributes.fg = None,
            49 => attributes.bg = None,
            38 | 48 | 58 => {
                let inline: Vec<&str> = parts.collect();
                let color = if inline.is_empty() {
                    extended_color(&mut groups, palette)
                } else {
                    // `38:2::r:g:b` carries an empty colorspace before the channels.
                    let skip = usize::from(inline[0] == "2" && inline.len() > 4);
                    let mut values = inline
                        .iter()
                        .enumerate()
                        .filter_map(|(at, value)| (skip == 0 || at != 1).then_some(*value));
                    extended_color(&mut values, palette)
                };
                match value {
                    38 => attributes.fg = color.or(attributes.fg),
                    48 => attributes.bg = color.or(attributes.bg),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn extended_color<'a>(
    values: &mut impl Iterator<Item = &'a str>,
    palette: &impl Fn(u8) -> Color,
) -> Option<Color> {
    match values.next()? {
        "5" => values.next()?.parse().ok().map(palette),
        "2" => {
            let mut channel = || values.next()?.parse().ok();
            Some(Color::Rgb {
                r: channel()?,
                g: channel()?,
                b: channel()?,
            })
        }
        _ => None,
    }
}
```

## src/embedded_terminal/input.rs

```rust
//! What waits to reach a program, which may never read it.

use std::{
    collections::VecDeque,
    io::Write,
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

/// Bytes written at a time, and so the most that still arrives after [`Input::clear`].
const PIECE: usize = 512;
/// A write that takes this long waits for the program to read.
const STUCK: Duration = Duration::from_millis(50);

#[derive(Default)]
struct Queue {
    chunks: VecDeque<Vec<u8>>,
    waiting: usize,
    /// Set while a piece is being written.
    writing: Option<Instant>,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    queue: Mutex<Queue>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The editor's end. The writer stops once this is dropped and the queue is empty.
pub(super) struct Input(Arc<Shared>);

/// The end that a thread of its own writes from, because a write can block.
pub(super) struct Writer(Arc<Shared>);

impl Input {
    pub(super) fn new() -> (Self, Writer) {
        let shared = Arc::new(Shared::default());
        (Self(shared.clone()), Writer(shared))
    }

    /// Queues `bytes`, or drops them if they would make more than `limit` wait.
    pub(super) fn push(&self, bytes: Vec<u8>, limit: usize) {
        let mut queue = self.0.lock();
        if queue.closed || bytes.is_empty() || queue.waiting + bytes.len() > limit {
            return;
        }
        queue.waiting += bytes.len();
        queue.chunks.push_back(bytes);
        self.0.changed.notify_one();
    }

    /// Whether the program has stopped reading.
    pub(super) fn is_stuck(&self) -> bool {
        self.0
            .lock()
            .writing
            .is_some_and(|since| since.elapsed() >= STUCK)
    }

    /// Drops everything that is not being written yet.
    pub(super) fn clear(&self) {
        let mut queue = self.0.lock();
        queue.chunks.clear();
        queue.waiting = 0;
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        self.0.lock().closed = true;
        self.0.changed.notify_one();
    }
}

impl Writer {
    /// The next piece to write, or `None` when nothing will come any more.
    fn next(&self) -> Option<Vec<u8>> {
        let mut queue = self.0.lock();
        queue.writing = None;
        while queue.chunks.is_empty() {
            if queue.closed {
                return None;
            }
            queue = self
                .0
                .changed
                .wait(queue)
                .unwrap_or_else(PoisonError::into_inner);
        }
        queue.writing = Some(Instant::now());
        let chunk = queue.chunks.front_mut()?;
        let rest = chunk.split_off(chunk.len().min(PIECE));
        let piece = std::mem::replace(chunk, rest);
        if chunk.is_empty() {
            queue.chunks.pop_front();
        }
        queue.waiting -= piece.len();
        Some(piece)
    }

    pub(super) fn run(self, mut program: impl Write) {
        while let Some(piece) = self.next() {
            let written = program.write_all(&piece).and_then(|()| program.flush());
            if written.is_err() {
                self.0.lock().closed = true;
                return;
            }
        }
    }

    /// Everything queued now, in place of writing it.
    #[cfg(test)]
    pub(super) fn take(&self) -> Vec<u8> {
        let mut queue = self.0.lock();
        queue.waiting = 0;
        queue.chunks.drain(..).flatten().collect()
    }
}
```
