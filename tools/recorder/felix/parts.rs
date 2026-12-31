//! Records unit and differential fixtures for every felix-core module.
use felix_core::{
    CommentMode, Context, InsertEvent, Jumps, LastInsert, MacroKey, MacroRecorder, MacroReplay,
    Mode, Plan, Range, Registers, Selections, Session, Shell, SyntaxPairs, boundary, cell_width,
    detect_indent, matching_plain_bracket, open_line_site, parse_keys,
};
use ropey::{Rope, RopeSlice};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

fn write_jsonl(path: &Path, items: &[Value]) -> usize {
    let mut out = BufWriter::new(File::create(path).unwrap());
    for item in items {
        serde_json::to_writer(&mut out, item).unwrap();
        writeln!(out).unwrap();
    }
    out.flush().unwrap();
    println!(
        "  {}: {} records",
        path.file_name().unwrap().to_str().unwrap(),
        items.len()
    );
    items.len()
}

fn apply_edits(text: &str, plan: &Plan) -> String {
    let mut rope = Rope::from_str(text);
    for edit in plan.edits.iter().rev() {
        rope.remove(edit.start..edit.end);
        rope.insert(edit.start, &edit.insert);
    }
    rope.to_string()
}

fn plan_summary(source: &str, plan: &Plan) -> Value {
    let after = apply_edits(source, plan);
    let after_rope = Rope::from_str(&after);
    let sels = plan.selections(after_rope.slice(..));
    json!({
        "text": after,
        "mode": format!("{:?}", plan.next.mode),
        "history": format!("{:?}", plan.history),
        "ranges": sels.ranges().iter().map(|r| [r.anchor, r.head]).collect::<Vec<_>>(),
        "primary": sels.primary_index(),
        "message": plan.message,
        "edits": plan.edits.iter().map(|e| json!({"start": e.start, "end": e.end, "insert": e.insert})).collect::<Vec<_>>(),
        "host": plan.host.map(|h| format!("{h:?}")),
        "shell": plan.shell.as_ref().map(|(k, cmd)| json!([k.label(), cmd])),
        "save_jump": plan.save_jump.as_ref().map(|s| s.ranges().iter().map(|r| [r.anchor, r.head]).collect::<Vec<_>>()),
        "viewport_start": plan.viewport_start,
        "register_name": plan.register_name.to_string(),
        "register": plan.register,
        "search_name": plan.search_name.to_string(),
        "search": plan.search,
        "pending": plan.next.pending_keys(),
        "count": plan.next.count(),
    })
}

pub fn record_cell_width(out_dir: &Path) -> usize {
    let mut items = Vec::new();
    // 1. Run-length encoded widths across ALL 1,112,064 Unicode scalar values (single char).
    let mut run_start: Option<u32> = None;
    let mut run_end: u32 = 0;
    let mut run_width: usize = 0;
    let mut buf = [0u8; 4];
    for cp in 0u32..=0x10_FFFF {
        let Some(ch) = char::from_u32(cp) else {
            if let Some(s) = run_start.take() {
                items.push(json!({"kind": "scalar_range", "lo": s, "hi": run_end, "w": run_width}));
            }
            continue;
        };
        let w = cell_width(ch.encode_utf8(&mut buf), 0, 4);
        match run_start {
            Some(_) if w == run_width && cp == run_end + 1 => {
                run_end = cp;
            }
            Some(s) => {
                items.push(json!({"kind": "scalar_range", "lo": s, "hi": run_end, "w": run_width}));
                run_start = Some(cp);
                run_end = cp;
                run_width = w;
            }
            None => {
                run_start = Some(cp);
                run_end = cp;
                run_width = w;
            }
        }
    }
    if let Some(s) = run_start {
        items.push(json!({"kind": "scalar_range", "lo": s, "hi": run_end, "w": run_width}));
    }

    // 2. Run-length encoded widths for EVERY Unicode scalar followed by U+FE0F (emoji presentation).
    let mut fe0f_start: Option<u32> = None;
    let mut fe0f_end: u32 = 0;
    let mut fe0f_width: usize = 0;
    let mut sbuf = String::with_capacity(8);
    for cp in 0u32..=0x10_FFFF {
        let Some(ch) = char::from_u32(cp) else {
            if let Some(s) = fe0f_start.take() {
                items.push(json!({"kind": "fe0f_range", "lo": s, "hi": fe0f_end, "w": fe0f_width}));
            }
            continue;
        };
        sbuf.clear();
        sbuf.push(ch);
        sbuf.push('\u{FE0F}');
        let w = cell_width(&sbuf, 0, 4);
        match fe0f_start {
            Some(_) if w == fe0f_width && cp == fe0f_end + 1 => {
                fe0f_end = cp;
            }
            Some(s) => {
                items.push(json!({"kind": "fe0f_range", "lo": s, "hi": fe0f_end, "w": fe0f_width}));
                fe0f_start = Some(cp);
                fe0f_end = cp;
                fe0f_width = w;
            }
            None => {
                fe0f_start = Some(cp);
                fe0f_end = cp;
                fe0f_width = w;
            }
        }
    }
    if let Some(s) = fe0f_start {
        items.push(json!({"kind": "fe0f_range", "lo": s, "hi": fe0f_end, "w": fe0f_width}));
    }

    // 3. Explicit multi-char graphemes and tabs across columns/tab_widths.
    for col in [0usize, 1, 2, 3, 4, 7, 8, 15] {
        for tw in [0usize, 1, 2, 4, 8] {
            items.push(json!({
                "kind": "grapheme",
                "g": "\t",
                "col": col,
                "tw": tw,
                "w": cell_width("\t", col, tw),
            }));
        }
    }
    for g in [
        "",
        "a",
        "\0",
        "\r\n",
        "\u{00AD}",
        "\u{115F}",
        "e\u{0301}",
        "a\u{0301}\u{0327}",
        "世",
        "世\u{0301}",
        "😀",
        "❤️",
        "❤\u{FE0F}",
        "❤\u{FE0E}",
        "#\u{FE0F}\u{20E3}",
        "1\u{FE0F}\u{20E3}",
        "🇧🇷",
        "👨‍👩‍👧‍👦",
        "👩🏽‍💻",
        "नमस्ते",
        "स्ते",
        "\u{0CC0}",
        "\u{1B43}",
        "\u{200B}",
        "\u{FE0F}",
        "©\u{FE0F}",
        "™\u{FE0F}",
        "⚡\u{FE0F}",
        "☀\u{FE0F}",
        "☂\u{FE0F}",
    ] {
        items.push(json!({
            "kind": "grapheme",
            "g": g,
            "col": 0,
            "tw": 4,
            "w": cell_width(g, 0, 4),
        }));
    }

    write_jsonl(&out_dir.join("cell_width.jsonl"), &items)
}

