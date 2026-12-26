//! What red's editor makes of an agent's events and edits, asked from the inside, for `red/editor/fixtures`.
//! `tools/recorder/setup` adds it to our copy of red as `src/editor/recorder/agents.rs`. It needs no agent and no editor.
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::super::{agent_changes, agent_disk_revision, agent_pane, agent_file_page, agent_follow, agent_payloads, commit_message_prompt};
use crate::agent_backend::events::*;
use crate::agent_backend::ids::{BackendKind, SessionId, TurnId};
use crate::agent_backend::types::{Activity, ModelInfo, RestoredHistory, ToolActivity, ToolKind, ToolStatus};
use super::super::{Action, Editor, Mode, Rect};
use crate::buffer::Buffer;
use crate::config::Config;
use crate::theme::Theme;
use crate::undo::{TextPosition, TextRange};
use crate::recorder::{lines, Random};

mod annotations;
mod comments;
mod continuity;
mod plugin_calls;
mod preview;
mod requests;
mod servers;
mod talks;
pub use talks::hear;

/// Only what agents get from language servers.
pub fn run_servers(folder: &Path) -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    Ok(std::fs::write(folder.join("agent_servers.jsonl"), lines(runtime.block_on(servers::walks())?))?)
}

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::write(folder.join("agent_events.jsonl"), lines(events()))?;
    std::fs::write(folder.join("agent_conversations.jsonl"), lines(conversations()?))?;
    std::fs::write(folder.join("agent_changes.jsonl"), lines(changes()))?;
    std::fs::write(folder.join("agent_follow.jsonl"), lines(follows()))?;
    std::fs::write(folder.join("agent_files.jsonl"), lines(files()))?;
    std::fs::write(folder.join("agent_commits.jsonl"), lines(commits()))?;
    std::fs::write(folder.join("agent_context.jsonl"), lines(contexts()?))?;
    std::fs::write(folder.join("agent_panes.jsonl"), lines(panes()))?;
    std::fs::write(folder.join("inline_comment_blocks.jsonl"), lines(comments::blocks()))?;
    std::fs::write(folder.join("inline_comments.jsonl"), lines(comments::walks()?))?;
    std::fs::write(folder.join("inline_comment_folders.jsonl"), lines(comments::folders()?))?;
    run_requests(folder)?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    std::fs::write(folder.join("agent_calls.jsonl"), lines(runtime.block_on(calls())?))?;
    std::fs::write(folder.join("agent_annotations.jsonl"), lines(runtime.block_on(annotations::walks())?))?;
    std::fs::write(folder.join("agent_continuity.jsonl"), lines(continuity::walks()?))?;
    std::fs::write(folder.join("agent_plugin_calls.jsonl"), lines(runtime.block_on(plugin_calls::walks())?))?;
    std::fs::write(folder.join("agent_servers.jsonl"), lines(runtime.block_on(servers::walks())?))?;
    std::fs::write(folder.join("agent_preview.jsonl"), lines(runtime.block_on(preview::walks())?))?;
    // The wire to the program needs a thread that may wait.
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build()?;
    std::fs::write(folder.join("agent_talks.jsonl"), lines(runtime.block_on(talks::talks())?))?;
    Ok(())
}

pub fn run_requests(folder: &Path) -> anyhow::Result<()> {
    std::fs::write(folder.join("inline_requests.jsonl"), lines(requests::walks()?))?;
    Ok(())
}

/// `[name, text, topic, payload]`. The name says which event it is, and `text` is the one text in it that varies.
fn events() -> Vec<Value> {
    let texts = ["", "plain", "two\nlines \"quoted\"", "日本語 \u{1b}[31m é\u{0}"];
    let mut rows = Vec::new();
    for text in texts {
        for (name, event) in named_events(text) {
            let (topic, payload) = match agent_payloads::agent_event_payload(&event) {
                Some((topic, payload)) => (json!(topic), payload),
                None => (Value::Null, Value::Null),
            };
            rows.push(json!([name, text, topic, payload]));
        }
    }
    rows
}

