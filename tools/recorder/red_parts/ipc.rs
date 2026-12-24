//! The protocol between a terminal and a detached red, for `red/session/session_ipc/fixtures/messages.jsonl`. Each line is
//! `[question, input, answer]`. For `client` and `server` the input is a line as it arrives, and the answer is what red writes
//! for the message it read, or `{"error": …}`.
use std::path::Path;

use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

use super::lines;
use crate::session_ipc::*;

const RENDER: &str = r#"{"revision":7,"lines":[],"cursor":[3,4]}"#;

pub fn run(root: &Path) -> anyhow::Result<()> {
    let mut asked = Vec::new();
    for line in client() {
        asked.push(json!(["client", line, written::<ClientMessage>(&line)]));
    }
    for line in server() {
        asked.push(json!(["server", line, written::<ServerMessage>(&line)]));
    }
    for (columns, rows) in [(0, 1), (1, 0), (1, 1), (80, 24), (4096, 3), (4096, 4), (4097, 1), (3, 4096), (1, 4097), (128, 96), (128, 97), (65535, 65535)] {
        let answer = validate_terminal_size(columns, rows).err().map(|error| error.to_string());
        asked.push(json!(["size", [columns, rows], answer]));
    }
    for name in ["default", "a", "A-b_c.9", "", ".", "..", "a/b", "a b", "é", "a\n", "x\0", "../x"] {
        let answer = match SessionPaths::new(Path::new("/tmp/run"), name) {
            Ok(paths) => json!([paths.socket, paths.token, paths.pid]),
            Err(error) => json!({"error": error.to_string()}),
        };
        asked.push(json!(["paths", name, answer]));
    }
    // How long a line may be, with its line feed.
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    for (length, ended) in [(MAX_FRAME_BYTES - 1, true), (MAX_FRAME_BYTES, true), (MAX_FRAME_BYTES - 1, false), (MAX_FRAME_BYTES, false), (0, false), (5, false)] {
        let mut bytes = vec![b' '; length];
        bytes.extend_from_slice(if ended { b"\n" } else { b"" });
        let answer = runtime.block_on(async { read_frame::<_, Value>(&mut tokio::io::BufReader::new(&bytes[..])).await });
        asked.push(json!(["spaces", [length, ended], answer.map_or_else(|error| json!({"error": error.to_string()}), |found| json!(found))]));
    }
    for length in [MAX_FRAME_BYTES - 40, MAX_FRAME_BYTES - 39, MAX_FRAME_BYTES] {
        // An error message has the same size around its text whatever the text is.
        let message = ServerMessage::Error { message: "x".repeat(length) };
        let answer = runtime.block_on(async { write_frame(&mut tokio::io::sink(), &message).await });
        asked.push(json!(["written", length, answer.err().map(|error| error.to_string())]));
    }
    let folder = root.join("red/session/session_ipc/fixtures");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("messages.jsonl"), lines(asked)).map_err(Into::into)
}

fn written<T: Serialize + DeserializeOwned>(line: &str) -> Value {
    match serde_json::from_slice::<T>(line.as_bytes()) {
        Ok(message) => json!(serde_json::to_string(&message).expect("a message that was just read")),
        Err(error) => json!({"error": error.to_string()}),
    }
}