pub fn record_boundary(out_dir: &Path) -> usize {
    let mut items = Vec::new();
    let samples = [
        "",
        "abc",
        "a\r\nb\nc\rd",
        "e\u{0301}x\u{0301}\u{0327}y",
        "🇧🇷🇺🇸🇦",
        "👨‍👩‍👧‍👦👩🏽‍💻",
        "नमस्ते दुनिया\n",
        "\u{094D}ते दु",
        "অ্যাপ",
        "\u{094D}ক্ষ্ম",
        "a\u{200D}b\u{FE0F}c",
        "가나다\u{1100}\u{1161}\u{11A8}",
        &"🇧🇷e\u{0301}👩‍💻\r\n".repeat(120),
        &"नमस्ते क्षत्रिय\n".repeat(120),
    ];
    for text in samples {
        let rope = Rope::from_str(text);
        let slice = rope.slice(..);
        let len = slice.len_chars();
        // For short strings check every index; for large ropes check sampled + cluster edges.
        if len <= 64 {
            let fwd: Vec<usize> = (0..=len).map(|i| boundary(slice, i, true)).collect();
            let bwd: Vec<usize> = (0..=len).map(|i| boundary(slice, i, false)).collect();
            items.push(json!({"kind": "all", "text": text, "fwd": fwd, "bwd": bwd}));
        } else {
            let mut clusters = Vec::new();
            let mut pos = 0;
            while pos < len {
                let next = boundary(slice, pos, true);
                assert_eq!(boundary(slice, next, false), pos);
                clusters.push(next);
                pos = next;
            }
            items.push(json!({"kind": "clusters", "text": text, "stops": clusters}));
        }
    }
    write_jsonl(&out_dir.join("boundary.jsonl"), &items)
}

pub fn record_detect_indent(out_dir: &Path) -> usize {
    let samples = [
        "",
        "no indent\nstill none\n",
        "fn main() {\n    let a = 1;\n    let b = 2;\n}\n",
        "fn main() {\n  let a = 1;\n  if true {\n    let b = 2;\n  }\n}\n",
        "fn main() {\n\tlet a = 1;\n\t\tlet b = 2;\n}\n",
        "a\n  b\n    c\n      d\n\te\n",
        "a\n  b\n    c\n\td\n\t\te\n",
        "a\n   b\n\n    \n      c\n",
        "a\n  b\n    ",
        &format!("a\n{}b\n", " ".repeat(257)),
        &format!("a\n{}b\n", " ".repeat(16)),
        &format!("a\n{}b\n", " ".repeat(17)),
        "a\r\n  b\r\n    c\r\n",
        "a\n\u{00a0}b\n  c\n",
        "a\n  \t\n  b\n",
    ];
    let items: Vec<Value> = samples
        .iter()
        .map(|text| {
            let rope = Rope::from_str(text);
            json!({"text": text, "indent": detect_indent(rope.slice(..))})
        })
        .collect();
    write_jsonl(&out_dir.join("detect_indent.jsonl"), &items)
}

