//! Plays scripted sessions with Copilot's language server and writes down each message in both directions. Also asks
//! which files Copilot may see. Part of `tools/recorder`, not of red. `copy-lsp` puts it at `src/copilot/recorder.rs`.
//!
//! There's no process: the script says what the server writes and what the user does. The timer of `run` isn't
//! part of it, so 15 seconds without an answer are a `cancel`.
use super::*;
use crate::recorder::Random;

pub(crate) mod scripted;

pub fn sessions() -> Result<Vec<Value>> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let mut all = scripts();
    all.extend((0..200).map(random_script));
    all.iter().map(|steps| runtime.block_on(play(steps))).collect()
}

async fn play(script: &[Value]) -> Result<Value> {
    let (sender, mut events) = mpsc::channel(512);
    let mut protocol = Protocol { writer: Vec::new(), next_id: 0, pending: HashMap::new(), completion: None, document: None };
    let mut steps = Vec::new();
    for step in script {
        let result = act(&mut protocol, step, &sender).await;
        let sent = messages(&std::mem::take(&mut protocol.writer)).await?;
        let mut reported = Vec::new();
        while let Ok(event) = events.try_recv() {
            reported.push(told(event));
        }
        let mut answer = json!({"step": step, "sent": sent, "events": reported});
        match result {
            Ok(true) => answer["ready"] = json!(true),
            Ok(false) => {}
            Err(error) => {
                answer["stopped"] = json!(format!("Copilot: {error:#}"));
                steps.push(answer);
                break;
            }
        }
        steps.push(answer);
    }
    Ok(json!(steps))
}

async fn act(protocol: &mut Protocol<Vec<u8>>, step: &Value, events: &mpsc::Sender<Event>) -> Result<bool> {
    let item = || serde_json::from_value(step["item"].clone()).expect("an item");
    let command = match step["do"].as_str().expect("a step") {
        // The first message has the version and the process in it. `run` builds it, so only its number counts here.
        "initialize" => {
            protocol.request("initialize", json!({}), Pending::Initialize).await?;
            return Ok(false);
        }
        "receive" => return handle_message(protocol, step["message"].clone(), events).await,
        "cancel" => {
            protocol.cancel().await?;
            return Ok(false);
        }
        "complete" => {
            protocol.complete(request(step)).await?;
            return Ok(false);
        }
        "sign in" => Control::SignIn,
        "finish sign in" => Control::FinishSignIn(step["command"].clone()),
        "sign out" => Control::SignOut,
        "shown" => Control::Shown(item()),
        "accepted" => Control::Accepted(item()),
        "respond" => Control::Respond { id: step["id"].clone(), result: step["result"].clone() },
        other => panic!("unknown step {other}"),
    };
    protocol.control(command).await?;
    Ok(false)
}

fn request(step: &Value) -> CompletionRequest {
    let text = step["text"].as_str().expect("a text");
    let position = end_position(text);
    CompletionRequest {
        snapshot: Snapshot {
            generation: step["generation"].as_u64().expect("a generation"),
            buffer_id: crate::buffer::Buffer::new(None, String::new()).id(),
            revision: 7,
            cursor: TextPosition { line: position.line, character: 0 },
            uri: step["uri"].as_str().expect("a file").to_string(),
            selected_completion_info: step.get("selected").map(|text| SelectedCompletionInfo {
                range: Range { start: Position { line: 0, character: 0 }, end: Position { line: 0, character: 1 } },
                text: text.as_str().expect("a text").to_string(),
            }),
        },
        language_id: "rust".to_string(),
        contents: text.to_string(),
        position,
        tab_size: 4,
        insert_spaces: true,
        automatic: step["automatic"] == json!(true),
    }
}

async fn messages(bytes: &[u8]) -> Result<Vec<Value>> {
    let mut reader = BufReader::new(bytes);
    let mut all = Vec::new();
    while let Some(body) = crate::lsp::client::read_lsp_frame(&mut reader).await? {
        all.push(serde_json::from_slice(&body)?);
    }
    Ok(all)
}

