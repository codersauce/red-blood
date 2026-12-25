//! Records which events red's modified crossterm reads from bytes, for `pkg/tty`. `setup` puts this file into a copy
//! of that crate, next to its private `Parser`. `record-tty` runs it.
use std::time::{Duration, Instant};

use super::{Parser, ESCAPE_TIMEOUT};
use crate::event::{sys::unix::parse::parse_event, Event, InternalEvent, KeyCode, KeyEvent};

/// What terminals send, and some that look like it.
const KNOWN: [&[u8]; 62] = [
    b"a", b"H", b"\r", b"\n", b"\t", b"\x7f", b"\0", b" ", "é".as_bytes(), "世".as_bytes(), "👩".as_bytes(), "É".as_bytes(),
    b"\x1b", b"\x1b\x1b", b"\x1bc", b"\x1bH", b"\x1b\r", b"\x1b\x7f", b"\x1b\x14", b"\x1bOA", b"\x1bOS", b"\x1bOx",
    b"\x1b[D", b"\x1b[Z", b"\x1b[[A", b"\x1b[[x", b"\x1b[I", b"\x1b[O", b"\x1b[P", b"\x1b[2D", b"\x1b[1;5C", b"\x1b[;1:3B",
    b"\x1b[1;1:3B", b"\x1b[3~", b"\x1b[3;2~", b"\x1b[5;1:3~", b"\x1b[27;5;13~", b"\x1b[27;3;120~", b"\x1b[27;3~",
    b"\x1b[27;3;13;1~", b"\x1b[13;2u", b"\x1b[97;5:1u", b"\x1b[57:40;4u", b"\x1b[45:95;4u", b"\x1b[57449;3:3u",
    b"\x1b[20;10R", b"\x1b[?1u", b"\x1b[?64;1;2c", b"\x1b[?997;1n", b"\x1b[?997;2n", b"\x1b[?997;3n", b"\x1b[?25$y",
    b"\x1b[M0\x60\x70", b"\x1b[<0;20;10M", b"\x1b[<0;20;10;m", b"\x1b[32;30;40;M", b"\x1b[200~on\x1b[2D\r\x1b[201~",
    b"\x1b[200~\xff\xe4\xb8\x1b[201~", b"\x1b]11;rgb:ffff/ffff/ffff\x07", b"\x1b]11;rgb:1e1e/1e1e/2e2e\x1b\\", b"\x1b]1",
    b"\xe4\xb8x",
];

/// Known since red 77c52609. They only get asked alone, because the streams draw from `KNOWN` by its length.
const FLAGS: [&[u8]; 10] = [
    b"\x1b[?u", b"\x1b[?0u", b"\x1b[?15u", b"\x1b[?31u", b"\x1b[?255u", b"\x1b[?256u", b"\x1b[?+5u", b"\x1b[?-1u", b"\x1b[?1;2u",
    b"\x1b[?xu",
];

