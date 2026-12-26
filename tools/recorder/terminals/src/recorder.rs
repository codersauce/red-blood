//! Asks the reader of colored text directly. `record-terminals` puts this into red's folder `embedded_terminal`.
use serde_json::json;

use super::sgr;
use crate::{color::Color, player::style, random::Random};

const PIECES: [&str; 62] = [
    "\x1b[0m", "\x1b[m", "\x1b[1m", "\x1b[2m", "\x1b[3m", "\x1b[4m", "\x1b[4:0m", "\x1b[4:3m", "\x1b[7m", "\x1b[8m",
    "\x1b[21m", "\x1b[22m", "\x1b[23m", "\x1b[24m", "\x1b[27m", "\x1b[28m", "\x1b[31m", "\x1b[42m", "\x1b[97m",
    "\x1b[100m", "\x1b[39m", "\x1b[49m", "\x1b[1;4;35m", "\x1b[38;5;200m", "\x1b[48;5;17m", "\x1b[38;2;1;2;3m",
    "\x1b[48;2;250;0;9m", "\x1b[38:5:99m", "\x1b[38:2:1:2:3m", "\x1b[48:2::4:5:6m", "\x1b[58;5;3m", "\x1b[58:2::1:2:3m",
    "\x1b[38;5m", "\x1b[38;5;256m", "\x1b[38;2;1;2m", "\x1b[38;9;1m", "\x1b[38m", "\x1b[99999;1m", "\x1b[-1m", "\x1b[;m",
    "\x1b[5m", "\x1b[2J", "\x1b[?25l", "\x1b]0;title\x07", "\x1b]8;;http://x\x1b\\", "\x1bPq\x1b\\", "\x1b(B", "\x1b(é",
    "\x1b7", "\x1bé", "\x1b", "\x1b[", "a", "red text", "é日", "😀", "\n", "\r\n", "\t", "\u{7}", "\u{85}", " ",
];

pub fn sgr() {
    let default = (Color::Rgb { r: 200, g: 210, b: 221 }, Color::Rgb { r: 10, g: 21, b: 30 });
    let mut random = Random(7);
    for round in 0..1500 {
        // First every piece alone, between two letters.
        let input: String = match PIECES.get(round) {
            Some(piece) => format!("a{piece}b"),
            None => (0..random.below(12) + 1).map(|_| random.pick(&PIECES)).collect(),
        };
        let (text, spans) = sgr::parse(&input, default, |index| Color::Rgb { r: index, g: 0, b: 1 });
        let spans: Vec<_> = spans.iter().map(|(range, look)| json!([range.start, range.end, style(look)])).collect();
        println!("{}", json!({"input": input, "text": text, "spans": spans}));
    }
}
