// The end of red's src/claude/rules.rs in the recorder, because it asks private parts.

use serde_json::json;

/// What red reads out of a line before it compares anything.
pub fn line(script: &str) -> Value {
    let mut line = Line::default();
    line.read(script, 0);
    let mut variables: Vec<_> = line.variables.into_iter().collect();
    variables.sort();
    json!({"script": script, "commands": line.commands, "arguments": line.arguments, "folders": line.folders,
           "unclear": line.is_unclear, "changes": line.changes_folder, "variables": variables})
}

/// How much of its limit red uses up for each line.
pub fn work(scripts: &[String]) -> Value {
    let work = |script: &String| {
        let mut line = Line::default();
        line.read(script, 0);
        line.work
    };
    json!({"work": scripts.iter().map(work).collect::<Vec<_>>()})
}

pub fn verdicts(settings: &Value, folder: Option<&str>, scripts: &[String]) -> Value {
    let rules = Rules::from_settings(settings);
    let found: Vec<Value> = scripts.iter().map(|script| match rules.check(script, folder.map(Path::new)) {
        Verdict::Clear => json!([script, "clear"]),
        Verdict::Unknown => json!([script, "unknown"]),
        Verdict::Ask(rule) => json!([script, "ask", rule]),
        Verdict::Deny(rule) => json!([script, "deny", rule]),
    }).collect();
    json!({"settings": settings, "folder": folder, "protects": rules.protects_files(), "lines": found})
}

pub fn pattern(pattern: &str, text: &str) -> Value {
    let rule = Rule { text: String::new(), pattern: pattern.to_string() };
    json!({"pattern": pattern, "text": text, "matches": rule.matches(text), "may_match": rule.may_match(text),
           "overlap": overlap(pattern, text, 0), "fits": fits(pattern, text), "widened": widen(text), "names": names(text)})
}
