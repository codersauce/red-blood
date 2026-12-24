//! Plays scripted sessions with one language server and writes down each message in both directions. Part of
//! `tools/recorder`, not of red. `copy-lsp` puts it at `src/lsp/client/recorder/sessions.rs`.
//!
//! There's no process: the script says what the server writes. Red numbers its requests across the whole program, so a
//! recording numbers them by their order in the session, from 1. Where red walks through a hash map, messages or events
//! that belong together are sorted.
use super::super::*;
use super::told;
use crate::lsp::DocumentChange;
use crate::recorder::Random;

pub fn run(runtime: &tokio::runtime::Runtime) -> anyhow::Result<Vec<Value>> {
    let mut all = scripts();
    all.extend((0..300).map(random_script));
    all.iter().map(|script| runtime.block_on(play(script))).collect()
}

struct Session {
    client: RealLspClient,
    sent: mpsc::Receiver<OutboundMessage>,
    server: mpsc::Sender<InboundMessage>,
    /// Red's number of each request, in the order of the session.
    requests: Vec<i64>,
    texts: HashMap<String, String>,
}

async fn play(script: &Value) -> anyhow::Result<Value> {
    let config: LanguageServerConfig = serde_json::from_value(script["server"].clone())?;
    let (sender, sent) = mpsc::channel(4096);
    let (server, events) = mpsc::channel(512);
    let mut client = RealLspClient::with_test_channels(sender, events, config, PathBuf::from("/work"));
    client.initialized = false;
    let mut session = Session { client, sent, server, requests: Vec::new(), texts: HashMap::new() };
    let mut steps = Vec::new();
    for step in script["steps"].as_array().into_iter().flatten() {
        let failed = session.act(step).await.err().map(|error| error.to_string());
        let mut sent = session.sent()?;
        let events = session.events().await?;
        sent.extend(session.sent()?);
        let mut told = json!({"step": step, "sent": sent, "events": events, "status": session.client.server_status_for_file("")});
        if let Some(error) = failed {
            told["failed"] = json!(error);
        }
        if let Some(change) = session.texts.get("") {
            told["text"] = json!(change);
        }
        steps.push(told);
        session.texts.remove("");
    }
    let told = json!({"server": script["server"], "steps": steps}).to_string();
    // A relative file is looked for in the current folder, which has a random name.
    let here = std::env::current_dir()?.display().to_string();
    Ok(serde_json::from_str(&without_times(&told).replace(&here, "/HERE"))?)
}

/// Messages say how long a request took, which differs a bit each time.
fn without_times(text: &str) -> String {
    const BEFORE: &str = "timed out after ";
    let mut parts = text.split(BEFORE);
    let mut all = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let rest = part.trim_start_matches(|character: char| character.is_ascii_digit() || character == '.');
        all.extend([BEFORE, "TIME", rest.strip_prefix('s').expect("a time in seconds")]);
    }
    all
}

