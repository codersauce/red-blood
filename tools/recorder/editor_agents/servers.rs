//! What an agent gets from language servers, for `red/editor/fixtures/agent_servers.jsonl`: their state, their problems, and
//! renames that it sees first and applies later. The editor and its side of the servers are the real ones. The recorder
//! plays the servers, the agent, the user and other programs.
//!
//! Each line is `[start, [step, answers, sent, state], ...]`. `start` has the files, the open ones, and the features of
//! each server. `take` explains the steps, and `state` what's after them. Answers are `[number of the call, answer]`, with
//! `PLAN 1` for the first plan. A text that's too long to read is `{"bytes", "hash"}`.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};
use tokio::sync::oneshot::{self, error::TryRecvError};

use super::{agent_disk_revision, pick, Buffer, Config, Editor, Random, SessionId, Theme};
use super::super::{scripted, Input};
use crate::agent_tools::{EditorToolRequest, PendingEditorTool};
use crate::editor::RenderBuffer;
use crate::lsp::{file_uri, LspManager};
use crate::plugin::Runtime;
use crate::theme::Style;

const WALKS: usize = 170;
const STEPS: usize = 26;
const LONG: usize = 3_000;

const FILES: [(&str, &str); 9] = [
    ("main.rs", "👋 old\nfn old() {}\nlast old\n"), ("other.rs", "old\nold = old\n"), ("windows.rs", "old\r\nnext old\r\n"),
    ("sub/deep.rs", "mod old;\n"), ("no_end.rs", "old"), ("ignored.rs", "old\n"), (".env", "old=1\n"), (".gitignore", "ignored.rs\n"),
    ("notes.md", "old\n"),
];

type Receiver = oneshot::Receiver<Result<Value, String>>;

struct Asked { server: usize, id: usize, method: String, params: Value }

struct Walk {
    editor: Editor,
    root: PathBuf,
    random: Random,
    calls: Vec<Option<Receiver>>,
    plans: Vec<String>,
    /// How many plans there were when the agent last applied one.
    tried: usize,
    /// Requests that no server has answered.
    open: Vec<Asked>,
    /// Which diagnostics the agent has seen last.
    generation: Value,
    known: Value,
    /// Since then, time counts for the servers.
    stopped: Instant,
    frame: RenderBuffer,
    runtime: Runtime,
}

pub async fn walks() -> anyhow::Result<Vec<Value>> {
    let mut rows = vec![];
    for (start, steps) in fixed().into_iter().chain(selections_and_stops()) {
        let mut walk = Walk::new(&start, 1).await?;
        let mut row = vec![start];
        for step in steps { row.push(walk.step(step).await?) }
        rows.push(walk.finish(row)?);
    }
    for number in 0..WALKS {
        let mut random = Random(77_000 + number as u64);
        let start = random_start(&mut random);
        let mut walk = Walk::new(&start, random.0).await?;
        let mut row = vec![start];
        for _ in 0..STEPS {
            let step = walk.next_step();
            row.push(walk.step(step).await?);
        }
        rows.push(walk.finish(row)?);
    }
    Ok(rows)
}

fn rename_only() -> Value { json!({"renameProvider": true}) }

fn everything() -> Value {
    json!({"textDocumentSync": 1, "renameProvider": {"prepareProvider": true}, "hoverProvider": true, "definitionProvider": {},
        "diagnosticProvider": {"identifier": "mine", "interFileDependencies": true, "workspaceDiagnostics": false}})
}

fn started(open: &[&str], features: &[Value]) -> Value {
    let files: Map<String, Value> = FILES.iter().map(|(name, text)| (name.to_string(), json!(text))).collect();
    let markers = ["one.toml", "two.toml"];
    let mut start = json!({"files": files, "open": open, "servers": features});
    for marker in &markers[..features.len()] { start["files"][marker] = json!("") }
    start
}

fn call(tool: &str, more: Value) -> Value {
    let mut told = json!({"tool": tool});
    for (name, value) in more.as_object().unwrap() { told[name] = value.clone() }
    json!(["call", told, "t"])
}

fn on(mut step: Value, how: &str) -> Value { step[0] = json!(how); step }

fn by(mut step: Value, session: &str) -> Value { step[2] = json!(session); step }

fn preview(path: &str, line: usize, character: usize) -> Value {
    call("lsp_preview_rename", json!({"path": path, "position": {"line": line, "character": character}, "expected_revision": "now", "new_name": "renamed"}))
}

fn prepare(path: &str, line: usize, character: usize) -> Value {
    call("lsp_prepare_rename", json!({"path": path, "position": {"line": line, "character": character}, "expected_revision": "now"}))
}

fn apply(plan: usize) -> Value { call("lsp_apply_edit", json!({"plan_id": format!("PLAN {plan}")})) }

/// Reads what red knows, without asking a server.
fn problems(more: Value) -> Value {
    let mut arguments = json!({"scope": "workspace", "wait_ms": 0, "refresh": false});
    for (name, value) in more.as_object().unwrap() { arguments[name] = value.clone() }
    call("lsp_diagnostics", arguments)
}

fn refresh(path: &str, wait: u64) -> Value { problems(json!({"scope": "file", "path": path, "refresh": true, "wait_ms": wait})) }

/// To the newest request.
fn answer(result: Value) -> Value { json!(["answer", 0, 0, {"jsonrpc": "2.0", "result": result}]) }

fn range(line: usize, start: usize, end: usize) -> Value {
    json!({"start": {"line": line, "character": start}, "end": {"line": line, "character": end}})
}

fn change(line: usize, start: usize, end: usize, text: &str) -> Value { json!({"range": range(line, start, end), "newText": text}) }

fn edits(files: &[(&str, Vec<Value>)]) -> Value {
    let changes: Map<String, Value> = files.iter().map(|(name, edits)| (format!("file://ROOT/{name}"), json!(edits))).collect();
    json!({"changes": changes})
}

fn main_edit() -> Value { edits(&[("main.rs", vec![change(0, 3, 6, "renamed")])]) }

fn both() -> Value {
    edits(&[("main.rs", vec![change(0, 3, 6, "renamed"), change(1, 3, 6, "renamed")]), ("other.rs", vec![change(0, 0, 3, "renamed"), change(1, 6, 9, "renamed")])])
}

fn problem(line: usize, start: usize, end: usize, message: &str) -> Value {
    json!({"range": range(line, start, end), "severity": 1, "source": "test", "code": "E1", "message": message})
}

fn push(server: usize, name: &str, version: Value, problems: Vec<Value>) -> Value {
    json!(["say", server, {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics",
        "params": {"uri": format!("file://ROOT/{name}"), "version": version, "diagnostics": problems}}])
}

