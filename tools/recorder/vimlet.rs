//! Records what vimlet does with a list of key sequences: every step it asks the host for, and the state after
//! every key. `setup` copies this file into vimlet's examples, because it uses the host from there.
//!
//!     tools/recorder/record-vimlet                                          makes the recordings
//!     tools/recorder/time-vimlet                                            times all keys
//!
//! It ends itself when it has allocated too much or one sequence takes too long, because a random sequence once
//! used up the whole computer's memory.
#![allow(unexpected_cfgs)] // `speed`, from time-vimlet
mod limits;
mod support;

use serde::{Deserialize, Serialize};
use std::io::{self, BufRead};
use support::StringHost;
use vimlet::{
    BindingContext, ByteOffset, EditingState, HostOperation, HostOutcome, HostResult, Input, Key,
    OperationKind, Operator, Register, Replacement, ResolvedRange, Selection, Session, Shape, Step,
    TargetRequest, TextRange, TextSource, Transaction,
};

/// A macro that calls itself can go on for 100,000 keys. Sequences that pass one of these limits stop there, and
/// `record-vimlet` drops them. The limits on memory and time are in `limits.rs`.
const MOST_STEPS: usize = 300;
const MOST_TEXT: usize = 3_000;
const TOO_LONG: &str = "stopped: too long";

#[derive(Deserialize)]
struct Case {
    name: String,
    text: String,
    #[serde(default)]
    cursor: usize,
    keys: String,
}

#[derive(Serialize)]
struct Recording {
    name: String,
    text: String,
    cursor: usize,
    after: Vec<After>,
    /// Every register at the end.
    registers: Vec<String>,
}

/// What one key did. `text` is only there when the key changed it.
#[derive(Serialize)]
struct After {
    key: String,
    steps: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    state: String,
}

fn main() {
    let cases: Vec<Case> = io::stdin()
        .lock()
        .lines()
        .map(|line| serde_json::from_str(&line.unwrap()).unwrap())
        .collect();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "speed") {
        return speed(&cases, args[1].parse().unwrap());
    }
    assert!(!cfg!(speed), "this build has no memory limit, so it only times known sequences");
    limits::watch_time();
    for case in cases {
        limits::next_sequence();
        if args.first().is_some_and(|arg| arg == "misbehave") {
            limits::misbehave(&case.name);
        }
        println!("{}", serde_json::to_string(&record(case)).unwrap());
    }
}

fn record(case: Case) -> Recording {
    let mut host = StringHost::new(&case.text);
    host.cursor = ByteOffset(case.cursor);
    let mut session = Session::new();
    let mut state = EditingState::default();
    let mut after = Vec::new();
    for key in parse_keys(&case.keys) {
        let before = host.text.clone();
        let steps = press(&mut host, &mut session, &mut state, key.clone());
        let stopped = steps.last().is_some_and(|step| step == TOO_LONG);
        after.push(After {
            key: show_key(&key),
            steps,
            text: (host.text != before).then(|| host.text.clone()),
            state: show_state(&host, &session, &state),
        });
        if stopped {
            break;
        }
    }
    let mut registers: Vec<String> = session
        .registers()
        .iter()
        .map(|(name, register)| format!("{name} {}", show_register(register)))
        .collect();
    registers.sort();
    Recording {
        name: case.name,
        text: case.text,
        cursor: case.cursor,
        after,
        registers,
    }
}

/// The same loop as `StringHost::drive`, with a note of every step.
fn press(
    host: &mut StringHost,
    session: &mut Session,
    state: &mut EditingState,
    key: Key,
) -> Vec<String> {
    let mut steps = Vec::new();
    let mut step = session.handle(state, Input::key(key), host.view());
    loop {
        steps.push(show_step(&step));
        if steps.len() > MOST_STEPS || host.text.len() > MOST_TEXT {
            steps.push(TOO_LONG.into());
            return steps;
        }
        step = match step {
            Step::HostOperation(operation) => {
                let result = execute(host, operation);
                session.resume(state, result, host.view())
            }
            Step::Replay(input) => session.handle(state, input, host.view()),
            Step::Consumed | Step::AwaitingInput if session.is_playing() => {
                session.next_macro_input(state, host.version)
            }
            _ => return steps,
        };
    }
}