impl Session {
    async fn act(&mut self, step: &Value) -> Result<(), LspError> {
        let text = |key: &str| step[key].as_str().unwrap_or_default().to_string();
        let file = text("file");
        let client = &mut self.client;
        match step["do"].as_str().unwrap_or_default() {
            "start" => client.initialize().await?,
            "open" => {
                self.texts.insert(file.clone(), text("text"));
                client.did_open_with_language_id(&file, &text("text"), &text("language")).await?;
            }
            "change" => {
                self.texts.insert(file.clone(), text("text"));
                client.did_change(&file, text("text")).await?;
            }
            "edit" => {
                let changes: Vec<TextDocumentContentChangeEvent> = serde_json::from_value(step["changes"].clone())?;
                let before = step["before"].as_str().map_or_else(|| self.texts.get(&file).cloned().unwrap_or_default(), str::to_string);
                let after = changes.iter().try_fold(before.clone(), |text, change| {
                    let edit = crate::lsp::TextEdit { range: change.range.clone().expect("a range"), new_text: change.text.clone() };
                    crate::lsp::apply_text_edits(&text, &[edit])
                })?;
                self.texts.insert(file.clone(), after.clone());
                self.texts.insert(String::new(), after.clone());
                let change = DocumentChange { before: ropey::Rope::from_str(&before), after: ropey::Rope::from_str(&after), changes };
                client.did_change_edits(&file, change).await?;
            }
            "save" => client.did_save(&file, &self.texts.get(&file).cloned().unwrap_or_default()).await?,
            "close" => client.did_close(&file).await?,
            "request" => {
                client.send_request(&text("method"), step["params"].clone(), step["force"] == true).await?;
            }
            "notify" => client.send_notification(&text("method"), step["params"].clone(), step["force"] == true).await?,
            "complete" => {
                let trigger = text("trigger").chars().next();
                client.request_completion(&file_uri(&file)?, 1, 2, trigger).await?;
            }
            "diagnose" => {
                client.request_diagnostics(&file_uri(&file)?).await?;
            }
            "cancel" => {
                let id = self.requests[step["request"].as_u64().unwrap_or(1) as usize - 1];
                client.cancel_request_for_file(&file, id).await?;
            }
            "edited" => {
                let request = ServerRequest { id: step["id"].clone(), method: "workspace/applyEdit".into(), params: Value::Null, source: None };
                client.respond_workspace_edit(&request, step["applied"] == true, step["reason"].as_str()).await?;
            }
            // The server writes a message. `to` is the number of the request it answers, if red got that far.
            "receive" => {
                let mut message = step["message"].clone();
                if let Some(number) = step["to"].as_u64() {
                    let Some(id) = self.requests.get(number as usize - 1) else { return Ok(()) };
                    message["id"] = json!(id);
                }
                if let Err(error) = process_lsp_message(message.to_string().as_bytes(), &self.server).await {
                    let _ = self.server.send(InboundMessage::ProcessingError(error)).await;
                }
            }
            "breaks" => {
                let error = LspError::ProtocolError(text("reason"));
                let _ = self.server.send(InboundMessage::ProcessingError(error)).await;
            }
            // Time goes by, in milliseconds.
            "wait" => {
                let time = Duration::from_millis(step["for"].as_u64().unwrap_or(0));
                client.pending_responses.values_mut().for_each(|request| request.timestamp -= time);
                client.pending_diagnostics.values_mut().for_each(|due| *due -= time);
            }
            other => panic!("unknown step {other}"),
        }
        Ok(())
    }

    fn sent(&mut self) -> anyhow::Result<Vec<Value>> {
        read_sent(&mut self.sent, &mut self.requests)
    }

    /// What red's editor gets, until there's nothing left.
    async fn events(&mut self) -> anyhow::Result<Vec<Value>> {
        let mut all = Vec::new();
        loop {
            let waiting = !self.client.response_rx.is_empty();
            match self.client.recv_response().await {
                Ok(None) if !waiting => break,
                Ok(None) => {}
                Ok(Some((message, method))) => {
                    let request = match &message {
                        InboundMessage::Message(message) => message.request.as_ref().map(|request| request.params.clone()),
                        InboundMessage::Error(message) => message.request.as_ref().map(|request| request.params.clone()),
                        _ => None,
                    };
                    let mut event = told(message);
                    for key in ["answer", "error", "failed"] {
                        if let Some(id) = event.get(key).and_then(Value::as_i64) {
                            event[key] = self.number(Some(id));
                        }
                    }
                    event["method_of_request"] = json!(method);
                    event["params_of_request"] = json!(request.filter(|_| method.as_deref() != Some("initialize")));
                    all.push(event);
                }
                Err(error) => {
                    all.push(json!({"poll_failed": error.to_string()}));
                    break;
                }
            }
        }
        for run in all.chunk_by_mut(|left, right| left.get("failed").is_some() && right.get("failed").is_some()) {
            run.sort_by_key(|event| event["failed"].as_i64());
        }
        Ok(all)
    }

    fn number(&self, id: Option<i64>) -> Value {
        number(&self.requests, id)
    }
}

/// Requests that were never sent have no number. Neither has an answer to nothing.
fn number(requests: &[i64], id: Option<i64>) -> Value {
    json!(requests.iter().position(|other| Some(*other) == id).map(|at| at + 1))
}

