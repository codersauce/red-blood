//! Where red puts another terminal window, what it calls a terminal, and which key can be the prefix. The functions are
//! red's own, taken out of `editor/terminal_windows.rs`. The editor around them here has only what they ask for.
use std::collections::HashSet;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use serde_json::json;

use crate::random::Random;

type BufferId = usize;
type WindowId = usize;

#[derive(Clone)]
pub struct Window {
    id: WindowId,
    size: (usize, usize),
    terminal: Option<BufferId>,
}

#[derive(Default)]
struct WindowManager {
    windows: Vec<Window>,
    active: usize,
    hidden: HashSet<WindowId>,
}

impl WindowManager {
    fn window_count(&self) -> usize {
        self.windows.len()
    }

    fn window_at_index(&self, at: usize) -> Option<&Window> {
        self.windows.get(at)
    }

    fn is_presented(&self, id: WindowId) -> bool {
        !self.hidden.contains(&id)
    }

    fn active_window_id(&self) -> usize {
        self.active
    }
}

#[derive(Clone, Copy)]
struct Exit {
    keep: bool,
}

struct Session {
    read_only: bool,
}

impl Session {
    fn is_read_only(&self) -> bool {
        self.read_only
    }
}

struct TerminalPane {
    buffer_id: BufferId,
    agent: Option<()>,
    owned: bool,
    handle: String,
    session: Session,
    command: Option<String>,
    frozen: Option<()>,
    exit: Option<Exit>,
}

#[derive(Default)]
struct TerminalManager {
    panes: Vec<TerminalPane>,
}

pub enum Spot {
    Split { at: usize, beside: bool },
    Finished(usize),
}

#[derive(Default)]
struct Editor {
    window_manager: WindowManager,
    terminals: TerminalManager,
}

include!("window_parts.rs");

impl Editor {
    fn window_terminal(&self, window: &Window) -> Option<BufferId> {
        window.terminal
    }

    /// As in red, but the terminal's buffer is known by its number.
    fn terminal_window(&self, id: BufferId) -> Option<(Window, usize)> {
        std::iter::once(self.window_manager.active).chain(0..self.window_manager.window_count()).find_map(|at| {
            let window = self.window_manager.window_at_index(at)?;
            (window.terminal == Some(id)).then(|| (window.clone(), at))
        })
    }

    /// The name is the keymap's business. This only records the key.
    fn key_string_for_event(_: &Event) -> Option<String> {
        Some(String::new())
    }
}

const COMMANDS: [&str; 5] = ["cargo test", "make", "htop", "npm run dev", "sh"];

fn one_of<T: Copy>(random: &mut Random, choices: &[T]) -> T {
    choices[random.below(choices.len())]
}

fn pane(random: &mut Random, buffer_id: BufferId) -> TerminalPane {
    let chance = |random: &mut Random, of: usize| random.below(of) == 0;
    let agent = chance(random, 2).then_some(());
    TerminalPane {
        buffer_id,
        agent,
        owned: agent.is_some() && chance(random, 2),
        handle: String::new(),
        session: Session { read_only: agent.is_some() && !chance(random, 3) },
        command: (agent.is_some() || !chance(random, 3)).then(|| random.pick(&COMMANDS).to_string()),
        frozen: chance(random, 4).then_some(()),
        exit: chance(random, 2).then(|| Exit { keep: !chance(random, 4) }),
    }
}

/// A layout doesn't have to make sense as a whole: the functions look at one window after the other. Sizes are often
/// exactly at a limit, or one beside it.
pub fn spots() {
    let mut random = Random(11);
    for round in 0..3000 {
        let small = round % 2 == 1; // too small for a split, so that the other rules decide
        let panes = random.below(5);
        let count = random.below(5) + 1;
        let mut editor = Editor::default();
        editor.terminals.panes = (0..panes).map(|at| pane(&mut random, 100 + at)).collect();
        for id in 0..count {
            let (widths, heights): (&[usize], &[usize]) =
                if small { (&[20, 59, 60, 119], &[4, 13, 14, 15]) } else { (&[20, 60, 119, 120, 121, 200], &[4, 14, 15, 16, 17, 30, 60]) };
            let (width, height) = (one_of(&mut random, widths), one_of(&mut random, heights));
            let terminal = match random.below(3) {
                0 => None,
                _ if panes == 0 => None,
                _ => Some(100 + random.below(panes + 1)), // the last one has a buffer, but no pane any more
            };
            editor.window_manager.windows.push(Window { id, size: (width, height), terminal });
            if random.below(6) == 0 {
                editor.window_manager.hidden.insert(id);
            }
        }
        editor.window_manager.active = random.below(count);
        let of_agent = random.below(2) == 0;
        let command = (random.below(2) == 0).then(|| random.pick(&COMMANDS));
        let spot = match editor.terminal_spot(of_agent, command) {
            Some(Spot::Split { at, beside }) => json!({"split": at, "beside": beside}),
            Some(Spot::Finished(at)) => json!({"finished": at}),
            None => json!(null),
        };
        let windows: Vec<_> = editor.window_manager.windows.iter().map(|window| {
            let shown = editor.window_manager.is_presented(window.id);
            json!({"width": window.size.0, "height": window.size.1, "terminal": window.terminal, "shown": shown})
        }).collect();
        let panes: Vec<_> = editor.terminals.panes.iter().map(|pane| json!({
            "buffer": pane.buffer_id, "agent": pane.agent.is_some(), "owned": pane.owned,
            "read_only": pane.session.read_only, "command": pane.command, "frozen": pane.frozen.is_some(),
            "ended": pane.exit.is_some(), "keep": pane.exit.is_some_and(|exit| exit.keep),
        })).collect();
        println!("{}", json!({
            "windows": windows, "active": editor.window_manager.active, "panes": panes, "of_agent": of_agent,
            "command": command, "spot": spot, "cover": editor.terminal_to_cover(of_agent),
        }));
    }
}