pub fn record_increment(out_dir: &Path) -> usize {
    let mut items = Vec::new();
    let cases: &[(&str, &str, Option<usize>)] = &[
        // Decimal signed, unsigned, zero-padded, grouped, overflow
        ("0", "<c-a>", None),
        ("0", "<c-x>", None),
        ("-1", "<c-a>", None),
        ("-1", "<c-x>", None),
        ("+42", "<c-a>", None),
        ("+1", "<c-x>", Some(5)),
        ("007", "<c-a>", None),
        ("000", "<c-x>", None),
        ("-005", "<c-a>", Some(10)),
        ("-005", "<c-a>", Some(5)),
        ("-005", "<c-x>", Some(5)),
        ("0099", "<c-a>", None),
        ("1_000", "<c-a>", None),
        ("9_999", "<c-a>", None),
        ("999_999", "<c-a>", None),
        ("1_000", "<c-x>", None),
        ("00_009", "<c-a>", None),
        ("1_23_456", "<c-a>", Some(999_000)),
        ("100_", "<c-a>", None),
        ("170141183460469231731687303715884105727", "<c-a>", Some(5)),
        ("-170141183460469231731687303715884105728", "<c-x>", Some(5)),
        // Hex, bin, oct, case preservation, u128 domain
        ("0x00", "<c-a>", None),
        ("0x01", "<c-x>", Some(5)),
        ("0x0f", "<c-a>", None),
        ("0x0F", "<c-a>", None),
        ("0xAbC", "<c-a>", None),
        ("0xaBc", "<c-a>", None),
        ("0xFF_FF", "<c-a>", None),
        ("0x80000000000000000000000000000000", "<c-a>", None),
        ("0xffffffffffffffffffffffffffffffff", "<c-a>", None),
        ("0b0101", "<c-a>", None),
        ("0b1111_1111", "<c-a>", None),
        ("0b0001", "<c-x>", Some(5)),
        ("0o07", "<c-a>", None),
        ("0o77_77", "<c-a>", None),
        ("0o01", "<c-x>", Some(5)),
        ("0X10", "<c-a>", None),
        ("abc", "<c-a>", None),
        ("", "<c-a>", None),
        // DateTime formats (minutes)
        ("2024-02-28 23:59:00", "<c-a>", None),
        ("2024-02-29 23:59:59", "<c-a>", None),
        ("2023-02-28 23:59:00", "<c-a>", None),
        ("2024-03-01 00:00:00", "<c-x>", None),
        ("2024/12/31 23:59:30", "<c-a>", None),
        ("2025/01/01 00:00:30", "<c-x>", None),
        ("2024-02-28 23:59", "<c-a>", Some(1441)),
        ("2024/02/28 23:59", "<c-a>", None),
        ("0000-01-01 00:00:00", "<c-x>", None),
        ("9999-12-31 23:59:00", "<c-a>", None),
        // Date formats (days)
        ("2024-02-28", "<c-a>", None),
        ("2024-02-29", "<c-a>", None),
        ("2023-02-28", "<c-a>", None),
        ("2000-02-28", "<c-a>", None),
        ("1900-02-28", "<c-a>", None),
        ("2024-01-01", "<c-x>", None),
        ("2024/12/31", "<c-a>", None),
        ("Thu Feb 29 2024", "<c-a>", None),
        ("Fri Mar 01 2024", "<c-x>", None),
        ("Mon Feb 29 2024", "<c-a>", None), // wrong weekday!
        ("29-Feb-2024", "<c-a>", None),
        ("01-Jan-2024", "<c-x>", None),
        ("2024 Feb 28", "<c-a>", Some(2)),
        ("Feb 28, 2024", "<c-a>", Some(2)),
        ("Dec 31, 2024", "<c-a>", None),
        ("0000-01-01", "<c-x>", None),
        ("9999-12-31", "<c-a>", None),
        ("2023-02-29", "<c-a>", None), // invalid leap day
        ("2024-13-01", "<c-a>", None),
        ("2024-00-01", "<c-a>", None),
        ("2024-04-31", "<c-a>", None),
        // Time formats (minutes, wrapping 24h)
        ("23:59:59", "<c-a>", None),
        ("00:00:00", "<c-x>", None),
        ("23:59", "<c-a>", None),
        ("00:00", "<c-x>", None),
        ("11:59:30 AM", "<c-a>", None),
        ("12:00:30 PM", "<c-x>", None),
        ("11:59:00 PM", "<c-a>", None),
        ("12:00:00 AM", "<c-x>", None),
        ("1:05 AM", "<c-x>", Some(10)),
        ("12:30 pm", "<c-a>", Some(60)),
        ("11:59 am", "<c-a>", None),
        ("01:05 AM", "<c-a>", None), // leading zero fails exact roundtrip on %-I!
        ("11:59:00 pm", "<c-a>", None),
        ("12:00:00 am", "<c-x>", None),
        ("24:00:00", "<c-a>", None),
    ];
    for &(source, key, count) in cases {
        let rope = Rope::from_str(source);
        let len = rope.len_chars();
        let sel = Selections::single(rope.slice(..), Range { anchor: 0, head: len });
        let mut session = Session::default();
        let ctx = Context::default();
        if let Some(c) = count {
            for ch in c.to_string().chars() {
                session.push_count_digit(ch);
            }
        }
        let plan = session.plan(rope.slice(..), &sel, key, &ctx);
        items.push(json!({
            "kind": "single",
            "source": source,
            "key": key,
            "count": count,
            "result": apply_edits(source, &plan),
            "changed": !plan.edits.is_empty(),
        }));
    }
    // Multi-selection with "#" register (sequential increment)
    {
        let source = "10 10 10\n";
        let rope = Rope::from_str(source);
        let sel = Selections::new(
            rope.slice(..),
            vec![
                Range { anchor: 0, head: 2 },
                Range { anchor: 3, head: 5 },
                Range { anchor: 6, head: 8 },
            ],
            0,
        )
        .unwrap();
        let ctx = Context::default();
        let s1 = Session::default().plan(rope.slice(..), &sel, "\"", &ctx).next;
        let s2 = s1.plan(rope.slice(..), &sel, "#", &ctx).next;
        let plan = s2.plan(rope.slice(..), &sel, "<c-a>", &ctx);
        items.push(json!({
            "kind": "multi_hash",
            "source": source,
            "key": "<c-a>",
            "result": plan_summary(source, &plan),
        }));
    }
    write_jsonl(&out_dir.join("increment.jsonl"), &items)
}

