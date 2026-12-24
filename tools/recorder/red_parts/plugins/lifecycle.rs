//! Four Lua plugins that get loaded, reloaded, broken and unloaded in random order, through red's registry.
//!
//! The plugins share command names, listen to the same events, and depend on each other now and then. Each line is one walk.
//! A step is what was done, then the requests that reach the editor, the state of every plugin, and all commands.
//! The files of a step come with it, so the port runs the same text.
use std::{collections::HashMap, fs, path::Path};

use serde_json::{json, Value};

use super::calls::told;
use crate::{
    plugin::{ComposerHandle, PickerHandle, PluginRegistry, RequestId, Runtime},
    plugin_contract::dialogs::{ComposerCallback, PickerCallback},
    recorder::Random,
};

const WALKS: u64 = 120;
const STEPS: usize = 25;
const PLUGINS: [&str; 4] = ["ant", "bee", "cat", "dog"];
const COMMANDS: [&str; 6] = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta"];
/// Lua shortens long names of files in its errors, so the folder's name is short and always the same.
const ROOT: &str = "/private/tmp/red-walk";
const EVENTS: [&str; 3] = ["buffer:changed", "file:saved", "custom"];

pub async fn answers() -> anyhow::Result<Vec<Value>> {
    let mut all = Vec::new();
    for seed in 0..WALKS {
        let root = Path::new(ROOT);
        fs::create_dir(root)?;
        let told = Walk { random: Random(seed * 7919 + 1), root, requests: Vec::new(), pickers: Vec::new(), composers: Vec::new(), version: 0, shown: Value::Null }.run().await;
        fs::remove_dir_all(root)?;
        all.push(serde_json::from_str(&told?.to_string().replace(ROOT, "{root}"))?);
    }
    Ok(all)
}

struct Walk<'a> {
    random: Random,
    root: &'a Path,
    /// What still waits for an answer, and what was answered before, which may be asked again.
    requests: Vec<i64>,
    pickers: Vec<i32>,
    composers: Vec<i32>,
    /// Each text that gets written says its number, so that one can tell which version of a plugin answers.
    version: usize,
    /// The states and commands after the last step. They're only written down when they change.
    shown: Value,
}