fn named_events(text: &str) -> Vec<(String, Event)> {
    let session = || SessionId::from_raw("thread-1".into());
    let model = |provider: Option<&str>, effort: Option<&str>| ModelInfo {
        model: text.into(),
        provider: provider.map(Into::into),
        effort: effort.map(Into::into),
    };
    let mut events: Vec<(String, Event)> = [
        ("created", SessionEvent::Created { session: SessionId::from_raw(text.into()) }),
        ("create_failed", SessionEvent::CreateFailed { message: text.into() }),
        ("failed", SessionEvent::Failed { session: session(), message: text.into() }),
        ("restored", SessionEvent::Restored { session: session(), history: RestoredHistory::default() }),
        ("restore_failed", SessionEvent::RestoreFailed { requested: session(), message: text.into() }),
        ("model_changed", SessionEvent::ModelChanged { session: session(), model: model(None, None) }),
        ("model_changed_fully", SessionEvent::ModelChanged { session: session(), model: model(Some("openai"), Some("high")) }),
        ("model_rerouted", SessionEvent::ModelRerouted { session: session(), model: text.into() }),
    ]
    .into_iter()
    .map(|(name, event)| (name.to_string(), Event::Session(event)))
    .collect();
    let failure = Failure { message: text.into(), cause: FailureCause::Agent, delivery: Delivery::Accepted };
    let mut turns = vec![
        ("accepted".to_string(), TurnEventKind::Accepted),
        ("delta".into(), TurnEventKind::Delta(text.into())),
        ("message_done".into(), TurnEventKind::MessageDone(text.into())),
        ("thought".into(), TurnEventKind::Activity(Activity::Thought)),
        ("stop_requested".into(), TurnEventKind::StopRequested),
        ("stop_failed".into(), TurnEventKind::StopFailed { message: text.into() }),
        ("end_turn".into(), TurnEventKind::End(TurnEnd::Completed(Completion::EndTurn))),
        ("end_other".into(), TurnEventKind::End(TurnEnd::Completed(Completion::Other(text.into())))),
        ("stopped".into(), TurnEventKind::End(TurnEnd::Stopped)),
        ("turn_failed".into(), TurnEventKind::End(TurnEnd::Failed(failure))),
    ];
    use ToolKind::*;
    for kind in [List, Search, Read, Edit, Create, Inspect, Diagnostics, Rename, Tool] {
        for status in [ToolStatus::InProgress, ToolStatus::Completed, ToolStatus::Failed, ToolStatus::Cancelled] {
            let tool = ToolActivity {
                tool_call_id: "call-1".into(),
                kind,
                title: text.into(),
                full_title: format!("{text} in full"),
                status,
                detail: text.into(),
                picture: String::new(),
            };
            let name = format!("{} {}", json!(kind).as_str().unwrap(), json!(status).as_str().unwrap());
            turns.push((format!("started {name}"), TurnEventKind::Activity(Activity::ToolStarted(tool.clone()))));
            turns.push((format!("finished {name}"), TurnEventKind::Activity(Activity::ToolFinished(tool))));
        }
    }
    events.extend(turns.into_iter().map(|(name, kind)| (name, Event::Turn(TurnEvent { session: session(), turn: TurnId::mint(), kind }))));
    events
}

/// `[conversation as red saves it, payload]`.
fn conversations() -> anyhow::Result<Vec<Value>> {
    let item = |id: &str, turn: Option<&str>, role: &str, text: &str| match turn {
        Some(turn) => json!({"id": id, "turn_id": turn, "role": role, "text": text}),
        None => json!({"id": id, "role": role, "text": text}),
    };
    let note = |session: &str| {
        json!({"id": "a1", "session_id": session, "turn_id": "t1", "path": "/work/src/main.rs", "start_line": 3,
            "end_line": 5, "message": "look here"})
    };
    let mut marked = note("thread-1");
    marked["expected_fingerprint"] = json!((0..32).collect::<Vec<u8>>());
    let model = json!({"model": "gpt-5", "provider": "openai", "effort": "high"});
    let saved = [
        json!({"thread_id": "thread-1", "cwd": "/work"}),
        json!({"backend": "codex", "thread_id": "thread-1", "cwd": "/work", "tool_contract_version": 2}),
        json!({"backend": "claude", "thread_id": "5e0c", "cwd": "/work/日本", "tool_contract_version": 2147483650u32,
            "model_info": {"model": "opus"}, "items": [item("u1", Some("t1"), "user", "hi\nthere")]}),
        json!({"thread_id": "thread-1", "cwd": "/work", "model_info": model, "items": [item("u1", Some("t1"), "user", ""),
            item("m1", None, "agent", "Done: `x`")], "annotations": [note(""), marked]}),
    ];
    let mut rows = Vec::new();
    for value in saved {
        rows.push(json!([value, agent_payloads::conversation_payload(serde_json::from_value(value.clone())?)?]));
    }
    Ok(rows)
}

/// `[root, path, created, saved, before, after, change]`.
fn changes() -> Vec<Value> {
    let mut texts: Vec<(String, String)> = [
        ("", ""),
        ("", "\n"),
        ("", "one"),
        ("one", ""),
        ("old\nkeep\nremove", "new\nkeep\n"),
        ("first\nold", "first\nlast\r\n"),
        ("first\nold", "first\nlast\n"),
        ("a\nb\nc\nd\n", "a\nc\nd\ne\nf\n"),
        ("a\r\nb\r\n", "a\nb\n"),
        ("日本\nx", "日本\ny\nz"),
    ]
    .into_iter()
    .map(|(before, after)| (before.to_string(), after.to_string()))
    .collect();
    // More changes than a receipt has links for.
    let many = |mark: &str| (0..200).map(|line| if line % 2 == 0 { format!("{mark}{line}\n") } else { format!("same {line}\n") }).collect::<String>();
    texts.push((many("old "), many("new ")));
    let mut random = Random(10);
    for _ in 0..60 {
        let mut text = || {
            let end = ["", "\n"][random.below(2)];
            let count = random.below(12);
            let words: Vec<_> = (0..count).map(|_| ["a", "b", "", "same", "é"][random.below(5)]).collect();
            words.join("\n") + end
        };
        texts.push((text(), text()));
    }
    let long = format!("/work/{}/file.rs", "deep/".repeat(30));
    let paths = ["/work/src/main.rs", "/elsewhere/notes.md", "/work/tab\there", &long, "/work"];
    let mut rows = Vec::new();
    for (index, (before, after)) in texts.into_iter().enumerate() {
        let (root, path) = (Path::new("/work"), paths[index % paths.len()]);
        let (created, saved) = (index % 3 == 0, index % 2 == 0);
        let edit = agent_changes::AgentEdit::new(before.clone(), after.clone());
        let buffer = Buffer::new(None, after.clone());
        let change = agent_changes::FileChange::new(root, Path::new(path), created, saved, &edit, &buffer);
        rows.push(json!([root, path, created, saved, before, after, change]));
    }
    rows
}

