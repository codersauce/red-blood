//! Random commands, answers, late events and losses, and what red's ledger makes of them.
//!
//! Each line is one session: a list of steps `[what, …, how it went, state]`. `state` says whether an agent runs, whether
//! its loss is unread, and whether events wait. How a command went is `ok`, `["gone", text]` or `["unavailable", text]`,
//! and `null` if it wasn't passed on. `read` takes one event, or all with `drain`.
use std::{cell::RefCell, collections::VecDeque, future::Future, path::Path, pin::Pin, sync::{Arc, Mutex}};

use serde_json::{json, Value};
use uuid::Uuid;

use super::super::Random;
use crate::agent_backend::{backend::*, events::*, ids::*, ledger::Ledger, types::*};

#[derive(Default)]
struct State {
    running: bool,
    inbox: VecDeque<Event>,
    refusal: Option<AgentError>,
    passed_on: bool,
}

struct Scripted(Arc<Mutex<State>>);

impl Scripted {
    fn answer(&self) -> Result<(), AgentError> {
        let mut state = self.0.lock().unwrap();
        state.passed_on = true;
        state.refusal.take().map_or(Ok(()), Err)
    }
}

impl AgentBackend for Scripted {
    fn kind(&self) -> BackendKind { BackendKind::Codex }
    fn contract(&self) -> ContractStamp { ContractStamp::new(1) }
    fn continuity(&self, _: &SavedSession) -> Continuity { Continuity::Rejoin }
    fn is_running(&self) -> bool { self.0.lock().unwrap().running }
    fn has_ended(&self) -> bool { false }
    fn has_pending_events(&self) -> bool { !self.0.lock().unwrap().inbox.is_empty() }
    fn ensure(&mut self, _: &Path) -> Result<(), AgentError> { self.answer() }
    fn root(&self) -> Option<&Path> { None }
    fn new_session(&mut self, _: &Path, _: Option<ModelSelection>) -> Result<(), AgentError> { self.answer() }
    fn restore(&mut self, _: &Path, _: &SavedSession) -> Result<(), AgentError> { self.answer() }
    fn prompt(&mut self, _: &SessionId, _: TurnId, _: Prompt) -> Result<(), AgentError> { self.answer() }
    fn stop(&mut self, _: &SessionId, _: TurnId) -> Result<(), AgentError> { self.answer() }
    fn close(&mut self, _: &SessionId) -> Result<(), AgentError> { self.answer() }
    fn default_model(&mut self, _: QueryId, _: &Path) -> Result<(), AgentError> { self.answer() }
    fn list_models(&mut self, _: QueryId) -> Result<(), AgentError> { self.answer() }
    fn set_model(&mut self, _: QueryId, _: &SessionId, _: ModelSelection) -> Result<(), AgentError> { self.answer() }
    fn list_sessions(&mut self, _: QueryId, _: SessionQuery) -> Result<(), AgentError> { self.answer() }
    fn preview_session(&mut self, _: QueryId, _: &Path, _: &SessionId) -> Result<(), AgentError> { self.answer() }
    fn poll(&mut self) -> Option<Event> { self.0.lock().unwrap().inbox.pop_front() }
    fn shutdown(&mut self) { self.0.lock().unwrap().inbox.clear() }
    fn detach_for_exit(&mut self) -> Option<Pin<Box<dyn Future<Output = ()> + Send>>> { None }
    fn inline_assist(&mut self) -> Result<&mut dyn InlineAssist, Missing> { Ok(self) }
    fn commit_messages(&mut self) -> Result<&mut dyn CommitMessages, Missing> { Ok(self) }
}

impl InlineAssist for Scripted {
    fn start(&mut self, _: String, _: &Path, _: String, _: String) -> Result<(), AgentError> { self.answer() }
    fn followup(&mut self, _: String, _: &SessionId, _: String, _: String) -> Result<(), AgentError> { self.answer() }
}

impl CommitMessages for Scripted {
    fn generate(&mut self, _: QueryId, _: &Path, _: String) -> Result<(), AgentError> { self.answer() }
}

struct Script {
    ledger: Ledger<Scripted>,
    state: Arc<Mutex<State>>,
    steps: RefCell<Vec<Value>>,
}

pub fn sessions() -> anyhow::Result<Vec<Value>> {
    let random = &mut Random(77);
    // With two sessions and four turns, late events for a closed turn are rare. The second half has one and two.
    Ok((0..600).map(|number| session(random, Names { few: number >= 300 })).collect())
}

/// How many sessions and turns a script talks about.
#[derive(Clone, Copy)]
struct Names { few: bool }

