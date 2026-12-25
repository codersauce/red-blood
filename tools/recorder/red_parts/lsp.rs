//! Writes down how red reads and writes the messages of language servers, for `red/lsp/fixtures` and
//! `red/system/json_rpc/fixtures`. Part of `tools/recorder`, not of red.
use std::path::Path;

use serde_json::{json, Value};

use super::{lines, Random};
use crate::lsp::{apply_text_edits, file_path, file_uri, text_edit_char_range, workspace_edit_operations, Position, Range, TextEdit};

pub fn run(root: &Path) -> anyhow::Result<()> {
    let lsp = root.join("red/lsp/fixtures");
    let rpc = root.join("red/system/json_rpc/fixtures");
    std::fs::create_dir_all(&lsp)?;
    std::fs::create_dir_all(&rpc)?;
    std::fs::write(lsp.join("uris.jsonl"), lines(uris()))?;
    std::fs::write(lsp.join("workspace_operations.jsonl"), lines(operations()))?;
    std::fs::write(lsp.join("text_edits.jsonl"), lines(text_edits()))?;
    std::fs::write(lsp.join("changes.jsonl"), lines(changes()))?;
    std::fs::write(lsp.join("features.jsonl"), lines(crate::lsp::manager::recorder::features()))?;
    crate::lsp::client::recorder::run(&lsp, &rpc)?;
    std::fs::write(rpc.join("plugin.jsonl"), lines(crate::plugin::rpc::recorder::answers()?))?;
    std::fs::write(rpc.join("codex.jsonl"), lines(crate::codex::recorder::answers()?))?;
    std::fs::write(lsp.join("copilot_sessions.jsonl"), lines(crate::copilot::recorder::sessions()?))?;
    std::fs::write(lsp.join("copilot_files.jsonl"), lines(crate::copilot::recorder::allowed()?))?;
    std::fs::write(lsp.join("copilot_exclusions.jsonl"), lines(crate::copilot::recorder::exclusions()?))?;
    std::fs::write(lsp.join("workspace_edits.jsonl"), lines(crate::lsp::workspace_edit::recorder::run()?))?;
    Ok(())
}

/// Red reads its environment for these, so they come after everything else.
pub fn tools(root: &Path) -> anyhow::Result<()> {
    use crate::language_tools::profiles::selection::recorder;
    let folder = root.join("red/language/fixtures");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("tool_recipes.jsonl"), lines(recorder::recipes()?))?;
    std::fs::write(folder.join("tool_versions.jsonl"), lines(recorder::versions()))?;
    std::fs::write(folder.join("tool_hashes.json"), format!("{}\n", recorder::hashes()?))?;
    std::fs::write(folder.join("tool_sessions.jsonl"), lines(recorder::sessions(false)?))?;
    Ok(())
}

/// Bytes that a program writes: texts, or bytes that aren't UTF-8, each repeated `times`.
#[derive(Clone)]
pub struct Stream(Vec<(Vec<u8>, usize)>);

impl Stream {
    pub fn new(text: &str) -> Self {
        Self(vec![(text.as_bytes().to_vec(), 1)])
    }

    pub fn then(mut self, bytes: impl AsRef<[u8]>, times: usize) -> Self {
        self.0.push((bytes.as_ref().to_vec(), times));
        self
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.0.iter().flat_map(|(bytes, times)| bytes.repeat(*times)).collect()
    }

    pub fn told(&self) -> Value {
        self.0
            .iter()
            .map(|(bytes, times)| match std::str::from_utf8(bytes) {
                Ok(text) => json!({"text": text, "times": times}),
                Err(_) => json!({"bytes": bytes, "times": times}),
            })
            .collect()
    }
}

