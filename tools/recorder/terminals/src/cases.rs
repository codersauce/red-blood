//! What the recording asks: cases that each show one thing, then random ones.
use serde_json::{json, Value};

use crate::random::Random;

/// Every pair of a step holds its answer in the second place, which starts empty.
fn case(name: &str, (cols, rows, history): (u16, u16, usize), steps: Value) -> Value {
    let before = [json!(["attach"]), json!(["read_only", false])];
    let steps: Vec<_> = before.iter().chain(steps.as_array().expect("steps")).map(|step| json!([step, {}])).collect();
    json!({"name": name, "cols": cols, "rows": rows, "history": history, "steps": steps})
}

pub fn all() -> Vec<Value> {
    let mut all = shown();
    all.extend(sent());
    all.extend(lived());
    all.extend((0..400).map(random));
    all
}

fn shown() -> Vec<Value> {
    let numbers = (1..=30).map(|n| format!("line {n}\r\n")).collect::<String>();
    let palette = (0..=255).map(|n| format!("\x1b[38;5;{n}mx")).collect::<String>();
    let looks = "\x1b[1mbold\x1b[0m \x1b[3mitalic\x1b[0m \x1b[4munder\x1b[0m \x1b[2mfaint\x1b[0m \x1b[7minverse\x1b[0m \
                 \x1b[8mhidden\x1b[0m \x1b[9mstruck\x1b[0m \x1b[1;2;3;4;7;31;42mall\x1b[0m";
    vec![
        case("plain text", (20, 4, 50), json!([["write", "hello\r\nworld"], ["ask"]])),
        case("a row that wraps", (8, 4, 50), json!([["write", "0123456789abcdef-a"], ["ask"], ["resize", 12, 4], ["ask"]])),
        case("looks", (80, 3, 0), json!([["write", looks], ["write", "\x1b[?5h"], ["write", "\x1b[?5l"], ["ask"]])),
        case("all palette colors", (64, 5, 0), json!([["write", palette], ["ask"]])),
        case("true colors and underlines", (30, 3, 0), json!([
            ["write", "\x1b[38;2;1;2;3ma\x1b[48;2;9;8;7mb\x1b[38:2::4:5:6mc\x1b[4:3;58:2::1:2:3md\x1b[4:0me\x1b[0mf"], ["ask"],
        ])),
        case("background to the end of the row", (12, 3, 0), json!([["write", "\x1b[44mab\x1b[K\r\n\x1b[0mc\x1b[41m\x1b[J"], ["ask"]])),
        case("wide and combined letters", (10, 4, 10), json!([
            ["write", latin("日本語 e\u{301} 👩‍👩‍👧 🇩🇪 x")], ["ask"], ["write", "\x1b[1;2H"], ["write", "\x1b[1;1H!"], ["ask"],
        ])),
        case("half a letter at the edge", (5, 3, 10), json!([["write", latin("abcd日x")], ["ask"], ["resize", 6, 3], ["ask"]])),
        case("bytes that are no text", (20, 3, 0), json!([["write", "a\u{ff}\u{fe}b\u{c3}(c\u{e6}\u{97}"], ["write", "\u{a5}d\u{0}\u{7f}e"], ["ask"]])),
        case("cut anywhere", (20, 3, 10), json!(latin("\x1b[1;31mré\x1b]0;tïtle\x1b\\d\x1b[0m日").chars().map(|byte| json!(["write", byte])).collect::<Vec<_>>())),
        case("history", (12, 4, 10), json!([
            ["write", numbers], ["ask"], ["wheel", -3], ["write", "more\r\n"], ["wheel", -100], ["wheel", 2], ["ask"], ["scroll", 5],
            ["key", "", "x", "press"], ["wheel", 1], ["ask"],
        ])),
        case("no history", (12, 4, 0), json!([["write", numbers], ["wheel", -3], ["ask"]])),
        case("a smaller and a larger window", (20, 6, 50), json!([
            ["write", format!("{numbers}\x1b[32mprompt$ \x1b[0mtyped")], ["resize", 9, 3], ["ask"], ["resize", 30, 12], ["ask"], ["resize", 0, 0],
            ["resize", 20, 6], ["resize", 20, 6], ["ask"],
        ])),
        case("the other screen", (16, 4, 20), json!([
            ["write", "one\r\ntwo"], ["write", "\x1b[?1049h\x1b[2J\x1b[Hfull"], ["ask"], ["wheel", -2], ["wheel", 1], ["write", "\x1b[?1007l"],
            ["wheel", -2], ["write", "\x1b[?1h\x1b[?1007h"], ["wheel", 2], ["write", "\x1b[?1049l"], ["ask"],
        ])),
        case("cursors", (10, 3, 0), json!([
            ["write", "ab"], ["write", "\x1b[3 q"], ["write", "\x1b[5 q"], ["write", "\x1b[2 q"], ["write", "\x1b[?25l"], ["write", "\x1b[?25h\x1b[0 q"],
            ["write", latin("\x1b[2;1H日\x1b[2;2H")], ["write", "\x1b[3;10Hz"],
        ])),
        case("margins, tabs and line drawing", (20, 6, 5), json!([
            ["write", "1\r\n2\r\n3\r\n4\r\n5\r\n6"], ["write", "\x1b[2;4r\x1b[4;1H\n\n"], ["write", "\x1b[2;1H\x1b[L\x1b[3;1H\x1b[M\x1bM"],
            ["write", "\x1b[r\x1b[6;1H\ta\tb\x1b[3g"], ["write", "\x1b(0lqqk\x1b(B"], ["write", "\x1b[1;1H\x1b[4hXY\x1b[4l\x1b[2P\x1b[3@\x1b[2Xz\x1b[5b"], ["ask"],
        ])),
        case("a program's own colors", (12, 2, 0), json!([
            ["write", "\x1b]4;1;rgb:12/34/56\x07\x1b]10;#112233\x07\x1b]11;#445566\x07\x1b[31ma\x1b[0;7mb"], ["ask"], ["write", "\x1b]10;?\x07\x1b]11;?\x07\x1b]4;1;?\x07"],
            ["write", "\x1b]104\x07\x1b]110\x07\x1b]111\x07"], ["ask"],
        ])),
        case("a theme", (12, 2, 0), json!([
            ["write", "\x1b[31ma\x1b[42mb\x1b[0;7mc\x1b[0;2md\x1b[0;8me"],
            ["colors", {"fg": "#102030", "bg": "#fafbfc", "ansi": {"1": "#aa0000", "2": "#00aa00"}}], ["ask"],
            ["write", "\x1b[?996n\x1b]11;?\x07\x1b]4;1;?;3;?\x07"], ["write", "\x1b[?2031h"], ["colors", {"bg": "#000000", "ansi": {"3": "#abcdef"}}], ["ask"],
        ])),
    ]
}