/// `[[text, times], ...]`, joined. It keeps long texts out of the recordings.
fn repeated(parts: &Value) -> String {
    parts.as_array().unwrap().iter().map(|part| part[0].as_str().unwrap().repeat(part[1].as_u64().unwrap() as usize)).collect()
}

/// `[text as in repeated, its revision on disk, first line, lines, page]`. The page has its text as length and revision.
fn files() -> Vec<Value> {
    let texts = [
        json!([]), json!([["\n", 1]]), json!([["one", 1]]), json!([["one\ntwo\r\n\n日本\n", 1], ["end", 1]]), json!([["fn main() {}\n", 40]]),
        // At the limit of 256 KiB, one byte above it, and in the middle of a character.
        json!([["x", 262143], ["\n", 1], ["next\n", 2]]), json!([["x", 262144], ["\n", 1], ["next", 1]]), json!([["x", 262144]]),
        json!([["x", 262145]]), json!([["x", 1], ["日", 100000]]), json!([["0123456789abcde\n", 20000]]), json!([["a\n", 3], ["é", 140000], ["\nb", 1]]),
    ];
    let mut rows = Vec::new();
    for parts in texts {
        let text = repeated(&parts);
        for (start, count) in [(0, 0), (1, 1), (1, 2000), (2, 1), (2, 3), (4, 2000), (5, 1), (41, 1), (16385, 5), (99999, 10)] {
            let page = agent_file_page(&text, start, count);
            rows.push(json!([parts, agent_disk_revision(&text), start, count, [page.content.len(), agent_disk_revision(&page.content),
                page.start_line, page.end_line, page.truncated, page.line_truncated, page.next_line]]));
        }
    }
    rows
}

/// `[branch, diff, history, prompt or error]`, the first three as in `repeated`. Of the prompt, length and revision.
fn commits() -> Vec<Value> {
    let rows = [
        [json!([["main", 1]]), json!([["+a \"quoted\"\n\t日本\u{1b}\n", 1]]), json!([["fix: b\n", 2]])],
        [json!([]), json!([[" \n", 3]]), json!([])],
        [json!([["b", 512]]), json!([["d", 196608]]), json!([["h", 24576]])],
        [json!([["b", 513]]), json!([["d", 196609]]), json!([["h", 24577]])],
        [json!([["é", 300]]), json!([["+", 1], ["日本", 40000]]), json!([["ü ", 9000]])],
    ];
    rows.into_iter()
        .map(|[branch, diff, history]| {
            let prompt = match commit_message_prompt(&repeated(&branch), &repeated(&diff), &repeated(&history)) {
                Ok(prompt) => json!([prompt.len(), agent_disk_revision(&prompt)]),
                Err(error) => json!(error.to_string()),
            };
            json!([branch, diff, history, prompt])
        })
        .collect()
}

