//! How red starts Claude Code, and every way in which that can fail.
use std::{fs, path::Path};

use serde_json::{json, Value};

use super::{event, history::with_pictures, settings, short, succeed, told, trust, Program, PATIENCE};
use crate::agent_backend::{backend::AgentBackend, events::*, ids::*, types::*};

pub const SAVED: &str = "0123abcd-0000-4000-8000-000000000001";
/// A conversation with pictures. Its row has the transcript.
const PICTURED: &str = "0123abcd-0000-4000-8000-000000000003";

/// One start: what's special about it, what red is asked for, and what Claude answers.
struct Case {
    name: &'static str,
    version: (&'static str, u8),
    ask: Ask,
    model: Option<(&'static str, Option<&'static str>)>,
    answers: Vec<Value>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ask { New, Resume, ResumePictures, ResumeUnknown, Default, Models }

const VERSION: (&str, u8) = ("2.1.322 (Claude Code)", 0);

fn cases() -> Vec<Case> {
    let catalog = json!({"models": [
        {"value": "default", "displayName": "Default", "description": "Use\u{7} it", "resolvedModel": "claude-opus", "supportedEffortLevels": ["low", 5, "max"]},
        {"value": "sonnet", "resolvedModel": "claude-sonnet"}, {"value": "haiku", "displayName": 5}, {"displayName": "Nameless"}, "text",
    ]});
    let settings = json!({"applied": {"model": "claude-opus", "effort": "high"}});
    let good = || vec![json!({"ok": catalog}), json!({"ok": settings})];
    let case = |name, ask, model, answers| Case { name, version: VERSION, ask, model, answers };
    let version = |name, text, status| Case { name, version: (text, status), ask: Ask::New, model: None, answers: vec![] };
    vec![
        case("new", Ask::New, None, good()),
        case("resumed", Ask::Resume, None, good()),
        case("with a model", Ask::New, Some(("claude-sonnet", Some("xhigh"))), good()),
        case("resumed with the default model", Ask::Resume, Some(("default", None)), good()),
        case("the default model", Ask::Default, None, good()),
        case("the models", Ask::Models, None, good()),
        case("no effort", Ask::New, None, vec![json!({"ok": catalog}), json!({"ok": {"applied": {"model": "claude\u{7}opus", "effort": null}}})]),
        case("asks red first", Ask::New, None, vec![
            json!({"say": {"type": "control_request", "request_id": "c1", "request": {"subtype": "mcp_message", "server_name": "red", "message": {"id": 0, "method": "tools/list"}}}}),
            json!({"say": {"type": "system", "subtype": "status"}}), json!({"say": {"type": "control_response", "response": {"subtype": "success", "request_id": "other"}}}),
            json!({"ok": catalog}), json!({"ok": settings}),
        ]),
        case("an odd model", Ask::New, Some(("-x", None)), vec![]),
        case("an odd effort", Ask::New, Some(("default", Some("extreme"))), vec![]),
        case("not a known conversation", Ask::ResumeUnknown, None, vec![]),
        version("newer", "3.0.0", 0),
        version("too old", "2.1.321 (Claude Code)", 0),
        version("a preview of the minimum", "2.1.322-beta.1 (Claude Code)", 0),
        version("not a version", "hello", 0),
        version("a version that fails", "2.1.322", 3),
        case("refuses", Ask::New, None, vec![json!({"error": true})]),
        case("refuses the settings", Ask::Models, None, vec![json!({"ok": catalog}), json!({"error": true})]),
        case("no models", Ask::New, None, vec![json!({"ok": {}}), json!({"ok": settings})]),
        case("no model", Ask::New, None, vec![json!({"ok": catalog}), json!({"ok": {"applied": {"model": ""}}})]),
        case("a failed result", Ask::Resume, None, vec![json!({"say": {"type": "result", "is_error": true}})]),
        case("not JSON", Ask::New, None, vec![json!({"text": "hello\n"})]),
        case("a frame without an end", Ask::New, None, vec![json!({"text": "{\"type\""}), json!({"end": 0})]),
        case("a request without an id", Ask::New, None, vec![json!({"say": {"type": "control_request", "request": {}}})]),
        case("ends at once", Ask::New, None, vec![json!({"end": 1})]),
        case("ends before the models", Ask::Models, None, vec![json!({"end": 1})]),
        case("resumed with pictures", Ask::ResumePictures, None, good()),
    ]
}

pub async fn starts(work: &Path) -> anyhow::Result<Vec<Value>> {
    trust(work, &work.join("w"))?;
    let mut rows = vec![];
    for (number, case) in cases().into_iter().enumerate() {
        let name = case.name;
        rows.push(start(work, number, case).await.map_err(|error| error.context(format!("start {name}")))?);
    }
    Ok(rows)
}

/// A conversation that red had in `WORK/w`, for the starts that resume it.
fn save_transcript(work: &Path) -> anyhow::Result<()> {
    let root = work.join("w");
    let key: String = root.to_str().unwrap().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let folder = settings(work).join("projects").join(key);
    fs::create_dir_all(&folder)?;
    let line = |kind: &str, id: &str, content: Value| {
        json!({"type": kind, "entrypoint": "red", "cwd": root, "sessionId": SAVED, "uuid": id, "message": {"content": content}}).to_string() + "\n"
    };
    let text = line("user", "u1", json!("Question")) + &line("assistant", "a1", json!([{"type": "text", "text": "Answer"}]));
    fs::write(folder.join(format!("{PICTURED}.jsonl")), with_pictures(work, &root, PICTURED))?;
    Ok(fs::write(folder.join(format!("{SAVED}.jsonl")), text)?)
}

async fn start(work: &Path, number: usize, case: Case) -> anyhow::Result<Value> {
    save_transcript(work)?;
    let mut program = Program::new(&work.join(format!("claude-start{number}")))?;
    program.set_version(case.version.0, case.version.1)?;
    let mut wire = program.wire()?;
    let (mut backend, _requests) = program.backend(false);
    let folder = work.join("w");
    let model = case.model.map(|(model, effort)| ModelSelection { model: model.into(), effort: effort.map(str::to_string) });
    backend.ensure(&folder).map_err(|error| anyhow::anyhow!("{error}"))?;
    let saved = |id: &str| SavedSession { backend: BackendKind::Claude, session: SessionId::from_raw(id.into()), contract: None, model: model.clone() };
    match case.ask {
        Ask::New => backend.new_session(&folder, model.clone()),
        Ask::Resume => backend.restore(&folder, &saved(SAVED)),
        Ask::ResumePictures => backend.restore(&folder, &saved(PICTURED)),
        Ask::ResumeUnknown => backend.restore(&folder, &saved("0123abcd-0000-4000-8000-000000000002")),
        Ask::Default => backend.default_model(QueryId(1), &folder),
        Ask::Models => backend.list_models(QueryId(1)),
    }.map_err(|error| anyhow::anyhow!("{error}"))?;
    let mut frames = vec![];
    let mut asked = Value::Null;
    let mut ids: Vec<String> = vec![];
    for answer in &case.answers {
        // Every answer follows a request of red, and so do other words.
        if asked.is_null() {
            while asked["type"] != "control_request" {
                asked = wire.frame().await?.ok_or_else(|| anyhow::anyhow!("red closed the pipe"))?;
                frames.push(short(asked.clone()));
            }
            ids.push(asked["request_id"].as_str().unwrap().into());
        }
        match answer.as_object().unwrap().iter().next().unwrap() {
            (kind, value) if kind == "ok" => wire.send(&succeed(&asked["request_id"], value.clone()))?,
            (kind, _) if kind == "error" => wire.send(&json!({"type": "control_response", "response": {"subtype": "error", "request_id": asked["request_id"], "error": "no"}}))?,
            (kind, value) if kind == "say" => { wire.send(value)?; continue }
            (kind, value) if kind == "text" => wire.send_text(value.as_str().unwrap())?,
            (_, status) => wire.end(status.as_u64().unwrap() as u8, "")?,
        }
        if answer.get("ok").is_some() { asked = Value::Null }
    }
    let mut events = vec![];
    if name_waits(case.name) {
        // Nobody answers these starts, so only the arguments matter.
        frames.push(wire.frame().await?.unwrap());
        ids.push(frames[0]["request_id"].as_str().unwrap().into());
    } else {
        let count = if matches!(case.ask, Ask::New | Ask::Resume | Ask::ResumePictures) && case.answers.len() >= 2 && case.answers.last().unwrap().get("ok").is_some() { 2 } else { 1 };
        for _ in 0..count {
            let told = event(&mut backend).await?;
            events.push(told::event(&told));
            if matches!(told, Event::Session(SessionEvent::CreateFailed { .. } | SessionEvent::RestoreFailed { .. })) { break }
        }
    }
    while let Ok(Ok(Some(frame))) = tokio::time::timeout(std::time::Duration::from_millis(50), wire.frame()).await { frames.push(short(frame)) }
    anyhow::ensure!(PATIENCE.as_secs() > 0);
    let runs = wire.arguments().is_ok();
    let session = events.iter().find(|event| event[0] == "created").map(|event| event[1].as_str().unwrap().to_string());
    let arguments = wire.arguments().unwrap_or_default();
    let session = session.or_else(|| arguments.iter().position(|word| word == "--session-id").map(|at| arguments[at + 1].clone()));
    let mut row = json!({
        "name": case.name, "version": case.version, "ask": format!("{:?}", case.ask), "model": model, "answers": case.answers, "runs": runs,
        "arguments": arguments, "cwd": wire.cwd().unwrap_or_default(), "environment": wire.environment().unwrap_or_default(), "frames": frames, "events": events,
    });
    if case.ask == Ask::ResumePictures { row["transcript"] = json!(with_pictures(work, &folder, PICTURED)) }
    backend.shutdown();
    let mut text = row.to_string().replace(work.to_str().unwrap(), "WORK");
    if let Some(session) = session { text = text.replace(&session, "SESSION") }
    for (index, id) in ids.iter().enumerate() { text = text.replace(id, &format!("red-{}", index + 1)) }
    Ok(serde_json::from_str(&text)?)
}

fn name_waits(name: &str) -> bool { name == "newer" }