/// One character for each byte, as the program would send it.
fn latin(text: &str) -> String {
    text.bytes().map(char::from).collect()
}

fn sent() -> Vec<Value> {
    let questions = [
        "\x1b[c", "\x1b[>c", "\x1b[=c", "\x1b[5n", "\x1b[6n", "\x1b[?6n", "\x1b[>q", "\x1b[18t", "\x1b[14t", "\x1b[16t", "\x1b[21t", "\x1b[?u",
        "\x1b[?2026$p", "\x1b[?1$p", "\x1b[?9999$p", "\x1b[4$p", "\x1bP$qm\x1b\\", "\x1bP$q q\x1b\\", "\x1bP+q544e\x1b\\", "\x05", "\x1b[?996n",
        "\x1b]10;?\x1b\\", "\x1b]12;?\x07", "\x1b]52;c;?\x07", "\x1b[?2048h", "\x1b[?1004h", "\x1b_Gi=1,a=q;AAAA\x1b\\",
    ];
    let asks: Vec<_> = questions.iter().map(|question| json!(["write", question])).collect();
    let mut mice = Vec::new();
    for modes in ["", "\x1b[?9h", "\x1b[?9l\x1b[?1000h", "\x1b[?1002h", "\x1b[?1003h", "\x1b[?1006h", "\x1b[?1006l\x1b[?1015h", "\x1b[?1015l\x1b[?1016h", "\x1b[?1016l\x1b[?1005h"] {
        mice.push(json!(["write", modes]));
        for (at, action) in ["Press", "Drag", "Release", "Move", "WheelUp", "WheelDown"].iter().enumerate() {
            let (button, modifiers) = [("Left", ""), ("Right", "S"), ("Middle", "CA")][at % 3];
            mice.push(json!(["mouse", action, button, modifiers, at * 20, at % 4]));
        }
        mice.push(json!(["mouse", "Drag", "Left", "", 250, 90]));
    }
    let typed = |text: &str| -> Vec<_> { text.chars().map(|c| json!(["key", "", c.to_string(), "press"])).collect() };
    let mut typing = vec![json!(["write", "$ "])];
    typing.extend(typed("ls -l"));
    typing.extend([json!(["key", "", "Enter", "press"]), json!(["interrupt"]), json!(["read_only", true])]);
    typing.extend(typed("no"));
    typing.extend([json!(["paste", "no"]), json!(["take_control"]), json!(["key", "C", "c", "press"]), json!(["return_control"])]);
    vec![
        case("questions of a program", (30, 5, 10), json!(asks)),
        case("questions while the user can't type", (30, 5, 10), json!([["read_only", true], ["write", "\x1b[6n"], ["focus", true], ["key", "", "a", "press"]])),
        case("more answers than allowed", (30, 5, 10), json!([
            ["write", "\x1b[c".repeat(5000)], ["write", "\x1b[6n"], ["wait", 1100], ["write", "\x1b[6n"],
        ])),
        case("mouse", (130, 40, 0), json!(mice)),
        case("typing", (30, 5, 10), json!(typing)),
        case("pastes", (30, 5, 10), json!([
            ["paste", "one"], ["paste", "a\nb\r\nc\td"], ["paste", "\x1b[201~x\x03\u{7f}é"], ["paste", ""], ["write", "\x1b[?2004h"], ["paste", "a\nb"],
            ["paste", "\x1b[201~evil\x1b\x08"], ["paste", ""], ["enter", "ls 'a"], ["submit"], ["write", "\x1b[?2004l"], ["enter", "pwd"],
        ])),
        case("focus", (30, 5, 10), json!([["focus", true], ["focus", false], ["write", "\x1b[?1004h"], ["focus", true], ["focus", true], ["focus", false]])),
        case("sizes for a program", (30, 5, 10), json!([["write", "\x1b[?2048h"], ["resize", 40, 6], ["write", "\x1b[?2048l"], ["resize", 20, 6]])),
        case("titles", (30, 5, 10), json!([
            ["write", "\x1b]0;one\x07"], ["write", latin("\x1b]2;zwei — é\x1b\\")], ["write", "\x1b]1;icon\x07"], ["write", "\x1b]2;a\tb\u{1}c\x07"], ["write", "\x1b]2;\x07"],
            ["write", "\x1b[22;0t\x1b]2;x\x07\x1b[23;0t"],
        ])),
        case("copies", (30, 5, 10), json!([
            ["write", "\x1b]52;c;aGVsbG8=\x07"], ["write", "\x1b]52;p;aGk=\x07\x1b]52;;Yg==\x07"], ["write", "\x1b]52;s;w6k=\x1b\\"], ["write", "\x1b]52;c;/w==\x07"],
            ["write", "\x1b]52;c;%%%\x07"], ["write", "\x1b]52;c;\x07"], ["write", "\x1b]52;q;aGk=\x07"],
        ])),
        case("progress", (30, 5, 10), json!([
            ["write", "\x1b]9;4;1;30\x07"], ["write", "\x1b]9;4;3\x07"], ["write", "\x1b]9;4;1;130\x07"], ["write", "\x1b]9;4;2;50\x07"], ["write", "\x1b]9;4;1;7\x07"],
            ["write", "\x1b]9;4;0\x07"], ["write", "\x1b]9;hello\x07"],
        ])),
    ]
}