/// Searches, marks and indenting are the host's job, and `StringHost` turns them down. These answers are as simple
/// as possible, but let vimlet go on: a search looks for "o", mark a is the start of the text, and the operators
/// add or remove one character per line.
fn execute(host: &mut StringHost, mut operation: HostOperation) -> HostResult {
    let outcome = match &operation.kind {
        OperationKind::Resolve {
            request: TargetRequest::Search { backward, repeat },
            count,
        } => search(host, *backward, *count).map(|range| {
            if *repeat {
                HostOutcome::Target(range)
            } else {
                HostOutcome::RememberedTarget {
                    range,
                    replay: TargetRequest::Search {
                        backward: *backward,
                        repeat: true,
                    },
                }
            }
        }),
        OperationKind::Resolve {
            request: TargetRequest::Mark { name: 'a', linewise },
            ..
        } => Some(HostOutcome::Target(if *linewise {
            ResolvedRange {
                ranges: vec![TextRange::new(0, host.text.line_end(host.cursor.0))],
                shape: Shape::Line,
            }
        } else {
            ResolvedRange::character(0, host.cursor.0)
        })),
        OperationKind::Transform {
            operator: operator @ (Operator::Indent | Operator::Outdent | Operator::Comment),
            range,
            ..
        } => {
            operation.kind = transform(host, *operator, range);
            return host.execute(operation);
        }
        _ => return host.execute(operation),
    };
    HostResult {
        operation: operation.id,
        before: host.version,
        after: host.version,
        cursor: host.cursor,
        selection: host.selection,
        outcome: outcome.unwrap_or(HostOutcome::Rejected),
    }
}

/// From the cursor to the next "o", or from the previous one to the cursor.
fn search(host: &StringHost, backward: bool, count: usize) -> Option<ResolvedRange> {
    let cursor = host.cursor.0;
    let mut found = host.text.match_indices('o').map(|(at, _)| at);
    if backward {
        let before: Vec<usize> = found.take_while(|at| *at < cursor).collect();
        let at = before.len().checked_sub(count)?;
        Some(ResolvedRange::character(before[at], cursor))
    } else {
        let at = found.by_ref().filter(|at| *at > cursor).nth(count - 1)?;
        Some(ResolvedRange::character(cursor, at))
    }
}

fn transform(host: &StringHost, operator: Operator, range: &ResolvedRange) -> OperationKind {
    let first = host.text.line_start(range.ranges[0].start.0);
    let end = range.ranges[range.ranges.len() - 1].end.0;
    let mut replacements = Vec::new();
    let mut line = first;
    loop {
        let empty = line == host.text.line_end(line);
        let indented = host.text[line..].starts_with([' ', '\t']);
        match operator {
            Operator::Outdent if indented => replacements.push((line, line + 1, "")),
            Operator::Indent if !empty => replacements.push((line, line, "\t")),
            Operator::Comment => replacements.push((line, line, "#")),
            _ => {}
        }
        let next = host.text.next_line(line); // also right after "\r\n"
        if next <= line || next >= end {
            break;
        }
        line = next;
    }
    OperationKind::Edit {
        replacements: replacements
            .into_iter()
            .map(|(start, end, text)| Replacement {
                range: TextRange::new(start, end),
                text: text.into(),
            })
            .collect(),
        cursor: ByteOffset(first),
        selection: None,
        transaction: Transaction::Atomic,
    }
}

fn show_step(step: &Step) -> String {
    match step {
        Step::Consumed => "consumed".into(),
        Step::AwaitingInput => "awaiting input".into(),
        Step::Unhandled => "unhandled".into(),
        Step::HostOperation(operation) => show_operation(operation),
        Step::Replay(input) => format!("replay {}", show_key(&input.key)),
        Step::Error(error) => format!("error: {error}"),
    }
}

fn show_operation(operation: &HostOperation) -> String {
    match &operation.kind {
        OperationKind::Edit {
            replacements,
            cursor,
            selection,
            transaction,
        } => {
            let changes: Vec<String> = replacements
                .iter()
                .map(|r| format!("{}..{} {}", r.range.start.0, r.range.end.0, quote(&r.text)))
                .collect();
            format!(
                "edit [{}] cursor {} selection {} {transaction:?}",
                changes.join(", "),
                cursor.0,
                show_selection(*selection)
            )
        }
        OperationKind::Move { cursor, selection } => {
            format!("move {} selection {}", cursor.0, show_selection(*selection))
        }
        OperationKind::Resolve { request, count } => {
            format!("resolve {} count {count}", show_request(*request))
        }
        OperationKind::History { command, count } => format!("{command:?} count {count}"),
        OperationKind::Transform {
            operator,
            range,
            count,
        } => {
            let ranges: Vec<String> = range
                .ranges
                .iter()
                .map(|r| format!("{}..{}", r.start.0, r.end.0))
                .collect();
            let shape = show_shape(range.shape);
            format!("{operator:?} [{}] {shape} count {count}", ranges.join(", "))
        }
        OperationKind::Host { command, count } => format!("host {} count {count}", command.id),
    }
}

fn show_request(request: TargetRequest) -> String {
    match request {
        TargetRequest::Search { backward, repeat } => format!(
            "search {}{}",
            if backward { "backward" } else { "forward" },
            if repeat { " again" } else { "" }
        ),
        TargetRequest::Mark { name, linewise } => {
            format!("mark {}{name}", if linewise { "line " } else { "" })
        }
        TargetRequest::Block { selection } => show_selection(Some(selection)),
        TargetRequest::Geometry { id } => format!("geometry {id}"),
        TargetRequest::Syntax { id } => format!("syntax {id}"),
    }
}

