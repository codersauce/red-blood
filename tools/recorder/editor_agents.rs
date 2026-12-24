//! What red's editor makes of an agent's events and edits, asked from the inside, for `red/editor/fixtures`.
//! `tools/recorder/setup` adds it to our copy of red as `src/editor/recorder/agents.rs`. It needs no agent and no editor.
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::super::{agent_changes, agent_disk_revision, agent_file_page, agent_follow, agent_payloads, commit_message_prompt};
use crate::agent_backend::events::*;
use crate::agent_backend::ids::{SessionId, TurnId};
use crate::agent_backend::types::{Activity, ModelInfo, RestoredHistory, ToolActivity, ToolKind, ToolStatus};
use super::super::{Editor, Mode, Rect};
use crate::buffer::Buffer;
use crate::config::Config;
use crate::theme::Theme;
use crate::undo::{TextPosition, TextRange};
use crate::recorder::{lines, Random};

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::write(folder.join("agent_events.jsonl"), lines(events()))?;
    std::fs::write(folder.join("agent_conversations.jsonl"), lines(conversations()?))?;
    std::fs::write(folder.join("agent_changes.jsonl"), lines(changes()))?;
    std::fs::write(folder.join("agent_follow.jsonl"), lines(follows()))?;
    std::fs::write(folder.join("agent_files.jsonl"), lines(files()))?;
    std::fs::write(folder.join("agent_commits.jsonl"), lines(commits()))?;
    std::fs::write(folder.join("agent_context.jsonl"), lines(contexts()?))?;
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
