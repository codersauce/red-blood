//! What red tells an agent about its tools, and how it reads, describes and refuses their calls.
use std::path::Path;

use serde_json::{json, Value};

use super::super::Random;
use crate::{
    agent_backend::types::ToolStatus,
    agent_tools::{apply_text_edits, dispatch, presentation, terminal, tool_error, EditorPosition, EditorTextEdit, EditorToolCall},
    inline_assist::{self, InlineAssistResult},
    inline_context::{self, InlineContextCall},
};

/// The tools of the pane, those that submit an inline result, those an inline request may read with, and those for terminals.
pub fn definitions() -> Vec<Value> {
    vec![dispatch::tool_definitions(), inline_assist::tool_definitions(), Value::Array(inline_context::tool_definitions()), Value::Array(terminal::definitions())]
}

fn position(line: u64, character: u64) -> Value { json!({"line": line, "character": character}) }

/// Arguments that work, for every tool.
fn valid_calls() -> Vec<(&'static str, Value)> {
    let edit = json!({"start": position(0, 1), "end": position(2, 0), "new_text": "x", "old_text": "y"});
    vec![
        ("plugin_help", json!({"query": "skill author"})),
        ("plugin_check", json!({"path": "p", "tests": true})),
        ("plugin_command", json!({"owner": "o", "command": "c", "args": {"b": 1, "a": [null]}})),
        ("lsp_status", json!({"path": "a b"})),
        ("lsp_diagnostics", json!({
            "scope": "open_buffers", "path": "p", "severity": 2, "source": "s", "code": "c",
            "range": {"start": position(1, 2), "end": position(3, 4)}, "offset": 5, "limit": 6,
            "expected_generation": 7, "refresh": true, "wait_ms": 8,
        })),
        ("lsp_prepare_rename", json!({"path": "p", "position": position(1, 2), "expected_revision": 3})),
        ("lsp_preview_rename", json!({"path": "p", "position": position(1, 2), "expected_revision": 3, "new_name": "n"})),
        ("lsp_apply_edit", json!({"plan_id": "id"})),
        ("read_file", json!({"path": "p", "start_line": 1, "line_count": 2})),
        ("write_file", json!({"path": "p", "expected_revision": 1, "content": "text\n"})),
        ("create_directory", json!({"path": "p"})),
        ("add_annotations", json!({"path": "p", "expected_revision": 1, "annotations": [
            {"start_line": 1, "end_line": 2, "message": "m"}, {"start_line": 3, "message": "n"},
        ]})),
        ("dismiss_annotations", json!({"annotation_ids": ["a", "b"]})),
        ("get_editor_state", json!({})),
        ("open_file", json!({"path": "p", "line": 1, "character": 2, "target": "vertical"})),
        ("select_text", json!({"path": "p", "start": position(1, 0), "end": position(1, 3), "kind": "block"})),
        ("apply_edits", json!({"path": "p", "expected_revision": 1, "edits": [edit.clone(), edit]})),
        ("run_editor_action", json!({"action": "next_overlapping_annotation"})),
        ("quit", json!({"path": "p"})),
    ]
}

/// The tools for terminals, which only some conversations have.
fn valid_terminal_calls() -> Vec<(&'static str, Value)> {
    vec![
        ("run_in_terminal", json!({"command": "cargo test", "terminal": "tests", "directory": "src", "wait_seconds": 5})),
        ("read_terminal", json!({"terminal": "tests", "wait_seconds": 5, "lines": 10})),
        ("stop_terminal", json!({"terminal": "tests"})),
        ("list_terminals", json!({})),
        ("request_terminal", json!({"terminal": "@shell", "access": "run"})),
        ("request_terminal", json!({"terminal": "@shell", "access": "read"})),
    ]
}

