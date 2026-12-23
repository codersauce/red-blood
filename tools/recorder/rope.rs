//! Records and times what Ropey answers, for `pkg/rope`. `setup` copies this file into vimlet's examples, because
//! vimlet already knows Ropey. `record-rope` runs it.
//! Usage: rope record > edits.jsonl    or    rope speed FILE
#[path = "record/limits.rs"]
#[allow(dead_code)]
mod limits;

use std::hint::black_box;
use std::time::Instant;

use ropey::Rope;
use serde_json::{json, Value};

/// Every kind of line break that Ropey counts, and characters of one to four bytes.
const PIECES: [&str; 22] = [
    "a", "word ", "two words", "    ", "\t", "é", "世界", "👩‍👧", "e\u{301}", "\n", "\n", "\n\n", "\r\n", "\r\n", "\r",
    "\u{b}", "\u{c}", "\u{85}", "\u{2028}", "\u{2029}", "fn main() {\n", "a longer line, so that blocks fill up sooner\n",
];

fn main() -> std::io::Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["record"] => {
            limits::watch_time();
            for number in 0..80 {
                limits::next_sequence();
                println!("{}", sequence(number));
            }
        }
        ["speed", file] => speed(&std::fs::read_to_string(file)?),
        _ => panic!("usage: rope record | rope speed FILE"),
    }
    Ok(())
}

struct Random(u64);

impl Random {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % most as u64) as usize
    }

    fn text(&mut self, pieces: usize) -> String {
        (0..pieces).map(|_| PIECES[self.below(PIECES.len())]).collect()
    }
}

/// One text, 40 edits, and the answers to random questions after each. Some texts and edits are many blocks long.
fn sequence(number: u64) -> Value {
    let mut random = Random(number * 32452843 + 9);
    let size = [0, 3, 40, 900][number as usize % 4];
    let text = random.text(size);
    let mut rope = Rope::from_str(&text);
    let steps: Vec<Value> = (0..40)
        .map(|_| {
            let edit = random_edit(&mut random, &mut rope);
            json!({ "edit": edit, "answers": answers(&mut random, &rope) })
        })
        .collect();
    json!({ "name": format!("edits {number}"), "text": text, "steps": steps, "after": rope.to_string() })
}

fn random_edit(random: &mut Random, rope: &mut Rope) -> Value {
    let at = random.below(rope.len_chars() + 1);
    if random.below(5) < 3 {
        let pieces = [1, 1, 2, 5, 200][random.below(5)];
        let text = random.text(pieces);
        rope.insert(at, &text);
        return json!({ "at": at, "end": at, "text": text });
    }
    let most = [1, 3, 30, 3000][random.below(4)];
    let end = (at + random.below(most + 1)).min(rope.len_chars());
    rope.remove(at..end);
    json!({ "at": at, "end": end, "text": "" })
}

fn answers(random: &mut Random, rope: &Rope) -> Value {
    let all = rope.slice(..);
    let bytes: Vec<_> = (0..3)
        .map(|_| random.below(rope.len_bytes() + 1))
        .map(|byte| json!([byte, rope.byte_to_char(byte), rope.byte_to_line(byte)]))
        .collect();
    let chars: Vec<_> = (0..3)
        .map(|_| random.below(rope.len_chars() + 1))
        .map(|at| {
            let found = rope.get_char(at).map(|c| c as u32);
            json!([at, rope.char_to_byte(at), rope.char_to_line(at), all.char_to_utf16_cu(at), found])
        })
        .collect();
    let lines: Vec<_> = (0..3)
        .map(|_| random.below(rope.len_lines() + 1))
        .map(|line| {
            let text = rope.get_line(line).map(|line| line.to_string());
            json!({ "line": line, "char": rope.line_to_char(line), "byte": rope.line_to_byte(line), "text": text })
        })
        .collect();
    let utf16: Vec<_> = (0..2)
        .map(|_| random.below(all.len_utf16_cu() + 1))
        .map(|unit| json!([unit, all.utf16_cu_to_char(unit)]))
        .collect();
    let slices: Vec<_> = (0..2).map(|_| slice_answers(random, rope)).collect();
    json!({
        "lengths": [rope.len_bytes(), rope.len_chars(), rope.len_lines(), all.len_utf16_cu()],
        "bytes": bytes, "chars": chars, "lines": lines, "utf16": utf16, "slices": slices,
    })
}