pub fn record_comments(out_dir: &Path) -> usize {
    let mut items = Vec::new();
    let cases: &[(&str, &[(usize, usize)], usize, &str, Option<&str>, &[(&str, &str)])] = &[
        ("alpha\nbeta\n", &[(0, 11)], 0, "Auto", Some("//"), &[]),
        ("// alpha\n// beta\n", &[(0, 17)], 0, "Auto", Some("//"), &[]),
        ("  alpha\n    beta\n\n", &[(0, 18)], 0, "Line", Some("#"), &[]),
        ("# a\n    # b\n", &[(0, 12)], 0, "Line", Some("#"), &[]),
        ("#a\n# b\n", &[(0, 7)], 0, "Line", Some("#"), &[]),
        ("alpha\nbeta\n", &[(0, 5), (6, 10)], 0, "Block", Some("//"), &[("/*", "*/")]),
        ("/* alpha */\n/* beta */\n", &[(0, 11), (12, 22)], 0, "Block", Some("//"), &[("/*", "*/")]),
        ("/*alpha*/\n", &[(0, 9)], 0, "Block", None, &[("/*", "*/")]),
        ("alpha\nbeta\n", &[(0, 11)], 0, "Auto", None, &[("<!--", "-->")]),
        ("<!-- alpha -->\n<!-- beta -->\n", &[(0, 29)], 0, "Auto", None, &[("<!--", "-->")]),
        ("<!-- alpha\nbeta -->\n", &[(0, 20)], 0, "Auto", None, &[("<!--", "-->")]),
        ("alpha\nbeta\n", &[(0, 11)], 0, "Line", None, &[("/*", "*/")]),
        ("/* alpha */\n/* beta */\n", &[(0, 23)], 0, "Line", None, &[("/*", "*/")]),
        ("alpha\n", &[(0, 6)], 0, "Auto", None, &[]),
        ("alpha\n", &[(0, 6)], 0, "Block", None, &[]),
        ("/** a **/\n", &[(0, 9)], 0, "Block", None, &[("/*", "*/"), ("/**", "**/")]),
        ("  alpha\r\n    βeta\r\n\r\n", &[(0, 21)], 0, "Line", Some("//"), &[]),
    ];
    for &(source, ranges, primary, mode_name, line, pairs) in cases {
        let rope = Rope::from_str(source);
        let sel = Selections::new(
            rope.slice(..),
            ranges.iter().map(|&(a, h)| Range { anchor: a, head: h }).collect(),
            primary,
        )
        .unwrap();
        let mode = match mode_name {
            "Auto" => CommentMode::Auto,
            "Line" => CommentMode::Line,
            "Block" => CommentMode::Block,
            _ => unreachable!(),
        };
        let plan = Session::default().toggle_comments(rope.slice(..), &sel, mode, line, pairs);
        items.push(json!({
            "source": source,
            "ranges": ranges.iter().map(|&(a, h)| [a, h]).collect::<Vec<_>>(),
            "primary": primary,
            "mode": mode_name,
            "line": line,
            "pairs": pairs.iter().map(|&(l, r)| [l, r]).collect::<Vec<_>>(),
            "result": plan_summary(source, &plan),
        }));
    }
    write_jsonl(&out_dir.join("comments.jsonl"), &items)
}

