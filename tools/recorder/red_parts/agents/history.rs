//! Saved inline conversations and transcripts, and what red says about them.
use std::panic::{catch_unwind, AssertUnwindSafe};

use serde_json::{json, Value};

use super::super::Random;
use crate::{
    agent_backend::types::*,
    agent_conversation::{typed_prompt, AgentConversationSnapshot, AgentAnnotationRecord, EDITOR_CONTEXT_PREFIX, RECAP_FOLLOW_UP, RECAP_PREFIX},
    inline_assist::{ExpandedInlineScope, InlineAssistResult, InlineCommentInput},
    inline_history::*,
    undo::{TextPosition, TextRange},
};

const TEXTS: [&str; 9] = [
    "", "one", "one\ntwo\n", "one\n2\ntwo\n", "α\nkeep\nold", "ββ\nkeep\nnew\n", "a\r\nb\r\nc", "`x` and ```rust\ncode```", "\ta\u{7f}\u{1}\"\\\u{1f600}\u{2028}",
];

fn text(random: &mut Random) -> String { TEXTS[random.below(TEXTS.len())].into() }
fn maybe(random: &mut Random) -> bool { random.below(2) == 0 }

fn location(random: &mut Random) -> InlineLocation {
    let line = random.below(5);
    let range = TextRange {
        start: TextPosition { line, character: random.below(3) },
        end: TextPosition { line: line + random.below(3), character: random.below(3) },
    };
    let start_char = random.below(20);
    InlineLocation {
        file: ["src/main.rs", "a.tar.gz", "Makefile", "x.c++", "dir.d/none", ".hidden"][random.below(6)].into(),
        range, start_char, end_char: (start_char + random.below(9)).saturating_sub(usize::from(random.below(40) == 0)),
        detached: maybe(random), context_before: text(random), context_after: text(random), buffer_id: None,
    }
}

fn result(random: &mut Random, before: &str) -> InlineAssistResult {
    let handoff = random.below(5) == 0;
    let replacement = (!handoff && random.below(3) > 0).then(|| if maybe(random) { text(random) } else { before.into() });
    let expanded_scope = (replacement.is_some() && random.below(3) == 0).then(|| ExpandedInlineScope {
        start_line: 2, end_line: 3, expected_revision: 4, before: "one\ntwo\n".into(), reason: "Because".into(),
    });
    let comments = if handoff { 0 } else { random.below(3) };
    InlineAssistResult {
        expanded_scope, replacement,
        comments: (0..comments).map(|index| InlineCommentInput { start_line: 1, end_line: maybe(random).then_some(2), message: format!("Comment {index}") }).collect(),
        needs_agent: handoff.then(|| "Needs more".into()),
    }
}

fn outcome(random: &mut Random) -> InlineAgentOutcome {
    let mut outcome = InlineAgentOutcome::new("session".into(), if random.below(30) == 0 { String::new() } else { "turn".into() });
    let mut last = text(random);
    for step in 0..random.below(5) {
        let before = if random.below(4) == 0 { text(random) } else { last.clone() };
        let after = text(random);
        last = after.clone();
        let path = ["a", "b"][random.below(2)];
        outcome.record(path.into(), maybe(random), InlineAgentEdit::new(before, after, format!("t{step}"), maybe(random)));
    }
    use InlineAgentState::*;
    outcome.state = [Running, Completed, Failed, Cancelled][random.below(4)];
    outcome.answer = text(random);
    outcome.error = maybe(random).then(|| "failed".into());
    outcome
}