/// What must never go wrong, each in a red of its own, and the limits.
fn fixed() -> Vec<(Value, Vec<Value>)> {
    let one = |open: &[&str]| started(open, &[rename_only()]);
    let mut rows = vec![
        // The usual way: look, apply, undo. The same plan never works twice.
        (one(&["main.rs"]), vec![call("lsp_status", json!({"path": "main.rs"})), preview("main.rs", 0, 3), answer(both()), apply(1), apply(1),
            json!(["action", "Undo"]), json!(["action", {"OpenFile": "ROOT/other.rs"}]), json!(["action", "Undo"]), json!(["action", "Redo"])]),
        // Twice at the same time.
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(both()), on(apply(1), "start"), on(apply(1), "start"), json!(["round"])]),
        // Another revision than the agent has read.
        (one(&["main.rs"]), vec![json!(["type", "main.rs", 0, "x"]),
            call("lsp_preview_rename", json!({"path": "main.rs", "position": {"line": 0, "character": 3}, "expected_revision": 0, "new_name": "renamed"})),
            call("lsp_prepare_rename", json!({"path": "main.rs", "position": {"line": 0, "character": 3}, "expected_revision": 99})), preview("main.rs", 0, 4)]),
        // The text changes while the server thinks, while red reads the files, after the preview, and while the plan is checked.
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), json!(["type", "main.rs", 2, "x"]), answer(main_edit())]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), on(answer(main_edit()), "answer slowly"), json!(["type", "main.rs", 2, "x"]), json!(["round"]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["type", "main.rs", 2, "x"]), apply(1), json!(["round"]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), on(apply(1), "start"), json!(["type", "main.rs", 2, "x"]), json!(["round"])]),
        // A target that isn't open changes on disk, disappears, or gets opened.
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(both()), json!(["disk", "other.rs", "changed\n"]), apply(1), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(both()), json!(["delete", "other.rs"]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(both()), json!(["action", {"OpenFile": "ROOT/other.rs"}]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), on(answer(both()), "answer slowly"), json!(["disk", "other.rs", "changed\n"]), json!(["round"]), apply(1)]),
        // An open target changes on disk only, or an open file that isn't a target changes.
        (one(&["main.rs", "other.rs"]), vec![preview("main.rs", 0, 3), answer(both()), json!(["disk", "other.rs", "changed\n"]), apply(1)]),
        (one(&["main.rs", "other.rs"]), vec![preview("main.rs", 0, 3), answer(both()), json!(["disk", "other.rs", "changed\n"]), json!(["look"]), apply(1)]),
        (one(&["main.rs", "other.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["type", "other.rs", 0, "x"]), apply(1)]),
        (one(&["main.rs", "other.rs"]), vec![preview("main.rs", 0, 3), answer(both()), json!(["type", "other.rs", 0, "x"]), apply(1)]),
        (one(&["main.rs", "other.rs"]), vec![preview("main.rs", 0, 3), answer(both()), json!(["action", {"OpenFile": "ROOT/other.rs"}]), json!(["action", {"DeleteBuffer": true}]), apply(1)]),
        // The user is typing in one of the files.
        (one(&["main.rs", "other.rs"]), vec![json!(["action", {"EnterMode": "Insert"}]), json!(["action", {"InsertCharAtCursorPos": "x"}]), preview("main.rs", 0, 4),
            answer(edits(&[("main.rs", vec![change(0, 4, 7, "renamed")]), ("other.rs", vec![change(0, 0, 3, "renamed")])])), apply(1),
            json!(["action", {"InsertCharAtCursorPos": "y"}]), json!(["action", {"EnterMode": "Normal"}]), json!(["action", "Undo"]), json!(["action", "Undo"]), json!(["action", "Undo"])]),
        // Time runs out: for the server, for a preview, for a plan.
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), json!(["wait", 19_000]), json!(["wait", 2_000]), answer(main_edit())]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), json!(["wait", 15_000]), on(answer(main_edit()), "answer slowly"), json!(["wait", 6_000])]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["wait", 118_000]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["wait", 121_000]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), on(apply(1), "start"), json!(["wait", 21_000]), json!(["round"])]),
        // Somebody else's plan, a turn that's over, another folder, other rules, an agent that has gone, a server that stops.
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), by(apply(1), "other"), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["turn", "u2"]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), json!(["turn", "u2"]), answer(main_edit())]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), on(apply(1), "start"), json!(["turn", "u2"]), json!(["round"])]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["root", "sub"]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["allow secrets", true]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), json!(["gone", 1]), answer(main_edit())]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), json!(["gone", 1]), json!(["round"]), answer(main_edit())]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), on(apply(1), "start"), json!(["gone", 2]), json!(["round"]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["fail", 0, "broken"]), apply(1)]),
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), json!(["fail", 0, "broken"]), call("lsp_status", json!({"path": "main.rs"}))]),
        // Two plans of the same text: the first one that's applied makes the other one stale.
        (one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(main_edit()), preview("main.rs", 0, 3), answer(both()), apply(2), apply(1)]),
        // At most four plans, and eight calls that wait.
        (one(&["main.rs"]), (0..5).flat_map(|_| [preview("main.rs", 0, 3), answer(main_edit())]).chain([apply(4), apply(1)]).collect()),
        (one(&["main.rs"]), (0..9).map(|_| preview("main.rs", 0, 3)).chain([call("lsp_status", json!({"path": "main.rs"}))]).collect()),
        // A server for a folder inside the agent's workspace doesn't get to edit outside of it.
        ({
            let mut start = one(&["sub/deep.rs"]);
            start["files"].as_object_mut().unwrap().remove("one.toml");
            start["files"]["sub/one.toml"] = json!("");
            start
        }, vec![preview("sub/deep.rs", 0, 4), answer(edits(&[("sub/deep.rs", vec![change(0, 4, 7, "renamed")]), ("other.rs", vec![change(0, 0, 3, "renamed")])])),
            preview("sub/deep.rs", 0, 4), answer(edits(&[("sub/deep.rs", vec![change(0, 4, 7, "renamed")])])), apply(1)]),
        // Files that red only opens for the server. The user stays where they are.
        (one(&["main.rs"]), vec![preview("other.rs", 0, 0), json!(["answer", 0, 1, {"jsonrpc": "2.0", "result": {"capabilities": rename_only()}}]), preview("other.rs", 0, 0), answer(both()), apply(1)]),
        (one(&["main.rs"]), ["missing.rs", "sub", "notes.md", "", "../outside.rs", ".env", "ignored.rs", ".git/config", "link.rs", "ROOT/main.rs", "sub/../main.rs"].iter()
            .flat_map(|path| [call("lsp_status", json!({"path": path})), preview(path, 0, 0), refresh(path, 0)]).collect()),
        (one(&["main.rs"]), [json!([0, 1]), json!([0, 99]), json!([9, 0]), json!([3, 0]), json!([0, 6])].iter()
            .map(|at| prepare("main.rs", at[0].as_u64().unwrap() as usize, at[1].as_u64().unwrap() as usize)).collect()),
        // An unknown plan, and new names that can't be one.
        (one(&["main.rs"]), ["", "a\nb", "x*256", "x*257", "é", "a b"].iter().map(|name| {
            let mut told = preview("main.rs", 0, 3);
            told[1]["new_name"] = json!(name);
            told
        }).chain([apply(1), call("lsp_apply_edit", json!({"plan_id": ""}))]).collect()),
        (started(&["main.rs"], &[json!({})]), vec![preview("main.rs", 0, 3), prepare("main.rs", 0, 3), refresh("main.rs", 0)]),
        (started(&["main.rs"], &[json!({"renameProvider": true, "positionEncoding": "utf-8"})]), vec![preview("main.rs", 0, 3), call("lsp_status", json!({"path": "main.rs"}))]),
    ];
    // Every target that's refused, alone and next to a good one.
    for target in ["../outside.rs", ".env", ".git/config", "ignored.rs", "missing.rs", "link.rs", "hard.rs", "sub", ""] {
        let bad = (target, vec![change(0, 0, 3, "bad")]);
        rows.push((one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(edits(&[bad.clone()])), preview("main.rs", 0, 3),
            answer(edits(&[bad.clone(), ("main.rs", vec![change(0, 3, 6, "renamed")])])), apply(1),
            json!(["allow secrets", true]), preview("main.rs", 0, 3), answer(edits(&[bad])), apply(1), apply(2)]));
    }
    // Two names of one file.
    rows.push((one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(edits(&[("other.rs", vec![change(0, 0, 3, "a")]), ("hard.rs", vec![change(0, 0, 3, "a")])]))]));
    // Answers that aren't an edit of text.
    let uri = |name: &str| json!({"uri": format!("file://ROOT/{name}"), "version": null});
    for result in [
        json!(null), json!({}), json!([]), json!("x"), json!(5), json!({"changes": {}}), json!({"documentChanges": []}), json!({"changes": 5}),
        json!({"changes": {"file://ROOT/main.rs": []}}), json!({"changes": {"nonsense": [change(0, 0, 0, "x")]}}), json!({"changes": {"https://example.com/a.rs": [change(0, 0, 0, "x")]}}),
        json!({"documentChanges": [{"kind": "create", "uri": "file://ROOT/new.rs"}]}),
        json!({"documentChanges": [{"textDocument": uri("main.rs"), "edits": [change(0, 3, 6, "renamed")]}, {"kind": "rename", "oldUri": "file://ROOT/other.rs", "newUri": "file://ROOT/new.rs"}]}),
        json!({"documentChanges": [{"textDocument": uri("main.rs"), "edits": [change(0, 3, 6, "renamed")]}, {"kind": "delete", "uri": "file://ROOT/other.rs"}]}),
        json!({"documentChanges": [{"textDocument": {"uri": "file://ROOT/main.rs", "version": 1}, "edits": [change(0, 3, 6, "renamed")]}]}),
        json!({"documentChanges": [{"textDocument": {"uri": "file://ROOT/main.rs", "version": 7}, "edits": [change(0, 3, 6, "renamed")]}]}),
        json!({"documentChanges": [{"textDocument": {"uri": "file://ROOT/other.rs", "version": 1}, "edits": [change(0, 0, 3, "renamed")]}]}),
        json!({"documentChanges": [{"textDocument": uri("main.rs"), "edits": [change(0, 3, 6, "a")]}, {"textDocument": uri("main.rs"), "edits": [change(0, 3, 4, "b")]}]}),
        edits(&[("main.rs", vec![change(0, 3, 6, "old")])]), edits(&[("main.rs", vec![change(0, 3, 6, "a\0b")])]), edits(&[("main.rs", vec![change(0, 1, 6, "x")])]),
        edits(&[("main.rs", vec![change(900, 0, 1, "x")])]), edits(&[("main.rs", vec![change(0, 6, 3, "x")])]), edits(&[("main.rs", vec![change(0, 3, 6, "x"), change(0, 4, 5, "y")])]),
        edits(&[("main.rs", vec![change(0, 3, 3, "x"), change(0, 3, 3, "y")])]), edits(&[("windows.rs", vec![change(0, 3, 3, "\n"), change(1, 5, 8, "é😀")])]),
        edits(&[("no_end.rs", vec![change(0, 0, 3, "")])]), edits(&[("no_end.rs", vec![change(0, 3, 3, "\nmore\n")])]),
    ] {
        rows.push((one(&["main.rs"]), vec![preview("main.rs", 0, 3), answer(result), apply(1), json!(["action", "Undo"])]));
    }
    rows.push((one(&["main.rs"]), vec![preview("main.rs", 0, 3), json!(["answer", 0, 0, {"jsonrpc": "2.0", "error": {"code": -32803, "message": "can't rename this"}}]),
        preview("main.rs", 0, 3), json!(["answer", 0, 0, {"jsonrpc": "2.0", "error": {"code": -32801, "message": "content modified", "data": {"a": 1}}}])]));
    // 64 documents are fine, 65 aren't.
    for count in [64, 65] {
        let mut start = one(&["main.rs"]);
        let names: Vec<String> = (0..count).map(|number| format!("many/{number:02}.rs")).collect();
        for name in &names { start["files"][name] = json!("old\n") }
        let all: Vec<_> = names.iter().map(|name| (name.as_str(), vec![change(0, 0, 3, "new")])).collect();
        rows.push((start, vec![preview("main.rs", 0, 3), answer(edits(&all)), apply(1)]));
    }
    // A preview that's cut off, in the middle of a wide character too, and texts at the limit of 8 MB.
    for unit in ["x", "é"] {
        let mut start = one(&["main.rs"]);
        start["files"]["wide.rs"] = json!({"line": unit, "wide": 1501, "times": 60});
        let wide = (0..6).map(|number| change(number * 10, 0, 1, "Y")).collect();
        rows.push((start, vec![preview("main.rs", 0, 3), answer(edits(&[("wide.rs", wide)])), apply(1)]));
    }
    for lines in [4_193, 4_195, 8_388, 8_390] {
        let mut start = one(&["main.rs", "wide.rs"]);
        start["files"]["wide.rs"] = json!({"line": "x", "wide": 999, "times": lines});
        rows.push((start, vec![preview("main.rs", 0, 3), answer(edits(&[("wide.rs", vec![change(0, 0, 1, "Y")])])), preview("wide.rs", 0, 0)]));
    }
    // prepareRename.
    let full = |open: &[&str]| started(open, &[everything()]);
    let mut asks = vec![call("lsp_status", json!({"path": "main.rs"}))];
    for result in [
        json!(null), json!({"defaultBehavior": true}), json!({"defaultBehavior": false}), range(0, 3, 6), json!({"range": range(0, 3, 6), "placeholder": "old"}),
        json!({"range": range(0, 3, 6)}), json!({"range": range(0, 3, 6), "placeholder": 5}), json!({"range": range(0, 6, 3)}), json!({"range": range(9, 0, 3)}),
        json!({"range": range(0, 1, 6)}), json!({"range": range(0, 3, 6), "placeholder": "x*300"}), json!({"range": range(0, 3, 6), "placeholder": "a\u{1b}[31m\tb\n"}), json!([]), json!("x"),
    ] {
        asks.push(prepare("main.rs", 0, 3));
        asks.push(answer(result));
    }
    asks.push(json!(["type", "main.rs", 0, "a\nb"]));
    asks.push(prepare("main.rs", 1, 4));
    asks.push(answer(range(1, 4, 7)));
    rows.push((full(&["main.rs"]), asks));
    // Problems that red asks for.
    rows.push((full(&["main.rs"]), vec![problems(json!({})), refresh("main.rs", 0), answer(json!({"kind": "full", "items": [problem(0, 3, 6, "first"), problem(2, 5, 8, "second")]})),
        problems(json!({})), problems(json!({"scope": "open_buffers"})), problems(json!({"scope": "file", "path": "main.rs"})), problems(json!({"scope": "file", "path": "other.rs"})),
        refresh("main.rs", 0), answer(json!({"kind": "unchanged", "resultId": "1"})), refresh("main.rs", 0), answer(json!({"kind": "full"})),
        refresh("main.rs", 0), answer(json!({"kind": "full", "items": [{"message": "no range"}]})), refresh("main.rs", 0), answer(json!({"kind": "full", "items": []})), problems(json!({})),
        refresh("main.rs", 0), json!(["wait", 21_000]), refresh("main.rs", 0), json!(["answer", 0, 0, {"jsonrpc": "2.0", "error": {"code": -32802, "message": "cancelled"}}])]));
    // A server that only reports by itself. An older version, the version of now, and none.
    rows.push((one(&["main.rs"]), vec![refresh("main.rs", 0), refresh("main.rs", 5_000), push(0, "main.rs", json!(1), vec![problem(0, 3, 6, "first")]), refresh("main.rs", 5_000),
        json!(["type", "main.rs", 0, "x"]), problems(json!({})), refresh("main.rs", 5_000), push(0, "main.rs", json!(1), vec![problem(0, 3, 6, "late")]), refresh("main.rs", 5_000),
        push(0, "main.rs", json!(2), vec![]), refresh("main.rs", 5_000), push(0, "main.rs", json!(null), vec![problem(0, 4, 7, "no version")]), refresh("main.rs", 5_000), json!(["wait", 4_000]), json!(["wait", 2_000]),
        push(0, "other.rs", json!(null), vec![problem(0, 0, 3, "elsewhere")]), problems(json!({})), push(0, "../outside.rs", json!(null), vec![problem(0, 0, 3, "outside")]),
        push(0, ".env", json!(null), vec![problem(0, 0, 3, "secret")]), problems(json!({})), json!(["allow secrets", true]), problems(json!({}))]));
    // Questions that make no sense.
    let bad = [json!({"limit": 0}), json!({"limit": 101}), json!({"severity": 0}), json!({"severity": 5}), json!({"wait_ms": 20_001}), json!({"wait_ms": 20_000}),
        json!({"range": range(0, 0, 1)}), json!({"scope": "file", "path": "main.rs", "range": range(0, 2, 1)}), json!({"scope": "file"}), json!({"path": "main.rs"}),
        json!({"refresh": true}), json!({"scope": "file", "path": "main.rs", "refresh": true, "offset": 1, "expected_generation": "known"}), json!({"offset": 1}),
        json!({"offset": 1, "expected_generation": "known"}), json!({"offset": 0, "expected_generation": 9_999})];
    rows.push((full(&["main.rs"]), std::iter::once(problems(json!({}))).chain(bad.map(problems)).collect()));
    // Filters, pages and long messages.
    let many: Vec<Value> = (0..30).map(|number| {
        let mut one = problem(number % 3, number % 7, 7 + number % 2, &format!("number {number}"));
        one["severity"] = [json!(1), json!(2), json!(3), json!(4), json!(null)][number % 5].clone();
        one["code"] = [json!("E1"), json!(7), json!(null)][number % 3].clone();
        one["source"] = [json!("test"), json!("lint"), json!(null), json!("x*300")][number % 4].clone();
        one["tags"] = [json!(null), json!([1]), json!([2, 1])][number % 3].clone();
        one["relatedInformation"] = match number % 4 {
            0 => Value::Null,
            1 => json!((0..10).map(|at| json!({"location": {"uri": "file://ROOT/other.rs", "range": range(at, 0, 1)}, "message": "see here"})).collect::<Vec<_>>()),
            2 => json!([{"location": {"uri": "file://ROOT/../outside.rs", "range": range(0, 0, 1)}, "message": "outside"}, {"location": {"uri": "file://ROOT/.env", "range": range(0, 0, 1)}, "message": "secret"}]),
            _ => json!([{"location": {"uri": "file://ROOT/main.rs", "range": range(0, 0, 1)}, "message": "é*1500"}]),
        };
        one
    }).collect();
    let mut asks = vec![push(0, "main.rs", json!(1), many), push(0, "other.rs", json!(null), vec![problem(0, 0, 3, "elsewhere")])];
    for more in [json!({"severity": 1}), json!({"severity": 4}), json!({"source": "lint"}), json!({"code": "7"}), json!({"code": "E1"}), json!({"code": "null"}), json!({"limit": 7}),
        json!({"limit": 7, "offset": 7, "expected_generation": "known"}), json!({"limit": 7, "offset": 28, "expected_generation": "known"}), json!({"offset": 99, "expected_generation": "known"})] {
        asks.push(problems(more));
    }
    for at in [range(0, 0, 0), range(0, 7, 7), range(1, 2, 4), json!({"start": {"line": 0, "character": 0}, "end": {"line": 2, "character": 0}}), range(5, 0, 1)] {
        asks.push(problems(json!({"scope": "file", "path": "main.rs", "range": at})));
    }
    asks.push(push(0, "main.rs", json!(1), vec![problem(0, 0, 0, "a point"), problem(0, 6, 6, "another point")]));
    asks.push(problems(json!({"offset": 1, "expected_generation": "known"})));
    for at in [range(0, 0, 0), range(0, 0, 6), range(0, 6, 7)] { asks.push(problems(json!({"scope": "file", "path": "main.rs", "range": at}))) }
    rows.push((one(&["main.rs"]), asks));
    // 8 KB for a message, 128 KB for an answer. Control characters go, and wide characters stay whole.
    let long = |text: &str| push(0, "main.rs", json!(1), vec![problem(0, 0, 3, text), problem(1, 0, 3, "a\u{1b}[31m\u{0}\tb\r\nc\u{85}d")]);
    let heavy = (0..40).map(|number| problem(0, 0, 3 + number, "é*4100")).collect();
    rows.push((one(&["main.rs"]), vec![long("x*8192"), problems(json!({})), long("x*8193"), problems(json!({})), long("é*4097"), problems(json!({})),
        push(0, "main.rs", json!(1), heavy), problems(json!({})), problems(json!({"offset": 15, "expected_generation": "known"})), problems(json!({"offset": 30, "expected_generation": "known"}))]));
    // More documents than the answer lists.
    let mut asks: Vec<Value> = (0..102).map(|number| push(0, &format!("made/{number:03}.rs"), json!(null), vec![])).collect();
    asks.push(problems(json!({})));
    rows.push((one(&["main.rs"]), asks));
    // Two servers for one file, of which the second one can't rename.
    let two = |open: &[&str]| started(open, &[everything(), json!({"textDocumentSync": 2, "definitionProvider": true})]);
    rows.push((two(&["main.rs", "other.rs"]), vec![call("lsp_status", json!({"path": "main.rs"})), push(1, "main.rs", json!(1), vec![problem(0, 3, 6, "of the second")]), problems(json!({})),
        push(0, "main.rs", json!(1), vec![problem(0, 3, 6, "of the first")]), problems(json!({})), json!(["type", "main.rs", 1, "x"]), preview("main.rs", 0, 3), problems(json!({})),
        push(0, "main.rs", json!(2), vec![]), problems(json!({})), json!(["fail", 1, "broken"]), problems(json!({})), answer(both()), apply(1)]));
    rows
}

