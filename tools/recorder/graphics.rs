//! Writes down what red sends to the terminal for pictures. Part of `tools/recorder`, not of red. `setup` puts it at
//! `src/editor/recorder/graphics.rs`.
use std::path::Path;

use base64::Engine as _;
use serde_json::{json, Value};

use super::super::markdown_blocks::inline_formula;
use super::super::markdown_images::*;
use super::super::Editor;
use crate::config::MarkdownImagesMode;
use crate::recorder::{lines, Random};
use crate::ui::ScreenRect;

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

/// What the parts behind pictures and formulas answer, for `red/editor/markdown/fixtures/questions.jsonl`. Each line is
/// `[question, input, answer]`.
pub fn questions(root: &Path) -> anyhow::Result<()> {
    let mut asked = Vec::new();
    let folder = root.join("red/fixtures/linked");
    let mut files: Vec<_> = std::fs::read_dir(&folder)?.map(|entry| entry.map(|entry| entry.path())).collect::<Result<_, _>>()?;
    files.sort();
    for file in files {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let image = match decode_image_bytes(&std::fs::read(&file)?) {
            Ok(image) => image,
            Err(note) => {
                asked.push(json!(["decode", name, note]));
                continue;
            }
        };
        if ["photo.jpg", "gray.png"].contains(&name.as_str()) {
            // Decoders round these differently, so all bytes are here to measure by how much.
            let pixels = base64::engine::general_purpose::STANDARD.encode(&image.rgba);
            asked.push(json!(["pixels", name, [json!(image.width), json!(image.height), json!(pixels)]]));
        }
        asked.push(json!(["decode", name, [image.width, image.height, checksum(&image.rgba)]]));
        for (width, height) in [(1, 1), (2, 40), (7, 5), (20, 20), (33, 90), (64, 32), (119, 39), (200, 130), (500, 300)] {
            let pixels = resample_rgba(&image, width, height);
            asked.push(json!(["resize", [json!(name), json!(width), json!(height)], checksum(&pixels)]));
            let samples = DecodedImage::from_rgba(width, height, pixels);
            let cells: Vec<_> = (0..height / 2).flat_map(|row| (0..width / 2).map(move |column| (column, row))).take(12)
                .map(|(column, row)| { let (letter, front, back) = quadrant_cell(&samples, column, row); json!([letter, front, back]) }).collect();
            asked.push(json!(["cells", [json!(name), json!(width), json!(height)], cells]));
        }
        for (columns, rows, cell) in [(1, 1, (10, 20)), (40, 12, (10, 20)), (13, 64, (8, 17)), (300, 9, (0, 0)), (70, 16, (128, 256))] {
            let cell = CellPixels::measured(cell.0, cell.1);
            let grid = image_cell_grid(image.width, image.height, columns, rows, cell);
            asked.push(json!(["grid", [json!(name), json!(columns), json!(rows), json!([cell.width, cell.height])], [json!(grid), json!(graphics_pixel_size(&image, grid.0, grid.1, cell))]]));
        }
    }
    asked.extend(terminals());
    asked.extend(image_lines());
    asked.extend(overlays());
    asked.extend(formulas(root)?);
    for (alt, target, note) in [("A", "a.png", None), ("", "", Some("")), ("é世👍", "x y.png", Some("not found"))] {
        for width in [0, 1, 2, 5, 14, 20, 60] {
            asked.push(json!(["placeholder", [json!(alt), json!(target), json!(note), json!(width)], placeholder_text(alt, target, note, width)]));
        }
    }
    let into = root.join("red/editor/markdown/fixtures");
    std::fs::create_dir_all(&into)?;
    std::fs::write(into.join("questions.jsonl"), lines(asked)).map_err(Into::into)
}