/// What red sent since the last look.
pub(super) fn read_sent(from: &mut mpsc::Receiver<OutboundMessage>, requests: &mut Vec<i64>) -> anyhow::Result<Vec<Value>> {
    let mut all = Vec::new();
    while let Ok(message) = from.try_recv() {
        all.push(match message {
            OutboundMessage::Request(request) => {
                json!({"id": request.id, "jsonrpc": "2.0", "method": request.method, "params": request.params})
            }
            OutboundMessage::Notification(message) => serde_json::from_slice(&notification_body(&message)?)?,
            OutboundMessage::Response(ServerResponse { id, error: Some(error), .. }) => json!({"jsonrpc": "2.0", "id": id, "error": error}),
            OutboundMessage::Response(ServerResponse { id, result, .. }) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        });
    }
    let is_check = |message: &Value| message["method"] == "textDocument/diagnostic";
    for run in all.chunk_by_mut(|left, right| is_check(left) && is_check(right)) {
        run.sort_by_key(|message| message["params"]["textDocument"]["uri"].to_string());
    }
    for message in &mut all {
        if message.get("method").is_some() && message.get("id").is_some() {
            requests.push(message["id"].as_i64().unwrap_or(0));
            message["id"] = json!(requests.len());
        }
        if message["method"] == "$/cancelRequest" {
            message["params"]["id"] = number(requests, message["params"]["id"].as_i64());
        }
        if message["method"] == "initialize" {
            message["params"] = json!("see first_messages.jsonl");
        }
    }
    Ok(all)
}

fn features(value: Value) -> Value {
    json!({"do": "receive", "to": 1, "message": {"jsonrpc": "2.0", "result": {"capabilities": value, "serverInfo": {"name": "test"}}}})
}

fn incremental() -> Value {
    features(json!({"textDocumentSync": 2, "diagnosticProvider": {"interFileDependencies": true, "workspaceDiagnostics": false}, "hoverProvider": true}))
}

fn full() -> Value {
    features(json!({"textDocumentSync": 1, "diagnosticProvider": {"interFileDependencies": true, "workspaceDiagnostics": false}}))
}

fn open(file: &str, text: &str) -> Value {
    json!({"do": "open", "file": file, "text": text, "language": "rust"})
}

fn change(file: &str, text: &str) -> Value {
    json!({"do": "change", "file": file, "text": text})
}

fn on(what: &str, file: &str) -> Value {
    json!({"do": what, "file": file})
}

fn wait(milliseconds: u64) -> Value {
    json!({"do": "wait", "for": milliseconds})
}

fn hover() -> Value {
    json!({"do": "request", "method": "textDocument/hover", "params": {"at": 1}})
}

fn answer(to: usize, result: Value) -> Value {
    json!({"do": "receive", "to": to, "message": {"jsonrpc": "2.0", "result": result}})
}

fn error(to: usize, code: i64, data: Value) -> Value {
    json!({"do": "receive", "to": to, "message": {"jsonrpc": "2.0", "error": {"code": code, "message": "no", "data": data}}})
}

fn receive(message: Value) -> Value {
    json!({"do": "receive", "message": message})
}

fn edit(file: &str, changes: Value) -> Value {
    json!({"do": "edit", "file": file, "changes": changes})
}

fn at(line: usize, from: usize, to: usize, text: &str) -> Value {
    json!({"range": {"start": {"line": line, "character": from}, "end": {"line": line, "character": to}}, "text": text})
}