/// A rename while the user selects text, and while the user stops the agent.
fn selections_and_stops() -> Vec<(Value, Vec<Value>)> {
    let select = |mode: &str| json!(["action", {"EnterMode": mode}]);
    let right = |times: usize| vec![json!(["action", "MoveRight"]); times];
    let down = || json!(["action", "MoveDown"]);
    let mut rows = vec![];
    for (mode, moves) in [("Visual", right(6)), ("Visual", vec![down(), down()]), ("VisualLine", vec![down()]), ("VisualBlock", [vec![down()], right(4)].concat())] {
        let steps = [vec![select(mode)], moves, vec![preview("main.rs", 0, 3), answer(both()), apply(1), json!(["action", "Undo"])]].concat();
        rows.push((started(&["main.rs"], &[everything()]), steps));
    }
    // The selection is in a file that keeps its text.
    let steps = [vec![select("Visual")], right(3), vec![preview("other.rs", 0, 0), answer(edits(&[("other.rs", vec![change(0, 0, 3, "renamed")])])), apply(1)]].concat();
    rows.push((started(&["main.rs", "other.rs"], &[everything()]), steps));
    // Afterwards the file has fewer lines than the selection had.
    for mode in ["Visual", "VisualLine", "VisualBlock"] {
        let mut start = started(&["main.rs"], &[everything()]);
        start["files"]["main.rs"] = json!("a\nb\nold");
        let edit = json!({"range": {"start": {"line": 0, "character": 0}, "end": {"line": 2, "character": 3}}, "newText": "new"});
        rows.push((start, vec![select(mode), down(), down(), preview("main.rs", 2, 0), answer(edits(&[("main.rs", vec![edit])])), apply(1)]));
    }
    let one = || started(&["main.rs"], &[everything()]);
    rows.push((one(), vec![preview("main.rs", 0, 3), answer(main_edit()), json!(["stopping"]), json!(["stop refused"]), apply(1)]));
    rows.push((one(), vec![preview("main.rs", 0, 3), json!(["stopping"]), json!(["stop refused"]), answer(main_edit())]));
    rows
}

