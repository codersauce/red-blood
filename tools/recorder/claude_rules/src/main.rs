//! What red says about command lines under the rules that Claude Code reports, one JSON object per line.
//! `lines.json` has the lines of red's own tests, and most of the others are made from them.
use serde_json::{json, Value};

mod random;
mod rules;

use random::Random;

mod agent_tools {
    pub mod presentation {
        include!("label.rs");
    }
}

const PIECES: [&str; 74] = [
    "no1", "no1 a", "ask1 b", "ask2", "git", "push", "git push", "a", "b/c", "./x.rs", ".env", "secrets", "é 日本", "''", "\"\"",
    " ", " ", " ", " ", "  ", "\t", "\n", "\\\n", "\\", ";", ";", "&&", "||", "|", "|&", "&", "!", "'", "\"", "`", "$", "$(", ")",
    "(", "{", "}", "{a,b}", "[", "]", "[[", "]]", "((", "))", "<", ">", "> f", "2>&1", "<<E\n", "\nE\n", "<<<", "#", "*", "?", "=",
    "X=no1", "$X", "${X}", "sudo", "timeout 5", "nice -n 1", "xargs", "env", "sh -c", "eval", "find . -exec", "cd", "cd sub", "-",
    "--opt",
];
const PATTERN_PIECES: [&str; 22] = [
    "a", "b", "ab", "*", "*", " *", " ", "**", "?", "[ab]", "[]a]", "[", "]", "\\", "é", "É", "git ", "push", "/", "~", "..", ".env",
];
const FILES: [&str; 14] = [
    "~/secrets/**", "**", "~/**", "./*", "~/*key*", "~/a/*key*", ".env", "//srv/a/*/keys/k*", "config/*", "~/My\\ Keys/**", "notes",
    "~/sec?ets", "", "~/a/[rs]ecrets",
];
const FOLDERS: [&str; 8] = [
    "/work/project", "/home/me/secrets", "/home/me/Secrets/deep", "/srv/a/b/keys", "/work/config", "/home/me/My Keys", "/", "",
];

fn main() {
    let own: Vec<String> = serde_json::from_str(include_str!("lines.json")).unwrap();
    let mut random = Random(650);
    let mut scripts = own.clone();
    for _ in 0..3000 {
        scripts.push(changed(&mut random, &own));
    }
    for _ in 0..1500 {
        let pieces = 1 + random.below(9);
        scripts.push((0..pieces).map(|_| random.pick(&PIECES)).collect());
    }
    for script in &scripts {
        println!("{}", rules::line(script));
    }
    for (settings, folder) in settings(&mut random) {
        let some: Vec<String> = (0..90).map(|_| scripts[random.below(scripts.len())].clone()).collect();
        println!("{}", rules::verdicts(&settings, folder, &some));
    }
    for _ in 0..3000 {
        let mut text = || (0..random.below(6)).map(|_| random.pick(&PATTERN_PIECES)).collect::<String>();
        let (pattern, text) = (text(), text());
        println!("{}", rules::pattern(&pattern, &text));
    }
}

/// A line of red's tests with something put in, taken out or doubled, or two of them with something in between.
fn changed(random: &mut Random, own: &[String]) -> String {
    let mut line = own[random.below(own.len())].clone();
    for _ in 0..1 + random.below(3) {
        let places: Vec<usize> = line.char_indices().map(|(at, _)| at).chain([line.len()]).collect();
        let first = random.below(places.len());
        let (one, two) = (places[first], places[(first + 1 + random.below(5)).min(places.len() - 1)]);
        match random.below(5) {
            0 | 1 => line.insert_str(one, random.pick(&PIECES)),
            2 => line.replace_range(one..two, ""),
            3 => line = format!("{line}{}{}", random.pick(&PIECES), own[random.below(own.len())]),
            _ => line = format!("{}{line}", random.pick(&PIECES)),
        }
    }
    line
}

fn settings(random: &mut Random) -> Vec<(Value, Option<&'static str>)> {
    let table = json!({"deny": ["Bash(no1 *)", "Bash(exact one two)", "Bash(pre:*)", "Bash(* --bad *)", "Bash(star*)",
        "Bash(mid * end)", "Bash(col:* x)", "Bash(two  spaces)", "Bash(git push *)", "Bash(paren(x) *)"],
        "ask": ["Bash(ask1 *)", "Bash(ask2)"]});
    let mut all = vec![];
    for permissions in [table.clone(), json!({"deny": ["Bash"]}), json!({"ask": ["B*"]}), json!({"deny": ["Bash(ls"]}),
                        json!({"deny": ["Bash()", "WebFetch", "Read", "Edit"]}), json!({"ask": ["Bash(> *)", "Bash(X=*)"]}),
                        json!({"deny": "Bash"}), json!({"ask": [{"tool": "Bash"}]}), json!(null), json!({"allow": ["Bash"]}),
                        json!({"deny": [format!("Bash({} *)", "long ".repeat(40))], "ask": ["Bash(a\u{1b}b *)"]})] {
        all.push((json!({"effective": {"permissions": permissions}}), Some(FOLDERS[0])));
    }
    for matcher in ["", "*", "Bash", "Edit|Bash", "Edit, Bash", "B.*", "^Edit", "Edit|Write", "WebFetch"] {
        all.push((json!({"effective": {"permissions": table, "hooks": {"PreToolUse": [{"matcher": matcher, "hooks": []}]}}}), None));
    }
    for reply in [json!(null), json!({}), json!({"effective": []}), json!({"effective": {}}),
                  json!({"effective": {"hooks": {"PreToolUse": {}}}}), json!({"effective": {"hooks": {"PreToolUse": [{}]}}})] {
        all.push((reply, None));
    }
    for file in FILES {
        for _ in 0..4 {
            let deny = [format!("Read({file})"), format!("Edit({})", random.pick(&FILES)), "Bash(git push *)".to_string()];
            let folder = Some(FOLDERS[random.below(FOLDERS.len())]).filter(|folder| !folder.is_empty());
            let some = 1 + random.below(3);
            all.push((json!({"effective": {"permissions": {"deny": deny[..some], "ask": ["Bash(ask1 *)"]}}}), folder));
        }
    }
    all
}
