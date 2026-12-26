//! Lets red talk to a stand-in for Claude Code or Codex behind Flare, for `red/providers/fixtures/guide_voices.jsonl`. Part of
//! `tools/recorder`, not of red. `setup` puts it at `src/recorder/guide_voice.rs`.
//!
//! The stand-in writes down how it was started and each line that red sends, and says what the recorder puts into a file.
//! The recorder waits after each step until both sides are quiet, so nothing depends on who is faster.
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::{lines, Random};
use crate::agent_backend::ids::BackendKind;
use crate::config::AgentConfig;
use crate::guide::voice::{Choice, Heard, Say, Voice};

const PROGRAM: &str = r#"#!/usr/bin/env python3
import json, os, sys, threading, time
home = os.path.dirname(os.path.abspath(sys.argv[0]))
names = ("CLAUDE_CODE_ENTRYPOINT", "MAX_THINKING_TOKENS", "FLARE_TEST")
folder = os.getcwd()
files = {name: [oct(os.stat(name).st_mode & 0o777), open(name).read()] for name in sorted(os.listdir("."))}
started = {"args": sys.argv[1:], "env": {name: os.environ[name] for name in names if name in os.environ}, "folder": folder, "mode": oct(os.stat(".").st_mode & 0o777), "files": files}
with open(home + "/started.new", "w") as file:
    json.dump(started, file)
os.rename(home + "/started.new", home + "/started")
said = open(home + "/said", "a", buffering=1)
def listen():
    for line in sys.stdin:
        said.write(line)
threading.Thread(target=listen, daemon=True).start()
with open(home + "/says") as says:
    began = time.time()
    while time.time() - began < 60:
        line = says.readline()
        if not line:
            time.sleep(0.002)
        elif line == "exit\n":
            sys.stdout.flush()
            os._exit(3)
        else:
            sys.stdout.write(line)
            sys.stdout.flush()
"#;
const BRIEFING: &str = "The briefing,\nwith \"quotes\" and é😀.\n";
/// Both sides are done when neither has said anything for this long. On a busy Mac, 80 ms weren't enough.
const QUIET: Duration = Duration::from_millis(300);
/// The scenes mostly wait, and each has its own folder and program.
const AT_ONCE: usize = 8;

pub fn run(root: &Path) -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build()?;
    let scenes = scenes();
    let (scenes, handle) = (&scenes, runtime.handle());
    let parts: Vec<anyhow::Result<Vec<(usize, Value)>>> = std::thread::scope(|scope| {
        let players: Vec<_> = (0..AT_ONCE)
            .map(|first| {
                scope.spawn(move || {
                    let _inside = handle.enter();
                    scenes.iter().enumerate().skip(first).step_by(AT_ONCE).map(|(at, scene)| Ok((at, play(scene)?))).collect()
                })
            })
            .collect();
        players.into_iter().map(|player| player.join().expect("a scene failed")).collect()
    });
    let mut rows = parts.into_iter().collect::<anyhow::Result<Vec<_>>>()?.concat();
    rows.sort_by_key(|(at, _)| *at);
    std::fs::write(root.join("red/providers/fixtures/guide_voices.jsonl"), lines(rows.into_iter().map(|(_, row)| row)))?;
    Ok(())
}

struct Scene {
    name: String,
    agent: Value,
    steps: Vec<Value>,
}

/// One session, and what both sides heard after each step.
struct Talk {
    folder: tempfile::TempDir,
    voice: Option<Voice>,
    /// How much of the file with red's messages was read.
    read: usize,
    /// Where red started the program.
    place: Option<String>,
    /// Names that red makes up, in the order it uses them.
    made_up: Vec<String>,
    /// The ID of red's last request.
    asked: Value,
}