impl Names {
    fn session(self, random: &mut Random) -> SessionId {
        SessionId::from_raw(["a", "b"][random.below(if self.few { 1 } else { 2 })].into())
    }

    fn turn(self, random: &mut Random) -> TurnId {
        TurnId::from_uuid(Uuid::from_u128(1 + random.below(if self.few { 2 } else { 4 }) as u128))
    }
}

fn session(random: &mut Random, names: Names) -> Value {
    let state = Arc::new(Mutex::new(State { running: random.below(4) > 0, ..State::default() }));
    let mut script = Script { ledger: Ledger::new(Scripted(state.clone())), state, steps: RefCell::default() };
    let running = script.state.lock().unwrap().running;
    script.note(json!(["runs", running]));
    for _ in 0..5 + random.below(40) {
        match random.below(12) {
            0 => {
                let running = random.below(4) > 0;
                script.state.lock().unwrap().running = running;
                script.note(json!(["runs", running]));
            }
            1..=4 => script.command(random, names),
            5..=8 => {
                let event = event(random, names);
                script.note_event(event);
            }
            9 | 10 => {
                let all = random.below(2) == 0;
                let events: Vec<Value> = std::iter::from_fn(|| script.ledger.poll()).take(if all { usize::MAX } else { 1 }).map(|event| told(&event)).collect();
                script.note(json!([if all { "drain" } else { "read" }, events]));
            }
            _ if random.below(4) == 0 => {
                script.ledger.shutdown();
                script.note(json!(["shutdown"]));
            }
            _ => {}
        }
    }
    let events: Vec<Value> = std::iter::from_fn(|| script.ledger.poll()).map(|event| told(&event)).collect();
    script.note(json!(["drain", events]));
    Value::Array(script.steps.into_inner())
}

impl Script {
    fn note(&self, mut step: Value) {
        let state = json!([self.ledger.is_running(), self.ledger.has_ended(), self.ledger.has_pending_events()]);
        step.as_array_mut().unwrap().push(state);
        self.steps.borrow_mut().push(step);
    }

    fn note_event(&self, event: Event) {
        let step = json!(["event", told(&event)]);
        self.state.lock().unwrap().inbox.push_back(event);
        self.note(step);
    }

    fn command(&mut self, random: &mut Random, names: Names) {
        let (refusal, refused) = match random.below(6) {
            0 => (Some(AgentError::Gone("gone".into())), json!(["gone", "gone"])),
            1 => (Some(AgentError::Unavailable("no".into())), json!(["unavailable", "no"])),
            _ => (None, json!("ok")),
        };
        {
            let mut state = self.state.lock().unwrap();
            (state.refusal, state.passed_on) = (refusal, false);
        }
        let (session, turn, id) = (names.session(random), names.turn(random), QueryId(random.below(4) as i64));
        let folder = Path::new("/w");
        let selection = ModelSelection { model: "m".into(), effort: None };
        let agent = &mut self.ledger;
        let step = match random.below(16) {
            0 => { let _ = agent.ensure(folder); json!(["ensure"]) }
            1 => { let _ = agent.new_session(folder, None); json!(["new"]) }
            2 => {
                let saved = SavedSession { backend: BackendKind::Codex, session, contract: None, model: None };
                let _ = agent.restore(folder, &saved);
                json!(["restore"])
            }
            3..=7 => {
                let prompt = Prompt { text: "p".into(), context: None, recap: None, images: Vec::new() };
                let _ = agent.prompt(&session, turn, prompt);
                json!(["prompt", session.as_str(), number(turn)])
            }
            8 | 9 => { let _ = agent.stop(&session, turn); json!(["stop", session.as_str(), number(turn)]) }
            10 => { let _ = agent.close(&session); json!(["close", session.as_str()]) }
            11 => {
                if random.below(2) == 0 {
                    let _ = agent.inline_assist().ok().unwrap().start("r".into(), folder, "p".into(), "c".into());
                } else {
                    let _ = agent.inline_assist().ok().unwrap().followup("r".into(), &session, "p".into(), "c".into());
                }
                json!(["inline"])
            }
            _ => {
                let kind = query_kind(random);
                let _ = match kind {
                    QueryKind::DefaultModel => agent.default_model(id, folder),
                    QueryKind::ListModels => agent.list_models(id),
                    QueryKind::SetModel => agent.set_model(id, &session, selection),
                    QueryKind::ListSessions => agent.list_sessions(id, SessionQuery {
                        cwd: folder.into(), scope: SessionScope::All, query: String::new(), exclude_session_id: None, search_contents: false,
                    }),
                    QueryKind::PreviewSession => agent.preview_session(id, folder, &session),
                    QueryKind::CommitMessage => agent.commit_messages().ok().unwrap().generate(id, folder, "p".into()),
                };
                json!(["ask", id.0, format!("{kind:?}")])
            }
        };
        let passed_on = {
            let mut state = self.state.lock().unwrap();
            state.refusal = None;
            state.passed_on
        };
        let mut step = step;
        step.as_array_mut().unwrap().push(if passed_on { refused } else { Value::Null });
        self.note(step);
    }
}