/// A slice counts from its own start, and can begin or end in the middle of `\r\n`.
fn slice_answers(random: &mut Random, rope: &Rope) -> Value {
    let start = random.below(rope.len_chars() + 1);
    let end = (start + random.below(60)).min(rope.len_chars());
    let slice = rope.slice(start..end);
    let at = random.below(slice.len_chars() + 1);
    let line = random.below(slice.len_lines() + 1);
    json!({
        "start": start, "end": end, "text": slice.to_string(),
        "lengths": [slice.len_bytes(), slice.len_chars(), slice.len_lines(), slice.len_utf16_cu()],
        "at": at, "byte": slice.char_to_byte(at), "line_of": slice.char_to_line(at), "utf16": slice.char_to_utf16_cu(at),
        "line": line, "line_start": slice.line_to_char(line), "line_text": slice.get_line(line).map(|l| l.to_string()),
        "backward": slice.chars_at(at).reversed().take(5).collect::<String>(),
    })
}

// --- speed ------------------------------------------------------------------------------------

/// Prints the best of seven runs of each measurement. `pkg/rope/time.blood` measures the same.
fn speed(text: &str) {
    const EDITS: usize = 10_000;
    const LOOKUPS: usize = 100_000;
    report("open", 1, || Rope::from_str(text).len_chars());
    let rope = Rope::from_str(text);
    report("copy to a string", 1, || rope.to_string().len());
    report("edit anywhere", EDITS, || {
        let (mut rope, mut random) = (rope.clone(), Random(1));
        for _ in 0..EDITS / 2 {
            let at = random.below(rope.len_chars());
            rope.insert(at, "word\n");
            let at = random.below(rope.len_chars() - 5);
            rope.remove(at..at + 5);
        }
        rope.len_chars()
    });
    report("type in one place", EDITS, || {
        let mut rope = rope.clone();
        let middle = rope.len_chars() / 2;
        for typed in 0..EDITS {
            rope.insert(middle + typed, "x");
        }
        rope.len_chars()
    });
    let (mut edited, mut random) = (rope.clone(), Random(3));
    for _ in 0..EDITS {
        edited.insert(random.below(edited.len_chars()), "x");
    }
    report("copy an edited text to a string", 1, || edited.to_string().len());
    let look_up = |ask: &dyn Fn(usize) -> usize, most: usize| {
        let mut random = Random(2);
        (0..LOOKUPS).map(|_| ask(random.below(most))).fold(0, usize::wrapping_add)
    };
    report("line to character", LOOKUPS, || look_up(&|line| rope.line_to_char(line), rope.len_lines()));
    report("character to line", LOOKUPS, || look_up(&|at| rope.char_to_line(at), rope.len_chars()));
    report("character to byte", LOOKUPS, || look_up(&|at| rope.char_to_byte(at), rope.len_chars()));
    report("byte to character", LOOKUPS, || look_up(&|at| rope.byte_to_char(at), rope.len_bytes()));
    report("one character", LOOKUPS, || look_up(&|at| rope.char(at) as usize, rope.len_chars()));
    report("copy a line", LOOKUPS, || look_up(&|line| rope.line(line).to_string().len(), rope.len_lines()));
    report("walk all characters", rope.len_chars(), || rope.chars().filter(|c| *c == 'x').count());
}

fn report(name: &str, count: usize, run: impl Fn() -> usize) {
    let best = (0..7)
        .map(|_| {
            let began = Instant::now();
            black_box(run());
            began.elapsed().as_nanos() as f64
        })
        .fold(f64::INFINITY, f64::min);
    println!("{name}: {:.1} ns", best / count as f64);
}