fn play(scene: &Scene) -> anyhow::Result<Value> {
    let folder = tempfile::tempdir()?;
    let program = folder.path().join("program");
    std::fs::write(&program, PROGRAM)?;
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700))?;
    std::fs::write(folder.path().join("says"), "")?;
    std::fs::write(folder.path().join("said"), "")?;
    let mut agent = scene.agent.clone();
    for name in ["command", "claude_command"] {
        if agent[name].is_null() {
            agent[name] = json!(program);
        }
    }
    let config: AgentConfig = serde_json::from_value(agent)?;
    let voice = Voice::start(Choice::new(&config), BRIEFING.to_string());
    let mut talk = Talk { folder, voice: Some(voice), read: 0, place: None, made_up: Vec::new(), asked: Value::Null };
    talk.wait_for_start();
    let mut steps = vec![json!({"does": "start", "started": talk.started()?, "then": talk.settle()?})];
    for step in &scene.steps {
        talk.does(step)?;
        let mut then = talk.settle()?;
        if step == "leaves" {
            // Red ends the program and takes its folder away.
            let gone = talk.place.as_ref().is_none_or(|place| {
                let began = Instant::now();
                while Path::new(place).exists() && began.elapsed() < Duration::from_secs(5) {
                    std::thread::sleep(Duration::from_millis(5));
                }
                !Path::new(place).exists()
            });
            then["folder_is_gone"] = json!(gone);
        }
        steps.push(json!({"does": step, "then": then}));
    }
    Ok(json!({"name": scene.name, "agent": scene.agent, "briefing": BRIEFING, "steps": steps}))
}