fn told(event: Event) -> Value {
    match event {
        Event::Status(text) => json!({"status": text}),
        Event::SignIn { user_code, command } => json!({"sign_in": user_code, "command": command}),
        Event::SignInFinished { error } => json!({"signed_in": error.is_none(), "error": error}),
        Event::Message { id, message, actions } => json!({"message": message, "id": id, "actions": actions}),
        Event::Completion { snapshot, items } => json!({"completion": snapshot.generation, "items": items}),
        Event::Stopped(text) => json!({"stopped": text}),
    }
}

fn receive(message: Value) -> Value {
    json!({"do": "receive", "message": message})
}

fn complete(generation: u64, uri: &str, text: &str) -> Value {
    json!({"do": "complete", "generation": generation, "uri": uri, "text": text, "automatic": generation % 2 == 0})
}

/// Red is ready after these two.
fn ready() -> Vec<Value> {
    vec![json!({"do": "initialize"}), receive(json!({"jsonrpc": "2.0", "id": 1, "result": {"capabilities": {}}}))]
}

fn scripts() -> Vec<Vec<Value>> {
    let mut all = Vec::new();
    for answer in [
        json!({"id": 1}), json!({"id": 1, "result": null}), json!({"id": 1, "result": 3, "error": null}), json!({"id": 1, "error": {"code": 1, "message": "no"}}),
        json!({"id": 1, "error": {}}), json!({"id": 1, "error": "text"}), json!({"id": 1, "error": false}), json!({"id": 1, "result": {}, "error": {"message": 7}}),
        json!({"id": 2, "result": {}}), json!({"id": "1", "result": {}}), json!({"id": -1, "result": {}}), json!({"id": 1.0, "result": {}}), json!({"result": {}}),
        json!({"id": 1, "method": 7, "result": {}}), json!([]), json!(null), json!("text"),
    ] {
        all.push(vec![json!({"do": "initialize"}), receive(answer), json!({"do": "sign in"})]);
    }
    all.extend(after_ready(requests().into_iter().map(|message| vec![receive(message)])));
    all.extend(after_ready(sign_ins()));
    all.extend(after_ready(completions()));
    all
}

fn after_ready(steps: impl IntoIterator<Item = Vec<Value>>) -> Vec<Vec<Value>> {
    steps.into_iter().map(|steps| ready().into_iter().chain(steps).collect()).collect()
}

/// What the server asks and says on its own.
fn requests() -> Vec<Value> {
    let long = "é\u{7}".repeat(1500);
    let actions: Vec<Value> = (0..20).map(|number| json!({"title": number})).collect();
    let section = |name: Value| json!({"id": 9, "method": "workspace/configuration", "params": {"items": [{"section": name}, {}, {"section": "http"}]}});
    vec![
        section(json!("telemetry")), section(json!("telemetry.telemetryLevel")), section(json!("telemetry.other")), section(json!(null)), section(json!(7)), section(json!("")),
        json!({"id": 9, "method": "workspace/configuration"}), json!({"id": 9, "method": "workspace/configuration", "params": {"items": {}}}),
        json!({"id": 9, "method": "workspace/configuration", "params": {"items": [1, null]}}), json!({"id": "nine", "method": "workspace/configuration", "params": {"items": []}}),
        json!({"id": null, "method": "window/showDocument", "params": {"uri": "https://a"}}), json!({"id": 1.5, "method": "workspace/applyEdit"}),
        json!({"id": {"a": 1}, "method": "unknown/request"}), json!({"id": 9, "method": ""}),
        json!({"id": 9, "method": "window/showMessageRequest", "params": {"message": "Sure?", "actions": [{"title": "Yes"}, "no"]}}),
        json!({"id": 9, "method": "window/showMessageRequest", "params": {"message": long, "actions": actions}}),
        json!({"id": 9, "method": "window/showMessageRequest"}), json!({"id": 9, "method": "window/showMessageRequest", "params": {"message": 1, "actions": {}}}),
        json!({"id": 1, "method": "window/showDocument", "result": {}}),
        json!({"method": "didChangeStatus", "params": {"message": "", "kind": "Normal"}}), json!({"method": "didChangeStatus", "params": {"message": "Busy", "kind": "Normal"}}),
        json!({"method": "didChangeStatus", "params": {"busy": true}}), json!({"method": "didChangeStatus"}), json!({"method": "didChangeStatus", "params": {"message": long}}),
        json!({"method": "window/showMessage", "params": {"type": 1, "message": "a\r\n\tb\u{1b}[0m\u{85}c"}}), json!({"method": "window/logMessage", "params": {"message": "log"}}),
        json!({"method": "workspace/applyEdit", "params": {}}),
    ]
}

