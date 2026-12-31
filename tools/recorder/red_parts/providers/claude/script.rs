//! What the editor and Claude do next in a random conversation. Mostly what the real one would, and sometimes not.
use std::path::Path;

use serde_json::{json, Value};
use uuid::Uuid;

use super::{super::super::{agents::images, Random}, trust, Program, Session};
use crate::agent_backend::{backend::AgentBackend, ids::*, types::*};

const SESSIONS: usize = 320;
/// From this one on, prompts bring pictures and Claude reads some. A prompt then has a list of them at its end.
const PICTURES: usize = 260;
const PLAYERS: usize = 4;

/// With `rules_answered`, Claude may also answer red's question about the user's rules (#650). That changes the course of a
/// conversation, so the recordings from before that question go without.
pub async fn sessions(work: &Path, rules_answered: bool) -> anyhow::Result<Vec<Value>> {
    trust(work, &work.join("w"))?;
    // Every conversation has a program of its own, so several can run at once.
    let mut players = tokio::task::JoinSet::new();
    for first in 0..PLAYERS {
        let work = work.to_path_buf();
        players.spawn(async move {
            let mut rows = vec![];
            for number in (first..SESSIONS).step_by(PLAYERS) {
                let random = Random(7000 + number as u64);
                rows.push((number, conversation(&work, number, random, rules_answered).await.map_err(|error| error.context(format!("conversation {number}")))?));
            }
            anyhow::Ok(rows)
        });
    }
    let mut rows = vec![];
    while let Some(played) = players.join_next().await { rows.extend(played??) }
    rows.sort_by_key(|(number, _)| *number);
    Ok(rows.into_iter().map(|(_, row)| row).collect())
}

/// What the stand-in and the editor remember.
struct Script {
    random: Random,
    session: Session,
    steps: Vec<Value>,
    /// The turn as Claude knows it, and whether it echoed the prompt.
    turn: String,
    accepted: bool,
    /// Tools that Claude said it uses: id, name and input.
    offers: Vec<(String, String, Value)>,
    /// Ids of Claude's questions, and red's requests without an answer.
    questions: Vec<String>,
    open: Vec<Value>,
    turns: u64,
    named: u64,
    asked: i64,
    pictures: bool,
    rules_answered: bool,
}

async fn conversation(work: &Path, number: usize, mut random: Random, rules_answered: bool) -> anyhow::Result<Value> {
    let sensitive = random.below(4) == 0;
    let effort = [json!("high"), json!(null)][random.below(2)].clone();
    let model = json!({"model": "opus", "effort": effort});
    let mut program = Program::new(&work.join(format!("claude{number}{}", if rules_answered { "-answered" } else { "" })))?;
    let session = Session::open(work, &mut program, sensitive, &model).await?;
    let mut script = Script {
        random, session, steps: vec![], turn: String::new(), accepted: false, offers: vec![], questions: vec![], open: vec![],
        turns: 0, named: 0, asked: 0, pictures: number >= PICTURES, rules_answered,
    };
    let length = 20 + script.random.below(50);
    for _ in 0..length {
        if script.session.over { break }
        script.step().await?;
    }
    script.session.backend.shutdown();
    Ok(json!({"sensitive": sensitive, "model": model, "steps": script.steps}))
}

impl Script {
    fn chance(&mut self, one_in: usize) -> bool { self.random.below(one_in) == 0 }