fn random_start(random: &mut Random) -> Value {
    let mut open = vec!["main.rs"];
    for name in ["other.rs", "windows.rs", "sub/deep.rs", "no_end.rs", "notes.md"] {
        if random.below(3) == 0 { open.push(name) }
    }
    let first = match random.below(5) { 0 => rename_only(), 1 => json!({"textDocumentSync": 2, "renameProvider": {}}), _ => everything() };
    let features = if random.below(4) == 0 { vec![first, json!({"textDocumentSync": 2, "renameProvider": true})] } else { vec![first] };
    started(&open, &features)
}

/// `x*300` is 300 times x.
fn full(text: &str) -> String {
    match text.split_once('*') {
        Some((unit, count)) if unit.chars().count() == 1 && count.parse::<usize>().is_ok() => unit.repeat(count.parse().unwrap()),
        _ => text.into(),
    }
}

fn file_text(told: &Value) -> String {
    if let Some(text) = told.as_str() { return text.into() }
    let line = told["line"].as_str().unwrap().repeat(told["wide"].as_u64().unwrap() as usize) + "\n";
    line.repeat(told["times"].as_u64().unwrap() as usize)
}

/// Fills in what a step only names, in every text.
fn filled(value: &Value, root: &str) -> Value {
    match value {
        Value::String(text) => json!(full(text).replace("ROOT", root)),
        Value::Array(items) => items.iter().map(|item| filled(item, root)).collect(),
        Value::Object(fields) => fields.iter().map(|(name, value)| (name.replace("ROOT", root), filled(value, root))).collect(),
        other => other.clone(),
    }
}