/// `[place, context, state]`: what an agent hears about a place in the editor. Every place has the same workspace, `ROOT`.
/// Of the windows only what the agent's part decides, since plugins get the same ones.
fn contexts() -> anyhow::Result<Vec<Value>> {
    let home = std::env::temp_dir().join(format!("red-agents-{}", std::process::id()));
    let root = home.join("work");
    std::fs::create_dir_all(root.join("src"))?;
    let root = root.canonicalize()?;
    std::fs::write(root.join(".gitignore"), "*.log\nbuild/\n")?;
    std::fs::write(home.join("outside.rs"), "outside\n")?;
    std::os::unix::fs::symlink(home.join("outside.rs"), root.join("link.rs"))?;
    let texts = ["", "one", "one\ntwo\r\n\n日本 👩‍👩‍👧 é\n\tfn main() {}\n", "a\0b\n"];
    let long = (0..200).map(|line| format!("line {line} {}\n", "日x".repeat(line % 7))).collect::<String>();
    let wide = "é".repeat(45_000) + "\nend\n";
    let texts: Vec<&str> = texts.into_iter().chain([long.as_str(), wide.as_str()]).collect();
    let files = [Some("src/main.rs"), None, Some("notes.md"), Some("run.log"), Some(".env"), Some("build/x.rs"), Some("../outside.rs"),
        Some("link.rs"), Some("src/日 本.rs"), Some("missing/new.rs")];
    let modes = [Mode::Normal, Mode::Visual, Mode::VisualLine, Mode::VisualBlock, Mode::Insert];
    let mut random = Random(41);
    let mut rows = Vec::new();
    for index in 0..240 {
        let text = texts[random.below(texts.len())];
        // Mostly files that an agent may see.
        let pick = random.below(4 * files.len());
        let file = files[if index < files.len() { index } else if pick < files.len() { pick } else { [0, 1, 2, 8][pick % 4] }];
        // `../` stays out of the names, as in an opened file.
        let path = file.map(|file| if let Some(name) = file.strip_prefix("../") { root.parent().unwrap().join(name) } else { root.join(file) });
        let mut buffer = Buffer::new(path.map(|path| path.to_string_lossy().into_owned()), text.to_string());
        let dirty = random.below(3) == 0;
        if dirty {
            buffer.replace_range_raw(TextRange::insertion(TextPosition::new(0, 0)), "x");
            buffer.refresh_dirty();
        }
        let config = Config::default();
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let mut editor = Editor::with_size(lsp, 80, 24, config, Theme::default(), vec![buffer])?;
        editor.test_disable_terminal_output();
        let rooted = random.below(12) != 0 || file.is_some();
        if rooted {
            editor.agent_manager.set_root(Some(root.clone()));
        }
        let last = editor.buffer_manager[0].len().saturating_sub(1);
        let line = random.below(last + 1);
        let length = |editor: &Editor, line: usize| crate::unicode_utils::grapheme_len(editor.buffer_manager[0].get(line).unwrap_or_default().trim_end_matches(['\n', '\r']));
        let (top, column) = (line.saturating_sub(random.below(10)), random.below(length(&editor, line).min(30) + 1));
        editor.test_set_viewport_cursor(top, column, line - top);
        let mode = modes[random.below(modes.len())];
        editor.mode = mode;
        if matches!(mode, Mode::Visual | Mode::VisualLine | Mode::VisualBlock) {
            let other = random.below(last + 1).max(line.saturating_sub(3)).min(line + 60);
            let end = random.below(length(&editor, other).min(30) + 1);
            let ((y0, x0), (y1, x1)) = if (line, column) <= (other, end) { ((line, column), (other, end)) } else { ((other, end), (line, column)) };
            editor.selection = Some(Rect::new(x0, y0, x1, y1));
            // Red reads a block from the place where it began to the cursor.
            editor.selection_start = Some(super::super::Point::new(end, other));
        }
        let problems: Vec<Value> = (0..[0, 0, 3, 30][random.below(4)]).map(|at| {
            let start = random.below(last + 2);
            let severity = [json!(1), json!(2), json!(3), json!(4), Value::Null][random.below(5)].clone();
            json!({"range": {"start": {"line": start, "character": 0}, "end": {"line": start + random.below(3), "character": 1}},
                "severity": severity, "message": format!("problem {at}\nmore")})
        }).collect();
        if let Some(uri) = editor.buffer_manager[0].uri()? {
            editor.diagnostics.insert(uri, serde_json::from_value(json!(problems))?);
        }
        let selection = editor.selection.map(|rect| json!([rect.x0, rect.y0, rect.x1, rect.y1]));
        let place = json!({"file": file, "text": if text.len() > 1000 { json!(if text == wide { "wide" } else { "long" }) } else { json!([text]) },
            "dirty": dirty, "rooted": rooted, "view": [top, column, line - top], "mode": format!("{mode:?}"), "selection": selection,
            "problems": problems});
        let mut state = editor.agent_editor_state();
        let context = state["context"].take();
        let windows: Vec<Value> = state["windows"].as_array().unwrap().iter().map(|window| json!([window["file"], window["cursor"]])).collect();
        state["windows"] = json!(windows);
        state["revision"].take();
        rows.push(json!([place, context, state]));
    }
    std::fs::remove_dir_all(&home)?;
    // The text of a wide or long place is only there as its length and hash.
    Ok(rows.into_iter().map(|mut row| {
        for (part, key) in [(1, "text"), (2, "selection")] {
            let text = if part == 1 { &mut row[1][key] } else if row[2][key].is_object() { &mut row[2][key]["text"] } else { continue };
            let Some(full) = text.as_str().filter(|text| text.len() > 1000) else { continue };
            *text = json!([full.len(), agent_disk_revision(full)]);
        }
        let folder = root.parent().unwrap().to_string_lossy().into_owned();
        serde_json::from_str(&row.to_string().replace(&folder, "HOME")).unwrap()
    }).collect())
}

const WORK_FILES: [&str; 7] = ["src/main.rs", "notes.md", "windows.txt", "new.rs", "deep/er/new.md", "no_end.txt", "empty.txt"];

