//! Records what vimlet's parts answer on their own, so that each part can be ported and checked before the engine
//! works as a whole. `setup` copies this file into vimlet's examples. `record-vimlet` runs it.
//! Usage: parts FOLDER
#[path = "record/limits.rs"]
#[allow(dead_code)]
mod limits;

use std::fmt::{Debug, Write};
use std::path::PathBuf;

use serde_json::{json, Value};
use vimlet::engine::parser::{parse, Parsed};
use vimlet::{
    ByteOffset, Capabilities, CharacterMotion, EditingState, Key, Mode, Motion, MotionResolver, Operator, Register,
    Registers, ResolvedRange, Selection, Shape, TextObjectKind, TextObjectScope, TextRange, TextSource, WordClass,
    Target, WordDestination, DEFAULT_GEOMETRY, DocumentVersion, DocumentView,
};

const TEXTS: [&str; 16] = [
    "",
    "o",
    "\n",
    "\n\n\n",
    "one two three\nfour five\n\nsix seven\n",
    "fn main() {\n    let x = foo(bar[1], \"a b\");\n\tprintln!(\"{x}\");\n}\n",
    "éa\u{301}ne zwölf 世界 👨‍👩‍👧 x\u{ad}y\ttab\n  世 🇧🇷🇦🇷 किa\n",
    "Hello world. This is it!  Next?\n\nNew one here.\nStill it. (\"Yes.\")  No.\n\n\nLast.",
    "a_b-c.d foo::bar 'q\\'t' `t` (a (b) c) {d} [e] <f>",
    "aaa\nbb\n\tc\nbbbb\naaa",
    "TODO  one  \n  two\t\nthree   \n\n  four",
    "one\r\ntwo two\r\nthree\r\n",
    "a\rb\u{85}c\u{2028}d e\u{a0}f\u{3000}g\n",
    "(a[b{c<d>e}f]g)(\n  x (y)\n)\n",
    "\"a\" \"b\\\"c\" 'd' \"unclosed\n\"next\" ''\n",
    "   \n\t\n  a.  B!)  \"C?\"\nd. \n   \n\ne",
];

/// Texts with spans that the cursor can't enter, such as an attachment in a message.
const OPAQUE: [(&str, &[(usize, usize)]); 3] = [
    ("a[not(a)word] (real)z", &[(1, 13)]),
    ("one [x\ny] two\nthree [z] four", &[(4, 9), (20, 23)]),
    ("[a][b] c", &[(0, 3), (3, 6)]),
];

fn main() -> std::io::Result<()> {
    limits::watch_time();
    let folder = PathBuf::from(std::env::args().nth(1).expect("a folder"));
    let views: Vec<(&str, Vec<TextRange>)> = TEXTS
        .iter()
        .map(|text| (*text, Vec::new()))
        .chain(OPAQUE.iter().map(|(text, spans)| (*text, spans.iter().map(|s| TextRange::new(s.0, s.1)).collect())))
        .collect();
    let files = [
        ("text.jsonl", lines(TEXTS.iter().map(|text| text_answers(text)))),
        ("graphemes.jsonl", lines((0..3000).map(grapheme_answers))),
        ("motions.jsonl", lines(views.iter().map(|(text, opaque)| motion_answers(text, opaque)))),
        ("operators.jsonl", lines(views.iter().map(|(text, opaque)| operator_answers(text, opaque)))),
        ("objects.jsonl", lines(views.iter().map(|(text, opaque)| object_answers(text, opaque)))),
        ("sentences.jsonl", lines((0..300).map(sentence_answers))),
        ("blocks.jsonl", lines(views.iter().map(|(text, opaque)| block_answers(text, opaque)))),
        ("registers.jsonl", lines((0..60).map(register_answers))),
        ("parser.jsonl", lines((0..400).map(parser_answers))),
    ];
    for (name, content) in files {
        std::fs::write(folder.join(name), content)?;
    }
    Ok(())
}

fn lines(values: impl Iterator<Item = Value>) -> String {
    values.inspect(|_| limits::next_sequence()).map(|value| value.to_string() + "\n").collect()
}

/// Every place the cursor can be.
fn positions(text: &str, opaque: &[TextRange]) -> Vec<usize> {
    let mut all = vec![0];
    while *all.last().unwrap() < text.len() {
        all.push((&text).next_grapheme(*all.last().unwrap()));
    }
    all.retain(|p| !opaque.iter().any(|span| span.start.0 < *p && *p < span.end.0));
    all
}