/// Texts that nobody would read, and times.
fn shortened(value: Value) -> Value {
    match value {
        Value::String(text) if text.len() > LONG => json!({"bytes": text.len(), "hash": agent_disk_revision(&text)}),
        Value::Array(items) => items.into_iter().map(shortened).collect(),
        Value::Object(fields) => fields.into_iter()
            .map(|(name, value)| if name == "received_at_ms" && !value.is_null() { (name, json!("TIME")) } else { (name, shortened(value)) }).collect(),
        other => other,
    }
}

impl Walk {
    async fn new(start: &Value, seed: u64) -> anyhow::Result<Self> {
        let home = std::env::temp_dir().join(format!("red-servers-{}", std::process::id()));
        if home.exists() { std::fs::remove_dir_all(&home)? }
        std::fs::create_dir_all(home.join("work"))?;
        let root = home.join("work").canonicalize()?;
        std::fs::write(home.join("outside.rs"), "old\n")?;
        for (name, text) in start["files"].as_object().unwrap() {
            let path = root.join(name);
            std::fs::create_dir_all(path.parent().unwrap())?;
            std::fs::write(path, file_text(text))?;
        }
        std::os::unix::fs::symlink("other.rs", root.join("link.rs"))?;
        std::fs::hard_link(root.join("windows.rs"), root.join("hard.rs"))?;
        scripted::enable();
        super::super::plugins::begin(true);
        let mut config = Config::default();
        config.lsp.servers.clear();
        for name in ["one", "two"].iter().take(start["servers"].as_array().unwrap().len()) {
            config.lsp.servers.insert(name.to_string(), serde_json::from_value(json!({"command": name, "language_id": "rust", "file_extensions": ["rs"],
                "root_markers": [format!("{name}.toml")], "workspace_name": null}))?);
        }
        let mut buffers = vec![];
        for name in start["open"].as_array().unwrap() {
            buffers.push(Buffer::load_or_create(Some(root.join(name.as_str().unwrap()).to_string_lossy().into_owned())).await?);
        }
        let lsp = Box::new(LspManager::new(config.lsp.clone()));
        let mut editor = Editor::with_size(lsp, 80, 24, config, Theme::default(), buffers)?;
        editor.test_disable_terminal_output();
        editor.agent_manager.set_root(Some(root.clone()));
        for session in ["t", "other"] {
            editor.agent_manager.mark_session_active(session);
            editor.agent_manager.set_turn_id(session, "u1");
        }
        let mut walk = Self { editor, root, random: Random(seed), calls: vec![], plans: vec![], tried: 0, open: vec![], generation: json!(0), known: Value::Null, stopped: Instant::now(),
            frame: RenderBuffer::new(80, 24, &Style::default()), runtime: Runtime::new() };
        walk.editor.open_file_watcher.look_next(false);
        // The servers of the first file start, and say what they can do.
        walk.editor.ensure_buffer_lsp_opened(0).await?;
        walk.take_sent();
        for (server, features) in start["servers"].as_array().unwrap().iter().enumerate() {
            scripted::say(server, json!({"jsonrpc": "2.0", "result": {"capabilities": features}}), Some(1)).await;
        }
        walk.rounds().await?;
        // What red sent up to here is the same in other recordings.
        walk.take_sent();
        walk.open.clear();
        Ok(walk)
    }

