//! What `:blood` computes, for `red/blood_mode/fixtures/spills.jsonl`. `record-blood` puts this at
//! src/editor/blood_mode/recorder.rs of red 98d2961a6, where it can see the private parts.
//!
//! A spill grows apart after the smallest rounding difference, and math libraries round differently. So a sample holds the
//! whole state before some steps and after them, and the port starts each sample from red's own state.
use super::*;
use serde_json::{json, Value};

const PAGE: Style = Style { fg: Some(rgb(200, 200, 200)), bg: Some(rgb(20, 20, 40)), bold: false, italic: false, underline: false };
const PAPER: Style = Style { fg: Some(rgb(30, 30, 30)), bg: Some(rgb(250, 248, 240)), bold: false, italic: false, underline: false };
const BLOOD_PAGE: Style = Style { fg: Some(rgb(230, 220, 220)), bg: Some(INK), bold: false, italic: false, underline: false };
const LINE: &str = "let 漢字 = pour(\"❤️ ⚡ ©️ 🩸\");";
/// Steps between two samples.
const EVERY: usize = 23;

/// The exact bits, because decimals would have to be read the same way.
fn bits(value: f32) -> String {
    format!("{:08x}", value.to_bits())
}

fn all_bits(values: impl IntoIterator<Item = f32>) -> String {
    values.into_iter().map(bits).collect()
}

fn hex(color: Option<Color>) -> Value {
    color.map_or(Value::Null, |color| {
        let [r, g, b] = channels(color);
        json!(format!("{r:02x}{g:02x}{b:02x}"))
    })
}

fn cells(buffer: &RenderBuffer) -> Vec<Value> {
    buffer.cells.iter().map(|cell| json!([cell.text, hex(cell.style.fg), hex(cell.style.bg)])).collect()
}

fn state(motion: &Motion) -> Value {
    let flow = match &motion.flow {
        Flow::Spill(fluid) => json!({"dice": fluid.recorded_dice(), "beads": fluid.beads.iter()
            .map(|b| all_bits([b.x, b.y, b.vx, b.vy, b.lands_at, b.dies_at, b.size])).collect::<Vec<_>>()}),
        Flow::Return(threads) => json!({"threads": threads.iter()
            .map(|t| all_bits([t.x, t.y, t.leaves_at, t.takes, t.bend])).collect::<Vec<_>>()}),
    };
    json!({"clock": bits(motion.clock), "poured": motion.poured, "reached": all_bits(motion.reached.iter().copied()), "flow": flow})
}

fn page(width: usize, height: usize, style: &Style) -> RenderBuffer {
    let mut buffer = RenderBuffer::new(width, height, style);
    for row in (0..height.saturating_sub(2)).filter(|row| row % 3 != 2) {
        buffer.set_text(row % 5, row, LINE, style);
    }
    buffer
}

fn motion(name: &str, size: (usize, usize), heart: (usize, usize), old: &Style, returning: bool) -> Value {
    let (before, mut live) = (page(size.0, size.1, old), page(size.0, size.1, &BLOOD_PAGE));
    let start = Instant::now();
    let mut motion = Motion::new(before, old.clone(), heart, returning, start);
    let first = json!({"state": state(&motion), "absorbs": all_bits(motion.absorbs.iter().copied()),
        "heart": all_bits([motion.heart.0, motion.heart.1])});
    let kept = [ScreenRect { x: 1, y: 1, width: 2, height: 1 }];
    let mut samples = Vec::new();
    let mut taken = 0;
    while motion.clock < motion.length() {
        // Somebody types while the blood moves.
        if taken == EVERY * 4 {
            live.set_text(2, 2, "typed", &BLOOD_PAGE);
        }
        glyphs(&live, &mut motion.solid);
        let sampled = taken % EVERY == 0;
        let before = sampled.then(|| state(&motion));
        motion.step();
        motion.paint_field();
        motion.soak();
        taken += 1;
        if let Some(before) = before {
            let after = state(&motion);
            motion.compose(&live, &BLOOD_PAGE, if samples.len() % 2 == 0 { &[] } else { &kept });
            samples.push(json!({"typed": taken > EVERY * 4, "kept": samples.len() % 2 == 1, "before": before, "after": after,
                "frame": cells(&motion.frame)}));
        }
    }
    json!({"motion": name, "size": [size.0, size.1], "cursor": [heart.0, heart.1], "old": [hex(old.fg), hex(old.bg)],
        "returning": returning, "steps": taken, "first": first, "samples": samples})
}

#[test]
fn record() {
    let mut lines = Vec::new();
    for seed in [0, 1, 0x5eed, 0xb100d, u32::MAX] {
        let mut dice = Dice::new(seed);
        lines.push(json!({"dice": seed, "units": all_bits((0..40).map(|_| dice.unit()))}));
    }
    let mut dice = Dice::new(7);
    let mut channel = || (dice.unit() * 255.0) as u8;
    for index in 0..400 {
        let mut colors = [INK; 4].map(|_| rgb(channel(), channel(), channel()));
        if index % 3 == 0 {
            colors[1] = colors[0];
        }
        if index % 5 == 0 {
            colors[3] = rgb(channels(colors[2])[0] as u8 ^ 3, channels(colors[2])[1] as u8, channels(colors[2])[2] as u8);
        }
        let (block, ink, paper) = quarters(&colors);
        lines.push(json!({"quarters": colors.map(|color| hex(Some(color))), "block": block, "ink": hex(Some(ink)), "paper": hex(Some(paper))}));
    }
    lines.push(motion("dark page", (34, 11), (12, 4), &PAGE, false));
    lines.push(motion("white paper", (34, 11), (33, 0), &PAPER, false));
    lines.push(motion("tiny", (5, 3), (0, 0), &PAGE, false));
    lines.push(motion("back to dark", (34, 11), (12, 4), &PAGE, true));
    lines.push(motion("back to paper", (34, 11), (0, 8), &PAPER, true));
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    std::fs::write(std::env::var("RED_BLOOD_FIXTURE").unwrap(), text).unwrap();
}
