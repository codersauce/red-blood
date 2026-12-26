//! What red decides about an agent's command before it runs in a terminal. The functions are red's own: its file
//! `agent_tools/terminal.rs` as it is, and the part of `codex/terminal.rs` that needs neither Codex nor the clock.
use serde_json::{json, Value};

use crate::random::Random;

pub mod codex {
    use serde_json::Value;

    use crate::agent_tools::terminal as tools;

    include!("codex_rules.rs");

    pub fn commands(script: &str) -> Option<Vec<Vec<String>>> {
        plain_commands(script)
    }

    /// `thread` is Codex's answer that starts a conversation.
    pub fn decision(thread: &Value, script: &str, verdict: &str) -> [String; 2] {
        let verdict = match verdict {
            "clear" => Verdict::Clear,
            "unknown" => Verdict::Unknown,
            "prompt" => Verdict::Prompt,
            _ => Verdict::Forbidden,
        };
        match settings(thread, &thread["sandbox"]).decide(script, verdict) {
            Decision::Run => ["run".into(), String::new()],
            Decision::Ask(reason) => ["ask".into(), reason.into()],
            Decision::Refuse(reason) => ["refuse".into(), reason],
        }
    }
}

const FIXED: [&str; 82] = [
    "", " ", "\n", "cargo test --all", "cd a && make | tee 'my log'; ls || true", "cargo test --features=a \"b;c\"",
    "cargo test 2>&1", "X=1 make", "make X=1", "if true; then curl x; fi", "while true; do curl x; done", "not curl x",
    "echo if then", "make &", "make |& tee", "make &&& x", "make ||| x", "make || | x", "echo $HOME", "echo \"$HOME\"",
    "echo '$HOME'", "echo `id`", "(cd a)", "ls *.rs", "ls '*.rs'", "a\nb", "a \\; b", "a &&", "&& a", "a ;", "a ; ; b",
    "echo 'open", "echo \"open", "''", "'' a", "\"\" a", "a ''", "a'b'c", "a\"b\"c d", "'if' x", "i'f' x", "a\tb", "a\u{a0}b",
    "a\u{b}b", "a\u{3000}b", "a#b", "a '#b'", "\"a!b\"", "'a!b'", "'a\\b'", "\"a'b\"", "'a\"b'", "'a\nb' c", "é 日本",
    "rm -rf x", "rm -r -f x", "/bin/rm --force x", "make && rm -fr x", "echo $(sudo id)", "bash -c 'rm -f x'", "sudo ls",
    "doas ls", "/usr/bin/sudo ls", "sudoku", "rm x", "cargo rm serde", "cargo rm -f serde", "farm -f", "ls -f", "rm -r x",
    "rm -- -f", "rm x -F", "rm --forced", "rm -\u{e9}f", "echo \u{1b}[2K", "echo \u{202e}fr", "a\rb", "a\u{7f}b", "a\u{85}b",
    "a\u{2066}b", "a\u{2028}b", "=x",
];
const PIECES: [&str; 48] = [
    "a", "make", "rm", "-f", "-rf", "--force", "-r", "sudo", "if", "then", "in", "time", "X=1", "x/y", "/bin/rm", "é",
    " ", " ", " ", " ", " ", "  ", "\t", "\n", "\n\n", "\r\n", ";", ";", "|", "||", "&&", "&", "'", "'", "\"", "\"", "\\",
    "$", "`", "!", "#", "=", "^", "(", ")", "*", "\u{1b}", "\u{202d}",
];
const PLAIN: [&str; 17] = [
    "a", "make ", "rm ", " -f", "é", " ", " ", " x", " y=1", " 'b c'", " \"d;e\"", "; ", " | ", " || ", " && ", "\t", " then",
];

fn scripts() -> Vec<String> {
    let mut random = Random(33);
    let mut all: Vec<String> = FIXED.iter().map(|script| script.to_string()).collect();
    for lines in 0..6 {
        all.push(format!("a\n{}b", "\n".repeat(lines)));
        all.push(format!("a\n{}b", " \t\n".repeat(lines)));
    }
    // The limit is 16 KiB, in bytes.
    for (letter, count) in [("x", 16384), ("x", 16385), ("é", 8192), ("é", 8193)] {
        all.push(letter.repeat(count));
    }
    // A quarter of the random lines can hold anything, and a quarter only what is plain in most places.
    for number in 0..4000 {
        let choices = match number % 4 {
            0 => &PIECES[..],
            1 => &PLAIN[..],
            _ => &PIECES[..36],
        };
        let length = 1 + random.below(if number % 4 == 1 { 16 } else { 9 });
        all.push((0..length).map(|_| random.pick(choices)).collect());
    }
    all
}

fn threads() -> Vec<Value> {
    let approvals = [
        json!("on-request"), json!("on-failure"), json!("untrusted"), json!("never"), json!("sometimes"), Value::Null,
        json!({"granular": {"rules": false}}), json!({"granular": true}), json!({"other": {}}), json!(7),
    ];
    let sandboxes = [
        json!({"type": "workspaceWrite"}), json!({"type": "readOnly"}), json!({"type": "dangerFullAccess"}),
        json!({"type": "new"}), json!({"type": 7}), json!({}), json!("dangerFullAccess"), Value::Null,
    ];
    let mut all = Vec::new();
    for approval in &approvals {
        for sandbox in &sandboxes {
            all.push(json!({"approvalPolicy": approval, "sandbox": sandbox}));
        }
    }
    for profile in [
        Value::Null, json!({}), json!({"id": ":workspace"}), json!({"id": "careful", "extends": ":workspace"}),
        json!({"id": 7}), json!({"id": null}), json!({"id": ""}), json!("careful"), json!([]),
    ] {
        all.push(json!({"approvalPolicy": "never", "sandbox": {"type": "dangerFullAccess"}, "activePermissionProfile": profile}));
    }
    all.push(json!({}));
    all
}

pub fn record() {
    use crate::agent_tools::terminal as tools;
    let refusal = |result: anyhow::Result<()>| result.err().map(|error| error.to_string());
    for script in scripts() {
        println!("{}", json!({
            "script": script, "commands": codex::commands(&script), "destructive": tools::looks_destructive(&script),
            "check": refusal(tools::check_command(&script)), "typed": refusal(tools::check_typed_command(&script)),
            "name": tools::check_name(&script).map_err(|error| error.to_string()),
        }));
    }
    for directory in [None, Some(""), Some("."), Some("sub"), Some("a \"b\"\n\\ \u{1b}é\u{202e}日\u{301}'\0\u{7f}\t\r")] {
        println!("{}", json!({"directory": directory, "place": tools::place(directory)}));
    }
    for thread in threads() {
        let mut decisions = Vec::new();
        for script in ["cargo test", "rm -rf target"] {
            for verdict in ["clear", "unknown", "prompt", "forbidden"] {
                let [kind, reason] = codex::decision(&thread, script, verdict);
                decisions.push(json!([script, verdict, kind, reason]));
            }
        }
        println!("{}", json!({"thread": thread, "decisions": decisions}));
    }
    println!("{}", json!({"declined": tools::declined()}));
}