/// `[backend, [[step, answer, effects, state], ...]]`. The steps are those of `pane_step`. Only `submit` and `switch` answer.
/// A state that's the same as before is null.
fn panes() -> Vec<Value> {
    let mut random = Random(47);
    let mut rows = Vec::new();
    for row in 0..80 {
        let backend = if row % 2 == 0 { BackendKind::Codex } else { BackendKind::Claude };
        let mut pane = agent_pane::AgentPaneLifecycle::default();
        pane.backend = backend;
        let mut known = Value::Null;
        let mut steps = Vec::new();
        for _ in 0..40 {
            let step = pane_step(&mut random, &pane.snapshot());
            let text = |index: usize| step[index].as_str().unwrap_or_default();
            let mut answer = Value::Null;
            let effects = match text(0) {
                "submit" => {
                    let (result, effects) = pane.submit(long_text(&step[1]), &long_text(&step[2]));
                    answer = json!(result != agent_pane::AgentSubmitResult::QueueFull);
                    effects
                }
                "stop" => pane.stop(),
                "send" => pane.send_queued(&long_text(&step[1])),
                "discard" => { pane.discard_queued(); Vec::new() }
                "reset" => pane.reset(),
                "start" => pane.start(),
                "prepare" => pane.prepare(),
                "switch" => { answer = json!(pane.switch_pending(text(1))); Vec::new() }
                "resolve" => pane.resolve_interruption(agent_pane::AgentInterruptionChoice::parse(text(1)).unwrap(), &long_text(&step[2])),
                "closed" => { pane.session_closed(text(1)); Vec::new() }
                "check" => { pane.check_on_resume(text(1), text(2)); Vec::new() }
                "history" => {
                    let turns = step[2].as_array().unwrap().iter()
                        .map(|id| crate::agent_backend::types::RestoredTurn { id: id.as_str().map(Into::into), items: Vec::new() }).collect();
                    pane.check_delivery(text(1), Some(&RestoredHistory { truncated: step[3] == true, turns }));
                    Vec::new()
                }
                topic => pane.observe(&format!("agent:{topic}"), &step[1]),
            };
            let effects: Vec<Value> = effects.into_iter().map(|effect| match effect {
                agent_pane::AgentPaneEffect::StartSession => json!(["start"]),
                agent_pane::AgentPaneEffect::ResumeSession { session_id, cwd } => json!(["resume", session_id, cwd]),
                agent_pane::AgentPaneEffect::Dispatch { session_id, wire_text } => json!(["dispatch", session_id, short_text(&wire_text)]),
                agent_pane::AgentPaneEffect::Interrupt { session_id } => json!(["interrupt", session_id]),
                agent_pane::AgentPaneEffect::CloseSession { session_id } => json!(["close", session_id]),
                agent_pane::AgentPaneEffect::ForgetSession { session_id } => json!(["forget", session_id]),
            }).collect();
            let state = serde_json::to_value(pane.snapshot()).unwrap();
            steps.push(json!([step, answer, effects, if state == known { Value::Null } else { state.clone() }]));
            known = state;
        }
        rows.push(json!([backend.name(), steps]));
    }
    rows
}

/// A number stands for a text with that many characters.
fn long_text(told: &Value) -> String {
    match told.as_u64() {
        Some(length) => (0..length).map(|at| if at % 50 == 49 { '\n' } else { ['a', '日', 'é'][at as usize % 3] }).collect(),
        None => told.as_str().unwrap().to_string(),
    }
}

/// Long texts only as their length and hash.
fn short_text(text: &str) -> Value {
    if text.len() <= 1000 { json!(text) } else { json!([text.len(), agent_disk_revision(text)]) }
}

/// Mostly what can happen next in this state, with some that's too early, too late or about another conversation.
fn pane_step(random: &mut Random, state: &agent_pane::AgentPaneSnapshot) -> Value {
    use agent_pane::AgentPanePhase::*;
    let current = state.session_id.clone().unwrap_or("s1".into());
    let session = if random.below(6) == 0 { pick(random, &["s1", "s2", "s3", ""]).to_string() } else { current };
    let turn = if random.below(8) == 0 { "t9".to_string() } else { state.turn_id.clone().unwrap_or("t1".into()) };
    let transcript = match random.below(12) {
        0 => json!([5999, 6000, 6001, 9000][random.below(4)]),
        1 => json!("  \n"),
        2 => json!(""),
        _ => json!(pick(random, &["You: hi\nAgent: hello", "You: hi\n", "日本\u{3000}\n"])),
    };
    let saved = pick(random, &[json!([turn, "t9"]), json!(["t8", "t9"]), json!(["t8", null])]);
    let truncated = random.below(4) == 0;
    let ended = pick(random, &["end_turn", "completed", "", "interrupted", "max_tokens"]);
    let submit = json!(["submit", pick(random, &["fix it", "and test\nit", "Previous conversation (the last turn was interrupted):\nx"]), transcript]);
    let any = [
        submit.clone(), json!(["stop"]), json!(["send", transcript]), json!(["discard"]), json!(["reset"]), json!(["start"]), json!(["prepare"]),
        json!(["switch", pick(random, &["s1", "s2", "s3", ""])]), json!(["resolve", pick(random, &["retry", "continue", "dismiss"]), transcript]),
        json!(["closed", session]), json!(["check", session, turn]),
        json!(["history", session, saved, truncated]),
        json!(["session_created", {"session_id": pick(random, &["s1", "s2", "s3"])}]),
        json!(["error", {"message": "no"}]), json!(["error", {"session_id": session, "message": "no"}]),
        json!(["session_lost", {"message": "gone"}]), json!(["session_lost", {"session_id": session, "message": "gone", "prompt": pick(random, &["", "fix it"])}]),
        json!(["conversation_restore_pending", {"session_id": session, "cwd": "/work"}]), json!(["conversation_restore_pending", {"thread_id": session, "cwd": "/w"}]),
        json!(["conversation_resumable", {"session_id": session, "cwd": "/work"}]),
        json!(["session_restored", {"session_id": session}]), json!(["session_restore_failed", {"session_id": session, "message": "no"}]),
        json!(["transcript_restored", {"transcript": transcript}]), json!(["unknown", {"session_id": session}]),
        json!(["cancelled", {"session_id": session}]), json!(["cancel_failed", {"session_id": session}]),
    ];
    if random.below(4) == 0 { return any[random.below(any.len())].clone() }
    if state.interrupted.is_some() && random.below(2) == 0 { return any[8].clone() }
    let likely = match state.phase {
        Idle => vec![submit, json!(["prepare"]), json!(["send", transcript])],
        Starting => vec![submit, json!(["session_created", {"session_id": pick(random, &["s1", "s2", "s3"])}])],
        Restoring => vec![submit, json!(["session_restored", {"session_id": session}])],
        Working | Stopping => vec![submit, json!(["turn_started", {"session_id": session, "turn_id": turn}]),
            json!(["update", {"session_id": session, "text": pick(random, &["Hel", "lo\n", "", "日"])}]),
            json!(["completed", {"session_id": session, "turn_id": turn, "stop_reason": ended}]),
            json!(["completed", {"session_id": session, "stop_reason": ended}]), json!(["stop"]),
            json!(["cancel_failed", {"session_id": session}])],
    };
    likely[random.below(likely.len())].clone()
}