fn turn(random: &mut Random, request: usize) -> InlineHistoryTurn {
    let before = text(random);
    let mut turn = InlineHistoryTurn::new(format!("r{request}"), text(random), before.clone(), location(random));
    turn.created_at_ms = 12;
    if random.below(4) == 0 {
        turn.parent_comment = Some(Box::new(InlineCommentContext {
            cwd: "/w".into(), request_id: "r".into(), comment_index: random.below(3), location: location(random), message: text(random),
            source: text(random), source_truncated: maybe(random), discussion: text(random), outdated: maybe(random),
        }));
    }
    turn.allow_expansion = maybe(random);
    turn.answer = text(random);
    turn.answer_truncated = random.below(4) == 0;
    turn.agent_outcomes = (0..random.below(6).saturating_sub(4)).map(|_| outcome(random)).collect();
    turn.expanded_location = (random.below(3) == 0).then(|| InlineLocation { file: turn.location.file.clone(), ..location(random) });
    use InlineTurnState::*;
    turn.state = [Pending, Ready, Completed, Completed, Failed, Cancelled, Declined, Rejected][random.below(8)];
    turn.disposition = [InlineDisposition::Kept, InlineDisposition::Undone, InlineDisposition::Superseded][random.below(3)];
    turn.result = (random.below(5) > 0).then(|| result(random, &before));
    turn.error = (random.below(3) == 0).then(|| "went wrong".into());
    turn.transaction_id = maybe(random).then(|| "t".into());
    turn.comment_fingerprints = vec![None, Some([7; 32])];
    turn.comment_locations = (0..random.below(2)).map(|_| location(random)).collect();
    if maybe(random) { turn.ensure_change_summary(); }
    turn
}

fn told(turn: &InlineHistoryTurn) -> Value {
    json!([
        turn.status(), turn.answer_text(), turn.proposal_description(), turn.change_diff(), turn.has_code_change(),
        turn.parent_comment.as_ref().map(|context| [context.agent_context(), context.prompt_context()]),
        turn.agent_outcomes.iter().map(InlineAgentOutcome::change_count).collect::<Vec<_>>(),
    ])
}

/// `[history, its length as JSON, why it's invalid, what each turn shows, the history after a start]`.
pub fn histories() -> Vec<Value> {
    let random = &mut Random(31);
    (0..700).map(|_| {
        let mut history = InlineHistory::default();
        let mut request = 0;
        for number in 0..1 + random.below(2) {
            let turns: Vec<_> = (0..1 + random.below(2)).map(|_| {
                request += usize::from(random.below(30) > 0);
                turn(random, request)
            }).collect();
            history.conversations.push(InlineConversation {
                id: format!("c{number}"), cwd: "/w".into(), file: "src/main.rs".into(), turns, resolved: maybe(random),
                visible_request: (random.below(3) == 0).then(|| "r1".into()),
            });
        }
        for source in 0..random.below(3) {
            let id = history.retain_source(format!("{}{source}", text(random)));
            history.conversations[0].turns[0].comment_source_ids.push(id);
        }
        match random.below(25) {
            0 => { history.sources.insert("wrong".into(), "source".into()); }
            1 => history.conversations[0].turns[0].comment_source_ids.push(Some("missing".into())),
            _ => {}
        }
        let shown: Vec<Value> = history.conversations.iter().flat_map(|conversation| &conversation.turns).map(told).collect();
        let bytes = serde_json::to_vec(&history).unwrap().len();
        let error = history.validate().err().map(|error| error.to_string());
        let mut recovered = history.clone();
        recovered.recover();
        json!([history, bytes, error, shown, recovered])
    }).collect()
}

/// `[before, after, hunks]`, or null where Rust red crashes.
pub fn change_summaries() -> Vec<Value> {
    let random = &mut Random(8);
    std::panic::set_hook(Box::new(|_| {}));
    let rows = (0..300).map(|_| {
        let mut side = |random: &mut Random| (0..random.below(6)).map(|_| ["a\n", "b\n", "é\r\n", "c\r", "\n"][random.below(5)]).collect::<String>() + ["", "end"][random.below(2)];
        let (before, after) = (side(random), side(random));
        let summary = catch_unwind(AssertUnwindSafe(|| InlineChangeSummary::new(&before, &after))).ok();
        json!([before, after, summary])
    }).collect();
    let _ = std::panic::take_hook();
    rows
}

