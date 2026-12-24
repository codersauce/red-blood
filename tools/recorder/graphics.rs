//! Writes down what red sends to the terminal for pictures. Part of `tools/recorder`, not of red. `setup` puts it at
//! `src/editor/recorder/graphics.rs`.
use base64::Engine as _;

use super::super::markdown_images::{decode_image_bytes, GraphicsProtocol, ImagePresentation};
use super::super::Editor;
use crate::config::MarkdownImagesMode;

/// One text for each sequence, with a checksum in place of the pixels:
///
/// - `at COLUMN ROW` moves the cursor there, counted from 1.
/// - `kitty CONTROL`, and with pixels also ` PARTS CHECKSUM` of the decoded bytes. The parts belong to one picture.
/// - `iterm2 SETTINGS WIDTHxHEIGHT CHECKSUM` of the decoded pixels, because packing a PNG has many right answers.
/// - `sixel BYTES CHECKSUM` of the sequence itself.
pub(super) fn sent(editor: &Editor) -> Vec<String> {
    let mode = editor.config.markdown_images;
    let mut images = editor.markdown_images.borrow_mut();
    // The answer of `auto` depends on the terminal that records.
    if mode == MarkdownImagesMode::Auto || !matches!(images.presentation(mode), ImagePresentation::Graphics(_)) {
        return Vec::new();
    }
    let kitty = images.presentation(mode) == ImagePresentation::Graphics(GraphicsProtocol::Kitty);
    let mut found = described(&images.graphics_payload(false));
    if kitty {
        // red deletes what's gone in a random order, and always last.
        let last = found.iter().rposition(|each| !each.starts_with("kitty a=d")).map_or(0, |at| at + 1);
        found[last..].sort();
    }
    found
}

fn described(payload: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = payload;
    let mut open: Option<(String, usize, String)> = None;
    while !rest.is_empty() {
        let end = |mark: &str| rest.find(mark).unwrap_or_else(|| panic!("a sequence without an end"));
        if let Some(sequence) = rest.strip_prefix("\u{1b}_G") {
            let at = end("\u{1b}\\");
            let sequence = &sequence[..at - 3];
            let (control, data) = sequence.split_once(';').unwrap_or((sequence, ""));
            let more = control.ends_with("m=1");
            let (first, parts, all) = open.get_or_insert_with(|| (control.to_string(), 0, String::new()));
            *parts += 1;
            all.push_str(data);
            if !more {
                found.push(if all.is_empty() { format!("kitty {first}") } else { format!("kitty {first} {parts} {}", checksum(&decoded(all))) });
                open = None;
            }
            rest = &rest[at + 2..];
        } else if let Some(sequence) = rest.strip_prefix("\u{1b}]1337;File=") {
            let at = end("\u{7}");
            let (settings, data) = sequence.split_once(':').expect("a picture");
            let data = &data[..data.find('\u{7}').unwrap()];
            let image = decode_image_bytes(&decoded(data)).expect("the picture that red just packed");
            found.push(format!("iterm2 {settings} {}x{} {}", image.width, image.height, checksum(&image.rgba)));
            rest = &rest[at + 1..];
        } else if rest.starts_with("\u{1b}Pq") {
            let at = end("\u{1b}\\") + 2;
            found.push(format!("sixel {at} {}", checksum(&rest.as_bytes()[..at])));
            rest = &rest[at..];
        } else {
            let at = end("H");
            let (row, column) = rest[2..at].split_once(';').expect("a place");
            found.push(format!("at {column} {row}"));
            rest = &rest[at + 1..];
        }
    }
    found
}

fn decoded(data: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD.decode(data).expect("what red just encoded")
}

/// FNV-1a with 64 bits, like the other checksums of the recorder.
pub(super) fn checksum(bytes: &[u8]) -> String {
    let start = 0xcbf29ce484222325_u64;
    format!("{:016x}", bytes.iter().fold(start, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)))
}
