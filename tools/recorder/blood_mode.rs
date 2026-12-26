//! What blood mode computes, for `red/blood_mode/fixtures/spills.jsonl`. `record-blood` puts this at
//! src/editor/blood_mode/recorder.rs of red 519f91520, and opens the private fields of `flow` and `fluid` for it.
//!
//! A spill grows apart after the smallest rounding difference, and math libraries round differently. So a sample holds the
//! whole state before a picture and after it, and the port starts each sample from red's own state.
use super::{
    flow::{Letter, Swell, Thread},
    fluid::{Bead, Dice, STEP},
    *,
};
use serde_json::{json, Value};

const PAGE: Style = Style { fg: Some(rgb(200, 200, 200)), bg: Some(rgb(20, 20, 40)), bold: false, italic: false, underline: false };
const PAPER: Style = Style { fg: Some(rgb(30, 30, 30)), bg: Some(rgb(250, 248, 240)), bold: false, italic: false, underline: false };
const BLOOD_PAGE: Style = Style { fg: Some(rgb(230, 220, 220)), bg: Some(INK), bold: false, italic: false, underline: false };
const LINE: &str = "let 漢字 = pour(\"❤️ ⚡ ©️ 🩸\");";
/// Where moments happen.
fn area((width, height): (usize, usize)) -> ScreenRect {
    ScreenRect { x: 2, y: 1, width: width - 5, height: height - 3 }
}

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

fn bead(b: &Bead) -> String {
    all_bits([b.x, b.y, b.vx, b.vy, b.lands_at, b.dies_at, b.size])
}

fn thread(t: &Thread) -> String {
    all_bits([t.x, t.y, t.home.0, t.home.1, t.leaves_at, t.takes, t.bend])
}

fn swell(s: &Swell) -> String {
    all_bits([s.x, s.y, s.at, s.size, s.width])
}

fn letter(l: &Letter) -> Value {
    json!([l.glyph, all_bits([l.x, l.y, l.velocity.0, l.velocity.1, l.born, l.falls_at, l.dies_at])])
}

/// Only the calm look remembers earlier pictures. Otherwise the field follows from the drops.
fn field(motion: &Motion) -> Value {
    let field = &motion.field;
    let Some((left, top, right, bottom)) = field.wet.filter(|_| motion.blood.drying.is_some()) else {
        return Value::Null;
    };
    let samples = (top..bottom).flat_map(|y| (left..right).map(move |x| y * field.width + x)).flat_map(|index| {
        let sample = &field.samples[index];
        [sample.film, sample.age, sample.relief, sample.slow]
    });
    json!({"wet": [left, top, right, bottom], "samples": all_bits(samples)})
}

fn state(motion: &Motion) -> Value {
    let blood = &motion.blood;
    json!({
        "clock": bits(blood.clock), "ends_at": bits(blood.ends_at), "poured": blood.poured, "dice": blood.dice.0,
        "reached": all_bits(blood.reached.iter().copied()), "fluid_dice": blood.fluid.dice.0,
        "beads": blood.fluid.beads.iter().map(bead).collect::<Vec<_>>(),
        "waiting": blood.fluid.waiting.iter().map(bead).collect::<Vec<_>>(),
        "threads": blood.threads.iter().map(thread).collect::<Vec<_>>(),
        "swells": blood.swells.iter().map(swell).collect::<Vec<_>>(),
        "letters": blood.letters.iter().map(letter).collect::<Vec<_>>(),
        "field": field(motion),
    })
}

fn page(width: usize, height: usize, style: &Style) -> RenderBuffer {
    let mut buffer = RenderBuffer::new(width, height, style);
    for row in (0..height.saturating_sub(2)).filter(|row| row % 3 != 2) {
        buffer.set_text(row % 5, row, LINE, style);
    }
    buffer
}

struct Case {
    name: &'static str,
    size: (usize, usize),
    wound: (usize, usize),
    old: Style,
    kind: &'static str,
    calm: bool,
    /// Pictures between two samples.
    every: usize,
}

/// Moments, by the picture at which they happen. Some letters are outside of the area.
fn moments(calm: bool) -> Vec<(usize, Moment)> {
    let letters = |row: usize, columns: std::ops::Range<usize>| Moment::Cut(columns.map(|column| (column, row, "bleeds".chars().nth(column % 6).unwrap().to_string())).collect());
    let mut moments = vec![
        (0, letters(2, 5..12)), (6, Moment::Error(8, 4)), (30, Moment::Saved(20, 3)), (31, letters(5, 3..30)), (32, Moment::Fixed(8, 4)),
        // More letters than fit.
        (40, Moment::Cut((0..9).flat_map(|row| (2..34).map(move |column| (column, row, "x".to_string()))).collect())),
    ];
    if !calm {
        // Holding a key, until no more drops are allowed.
        moments.extend((41..52).map(|picture| (picture, letters(4, 2..30))));
    }
    moments
}

