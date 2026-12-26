//! The interface's commands and events as JSON, the way the tests of the port read them.
use serde_json::{json, Value};

use crate::agent_backend::{events::*, ids::TurnId, types::*};

pub fn number(turn: TurnId) -> u64 { turn.as_uuid().as_u128() as u64 }

pub fn event(event: &Event) -> Value {
    match event {
        Event::Session(change) => session(change),
        Event::Turn(TurnEvent { session, turn, kind }) => {
            let mut told = json!(["turn", session.as_str(), number(*turn)]);
            told.as_array_mut().unwrap().extend(turn_event(kind));
            told
        }
        Event::Reply { id, kind, result } => json!(["reply", id.0, format!("{kind:?}"), match result {
            Ok(body) => json!({"ok": reply(body)}),
            Err(message) => json!({"error": message}),
        }]),
        Event::Inline(progress) => inline(progress),
        Event::Lost(Lost { scope, message, had_sessions }) => match scope {
            LostScope::Backend => json!(["lost", null, message, had_sessions]),
            LostScope::Session(session) => json!(["lost", session.as_str(), message, had_sessions]),
        },
    }
}

fn session(change: &SessionEvent) -> Value {
    match change {
        SessionEvent::Created { session } => json!(["created", session.as_str()]),
        SessionEvent::CreateFailed { message } => json!(["create failed", message]),
        SessionEvent::Failed { session, message } => json!(["session failed", session.as_str(), message]),
        SessionEvent::Restored { session, history: past } => json!(["restored", session.as_str(), history(past)]),
        SessionEvent::RestoreFailed { requested, message } => json!(["restore failed", requested.as_str(), message]),
        SessionEvent::ModelChanged { session, model } => json!(["model", session.as_str(), model]),
        SessionEvent::ModelRerouted { session, model } => json!(["rerouted", session.as_str(), model]),
    }
}

fn turn_event(kind: &TurnEventKind) -> Vec<Value> {
    match kind {
        TurnEventKind::Accepted => vec![json!("accepted")],
        TurnEventKind::Delta(text) => vec![json!("delta"), json!(text)],
        TurnEventKind::MessageDone(text) => vec![json!("message"), json!(text)],
        TurnEventKind::Activity(activity) => vec![json!("activity"), json!(activity)],
        TurnEventKind::Command(event) => vec![json!("command"), command(event)],
        TurnEventKind::StopRequested => vec![json!("stopping")],
        TurnEventKind::StopFailed { message } => vec![json!("refused"), json!(message)],
        TurnEventKind::End(TurnEnd::Completed(Completion::EndTurn)) => vec![json!("done")],
        TurnEventKind::End(TurnEnd::Completed(Completion::Other(status))) => vec![json!("done otherwise"), json!(status)],
        TurnEventKind::End(TurnEnd::Stopped) => vec![json!("stopped")],
        TurnEventKind::End(TurnEnd::Failed(Failure { message, .. })) => vec![json!("failed"), json!(message)],
    }
}

fn reply(body: &ReplyBody) -> Value {
    match body {
        ReplyBody::Model(ModelResult::Default(info)) => json!({"default": info}),
        ReplyBody::Model(ModelResult::Catalog(models)) => json!({"catalog": models}),
        ReplyBody::Model(ModelResult::Selected { confirmed }) => json!({"selected": confirmed}),
        ReplyBody::Sessions(page) => json!(page),
        ReplyBody::Preview(preview) => json!(preview),
        ReplyBody::CommitMessage(text) => json!(text),
    }
}

fn inline(progress: &InlineEvent) -> Value {
    match progress {
        InlineEvent::SessionCreated { request, session } => json!(["inline created", request, session.as_str()]),
        InlineEvent::ContextRead { request, description } => json!(["inline read", request, description]),
        InlineEvent::AnswerDelta { request, text } => json!(["inline delta", request, text]),
        InlineEvent::Result { request, session, result } => json!(["inline result", request, session.as_str(), result]),
        InlineEvent::Failed { request, session, message } => {
            json!(["inline failed", request, session.as_ref().map(|session| session.as_str().to_owned()), message])
        }
    }
}

/// Red's question whether the agent may do something. `command` and `lasting` are only there if they say something, which
/// they do for commands in red's terminals. The port gets those with W26 in CATCHUP.md.
pub fn approval(message: &str, command: &Option<String>, lasting: bool) -> Value {
    let mut told = json!({"approve": message});
    if command.is_some() { told["command"] = json!(command) }
    if lasting { told["lasting"] = json!(true) }
    told
}

/// Takes what Follow's terminal shows of commands out of the events. A step lists it as `commands`, which the port's tests
/// don't read before W26. Commands that end together do so in the order of a hash map, so each run of them is sorted.
pub fn take_commands(events: &mut Vec<Value>) -> Vec<Value> {
    let (mut commands, others): (Vec<Value>, Vec<Value>) =
        std::mem::take(events).into_iter().partition(|event| event[0] == "turn" && event[3] == "command");
    *events = others;
    let ended = |event: &Value| event[4][0] == "finished";
    commands.chunk_by_mut(|a, b| ended(a) && ended(b)).for_each(|run| run.sort_by_key(Value::to_string));
    commands
}

/// What Follow's terminal shows of a command that the agent runs outside red.
fn command(event: &CommandEvent) -> Value {
    match event {
        CommandEvent::Started { id, command, cwd } => json!(["started", id, command, cwd]),
        CommandEvent::Output { id, text } => json!(["output", id, text]),
        CommandEvent::Finished { id, output, outcome, elapsed } => {
            json!(["finished", id, output, format!("{outcome:?}"), elapsed.map(|elapsed| elapsed.as_millis() as u64)])
        }
    }
}

fn history(past: &RestoredHistory) -> Value {
    let turns: Vec<Value> = past.turns.iter().map(|turn| json!({"id": turn.id, "items": turn.items.iter().map(item).collect::<Vec<_>>()})).collect();
    json!({"truncated": past.truncated, "turns": turns})
}

fn item(item: &RestoredItem) -> Value {
    match item {
        // Without a picture as before red 627a57d87 (W25 in CATCHUP.md).
        RestoredItem::User { id, text, images } if images.is_empty() => json!(["user", id, text]),
        RestoredItem::User { id, text, images } => json!(["user", id, text, images]),
        RestoredItem::Agent { id, text } => json!(["agent", id, text]),
        RestoredItem::Annotations(AnnotationChange::Dismissed { ids }) => json!(["dismissed", ids]),
        RestoredItem::Annotations(AnnotationChange::Added { path, annotations }) => json!(["added", path, annotations.iter().map(|note| {
            json!([note.id, note.start_line, note.end_line, note.message])
        }).collect::<Vec<_>>()]),
    }
}