/// The answers to one question for each position in `at`, such as `3, None, Some 5`.
fn per_position<T: Debug>(at: &[usize], ask: impl Fn(usize) -> T) -> Value {
    json!(at.iter().map(|p| words(&ask(*p))).collect::<Vec<_>>().join(", "))
}

/// A text in many small pieces, as a big buffer would hand it out.
struct Chunks<'a>(&'a str);

impl TextSource for Chunks<'_> {
    fn len_bytes(&self) -> usize {
        self.0.len()
    }

    /// One character at a time.
    fn chunk_at(&self, byte: usize) -> (&str, usize) {
        let mut start = byte.min(self.0.len().saturating_sub(1));
        while !self.0.is_char_boundary(start) {
            start -= 1;
        }
        let end = start + self.0[start..].chars().next().map_or(0, char::len_utf8);
        (&self.0[start..end], start)
    }
}

fn text_answers(text: &str) -> Value {
    let whole = source_answers(text, &text);
    assert_eq!(whole, source_answers(text, &Chunks(text)), "in chunks");
    whole
}

fn source_answers(text: &str, source: &dyn TextSource) -> Value {
    let bytes: Vec<usize> = (0..=text.len()).collect();
    let characters: Vec<usize> = bytes.iter().copied().filter(|p| text.is_char_boundary(*p)).collect();
    let scalars: Vec<usize> = (0..characters.len()).collect();
    let line_numbers: Vec<usize> = (0..=text.matches('\n').count() + 2).collect();
    json!({
        "text": text,
        "bytes": {
            "byte_at": per_position(&bytes, |p| source.byte_at(p)),
            "is_char_boundary": per_position(&bytes, |p| source.is_char_boundary(p)),
        },
        "characters": {
            "char_at": per_position(&characters, |p| source.char_at(p).map(|c| c as u32)),
            "next_grapheme": per_position(&characters, |p| source.next_grapheme(p)),
            "prev_grapheme": per_position(&characters, |p| source.prev_grapheme(p)),
            "line_start": per_position(&characters, |p| source.line_start(p)),
            "line_end": per_position(&characters, |p| source.line_end(p)),
            "next_line": per_position(&characters, |p| source.next_line(p)),
            "line_index": per_position(&characters, |p| source.line_index(p)),
            "byte_to_scalar": per_position(&characters, |p| source.byte_to_scalar(p)),
        },
        "scalars": { "scalar_to_byte": per_position(&scalars, |p| source.scalar_to_byte(p)) },
        "lines": { "line_offset": per_position(&line_numbers, |p| source.line_offset(p)) },
    })
}

/// Random mixtures of characters that the grapheme rules treat differently.
fn grapheme_answers(number: u64) -> Value {
    const PIECES: [&str; 40] = [
        "a", "a", " ", "\r", "\n", "\r\n", "\t", "é", "\u{301}", "\u{308}", "\u{200d}", "\u{200d}", "\u{200c}",
        "\u{fe0f}", "\u{fe0e}", "👩", "👧", "❤", "🏽", "🇧", "🇷", "🇷", "\u{e0061}", "\u{ad}", "\u{200b}",
        "क", "ष", "\u{94d}", "\u{94d}", "\u{93c}", "\u{93f}", "\u{903}", "ᄀ", "ᅡ", "ᆨ", "가", "각", "\u{600}", "\u{e33}",
        "\u{20e3}",
    ];
    let mut random = Random(number * 104729 + 11);
    let text: String = (0..2 + random.below(11)).map(|_| *random.pick(&PIECES)).collect();
    let text = text.as_str();
    let characters: Vec<usize> = (0..=text.len()).filter(|p| text.is_char_boundary(*p)).collect();
    let next = per_position(&characters, |p| (&text).next_grapheme(p));
    let previous = per_position(&characters, |p| (&text).prev_grapheme(p));
    let chunks = Chunks(text);
    assert_eq!(next, per_position(&characters, |p| chunks.next_grapheme(p)));
    assert_eq!(previous, per_position(&characters, |p| chunks.prev_grapheme(p)));
    json!({ "text": text, "next": next, "previous": previous })
}