/// Bodies that each connection gets in its own kind of frame.
pub fn bodies() -> Vec<Stream> {
    let mut all: Vec<Stream> = [
        // answers
        r#"{"jsonrpc":"2.0","id":1,"result":null}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":{"a":[1,2.5,"é世👍",true,null]}}"#,
        r#"{"id":1,"result":1}"#,
        r#"{"jsonrpc":"1.0","id":1,"result":1}"#,
        r#"{"jsonrpc":2.0,"id":1,"result":1}"#,
        r#"{"jsonrpc":"2.0","id":1}"#,
        r#"{"jsonrpc":"2.0","id":"1","result":1}"#,
        r#"{"jsonrpc":"2.0","id":"red-7","result":1}"#,
        r#"{"jsonrpc":"2.0","id":1.0,"result":1}"#,
        r#"{"jsonrpc":"2.0","id":-3,"result":1}"#,
        r#"{"jsonrpc":"2.0","id":9223372036854775807,"result":1}"#,
        r#"{"jsonrpc":"2.0","id":9223372036854775808,"result":1}"#,
        r#"{"jsonrpc":"2.0","id":18446744073709551616,"result":1}"#,
        r#"{"jsonrpc":"2.0","id":null,"result":1}"#,
        r#"{"jsonrpc":"2.0","id":true,"result":1}"#,
        r#"{"jsonrpc":"2.0","id":[1],"result":1}"#,
        r#"{"jsonrpc":"2.0","result":1}"#,
        r#"{"jsonrpc":"2.0","id":1,"id":2,"result":1,"result":2}"#,
        // errors
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"no such method"}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32802,"message":"later","data":{"retriggerRequest":true}}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":1,"message":"with null","data":null}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":1,"message":"more","other":2}}"#,
        r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"parse error"}}"#,
        r#"{"jsonrpc":"2.0","error":{"code":-32700,"message":"parse error"}}"#,
        r#"{"jsonrpc":"2.0","id":"a","error":{"code":1,"message":"m"}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":"1","message":"m"}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":1.5,"message":"m"}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"message":"m"}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":1}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":1,"message":7}}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":null}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":"text"}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":1,"error":{"code":1,"message":"both"}}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":1,"error":null}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"x","error":{"code":1,"message":"and a method"}}"#,
        // requests from the other side
        r#"{"jsonrpc":"2.0","id":5,"method":"workspace/configuration","params":{"items":[{"section":"a"}]}}"#,
        r#"{"jsonrpc":"2.0","id":"five","method":"window/showDocument"}"#,
        r#"{"jsonrpc":"2.0","id":null,"method":"x","params":null}"#,
        r#"{"jsonrpc":"2.0","id":{"a":1},"method":"x","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":1.5,"method":"x","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"x","params":[1,2]}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"x","params":3}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":7,"params":{}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":null}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"x","params":{},"result":1}"#,
        // notifications
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#,
        r#"{"jsonrpc":"2.0","method":"window/logMessage","params":{"type":3,"message":"a\nb"}}"#,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
        r#"{"method":"exit"}"#,
        r#"{"jsonrpc":"2.0","method":"$/progress","params":{"token":7,"value":{"kind":"begin","title":"Indexing"}}}"#,
        r#"{"jsonrpc":"2.0","method":"$/progress","params":{"token":"t","value":{"kind":"report","percentage":"41.5"}}}"#,
        r#"{"jsonrpc":"2.0","method":"$/progress","params":{"token":-1,"value":{}}}"#,
        r#"{"jsonrpc":"2.0","method":"$/progress","params":{"value":1}}"#,
        r#"{"jsonrpc":"2.0","method":"$/progress","params":{"token":"t"}}"#,
        r#"{"jsonrpc":"2.0","method":"$/progress"}"#,
        // diagnostics
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a","version":3,"diagnostics":[]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"diagnostics":[]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a"}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a","diagnostics":[{"range":{"start":{"line":1,"character":2},"end":{"line":3,"character":4}},"severity":2,"code":"E1","source":"s","message":"m","tags":[1,2],"relatedInformation":[{"location":{"uri":"file:///b","range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}}},"message":"there"}],"data":{"x":1},"codeDescription":{"href":"h"}}]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a","diagnostics":[{"range":{"start":{"line":1,"character":2},"end":{"line":3,"character":4}},"code":12,"message":"m"}]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a","diagnostics":[{"range":{"start":{"line":1,"character":2},"end":{"line":3,"character":4}},"severity":5,"message":"m"}]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a","diagnostics":[{"range":{"start":{"line":1,"character":2},"end":{"line":3,"character":4}},"tags":[3],"message":"m"}]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a","diagnostics":[{"range":{"start":{"line":-1,"character":2},"end":{"line":3,"character":4}},"message":"m"}]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a","diagnostics":[{"range":{"start":{"line":1,"character":2},"end":{"line":3,"character":4}},"code":-4,"message":"m"}]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a","diagnostics":[{"message":"no range"}]}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":[1]}"#,
        // other JSON
        "{}", "[]", "[{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":1}]", "1", "\"text\"", "null", "true",
        " \t{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":1} ",
        r#"{"jsonrpc":"2.0","id":1,"result":1e400}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":1E2}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":-0}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":"\ud83d\ude00"}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":"\ud83d"}"#,
        // broken JSON
        "", "{", "{\"id\":1", "{\"id\":1,}", "{'id':1}", "nope", "{\"id\":01}", "{\"id\":1}}", "{\"id\":1} x", "\u{feff}{}",
        "{\"a\":\"\u{1}\"}", "[NaN]",
    ]
    .iter()
    .map(|body| Stream::new(body))
    .collect();
    all.push(Stream::new("{\"id\":1,\"result\":\"").then([0xff, 0xfe], 1).then("\"}", 1));
    for depth in [126, 127, 128, 129] {
        all.push(Stream::new("").then("[", depth).then("]", depth));
    }
    all
}