    fn finish(self, row: Vec<Value>) -> anyhow::Result<Value> {
        drop(self.editor);
        let outside = self.root.parent().unwrap().to_owned();
        let text = json!(row).to_string().replace(&*self.root.to_string_lossy(), "ROOT").replace(&*outside.to_string_lossy(), "OUTSIDE");
        std::fs::remove_dir_all(outside)?;
        Ok(serde_json::from_str(&text)?)
    }

    /// Only `wait` lets time pass for the servers, however slow this Mac is.
    fn stop_the_clock(&mut self) {
        self.editor.recorder.done = Some(std::mem::replace(&mut self.stopped, Instant::now()));
        scripted::hold_time(self.stopped);
        self.editor.forget_idle_time();
        self.editor.recorder.done = None;
    }

    /// Always with the same runtime, since a new one can take longer on a busy Mac than the servers' own delays.
    async fn one_round(&mut self) -> anyhow::Result<()> {
        self.stop_the_clock();
        self.editor.service_background(&mut self.frame, &mut self.runtime).await?;
        self.editor.open_file_watcher.look_next(false);
        Ok(())
    }

    async fn three_rounds(&mut self) -> anyhow::Result<()> {
        for _ in 0..3 { self.one_round().await? }
        Ok(())
    }

    /// Until red has nothing more to do by itself.
    async fn rounds(&mut self) -> anyhow::Result<()> {
        self.three_rounds().await?;
        while self.editor.agent_lsp.has_workers() {
            self.files_are_read().await?;
            self.three_rounds().await?;
        }
        Ok(())
    }

    /// The thread for an edit is done, but red hasn't looked at the result yet.
    async fn files_are_read(&self) -> anyhow::Result<()> {
        while self.editor.agent_lsp.is_reading() { tokio::time::sleep(Duration::from_millis(1)).await }
        Ok(())
    }

    fn take_sent(&mut self) -> Vec<Value> {
        let mut sent = scripted::sent();
        // Red goes through a hash map to find the calls that are over.
        let is_goodbye = |message: &(usize, Value)| message.1["method"] == "$/cancelRequest";
        for run in sent.chunk_by_mut(|left, right| left.0 == right.0 && is_goodbye(left) && is_goodbye(right)) {
            run.sort_by_key(|message| message.1["params"]["id"].as_u64());
        }
        for (server, message) in &sent {
            if message["method"] == "$/cancelRequest" {
                self.open.retain(|asked| asked.server != *server || json!(asked.id) != message["params"]["id"]);
            } else if let (Some(id), Some(method)) = (message["id"].as_u64(), message["method"].as_str()) {
                self.open.push(Asked { server: *server, id: id as usize, method: method.into(), params: message["params"].clone() });
            }
        }
        sent.into_iter().map(|(server, message)| json!([server, message])).collect()
    }

    async fn step(&mut self, step: Value) -> anyhow::Result<Value> {
        self.take(&step).await?;
        let mut answers = vec![];
        for (number, call) in self.calls.iter_mut().enumerate() {
            let Some(receiver) = call else { continue };
            let heard = match receiver.try_recv() {
                Ok(Ok(mut value)) => {
                    if let Some(plan) = value.get("plan_id").and_then(Value::as_str) {
                        self.plans.push(plan.into());
                        value["plan_id"] = json!(format!("PLAN {}", self.plans.len()));
                    }
                    if let Some(generation) = value.get_mut("generation") { self.generation = std::mem::replace(generation, json!("KNOWN")) }
                    json!({"ok": value})
                }
                Ok(Err(message)) => json!({"error": message}),
                Err(TryRecvError::Empty) => continue,
                Err(TryRecvError::Closed) => json!("nothing"),
            };
            answers.push(json!([number + 1, shortened(heard)]));
            *call = None;
        }
        let sent = self.take_sent();
        let state = self.state();
        Ok(json!([step, answers, shortened(json!(sent)), state]))
    }