/// Random texts full of sentence ends, blank lines and every kind of line break, some with spans the cursor can't enter.
fn sentence_answers(number: u64) -> Value {
    const PIECES: [&str; 24] = [
        "One", "two", "é世", "x", " ", " ", "  ", "\t", ". ", ".", "! ", "?", "?\" ", ".) ", ".]\n", "\n", "\n", "\n\n",
        "\n\n\n", "\n \n", "\r\n", "\r\n\r\n", "\r", "\n\r",
    ];
    let mut random = Random(number * 15485863 + 5);
    let text: String = (0..4 + random.below(16)).map(|_| *random.pick(&PIECES)).collect();
    let text = text.as_str();
    let ends = positions(text, &[]);
    let mut opaque = Vec::new();
    if number % 4 == 0 && ends.len() > 4 {
        let first = random.below(ends.len() as u64 - 3) as usize;
        let last = (first + 1 + random.below(6) as usize).min(ends.len() - 1);
        opaque.push(TextRange::new(ends[first], ends[last]));
    }
    let at = positions(text, &opaque);
    let mut answers = serde_json::Map::new();
    for count in [1, 2, 5] {
        for backward in [false, true] {
            let motion = Motion::Sentence { backward };
            let answer = per_position(&at, |p| resolver(&text, &opaque, p).resolve(motion, count).map(target));
            answers.insert(format!("{} {count}", words(&motion)), answer);
        }
        for scope in [TextObjectScope::Inner, TextObjectScope::Around] {
            let answer = per_position(&at, |p| {
                resolver(&text, &opaque, p).text_object(scope, TextObjectKind::Sentence, count).map(range)
            });
            answers.insert(format!("{} {count}", words(&scope)), answer);
        }
    }
    json!({ "text": text, "opaque": spans(&opaque), "at": at, "answers": answers })
}

fn resolver<'a>(text: &'a &'a str, opaque: &'a [TextRange], cursor: usize) -> MotionResolver<'a> {
    MotionResolver::from_view(DocumentView {
        text,
        version: DocumentVersion::default(),
        cursor: ByteOffset(cursor),
        selection: None,
        opaque,
        geometry: &DEFAULT_GEOMETRY,
    })
}

fn motions() -> Vec<Motion> {
    let mut all = vec![
        Motion::Left, Motion::Right, Motion::Up, Motion::Down, Motion::NextLineFirstNonBlank, Motion::LineStart,
        Motion::FirstNonBlank, Motion::LineEnd, Motion::FirstLine, Motion::LastLine, Motion::Percent,
        Motion::MatchDelimiter, Motion::Paragraph { backward: false }, Motion::Paragraph { backward: true },
        Motion::Sentence { backward: false }, Motion::Sentence { backward: true },
    ];
    for class in [WordClass::Word, WordClass::BigWord] {
        for destination in [
            WordDestination::NextStart, WordDestination::NextEnd, WordDestination::PreviousStart,
            WordDestination::PreviousEnd,
        ] {
            all.push(Motion::Word { destination, class });
        }
    }
    use CharacterMotion::{Find, FindBackward, Till, TillBackward};
    for kind in [Find, Till, FindBackward, TillBackward] {
        for character in ['o', 'a', '世'] {
            all.push(Motion::Character { kind, character });
            all.push(Motion::RepeatCharacter { kind, character });
        }
    }
    all
}

fn motion_answers(text: &str, opaque: &[TextRange]) -> Value {
    let at = positions(text, opaque);
    let mut answers = serde_json::Map::new();
    for motion in motions() {
        for count in [0, 1, 2, 5, 60] {
            let answer = per_position(&at, |p| resolver(&text, opaque, p).resolve(motion, count).map(target));
            answers.insert(format!("{} {count}", words(&motion)), answer);
        }
    }
    let on = |p: usize| resolver(&text, opaque, p);
    json!({
        "text": text, "opaque": spans(opaque), "at": at, "resolve": answers,
        "first_non_blank": per_position(&at, |p| on(p).first_non_blank(p)),
        "normal_cursor": per_position(&at, |p| on(p).normal_cursor(p)),
        "column": per_position(&at, |p| on(p).column(p)),
        "at_column_3": per_position(&at, |p| on(p).at_column(text.line_start_of(p), 3)),
        "expand_opaque": per_position(&at, |p| {
            let range = on(p).expand_opaque(TextRange::new(p, text.len().min(p + 1)));
            (range.start.0, range.end.0)
        }),
    })
}

/// `12 inclusive`
fn target(target: Target) -> String {
    let inclusive = if target.inclusive { " inclusive" } else { "" };
    let linewise = if target.linewise { " linewise" } else { "" };
    format!("{}{inclusive}{linewise}", target.position.0)
}

trait LineStart {
    fn line_start_of(&self, p: usize) -> usize;
}

impl LineStart for &str {
    fn line_start_of(&self, p: usize) -> usize {
        self.line_start(p)
    }
}