fn sign_ins() -> Vec<Vec<Value>> {
    let finish = json!({"command": "github.copilot.finishDeviceFlow", "arguments": [1], "title": "Sign in"});
    let sign_in = |answer: Value| vec![json!({"do": "sign in"}), receive(answer)];
    let mut all = vec![
        sign_in(json!({"id": 2, "result": {"userCode": "AB-12", "command": finish}})), sign_in(json!({"id": 2, "result": {"userCode": "AB\u{1b}-12"}})),
        sign_in(json!({"id": 2, "result": {"status": "AlreadySignedIn"}})), sign_in(json!({"id": 2, "result": null})), sign_in(json!({"id": 2, "result": {"userCode": 12}})),
        sign_in(json!({"id": 2, "error": {"message": "no network"}})), sign_in(json!({"id": 2, "error": {"code": 1}})),
    ];
    for answer in [json!({"id": 2, "result": null}), json!({"id": 2, "error": {"message": "late"}})] {
        all.push(vec![json!({"do": "finish sign in", "command": finish}), receive(answer.clone()), receive(answer)]);
    }
    for command in [json!(null), json!({"command": "rm"}), json!({"command": 7}), json!("github.copilot.finishDeviceFlow")] {
        all.push(vec![json!({"do": "finish sign in", "command": command}), json!({"do": "sign out"}), receive(json!({"id": 2, "error": {"message": "unheard"}}))]);
    }
    all.push(vec![json!({"do": "respond", "id": null, "result": {"title": "Yes"}}), json!({"do": "respond", "id": "x", "result": null})]);
    all
}