/// Where `calls_state` has the texts of buffers and files.
const TEXT_PARTS: [usize; 2] = [5, 6];

/// `[[step, answer, after it], ...]`, each row in a fresh workspace. See `call_step` for the steps and `calls_state` for what
/// is after them. The answer is null, `{"ok": value}` or `{"error": text}`.
async fn calls() -> anyhow::Result<Vec<Value>> {
    let home = std::env::temp_dir().join(format!("red-calls-{}", std::process::id()));
    let mut random = Random(43);
    let mut rows = Vec::new();
    for _ in 0..80 {
        let root = home.join("work");
        std::fs::create_dir_all(root.join("src"))?;
        let root = root.canonicalize()?;
        let many: String = (0..60).map(|line| format!("line {line} text\n")).collect();
        std::fs::write(root.join("src/main.rs"), many)?;
        std::fs::write(root.join("notes.md"), "# Title\n\n日本 👩‍👩‍👧 é\nlast\n")?;
        std::fs::write(root.join("windows.txt"), "one\r\ntwo\r\nthree\r\n")?;
        std::fs::write(root.join("no_end.txt"), "first\nsecond")?;
        std::fs::write(root.join("empty.txt"), "")?;
        std::fs::write(root.join(".env"), "SECRET=1\n")?;
        let config = Config::default();
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let buffer = Buffer::load_or_create(Some(root.join("src/main.rs").to_string_lossy().into_owned())).await?;
        let mut editor = Editor::with_size(lsp, 80, 24, config, Theme::default(), vec![buffer])?;
        editor.test_disable_terminal_output();
        editor.agent_manager.set_root(Some(root.clone()));
        editor.agent_manager.mark_session_active("t");
        editor.test_set_viewport_cursor(10, 3, 7);
        let mut runtime = crate::plugin::Runtime::new();
        let mut frame = super::super::RenderBuffer::new(80, 24, &crate::theme::Style::default());
        let mut steps = Vec::new();
        let mut known = json!([null, null, null, null, null, null, null]);
        for _ in 0..12 {
            let step = call_step(&mut random, &root);
            let answer = match step[0].as_str().unwrap() {
                "call" => {
                    let result = run_call(&mut editor, &step[1], &mut frame, &mut runtime).await?;
                    match result {
                        Ok(value) => json!({"ok": value}),
                        Err(message) => json!({"error": message}),
                    }
                }
                "type" => {
                    let at = TextRange::insertion(TextPosition::new(step[1].as_u64().unwrap() as usize, 0));
                    editor.current_buffer_mut().replace_range_raw(at, step[2].as_str().unwrap());
                    editor.current_buffer_mut().refresh_dirty();
                    Value::Null
                }
                "save" => {
                    if let Some(file) = editor.current_buffer().file.clone().filter(|file| Path::new(file).parent().unwrap().is_dir()) {
                        std::fs::write(file, editor.current_buffer().contents())?;
                        editor.current_buffer_mut().mark_saved();
                    }
                    Value::Null
                }
                "undo" => {
                    editor.test_execute_production_action(super::super::Action::Undo).await?;
                    Value::Null
                }
                _ => {
                    std::fs::write(root.join(step[1].as_str().unwrap()), step[2].as_str().unwrap())?;
                    Value::Null
                }
            };
            let mut state = calls_state(&editor, &root);
            for part in TEXT_PARTS {
                // Null stands for the same texts as after the step before.
                let texts = state[part].take();
                if known[part] != texts { state[part] = texts.clone() }
                known[part] = texts;
            }
            steps.push(json!([step, answer, state]));
        }
        // A path like "../x" leads outside the workspace, and the answer names it.
        let outside = root.parent().unwrap().to_string_lossy().into_owned();
        let text = json!(steps).to_string().replace(&*root.to_string_lossy(), "ROOT").replace(&outside, "OUTSIDE");
        // Breadcrumbs name each folder on its own.
        let folders: Vec<_> = root.iter().map(|part| json!(part.to_string_lossy()).to_string()).collect();
        let text = text.replace(&folders.join(","), "\"ROOT\"");
        rows.push(serde_json::from_str(&text)?);
        std::fs::remove_dir_all(&home)?;
    }
    Ok(rows)
}