fn lived() -> Vec<Value> {
    let mess = "\x1b[?1049h\x1b[2;3r\x1b[?6h\x1b[4h\x1b[?5h\x1b[?1000h\x1b[?1006h\x1b[?2004h\x1b[?1004h\x1b[>5u\x1b[?25l\x1b[3 q\x1b(0\x1b[1;31m\
                \x1b]8;;http://x\x1b\\\x1b]4;1;#123456\x07\x1b]11;#ffffff\x07\x1b]9;4;1;40\x07abc\x1b]0;half a ti";
    let many = (1..=12).map(|n| format!("old {n}\r\n")).collect::<String>();
    vec![
        case("a picture on hold", (20, 3, 0), json!([
            ["write", "a"], ["write", "\x1b[?2026hb"], ["write", "c"], ["write", "\x1b[?2026l"], ["write", "\x1b[?2026hd"], ["wait", 250],
            ["write", "\x1b[?2026$p"], ["write", "\x1b[?2026h\x1b[?2026h"], ["write", "\x1b[?2026l"],
        ])),
        case("a program that ends", (20, 4, 10), json!([
            ["write", "last words"], ["exit", 3], ["key", "", "a", "press"], ["take_control"], ["close", "Exited with 3"], ["ask"],
        ])),
        case("a program that is lost", (20, 4, 10), json!([["write", "a"], ["lose"], ["ask"]])),
        case("a program that gets stopped", (20, 4, 10), json!([["write", "a"], ["stop"], ["write", "b"], ["exit", 0], ["stop"], ["finish", 5]])),
        case("one after the other", (20, 4, 50), json!([
            ["write", many], ["exit", 0], ["close", "Done"], ["ask"], ["begin"], ["ask"], ["attach"], ["write", "\x1b[2J\x1b[Hnew a\r\n"], ["ask"],
            ["resize", 20, 8], ["ask"], ["write", many], ["wheel", -4], ["ask"], ["exit", 1], ["begin"], ["ask"],
        ])),
        case("what a program leaves on", (20, 4, 50), json!([
            ["write", "first\r\n"], ["write", mess], ["ask"], ["exit", 1], ["close", "Exited"], ["ask"], ["begin"], ["attach"], ["read_only", false],
            ["write", "\x1b[31mx\x1b[0my"], ["key", "", "Up", "press"], ["key", "C", "i", "press"], ["paste", "p"], ["focus", true], ["mouse", "Press", "Left", "", 1, 1],
        ])),
        case("a program that clears the history", (20, 3, 5), json!([
            ["write", many], ["begin"], ["attach"], ["write", "a\r\nb\r\n"], ["ask"], ["write", "\x1b[3J\x1b[2J\x1b[Hall new"], ["ask"], ["write", many], ["ask"],
        ])),
        case("output without a program", (20, 4, 10), json!([["feed", "one\ntwo é\n"], ["feed", "\x1b]0;fed\x07\x1b[6n\x1b]52;c;aGk=\x07"], ["finish", 4], ["ask"]])),
        case("a resize while a program prints", (12, 4, 30), json!([
            ["write", "\x1b[31mlong line that wr"], ["resize", 7, 3], ["write", "aps\r\nsecond \x1b["], ["resize", 15, 5], ["write", "1mbold\x1b]0;ti"], ["resize", 5, 2],
            ["write", "tle\x07"], ["ask"], ["resize", 20, 6], ["ask"],
        ])),
    ]
}

