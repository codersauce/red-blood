//! What each key sends, in every mode a program can set for the keyboard.
use serde_json::{json, Value};

use crate::{keyboard, player::Player};

const MODIFIERS: [&str; 12] = ["", "S", "C", "A", "W", "H", "M", "CS", "CA", "SA", "CSA", "CSAW"];
const OTHER_LETTERS: [&str; 7] = ["é", "É", "ß", "ñ", "日", "😀", "\u{301}"];
/// The most telling modes. `ESC [ > n u` sets the flags of the Kitty protocol.
const MODES: [&str; 14] = [
    "", "\x1b[?1h", "\x1b=", "\x1b[?1h\x1b=", "\x1b[?67h", "\x1b[?1036l", "\x1b[?1039h", "\x1b[>4;1m", "\x1b[>4;2m",
    "\x1b[>1u", "\x1b[>3u", "\x1b[>5u", "\x1b[>8u", "\x1b[>31u",
];

fn names() -> Vec<String> {
    let plain = (' '..='~').map(String::from);
    let others = OTHER_LETTERS.iter().map(|letter| letter.to_string());
    let named = keyboard::NAMED.iter().map(|(name, _)| name.to_string());
    plain.chain(others).chain(named).chain((0..=26).map(|number| format!("F{number}"))).collect()
}

pub fn record() {
    for modes in MODES {
        for kind in ["press", "repeat", "release"] {
            // Only the Kitty protocol tells the kinds apart.
            if kind != "press" && !modes.is_empty() && !modes.ends_with('u') {
                continue;
            }
            println!("{}", json!({"modes": modes, "kind": kind, "keys": answers(modes, kind)}));
        }
    }
}

/// Keys that send nothing are listed too, with an empty text.
fn answers(modes: &str, kind: &str) -> Value {
    let mut player = Player::new(&json!({"cols": 20, "rows": 4, "history": 0}));
    player.step(&json!(["attach"]));
    player.step(&json!(["read_only", false]));
    player.step(&json!(["write", modes]));
    let mut all = Vec::new();
    for name in names() {
        for modifiers in MODIFIERS {
            let then = player.step(&json!(["key", modifiers, name, kind]));
            let sent = then.get("program").map_or("", |sent| sent[0][1].as_str().expect("input"));
            all.push(json!([modifiers, name, sent]));
        }
    }
    Value::Array(all)
}