/// `["call", {tool, ...}]` with `"now"` for the revision that the agent would have read, `["type", line, text]`, `["save"]`,
/// `["undo"]` or `["disk", file, text]` for another program that writes a file.
fn call_step(random: &mut Random, root: &Path) -> Value {
    let file = WORK_FILES[[0, 0, 0, 1, 1, 2, 3, 4, 5, 6][random.below(10)]];
    let mut named = json!(file);
    if random.below(6) == 0 { named = json!(root.join(file)) }
    if random.below(14) == 0 { named = json!(pick(random, &[".env", "../outside", "", "src", ".git/config"])) }
    let revision = if random.below(9) == 0 { json!(99) } else { json!("now") };
    let line = random.below(5);
    let at = |line: usize, character: usize| json!({"line": line, "character": character});
    match random.below(24) {
        0 => json!(["type", 0, pick(random, &["x", "human ", "a\nb\n"])]),
        1 => json!(["save"]),
        2 | 3 => json!(["undo"]),
        4 => json!(["disk", pick(random, &["src/main.rs", "notes.md", "windows.txt"]), pick(random, &["external\n", "one\r\ntwo\r\nthree\r\n"])]),
        5 | 6 => json!(["call", {"tool": "read_file", "path": named, "start_line": random.below(4) + 1, "line_count": random.below(4) + 1}]),
        7 => json!(["call", {"tool": "get_editor_state"}]),
        8 | 9 => json!(["call", {"tool": "create_directory", "path": pick(random, &["a", "a/b/c", "src", "src/main.rs", "../x", ".git/x", ""])}]),
        10 => json!(["call", {"tool": "open_file", "path": named, "line": random.below(70), "character": random.below(8),
            "target": pick(random, &["current", "current", "horizontal", "vertical"])}]),
        11 | 12 => {
            let end = line + random.below(3);
            json!(["call", {"tool": "select_text", "path": named, "start": at(line, random.below(6)), "end": at(end, random.below(6)),
                "kind": pick(random, &["character", "line", "block"])}])
        }
        13 => json!(["call", {"tool": "run_editor_action", "action": pick(random, &["jump_back", "jump_forward", "next_buffer", "previous_buffer"])}]),
        14..=17 => json!(["call", {"tool": "write_file", "path": named, "expected_revision": revision,
            "content": pick(random, &["", "\n", "new\n", "one\ntwo\n", "one\r\nTWO\r\nthree\r\n", "no end", "nul\u{0}", "日本\nxhuman a\nb\n"])}]),
        _ => {
            let mut edits = Vec::new();
            for index in 0..random.below(3) + 1 {
                let start = line + index * 7 * random.below(2);
                let end = start + random.below(2);
                let mut edit = json!({"start": at(start, random.below(4)), "end": at(end, random.below(4) + 2),
                    "new_text": pick(random, &["", "X", "added\nlines\n", "é"])});
                if random.below(5) == 0 { edit["old_text"] = json!(pick(random, &["line", "ne 1"])) }
                edits.push(edit);
            }
            json!(["call", {"tool": "apply_edits", "path": named, "expected_revision": revision, "edits": edits}])
        }
    }
}

fn pick<T: Clone>(random: &mut Random, choices: &[T]) -> T {
    choices[random.below(choices.len())].clone()
}

async fn run_call(
    editor: &mut Editor, told: &Value, frame: &mut super::super::RenderBuffer, runtime: &mut crate::plugin::Runtime,
) -> anyhow::Result<Result<Value, String>> {
    let mut told = told.clone();
    if told["expected_revision"] == "now" {
        // As if the agent had just read the file.
        let read = json!({"tool": "read_file", "path": told["path"], "start_line": 1, "line_count": 1});
        let known = send_call(editor, read, frame, runtime).await?;
        told["expected_revision"] = known.map_or(json!(0), |value| value["revision"].clone());
    }
    send_call(editor, told, frame, runtime).await
}