/// Prints one JSON object per line: first what single inputs mean, then what comes out of whole streams.
pub fn record() {
    for input in single_inputs() {
        let answers: Vec<String> = [true, false].iter().map(|more| quote(&parsed(&input, *more))).collect();
        println!(r#"{{"bytes":"{}","more":{},"alone":{}}}"#, hex(&input), answers[0], answers[1]);
    }
    for number in 0..500 {
        println!("{}", stream(&mut Random(number * 49979687 + 3)));
    }
}

/// The bytes of the commands that contain numbers or choices. The others are fixed texts.
pub fn output() {
    use crate::{cursor::{MoveTo, SetCursorStyle::*}, style::*, Command};
    fn show(name: String, command: impl Command) {
        let mut bytes = String::new();
        command.write_ansi(&mut bytes).unwrap();
        println!(r#"{{"command":"{name}","bytes":"{}"}}"#, hex(bytes.as_bytes()));
    }
    for (column, row) in [(0, 0), (9, 98), (1022, 4), (65535, 65534)] {
        show(format!("move_to {column} {row}"), MoveTo(column, row));
    }
    let shapes = [
        DefaultUserShape, BlinkingBlock, SteadyBlock, BlinkingUnderScore, SteadyUnderScore, BlinkingBar, SteadyBar,
    ];
    for (number, shape) in shapes.into_iter().enumerate() {
        show(format!("set_cursor_style {number}"), shape);
    }
    for disabled in [false, true] {
        Colored::set_ansi_color_disabled(disabled);
        for (name, color) in [("reset", Color::Reset), ("rgb", Color::Rgb { r: 0, g: 9, b: 255 })] {
            show(format!("set_foreground_color {name} {disabled}"), SetForegroundColor(color));
            show(format!("set_background_color {name} {disabled}"), SetBackgroundColor(color));
        }
    }
    let attributes = [
        Attribute::Reset, Attribute::Bold, Attribute::NormalIntensity, Attribute::Italic, Attribute::NoItalic,
        Attribute::Underlined, Attribute::NoUnderline,
    ];
    for (number, attribute) in attributes.into_iter().enumerate() {
        show(format!("set_attribute {number}"), SetAttribute(attribute));
    }
}

fn single_inputs() -> Vec<Vec<u8>> {
    let mut all: Vec<Vec<u8>> = KNOWN.iter().flat_map(|known| (1..=known.len()).map(|end| known[..end].to_vec())).collect();
    all.extend(FLAGS.map(<[u8]>::to_vec));
    for byte in 0..=255u8 {
        all.extend([vec![byte], vec![0x1b, byte], vec![0x1b, b'[', byte], vec![0x1b, b'O', byte]]);
        all.push(vec![0x1b, b'[', b'M', byte, 60, 70]);
        all.push(vec![0x1b, b'[', b'M', 32, byte, 40]);
        all.extend(["M", "m"].map(|end| format!("\x1b[<{byte};20;10{end}").into_bytes()));
        all.push(format!("\x1b[{byte};30;40M").into_bytes());
        all.push(format!("\x1b[97;{byte}u").into_bytes());
    }
    for number in 0..40 {
        all.extend(["", ";5", ";2:3", ";9:2", ";"].map(|rest| format!("\x1b[{number}{rest}~").into_bytes()));
    }
    for letter in "ABCDEFGHPQRSTZabhl".chars() {
        all.extend(["1;2", "1;5:3", "1", "5", "1;300", "9;9;9"].map(|part| format!("\x1b[{part}{letter}").into_bytes()));
    }
    for code in (57340..57460).chain([0, 8, 9, 10, 13, 27, 32, 65, 127, 233, 304, 0x4e16, 0x1f469, 0xd800, 0x110000]) {
        all.extend(["", ";2", ";2:3", ";129"].map(|rest| format!("\x1b[{code}{rest}u").into_bytes()));
        all.extend([format!("\x1b[{code}:65;2u").into_bytes(), format!("\x1b[27;6;{code}~").into_bytes()]);
    }
    for odd in ["\x1b[<0;0;0M", "\x1b[0;0;0M", "\x1b[0;0R", "\x1b[70000;1R", "\x1b[<0;99999;1M", "\x1b[:;:u", "\x1b[1:2:3:4;5u"] {
        all.push(odd.into());
    }
    all
}

/// Reads and pauses in random order, and the events after each. Time is simulated.
fn stream(random: &mut Random) -> String {
    let mut bytes = Vec::new();
    for _ in 0..2 + random.below(8) {
        bytes.extend_from_slice(KNOWN[random.below(KNOWN.len())]);
    }
    let mut parser = Parser::default();
    let mut steps = Vec::new();
    while !bytes.is_empty() {
        let count = (1 + random.below(9)).min(bytes.len());
        let read: Vec<u8> = bytes.drain(..count).collect();
        let more = random.below(6) == 0;
        parser.advance(&read, more);
        steps.push(format!(r#"{{"read":"{}","more":{more},{}}}"#, hex(&read), outcome(&mut parser, 0)));
        if random.below(3) == 0 || bytes.is_empty() {
            let mut waited = 0;
            for pause in [[24, 1], [30, 1], [500, 500]][random.below(3)] {
                waited += pause;
                if limit(&parser).map_or(false, |limit| waited >= limit) {
                    parser.prefix_deadline = Some(Instant::now());
                }
                if let Some(first) = parser.next_after_timeout() {
                    parser.internal_events.push_front(first);
                }
                steps.push(format!(r#"{{"wait":{pause},{}}}"#, outcome(&mut parser, waited)));
            }
        }
    }
    format!(r#"{{"steps":[{}]}}"#, steps.join(","))
}

/// The events that are ready, and how many milliseconds the parser wants to wait at most.
fn outcome(parser: &mut Parser, waited: u64) -> String {
    let events: Vec<String> = std::iter::from_fn(|| parser.next()).map(|event| quote(&describe(&event))).collect();
    let left = limit(parser).map_or("null".into(), |limit| limit.saturating_sub(waited).to_string());
    format!(r#""events":[{}],"left":{left}"#, events.join(","))
}

/// Which of the two waiting times is running.
fn limit(parser: &Parser) -> Option<u64> {
    parser.prefix_deadline.map(|_| if parser.buffer.len() <= 2 { ESCAPE_TIMEOUT } else { Duration::from_secs(1) }.as_millis() as u64)
}

fn parsed(input: &[u8], more: bool) -> String {
    match std::panic::catch_unwind(|| parse_event(input, more)) {
        Ok(Ok(Some(event))) => describe(&event),
        Ok(Ok(None)) => "more".into(),
        Ok(Err(_)) => "no event".into(),
        Err(_) => "panics".into(),
    }
}

/// `key Char 97 2 Press 0`: the code, the modifier bits, the kind and the state bits
pub fn describe(event: &InternalEvent) -> String {
    match event {
        InternalEvent::Event(Event::Key(KeyEvent { code, modifiers, kind, state })) => {
            let code = match code {
                KeyCode::Char(c) => format!("Char {}", *c as u32),
                KeyCode::F(number) => format!("F {number}"),
                KeyCode::Media(key) => format!("Media {key:?}"),
                KeyCode::Modifier(key) => format!("Modifier {key:?}"),
                other => format!("{other:?}"),
            };
            format!("key {code} {} {kind:?} {}", modifiers.bits(), state.bits())
        }
        InternalEvent::Event(Event::Mouse(mouse)) => {
            let kind = format!("{:?}", mouse.kind).replace('(', " ").replace(')', "");
            format!("mouse {kind} {} {} {}", mouse.column, mouse.row, mouse.modifiers.bits())
        }
        InternalEvent::Event(Event::Paste(text)) => format!("paste {text}"),
        InternalEvent::Event(Event::Resize(width, height)) => format!("resize {width} {height}"),
        InternalEvent::Event(Event::FocusGained) => "focus gained".into(),
        InternalEvent::Event(Event::FocusLost) => "focus lost".into(),
        InternalEvent::Event(Event::TerminalAppearance(appearance)) => format!("appearance {appearance:?}"),
        InternalEvent::CursorPosition(column, row) => format!("cursor {column} {row}"),
        InternalEvent::KeyboardEnhancementFlags(flags) => format!("flags {}", flags.bits()),
        InternalEvent::PrimaryDeviceAttributes => "attributes".into(),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn quote(text: &str) -> String {
    let escaped: String = text
        .chars()
        .map(|c| if c < ' ' || c == '"' || c == '\\' { format!("\\u{:04x}", c as u32) } else { c.to_string() })
        .collect();
    format!("\"{escaped}\"")
}

struct Random(u64);

impl Random {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % most as u64) as usize
    }
}
