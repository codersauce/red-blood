//! Every host call with missing, empty, wrong and extra arguments, made by a real Lua plugin.
//!
//! One line per call. A plugin has one command for each list of arguments, and they run in order in the same plugin.
//! A plugin may only register so many commands, so every `AT_ONCE` lists start a new one.
//! An answer is the error, or the requests that reach the editor. The last request prints what the call returned, and is left out for nil.
use std::collections::HashMap;

use anyhow::Context;
use serde_json::{json, Value};

use super::{printed, samples};
use crate::config::PluginPermissions;
use crate::plugin::host::PluginRequest;
use crate::plugin::Runtime;
use crate::plugin_contract::host_api::{HostCall, HOST_API};

const AT_ONCE: usize = 200;
/// Only 16 programs of a plugin may run at the same time.
const PROGRAMS_AT_ONCE: usize = 10;

pub async fn answers() -> anyhow::Result<Vec<Value>> {
    let mut all = Vec::new();
    for call in &HOST_API.calls {
        all.push(line(call).await?);
    }
    Ok(all)
}

async fn line(call: &HostCall) -> anyhow::Result<Value> {
    let mut cases = Vec::new();
    let at_once = if call.name == "SpawnProcess" { PROGRAMS_AT_ONCE } else { AT_ONCE };
    for arguments in samples::arguments(call).chunks(at_once) {
        cases.extend(asked(call, arguments).await?);
    }
    Ok(json!({"lua": call.lua, "name": call.name, "cases": cases}))
}

async fn asked(call: &HostCall, arguments: &[String]) -> anyhow::Result<Vec<Value>> {
    let mut runtime = Runtime::new_with_permissions(HashMap::from([(
        "cases".to_string(),
        PluginPermissions { process: vec!["true".into(), "no-such-program".into()], inherit_env: Vec::new() },
    )]));
    runtime.load_plugin_at("cases", "cases.lua", &source(call, arguments)).await.with_context(|| call.lua.clone())?;
    while runtime.try_recv_request().is_some() {}
    let mut cases = Vec::new();
    for (index, arguments) in arguments.iter().enumerate() {
        let result = runtime.execute_command(&format!("Case{index}")).await;
        let mut asked: Vec<Value> = std::iter::from_fn(|| runtime.try_recv_request()).map(|request| told(&request)).collect();
        // What a clock or a random number decides. Only the kind of answer can be compared.
        if matches!(call.name.as_str(), "MonotonicTime" | "SetTimeout" | "SpawnProcess") {
            if let (Ok(()), Some(last)) = (&result, asked.last_mut()) {
                *last = json!("the answer differs each time");
            }
        }
        if asked.last() == Some(&json!({"Action": {"Print": "null"}})) {
            asked.pop();
        }
        cases.push(match result {
            Ok(()) => json!([arguments, asked]),
            Err(error) if asked.is_empty() => json!([arguments, {"error": format!("{error:#}")}]),
            Err(error) => json!([arguments, {"error": format!("{error:#}"), "asked": asked}]),
        });
    }
    Ok(cases)
}

/// The port builds the same text from the arguments, so keep both alike.
fn source(call: &HostCall, arguments: &[String]) -> String {
    let mut source = String::from("local red = require(\"red\")\nlocal function f() end\n");
    for (index, arguments) in arguments.iter().enumerate() {
        let arguments = match (call.kind.as_str(), arguments.is_empty()) {
            ("request", true) => "f".to_string(),
            ("request", false) => format!("{arguments}, f"),
            _ => arguments.clone(),
        };
        source.push_str(&format!(
            "red.command({{ name = \"Case{index}\", run = function() red.ui.message(red.json.encode(red.{}({arguments}))) end }})\n",
            call.lua
        ));
    }
    source
}

pub fn told(request: &PluginRequest) -> Value {
    let text = format!("{request:?}").replace(&format!("{:?}", crate::utils::get_workspace_path()), "\"{workspace}\"");
    printed::to_json(&text)
}