impl Talk {
    fn file(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// Until the program runs, or red has given up.
    fn wait_for_start(&self) {
        let began = Instant::now();
        while !self.file("started").exists() && began.elapsed() < Duration::from_secs(3) {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(150));
    }

    fn started(&mut self) -> anyhow::Result<Value> {
        let Ok(text) = std::fs::read_to_string(self.file("started")) else {
            return Ok(Value::Null);
        };
        let started: Value = serde_json::from_str(&text)?;
        self.place = started["folder"].as_str().map(str::to_string);
        let mut plain: Value = serde_json::from_str(&self.plain(&text))?;
        let name = plain["folder"].as_str().unwrap_or_default().rsplit('/').next().unwrap_or_default().to_string();
        plain["folder"] = json!(name);
        Ok(plain)
    }

    /// Without what is different each time. The program sees its folder without symlinks, but red names it as it made it.
    fn plain(&self, text: &str) -> String {
        let mut text = text.replace(&self.folder.path().to_string_lossy().into_owned(), "{stand-in}");
        if let Some(place) = &self.place {
            text = text.replace(place, "{folder}");
            text = text.replace(place.strip_prefix("/private").unwrap_or(place), "{folder}");
        }
        for (number, name) in self.made_up.iter().enumerate() {
            text = text.replace(name, &format!("{{name {}}}", number + 1));
        }
        text
    }

    fn does(&mut self, step: &Value) -> anyhow::Result<()> {
        if step == "leaves" {
            self.voice = None;
        } else if step == "stop" {
            self.say(Say::Stop);
        } else if step == "exits" {
            self.write("exit")?;
        } else if let Some(ask) = step["ask"].as_array() {
            let text = ask[1].as_str().unwrap_or_default().to_string();
            self.say(Say::Ask { turn: ask[0].as_u64().unwrap_or_default(), text });
        } else if let Some(line) = step["line"].as_str() {
            self.write(line)?;
        } else if !step["answers"].is_null() {
            let line = json!({"id": self.asked, "result": step["answers"]}).to_string();
            self.write(&line)?;
        } else if !step["refuses"].is_null() {
            let line = json!({"id": self.asked, "error": step["refuses"]}).to_string();
            self.write(&line)?;
        } else {
            let mut line = step["says"].to_string();
            for (number, name) in self.made_up.iter().enumerate() {
                line = line.replace(&format!("{{name {}}}", number + 1), name);
            }
            self.write(&line)?;
        }
        Ok(())
    }

    fn say(&self, say: Say) {
        if let Some(voice) = &self.voice {
            voice.say(say);
        }
    }

    fn write(&self, line: &str) -> anyhow::Result<()> {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new().append(true).open(self.file("says"))?;
        file.write_all(format!("{line}\n").as_bytes())?;
        Ok(())
    }

    /// What red said to the program, and what the editor heard, until neither says more.
    fn settle(&mut self) -> anyhow::Result<Value> {
        let (mut said, mut heard) = (Vec::new(), Vec::new());
        let mut last = Instant::now();
        while last.elapsed() < QUIET {
            std::thread::sleep(Duration::from_millis(3));
            let text = std::fs::read_to_string(self.file("said"))?;
            while let Some(end) = text[self.read..].find('\n') {
                let line = text[self.read..self.read + end].to_string();
                self.read += end + 1;
                self.notice(&serde_json::from_str(&line)?);
                said.push(serde_json::from_str::<Value>(&self.plain(&line))?);
                last = Instant::now();
            }
            while let Some(news) = self.voice.as_mut().and_then(Voice::poll) {
                heard.push(match news {
                    Heard::Ready(model) => json!({"ready": model}),
                    Heard::Text { turn, text } => json!({"text": [turn, self.plain(&text)]}),
                    Heard::Done { turn } => json!({"done": turn}),
                    Heard::Lost(why) => json!({"lost": self.plain(&why)}),
                });
                last = Instant::now();
            }
        }
        Ok(json!({"said": said, "heard": heard}))
    }

    fn notice(&mut self, message: &Value) {
        if !message["id"].is_null() {
            self.asked = message["id"].clone();
        }
        for name in [&message["uuid"], &message["request_id"]] {
            if let Some(name) = name.as_str().filter(|name| *name != "red-start") {
                self.made_up.push(name.to_string());
            }
        }
    }
}

fn scenes() -> Vec<Scene> {
    let mut scenes = Vec::new();
    let mut add = |name: &str, agent: Value, steps: Vec<Value>| scenes.push(Scene { name: name.to_string(), agent, steps });
    claude_scenes(&mut add);
    codex_scenes(&mut add);
    for seed in 0..40 {
        let mut random = Random(seed + 1);
        add(&format!("claude_random_{seed}"), claude(), random_claude(&mut random));
        add(&format!("codex_random_{seed}"), codex(), [codex_setup(), random_codex(&mut random)].concat());
    }
    scenes
}

fn ask(turn: u64, text: &str) -> Value {
    json!({"ask": [turn, text]})
}

fn says(message: Value) -> Value {
    json!({"says": message})
}

// Claude Code ------------------------------------------------------------------

fn claude() -> Value {
    json!({"backend": "claude"})
}

fn delta(text: &str) -> Value {
    says(json!({"type": "stream_event", "event": {"type": "content_block_delta", "delta": {"type": "text_delta", "text": text}}}))
}

fn result() -> Value {
    says(json!({"type": "result", "subtype": "success", "is_error": false, "result": "all of it"}))
}

/// The answer to a stop, with the names of the prompts that never began.
fn stopped(request: usize, cancelled: Value) -> Value {
    says(json!({"type": "control_response", "response": {
        "subtype": "success", "request_id": format!("{{name {request}}}"), "response": {"still_queued": [], "cancelled": cancelled}
    }}))
}

fn claude_ready() -> Value {
    says(json!({"type": "control_response", "response": {"subtype": "success", "request_id": "red-start", "response": {}}}))
}

fn claude_scenes(add: &mut impl FnMut(&str, Value, Vec<Value>)) {
    let init = || says(json!({"type": "system", "subtype": "init", "model": "claude-sonnet-9", "tools": []}));
    add("claude_answers", claude(), vec![
        claude_ready(), ask(1, "Hello \"you\"\né😀"), init(), delta("One"), delta(" two\n"), result(), ask(2, "And?"), delta("Three"), result(), json!("leaves"),
    ]);
    add("claude_other_frames", claude(), vec![
        delta("before any question"), result(), ask(1, "x"), json!({"line": "no JSON"}), json!({"line": ""}), says(json!(5)), says(json!({"type": 5})),
        says(json!({"type": "system", "subtype": "init"})), says(json!({"type": "system", "subtype": "other", "model": "m"})),
        says(json!({"type": "stream_event", "event": {"delta": {"type": "thinking_delta", "thinking": "hm", "text": "hm"}}})),
        says(json!({"type": "stream_event", "event": {"delta": {"type": "text_delta"}}})), says(json!({"type": "assistant", "message": {"content": []}})),
        delta(""), delta("yes"), result(), result(), delta("too late"),
    ]);
    add("claude_stops_a_running_answer", claude(), vec![
        ask(1, "stop me"), delta("On"), json!("stop"), delta("late"), ask(2, "next"), stopped(2, json!([])), delta("later"),
        says(json!({"type": "result", "is_error": true, "result": "interrupted"})), delta("Next."), result(), json!("leaves"),
    ]);
    add("claude_stops_what_never_began", claude(), vec![
        ask(1, "cancel me"), json!("stop"), ask(2, "next"), stopped(2, json!(["{name 1}"])), delta("Next."), result(),
    ]);
    add("claude_other_answers_to_a_stop", claude(), vec![
        ask(1, "x"), json!("stop"), json!("stop"), stopped(2, json!(["another"])), claude_ready(), says(json!({"type": "control_response", "response": {"request_id": "other", "response": {"cancelled": ["{name 1}"]}}})),
        ask(2, "y"), stopped(2, json!("{name 1}")), stopped(2, json!([1, "{name 1}"])), result(),
    ]);
    add("claude_only_asks_the_newest", claude(), vec![
        ask(1, "one"), ask(2, "two"), ask(3, "three"), result(), delta("Three."), ask(4, "four"), json!("stop"), result(), json!("stop"), ask(5, "five"), result(),
    ]);
    add("claude_reports_an_error", claude(), vec![ask(1, "x"), delta("On"), says(json!({"type": "result", "is_error": true, "result": "Overloaded"})), ask(2, "y")]);
    add("claude_reports_an_error_without_words", claude(), vec![ask(1, "x"), says(json!({"type": "result", "is_error": true, "api_error_status": 404}))]);
    add("claude_exits_early", claude(), vec![json!("exits"), ask(1, "x")]);
    add("claude_exits_while_it_answers", claude(), vec![ask(1, "x"), delta("On"), json!("exits")]);
    add("claude_with_another_model", json!({"backend": "claude", "flare_model": " haiku "}), vec![claude_ready(), ask(1, "x"), result()]);
    add("claude_with_an_unknown_model", json!({"backend": "claude", "flare_model": "sonet"}), vec![
        ask(1, "x"), says(json!({"type": "result", "is_error": true, "api_error_status": 404, "result": "no sonet"})),
    ]);
    add("claude_with_an_empty_model", json!({"backend": "claude", "flare_model": " "}), vec![ask(1, "x")]);
    add("claude_is_not_there", json!({"backend": "claude", "claude_command": "/missing/claude"}), vec![ask(1, "x")]);
    add("claude_ignores_what_is_for_codex", json!({"backend": "claude", "args": ["--one"], "env": {"FLARE_TEST": "x"}}), vec![claude_ready()]);
}

fn random_claude(random: &mut Random) -> Vec<Value> {
    let (mut steps, mut turn, mut names) = (vec![claude_ready()], 0, 0);
    for _ in 0..14 {
        steps.push(match random.below(8) {
            0 | 1 => {
                turn += 1;
                names += 1;
                ask(turn, "x")
            }
            2 => {
                names += 1;
                json!("stop")
            }
            3 | 4 => delta("a"),
            5 => result(),
            6 => stopped(random.below(names + 1) + 1, json!([])),
            _ => stopped(random.below(names + 1) + 1, json!([format!("{{name {}}}", random.below(names + 1) + 1)])),
        });
    }
    steps
}

// Codex ------------------------------------------------------------------------

fn codex() -> Value {
    json!({"backend": "codex"})
}

fn models() -> Value {
    let model = |name: &str, efforts: &[&str]| {
        let offered: Vec<_> = efforts.iter().map(|it| json!({"reasoningEffort": it})).collect();
        json!({"model": name, "hidden": name.starts_with("old"), "isDefault": name == "x-9-big", "supportedReasoningEfforts": offered})
    };
    json!([model("x-9-solid", &["low"]), model("x-9-big", &["high", "medium"]), model("old-sol", &["low"]), model("x-8-sol", &["medium", "low", "high"]), model("x-7-luna", &["xhigh"])])
}

/// Answers to all that red asks before the first question.
fn codex_answers() -> [Value; 5] {
    [
        json!({"answers": {"userAgent": "codex"}}),
        json!({"answers": {"config": {"mcp_servers": {"github": {"command": "gh"}, "b": {}}}}}),
        json!({"answers": {"requirements": null}}),
        json!({"answers": {"data": models()}}),
        json!({"answers": {"thread": {"id": "thread-1"}, "model": "x-8-sol"}}),
    ]
}

fn codex_setup() -> Vec<Value> {
    codex_answers().to_vec()
}

fn with_answer(at: usize, answer: Value) -> Vec<Value> {
    let mut steps = codex_setup();
    steps[at] = answer;
    steps
}

fn began(turn: &str) -> Value {
    says(json!({"method": "turn/started", "params": {"threadId": "thread-1", "turn": {"id": turn}}}))
}

fn note(item: &str, text: &str) -> Value {
    says(json!({"method": "item/agentMessage/delta", "params": {"threadId": "thread-1", "itemId": item, "delta": text}}))
}

fn completed(item: &str, kind: &str) -> Value {
    says(json!({"method": "item/completed", "params": {"threadId": "thread-1", "item": {"type": kind, "id": item}}}))
}

fn ended(turn: &str, status: &str) -> Value {
    says(json!({"method": "turn/completed", "params": {"threadId": "thread-1", "turn": {"id": turn, "status": status}}}))
}

fn codex_scenes(add: &mut impl FnMut(&str, Value, Vec<Value>)) {
    let mut after_setup = |name: &str, steps: Vec<Value>| add(name, codex(), [codex_setup(), steps].concat());
    after_setup("codex_answers", vec![
        ask(1, "Hello \"you\"\né😀"), json!({"answers": {"turn": {"id": "t1"}}}), began("t1"), note("a", "One"), note("a", " two\n"), completed("a", "agentMessage"),
        note("b", "One two"), completed("b", "agentMessage"), ended("t1", "interrupted"), ask(2, "And?"), began("t2"), note("c", "Three"), completed("c", "agentMessage"), ended("t2", "completed"), json!("leaves"),
    ]);
    after_setup("codex_other_frames", vec![
        note("a", "before"), completed("a", "agentMessage"), ended("t0", "completed"), ask(1, "x"), json!({"line": "no JSON"}), json!({"line": ""}), says(json!([1])),
        says(json!({"method": "item/reasoning/delta", "params": {"delta": "hm"}})), completed("r", "reasoning"), says(json!({"method": "turn/started", "params": {}})),
        note("a", ""), says(json!({"method": "item/agentMessage/delta", "params": {"itemId": "a"}})), note("b", "another item"), note("a", "Yes."), ended("t1", "completed"), note("a", "too late"),
    ]);
    after_setup("codex_stops_before_the_turn_has_a_name", vec![
        ask(1, "stop me"), json!("stop"), ask(2, "next"), began("t1"), ended("t1", "interrupted"), json!({"refuses": {"message": "no active turn"}}), began("t2"), note("a", "Next."), completed("a", "agentMessage"), ended("t2", "completed"),
    ]);
    after_setup("codex_stops_a_running_answer", vec![
        ask(1, "x"), began("t1"), note("a", "On"), json!("stop"), json!("stop"), note("a", "late"), ask(2, "y"), ended("t1", "interrupted"), began("t2"), ended("t2", "completed"), json!("stop"), json!("leaves"),
    ]);
    after_setup("codex_only_asks_the_newest", vec![ask(1, "one"), ask(2, "two"), ask(3, "three"), began("t1"), ended("t1", "completed"), began("t2"), ended("t2", "completed")]);
    after_setup("codex_refuses_a_question", vec![ask(1, "x"), json!({"refuses": {"message": "no such model"}}), ask(2, "y")]);
    after_setup("codex_refuses_without_words", vec![ask(1, "x"), json!({"refuses": {"code": 5}})]);
    after_setup("codex_refuses_something_else", vec![ask(1, "x"), says(json!({"id": "other", "error": {"message": "no"}})), says(json!({"id": 5, "error": {"message": "no"}})), says(json!({"error": {"message": "no"}})), ended("t1", "completed")]);
    after_setup("codex_fails", vec![ask(1, "x"), began("t1"), note("a", "On"), says(json!({"method": "turn/completed", "params": {"turn": {"id": "t1", "status": "failed", "error": {"message": "Overloaded"}}}}))]);
    after_setup("codex_fails_without_words", vec![ask(1, "x"), ended("t1", "failed")]);
    after_setup("codex_fails_after_its_answer", vec![ask(1, "x"), began("t1"), completed("a", "agentMessage"), ended("t1", "failed"), ask(2, "y"), ended("t2", "completed")]);
    after_setup("codex_exits_while_it_answers", vec![ask(1, "x"), note("a", "On"), json!("exits")]);

    add("codex_exits_early", codex(), vec![json!("exits"), ask(1, "x")]);
    add("codex_leaves_during_the_setup", codex(), vec![codex_answers()[0].clone(), ask(1, "x"), json!("leaves")]);
    add("codex_is_asked_and_stopped_during_the_setup", codex(), [vec![ask(1, "x"), json!("stop"), ask(2, "y")], codex_setup(), vec![ended("t1", "completed")]].concat());
    add("codex_is_not_there", json!({"command": "/missing/codex"}), vec![ask(1, "x")]);
    add("codex_with_own_arguments", json!({"args": ["--one", "two three"], "env": {"FLARE_TEST": "a b"}, "enabled_mcp_servers": ["github"], "enabled_codex_features": ["apps"]}), codex_setup());
    for (name, model) in [("family", "luna"), ("name", "x-9-big"), ("hidden", "old-sol"), ("part", "x-9-bi"), ("empty", " "), ("spaces", " x-8-sol ")] {
        add(&format!("codex_with_a_model_by_{name}"), json!({"flare_model": model}), [codex_setup(), vec![ask(1, "x")]].concat());
    }
    let one = |at: usize| json!({"answers": {"data": [models()[at].clone()]}});
    for (name, answer) in [("no", json!({"answers": {"data": []}})), ("the_default", one(1)), ("no_fitting", one(0)), ("no_list_of", json!({"answers": {}}))] {
        add(&format!("codex_offers_{name}_model"), codex(), with_answer(3, answer));
    }
    let needs = |features: Value| json!({"answers": {"requirements": {"allowManagedHooksOnly": true, "featureRequirements": features}}});
    for (name, features) in [("nothing", Value::Null), ("hooks", json!({"hooks": true})), ("codex_hooks", json!({"codex_hooks": true})), ("no_hooks", json!({"hooks": false, "apps": false})), ("apps", json!({"apps": true})), ("nonsense", json!([]))] {
        add(&format!("codex_has_to_run_with_{name}"), codex(), with_answer(2, needs(features)));
    }
    for (at, name) in ["greeting", "config", "requirements", "models", "thread"].into_iter().enumerate() {
        let steps = codex_setup()[..at].to_vec();
        add(&format!("codex_refuses_its_{name}"), codex(), [steps.clone(), vec![json!({"refuses": {"message": format!("no {name}")}})]].concat());
        add(&format!("codex_refuses_its_{name}_without_words"), codex(), [steps, vec![json!({"refuses": {}})]].concat());
    }
    add("codex_has_no_servers", codex(), with_answer(1, json!({"answers": {"config": {}}})));
    add("codex_opens_no_thread", codex(), with_answer(4, json!({"answers": {"model": "m"}})));
    add("codex_does_not_name_the_model", codex(), with_answer(4, json!({"answers": {"thread": {"id": "t"}}})));
    add("codex_says_no_json_during_the_setup", codex(), vec![says(json!({"method": "hello"})), json!({"line": "no JSON"})]);
}

fn random_codex(random: &mut Random) -> Vec<Value> {
    let (mut steps, mut turn) = (Vec::new(), 0);
    for _ in 0..16 {
        let item = ["a", "b"][random.below(2)];
        let name = format!("t{}", random.below(3) + 1);
        steps.push(match random.below(9) {
            0 | 1 => {
                turn += 1;
                ask(turn, "x")
            }
            2 => json!("stop"),
            3 => began(&name),
            4 | 5 => note(item, "a"),
            6 => completed(item, "agentMessage"),
            _ => ended(&name, ["completed", "interrupted"][random.below(2)]),
        });
    }
    steps
}