fn scripts() -> Vec<Value> {
    let start = || json!({"do": "start"});
    let plain = json!({"command": "server"});
    let settings = json!({"command": "server", "settings": {"a": {"b": {"c": 1}, "x": [1]}, "a.b": "dotted", "d": null}});
    let play = |steps: Vec<Value>| json!({"server": plain.clone(), "steps": steps});
    let mut all = vec![
        // Everything waits for the first answer.
        play(vec![start(), open("/work/a.rs", "one\n"), change("/work/a.rs", "two\n"), on("save", "/work/a.rs"), hover(), incremental(), wait(300), change("/work/a.rs", "two!\n")]),
        play(vec![start(), open("/work/a.rs", "one\n"), change("/work/a.rs", "two\n"), full(), change("/work/a.rs", "three\n"), wait(300)]),
        play(vec![start(), open("/work/a.rs", "one\n"), on("close", "/work/a.rs"), incremental()]),
        play(vec![start(), json!({"do": "request", "method": "x", "params": null, "force": true}), json!({"do": "notify", "method": "y", "params": {}, "force": true}), incremental()]),
        // The first answer is an error, damaged, late, or never comes.
        play(vec![start(), hover(), open("/work/a.rs", "x"), error(1, -1, Value::Null), hover(), on("save", "/work/a.rs"), change("/work/a.rs", "y")]),
        play(vec![start(), hover(), hover(), answer(1, json!({"nothing": 1})), hover()]),
        play(vec![start(), hover(), features(json!({"textDocumentSync": 9})), hover()]),
        play(vec![start(), hover(), wait(30_100), features(json!({})), hover()]),
        play(vec![start(), hover(), json!({"do": "breaks", "reason": "the pipe is gone"}), hover(), wait(300)]),
        play(vec![start(), incremental(), incremental(), hover()]),
        // The queue before the first answer has a limit.
        play([vec![start()], (0..513).map(|_| hover()).collect(), vec![hover(), incremental()]].concat()),
        // Answers come late, twice, or for nothing.
        play(vec![start(), incremental(), hover(), hover(), hover(), answer(3, json!("second")), answer(2, json!(null)), answer(2, json!("again")), wait(30_100), answer(4, json!("late")), receive(json!({"jsonrpc": "2.0", "id": 99999, "result": 1}))]),
        play(vec![start(), incremental(), hover(), error(2, -32603, json!({"x": 1})), error(2, -32603, Value::Null), hover(), wait(29_000), hover(), wait(1_100), wait(29_000)]),
        play(vec![start(), incremental(), hover(), json!({"do": "breaks", "reason": "stopped"}), hover(), answer(2, json!(1)), change("/work/a.rs", "x")]),
        play(vec![start(), incremental(), hover(), json!({"do": "cancel", "file": "/work/a.rs", "request": 2}), error(2, -32800, Value::Null)]),
        // Diagnostics that red asks for.
        play(vec![start(), incremental(), open("/work/a.rs", "x"), change("/work/a.rs", "xy"), wait(200), change("/work/a.rs", "xyz"), wait(200), wait(60), change("/work/a.rs", "1"), wait(260), answer(2, json!({"kind": "full", "items": []})), wait(10)]),
        play(vec![start(), incremental(), open("/work/a.rs", "x"), open("/work/b.rs", "x"), change("/work/a.rs", "xy"), change("/work/b.rs", "xy"), wait(260), error(2, -32802, Value::Null), error(3, -32802, json!({"retriggerRequest": false})), wait(200), wait(60)]),
        play(vec![start(), incremental(), open("/work/a.rs", "x"), on("diagnose", "/work/a.rs"), on("diagnose", "/work/a.rs"), error(2, -32801, Value::Null), wait(260), error(3, -32800, Value::Null), wait(260), on("diagnose", "/work/a.rs"), error(4, -32603, Value::Null), wait(260)]),
        play(vec![start(), incremental(), open("/work/a.rs", "x"), on("diagnose", "/work/a.rs"), on("close", "/work/a.rs"), error(2, -32802, Value::Null), wait(260)]),
        play(vec![start(), incremental(), open("/work/a.rs", "x"), open("/work/b.rs", "x"), receive(json!({"id": "r", "method": "workspace/diagnostic/refresh"})), wait(260)]),
        play(vec![start(), features(json!({"textDocumentSync": 2})), open("/work/a.rs", "x"), change("/work/a.rs", "xy"), wait(260), on("diagnose", "/work/a.rs")]),
        // Edits in order, against another text than the server has, and for files that aren't open.
        play(vec![start(), incremental(), open("/work/a.rs", "one\ntwo 世👍\n"), edit("/work/a.rs", json!([at(0, 0, 3, "1"), at(1, 4, 5, ""), at(1, 4, 6, "x")])), edit("/work/a.rs", json!([])), json!({"do": "edit", "file": "/work/a.rs", "before": "other\n", "changes": [at(0, 0, 1, "O")]}), edit("/work/b.rs", json!([at(0, 0, 0, "new")]))]),
        play(vec![start(), full(), open("/work/a.rs", "one\ntwo\n"), edit("/work/a.rs", json!([at(0, 0, 3, "1")])), edit("/work/a.rs", json!([at(0, 0, 1, "2"), at(1, 0, 0, "3")]))]),
        play(vec![start(), features(json!({"textDocumentSync": 0})), open("/work/a.rs", "one"), change("/work/a.rs", "two"), on("save", "/work/a.rs"), on("close", "/work/a.rs")]),
        play(vec![start(), features(json!({"textDocumentSync": {"openClose": false, "change": 2, "save": {"includeText": true}}})), open("/work/a.rs", "a\r\nb"), change("/work/a.rs", "a\nb"), on("save", "/work/a.rs"), on("save", "/work/none.rs")]),
        play(vec![start(), incremental(), open("/work/dir/../a.rs", "x"), change("/work/a.rs", "y"), open("relative é.rs", "x"), on("close", "/work/a.rs"), change("/work/a.rs", "z")]),
        // Completion.
        play(vec![start(), incremental(), json!({"do": "complete", "file": "/work/a.rs"}), json!({"do": "complete", "file": "/work/a.rs", "trigger": "."}), json!({"do": "complete", "file": "/work/a.rs", "trigger": "世"})]),
        // What a server asks for.
        play(vec![start(), incremental(), receive(json!({"id": 1, "method": "window/workDoneProgress/create", "params": {"token": 1}})), receive(json!({"id": null, "method": "client/registerCapability", "params": {}})),
            receive(json!({"id": "e", "method": "workspace/applyEdit", "params": {"edit": {}}})), json!({"do": "edited", "id": "e", "applied": false, "reason": "no"}), json!({"do": "edited", "id": 7, "applied": true}),
            receive(json!({"method": "window/logMessage", "params": {"type": 1}})), receive(json!({"method": "$/progress", "params": {"token": 1, "value": {"kind": "end"}}})),
            receive(json!({"method": "textDocument/publishDiagnostics", "params": {"uri": "file:///work/a.rs", "diagnostics": []}})), receive(json!({"method": "textDocument/publishDiagnostics", "params": {}})), hover()]),
        json!({"server": settings, "steps": [start(), incremental(), receive(json!({"id": 1, "method": "workspace/configuration", "params": {"items": [
            {}, {"section": "a"}, {"section": "a.b"}, {"section": "a.b.c"}, {"section": "a.b.c.d"}, {"section": "a.x.0"}, {"section": ""}, {"section": "d"}, {"section": "none"}, {"section": null}, {"scopeUri": "file:///x", "section": "a.x"}]}})),
            receive(json!({"id": 2, "method": "workspace/configuration"})), receive(json!({"id": 3, "method": "workspace/configuration", "params": {"items": 1}}))]}),
    ];
    all.push(play(vec![start(), receive(json!({"id": 1, "method": "workspace/configuration", "params": {"items": [{"section": "a"}, {}]}})), hover(), incremental()]));
    all
}