    /// `["call", what, session]` waits until red has nothing to do, and after `["start", …]` red has only checked the files of a plan.
    /// `["answer", server, request, message]` and `["say", server, message]` come from a server. After `["answer slowly", …]`
    /// red has read the files of the edit, but not looked at the result yet. `["fail", server, reason]` ends one.
    /// `["type", file, line, text]` changes an open file behind the servers' back, as an edit does before red's next turn.
    /// `["action", …]` is one of red's own, `["disk", …]` and `["delete", …]` another program, and `["look"]` lets red notice
    /// that its open files have changed on disk. `["gone", number]` is a call that nobody waits for any longer.
    /// After `["stopping"]` the user has stopped the agent, which refuses that with `["stop refused"]` and goes on.
    async fn take(&mut self, step: &Value) -> anyhow::Result<()> {
        let root = self.root.to_string_lossy().into_owned();
        let told = filled(step, &root);
        self.stop_the_clock();
        let text = |at: usize| told[at].as_str().unwrap().to_owned();
        let count = |at: usize| told[at].as_u64().unwrap() as usize;
        match text(0).as_str() {
            how @ ("call" | "start") => {
                let receiver = self.start(told[1].clone(), text(2)).await?;
                self.calls.push(Some(receiver));
                if how == "start" { return self.files_are_read().await }
            }
            how @ ("answer" | "answer slowly") => {
                let to = if count(2) == 0 { scripted::asked(count(1)) } else { count(2) };
                self.open.retain(|asked| (asked.server, asked.id) != (count(1), to));
                scripted::say(count(1), told[3].clone(), Some(to)).await;
                if how == "answer slowly" {
                    self.one_round().await?;
                    return self.files_are_read().await;
                }
            }
            "say" => scripted::say(count(1), told[2].clone(), None).await,
            "fail" => {
                self.open.retain(|asked| asked.server != count(1));
                scripted::fail(count(1), text(2)).await;
            }
            "wait" => {
                let time = Duration::from_millis(told[1].as_u64().unwrap());
                self.editor.agent_lsp.postpone(time);
                crate::lsp::manager::recorder::postpone(self.editor.scripted_manager().expect("scripted servers"), time, false);
                scripted::time_passes();
            }
            "type" => {
                let index = self.index_of(&text(1)).expect("an open file");
                let at = super::TextRange::insertion(super::TextPosition::new(count(2), 0));
                self.editor.buffer_manager[index].replace_range_raw(at, &text(3));
                self.editor.buffer_manager[index].refresh_dirty();
                return Ok(());
            }
            "action" => {
                let _ = self.editor.replay_input(Input::Action(serde_json::from_value(told[1].clone())?)).await;
            }
            "disk" => {
                std::fs::write(self.root.join(text(1)), text(2))?;
                return Ok(());
            }
            "delete" => {
                std::fs::remove_file(self.root.join(text(1)))?;
                return Ok(());
            }
            "gone" => {
                self.calls[count(1) - 1] = None;
                return Ok(());
            }
            "turn" => self.editor.agent_manager.set_turn_id("t", text(1)),
            "stopping" => self.editor.agent_manager.begin_stopping("t"),
            "stop refused" => self.editor.agent_manager.interrupt_rejected("t"),
            "root" => self.editor.agent_manager.set_root(Some(self.root.join(text(1)))),
            "allow secrets" => self.editor.config.agent.allow_sensitive_paths = told[1].as_bool().unwrap(),
            "round" => {}
            "look" => self.editor.open_file_watcher.look_next(true),
            other => anyhow::bail!("unknown step {other}"),
        }
        self.rounds().await
    }

    fn index_of(&self, name: &str) -> Option<usize> { self.editor.file_buffer_index(&self.root.join(name)) }

    async fn start(&mut self, mut told: Value, session: String) -> anyhow::Result<Receiver> {
        if told["expected_revision"] == "now" { told["expected_revision"] = self.revision_of(told["path"].as_str().unwrap()) }
        if told["expected_generation"] == "known" { told["expected_generation"] = self.generation.clone() }
        if let Some(number) = told["plan_id"].as_str().and_then(|plan| plan.strip_prefix("PLAN ")?.parse::<usize>().ok()) {
            if let Some(plan) = self.plans.get(number - 1) { told["plan_id"] = json!(plan) }
        }
        let (response, receiver) = oneshot::channel();
        let request = EditorToolRequest { session_id: SessionId::from_raw(session), turn: None, call: serde_json::from_value(told)? };
        self.editor.dispatch_agent_lsp(PendingEditorTool { request, response: response.into() }, &mut self.frame, &mut self.runtime).await;
        Ok(receiver)
    }

    /// As if the agent had just read the file.
    fn revision_of(&self, path: &str) -> Value {
        if let Some(index) = self.index_of(path) { return json!(self.editor.buffer_manager[index].revision()) }
        json!(std::fs::read_to_string(self.root.join(path)).map_or(0, |text| agent_disk_revision(&text)))
    }

    /// `[active file, [vtop, cx, cy], mode, last error, open files, files on disk]`, where null stands for the same as before.
    /// An open file is `[file, text, unsaved, revision, the last undo step]`. If the user selects text, `[[x0, y0, x1, y1], text]`
    /// comes at the end.
    fn state(&mut self) -> Value {
        let editor = &self.editor;
        let window = editor.window_manager.active_window().unwrap();
        let buffers: Vec<Value> = editor.buffer_manager.iter().map(|buffer| {
            let step = buffer.undo_history.latest_transaction().map(|step| json!([step.label, format!("{:?}", step.origin)]));
            json!([buffer.file, buffer.contents(), buffer.is_dirty(), buffer.revision(), step])
        }).collect();
        let mut names = vec![];
        list_files(&self.root, &mut names);
        names.sort();
        let disk: Map<String, Value> = names.into_iter()
            .map(|path| (path.strip_prefix(&self.root).unwrap().to_string_lossy().into_owned(), json!(std::fs::read_to_string(&path).unwrap()))).collect();
        let mut state = shortened(json!([editor.current_buffer().file, [window.vtop, window.cx, window.cy], format!("{:?}", editor.mode), editor.last_error, buffers, disk]));
        let now = state.clone();
        for part in [4, 5] {
            if self.known[part] == state[part] { state[part] = Value::Null }
        }
        self.known = now;
        if let Some(selection) = self.editor.selection {
            let (x0, y0, x1, y1): (usize, usize, usize, usize) = selection.into();
            state.as_array_mut().unwrap().push(json!([[x0, y0, x1, y1], self.editor.selected_text()]));
        }
        state
    }

    fn text_of(&self, name: &str) -> Option<String> {
        match self.index_of(name) {
            Some(index) => Some(self.editor.buffer_manager[index].contents()),
            None => std::fs::read_to_string(self.root.join(name)).ok(),
        }
    }