fn uris() -> Vec<Value> {
    let paths = [
        "/", "/a", "/a/b.rs", "/a//b", "/a/./b", "/a/../b", "/../a", "/a/", "/a b/c%d", "/é/世界/👍.rs", "/a:b", "/-._~", "/a?b#c&d=e+f",
        "/[x]{y}|z\\w", "/a\nb\tc", "/\"q\"'r'", "/a/../../..",
    ];
    let written = paths.iter().map(|path| json!({"path": path, "uri": file_uri(path).map_err(|error| error.to_string()).ok()}));
    let given = [
        "file:///a", "file:///a%20b", "file:///%C3%A9", "file:///%c3%a9", "file:///%C3", "file:///%", "file:///%2", "file:///%zz", "file:///%+1",
        "file:///a%2Fb", "file:///a%00b", "file://localhost/a", "file://localhosta", "file://LOCALHOST/a", "file://host/a", "file://", "file:/a",
        "FILE:///a", "http://a/b", "untitled:Untitled-1", "", "/a", "file:///a?b#c", "file:///a+b", "file:///é", "file:///a/../b", "file:///C%3A/x",
        "file:///a%é", "file:///a%2é",
    ];
    let read = given.iter().map(|uri| match file_path(uri) {
        Ok(path) => json!({"uri": uri, "path": path}),
        Err(error) => json!({"uri": uri, "error": error.to_string()}),
    });
    written.chain(read).collect()
}

fn operations() -> Vec<Value> {
    let edit = json!({"range": {"start": {"line": 0, "character": 1}, "end": {"line": 2, "character": 3}}, "newText": "x\ny"});
    let document = |uri: &str, version: Value| json!({"textDocument": {"uri": uri, "version": version}, "edits": [edit]});
    let given = [
        json!({}), json!(null), json!([]), json!(3), json!({"changes": null, "documentChanges": null}),
        json!({"changes": {}}), json!({"changes": {"file:///b": [edit], "file:///a": [edit, edit], "file:///c": []}}),
        json!({"changes": {"http://a": [edit]}}), json!({"changes": {"file:///a": [{"newText": "x"}]}}), json!({"changes": {"file:///a": edit}}),
        json!({"changes": {}, "documentChanges": []}),
        json!({"documentChanges": []}), json!({"documentChanges": [document("file:///b", json!(4)), document("file:///a", json!(null))]}),
        json!({"documentChanges": [{"textDocument": {"uri": "file:///a"}, "edits": []}]}),
        json!({"documentChanges": [document("nope", json!(1))]}), json!({"documentChanges": [document("file:///a", json!("4"))]}),
        json!({"documentChanges": [{"edits": []}]}), json!({"documentChanges": [7]}),
        json!({"documentChanges": [{"kind": "create", "uri": "file:///new"}]}),
        json!({"documentChanges": [{"kind": "create", "uri": "file:///new", "options": {"overwrite": true, "ignoreIfExists": true, "other": 1}}]}),
        json!({"documentChanges": [{"kind": "create", "uri": "file:///new", "options": null}]}),
        json!({"documentChanges": [{"kind": "create", "uri": "file:///new", "options": {"overwrite": null}}]}),
        json!({"documentChanges": [{"kind": "create", "uri": "file:///new", "options": {"overwrite": "yes"}}]}),
        json!({"documentChanges": [{"kind": "create"}]}), json!({"documentChanges": [{"kind": "create", "uri": 7}]}),
        json!({"documentChanges": [{"kind": "create", "uri": "x:/new"}]}),
        json!({"documentChanges": [{"kind": "rename", "oldUri": "file:///a", "newUri": "file:///b", "options": {"overwrite": true}}]}),
        json!({"documentChanges": [{"kind": "rename", "oldUri": "file:///a", "newUri": "file:///b", "options": {"ignoreIfExists": true}}]}),
        json!({"documentChanges": [{"kind": "rename", "oldUri": "file:///a"}]}), json!({"documentChanges": [{"kind": "rename", "newUri": "file:///a"}]}),
        json!({"documentChanges": [{"kind": "delete", "uri": "file:///a", "options": {"recursive": true, "ignoreIfNotExists": true}}]}),
        json!({"documentChanges": [{"kind": "delete", "uri": "file:///a"}]}),
        json!({"documentChanges": [{"kind": "copy", "uri": "file:///a"}]}),
        json!({"documentChanges": [{"kind": 7, "uri": "file:///a"}]}),
        json!({"documentChanges": [document("file:///a", json!(1)), {"kind": "delete", "uri": "file:///a"}, document("file:///b", json!(1))]}),
        json!({"changes": {"file:///a": [edit]}, "changeAnnotations": {"a": {"label": "l", "needsConfirmation": false}}}),
        json!({"changes": {"file:///a": [edit]}, "changeAnnotations": {"a": {"label": "l", "needsConfirmation": true}}}),
        json!({"changes": {"file:///a": [edit]}, "changeAnnotations": {"a": {"label": "l"}}}),
        json!({"changes": {"file:///a": [edit]}, "changeAnnotations": {"a": 1}}),
        json!({"changes": {"file:///%41": [edit], "file:///A": []}}),
    ];
    given.iter().map(|value| match workspace_edit_operations(value) {
        Ok(operations) => json!({"given": value, "operations": operations}),
        Err(error) => json!({"given": value, "error": error.to_string()}),
    }).collect()
}