/// What red takes a terminal for, from its environment and from its answers.
fn terminals() -> Vec<Value> {
    let environments: [&[(&str, &str)]; 24] = [
        &[], &[("TERM", "xterm-256color")], &[("TERM", "xterm-kitty")], &[("KITTY_WINDOW_ID", "1")], &[("TERM_PROGRAM", "Kitty")],
        &[("WEZTERM_EXECUTABLE", "x")], &[("TERM_PROGRAM", "WezTerm")], &[("GHOSTTY_RESOURCES_DIR", "x")], &[("KONSOLE_VERSION", "1")],
        &[("TERM_PROGRAM", "iTerm.app")], &[("LC_TERMINAL", "iTerm2")], &[("TERM_PROGRAM", "vscode")], &[("TERM", "foot")],
        &[("TERM", "foot-direct")], &[("TERM", "mlterm-256color")], &[("WT_SESSION", "x")], &[("COLORTERM", "TrueColor")], &[("COLORTERM", "24bit")],
        &[("TERM", "a-truecolor")], &[("TMUX", "x"), ("KITTY_WINDOW_ID", "1")], &[("HERDR_ENV", "1"), ("GHOSTTY_RESOURCES_DIR", "x")],
        &[("ZELLIJ", "0"), ("COLORTERM", "truecolor")], &[("STY", "x"), ("TERM_PROGRAM", "iterm2")], &[("TERM", "screen.xterm-256color"), ("COLORTERM", "truecolor")],
    ];
    let answers = [
        "", "\u{1b}_Gi=31;OK\u{1b}\\\u{1b}[?62;4;22c\u{1b}[6;20;10t", "\u{1b}[?62;4c", "\u{1b}[?4;62c", "\u{1b}[?62;44c\u{1b}[6;0;0t", "\u{1b}[?1;2c\u{1b}[6;17;8t",
        "\u{1b}_Gi=31;ENOTSUP\u{1b}\\\u{1b}[?62;c", "\u{1b}[4;1;2t\u{1b}[6;33;15t", "\u{1b}[6;99999;3t", "\u{1b}[?62;x4c\u{1b}[?4c", "abc\u{1b}[", "\u{1b}[6;20t", "\u{1b}[?4",
        "\u{1b}[6;18;9;1t", "\u{1b}[A\u{1b}[6;18;9t",
    ];
    let modes = [MarkdownImagesMode::Auto, MarkdownImagesMode::Off, MarkdownImagesMode::Halfblocks, MarkdownImagesMode::Kitty, MarkdownImagesMode::Iterm2, MarkdownImagesMode::Sixel];
    let mut asked = Vec::new();
    for answer in answers {
        let probe = parse_probe_response(answer.as_bytes());
        asked.push(json!(["probe", answer, [json!(probe.kitty), json!(probe.sixel), json!(probe.cell_width), json!(probe.cell_height)]]));
    }
    for environment in environments {
        let find = |name: &str| environment.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        let hints = TerminalHints::from_env(find);
        for answer in &answers[..4] {
            let probe = parse_probe_response(answer.as_bytes());
            let shown: Vec<_> = modes.iter().map(|mode| format!("{:?}", choose_presentation(*mode, &hints, probe))).collect();
            asked.push(json!(["presentation", [json!(environment), json!(answer)], shown]));
        }
    }
    asked.push(json!(["query", false, probe_query(false)]));
    asked.push(json!(["query", true, probe_query(true)]));
    asked
}