async fn send_call(
    editor: &mut Editor, told: Value, frame: &mut super::super::RenderBuffer, runtime: &mut crate::plugin::Runtime,
) -> anyhow::Result<Result<Value, String>> {
    let (response, _receiver) = tokio::sync::oneshot::channel();
    let request = crate::agent_tools::EditorToolRequest {
        session_id: SessionId::from_raw("t".into()), turn: editor.agent_manager.live_turn("t"), call: serde_json::from_value(told)?,
    };
    let pending = crate::agent_tools::PendingEditorTool { request, response: response.into() };
    Ok(editor.run_staged_agent_tool(pending, None, frame, runtime).await)
}

/// `[active file, [vtop, cx, cy], mode, selection, last error, [[file, text, unsaved], ...], {file: text on disk}, preview]`
fn calls_state(editor: &Editor, root: &Path) -> Value {
    let window = editor.window_manager.active_window().unwrap();
    let selection = editor.selection.map(|rect| json!([rect.x0, rect.y0, rect.x1, rect.y1]));
    let buffers: Vec<Value> = editor.buffer_manager.iter().map(|buffer| json!([buffer.file, buffer.contents(), buffer.is_dirty()])).collect();
    let disk: serde_json::Map<String, Value> = WORK_FILES.iter()
        .filter_map(|file| Some((file.to_string(), json!(std::fs::read_to_string(root.join(file)).ok()?)))).collect();
    let preview = editor.agent_follow.current.as_ref().map(|edit| {
        let lines: Vec<_> = edit.lines.iter().map(|line| json!([line.start, line.end])).collect();
        json!([edit.name, edit.created, edit.saved, lines, edit.anchor, edit.added, edit.removed])
    });
    json!([editor.current_buffer().file, [window.vtop, window.cx, window.cy], format!("{:?}", editor.mode), selection,
        editor.last_error, buffers, disk, preview])
}

/// `[[step, after it], ...]`. A step is `["edit", file, name, ms, reduced motion]`, `["poll", ms, whether the turns are over]`
/// or `["clear"]`. After it: whether the poll changed something, the file and the one to return to, whether time runs, the frame.
fn follows() -> Vec<Value> {
    let names = ["Cargo.toml", "src/main.rs", "tests/cli.rs", "README.md", "src/tests.rs", "test/x", "lib/test_a.py", "a/b_test.go",
        "readme", "Tests/x.rs", "src/testing.rs", "package-lock.json", "contest/a.rs", "", "TESTS.RS", "src/attest_.rs"];
    let files: Vec<_> = names.iter().map(|name| (Buffer::new(None, String::new()).id(), *name)).collect();
    let fixed = [
        // Every file after each other one, to see which one is a supporting file.
        names.iter().enumerate().flat_map(|(file, _)| [json!(["clear"]), json!(["edit", 0, 0, false]), json!(["edit", file, 0, false])]).collect(),
        names.iter().enumerate().flat_map(|(file, _)| [json!(["clear"]), json!(["edit", 1, 0, false]), json!(["edit", file, 0, false])]).collect(),
        vec![json!(["poll", 0, true]), json!(["edit", 1, 100, false]), json!(["poll", 100, true]), json!(["poll", 154, true]), json!(["poll", 155, true]),
            json!(["poll", 90, true]), json!(["poll", 700, false]), json!(["poll", 1199, true]), json!(["poll", 1200, false]), json!(["poll", 1200, true]), json!(["poll", 1300, true])],
        vec![json!(["edit", 1, 0, true]), json!(["poll", 300, false]), json!(["poll", 1100, true]), json!(["edit", 1, 2000, false]), json!(["poll", 2060, false])],
    ];
    let mut random = Random(27);
    let walks = (0..40).map(|_| {
        let mut at = 0;
        (0..25)
            .map(|_| {
                at += [0, 10, 55, 200, 1100][random.below(5)];
                match random.below(12) {
                    0 => json!(["clear"]),
                    1..=5 => json!(["edit", random.below(names.len()), at, random.below(4) == 0]),
                    _ => json!(["poll", at, random.below(2) == 0]),
                }
            })
            .collect::<Vec<_>>()
    });
    let start = Instant::now();
    let mut rows = vec![json!(names)];
    for steps in fixed.into_iter().chain(walks) {
        let mut follow = agent_follow::Follow::default();
        let mut row = Vec::new();
        for step in steps {
            let at = |index: usize| start + Duration::from_millis(step[index].as_u64().unwrap());
            let mut changed = Value::Null;
            match step[0].as_str().unwrap() {
                "edit" => {
                    let (id, name) = files[step[1].as_u64().unwrap() as usize];
                    let target = agent_follow::Target {
                        id,
                        revision: 1,
                        name: name.into(),
                        created: false,
                        saved: true,
                        lines: vec![0..2, 4..6],
                        anchor: 0,
                        added: 4,
                        removed: 0,
                    };
                    follow.record(target, at(2), step[3].as_bool().unwrap());
                }
                "poll" => changed = json!(follow.poll(at(1), step[2].as_bool().unwrap())),
                _ => follow.clear(),
            }
            let name = |target: &Option<agent_follow::Target>| target.as_ref().map(|target| target.name.clone());
            row.push(json!([step, changed, name(&follow.current), name(&follow.primary), follow.start.is_some(), follow.frame]));
        }
        rows.push(json!(row));
    }
    rows
}