const LINES: [&str; 40] = [
    "", " ", "npm start", "  npm start", "/usr/bin/top -d 1", "./run.sh", "../a/b.py x", "TOKEN=secret npm start",
    "TOKEN='a b' npm start", "TOKEN=\"a b\" OTHER=2 npm start", "TOKEN=secret", "TOKEN='open npm start", "A+=x make",
    "1A=x make", "A-B=x make", "=x make", "a=b=c make", "'my prog' x", "\"/opt/my prog/run\" x", "make;ls", "make ;ls",
    "(cd a && make)", "$SHELL -l", "a\\ b c", "`id`", "echo>x", "caf\u{e9} x", "\u{65e5}\u{672c}", "g++ x.cc", "a.out",
    "averyveryverylongprogramname --help", "A=1 $B", "A=$B make", "A='$B' make", "A=1 'x;y'", "A=1 x\u{a0}y", "a\tb",
    "\u{a0}make", "A=1\nmake", "shell",
];
const WORDS: [&str; 26] = [
    "npm", "make", "/bin/ls", "A=1", "B+=2", "1=2", "=", "'", "\"", " ", " ", " ", "  ", "\t", "\n", "\\", "$", ";",
    "&", "|", "#", "x y", "\u{e9}", "-", "_", "./",
];
const PREFIXES: [&str; 48] = [
    "Ctrl-w", "ctrl-W", "CTRL-a", " Ctrl-a ", "Alt-x", "Super-b", "Ctrl-Alt-x", "Ctrl-Ctrl-x", "Shift-a", "Meta-a", "a",
    "", " ", "-", "Ctrl--", "Ctrl-", "Alt--", "--", "Ctrl-Space", "alt-SPACE", "Space", "F1", "f12", "F24", "F25", "F0",
    "F", "Ctrl-F", "Ctrl-F5", "F+5", "F05", "F 5", "Fa", "Ctrl-\\", "Ctrl-4", "Alt-\\", "Alt-4", "Ctrl-Alt-\\", "Esc",
    "Enter", "Ctrl-Enter", "Ctrl-ab", "Ctrl-\u{e9}", "Ctrl-\u{c9}", "Ctrl-\u{130}", "\u{e9}", "Ctrl-1", "F\u{e9}",
];

pub fn names() {
    let mut random = Random(5);
    let mut lines: Vec<String> = LINES.iter().map(|line| line.to_string()).collect();
    for _ in 0..1500 {
        lines.push((0..random.below(8) + 1).map(|_| random.pick(&WORDS)).collect());
    }
    for line in lines {
        println!("{}", json!({"line": line, "word": program_word(&line)}));
    }
    for prefix in PREFIXES {
        let key = parse_prefix(prefix).map(|(_, key)| json!([format!("{:?}", key.code), key.modifiers.bits()]));
        println!("{}", json!({"prefix": prefix, "key": key}));
    }
    // Terminals open one after the other. Some have ended since, and their names are free again.
    for _ in 0..200 {
        let mut manager = TerminalManager::default();
        let mut steps = Vec::new();
        for id in 0..random.below(9) + 2 {
            if random.below(4) == 0 && !manager.panes.is_empty() {
                let at = random.below(manager.panes.len());
                steps.push(json!({"close": manager.panes.remove(at).buffer_id}));
            }
            let mut opened = pane(&mut random, id);
            let line = random.pick(&["npm start", "npm-2", "/usr/bin/top", "make;ls", "\u{65e5}", "shell", "terminal", "caf\u{e9}"]);
            opened.command = (random.below(3) > 0).then(|| line.to_string());
            let command = opened.command.clone();
            manager.panes.push(opened);
            manager.give_handle(id);
            steps.push(json!({"open": id, "command": command, "handle": manager.pane(id).map(|pane| &pane.handle)}));
        }
        println!("{}", json!({"handles": steps}));
    }
}