/// Sessions with everything at random, on two files. Some answers are for requests that red hasn't sent.
fn random_script(seed: u64) -> Value {
    let mut random = Random(1000 + seed);
    let files = ["/work/a.rs", "/work/b.rs"];
    let texts = ["", "one\n", "fn a() {}\nfn b() {}\n", "é世👍\r\nx\r\n", "one\ntwo\nthree\n"];
    let mut steps = vec![json!({"do": "start"})];
    let late = random.below(6);
    let first = match random.below(4) {
        0 => full(),
        1 => features(json!({"textDocumentSync": {"change": 2, "save": {"includeText": true}}, "diagnosticProvider": {"interFileDependencies": false, "workspaceDiagnostics": false}})),
        _ => incremental(),
    };
    for number in 0..24 {
        if number == late {
            steps.push(first.clone());
        }
        let file = files[random.below(2)];
        let request = 2 + random.below(5);
        steps.push(match random.below(16) {
            0 | 1 => open(file, texts[random.below(5)]),
            2..=5 => change(file, texts[random.below(5)]),
            6 => on("save", file),
            7 => on("close", file),
            8 | 9 => wait([100, 260, 1000, 30_100][random.below(4)]),
            10 => hover(),
            11 => on("diagnose", file),
            12 => json!({"do": "receive", "to": request, "message": {"jsonrpc": "2.0", "result": {"kind": "full", "items": []}}}),
            13 => json!({"do": "receive", "to": request, "message": {"jsonrpc": "2.0", "error": {"code": ([-32800, -32801, -32802, -1][random.below(4)]), "message": "no"}}}),
            14 => receive(json!({"id": 9, "method": "workspace/diagnostic/refresh"})),
            _ => edit(file, json!([at(0, 0, 0, ["x", "世", "\n"][random.below(3)])])),
        });
    }
    json!({"server": {"command": "server"}, "steps": steps})
}