/// `[steps, conversation, transcript]`, where a step is `["user", turn, text]`, `["agent", turn, delta]` or a history.
pub fn conversations() -> Vec<Value> {
    let random = &mut Random(3);
    (0..400).map(|_| {
        let mut conversation = AgentConversationSnapshot::new("thread", "/w");
        if random.below(3) == 0 {
            conversation.annotations.push(AgentAnnotationRecord {
                id: "1".into(), session_id: "s".into(), turn_id: "t".into(), path: "moved".into(), start_line: 8, end_line: 9,
                message: "own".into(), expected_fingerprint: Some([1; 32]),
            });
        }
        let start = json!(conversation);
        let steps: Vec<Value> = (0..1 + random.below(6)).map(|_| {
            let id = random.below(3).to_string();
            match random.below(5) {
                0 => { let text = text(random); conversation.append_user(id.clone(), text.clone()); json!(["user", id, text]) }
                1 | 2 => { let text = text(random); conversation.append_agent_delta(&id, &text); json!(["agent", id, text]) }
                _ => {
                    let (history, told) = history(random);
                    conversation = conversation.clone().reconciled_with_thread(&history);
                    told
                }
            }
        }).collect();
        json!([start, steps, conversation, conversation.flat_transcript()])
    }).collect()
}

fn history(random: &mut Random) -> (RestoredHistory, Value) {
    let mut turns = Vec::new();
    let mut told = Vec::new();
    for number in 0..random.below(4) {
        let id = (random.below(5) > 0).then(|| format!("n{number}"));
        let (items, shown): (Vec<_>, Vec<_>) = (0..random.below(5)).map(|_| item(random)).unzip();
        told.push(json!([id, shown]));
        turns.push(RestoredTurn { id, items });
    }
    let truncated = random.below(3) == 0;
    (RestoredHistory { truncated, turns }, json!(["history", truncated, told]))
}

fn item(random: &mut Random) -> (RestoredItem, Value) {
    let id = maybe(random).then(|| format!("i{}", random.below(9)));
    match random.below(5) {
        0 => {
            let text = (random.below(4) > 0).then(|| text(random));
            (RestoredItem::User { id: id.clone(), text: text.clone(), images: Vec::new() }, json!(["user", id, text]))
        }
        1 | 2 => {
            let text = text(random);
            (RestoredItem::Agent { id: id.clone(), text: text.clone() }, json!(["agent", id, text]))
        }
        3 => {
            let path = (random.below(5) > 0).then(|| "file".to_string());
            let mut shown = Vec::new();
            let annotations = (0..random.below(4)).map(|_| {
                let draft = AnnotationDraft {
                    id: random.below(4).to_string(), start_line: (random.below(5) > 0).then(|| random.below(9)),
                    end_line: maybe(random).then(|| random.below(9)), message: (random.below(5) > 0).then(|| "note".into()),
                };
                shown.push(json!([draft.id, draft.start_line, draft.end_line, draft.message]));
                draft
            }).collect();
            (RestoredItem::Annotations(AnnotationChange::Added { path: path.clone(), annotations }), json!(["added", path, shown]))
        }
        _ => {
            let ids: Vec<String> = (0..random.below(3)).map(|_| random.below(4).to_string()).collect();
            (RestoredItem::Annotations(AnnotationChange::Dismissed { ids: ids.clone() }), json!(["dismissed", ids]))
        }
    }
}

/// `[text, what the person typed]`.
pub fn typed_prompts() -> Vec<Value> {
    let random = &mut Random(4);
    let parts = [RECAP_PREFIX, RECAP_FOLLOW_UP, EDITOR_CONTEXT_PREFIX, "Fix it ", "\n", "  "];
    (0..200).map(|_| {
        let text: String = (0..random.below(6)).map(|_| parts[random.below(parts.len())]).collect();
        json!([text, typed_prompt(&text)])
    }).collect()
}
