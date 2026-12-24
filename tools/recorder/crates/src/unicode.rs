//! Properties of characters, one stretch per line: its first and last character, and the answer.

use crate::{list, quote, Random};
use unicode_linebreak::{break_property, linebreaks, BreakOpportunity};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthChar;

pub fn break_classes() {
    stretches(0..=0x10ffff, |code| format!("{:?}", break_property(code)));
}

pub fn identifiers() {
    stretches(0..=0x10ffff, |code| {
        char::from_u32(code).is_some_and(unicode_ident::is_xid_continue).to_string()
    });
}

/// `char::is_alphanumeric` belongs to Rust itself, so this depends on the compiler's version.
pub fn alphanumeric() {
    stretches(0..=0x10ffff, |code| char::from_u32(code).is_some_and(char::is_alphanumeric).to_string());
}

pub fn old_widths() {
    stretches(0..=0x10ffff, |code| {
        char::from_u32(code).and_then(|c| c.width()).map_or("-".into(), |width| width.to_string())
    });
}

fn stretches(codes: impl Iterator<Item = u32>, answer: impl Fn(u32) -> String) {
    let mut open: Option<(u32, u32, String)> = None;
    for code in codes {
        let answer = answer(code);
        match &mut open {
            Some((_, last, same)) if *same == answer => *last = code,
            _ => {
                if let Some((first, last, answer)) = open.replace((code, code, answer)) {
                    println!("{first:x} {last:x} {answer}");
                }
            }
        }
    }
    let (first, last, answer) = open.unwrap();
    println!("{first:x} {last:x} {answer}");
}

/// Texts of random characters, with each kind of character equally likely, and the places where a line may (`a`) or
/// must (`m`) end, in bytes.
pub fn line_breaks() {
    let mut kinds: Vec<(String, Vec<char>)> = Vec::new();
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let class = format!("{:?}", break_property(c as u32));
        match kinds.iter_mut().find(|(known, _)| *known == class) {
            Some((_, characters)) if characters.len() < 40 => characters.push(c),
            Some(_) => {}
            None => kinds.push((class, vec![c])),
        }
    }
    let mut random = Random(9);
    for _ in 0..4000 {
        let mut text = String::new();
        for _ in 0..1 + random.below(8) {
            let characters = &kinds[random.below(kinds.len())].1;
            text.push(characters[random.below(characters.len())]);
        }
        let breaks = linebreaks(&text).map(|(at, kind)| match kind {
            BreakOpportunity::Mandatory => format!("\"m{at}\""),
            BreakOpportunity::Allowed => format!("\"a{at}\""),
        });
        println!(r#"{{"text":{},"breaks":{}}}"#, quote(&text), list(breaks));
    }
}

/// Texts with a place for one character. How words end around it tells all kinds of characters apart.
const PLACES: [(&str, &str); 16] = [
    ("", ""), ("a", ""), ("", "a"), ("a", "a"), ("1", "1"), ("א", "א"), ("ア", "ア"), ("_", "_"), (" ", " "), ("\r", "\n"), ("🇦", "🇧"),
    ("👩\u{200d}", ""), ("a'", ""), ("א\"", ""), ("1,", ""), ("", "\u{301}a"),
];

/// One digit for each of `PLACES`: 1 if a word ends right before the character, 2 right after it, 3 both.
pub fn word_kinds() {
    stretches(0..=0x10ffff, |code| {
        let Some(c) = char::from_u32(code) else { return "-".into() };
        let digit = |(before, after): &(&str, &str)| {
            let ends = word_ends_of(&format!("{before}{c}{after}"));
            let place = before.len();
            let starts = place == 0 || ends.contains(&place);
            (u8::from(starts) + 2 * u8::from(ends.contains(&(place + c.len_utf8())))).to_string()
        };
        PLACES.iter().map(digit).collect()
    });
}

/// Texts of random characters of every kind, and where their words end, in bytes.
pub fn word_ends() {
    const PIECES: [&str; 68] = [
        "a", "B", "é", "ß", "0", "9", "_", "'", "\"", ":", ",", ".", ";", " ", "  ", "\t", "\r", "\n", "\r\n", "\u{b}", "\u{85}", "\u{2028}", "\u{a0}", "\u{202f}",
        "\u{2009}", "\u{3000}", "-", "+", "(", "}", "=", "/", "·", "’", "‘", "․", "״", "׳", "א", "ש", "ア", "ー", "ｶ", "゛", "あ", "世", "界", "한", "ᄀ", "ก", "ำ", "က", "\u{301}",
        "\u{200d}", "\u{200b}", "\u{ad}", "\u{feff}", "🇦", "🇧", "👩", "🏽", "❤\u{fe0f}", "٣", "५", "ⓜ", "Ⓜ", "ℹ", "ʰ",
    ];
    let mut random = Random(29);
    for _ in 0..6000 {
        let count = 1 + random.below(12);
        let text = random.text(&PIECES, count);
        println!(r#"{{"text":{},"ends":{}}}"#, quote(&text), list(word_ends_of(&text).iter().map(usize::to_string)));
    }
}

fn word_ends_of(text: &str) -> Vec<usize> {
    text.split_word_bound_indices().map(|(start, word)| start + word.len()).collect()
}