const TEXTS: [&str; 8] = [
    "", "one\ntwo\nthree", "one\ntwo\n", "a\r\nb\r\n\r\nc", "é世👍x\n👨‍👩‍👧 y\n", "a\rb\u{2028}c\u{85}d\n", "\n\n\n", "    indented {\n\t}\n",
];
const NEW: [&str; 9] = ["", "", "x", "new\n", "\n", "\r\n", "世", "👍", "two\nlines"];

fn text_edits() -> Vec<Value> {
    let mut random = Random(11);
    let mut all = Vec::new();
    for round in 0..1200 {
        let text = TEXTS[round % TEXTS.len()];
        let count = [1, 1, 2, 3, 5][random.below(5)];
        let edits: Vec<TextEdit> = (0..count).map(|_| random_edit(&mut random, text)).collect();
        let ranges: Vec<Value> = edits.iter().map(|edit| match text_edit_char_range(text, &edit.range) {
            Ok((start, end)) => json!([start, end]),
            Err(error) => json!(error.to_string()),
        }).collect();
        let applied = match apply_text_edits(text, &edits) {
            Ok(text) => json!({"text": text}),
            Err(error) => json!({"error": error.to_string()}),
        };
        all.push(json!({"text": text, "edits": edits, "ranges": ranges, "applied": applied}));
    }
    all
}

/// Mostly places inside the text, sometimes a line or a column too far, and sometimes the end before the start.
fn random_edit(random: &mut Random, text: &str) -> TextEdit {
    let units: Vec<usize> = text.split('\n').map(|line| line.encode_utf16().count()).collect();
    let mut place = || {
        let past_the_end = usize::from(random.below(30) == 0);
        let line = random.below(units.len() + past_the_end);
        let width = units.get(line).copied().unwrap_or(0);
        let too_far = usize::from(random.below(25) == 0);
        Position { line, character: random.below(width + 1 + too_far) }
    };
    let (mut start, mut end) = (place(), place());
    if (start.line, start.character) > (end.line, end.character) && random.below(20) > 0 {
        std::mem::swap(&mut start, &mut end);
    }
    TextEdit { range: Range { start, end }, new_text: NEW[random.below(NEW.len())].to_string() }
}

/// What a server is told when a text changes to another one without a list of edits.
fn changes() -> Vec<Value> {
    let mut random = Random(12);
    let long = "let value = compute(first, second);\r\nlet é = \"世界\";\n".repeat(4);
    let mut all = Vec::new();
    for round in 0..900 {
        let old = if round % 3 == 0 { long.clone() } else { TEXTS[round % TEXTS.len()].to_string() };
        let mut new = old.clone();
        for _ in 0..random.below(4) {
            let edit = super::samples::random_edit(&mut random, &new, 0, new.len());
            new.replace_range(edit.start..edit.end, edit.text);
        }
        if random.below(12) == 0 {
            new = new.replace("\r\n", "\n");
        }
        let told = crate::lsp::RealLspClient::benchmark_incremental_document_change(&old, &new);
        all.push(json!({"old": old, "new": new, "changes": told}));
    }
    all
}