fn operator_answers(text: &str, opaque: &[TextRange]) -> Value {
    let at = positions(text, opaque);
    let mut answers = serde_json::Map::new();
    for operator in [Operator::Delete, Operator::Change, Operator::Yank, Operator::Indent] {
        for motion in motions() {
            for count in [0, 1, 3] {
                let answer =
                    per_position(&at, |p| resolver(&text, opaque, p).operator_range(motion, count, operator).map(range));
                answers.insert(format!("{} {count} {}", words(&operator), words(&motion)), answer);
            }
        }
    }
    let middle = ByteOffset(at[at.len() / 2]);
    json!({
        "text": text, "opaque": spans(opaque), "at": at, "operator_range": answers, "middle": middle.0,
        "exclusive_range": per_position(&at, |p| resolver(&text, opaque, p).exclusive_range(middle).map(range)),
        "lines": per_position(&at, |p| range(resolver(&text, opaque, p).lines(p, middle.0))),
    })
}

fn object_answers(text: &str, opaque: &[TextRange]) -> Value {
    let at = positions(text, opaque);
    let mut answers = serde_json::Map::new();
    for key in "wWsp([{<\"'`".chars() {
        let kind = TextObjectKind::from_key(key).unwrap();
        for scope in [TextObjectScope::Inner, TextObjectScope::Around] {
            for count in [0, 1, 2, 4] {
                let answer =
                    per_position(&at, |p| resolver(&text, opaque, p).text_object(scope, kind, count).map(range));
                answers.insert(format!("{} {key} {count}", words(&scope)), answer);
            }
        }
    }
    json!({ "text": text, "opaque": spans(opaque), "at": at, "text_object": answers })
}

/// Rectangles from every position to a few others.
fn block_answers(text: &str, opaque: &[TextRange]) -> Value {
    let at = positions(text, opaque);
    let others: Vec<usize> = at.iter().copied().step_by(at.len().div_ceil(6)).collect();
    let mut columns = serde_json::Map::new();
    let mut ranges = serde_json::Map::new();
    for other in others {
        let selection = |p| Selection { anchor: ByteOffset(p), cursor: ByteOffset(other), shape: Shape::Character };
        let to = other.to_string();
        columns.insert(to.clone(), per_position(&at, |p| {
            let columns = resolver(&text, opaque, p).block_columns(selection(p));
            (columns.start, columns.end)
        }));
        ranges.insert(to, per_position(&at, |p| range(resolver(&text, opaque, p).block_range(selection(p)))));
    }
    json!({ "text": text, "opaque": spans(opaque), "at": at, "block_columns": columns, "block_range": ranges })
}

fn spans(opaque: &[TextRange]) -> Vec<(usize, usize)> {
    opaque.iter().map(|span| (span.start.0, span.end.0)).collect()
}

/// `Line 0 10 12 20`: the shape and the ends of every range.
fn range(resolved: ResolvedRange) -> String {
    let mut text = words(&resolved.shape);
    for part in resolved.ranges {
        write!(text, " {} {}", part.start.0, part.end.0).unwrap();
    }
    text
}

/// Random writes, with every register after each one.
fn register_answers(number: u64) -> Value {
    let mut random = Random(number + 1);
    let mut registers = Registers::default();
    let mut steps = Vec::new();
    for _ in 0..10 {
        let text = *random.pick(&["one", "two words", "line\n", "é世\t", "", "a\rb\u{1b}\u{8}\u{1}"]);
        let shape = *random.pick(&[Shape::Character, Shape::Character, Shape::Line, Shape::Block { width: 3 }]);
        let keys = random.keys(3);
        let recorded = random.below(4) == 0;
        let value = if recorded { Register::from_keys(keys.clone()) } else { Register::from_text(text, shape) };
        let content = if recorded {
            json!({ "keys": keys.iter().map(key_name).collect::<Vec<_>>() })
        } else {
            json!({ "text": text, "shape": words(&shape) })
        };
        let mut name = ' ';
        let mut stored = true;
        let call = match random.below(5) {
            0 => {
                registers.yank(value);
                "yank"
            }
            1 => {
                registers.delete(value, false);
                "delete"
            }
            2 => {
                registers.delete(value, true);
                "delete numbered"
            }
            _ => {
                name = *random.pick(&['a', 'A', 'b', 'B', '"', '-', '+', '*', '0', '5', '!', 'é']);
                stored = registers.set(name, value);
                "set"
            }
        };
        let all: Vec<Value> = registers.iter().map(|(name, register)| register_state(name, register)).collect();
        let unnamed = registers.get('"').map(|register| register.text().to_string());
        steps.push(json!({
            "call": call, "name": name, "stored": stored, "value": content, "registers": all, "unnamed": unnamed,
            "revision": registers.unnamed_revision(), "upper": registers.get('A').map(|r| r.text().to_string()),
        }));
    }
    json!({ "name": format!("registers {number}"), "steps": steps })
}