fn completions() -> Vec<Vec<Value>> {
    let item = |text: &str| json!({"insertText": text});
    let answer = |id: u64, items: Value| receive(json!({"id": id, "result": {"items": items}}));
    let (a, b) = ("file:///work/a.rs", "file:///work/b.rs");
    let range = json!({"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 2}});
    let full = json!({"insertText": "x", "range": range, "command": {"command": "github.copilot.didAcceptCompletionItem", "arguments": ["id"]}, "own": {"kept": [1]}, "filterText": null});
    let other = json!({"insertText": "x", "command": {"command": "other"}});
    let mut selected = complete(1, a, "ab");
    selected["selected"] = json!("abc");
    let mut all = vec![
        vec![complete(1, a, "fn a"), answer(2, json!([item("x")])), complete(2, a, "fn a"), complete(3, a, "fn a👍\n"), answer(4, json!([])), complete(4, a, "a\r\nb"), complete(5, b, "b"), answer(5, json!([item("late")])), answer(6, json!([item("y")]))],
        vec![complete(1, a, "a"), json!({"do": "cancel"}), json!({"do": "cancel"}), answer(2, json!([item("late")])), complete(2, a, "")],
        vec![selected, receive(json!({"id": 2, "error": {"message": "no"}})), receive(json!({"id": 2, "result": {"items": []}}))],
        vec![complete(1, a, "a"), receive(json!({"id": 2, "error": {"message": ""}})), complete(2, a, "a"), json!({"do": "sign out"}), receive(json!({"id": 3, "result": {"items": []}}))],
        vec![complete(1, a, "a"), complete(2, a, "a"), receive(json!({"id": 3, "result": {"items": []}})), json!({"do": "sign out"})],
        vec![json!({"do": "shown", "item": full}), json!({"do": "accepted", "item": full}), json!({"do": "accepted", "item": other}), json!({"do": "accepted", "item": item("x")}), json!({"do": "shown", "item": item("")})],
    ];
    let many: Vec<Value> = (0..12).map(|number| item(&number.to_string())).collect();
    for items in [
        json!([full, other, item("")]), json!(many), json!([{}, 1, null, {"insertText": 7}, {"insertText": null}, item("after")]), json!(null), json!({}), json!("text"),
        json!([{"insertText": "x", "range": null, "command": null}, {"insertText": "x", "range": 3}, {"insertText": "x", "range": {"start": {"line": -1, "character": 0}, "end": {"line": 0, "character": 0}}}]),
        json!([{"insertText": "x".repeat(MAX_SUGGESTION_BYTES)}, {"insertText": "x".repeat(MAX_SUGGESTION_BYTES + 1)}, item("z")]),
    ] {
        all.push(vec![complete(1, a, "a"), answer(2, items)]);
    }
    all.push(vec![complete(1, a, "a"), receive(json!({"id": 2, "result": null}))]);
    all
}

fn random_script(seed: u64) -> Vec<Value> {
    let mut random = Random(seed + 1);
    let mut steps = ready();
    let mut requests = 1;
    for generation in 1..=15 {
        let texts = ["", "a", "a\nb", "é👍", "a\r\n"];
        let uri = ["file:///work/a.rs", "file:///work/b.rs"][random.below(3) / 2];
        let step = match random.below(10) {
            0..=3 => complete(generation, uri, texts[random.below(texts.len())]),
            4..=6 => {
                let id = 1 + random.below(requests + 1);
                match random.below(4) {
                    0 => receive(json!({"id": id, "error": {"message": format!("error {id}")}})),
                    1 => receive(json!({"id": id, "result": {"userCode": "C", "command": {"command": "github.copilot.finishDeviceFlow"}}})),
                    _ => receive(json!({"id": id, "result": {"items": [{"insertText": format!("answer {id}")}]}})),
                }
            }
            7 => json!({"do": "cancel"}),
            8 => json!({"do": (["sign in", "sign out"][random.below(2)])}),
            _ => json!({"do": "finish sign in", "command": {"command": "github.copilot.finishDeviceFlow"}}),
        };
        if !matches!(step["do"].as_str(), Some("receive" | "cancel")) {
            requests += 1;
        }
        steps.push(step);
    }
    steps
}

/// Which files of a real folder Copilot may see. ROOT stands for the folder. `outside` lies next to it.
pub fn allowed() -> Result<Vec<Value>> {
    let folder = tempfile::tempdir()?;
    let root = folder.path().join("root");
    for file in ["src/main.rs", "src/.env", "src/.env.local", "keys/a.pem", "keys/b.key", ".git/config", "sub/.git/x", "node_modules/a/b.js", "a b.txt", "é.rs", "../outside/file"] {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().expect("a folder"))?;
        std::fs::write(path, "x")?;
    }
    for (target, link) in [("../keys/a.pem", "src/harmless.rs"), ("../../outside/file", "src/out.rs"), ("main.rs", "src/same.rs"), ("../../outside", "src/folder"), ("missing", "src/dangling.rs")] {
        std::os::unix::fs::symlink(target, root.join(link))?;
    }
    let paths = [
        "src/main.rs", "src/new.rs", "src/.env", "src/.env.local", "src/.environment", "keys/a.pem", "keys/b.key", ".git/config", "sub/.git/x", "node_modules/a/b.js", "a b.txt", "é.rs",
        "src/harmless.rs", "src/out.rs", "src/same.rs", "src/folder/file", "src/dangling.rs", "missing/new.rs", "../outside/file", "../root/src/main.rs", "src/../keys/a.pem", "src", "",
    ];
    let patterns: [&[&str]; 14] = [
        &[], &["*"], &["*", "!*.rs"], &["src"], &["src/"], &["/src/*.rs"], &["main.rs", "!src/main.rs"], &["**/b.js"], &["node_modules/**"], &["[a"], &["src/[mn]*.rs"], &["a\\ b.txt", "# comment", ""], &["*.RS"], &["é.rs", "src/*/file"],
    ];
    let mut all = Vec::new();
    let defaults = CopilotConfig::default();
    let mut ask = |config: &CopilotConfig, kind: Value| {
        for path in paths {
            for bytes in [0, config.max_file_bytes, config.max_file_bytes + 1] {
                if bytes > 0 && path != "src/main.rs" {
                    continue;
                }
                all.push(json!({"patterns": kind, "path": path, "bytes": bytes, "allowed": config.allows(&root, &root.join(path), bytes)}));
            }
        }
    };
    ask(&defaults, json!("default"));
    for list in patterns {
        let config = CopilotConfig { excluded_patterns: list.iter().map(|pattern| pattern.to_string()).collect(), ..Default::default() };
        ask(&config, json!(list));
    }
    Ok(all)
}

const EXCLUDED: [&str; 24] = [
    "a", "b.x", "ab", "a b", "a,b", "{a}", "[a]", "!a", "#a", "a-b", "]", "é", "a\\b", ".x", "C", "a/b.x", "a/ab", "a/b/ab.x", "b/a/b", "b/b.x", "ab/é/a", "a b/a", "b/{a,b}", "a/b/a/b/b.x",
];

/// Which files the user's patterns leave to Copilot. The first line has the files. The next ones have patterns, and the numbers of
/// the allowed files. Red shows no file if it can't read a pattern.
pub fn exclusions() -> Result<Vec<Value>> {
    const PIECES: [&str; 34] = [
        "a", "a", "a", "b", "b", "ab", ".x", "é", "*", "*", "*", "**", "**", "?", "/", "/", "/", "/", "**/", "/**", "{", "{", ",", "}", "}", "\\", "[ab]", "[!a]", "[^b-é]", "[a", "]", "-", "!", " ",
    ];
    let folder = tempfile::tempdir()?;
    let written = [
        "", "/", "!", "//", "\\", "\\/", "*", "**", "***", "/**", "**/", "/*", "a/", "a\\/", "/a", "\\/a", "\\!a", "\\#a", "#a", "!#a", "a\\ ", "a\\  ", " a", "a b", "a\\ b", "[]a]", "[!]a]", "[a-]", "[-a]", "[b-a]",
        "[a-", "[", "[]", "[!]", "[/]", "a[/]b.x", "a[!b]b.x", "a[^b]ab", "[é]", "??", "?", "{a}", "{a,}", "{,a}", "{}", "{,}", "{a,b", "a,b", "a}", "\\{a}", "\\{a\\}", "{a,b}/ab", "{a,b}/", "{a/,b}", "{/a,b.x}", "/{a,b}",
        "{a/b.x,ab}", "{**/ab,a}", "{a/**,b}", "a/{**,b}", "a/{**/b.x,ab}", "a/**/b.x", "a/**/**/b.x", "**/**/ab", "a**", "a**/b.x", "**a", "**b.x", "a/**b.x", "a/**", "a/**/", "**/b", "{a,{b,ab}}/**", "*{a,b}*", "*.x", "*/*", "*/",
        "**/é/**", "a\\\\b", "[a\\]", "[\\]a]", "A", "a\\/b.x", "a\\/**", "**\\/ab", "a/\\**", "a\t", "a\n", "a\nb", "a\r",
    ];
    let mut all = vec![json!({"files": EXCLUDED})];
    let mut ask = |patterns: Vec<String>| {
        let config = CopilotConfig { excluded_patterns: patterns, ..Default::default() };
        let allowed: Vec<usize> = (0..EXCLUDED.len()).filter(|&i| config.allows(folder.path(), &folder.path().join(EXCLUDED[i]), 1)).collect();
        all.push(json!({"patterns": config.excluded_patterns, "allowed": allowed}));
    };
    // Those in folders come first, because some of the others are the folders.
    for file in EXCLUDED.iter().rev() {
        let path = folder.path().join(file);
        std::fs::create_dir_all(path.parent().expect("a folder"))?;
        std::fs::write(path, "x").or_else(|error| if folder.path().join(file).exists() { Ok(()) } else { Err(error) })?;
    }
    for pattern in written {
        ask(vec![pattern.to_string()]);
        ask(vec!["*".to_string(), format!("!{pattern}")]);
    }
    for seed in 0..4000 {
        let mut random = Random(0x7e57_ab1e ^ (seed + 1) * 0x9e37_79b9);
        ask((0..1 + random.below(3)).map(|_| {
            let start = if random.below(4) == 0 { "!" } else { "" };
            start.to_string() + &(0..1 + random.below(6)).map(|_| PIECES[random.below(PIECES.len())]).collect::<String>()
        }).collect());
    }
    Ok(all)
}