/// Everything a host can ask about: mode, what kind of key comes next, cursor, selection, finished undo groups and
/// the unnamed register. What follows only shows up when it applies.
fn show_state(host: &StringHost, session: &Session, state: &EditingState) -> String {
    let mut shown = format!(
        "{:?}/{:?} cursor {} selection {} undo {} register {}",
        state.mode(),
        state.binding_context(),
        host.cursor.0,
        show_selection(host.selection),
        host.undo_groups,
        session.registers().get('"').map_or("none".into(), show_register),
    );
    let notes = [
        (state.has_pending_input(), "pending".into()),
        (state.owns_escape(), "escape".into()),
        (state.has_motion_count(), "counted".into()),
        (state.awaiting_macro_register(), "names a macro".into()),
        (session.has_last_change(), "can repeat".into()),
        (session.is_playing(), "playing".into()),
        note("prefix", state.target_prefix()),
        note("recording", session.recording()),
        note("waits for", state.pending_character_motion().map(|kind| format!("{kind:?}"))),
        note(
            "last find",
            state.last_character_motion().map(|(kind, c)| format!("{kind:?} {c}")),
        ),
    ];
    for (applies, text) in notes {
        if applies {
            shown += ", ";
            shown += &text;
        }
    }
    assert!(state.binding_context() != BindingContext::AwaitingHost);
    shown
}

fn note(name: &str, value: Option<impl std::fmt::Display>) -> (bool, String) {
    let text = value.as_ref().map(|value| format!("{name} {value}"));
    (text.is_some(), text.unwrap_or_default())
}

fn show_register(register: &Register) -> String {
    format!("{} {}", show_shape(register.shape()), quote(register.text()))
}

fn show_selection(selection: Option<Selection>) -> String {
    selection.map_or("none".into(), |s| {
        format!("{}..{} {}", s.anchor.0, s.cursor.0, show_shape(s.shape))
    })
}

fn show_shape(shape: Shape) -> String {
    match shape {
        Shape::Character => "character".into(),
        Shape::Line => "line".into(),
        Shape::Block { width } => format!("block {width}"),
    }
}

const NAMED_KEYS: [(&str, Key); 13] = [
    ("<Esc>", Key::Escape),
    ("<CR>", Key::Enter),
    ("<BS>", Key::Backspace),
    ("<Del>", Key::Delete),
    ("<Tab>", Key::Tab),
    ("<Left>", Key::Left),
    ("<Right>", Key::Right),
    ("<Up>", Key::Up),
    ("<Down>", Key::Down),
    ("<Home>", Key::Home),
    ("<End>", Key::End),
    ("<C-r>", Key::Ctrl('r')),
    ("<C-v>", Key::Ctrl('v')),
];

/// Splits "cwhello<Esc>w." into keys. A `<` that starts no known name is an ordinary character.
fn parse_keys(mut keys: &str) -> Vec<Key> {
    let mut result = Vec::new();
    while let Some(c) = keys.chars().next() {
        let named = NAMED_KEYS.iter().find(|(name, _)| keys.starts_with(name));
        let (length, key) = named.map_or((c.len_utf8(), Key::Char(c)), |(name, key)| {
            (name.len(), key.clone())
        });
        result.push(key);
        keys = &keys[length..];
    }
    result
}

fn show_key(key: &Key) -> String {
    let named = NAMED_KEYS.iter().find(|(_, named)| named == key);
    match (named, key) {
        (Some((name, _)), _) => name.to_string(),
        (None, Key::Char(c)) => c.to_string(),
        (None, other) => panic!("no name for {other:?}"),
    }
}

/// Text as a JSON string, so line breaks and quotes stay readable.
fn quote(text: &str) -> String {
    serde_json::to_string(text).unwrap()
}

fn speed(cases: &[Case], rounds: usize) {
    let sequences: Vec<(&Case, Vec<Key>)> = cases
        .iter()
        .map(|case| (case, parse_keys(&case.keys)))
        .collect();
    let keys: usize = sequences.iter().map(|(_, keys)| keys.len()).sum();
    let mut best = f64::MAX;
    let mut length = 0;
    for _ in 0..5 {
        let start = std::time::Instant::now();
        for _ in 0..rounds {
            for (case, keys) in &sequences {
                let mut host = StringHost::new(&case.text);
                host.cursor = ByteOffset(case.cursor);
                let mut session = Session::new();
                let mut state = EditingState::default();
                for key in keys {
                    let step = session.handle(&mut state, Input::key(key.clone()), host.view());
                    host.drive(&mut session, &mut state, step);
                }
                length += host.text.len();
            }
        }
        best = best.min(start.elapsed().as_secs_f64());
    }
    let each = best * 1e9 / (rounds * keys) as f64;
    println!("{keys} keys, {each:.0} ns each (best of 5 runs, {length} bytes seen)");
}