fn register_state(name: char, register: &Register) -> Value {
    json!({
        "name": name, "text": register.text(), "shape": words(&register.shape()),
        "keys": register.playback().iter().map(key_name).collect::<Vec<_>>(),
    })
}

/// Random keys in Normal and Visual mode, each parsed without running the command.
fn parser_answers(number: u64) -> Value {
    let mut random = Random(number * 7919 + 3);
    let mode = [Mode::Normal, Mode::Normal, Mode::Visual, Mode::VisualLine, Mode::VisualBlock][number as usize % 5];
    let mut state = EditingState::new(mode, Capabilities::default());
    let mut steps = Vec::new();
    for _ in 0..40 {
        let key = random.key();
        let parsed = parse(&mut state, &key);
        steps.push(json!({
            "key": key_name(&key), "parsed": show_parsed(&parsed), "context": words(&state.binding_context()),
            "pending": state.has_pending_input(), "prefix": state.target_prefix(),
            "motion_count": state.has_motion_count(), "last": state.last_character_motion().map(|last| words(&last)),
        }));
    }
    json!({ "name": format!("parser {number}"), "mode": words(&mode), "steps": steps })
}

fn show_parsed(parsed: &Parsed) -> String {
    match parsed {
        Parsed::Command(command) => words(command),
        Parsed::Pending => "Pending".into(),
        Parsed::Consumed => "Consumed".into(),
        Parsed::Unhandled => "Unhandled".into(),
        Parsed::Record(name) => format!("Record {}", *name as u32),
        Parsed::Play(name, count) => format!("Play {} {count}", *name as u32),
        Parsed::Escape => "Escape".into(),
    }
}

/// `Command { action: Move(Motion { count: 2 }) }` becomes `Command action Move Motion count 2`, and 'x' becomes 120.
/// The names are the same in Blood, so its printed values turn into the same words.
fn words(value: &impl Debug) -> String {
    let mut text = String::new();
    let shown = format!("{value:?}");
    let mut rest = shown.chars().peekable();
    while let Some(c) = rest.next() {
        if c == '\'' {
            let mut quoted: String = rest.by_ref().take_while(|c| *c != '\'').collect();
            if quoted == "\\" {
                quoted = "'".into(); // '\'' ends one quote later
                rest.next();
            } else if quoted == "\\\\" {
                quoted = "\\".into();
            }
            write!(text, "{}", quoted.chars().next().unwrap() as u32).unwrap();
        } else if c.is_alphanumeric() || c == '_' {
            text.push(c);
        } else if !text.ends_with(' ') {
            text.push(' ');
        }
    }
    text.trim().to_string()
}

/// `Char x`, `Ctrl r`, `Text two lines` or `Enter`
fn key_name(key: &Key) -> String {
    match key {
        Key::Char(c) => format!("Char {c}"),
        Key::Ctrl(c) => format!("Ctrl {c}"),
        Key::Named(name) => format!("Named {name}"),
        Key::Text(text) => format!("Text {text}"),
        other => format!("{other:?}"),
    }
}

/// Always gives the same numbers.
struct Random(u64);

impl Random {
    fn below(&mut self, most: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % most
    }

    fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len() as u64) as usize]
    }

    fn keys(&mut self, count: usize) -> Vec<Key> {
        (0..count).map(|_| self.key()).collect()
    }

    /// Mostly the keys that Vim commands start with.
    fn key(&mut self) -> Key {
        const COMMANDS: &str = "dcyggguU~<>q@'`rfFtTiaIAoOvVxXsSpPJD0123456789hjklwWbBeEG%{}()[]$^;,.nN/?mzZR\"&é世 ";
        let commands: Vec<char> = COMMANDS.chars().collect();
        match self.below(12) {
            0 => self.pick(&[
                Key::Escape, Key::Enter, Key::Backspace, Key::Delete, Key::Tab, Key::Left, Key::Right, Key::Up,
                Key::Down, Key::Home, Key::End, Key::Named("suspend".into()), Key::Text("two\nlines".into()),
            ]).clone(),
            1 => Key::Ctrl(*self.pick(&['r', 'v', 'a', 'w', 'c'])),
            _ => Key::Char(*self.pick(&commands)),
        }
    }
}