fn number(turn: TurnId) -> u64 { turn.as_uuid().as_u128() as u64 }

fn query_kind(random: &mut Random) -> QueryKind {
    use QueryKind::*;
    [DefaultModel, ListModels, SetModel, ListSessions, PreviewSession, CommitMessage][random.below(6)]
}

fn event(random: &mut Random, names: Names) -> Event {
    let (session, turn) = (names.session(random), names.turn(random));
    match random.below(20) {
        0 => Event::Lost(Lost { scope: LostScope::Backend, message: "lost".into(), had_sessions: random.below(2) == 0 }),
        1 => Event::Lost(Lost { scope: LostScope::Session(session), message: "lost one".into(), had_sessions: true }),
        2 => Event::Session(SessionEvent::Created { session }),
        3 => Event::Inline(InlineEvent::AnswerDelta { request: "r".into(), text: "t".into() }),
        4 | 5 => Event::Reply { id: QueryId(random.below(4) as i64), kind: query_kind(random), result: Err("answer".into()) },
        _ => Event::Turn(TurnEvent { session, turn, kind: turn_kind(random) }),
    }
}

fn turn_kind(random: &mut Random) -> TurnEventKind {
    match random.below(12) {
        0 | 1 => TurnEventKind::Accepted,
        2 | 3 => TurnEventKind::Delta("d".into()),
        4 => TurnEventKind::MessageDone("m".into()),
        5 => TurnEventKind::Activity(Activity::Thought),
        6 | 7 => TurnEventKind::StopRequested,
        8 => TurnEventKind::StopFailed { message: "s".into() },
        9 => TurnEventKind::End(TurnEnd::Completed(if random.below(2) == 0 { Completion::EndTurn } else { Completion::Other("why".into()) })),
        10 => TurnEventKind::End(TurnEnd::Stopped),
        _ => {
            let delivery = if random.below(2) == 0 { Delivery::Accepted } else { Delivery::Unconfirmed };
            TurnEventKind::End(TurnEnd::Failed(Failure { message: "f".into(), cause: FailureCause::Agent, delivery }))
        }
    }
}

fn told(event: &Event) -> Value {
    match event {
        Event::Session(SessionEvent::Created { session }) => json!(["created", session.as_str()]),
        Event::Inline(InlineEvent::AnswerDelta { .. }) => json!(["inline"]),
        Event::Reply { id, kind, result } => json!(["reply", id.0, format!("{kind:?}"), result.as_ref().err()]),
        Event::Lost(Lost { scope, message, had_sessions }) => match scope {
            LostScope::Backend => json!(["lost", null, message, had_sessions]),
            LostScope::Session(session) => json!(["lost", session.as_str(), message, had_sessions]),
        },
        Event::Turn(TurnEvent { session, turn, kind }) => {
            let mut told = json!(["turn", session.as_str(), number(*turn)]);
            told.as_array_mut().unwrap().extend(told_kind(kind));
            told
        }
        other => unreachable!("{other:?}"),
    }
}

fn told_kind(kind: &TurnEventKind) -> Vec<Value> {
    match kind {
        TurnEventKind::Accepted => vec![json!("accepted")],
        TurnEventKind::Delta(_) => vec![json!("delta")],
        TurnEventKind::MessageDone(_) => vec![json!("message")],
        TurnEventKind::Activity(_) => vec![json!("activity")],
        TurnEventKind::Command(_) => vec![json!("command")],
        TurnEventKind::StopRequested => vec![json!("stopping")],
        TurnEventKind::StopFailed { .. } => vec![json!("refused")],
        TurnEventKind::End(TurnEnd::Completed(Completion::EndTurn)) => vec![json!("done")],
        TurnEventKind::End(TurnEnd::Completed(Completion::Other(_))) => vec![json!("done otherwise")],
        TurnEventKind::End(TurnEnd::Stopped) => vec![json!("stopped")],
        TurnEventKind::End(TurnEnd::Failed(Failure { message, cause, delivery })) => {
            vec![json!("failed"), json!(message), json!(*cause == FailureCause::BackendLost), json!(*delivery == Delivery::Accepted)]
        }
    }
}