fn input(event: &str) -> String {
    format!(r#"{{"type":"input","sequence":1,"event":{event}}}"#)
}

fn client() -> Vec<String> {
    let mut lines: Vec<String> = [
        r#"{"type":"connect","protocol_version":5,"reconnect_token":"a-b","last_revision":null,"columns":100,"rows":30,"focused":false}"#,
        r#"{"type":"connect","protocol_version":5,"reconnect_token":"é\u0001\"\\/","last_revision":18446744073709551615,"columns":1,"rows":65535,"focused":true}"#,
        r#"{"type":"connect","protocol_version":4}"#,
        r#"{"protocol_version":5,"last_revision":3,"type":"connect","something":"new"}"#,
        r#"{"type":"connect"}"#,
        r#"{"type":"connect","protocol_version":5,"columns":65536}"#,
        r#"{"type":"connect","protocol_version":-1}"#,
        r#"{"type":"connect","protocol_version":5.0}"#,
        r#"{"type":"connect","protocol_version":"5"}"#,
        r#"{"type":"connect","protocol_version":5,"rows":null}"#,
        r#"{"type":"connect","protocol_version":5,"protocol_version":5}"#,
        r#"{"type":"stop_control","protocol_version":5,"reconnect_token":"t"}"#,
        r#"{"type":"stop_control","protocol_version":5}"#,
        r#"{"type":"clipboard_read_result","result":{"Ok":null}}"#,
        r#"{"type":"clipboard_read_result","result":{"Ok":"text\r\n"}}"#,
        r#"{"type":"clipboard_read_result","result":{"Err":"no"}}"#,
        r#"{"type":"clipboard_read_result","result":{"Err":null}}"#,
        r#"{"type":"clipboard_read_result","result":{"ok":"x"}}"#,
        r#"{"type":"clipboard_read_result","result":{"Ok":"a","Err":"b"}}"#,
        r#"{"type":"clipboard_read_result","result":"Ok"}"#,
        r#"{"type":"clipboard_result","message":"Copied"}"#,
        r#"{"type":"resize","columns":80,"rows":0}"#,
        r#"{"type":"resize","columns":80}"#,
        r#"{"type":"focus","focused":true}"#,
        r#"{"type":"focus","focused":1}"#,
        r#"{"type":"heartbeat"}"#,
        r#"{"type":"heartbeat","more":[1,{"a":null}]}"#,
        r#" { "type" : "detach" } "#,
        "{\"type\":\"stop\"}\r\n",
        r#"{"type":"Stop"}"#,
        r#"{"type":"nothing"}"#,
        r#"{"type":null}"#,
        r#"{"kind":"stop"}"#,
        r#"{"type":"stop"} x"#,
        r#"{"type":"stop""#,
        r#"["stop"]"#,
        r#"["resize",{"columns":1,"rows":2}]"#,
        r#""stop""#,
        "null",
        "",
        r#"{"type":"input","event":{"kind":"paste","text":"x"}}"#,
        r#"{"type":"input","sequence":2,"event":{"kind":"paste","text":"x"},"clipboard":null}"#,
        r#"{"type":"input","sequence":2,"event":{"kind":"paste","text":"x"},"clipboard":{"primary":"Unavailable","system_write_only":true}}"#,
        r#"{"type":"input","sequence":2,"event":{"kind":"paste","text":"x"},"clipboard":{"primary":"unavailable","system_write_only":false}}"#,
        r#"{"type":"input","sequence":2,"event":{"kind":"paste","text":"x"},"clipboard":{"primary":"read_only","system_write_only":false}}"#,
        r#"{"type":"input","sequence":2,"event":{"kind":"paste","text":"x"},"clipboard":{}}"#,
    ]
    .map(str::to_owned)
    .to_vec();
    lines.extend(primaries());
    for code in [
        r#"{"character":"a"}"#, r#"{"character":"é"}"#, r#"{"character":"\u0000"}"#, r#"{"character":"👍"}"#, r#"{"character":"\ud83d\udc4d"}"#,
        r#"{"character":"e\u0301"}"#, r#"{"character":""}"#, r#"{"character":"\ud83d"}"#, r#"{"character":7}"#, r#"{"function":12}"#, r#"{"function":0}"#,
        r#"{"function":255}"#, r#"{"function":256}"#, r#"{"Function":1}"#, r#""character""#, r#""enter""#, r#""backspace""#, r#""escape""#, r#""tab""#,
        r#""back_tab""#, r#""delete""#, r#""left""#, r#""right""#, r#""up""#, r#""down""#, r#""home""#, r#""end""#, r#""page_up""#, r#""page_down""#,
        r#""insert""#, r#"{"enter":null}"#, r#"{"enter":1}"#,
    ] {
        lines.push(input(&format!(r#"{{"kind":"key","code":{code},"modifiers":[]}}"#)));
    }
    for rest in [
        r#""modifiers":["control","alt","shift"]"#, r#""modifiers":["shift","shift"]"#, r#""modifiers":["super"]"#, r#""modifiers":null"#, r#""key_kind":"press""#,
        r#""modifiers":[],"key_kind":"press""#, r#""modifiers":[],"key_kind":"repeat""#, r#""modifiers":[],"key_kind":"release""#, r#""modifiers":[],"key_kind":null"#,
    ] {
        lines.push(input(&format!(r#"{{"kind":"key","code":"enter",{rest}}}"#)));
    }
    for event in [
        r#"{"kind":"terminal_appearance","appearance":"Dark"}"#, r#"{"kind":"terminal_appearance","appearance":"Light"}"#,
        r#"{"kind":"terminal_appearance","appearance":"dark"}"#, r#"{"kind":"paste","text":"\u007f\u2028\u0008\u000c\t\u001b[0m"}"#,
        r#"{"kind":"paste_chunk","text":"é世","final_chunk":true}"#, r#"{"kind":"paste_chunk","text":"","final_chunk":false}"#, r#"{"kind":"paste_chunk","text":""}"#,
        r#"{"text":"later","kind":"paste"}"#, r#"{"kind":"none"}"#, "7",
    ] {
        lines.push(input(event));
    }
    for (kind, modifiers) in [
        (r#"{"Down":"Left"}"#, r#""""#), (r#"{"Up":"Right"}"#, r#""SHIFT""#), (r#"{"Drag":"Middle"}"#, r#""CONTROL""#), (r#""Moved""#, r#""ALT""#),
        (r#""ScrollDown""#, r#""SHIFT | CONTROL""#), (r#""ScrollUp""#, r#""ALT | SHIFT | CONTROL""#), (r#""ScrollLeft""#, r#""SUPER""#),
        (r#""ScrollRight""#, r#""HYPER | META""#), (r#""ScrollUp""#, r#""0x40""#), (r#""ScrollUp""#, r#""SHIFT | 0x80""#), (r#""ScrollUp""#, r#""NOPE""#),
        (r#""ScrollUp""#, r#""shift""#), (r#""ScrollUp""#, r#""SHIFT|ALT""#), (r#""ScrollUp""#, "0"), (r#""ScrollUp""#, "[]"), (r#""Down""#, r#""""#),
        (r#"{"Down":"left"}"#, r#""""#), (r#"{"Moved":null}"#, r#""""#),
    ] {
        lines.push(input(&format!(r#"{{"kind":"mouse","event":{{"kind":{kind},"column":5,"row":65535,"modifiers":{modifiers}}}}}"#)));
    }
    lines.push(input(r#"{"kind":"mouse","event":{"kind":"Moved","column":5,"row":1}}"#));
    lines
}

/// Every kind of primary selection as red itself writes it.
fn primaries() -> Vec<String> {
    use crate::clipboard::{ClipboardCapabilities, PrimarySelection};
    let mut found = vec![ClipboardCapabilities::default()];
    let kinds = [PrimarySelection::Unavailable, PrimarySelection::ReadWrite, PrimarySelection::WriteOnly];
    found.extend(kinds.map(|primary| ClipboardCapabilities { primary, system_write_only: true }));
    found
        .into_iter()
        .map(|capabilities| {
            let message = ClientMessage::Input { sequence: u64::MAX, event: InputEvent::Paste { text: String::new() }, clipboard: Some(capabilities) };
            serde_json::to_string(&message).unwrap()
        })
        .collect()
}

fn server() -> Vec<String> {
    let mut lines = vec![
        r#"{"type":"clipboard_read"}"#.to_owned(), r#"{"type":"primary_read"}"#.to_owned(), r#"{"type":"detached"}"#.to_owned(), r#"{"type":"stopped"}"#.to_owned(),
        r#"{"type":"error","message":"No \"é\""}"#.to_owned(), r#"{"type":"error"}"#.to_owned(), r#"{"type":"render","delta":{}}"#.to_owned(),
        r#"{"type":"register_write","target":"system","base64":"AA=="}"#.to_owned(), r#"{"type":"register_write","target":"primary","base64":"not base64"}"#.to_owned(),
        r#"{"type":"register_write","target":"System","base64":""}"#.to_owned(), r#"{"type":"clipboard_write","text":"a","final_chunk":false}"#.to_owned(),
        r#"{"type":"clipboard_write","text":"a"}"#.to_owned(),
        format!(r#"{{"type":"connected","protocol_version":5,"render":{RENDER}}}"#),
        format!(r#"{{"type":"connected","protocol_version":5,"render":{RENDER},"clipboard":{{}}}}"#),
        format!(r#"{{"type":"connected","protocol_version":5,"render":{RENDER},"clipboard":{{"enabled":true,"max_bytes":0}}}}"#),
        format!(r#"{{"type":"connected","protocol_version":5,"render":{RENDER},"clipboard":{{"enabled":false,"something":1}}}}"#),
        format!(r#"{{"type":"connected","protocol_version":5,"render":{RENDER},"clipboard":null}}"#),
        format!(r#"{{"type":"connected","protocol_version":5,"render":{RENDER},"clipboard":{}}}"#, serde_json::to_string(&crate::config::ClipboardConfig::default()).unwrap()),
        format!(r#"{{"type":"render","sequence":0,"delta":{RENDER}}}"#),
    ];
    for cursor in [
        "null", r#"{"position":[1,2],"shape":"default","color":null}"#, r#"{"position":null,"shape":"steady_block","color":{"Rgb":{"r":1,"g":2,"b":3}}}"#,
        r#"{"position":[1,2],"shape":"SteadyBlock","color":null}"#, r#"{"shape":"default"}"#, r#"{"position":[1],"shape":"default","color":null}"#,
    ] {
        lines.push(format!(r#"{{"type":"render","sequence":9,"delta":{{"revision":1,"lines":[],"cursor":[0,0],"cursor_state":{cursor}}}}}"#));
    }
    for shape in ["blinking_block", "blinking_underscore", "steady_underscore", "blinking_bar", "steady_bar"] {
        lines.push(format!(r#"{{"type":"render","sequence":9,"delta":{{"revision":1,"lines":[],"cursor":[0,0],"cursor_state":{{"position":[1,2],"shape":"{shape}","color":null}}}}}}"#));
    }
    for line in [
        r#"{"row":0,"text":"plain"}"#, r#"{"row":3,"text":"a","spans":[]}"#, r#"{"row":-1,"text":"a"}"#, r#"{"row":18446744073709551615,"text":"a"}"#,
        r#"{"row":1,"text":"ab","spans":[{"text":"a","style":{}},{"text":"b","style":{"fg":null,"bg":null,"bold":false,"italic":false}}]}"#,
        r#"{"row":1,"text":"ab","spans":[{"text":"ab","style":{"fg":{"Rgb":{"r":255,"g":0,"b":7}},"bg":{"Rgba":{"r":1,"g":2,"b":3,"a":4}},"bold":true,"italic":true,"underline":true}}]}"#,
        r#"{"row":1,"text":"ab","spans":[{"text":"ab","style":{"fg":null,"bg":null,"bold":false,"italic":false,"underline":false}}]}"#,
        r#"{"row":1,"text":"ab","spans":[{"text":"ab"}]}"#,
        r##"{"row":1,"text":"ab","spans":[{"text":"ab","style":{"fg":"#ff0000","bg":null,"bold":false,"italic":false}}]}"##,
        r#"{"row":1,"text":"ab","spans":[{"text":"ab","style":{"fg":{"Rgb":{"r":256,"g":0,"b":7}},"bg":null,"bold":false,"italic":false}}]}"#,
    ] {
        lines.push(format!(r#"{{"type":"render","sequence":9,"delta":{{"revision":1,"lines":[{line}],"cursor":[12,0]}}}}"#));
    }
    lines
}