pub fn record_shell(out_dir: &Path) -> usize {
    let mut items = Vec::new();
    // 1. shell_result across all 5 Shell variants + error cases
    let doc = "cat dog\ncat elf\n";
    let rope = Rope::from_str(doc);
    let sel = Selections::new(
        rope.slice(..),
        vec![Range { anchor: 0, head: 3 }, Range { anchor: 8, head: 11 }],
        1,
    )
    .unwrap();
    let result_cases: &[(&str, Vec<Option<String>>)] = &[
        ("Pipe", vec![Some("CAT".into()), Some("DOG".into())]),
        ("Pipe", vec![Some("CAT".into()), None]),
        ("Pipe", vec![Some("CAT".into())]),
        ("PipeTo", vec![Some("ignored".into()), Some("ignored".into())]),
        ("Insert", vec![Some("[".into()), Some("(".into())]),
        ("Append", vec![Some("]".into()), Some(")".into())]),
        ("Keep", vec![Some("".into()), None]),
        ("Keep", vec![None, Some("".into())]),
        ("Keep", vec![None, None]),
    ];
    for (kind_name, outputs) in result_cases {
        let kind = match *kind_name {
            "Pipe" => Shell::Pipe,
            "PipeTo" => Shell::PipeTo,
            "Insert" => Shell::Insert,
            "Append" => Shell::Append,
            "Keep" => Shell::Keep,
            _ => unreachable!(),
        };
        let plan = Session::default().shell_result(&sel, kind, outputs);
        items.push(json!({
            "kind": "result",
            "source": doc,
            "ranges": [[0, 3], [8, 11]],
            "primary": 1,
            "shell_kind": kind_name,
            "outputs": outputs,
            "result": plan_summary(doc, &plan),
        }));
    }
    // 2. Shell prompt key interaction, history, completion, <c-s>, <c-r>
    {
        let source = "hello world\n";
        let rope = Rope::from_str(source);
        let sel = Selections::single(rope.slice(..), Range::at(rope.slice(..), 0));
        let mut session = Session::default();
        let mut registers = Registers::default();
        registers.write('|', vec!["tr a-z A-Z".into(), "sort".into()]);
        registers.write('a', vec!["rev".into()]);
        let steps = [
            "|", "<up>", "<down>", "<c-u>", "<c-s>", " ", "<c-r>", "a", "<enter>",
            "!", "<enter>",
            "$", "t", "r", "<esc>",
        ];
        let mut trace = Vec::new();
        for key in steps {
            let values = session
                .register_to_read(key)
                .filter(|n| registers.exists(*n))
                .map(|n| registers.read(n, rope.slice(..), &sel, "~/a.txt"));
            let ctx = Context {
                register: values.as_deref(),
                ..Default::default()
            };
            let plan = session.plan(rope.slice(..), &sel, key, &ctx);
            if let Some(q) = &plan.search {
                registers.push_query(plan.search_name, q.clone());
            }
            session = plan.next;
            let prompt = session.prompt().map(|(label, line, cursor)| {
                json!({"label": label, "line": line, "cursor": cursor})
            });
            trace.push(json!({
                "key": key,
                "prompt": prompt,
                "shell": plan.shell.as_ref().map(|(k, c)| json!([k.label(), c])),
                "search_name": plan.search_name.to_string(),
                "search": plan.search,
            }));
        }
        items.push(json!({"kind": "prompt_trace", "source": source, "trace": trace}));
    }
    write_jsonl(&out_dir.join("shell.jsonl"), &items)
}

pub fn record_typed(out_dir: &Path) -> usize {
    let mut items = Vec::new();
    let source = "banana\nApple\ncherry\n";
    let rope = Rope::from_str(source);
    let multi = Selections::new(
        rope.slice(..),
        vec![
            Range { anchor: 0, head: 6 },
            Range { anchor: 7, head: 12 },
            Range { anchor: 13, head: 19 },
        ],
        1,
    )
    .unwrap();
    let single = Selections::single(rope.slice(..), Range { anchor: 0, head: 6 });
    let mut select_session = Session::default();
    select_session.mode = Mode::Select;

    for (rev, ins) in [(false, false), (true, false), (false, true), (true, true)] {
        let plan = select_session.sort_selections(rope.slice(..), &multi, rev, ins);
        items.push(json!({
            "kind": "sort",
            "source": source,
            "ranges": [[0, 6], [7, 12], [13, 19]],
            "primary": 1,
            "mode": "Select",
            "reverse": rev,
            "insensitive": ins,
            "result": plan_summary(source, &plan),
        }));
    }
    let single_plan = Session::default().sort_selections(rope.slice(..), &single, false, false);
    items.push(json!({
        "kind": "sort",
        "source": source,
        "ranges": [[0, 6]],
        "primary": 0,
        "mode": "Normal",
        "reverse": false,
        "insensitive": false,
        "result": plan_summary(source, &single_plan),
    }));
    let rep_ok = select_session.replace_each_selection(
        &multi,
        vec!["ONE".into(), "TWO".into(), "THREE".into()],
    );
    items.push(json!({
        "kind": "replace_each",
        "source": source,
        "ranges": [[0, 6], [7, 12], [13, 19]],
        "primary": 1,
        "mode": "Select",
        "fragments": ["ONE", "TWO", "THREE"],
        "result": plan_summary(source, &rep_ok),
    }));
    let rep_mismatch = select_session.replace_each_selection(&multi, vec!["ONLY_ONE".into()]);
    items.push(json!({
        "kind": "replace_each",
        "source": source,
        "ranges": [[0, 6], [7, 12], [13, 19]],
        "primary": 1,
        "mode": "Select",
        "fragments": ["ONLY_ONE"],
        "result": plan_summary(source, &rep_mismatch),
    }));
    write_jsonl(&out_dir.join("typed.jsonl"), &items)
}

