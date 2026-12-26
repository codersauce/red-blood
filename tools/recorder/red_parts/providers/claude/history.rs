//! What red finds in Claude's transcripts: its own conversations of one folder, and nothing else.
//!
//! The first row of `claude_history.jsonl` holds the files, `[project, name, time, text]`. Each other row is a query and
//! its reply. `WORK` stands for the folder with both workspaces.
use std::{fs, path::Path, time::{Duration, UNIX_EPOCH}};

use serde_json::{json, Value};

use super::{super::super::agents::images, event, settings, told, trust, Program};
use crate::agent_backend::{backend::AgentBackend, ids::*, types::*};

/// Noon in London, so that nearly every time zone has the same day.
const NOON: u64 = 1_700_049_600;
const DAY: u64 = 86_400;

fn id(number: usize) -> String { format!("0123abcd-0000-4000-8000-{number:012}") }

fn key(folder: &str) -> String { folder.encode_utf16().map(|c| char::from_u32(c.into()).filter(char::is_ascii_alphanumeric).unwrap_or('-')).collect() }

struct Lines { cwd: String, session: String, entrypoint: &'static str, text: String }

impl Lines {
    fn new(cwd: &str, number: usize, entrypoint: &'static str) -> Self { Self { cwd: cwd.into(), session: id(number), entrypoint, text: String::new() } }

    fn add(mut self, kind: &str, uuid: Value, content: Value, more: Value) -> Self {
        let mut line = json!({"type": kind, "entrypoint": self.entrypoint, "cwd": self.cwd, "sessionId": self.session, "uuid": uuid, "message": {"content": content}});
        for (key, value) in more.as_object().unwrap() { line[key] = value.clone() }
        self.text += &(line.to_string() + "\n");
        self
    }

    fn user(self, uuid: &str, content: Value) -> Self { self.add("user", json!(uuid), content, json!({})) }

    fn agent(self, uuid: &str, content: Value) -> Self { self.add("assistant", json!(uuid), content, json!({})) }

    fn raw(mut self, text: &str) -> Self { self.text += text; self }
}

fn transcripts(cwd: &str) -> Vec<(String, String)> {
    let text = |words: &str| json!([{"type": "text", "text": words}]);
    let long = "long ".repeat(1200);
    let files = vec![
        Lines::new(cwd, 1, "red").user("u1", json!("Question\n\nActive editor context from file:///test:\nhidden"))
            .user("u2", json!([{"type": "tool_result", "content": "private"}])).agent("a1", text("Answer")).user("u3", text("Second\u{7} question  é"))
            .agent("a2", json!([{"type": "thinking", "thinking": "private"}, {"type": "text", "text": "one"}, {"type": "text", "text": "two"}])),
        Lines::new(cwd, 2, "cli").user("u1", json!("Not from red")),
        Lines::new(cwd, 3, "red-native").user("u1", json!("Native fix  É it")).agent("a1", json!("plain words")),
        Lines::new(&(cwd.to_string() + "/src"), 4, "red").user("u1", json!("Another folder")),
        Lines::new(cwd, 5, "red").raw("not json\n\n5\n").add("system", json!("s"), json!("x"), json!({"cwd": "/elsewhere"}))
            .add("user", json!("m"), json!("meta"), json!({"isMeta": true})).add("user", json!("c"), json!("side"), json!({"isSidechain": true}))
            .agent("a0", text("Before any question")).user("u1", json!("After odd lines")).agent("a1", json!([])).agent("a2", text("")).agent("a3", text("Found it")),
        Lines::new(cwd, 6, "red").agent("a1", text("Nobody asked")),
        Lines::new(cwd, 7, "red").user("u1", json!("Mixed")).add("user", json!("u2"), json!("Stranger"), json!({"sessionId": id(1)})),
        Lines::new(cwd, 8, "red").user("u1", json!("Interrupted")).user("u2", text("[Request interrupted by user for tool use]")).agent("a1", text("Stopped")),
        Lines::new(cwd, 9, "red").user("u1", json!(long)).agent("a1", text(&long)),
        Lines::new(cwd, 10, "red").add("user", json!(null), json!({"odd": 1}), json!({})).raw("{\"type\":\"user\"").raw(""),
        Lines::new(cwd, 11, "red").user("u1", json!("Previous conversation (the last turn was interrupted):\nYou: a\n\nFollow-up:\nnow this")).add("assistant", json!(5), text("Without an id"), json!({"isMeta": false})),
        Lines::new(cwd, 12, "red").raw(""),
        Lines { session: "0123ABCD-0000-4000-8000-000000000013".into(), ..Lines::new(cwd, 13, "red") }.user("u1", json!("Capitals")),
        Lines { session: "notes".into(), ..Lines::new(cwd, 14, "red") }.user("u1", json!("No id")),
    ];
    files.into_iter().map(|lines| (lines.session + ".jsonl", lines.text)).collect()
}

/// Messages that name pictures, and calls of the Read tool that open some.
pub fn with_pictures(work: &Path, cwd: &Path, session: &str) -> String {
    let picture = |name: &str| images::path(work, name).display().to_string();
    let source = |name: &str| json!({"type": "text", "text": format!("[Image source: {}]", picture(name))});
    let words = |text: &str| json!({"type": "text", "text": text});
    let data = json!({"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "AAAA"}});
    let read = |id: Value, file: String| json!({"type": "tool_use", "id": id, "name": "Read", "input": {"file_path": file}});
    let result = |id: &str, failed: bool| json!({"type": "tool_result", "tool_use_id": id, "content": "done", "is_error": failed});
    let lines = Lines { session: session.into(), ..Lines::new(cwd.to_str().unwrap(), 0, "red") };
    lines
        .user("u1", json!([words("Look at [Image #1] and [Image #2]"), source("small.png"), data, source("a café shot.png"), data]))
        .agent("a1", json!([
            words("I read them"), read(json!("c1"), picture("small.png")), read(json!("c2"), picture("small.PNG")), read(json!("c3"), "pictures/small.png".into()),
            read(json!("c4"), picture("one.rs")), read(json!(null), picture("small.png")), read(json!("c5"), picture("photo.JPG")), read(json!("c6"), picture("missing.png")),
        ]))
        .user("r1", json!([result("c2", false), result("c1", false)])).user("r2", json!([result("c3", false), result("c4", false), result("c5", true), result("nobody", false)]))
        .agent("a2", json!([words("Done")]))
        .user("u2", json!([source("photo.JPG"), data]))
        .agent("a3", json!([read(json!("c7"), picture("photo.jpg"))]))
        .user("u3", json!([words("[Image source: pictures/small.png]"), words("[Image source: /no/end"), words("two"), json!({"type": "text"}), json!({"type": "image"})]))
        // The answers of the turn before come late, and one twice.
        .user("r3", json!([result("c7", false), result("c6", false), result("c7", false)]))
        .user("u4", json!([words(&format!("[Image source: {}] and more", picture("small.png")))]))
        .agent("a4", json!([words("The last word")]))
        .text
}

pub async fn history(work: &Path) -> anyhow::Result<Vec<Value>> {
    let (small, many) = (work.join("w"), work.join("other"));
    let mut files = vec![];
    for (index, (name, text)) in transcripts(small.to_str().unwrap()).into_iter().enumerate() { files.push((small.clone(), name, NOON - DAY * (index as u64 / 2), text)) }
    // More than a page. Files of the same second go by their id.
    for number in 0..205 {
        let entrypoint = if number > 101 { "cli" } else { "red" };
        let text = if number == 0 { "older match" } else { "recent" };
        let lines = Lines::new(many.to_str().unwrap(), number, entrypoint).user("u", json!(text));
        files.push((many.clone(), lines.session + ".jsonl", NOON, lines.text));
    }
    let pictured = work.join("pictures");
    files.push((pictured.clone(), id(300) + ".jsonl", NOON, with_pictures(work, &pictured, &id(300))));
    let projects = settings(work).join("projects");
    if projects.exists() { fs::remove_dir_all(&projects)? }
    for (folder, name, time, text) in &files {
        let folder = projects.join(key(folder.to_str().unwrap()));
        fs::create_dir_all(&folder)?;
        let path = folder.join(name);
        fs::write(&path, text)?;
        fs::File::options().write(true).open(path)?.set_modified(UNIX_EPOCH + Duration::from_secs(*time))?;
    }
    // Neither a folder nor a link is a transcript.
    let own = projects.join(key(small.to_str().unwrap()));
    fs::create_dir_all(own.join(id(20) + ".jsonl"))?;
    std::os::unix::fs::symlink(own.join(id(1) + ".jsonl"), own.join(id(21) + ".jsonl"))?;
    trust(work, &small)?;
    let told = files.iter().map(|(folder, name, time, text)| json!([folder, name, time, text])).collect::<Vec<_>>();
    let mut rows = vec![json!({"files": told})];
    for (folder, words, contents, exclude) in [
        (&small, "", false, None), (&small, "", true, Some(1)), (&small, "  FIX  é", false, None), (&small, "fix é", true, None), (&small, "found", true, None), (&small, "found", false, None),
        (&small, "PRIVATE", true, None), (&small, "nothing like it", true, None), (&many, "", false, None), (&many, "older match", false, None), (&many, "Match", true, None), (&many, "", false, Some(7)),
    ] {
        let query = SessionQuery { cwd: folder.clone(), scope: SessionScope::Red, query: words.into(), exclude_session_id: exclude.map(id), search_contents: contents };
        let asked = json!(["ListSessions", folder, "red", words, query.exclude_session_id, contents]);
        rows.push(answer(work, asked, |backend| backend.list_sessions(QueryId(1), query)).await?);
    }
    for number in (1..=14).chain([20, 21, 99]) { rows.push(preview(work, &small, &id(number)).await?) }
    for name in ["0123ABCD-0000-4000-8000-000000000013", "notes", "../other", ""] { rows.push(preview(work, &small, name).await?) }
    trust(work, &pictured)?;
    for words in ["", "small", "last word"] {
        let query = SessionQuery { cwd: pictured.clone(), scope: SessionScope::Red, query: words.into(), exclude_session_id: None, search_contents: true };
        rows.push(answer(work, json!(["ListSessions", pictured, "red", words, null, true]), |backend| backend.list_sessions(QueryId(1), query)).await?);
    }
    rows.push(preview(work, &pictured, &id(300)).await?);
    trust(work, &small)?;
    // Without any project of Claude.
    fs::remove_dir_all(&projects)?;
    let query = SessionQuery { cwd: small.clone(), scope: SessionScope::Red, query: String::new(), exclude_session_id: None, search_contents: false };
    rows.push(answer(work, json!(["no projects", "ListSessions"]), |backend| backend.list_sessions(QueryId(1), query)).await?);
    rows.push(answer(work, json!(["no projects", "PreviewSession"]), |backend| backend.preview_session(QueryId(1), &small, &SessionId::from_raw(id(1)))).await?);
    rows.iter().map(|row| Ok(serde_json::from_str(&row.to_string().replace(work.to_str().unwrap(), "WORK"))?)).collect()
}

async fn preview(work: &Path, folder: &Path, name: &str) -> anyhow::Result<Value> {
    let session = SessionId::from_raw(name.into());
    answer(work, json!(["PreviewSession", folder, name]), |backend| backend.preview_session(QueryId(1), folder, &session)).await
}

async fn answer(
    work: &Path, asked: Value, ask: impl FnOnce(&mut crate::claude::ClaudeBackend) -> Result<(), crate::agent_backend::backend::AgentError>,
) -> anyhow::Result<Value> {
    let program = Program::new(&work.join("claude-history"))?;
    let (mut backend, _requests) = program.backend(false);
    ask(&mut backend).map_err(|error| anyhow::anyhow!("{error}"))?;
    let reply = told::event(&event(&mut backend).await?);
    Ok(json!({"ask": asked, "reply": reply[3]}))
}