/// The arguments, and every way to change one value in them or leave it out.
fn variations(value: &Value) -> Vec<Value> {
    let mut all = vec![value.clone()];
    let mut places = Vec::new();
    find_places(value, String::new(), &mut places);
    let others = [
        json!(null), json!(true), json!(-1), json!(0), json!(300), json!(1.5), json!(u64::MAX), json!(""), json!("it's \"x\"\n\u{1f600}"),
        json!([]), json!([1, 2, 3, 4, 5]), json!([position(0, 0), position(1, 1), "new"]), json!({}), json!({"file": null}), json!({"file": 1, "line": 2}),
    ];
    for place in &places {
        for other in &others {
            let mut changed = value.clone();
            *changed.pointer_mut(place).unwrap() = other.clone();
            all.push(changed);
        }
        let (parent, name) = place.rsplit_once('/').unwrap();
        let mut changed = value.clone();
        if let Some(object) = changed.pointer_mut(parent).and_then(Value::as_object_mut) {
            object.remove(name);
            all.push(changed);
        }
    }
    places.push(String::new());
    for place in &places {
        for name in ["zzz", "Path", "tool"] {
            let mut changed = value.clone();
            if let Some(object) = changed.pointer_mut(place).and_then(Value::as_object_mut) {
                object.insert(name.into(), json!("extra"));
                all.push(changed);
            }
        }
    }
    all.extend([json!(null), json!([]), json!("text")]);
    all
}

fn find_places(value: &Value, path: String, places: &mut Vec<String>) {
    let children: Vec<(String, &Value)> = match value {
        Value::Object(map) => map.iter().map(|(name, child)| (name.clone(), child)).collect(),
        Value::Array(items) => items.iter().enumerate().map(|(index, child)| (index.to_string(), child)).collect(),
        _ => return,
    };
    for (name, child) in children {
        let place = format!("{path}/{name}");
        places.push(place.clone());
        find_places(child, place, places);
    }
}

/// `[kind, name, arguments, result]`, where the result is the call with its defaults filled in, or the error as a text.
pub fn calls() -> Vec<Value> {
    let mut rows = Vec::new();
    for (name, valid) in valid_calls() {
        for arguments in variations(&valid) {
            let result = match EditorToolCall::parse(name, arguments.clone()) {
                Ok(call) => json!([call, call.activity_title(), call.is_edit(), call.may_wait_for_user(), call.is_lsp()]),
                Err(error) => json!(error.to_string()),
            };
            rows.push(json!(["editor", name, arguments, result]));
        }
    }
    let answer = json!({"path": "a\u{202e}b.rs", "revision": 3, "start_line": 1, "end_line": 9, "base_commit": "0123456789abcdef"});
    for (name, valid) in [
        ("list_files", json!({})),
        ("search_files", json!({"query": "a\n\"b\""})),
        ("read_file", json!({"path": "p", "start_line": 2, "line_count": 200})),
        ("read_git_diff", json!({"path": "p"})),
        ("write_file", json!({"path": "p"})),
    ] {
        for arguments in variations(&valid) {
            let result = match InlineContextCall::parse(name, arguments.clone()) {
                Ok(call) => json!([call, call.path(), call.describe_result(&answer), call.describe_result(&json!({}))]),
                Err(error) => json!(error.to_string()),
            };
            rows.push(json!(["inline", name, arguments, result]));
        }
    }
    rows
}

/// `[tool, arguments, result]` for the tools for terminals, with a result as in `calls`.
pub fn terminal_calls() -> Vec<Value> {
    let mut rows = Vec::new();
    for (name, valid) in valid_terminal_calls() {
        for arguments in variations(&valid) {
            let result = match EditorToolCall::parse(name, arguments.clone()) {
                Ok(call) => json!([call, call.activity_title(), call.is_edit(), call.may_wait_for_user(), call.is_lsp(), call.is_terminal()]),
                Err(error) => json!(error.to_string()),
            };
            rows.push(json!([name, arguments, result]));
        }
    }
    rows
}