const PIECES: [&str; 74] = [
    "a", "word ", "a longer text that wraps around", "日本", "é", "e\u{301}", "👩‍👩‍👧", "\r\n", "\n", "\r", "\t", "\x08", "\x07", "\x0b", "\x0e", "\x0f", "\x7f", "\x18",
    "\x1b[H", "\x1b[3;4H", "\x1b[99;99H", "\x1b[A", "\x1b[2B", "\x1b[3C", "\x1b[D", "\x1b[5G", "\x1b[2d", "\x1b[J", "\x1b[1J", "\x1b[2J", "\x1b[3J", "\x1b[K", "\x1b[1K",
    "\x1b[2K", "\x1b[2L", "\x1b[M", "\x1b[2P", "\x1b[3@", "\x1b[2X", "\x1b[2S", "\x1b[T", "\x1b[4b", "\x1b[2;3r", "\x1b[r", "\x1bM", "\x1bD", "\x1bE", "\x1b7", "\x1b8",
    "\x1b[?1049h", "\x1b[?1049l", "\x1b[?47h", "\x1b[?47l", "\x1b[?6h", "\x1b[?6l", "\x1b[?7l", "\x1b[?7h", "\x1b[4h", "\x1b[4l", "\x1b[1;31m", "\x1b[7;42m", "\x1b[0m",
    "\x1b[38;5;99m", "\x1b[4:3m", "\x1b[6n", "\x1b[c", "\x1b]0;a title\x07", "\x1b]133;A\x07$ ", "\x1b[?25l", "\x1b[?25h", "\x1bc", "\x1b[!p", "\x1b(0q\x1b(B", "\x1b[",
];

fn random(number: u64) -> Value {
    let mut random = Random(number * 977 + 5);
    let size = (random.below(28) as u16 + 1, random.below(7) as u16 + 1, [0, 3, 20][random.below(3)]);
    let mut waiting: Vec<char> = Vec::new();
    let mut steps = Vec::new();
    for _ in 0..random.below(7) + 3 {
        for _ in 0..random.below(8) {
            waiting.extend(latin(random.pick(&PIECES)).chars());
        }
        if random.below(8) == 0 {
            waiting.extend((0..random.below(9)).map(|_| char::from(random.below(256) as u8)));
        }
        // What's left goes first next time, so a letter or a sequence can be cut anywhere.
        let cut = if random.below(3) == 0 { random.below(waiting.len() + 1) } else { waiting.len() };
        steps.push(json!(["write", waiting.drain(..cut).collect::<String>()]));
        steps.extend(match random.below(12) {
            0..=2 => vec![json!(["resize", random.below(30) + 1, random.below(8) + 1])],
            3 | 4 => vec![json!(["wheel", random.below(9) as i64 - 4])],
            5 => vec![json!(["scroll", random.below(20)])],
            6 => vec![json!(["key", "", "Up", "press"])],
            7 => vec![json!(["close", "The end"])],
            8 => vec![json!(["begin"]), json!(["attach"]), json!(["read_only", false])],
            _ => vec![],
        });
    }
    steps.push(json!(["ask"]));
    case(&format!("random {number}"), size, json!(steps))
}