    fn next_step(&mut self) -> Value {
        let random = &mut self.random;
        let open: Vec<String> = self.editor.buffer_manager.iter().filter_map(|buffer| {
            Some(Path::new(buffer.file.as_deref()?).strip_prefix(&self.root).ok()?.to_string_lossy().into_owned())
        }).collect();
        if !self.open.is_empty() && random.below(10) < 6 {
            let at = random.below(self.open.len());
            return self.server_answer(at);
        }
        let random = &mut self.random;
        // Mostly the newest plan, and seldom one that the agent has used before.
        let is_new = self.plans.len() > self.tried;
        if !self.plans.is_empty() && random.below(20) < if is_new { 10 } else { 1 } {
            self.tried = self.plans.len();
            let plan = self.plans.len() - if random.below(4) == 0 { random.below(self.plans.len()) } else { 0 };
            let how = if random.below(6) == 0 { "start" } else { "call" };
            return by(on(apply(plan), how), if random.below(15) == 0 { "other" } else { "t" });
        }
        let name: String = pick(random, &["main.rs", "main.rs", "main.rs", "other.rs", "windows.rs", "sub/deep.rs", "no_end.rs", "notes.md", "missing.rs", "ignored.rs"]).into();
        let kind = random.below(30);
        match kind {
            0..=10 => {
                let text = self.text_of(&name).unwrap_or_default();
                let places = places(&text);
                let random = &mut self.random;
                let (line, character) = if places.is_empty() || random.below(12) == 0 { (random.below(4), random.below(9)) } else { places[random.below(places.len())] };
                if random.below(4) == 0 { prepare(&name, line, character) } else { preview(&name, line, character) }
            }
            11 | 12 => refresh(&name, [0, 3_000, 20_000][random.below(3)]),
            13 | 14 => problems([json!({}), json!({"scope": "open_buffers"}), json!({"scope": "file", "path": name}), json!({"limit": 1}), json!({"severity": 2})][random.below(5)].clone()),
            15 => call("lsp_status", json!({"path": name})),
            16..=18 => {
                let version = [json!(null), json!(1), json!(2), json!(3)][random.below(4)].clone();
                let found = (0..random.below(3)).map(|number| {
                    let mut one = problem(random.below(3), random.below(4), 4 + random.below(4), &format!("problem {number}"));
                    one["severity"] = json!(1 + random.below(4));
                    one
                }).collect();
                push(0, &name, version, found)
            }
            19 => json!(["type", pick(random, &open), random.below(2), pick(random, &["x", "new old\n", "😀"])]),
            20 => json!(["action", pick(random, &[json!("Undo"), json!("Redo"), json!("MoveDown"), json!({"EnterMode": "Insert"}), json!({"EnterMode": "Normal"}), json!({"InsertCharAtCursorPos": "i"})])]),
            21 | 22 => json!(["action", {"OpenFile": format!("ROOT/{}", pick(random, &["main.rs", "other.rs", "windows.rs", "sub/deep.rs", "no_end.rs"]))}]),
            23 if open.len() > 1 => json!(["action", {"DeleteBuffer": true}]),
            24 | 25 => json!(["disk", pick(random, &["main.rs", "other.rs", "windows.rs", "sub/deep.rs", "no_end.rs"]), pick(random, &["old\n", "old\r\nother old\r\n", "x"])]),
            26 => json!(["wait", pick(random, &[1_000, 4_000, 21_000, 121_000])]),
            27 if random.below(3) == 0 => json!(["turn", pick(random, &["u1", "u2"])]),
            28 if random.below(2) == 0 => json!(["look"]),
            28 if random.below(3) == 0 => json!(["allow secrets", random.below(2) == 0]),
            29 if self.calls.iter().any(Option::is_some) => {
                let waiting: Vec<usize> = self.calls.iter().enumerate().filter_map(|(at, call)| call.as_ref().map(|_| at + 1)).collect();
                json!(["gone", pick(random, &waiting)])
            }
            _ => json!(["round"]),
        }
    }

    fn server_answer(&mut self, at: usize) -> Value {
        let asked = &self.open[at];
        let (server, id, method) = (asked.server, asked.id, asked.method.clone());
        let new_name = asked.params["newName"].as_str().unwrap_or("renamed").to_owned();
        let random = &mut self.random;
        let message = if random.below(14) == 0 {
            json!({"jsonrpc": "2.0", "error": {"code": pick(random, &[-32803, -32801, -32602]), "message": "not now"}})
        } else {
            let result = match method.as_str() {
                "initialize" => json!({"capabilities": pick(random, &[rename_only(), everything()])}),
                "textDocument/rename" => self.workspace_edit(&new_name),
                "textDocument/prepareRename" => pick(random, &[json!(null), json!({"defaultBehavior": true}), range(0, 0, 3), json!({"range": range(0, 0, 3), "placeholder": "old"})]),
                "textDocument/diagnostic" => {
                    let found: Vec<Value> = (0..random.below(3)).map(|number| problem(random.below(3), random.below(3), 3 + random.below(4), &format!("pulled {number}"))).collect();
                    json!({"kind": pick(random, &["full", "full", "full", "unchanged"]), "items": found})
                }
                _ => Value::Null,
            };
            json!({"jsonrpc": "2.0", "result": result})
        };
        let how = if self.random.below(6) == 0 { "answer slowly" } else { "answer" };
        json!([how, server, id, message])
    }

    /// Mostly every "old" of some files, as a good server does it.
    fn workspace_edit(&mut self, new_name: &str) -> Value {
        let mut names = vec![];
        for _ in 0..1 + self.random.below(3) {
            let name = pick(&mut self.random, &["main.rs", "main.rs", "main.rs", "other.rs", "other.rs", "windows.rs", "sub/deep.rs", "no_end.rs", "notes.md"]);
            if !names.contains(&name) { names.push(name) }
        }
        if self.random.below(12) == 0 { names.push(pick(&mut self.random, &["missing.rs", "ignored.rs", ".env", "../outside.rs", "link.rs", "hard.rs"])) }
        let mut files: Vec<(&str, Vec<Value>)> = vec![];
        for name in names {
            let text = self.text_of(name).unwrap_or_else(|| "old\n".into());
            let mut found: Vec<Value> = places(&text).into_iter().map(|(line, at)| change(line, at, at + 3, new_name)).collect();
            if self.random.below(10) == 0 { found.push(change(self.random.below(4), 0, self.random.below(9), "")) }
            files.push((name, found));
        }
        if self.random.below(3) > 0 { return edits(&files) }
        let version = [json!(null), json!(null), json!(1), json!(2)][self.random.below(4)].clone();
        let changes: Vec<Value> = files.into_iter()
            .map(|(name, edits)| json!({"textDocument": {"uri": format!("file://ROOT/{name}"), "version": version}, "edits": edits})).collect();
        json!({"documentChanges": changes})
    }
}

/// Where "old" is, in UTF-16.
fn places(text: &str) -> Vec<(usize, usize)> {
    text.split('\n').enumerate()
        .flat_map(|(line, text)| text.match_indices("old").map(move |(at, _)| (line, text[..at].encode_utf16().count())).collect::<Vec<_>>()).collect()
}

fn list_files(folder: &Path, names: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_symlink() || path.ends_with("red.log") { continue }
        if path.is_dir() { list_files(&path, names) } else { names.push(path) }
    }
}
