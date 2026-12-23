//! Writes down what the `unicode-width` crate says about every character and many short texts, for `pkg/unicode`.
//! Usage: cargo run --example widths FOLDER. Part of `tools/recorder`, not of red.
use std::fmt::Write;

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// One or more of every kind of character that changes the width of its neighbors.
const PARTS: [u32; 44] = [
    0x20, 0x61, 0xE9, 0x301, 0x9, 0xA, 0xD, 0x0, 0x7F, 0xAD, 0x200B, 0x200D, 0x200C, 0x2060, 0xFE0E, 0xFE0F, 0x20E3,
    0x23, 0x31, 0xA9, 0x2764, 0x4E2D, 0xFF21, 0x3000, 0x1100, 0x1161, 0x11A8, 0xAC00, 0x1F600, 0x1F468, 0x1F3FD,
    0x1F1E9, 0x1F1EA, 0x1F3F4, 0xE0067, 0xE007F, 0x5D0, 0x5DC, 0x644, 0x627, 0x338, 0x3C, 0x2D, 0xA4FC,
];

fn main() -> std::io::Result<()> {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).expect("a folder"));
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("char-widths.txt"), characters())?;
    std::fs::write(folder.join("text-widths.txt"), texts())
}

/// `FIRST LAST WIDTH` for each stretch of characters with the same width. `-` stands for `None`.
fn characters() -> String {
    let mut lines = String::new();
    let mut stretch: Option<(u32, u32, Option<usize>)> = None;
    for code in 0..=0x10FFFF {
        let Some(c) = char::from_u32(code) else { continue };
        let width = c.width();
        match &mut stretch {
            Some((_, last, same)) if *same == width && *last + 1 == code => *last = code,
            _ => {
                write_stretch(&mut lines, stretch);
                stretch = Some((code, code, width));
            }
        }
    }
    write_stretch(&mut lines, stretch);
    lines
}

fn write_stretch(lines: &mut String, stretch: Option<(u32, u32, Option<usize>)>) {
    if let Some((first, last, width)) = stretch {
        let width = width.map_or("-".to_string(), |width| width.to_string());
        writeln!(lines, "{first:X} {last:X} {width}").unwrap();
    }
}

/// `WIDTH CODE CODE ...`: all pairs of `PARTS`, then random mixtures of up to eight, then real sequences.
fn texts() -> String {
    let mut lines = String::new();
    for first in PARTS {
        for second in PARTS {
            write_text(&mut lines, &[first, second]);
        }
    }
    let mut seed: u64 = 20261223;
    let mut next = |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    };
    for _ in 0..6000 {
        let length = 3 + next(6);
        let codes: Vec<u32> = (0..length).map(|_| PARTS[next(PARTS.len() as u64) as usize]).collect();
        write_text(&mut lines, &codes);
    }
    // Every character next to the ones that change widths most.
    for code in (0x20..0x20000).filter(|code| char::from_u32(*code).is_some()) {
        for other in [0xFE0F, 0xFE0E, 0x200D, 0x1F3FD, 0x338] {
            let text: String = [code, other].iter().filter_map(|c| char::from_u32(*c)).collect();
            let apart: usize = text.chars().map(|c| c.width().unwrap_or(1)).sum();
            if text.width() != apart {
                write_text(&mut lines, &[code, other]);
            }
        }
    }
    lines
}

fn write_text(lines: &mut String, codes: &[u32]) {
    let text: String = codes.iter().filter_map(|code| char::from_u32(*code)).collect();
    write!(lines, "{}", text.width()).unwrap();
    for code in codes {
        write!(lines, " {code:X}").unwrap();
    }
    lines.push('\n');
}