impl Walk<'_> {
    async fn run(mut self) -> anyhow::Result<Value> {
        let mut runtime = Runtime::new_with_permissions(HashMap::new());
        let mut registry = PluginRegistry::new();
        let files: Vec<Value> = PLUGINS.iter().map(|name| self.write(name)).collect::<Result<_, _>>()?;
        for name in PLUGINS {
            registry.add(name, &self.root.join(name).join("main.lua").display().to_string());
        }
        registry.initialize(&mut runtime).await?;
        let mut steps = vec![self.seen(json!({"start": files}), &mut runtime, &registry)];
        for _ in 0..STEPS {
            let done = self.step(&mut runtime, &mut registry).await?;
            steps.push(self.seen(done, &mut runtime, &registry));
        }
        registry.deactivate_all(&mut runtime).await.map_or_else(|error| steps.push(json!({"end": error.to_string()})), |()| ());
        steps.push(self.seen(json!("end"), &mut runtime, &registry));
        Ok(json!(steps))
    }

    async fn step(&mut self, runtime: &mut Runtime, registry: &mut PluginRegistry) -> anyhow::Result<Value> {
        Ok(match self.random.below(12) {
            0..=2 => {
                let count = 1 + self.random.below(2);
                let files: Vec<Value> = (0..count).map(|_| { let name = PLUGINS[self.random.below(4)]; self.write(name) }).collect::<Result<_, _>>()?;
                registry.reload(runtime).await?;
                json!({"reload": files})
            }
            3 => {
                registry.reload(runtime).await?;
                json!({"reload": []})
            }
            4..=6 => {
                let name = [COMMANDS[self.random.below(6)], "Alpha x=1", "Nothing", "Beta some words"][[0, 0, 0, 1, 2, 3][self.random.below(6)]];
                registry.execute(runtime, name).await?;
                json!({"command": name})
            }
            7 | 8 => {
                let event = EVENTS[self.random.below(3)];
                let payload = json!({"n": self.random.below(9)});
                if self.random.below(4) == 0 {
                    let plugin = PLUGINS[self.random.below(4)];
                    registry.notify_plugin(runtime, plugin, event, payload.clone()).await?;
                    json!({"event": event, "payload": payload, "only": plugin})
                } else {
                    registry.notify(runtime, event, payload.clone()).await?;
                    json!({"event": event, "payload": payload})
                }
            }
            9 if !self.requests.is_empty() => {
                let id = self.recent(&self.requests.clone());
                let payload = [json!({"value": 1}), json!({"ok": false, "error": "no"}), json!(null)][self.random.below(3)].clone();
                let taken = registry.resolve_request(runtime, RequestId::from_raw(id), payload.clone()).await?;
                json!({"answer": id, "payload": payload, "taken": taken})
            }
            10 if !self.pickers.is_empty() => {
                let id = self.recent(&self.pickers.clone());
                let event = if self.random.below(2) == 0 { PickerCallback::Cancelled } else { PickerCallback::Query("q".into()) };
                let name = if matches!(event, PickerCallback::Cancelled) { "cancelled" } else { "query" };
                let taken = registry.notify_picker(runtime, PickerHandle::from_raw(id), event).await?;
                json!({"picker": id, "event": name, "taken": taken})
            }
            11 if !self.composers.is_empty() => {
                let id = self.recent(&self.composers.clone());
                let taken = registry.notify_composer(runtime, ComposerHandle::from_raw(id), ComposerCallback::Submitted("s".into())).await?;
                json!({"composer": id, "taken": taken})
            }
            _ => {
                // Timers of 0 ms are due at once, and the ones of an hour never are.
                let asked: Vec<Value> = runtime.poll_timer_callbacks().iter().map(told).map(hidden).collect();
                json!({"timers": asked})
            }
        })
    }

    fn seen(&mut self, done: Value, runtime: &mut Runtime, registry: &PluginRegistry) -> Value {
        let mut asked: Vec<Value> = std::iter::from_fn(|| runtime.try_recv_request()).map(|request| told(&request)).collect();
        // Red closes the dialogs of a plugin, and lists those of a broken one, in no fixed order.
        for name in ["ClosePicker", "CloseComposer"] {
            for closed in asked.chunk_by_mut(|a, b| a.get(name).is_some() && b.get(name).is_some()) {
                closed.sort_by_key(|request| request.get(name).map(Value::to_string));
            }
        }
        for request in &mut asked {
            for name in ["pickers", "composers"] {
                if let Some(Value::Array(open)) = request.pointer_mut(&format!("/PluginQuarantined/{name}")) {
                    open.sort_by_key(Value::as_i64);
                }
            }
        }
        for request in &asked {
            self.remember(request);
        }
        let states: Vec<Value> = registry.status_rows().iter().map(|row| json!([row.name, row.state.label(), format!("{:?}", row.status)])).collect();
        let commands: Vec<Value> = registry.registered_commands(runtime).iter().map(|command| json!([command.name, command.plugin])).collect();
        let mut step = json!({"do": done, "asked": asked.into_iter().map(hidden).collect::<Vec<_>>()});
        let shown = json!([states, commands]);
        if shown != self.shown {
            step["states"] = shown[0].clone();
            step["commands"] = shown[1].clone();
            self.shown = shown;
        }
        step
    }

    /// Mostly the newest one, and sometimes one that was answered long ago.
    fn recent<T: Copy>(&mut self, all: &[T]) -> T {
        let back = if self.random.below(4) == 0 { all.len() } else { all.len().min(2) };
        all[all.len() - 1 - self.random.below(back)]
    }

    fn remember(&mut self, request: &Value) {
        let Some((name, held)) = request.as_object().and_then(|request| request.iter().next()) else { return };
        if let Some(id) = held.get("request_id").and_then(Value::as_i64) {
            self.requests.push(id);
        }
        // A dialog's handle comes second.
        let handle = held.get(1).or_else(|| held.get("handle")).or_else(|| held.get("id")).and_then(Value::as_i64).map(|id| id as i32);
        match (name.as_str(), handle) {
            ("OpenCallbackPicker", Some(id)) => self.pickers.push(id),
            ("OpenCallbackComposer", Some(id)) => self.composers.push(id),
            _ => {}
        }
    }

    /// Writes a new version of a plugin, which may be broken in several ways.
    fn write(&mut self, name: &str) -> anyhow::Result<Value> {
        self.version += 1;
        let folder = self.root.join(name);
        fs::create_dir_all(&folder)?;
        let source = self.source(name);
        fs::write(folder.join("main.lua"), &source)?;
        let metadata = match self.random.below(12) {
            0 | 1 => {
                let other = PLUGINS[self.random.below(4)];
                Some(json!({"name": name, "version": "1.2.0", "dependencies": {other: (["^1.0", "*", "*", "^0.1", "x", "*"][self.random.below(6)])}}).to_string())
            }
            2 | 3 => Some(json!({"name": name, "activation_events": [(["onCommand:Alpha", "onCommand:Beta", "onEvent:custom", "file:saved"][self.random.below(4)])]}).to_string()),
            4 => Some(["{", "{}", r#"{"name": 1}"#, r#"{"name": "x", "red_api_version": "^99"}"#][self.random.below(4)].to_string()),
            _ => None,
        };
        match &metadata {
            Some(text) => fs::write(folder.join("package.json"), text)?,
            None => { let _ = fs::remove_file(folder.join("package.json")); }
        }
        Ok(json!({"name": name, "main.lua": source, "package.json": metadata}))
    }

    fn source(&mut self, name: &str) -> String {
        let tag = format!("{name} {}", self.version);
        let mut text = String::from("local red = require(\"red\")\n");
        let (first, count) = (self.random.below(6), self.random.below(3));
        for place in first..first + count {
            let command = if self.random.below(60) == 0 { "not a name" } else { COMMANDS[place % 6] };
            text += &format!("red.command({{ name = \"{command}\", run = function() {} end }})\n", self.body(&format!("{tag} {command}")));
        }
        for _ in 0..self.random.below(4) {
            let event = EVENTS[self.random.below(3)];
            text += &format!("red.on(\"{event}\", function(_, event) red.ui.message(tostring(event and event.n)) {} end)\n", self.body(&format!("{tag} {event}")));
        }
        if self.random.below(4) == 0 {
            text += &format!("red.configure(\"theme\", function(_, value) {} end)\n", self.body(&format!("{tag} theme")));
        }
        for hook in ["activate", "deactivate", "state_export", "state_import", "before_exit"] {
            if self.random.below(3) == 0 {
                let body = self.body(&format!("{tag} {hook}"));
                let result = if hook == "state_export" { format!("return {{ from = \"{tag}\" }}") } else { String::new() };
                let told = if hook == "state_import" { "red.ui.message(red.json.encode(state))" } else { "" };
                text += &format!("red.lifecycle(\"{hook}\", function(_, state) {told} {body} {result} end)\n");
            }
        }
        match self.random.below(24) {
            0 => text += "error(\"broken while loading\")\n",
            1 => text += "this is not Lua\n",
            2 => text += "red.ui.message(\"too early\")\n",
            _ => {}
        }
        text
    }

    fn body(&mut self, tag: &str) -> String {
        let mut text = format!("red.ui.message(\"{tag}\")");
        for _ in 0..self.random.below(3) {
            text += &match self.random.below(42) % 15 {
                0 => format!(" red.ui.create_text_panel(\"{tag}\", {{}})"),
                1 => " red.ui.create_panel(\"shared\", {})".to_string(),
                2 => " red.ui.create_overlay(\"shared\", { align = \"top\", x_padding = 0, y_padding = 0, relative = \"editor\" })".to_string(),
                3 => format!(" red.ui.set_decorations(\"{tag}\", red.array())"),
                4 => format!(" red.time.set_timeout(0) red.time.set_timeout(3600000) red.ui.message(\"{tag} timer\")"),
                5 => format!(" red.editor.info(function(_, info) red.ui.message(\"{tag} \" .. red.json.encode(info)) end)"),
                6 => format!(" local value, problem = red.config.read(\"k\") red.ui.message(\"{tag} \" .. red.json.encode({{ value, problem }}))"),
                7 => format!(" red.ui.open_picker(\"{tag}\", {{ {{ id = \"a\", label = \"A\" }} }}, {{}}, {{ query = function(_, q) red.ui.message(\"{tag} \" .. tostring(q)) end, cancelled = function() red.ui.message(\"{tag} cancelled\") end }})"),
                8 => format!(" red.ui.open_composer(\"{tag}\", \"\", red.array(), {{ submitted = function(_, text) red.ui.message(\"{tag} \" .. tostring(text)) end }})"),
                9 => format!(" red.on(\"custom\", function() red.ui.message(\"{tag} late\") end)"),
                10 if self.random.below(3) == 0 => " error(\"broken\")".to_string(),
                11 => " red.state.count = (red.state.count or 0) + 1 red.ui.message(tostring(red.state.count))".to_string(),
                12 if !tag.ends_with("activate") => format!(" local picked = red.ui.pick({{ \"x\", \"y\" }}, {{ title = \"{tag}\" }}) red.ui.message(tostring(picked))"),
                13 => " red.ui.close_panel(\"shared\")".to_string(),
                _ => String::new(),
            };
        }
        text
    }
}

/// A timer's name is a random number.
fn hidden(request: Value) -> Value {
    let text = request.to_string();
    if text.contains("Timeout") || text.contains("timer") && text.contains("timer_id") {
        json!("about a timer")
    } else {
        request
    }
}