    fn pick<'a, T: ?Sized>(&mut self, choices: &[&'a T]) -> &'a T { choices[self.random.below(choices.len())] }

    fn one_of(&mut self, mut choices: Vec<Value>) -> Value {
        let index = self.random.below(choices.len());
        choices.swap_remove(index)
    }

    fn name(&mut self, kind: &str) -> String {
        self.named += 1;
        format!("{kind}{}", self.named)
    }

    async fn note(&mut self, step: Value, refused: Option<String>) -> anyhow::Result<()> {
        let mut noted = self.session.note(step).await?;
        if let Some(message) = refused { noted["refused"] = json!(message) }
        let frames = noted["frames"].as_array().cloned().unwrap_or_default();
        for (index, frame) in frames.iter().enumerate() {
            // Red asks for the rules right before a message.
            let asks_for_rules = frame["request"]["subtype"] == "get_settings" && frames.get(index + 1).is_some_and(|next| next["type"] == "user");
            if frame["type"] == "control_request" && (self.rules_answered || !asks_for_rules) { self.open.push(frame.clone()) }
        }
        if self.session.turn.is_none() { self.turn.clear() }
        self.steps.push(noted);
        Ok(())
    }

    /// `message` names things the way the recording does.
    async fn tell(&mut self, message: Value) -> anyhow::Result<()> {
        let mut text = message.to_string().replace("SESSION", self.session.id.as_str());
        text = self.session.with_real_ids(&text);
        self.session.wire.send_text(&(text + "\n"))?;
        self.note(json!(["message", message]), None).await
    }

    async fn step(&mut self) -> anyhow::Result<()> {
        if !self.open.is_empty() && self.random.below(10) < 6 { return self.answer_red().await }
        if !self.session.held.is_empty() && self.random.below(10) < 4 { return self.answer_tool().await }
        if self.session.turn.is_none() && !self.chance(6) { return self.prompt().await }
        if self.turn.is_empty() || self.random.below(12) < 2 { return self.command().await }
        self.speak().await
    }

    // Commands of the editor.

    async fn prompt(&mut self) -> anyhow::Result<()> {
        self.turns += 1;
        let context = self.chance(3).then(|| EditorContext { uri: "file:///w/a.rs".into(), text: "fn a() {}\n".into() });
        let recap = self.chance(5).then(|| "You: hi\nAgent: hello".to_string());
        let mut step = json!(["command", "prompt", "SESSION", self.turns, "Please é", context.as_ref().map(|context| json!([context.uri, context.text])), recap]);
        let images = if self.pictures { images::some(&self.session.work, &mut self.random) } else { vec![] };
        if self.pictures { step.as_array_mut().unwrap().push(json!(images)) }
        let turn = turn_id(self.turns);
        let result = self.session.backend.prompt(&self.session.id, turn, Prompt { text: "Please é".into(), context, recap, images });
        if result.is_ok() {
            self.session.turn = Some(turn);
            self.turn = turn.to_string();
            self.accepted = false;
            self.offers.clear();
        }
        self.note(step, result.err().map(|error| error.to_string())).await?;
        // A change of the model comes first, and the prompt after it.
        if self.session.over || self.session.changing.is_some() || self.chance(12) { return Ok(()) }
        let start = self.start_of_turn(true);
        self.tell(start).await?;
        if self.session.over || self.chance(15) { return Ok(()) }
        self.replay().await
    }

    async fn command(&mut self) -> anyhow::Result<()> {
        match self.random.below(8) {
            0 => self.prompt().await,
            1..=4 => {
                let turn = if self.chance(8) { 999 } else { self.turns };
                let result = self.session.backend.stop(&self.session.id, turn_id(turn));
                self.note(json!(["command", "stop", "SESSION", turn]), result.err().map(|error| error.to_string())).await
            }
            _ => {
                self.asked += 1;
                let effort = [None, Some("low"), Some("max"), Some("extreme")][self.random.below(4)].map(str::to_string);
                let selection = ModelSelection { model: self.pick(&["sonnet", "default", "opus", "-x"]).into(), effort };
                let step = json!(["command", "ask", self.asked, ["SetModel", "SESSION", selection]]);
                let changing = self.session.changing.is_some();
                let result = self.session.backend.set_model(QueryId(self.asked), &self.session.id, selection);
                if !changing { self.session.expect_change(self.asked) } else { self.session.also_changing(self.asked) }
                self.note(step, result.err().map(|error| error.to_string())).await
            }
        }
    }

    async fn answer_tool(&mut self) -> anyhow::Result<()> {
        let index = self.random.below(self.session.held.len());
        let answer = if self.session.held[index].approval {
            [Ok(json!({"approved": true})), Ok(json!({"approved": true})), Ok(json!({"approved": false})), Err("no window".to_string())][self.random.below(4)].clone()
        } else {
            match self.random.below(7) {
                0 => Err("the editor refused".to_string()),
                1 => Ok(json!({"ok": false, "error": "stale", "declined": self.chance(2)})),
                2 => Ok(json!({"path": "src/one.rs", "revision": 4, "content": "a", "source": "editor", "applied": true, "saved": true, "changed": true})),
                3 => Ok(json!("x".repeat(960 * 1024))),
                4 => Ok(json!({"applied": false, "ok": false})),
                _ => Ok(json!({"path": "src/one.rs", "revision": 3, "content": "fn", "matches": [1, 2], "files": ["a"]})),
            }
        };
        let told = match &answer {
            Ok(Value::String(_)) => json!({"long": 960 * 1024}),
            Ok(value) => json!({"ok": value}),
            Err(message) => json!({"error": message}),
        };
        let number = self.session.answer(index, answer);
        self.note(json!(["answer", number, told]), None).await
    }

    // Answers to red's own requests.

    async fn answer_red(&mut self) -> anyhow::Result<()> {
        let request = self.open.remove(0);
        let id = request["request_id"].clone();
        let good = |response: Value| json!({"type": "control_response", "response": {"subtype": "success", "request_id": id, "response": response}});
        let refused = json!({"type": "control_response", "response": {"subtype": "error", "request_id": id, "error": "no"}});
        let turn = self.turn.clone();
        let answer = match request["request"]["subtype"].as_str().unwrap() {
            _ if self.chance(12) => refused,
            "interrupt" => {
                // The result of the turn can also come before the receipt.
                if !turn.is_empty() && self.chance(3) {
                    let ended = self.result();
                    self.tell(ended).await?;
                    if self.session.over { return Ok(()) }
                }
                let receipts = vec![
                    json!({"still_queued": [], "cancelled": [turn]}), json!({"still_queued": []}), json!({"still_queued": ["other"], "cancelled": ["other"]}),
                    json!({"still_queued": [turn]}), json!({"cancelled": [turn]}), json!({"still_queued": []}),
                ];
                good(self.one_of(receipts))
            }
            "get_settings" => {
                let applied = json!({"model": self.pick(&["sonnet", "opus"]), "effort": self.one_of(vec![json!("low"), json!(null)])});
                good(self.one_of(vec![json!({"applied": applied}), json!({"applied": applied}), json!({"applied": applied}), json!({"applied": {"model": ""}}), json!({})]))
            }
            _ => good(self.one_of(vec![json!({}), json!({"model": "sonnet"}), json!(null)])),
        };
        if self.chance(15) {
            let stranger = json!({"type": "control_response", "response": {"subtype": "success", "request_id": "nobody", "response": {"still_queued": []}}});
            self.tell(stranger).await?;
        }
        if self.session.over { return Ok(()) }
        self.tell(answer).await
    }

    // What Claude says on its own.

    fn start_of_turn(&mut self, good: bool) -> Value {
        let mut start = json!({
            "type": "system", "subtype": "init", "session_id": "SESSION", "model": self.pick(&["opus", "opus", "sonnet"]),
            "tools": ["Bash", "Read", "Edit", "Write", "Grep", "Glob", "Task", "mcp__red__read_file", "mcp__red__write_file", "mcp__red__list_files",
                "mcp__red__search_files", "mcp__red__get_editor_state", "mcp__red__apply_edits", "mcp__docs__find", 5],
            "mcp_servers": [{"name": "docs", "status": "failed"}, {"name": "red", "source": "sdk", "status": "connected"}],
            "capabilities": ["other", "interrupt_receipt_v1", "interrupt_cancel_queued_v1"],
        });
        if good && !self.chance(40) { return start }
        match self.random.below(8) {
            0 => start["tools"] = json!(["Bash"]),
            1 => start["tools"] = json!(null),
            2 => start["mcp_servers"] = json!([{"name": "red", "source": "sdk", "status": "failed"}]),
            3 => start["mcp_servers"] = json!("none"),
            4 => start["capabilities"] = json!(["interrupt_receipt_v1"]),
            5 => { start.as_object_mut().unwrap().remove("capabilities"); }
            6 => start["session_id"] = json!("another"),
            _ => start["model"] = json!(5),
        }
        start
    }

    async fn replay(&mut self) -> anyhow::Result<()> {
        self.accepted = true;
        let turn = self.turn.clone();
        self.tell(json!({"type": "user", "session_id": "SESSION", "isReplay": true, "uuid": turn, "message": {"content": "Please é"}})).await
    }

    /// Something that belongs to the turn, and sometimes to another one.
    fn of_turn(&mut self, mut frame: Value) -> Value {
        frame["session_id"] = json!(if self.chance(40) { "another" } else { "SESSION" });
        if self.chance(3) { frame["user_message_uuid"] = json!(if self.chance(12) { "another" } else { self.turn.as_str() }) }
        if self.chance(4) { frame["parent_tool_use_id"] = if self.chance(6) { json!("agent") } else { json!(null) } }
        frame
    }

    fn result(&mut self) -> Value {
        let mut ended = json!({"type": "result", "subtype": "success", "is_error": false, "result": self.pick(&["All done", ""])});
        match self.random.below(8) {
            0 => ended = json!({"type": "result", "subtype": "success", "is_error": true, "terminal_reason": self.pick(&["api_error", "a\u{7}b"])}),
            1 => ended = json!({"type": "result", "subtype": "error_max_turns"}),
            _ => {}
        }
        self.of_turn(ended)
    }

    async fn speak(&mut self) -> anyhow::Result<()> {
        if !self.accepted && !self.chance(4) { return self.replay().await }
        let message = match self.random.below(40) {
            0..=3 => {
                let event = self.one_of(vec![
                    json!({"type": "content_block_delta", "delta": {"type": "text_delta", "text": "wo\u{1b}rd "}}), json!({"type": "content_block_delta", "delta": {"type": "text_delta", "text": 5}}),
                    json!({"type": "content_block_delta", "delta": {"type": "text_delta", "text": "é"}}), json!({"type": "content_block_delta", "delta": {"type": "input_json_delta", "partial_json": "{"}}),
                    json!({"type": "content_block_start", "content_block": {"type": "thinking"}}), json!({"type": "content_block_start", "content_block": {"type": "text"}}), json!({"type": "message_stop"}),
                ]);
                self.of_turn(json!({"type": "stream_event", "event": event}))
            }
            4..=9 => self.assistant(),
            10..=12 => return self.use_tool().await,
            13..=17 if !self.offers.is_empty() => self.tool_result(),
            18..=29 => return self.call_offered().await,
            30..=32 => return self.odd_request().await,
            33 => {
                let id = if self.questions.is_empty() { "nobody".into() } else { self.questions.pop().unwrap() };
                json!({"type": "control_cancel_request", "request_id": id})
            }
            34 => {
                let good = !self.chance(3);
                self.start_of_turn(good)
            }
            35 => self.one_of(vec![
                json!({"type": "keep_alive"}), json!({"type": "system", "subtype": "status"}), json!(5), json!([]), json!(null), json!({"type": 5}), json!({"type": "control_cancel_request"}),
                json!({"type": "control_response"}), json!({"type": "assistant", "session_id": "SESSION"}),
            ]),
            _ => {
                let ended = self.result();
                return self.tell(ended).await;
            }
        };
        self.tell(message).await
    }

    fn assistant(&mut self) -> Value {
        let text = json!({"type": "text", "text": self.pick(&["Hello", "", "two\nlines é"])});
        let content = self.one_of(vec![json!([text]), json!([text, {"type": "text", "text": "more"}]), json!([{"type": "thinking", "thinking": "hm"}, text]), json!([{"type": "text"}]), json!("text")]);
        self.of_turn(json!({"type": "assistant", "message": {"content": content}}))
    }

    fn call(&mut self) -> (&'static str, Value) {
        if self.pictures && self.chance(2) {
            let name = self.pick(&["small.png", "small.PNG", "photo.JPG", "photo.jpg", "a café shot.png", "missing.png", "one.rs"]);
            let file = images::path(&self.session.work, name).display().to_string();
            return ("Read", json!({"file_path": self.pick(&[file.as_str(), file.as_str(), file.as_str(), "pictures/small.png"])}));
        }
        let position = json!({"line": 0, "character": 0});
        let file = self.session.work.join("w/src/one.rs").display().to_string();
        let calls = [
            ("Bash", json!({"command": "cargo test", "description": "tests"})), ("Bash", json!({"command": "echo 'a\nb'"})), ("Bash", json!({"command": " "})), ("Bash", json!({})),
            ("Read", json!({"file_path": file})), ("Edit", json!({"file_path": file, "old_string": "private"})), ("Write", json!({"file_path": "/other/one", "content": "private"})), ("Read", json!({"path": file})),
            ("Grep", json!({"pattern": "private"})), ("Glob", json!({"path": file, "pattern": "*"})), ("Task", json!({"prompt": "x"})), ("Missing", json!({})), ("Bash", json!([1])),
            ("mcp__red__list_files", json!({})), ("mcp__red__list_files", json!({"limit": 0})), ("mcp__red__search_files", json!({"query": "needle"})), ("mcp__red__read_file", json!({"path": "src/one.rs"})),
            ("mcp__red__read_file", json!({"path": "src/one.rs", "start_line": 2, "expected_revision": 3})), ("mcp__red__read_file", json!({"path": 1})), ("mcp__red__read_file", json!({"path": "src/one.rs"})),
            ("mcp__red__write_file", json!({"path": "src/one.rs", "expected_revision": 3, "content": "new"})), ("mcp__red__get_editor_state", json!({})), ("mcp__red__format_disk", json!({})),
            ("mcp__red__apply_edits", json!({"path": "a", "expected_revision": 1, "edits": [{"start": position, "end": position, "old_text": "", "new_text": "x"}]})), ("mcp__docs__find", json!({"q": 1})),
            ("mcp__red__get_editor_state", json!([])),
        ];
        calls[self.random.below(calls.len())].clone()
    }

    async fn use_tool(&mut self) -> anyhow::Result<()> {
        let (name, input) = self.call();
        let last = self.offers.last().map(|(id, ..)| id.clone());
        let id = match last {
            Some(id) if self.chance(10) => id,
            _ if self.chance(60) => String::new(),
            _ => self.name("use"),
        };
        self.offers.push((id.clone(), name.into(), input.clone()));
        let mut block = json!({"type": "tool_use", "id": id, "name": name, "input": input});
        if self.chance(150) { block.as_object_mut().unwrap().remove("id"); }
        let content = if self.chance(4) { json!([{"type": "text", "text": "First"}, block]) } else { json!([block]) };
        let message = self.of_turn(json!({"type": "assistant", "message": {"content": content}}));
        self.tell(message).await
    }

    fn tool_result(&mut self) -> Value {
        let index = self.random.below(self.offers.len());
        let (id, ..) = self.offers.remove(index);
        let content = self.one_of(vec![json!("all\u{7} good\n"), json!([{"type": "text", "text": "in a list"}]), json!(null), json!([]), json!("private")]);
        let mut block = json!({"type": "tool_result", "tool_use_id": id, "content": content});
        if self.chance(3) { block["is_error"] = json!(true) }
        let mut frame = json!({"type": "user", "message": {"content": [{"type": "text", "text": "x"}, block]}});
        if self.chance(6) { frame["tool_use_result"] = json!({"interrupted": true}) }
        if self.chance(30) { frame["isReplay"] = json!(true) }
        self.of_turn(frame)
    }

    /// Claude asks for permission, or calls one of red's tools. Mostly for a tool that it just offered.
    async fn call_offered(&mut self) -> anyhow::Result<()> {
        if self.offers.is_empty() || self.chance(5) {
            self.use_tool().await?;
            if self.session.over || self.session.turn.is_none() { return Ok(()) }
        }
        let index = if self.chance(3) { self.random.below(self.offers.len()) } else { self.offers.len() - 1 };
        let (id, name, mut input) = self.offers[index].clone();
        if self.chance(15) { input = json!({"command": "another"}) }
        let request = if !self.questions.is_empty() && self.chance(12) { self.questions[0].clone() } else { self.name("ask") };
        let mut frame = json!({"type": "control_request", "request_id": request});
        if let Some(tool) = name.strip_prefix("mcp__red__").filter(|_| !self.chance(20)) {
            let mut call = json!({"jsonrpc": "2.0", "id": self.named, "method": "tools/call", "params": {"name": tool, "arguments": input, "_meta": {"claudecode/toolUseId": id}}});
            match self.random.below(40) {
                0 => { call.as_object_mut().unwrap().remove("id"); }
                1 => call["params"]["name"] = json!("list_files"),
                2 => { call["params"].as_object_mut().unwrap().remove("_meta"); }
                _ => {}
            }
            frame["request"] = json!({"subtype": "mcp_message", "server_name": "red", "message": call});
        } else {
            frame["request"] = json!({"subtype": "can_use_tool", "tool_name": name, "tool_use_id": id, "input": input});
            match self.random.below(40) {
                0 => frame["request"]["parent_tool_use_id"] = json!("agent"),
                1 => frame["session_id"] = json!("another"),
                2 => frame["session_id"] = json!("SESSION"),
                3 => frame["user_message_uuid"] = json!("another"),
                4 => frame["user_message_uuid"] = json!(self.turn),
                5 => frame["request"]["tool_name"] = json!("Read"),
                6 => frame["parent_tool_use_id"] = json!("agent"),
                7 => frame["session_id"] = json!(null),
                _ => {}
            }
            self.questions.push(request.clone());
        }
        self.session.expect(&request);
        self.tell(frame).await
    }

    async fn odd_request(&mut self) -> anyhow::Result<()> {
        let rpc = |message: Value| json!({"subtype": "mcp_message", "server_name": "red", "message": message});
        let request = self.one_of(vec![
            rpc(json!({"id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}})), rpc(json!({"id": 1, "method": "initialize"})), rpc(json!({"id": "a", "method": "tools/list"})),
            rpc(json!({"id": 2, "method": "ping"})), rpc(json!({"method": "notifications/initialized"})), rpc(json!({"id": 3, "method": "resources/list"})), rpc(json!({"method": "odd"})),
            rpc(json!({"id": 4, "method": "tools/call", "params": {}})), rpc(json!({"id": 4, "method": "tools/call"})),
            json!({"subtype": "mcp_message", "server_name": "docs", "message": {"id": 1, "method": "tools/call"}}), json!({"subtype": "hook_callback"}), json!({}),
            json!({"subtype": "can_use_tool"}), json!({"subtype": "can_use_tool", "tool_name": "Bash", "tool_use_id": "nobody", "input": {}}),
        ]);
        let id = self.name("odd");
        if self.chance(60) { return self.tell(json!({"type": "control_request", "request": request})).await }
        self.session.expect(&id);
        self.tell(json!({"type": "control_request", "request_id": id, "request": request})).await
    }
}

fn turn_id(number: u64) -> TurnId { TurnId::from_uuid(Uuid::from_u128(number as u128)) }