fn happened(moment: &Moment) -> Value {
    match moment {
        Moment::Cut(letters) => json!({"cut": letters}),
        Moment::Error(x, y) => json!({"error": [x, y]}),
        Moment::Fixed(x, y) => json!({"fixed": [x, y]}),
        Moment::Saved(x, y) => json!({"saved": [x, y]}),
    }
}

fn motion(case: Case) -> Value {
    let (width, height) = case.size;
    let (before, mut live) = (page(width, height, &case.old), page(width, height, &BLOOD_PAGE));
    let mut solid = Vec::new();
    glyphs(&before, &mut solid);
    let mut now = Instant::now();
    let blood = match case.kind {
        "spill" => Blood::spill(width, height, case.wound, now),
        "drain" => Blood::drain(width, height, &solid, case.wound, now),
        _ => Blood::moments(width, height, area(case.size).y + area(case.size).height, now),
    };
    let blood = if case.calm { blood.calm() } else { blood };
    let mut motion = Motion::new(blood, before, case.old.clone());
    let mut waiting = Vec::new();
    if case.kind == "moments" {
        motion.area = Some(area(case.size));
        waiting = moments(case.calm);
    }
    let first = json!({"state": state(&motion), "absorbs": all_bits(motion.blood.absorbs.iter().copied()),
        "heart": all_bits([motion.blood.heart.0, motion.blood.heart.1])});
    let kept = [ScreenRect { x: 1, y: 1, width: 2, height: 1 }];
    let (mut added, mut samples) = (Vec::new(), Vec::new());
    let mut picture = 0;
    loop {
        while waiting.first().is_some_and(|(at, _)| *at == picture) {
            let (_, moment) = waiting.remove(0);
            let mut before = state(&motion);
            before["field"] = Value::Null;
            let event = happened(&moment);
            motion.blood.add(moment, now);
            // What a held key does in between is in the samples. Adding a moment leaves the field alone.
            if added.len() < 7 || waiting.is_empty() {
                let mut after = state(&motion);
                after["field"] = Value::Null;
                added.push(json!({"picture": picture, "moment": event, "before": before, "after": after}));
            }
        }
        // A moment that has nothing left to do ends early.
        if motion.blood.clock >= motion.blood.ends_at && waiting.is_empty() {
            break;
        }
        // Somebody types while the blood moves.
        if picture == case.every * 4 {
            live.set_text(2, 2, "typed", &BLOOD_PAGE);
        }
        let steps = 1 + picture % 3;
        let sampled = picture % case.every == 0;
        let before = sampled.then(|| state(&motion));
        now = motion.blood.last_step + Duration::from_secs_f32((steps as f32 + 0.5) * STEP);
        motion.advance(&live, now);
        if let Some(before) = before {
            motion.compose(&live, &BLOOD_PAGE, if samples.len() % 2 == 0 { &[] } else { &kept });
            samples.push(json!({"typed": picture >= case.every * 4, "kept": samples.len() % 2 == 1, "steps": steps,
                "before": before, "after": state(&motion), "frame": cells(&motion.frame)}));
        }
        picture += 1;
    }
    json!({"motion": case.name, "size": [width, height], "cursor": [case.wound.0, case.wound.1], "old": [hex(case.old.fg), hex(case.old.bg)],
        "kind": case.kind, "calm": case.calm, "typed_at": case.every * 4, "pictures": picture, "clock": bits(motion.blood.clock), "first": first, "added": added, "samples": samples})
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
    let case = |name, size, wound, old: &Style, kind, calm, every| motion(Case { name, size, wound, old: old.clone(), kind, calm, every });
    lines.push(case("dark page", (34, 11), (12, 4), &PAGE, "spill", false, 19));
    lines.push(case("white paper", (34, 11), (33, 0), &PAPER, "spill", false, 19));
    lines.push(case("tiny", (5, 3), (0, 0), &PAGE, "spill", false, 19));
    lines.push(case("back to dark", (34, 11), (12, 4), &PAGE, "drain", false, 13));
    lines.push(case("back to paper", (34, 11), (0, 8), &PAPER, "drain", false, 13));
    lines.push(case("calm on paper", (24, 8), (9, 3), &PAPER, "spill", true, 29));
    lines.push(case("calm way back", (24, 8), (9, 3), &PAGE, "drain", true, 19));
    lines.push(case("moments", (34, 11), (0, 0), &BLOOD_PAGE, "moments", false, 13));
    lines.push(case("calm moments", (24, 8), (0, 0), &BLOOD_PAGE, "moments", true, 17));
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    std::fs::write(std::env::var("RED_BLOOD_FIXTURE").unwrap(), text).unwrap();
}