struct MockSyntaxPairs {
    closest_result: Option<(usize, usize)>,
    matching_result: Option<usize>,
}

impl SyntaxPairs for MockSyntaxPairs {
    fn closest(&self, _text: RopeSlice<'_>, _range: Range, _count: usize) -> Option<(usize, usize)> {
        self.closest_result
    }
    fn matching(&self, _text: RopeSlice<'_>, _position: usize) -> Option<usize> {
        self.matching_result
    }
}

pub fn record_units(out_dir: &Path) -> usize {
    let mut items = Vec::new();

    // 1. MacroKey parse & notation
    for token in [
        "a", "A", "-", "space", "minus", "lt", "gt", "é", "界",
        "F1", "F12", "F24", "F0", "F25", "Fxx",
        "ret", "tab", "esc", "backspace", "del", "ins",
        "left", "right", "up", "down", "home", "end", "pageup", "pagedown",
        "S-a", "S-A", "C-a", "A-a", "Meta-a", "Cmd-a", "Win-S-r",
        "Meta-S-A-C-ret", "S-tab", "A-C-ret", "Meta-S-界",
        "C-C-x", "X-a", "C--", "unknown",
    ] {
        match MacroKey::parse(token) {
            Ok(k) => items.push(json!({"kind": "macro_key", "token": token, "ok": k.notation()})),
            Err(e) => items.push(json!({"kind": "macro_key", "token": token, "err": e})),
        }
    }

    // 2. parse_keys
    for notation in [
        "", "ifoo<esc><A-s>", "é<lt><gt><space><minus><A-C-ret><F24><S-tab><Meta-S-界>",
        "lr<", "lr>", "lr<F25>", "lr<C-C-x>", "lr<unknown>", "<Win-S-r>",
    ] {
        match parse_keys(notation) {
            Ok(ks) => items.push(json!({
                "kind": "parse_keys",
                "notation": notation,
                "ok": ks.iter().map(|k| k.notation()).collect::<Vec<_>>(),
            })),
            Err(e) => items.push(json!({"kind": "parse_keys", "notation": notation, "err": e})),
        }
    }

    // 3. MacroRecorder & MacroReplay
    {
        let mut rec = MacroRecorder::default();
        let r0 = rec.register();
        let t1 = rec.toggle('a');
        let r1 = rec.register();
        rec.record(|| MacroKey::parse("i").unwrap());
        rec.record(|| MacroKey::parse("S-a").unwrap());
        rec.record(|| MacroKey::parse("esc").unwrap());
        rec.record(|| MacroKey::parse("Q").unwrap()); // stopping key
        let t2 = rec.toggle('a');
        let r2 = rec.register();
        items.push(json!({
            "kind": "macro_recorder",
            "r0": r0, "t1": t1, "r1": r1, "t2": t2, "r2": r2,
        }));
    }
    {
        let mut replay = MacroReplay::default();
        let e_empty = replay.start('a', None, 1).err();
        let e_bad = replay.start('a', Some(&["<bad>".into()]), 1).err();
        replay.start('a', Some(&["q".into()]), usize::MAX).unwrap();
        let k1 = replay.next_key(3).unwrap().map(|k| k.notation());
        replay.start('b', Some(&["l".into()]), 2).unwrap();
        let k2 = replay.next_key(3).unwrap().map(|k| k.notation());
        let k3 = replay.next_key(3).unwrap().map(|k| k.notation());
        let e_rec = replay.start('b', Some(&["l".into()]), 1).err();
        let e_lim = replay.next_key(3).err();
        let active_after = replay.active();
        items.push(json!({
            "kind": "macro_replay",
            "e_empty": e_empty, "e_bad": e_bad,
            "k1": k1, "k2": k2, "k3": k3,
            "e_rec": e_rec, "e_lim": e_lim, "active_after": active_after,
        }));
    }

    // 4. Jumps (save, dedup, cap 30, navigate back/forward, rebase, forget)
    {
        let rope = Rope::from_str("0123456789abcdefghijklmnopqrstuvwxyz\n");
        let t = rope.slice(..);
        let mut jumps: Jumps<u32> = Jumps::default();
        for i in 0..32usize {
            jumps.save(if i % 2 == 0 { 1 } else { 2 }, &Selections::single(t, Range::at(t, i)));
        }
        // Duplicate at top ignored
        jumps.save(2, &Selections::single(t, Range::at(t, 31)));
        let cur = Selections::single(t, Range::at(t, 35));
        let nav1 = jumps.navigate(1, &cur, false, 1).map(|(d, s)| json!([d, s.primary().anchor, s.primary().head]));
        let nav2 = jumps.navigate(1, &cur, false, 5).map(|(d, s)| json!([d, s.primary().anchor, s.primary().head]));
        let nav3 = jumps.navigate(1, &cur, true, 2).map(|(d, s)| json!([d, s.primary().anchor, s.primary().head]));
        let nav_oob = jumps.navigate(1, &cur, true, 100).map(|(d, s)| json!([d, s.primary().anchor, s.primary().head]));
        jumps.forget(2);
        let nav_after_forget = jumps.navigate(1, &cur, false, 1).map(|(d, s)| json!([d, s.primary().anchor, s.primary().head]));
        items.push(json!({
            "kind": "jumps",
            "nav1": nav1, "nav2": nav2, "nav3": nav3, "nav_oob": nav_oob, "nav_after_forget": nav_after_forget,
        }));
    }

    // 5. Registers
    {
        let rope = Rope::from_str("foo bar baz\n");
        let t = rope.slice(..);
        let sel = Selections::new(t, vec![Range { anchor: 0, head: 3 }, Range { anchor: 4, head: 7 }], 0).unwrap();
        let mut regs = Registers::default();
        regs.write('a', vec!["one".into(), "two".into()]);
        regs.write('_', vec!["ignored".into()]);
        regs.push_query('/', "first".into());
        regs.push_query('/', "second".into());
        regs.push_query('a', "zero".into());
        regs.push_query('_', "ignored".into());
        let mut previews: Vec<_> = regs.previews().map(|(c, s)| json!([c.to_string(), s])).collect();
        previews.sort_by(|a, b| a[0].as_str().cmp(&b[0].as_str()));
        items.push(json!({
            "kind": "registers",
            "exists": (['_', '#', '.', '%', '/', 'a', 'z'].iter().map(|&c| regs.exists(c)).collect::<Vec<_>>()),
            "read_underscore": regs.read('_', t, &sel, "doc.rs").to_vec(),
            "read_hash": regs.read('#', t, &sel, "doc.rs").to_vec(),
            "read_dot": regs.read('.', t, &sel, "doc.rs").to_vec(),
            "read_percent": regs.read('%', t, &sel, "doc.rs").to_vec(),
            "read_slash": regs.read('/', t, &sel, "doc.rs").to_vec(),
            "read_a": regs.read('a', t, &sel, "doc.rs").to_vec(),
            "read_z": regs.read('z', t, &sel, "doc.rs").to_vec(),
            "search_history": regs.search_history(),
            "previews": previews,
        }));
    }

    // 6. matching_plain_bracket
    for (source, pos) in [
        ("(a (b) c)", 0usize),
        ("(a (b) c)", 8),
        ("(a (b) c)", 3),
        ("(a (b) c)", 5),
        ("(a (b) c)", 1),
        ("「hello」", 0),
        ("「hello」", 6),
        ("«[{(x)}]»", 0),
        ("«[{(x)}]»", 8),
        ("(", 0),
    ] {
        let rope = Rope::from_str(source);
        items.push(json!({
            "kind": "match_bracket",
            "source": source,
            "pos": pos,
            "match": matching_plain_bracket(rope.slice(..), pos),
        }));
    }

    // 7. open_line_site
    for (source, a, h, below) in [
        ("one\ntwo\n", 0usize, 1usize, true),
        ("one\ntwo\n", 0, 1, false),
        ("one\ntwo\n", 4, 5, false),
        ("one\ntwo\n", 4, 5, true),
        ("one\r\ntwo\r\n", 0, 1, true),
        ("one\r\ntwo\r\n", 5, 6, false),
        ("one\ntwo", 0, 7, true),
        ("", 0, 0, true),
        ("", 0, 0, false),
    ] {
        let rope = Rope::from_str(source);
        let (site, at_top) = open_line_site(rope.slice(..), Range { anchor: a, head: h }, below);
        items.push(json!({
            "kind": "open_line_site",
            "source": source,
            "range": [a, h],
            "below": below,
            "site": site,
            "at_top": at_top,
        }));
    }

    // 8. Selections.pointer, rebase, completion_ranges
    {
        let rope = Rope::from_str("é βabcd ab xyz");
        let t = rope.slice(..);
        let sels = Selections::new(t, [1, 7, 10, 14].map(|p| Range::at(t, p)).to_vec(), 2).unwrap();
        let (ranges, retained) = sels.completion_ranges(t, 8..10);
        items.push(json!({
            "kind": "completion_ranges",
            "source": "é βabcd ab xyz",
            "initial": sels.ranges().iter().map(|r| [r.anchor, r.head]).collect::<Vec<_>>(),
            "primary": sels.primary_index(),
            "replaced": [8, 10],
            "edits": ranges.iter().map(|r| [r.start, r.end]).collect::<Vec<_>>(),
            "retained": retained.ranges().iter().map(|r| [r.anchor, r.head]).collect::<Vec<_>>(),
            "retained_primary": retained.primary_index(),
        }));
    }
    {
        let rope = Rope::from_str("abcdef\n");
        let t = rope.slice(..);
        let s0 = Selections::single(t, Range::at(t, 2));
        let s1 = s0.pointer(t, 5, true, false, false);
        let s2 = s1.pointer(t, 0, false, true, false);
        let s3 = s2.pointer(t, 3, false, false, true);
        items.push(json!({
            "kind": "pointer",
            "source": "abcdef\n",
            "s1": s1.ranges().iter().map(|r| [r.anchor, r.head]).collect::<Vec<_>>(),
            "s2": s2.ranges().iter().map(|r| [r.anchor, r.head]).collect::<Vec<_>>(),
            "s2_primary": s2.primary_index(),
            "s3": s3.ranges().iter().map(|r| [r.anchor, r.head]).collect::<Vec<_>>(),
            "s3_primary": s3.primary_index(),
        }));
    }

    // 9. Context-driven insert features: insert_origin blank line restore, comment_tokens, newline_indents, SyntaxPairs
    {
        let origin = Rope::from_str("fn main() {\n    let x = 1;\n}\n");
        let current = Rope::from_str("fn main() {\n    let x = 1;\n    \n}\n");
        let sel = Selections::single(current.slice(..), Range { anchor: 31, head: 31 });
        let mut session = Session::default();
        session.mode = Mode::Insert;
        let ctx = Context {
            insert_origin: Some(origin.slice(..)),
            ..Default::default()
        };
        let plan = session.plan(current.slice(..), &sel, "<esc>", &ctx);
        items.push(json!({
            "kind": "insert_origin_restore",
            "origin": origin.to_string(),
            "current": current.to_string(),
            "result": plan_summary(&current.to_string(), &plan),
        }));
    }
    {
        let source = "  // hello\n";
        let rope = Rope::from_str(source);
        let sel = Selections::single(rope.slice(..), Range::at(rope.slice(..), 4));
        let ctx = Context {
            comment_tokens: &["//", "///"],
            ..Default::default()
        };
        let plan_o = Session::default().plan(rope.slice(..), &sel, "o", &ctx);
        let mut ins = Session::default();
        ins.mode = Mode::Insert;
        let sel_end = Selections::single(rope.slice(..), Range { anchor: 10, head: 10 });
        let plan_enter = ins.plan(rope.slice(..), &sel_end, "<enter>", &ctx);
        items.push(json!({
            "kind": "comment_continuation",
            "source": source,
            "open_o": plan_summary(source, &plan_o),
            "enter": plan_summary(source, &plan_enter),
        }));
    }
    {
        let source = "fn f() {\n    x\n}\n";
        let rope = Rope::from_str(source);
        let sel = Selections::single(rope.slice(..), Range::at(rope.slice(..), 3));
        let mock = MockSyntaxPairs {
            closest_result: Some((7, 15)),
            matching_result: Some(15),
        };
        let ctx = Context {
            syntax_pairs: Some(&mock),
            ..Default::default()
        };
        let s_m = Session::default().plan(rope.slice(..), &sel, "m", &ctx).next;
        let p_mm = s_m.plan(rope.slice(..), &sel, "m", &ctx);
        let s_mi = s_m.plan(rope.slice(..), &sel, "i", &ctx).next;
        let uses_mim = s_mi.uses_syntax_pairs("m");
        let p_mim = s_mi.plan(rope.slice(..), &sel, "m", &ctx);
        items.push(json!({
            "kind": "syntax_pairs",
            "source": source,
            "uses_mim": uses_mim,
            "mm": plan_summary(source, &p_mm),
            "mim": plan_summary(source, &p_mim),
        }));
    }

    // 10. LastInsert + CompletionChange
    {
        let mut recipe = LastInsert::default();
        recipe.record("i", Mode::Normal, Mode::Insert);
        recipe.record_completion(&[0..1, 1..3, 5..6], 1, "λ");
        let text = Rope::from_str("😀 café\n");
        let sels = Selections::new(
            text.slice(..),
            vec![Range::at(text.slice(..), 0), Range::at(text.slice(..), 4)],
            1,
        )
        .unwrap();
        let step = recipe.replay(1).nth(1).unwrap();
        let InsertEvent::Completion(change) = step.event else { unreachable!() };
        let plan = Session::default().replay_completion(text.slice(..), &sels, change);
        items.push(json!({
            "kind": "completion_repeat",
            "source": "😀 café\n",
            "result": plan_summary("😀 café\n", &plan),
        }));
    }

    write_jsonl(&out_dir.join("units.jsonl"), &items)
}