fn image_lines() -> Vec<Value> {
    let lines = [
        "![a](b.png)", "  ![a](b.png)\t", "![](b.png)", "![a](<b c.png>)", "![a](b.png \"title\")", "![a](b.png 'x') y", "![a]()", "![a](", "![a]b.png", "![a [b] c](d.png)", "![a\\]b](c.png)",
        "![a](b(1).png)", "![a](b%20c.png)", "![a](b%2.png)", "![a](/abs/x.png)", "![a](~/x.png)", "![a](file:///x.png)", "![a](file://x.png)", "![a](https://e.com/x.png)", "![a](HTTPS://e.com/x.png)",
        "![a](http://e.com/x.png)", "![a](data:image/png;base64,AA)", "![a](#x)", "![a](b.png?x=1#y)", "![a](b.png) ", "text ![a](b.png)", "[![a](b.png)](c)", "![a](b.png)![c](d.png)",
        "<img src=\"b.png\">", "<IMG SRC='b.png' ALT='x'/>", "<img src=b.png width=200 height=50%>", "<img src=\"b.png\" width=\"200px\">", "<img src=\"b.png\" width=\"0\">", "<img src=\"b.png\" width=\"1.5\">",
        "<img src=\"b.png\" width=\"99999999999\">", "<img src=\"b.png\" width=\" 20 \" height=\"auto\">", "<img alt=\"x\">", "<img src=\"\">", "<img src=\"b.png\"", "<image src=\"b.png\">", "<img src=\"b.png\"> x",
        "<p><img src=\"b.png\"></p>", "<p align=\"center\"> <img src=\"b.png\"> </p>", "<p><img src=\"b.png\">", "<p>x<img src=\"b.png\"></p>", "<img\tsrc = \"b.png\" alt = 'a \"b\"' >", "<img src=\"a.png\" src=\"b.png\">",
        "<img src=\"https://e.com/a.png?b=1&amp;c\">", "<img src=\"b.png\" title=\">\">", "", "!", "<img", "![é世](ü.png)",
    ];
    lines.into_iter().map(|line| json!(["line", line, parse_image_line(line).map(|image| format!("{image:?}"))])).collect()
}

/// A picture with dialogs over it.
fn overlays() -> Vec<Value> {
    let mut random = Random(8);
    let mut rect = |most: usize| ScreenRect { x: random.below(most), y: random.below(most), width: random.below(most), height: random.below(most) };
    (0..80).map(|number| {
        let picture = rect(20);
        let over: Vec<_> = (0..number % 4).map(|_| rect(20)).collect();
        let plain = |rect: &ScreenRect| [rect.x, rect.y, rect.width, rect.height];
        json!(["overlays", [json!(plain(&picture)), json!(over.iter().map(plain).collect::<Vec<_>>())],
               [json!(uncovered_cell_rects(picture, &over).iter().map(plain).collect::<Vec<_>>()), json!(image_hidden_by_overlays(picture, &over))]])
    }).collect()
}

/// Every command that red knows, alone and in groups, and every letter above and below the line.
fn formulas(root: &Path) -> anyhow::Result<Vec<Value>> {
    let source = std::fs::read_to_string(root.join(".rust/red-plain/src/editor/markdown_math.rs"))?;
    let source = source.split("mod tests").next().unwrap();
    let mut bodies: Vec<String> = Vec::new();
    for quoted in source.split('"').skip(1).step_by(2).filter(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic())) {
        bodies.extend([format!("\\{quoted}"), format!("a\\{quoted} b"), format!("\\{quoted}{{x}}"), format!("\\{quoted}{{x+1}}{{y}}"), format!("x^\\{quoted}")]);
    }
    for letter in ('!'..='~').chain("αβγδεθικφχψω∂é".chars()) {
        bodies.extend([format!("x^{letter}"), format!("x_{{{letter}1}}")]);
    }
    let nested = |open: &str, close: &str, count| format!("{}x{}", open.repeat(count), close.repeat(count));
    bodies.extend([nested("{", "}", 3), nested("x^{", "}", 22), nested("x^{", "}", 26), nested("\\sqrt{", "}", 23), nested("\\sqrt{", "}", 25)]);
    bodies.extend(["", " x ", "x ", "5", "a+b=c", "\\", "\\\\", "\\,", "\\;x\\!", "\\{a\\}", "x^", "x^{", "x_{a", "\\frac{a}", "\\frac12", "\\left( x \\right]", "\\left. x \\right|", "\\text{a b}",
                    "\\mathbf{AB}", "a & b", "x'", "\\begin{x}", "x^{2}_{i}", "x_i^2", "\\sqrt[3]{x}", "1,000", "cost", "é世"].map(String::from));
    Ok(bodies.into_iter().map(|body| {
        let source = format!("${body}$");
        let formula = inline_formula(&source, &(0..source.len()), &body);
        json!(["formula", body, formula])
    }).collect())
}