/// `[tool, arguments, answer, activity when it starts, activity afterwards]` for the tools for terminals.
pub fn terminal_activities() -> Vec<Value> {
    let mut answers = vec![json!({}), json!({"declined": true, "status": "exited", "exit_code": 0}), json!({"declined": false}), json!({"status": 3})];
    for status in ["exited", "running", "stopped", "waiting_for_input"] {
        for code in [json!(null), json!(0), json!(2), json!(-1), json!("2")] { answers.push(json!({"status": status, "exit_code": code})) }
    }
    let mut calls = valid_terminal_calls();
    for command in ["", "make\n\ttest \u{1b}[2K", &"é".repeat(1100), &"cargo test ".repeat(8)] {
        calls.push(("run_in_terminal", json!({"command": command})));
    }
    calls.extend([("run_in_terminal", json!({})), ("read_terminal", json!({})), ("request_terminal", json!({}))]);
    let mut rows = Vec::new();
    for (tool, arguments) in calls {
        for answer in &answers {
            let mut activity = presentation::started("1", tool, &arguments, Path::new("/w"));
            let before = json!(activity);
            activity.status = ToolStatus::Completed;
            presentation::terminal_outcome(&mut activity, answer);
            rows.push(json!([tool, arguments, answer, before, activity]));
        }
    }
    rows
}

/// `[tool, arguments, result or error]`.
pub fn inline_results() -> Vec<Value> {
    let comment = json!({"start_line": 1, "end_line": 2, "message": " a\tb\r\nc "});
    let wider = json!({
        "start_line": 2, "end_line": 3, "expected_revision": 4, "before": "one\ntwo\n",
        "replacement": "changed\nmore", "reason": "Update.", "comments": [{"start_line": 1, "message": "m"}],
    });
    let mut rows = Vec::new();
    for (tool, valid) in [
        ("submit_replacement", json!({"replacement": "a\nb\n", "comments": [comment.clone()]})),
        ("submit_comments", json!({"comments": [comment.clone(), {"start_line": 7, "message": "hidden\u{202e}"}]})),
        ("submit_comments", json!({"comments": vec![comment; 17]})),
        ("request_agent", json!({"reason": "Update both."})),
        ("propose_expanded_replacement", wider),
        ("write_file", json!({})),
    ] {
        for arguments in variations(&valid) {
            let result = match InlineAssistResult::from_tool(tool, arguments.clone()) {
                Ok(result) => json!([result, result.changes_text("a\nb\n"), result.validate_for_target("one line").err().map(|error| error.to_string())]),
                Err(error) => json!(error.to_string()),
            };
            rows.push(json!([tool, arguments, result]));
        }
    }
    rows
}

/// `[text, edits, the text afterwards or [error]]`.
pub fn edits() -> Vec<Value> {
    let random = &mut Random(5);
    let texts = ["", "abc", "a😀b\r\nsecond\n", "/// doc\nfn refill() {\n    a;\n    b;\n}\n", "é\n\n\u{1f468}\u{200d}\u{1f469}x\ty\n"];
    let long = "long é text\n".repeat(60);
    let mut rows = Vec::new();
    for _ in 0..900 {
        let text = if random.below(12) == 0 { long.as_str() } else { texts[random.below(texts.len())] };
        let lines: Vec<&str> = text.split('\n').collect();
        let place = |random: &mut Random| {
            let line = if random.below(60) == 0 { lines.len() } else { random.below(lines.len()) };
            let units = lines.get(line).map_or(0, |line| line.encode_utf16().count());
            EditorPosition { line, character: random.below(units + 1) + usize::from(random.below(60) == 0) }
        };
        let count = if random.below(40) == 0 { 0 } else { 1 + random.below(3) };
        let edits: Vec<EditorTextEdit> = (0..count).map(|_| {
            let (mut start, mut end) = (place(random), place(random));
            if random.below(12) > 0 && (end.line, end.character) < (start.line, start.character) {
                std::mem::swap(&mut start, &mut end);
            }
            let old_text = match random.below(12) {
                0 => Some("a;".into()),
                1..=5 => None,
                _ => old_text(text, start, end).map(|text| if random.below(2) == 0 { text.replace("\r\n", "\n") } else { text }),
            };
            EditorTextEdit { start, end, new_text: (if random.below(40) == 0 { "\0" } else { ["", "λ", "x\n"][random.below(3)] }).into(), old_text }
        }).collect();
        let result = apply_text_edits(text, &edits).map_or_else(|error| json!([error.to_string()]), |text| json!(text));
        rows.push(json!([text, edits, result]));
    }
    rows
}

fn old_text(text: &str, start: EditorPosition, end: EditorPosition) -> Option<String> {
    let start = crate::agent_tools::utf16_byte_offset(text, start).ok()?;
    let end = crate::agent_tools::utf16_byte_offset(text, end).ok()?;
    text.get(start..end).map(str::to_string)
}

/// `[tool, arguments, folder, answer, activity when it starts, activity afterwards]`.
pub fn activities() -> Vec<Value> {
    let random = &mut Random(9);
    let mut tools: Vec<&str> = valid_calls().into_iter().map(|(name, _)| name).collect();
    tools.extend(["list_files", "search_files", "a\tb"]);
    let long = format!("/w/{}é.rs", "folder/".repeat(12));
    let paths = [
        "src/main.rs", "/w/src/main.rs", "/w", "/w/", "/w//src/./a.rs/", "/w/../x", "/other/place/x.rs", "/", "/..", "./a", "a/../b", "",
        "tab\there", "dir///", long.as_str(), "/wide/x",
    ];
    let mut rows = Vec::new();
    for _ in 0..1200 {
        let tool = tools[random.below(tools.len())];
        let mut arguments = json!({
            "query": (["", "x\ny", &"é".repeat(90)][random.below(3)]),
            "action": (["hover", "jump_back"][random.below(2)]),
            "scope": (["file", "open_buffers", "workspace", "?"][random.below(4)]),
        });
        if random.below(12) > 0 { arguments["path"] = json!(paths[random.below(paths.len())]); }
        let folder = ["/w", "/w/", ".", "/"][random.below(4)];
        let mut answer = json!({});
        for name in ["ok", "declined", "applied", "already_exists", "changed", "created", "saved"] {
            match random.below(4) {
                0 => answer[name] = json!(true),
                1 => answer[name] = json!(false),
                _ => {}
            }
        }
        if random.below(3) == 0 { answer["error"] = json!("went\nwrong"); }
        if random.below(3) == 0 { answer["files"] = if random.below(2) == 0 { json!([]) } else { json!(["a"]) }; }
        let mut activity = presentation::started("1", tool, &arguments, Path::new(folder));
        let before = json!(activity);
        activity.status = ToolStatus::Completed;
        presentation::edit_outcome(&mut activity, &answer);
        rows.push(json!([tool, arguments, folder, answer, before, activity]));
    }
    rows
}

/// `[arguments, message, context, encoded, code]`.
pub fn errors() -> Vec<Value> {
    let messages = [
        "Stale plan", "editor revision changed during paged read", "path is OUTSIDE the workspace", "outside", "sensitive path", "restricted",
        "not found", "does not exist", "timed out", "Timeout", "deadline", "inactive agent turn", "was cancelled", "canceled", "unsupported editor tool",
        "file has unsaved editor changes", "changed on disk", "too large", "exceeds the limit", "size limit", "byte budget", "invalid x",
        "must be", "must", "requires y", "out of bounds", "something else", "", "[1]", "{\"error\":\"text\"}", "{\"error\":{\"code\":\"own\"}}", "{\"error\":{}}",
    ];
    let mut rows = Vec::new();
    for message in messages {
        for arguments in [json!({"path": "src/a\tb.rs", "content": "secret"}), json!({"path": 3}), json!({"path": "x".repeat(2100)})] {
            let encoded = tool_error::encode("read_file", &arguments, message);
            let code = tool_error::encoded_code(&encoded);
            rows.push(json!([arguments, message, tool_error::context(&arguments), encoded, code]));
        }
    }
    rows
}
