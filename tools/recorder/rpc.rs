//! Writes down how red reads what a JSON-RPC plugin asks it to do, for `red/plugin/fixtures/rpc.jsonl`. Part of
//! `tools/recorder`, not of red. `setup` puts it at `src/editor/recorder/rpc.rs`.
//!
//! Every line is one request to an editor of its own: what red read from the parameters, if it could, and what it answered.
//! A long text is written as `{"$repeat": ["x", 1000]}` and a long list as `{"$copies": [item, 1000]}`.
//! `$current` and `$other` stand for the IDs of the two open documents.
use serde::de::DeserializeOwned;
use serde_json::{json, Map, Value};

use super::super::*;
use crate::recorder::plugins::told;
use plugin::rpc::*;

const OWNER: &str = "tool";
/// Values that rarely fit where they're put.
fn odd_values() -> Vec<Value> {
    vec![json!(null), json!(true), json!(-1), json!(7), json!(1.5), json!(""), json!("text"), json!([]), json!(["a"]), json!({}), json!({"a": 1})]
}

pub async fn answers() -> anyhow::Result<Vec<Value>> {
    let mut all = Vec::new();
    for (method, params) in requests() {
        all.push(ask(OWNER, method, params).await?);
    }
    for method in [STORAGE_GET_METHOD, STORAGE_SET_METHOD, STORAGE_DELETE_METHOD, CONFIG_GET_METHOD] {
        for params in [json!({"key": "a", "value": 1}), json!({"key": "a"}), json!({"key": 1}), json!({}), json!(null)] {
            all.push(ask("a:b", method, params).await?);
        }
    }
    all.push(ask(OWNER, "red/Nothing", json!({})).await?);
    Ok(all)
}

async fn ask(owner: &str, method: &str, params: Value) -> anyhow::Result<Value> {
    let config = Config::default();
    let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
    let buffers = vec![Buffer::new(Some("one.txt".into()), "one\ntwo\n".into()), Buffer::new(Some("two.txt".into()), "2\n".into())];
    let mut editor = Editor::with_size(lsp, 80, 24, config, Theme::default(), buffers)?;
    editor.test_disable_terminal_output();
    let ids: Vec<u64> = editor.buffer_manager.iter().map(|buffer| buffer.id().as_u64()).collect();
    let mut buffer = RenderBuffer::new(80, 24, &Style::default());
    let mut runtime = Runtime::new();
    let sent = filled(&params, &ids);
    let read = read(method, &sent).map(|read| named(read, &ids));
    let answer = editor.rpc_host_request(&mut buffer, &mut runtime, owner, method, &sent).await;
    let mut row = json!({"method": method, "params": params});
    if owner != OWNER {
        row["owner"] = json!(owner);
    }
    if let Some(read) = read {
        row["read"] = short(read);
    }
    match answer {
        // Later IDs depend on how many documents this program has opened.
        Ok(value) if method == DOCUMENT_CREATE_METHOD => anyhow::ensure!(value["document_id"].is_string()),
        Ok(mut value) => {
            if let Some(id) = value.get_mut("transaction_id") {
                *id = json!("$transaction"); // a random UUID
            }
            row["result"] = named(value, &ids);
        }
        Err(error) => row["error"] = json!([error.code, error.message]),
    }
    Ok(row)
}

/// Puts the real texts, lists and IDs in place of their short forms.
fn filled(value: &Value, ids: &[u64]) -> Value {
    match value {
        Value::String(text) if text == "$current" => json!(ids[0].to_string()),
        Value::String(text) if text == "$other" => json!(ids[1].to_string()),
        Value::Array(items) => items.iter().map(|item| filled(item, ids)).collect(),
        Value::Object(fields) => {
            if let Some(Value::Array(parts)) = fields.get("$repeat") {
                return json!(parts[0].as_str().unwrap().repeat(parts[1].as_u64().unwrap() as usize));
            }
            if let Some(Value::Array(parts)) = fields.get("$copies") {
                return Value::Array(vec![parts[0].clone(); parts[1].as_u64().unwrap() as usize]);
            }
            Value::Object(fields.iter().map(|(name, value)| (name.clone(), filled(value, ids))).collect())
        }
        _ => value.clone(),
    }
}

fn named(value: Value, ids: &[u64]) -> Value {
    match value {
        Value::String(text) if text == ids[0].to_string() => json!("$current"),
        Value::String(text) if text == ids[1].to_string() => json!("$other"),
        Value::Array(items) => items.into_iter().map(|item| named(item, ids)).collect(),
        Value::Object(fields) => Value::Object(fields.into_iter().map(|(name, value)| (name, named(value, ids))).collect()),
        _ => value,
    }
}

/// Only the lengths of long texts and lists.
fn short(value: Value) -> Value {
    match value {
        Value::String(text) if text.len() > 2000 => json!({"$bytes": text.len()}),
        Value::Array(items) if items.len() > 100 => json!({"$items": items.len()}),
        Value::Array(items) => items.into_iter().map(short).collect(),
        Value::Object(fields) => Value::Object(fields.into_iter().map(|(name, value)| (name, short(value))).collect()),
        _ => value,
    }
}

/// The parameters as red has them after reading, before it checks their contents.
fn read(method: &str, params: &Value) -> Option<Value> {
    fn of<T: DeserializeOwned>(params: &Value) -> Option<T> {
        serde_json::from_value(params.clone()).ok()
    }
    Some(match method {
        DOCUMENT_CREATE_METHOD => {
            let p: RpcDocumentCreateParams = of(params)?;
            json!({"text": p.text, "syntax": p.syntax})
        }
        DOCUMENT_SHOW_METHOD => {
            let p: RpcDocumentShowParams = of(params)?;
            json!({"document_id": p.document_id, "target": told(&p.target)})
        }
        DOCUMENT_WATCH_METHOD | DOCUMENT_UNWATCH_METHOD => json!({"document_id": of::<RpcDocumentWatchParams>(params)?.document_id}),
        DOCUMENT_SNAPSHOT_METHOD => {
            let p: RpcDocumentSnapshotParams = of(params)?;
            json!({"path": p.path, "document_id": p.document_id, "include_document_id": p.include_document_id, "include_selection": p.include_selection})
        }
        DOCUMENT_APPLY_METHOD => {
            let p: RpcDocumentApplyParams = of(params)?;
            json!({"path": p.path, "document_id": p.document_id, "allow_inactive": p.allow_inactive, "expected_revision": p.expected_revision, "label": p.label, "edits": told(&p.edits)})
        }
        DOCUMENT_UNDO_METHOD => {
            let p: RpcDocumentUndoParams = of(params)?;
            json!({"path": p.path, "document_id": p.document_id, "allow_inactive": p.allow_inactive, "transaction_id": p.transaction_id})
        }
        STORAGE_GET_METHOD | STORAGE_DELETE_METHOD => json!({"key": of::<RpcStorageKeyParams>(params)?.key}),
        STORAGE_SET_METHOD => {
            let p: RpcStorageSetParams = of(params)?;
            json!({"key": p.key, "value": p.value})
        }
        TEXT_PANEL_CREATE_METHOD => {
            let p: RpcTextPanelCreateParams = of(params)?;
            json!({"id": p.id, "side": told(&p.side), "width": p.width, "title": p.title, "actions": told(&p.actions)})
        }
        TEXT_PANEL_SET_ACTIONS_METHOD => {
            let p: RpcTextPanelSetActionsParams = of(params)?;
            json!({"id": p.id, "actions": told(&p.actions)})
        }
        TEXT_PANEL_SET_CONTENT_METHOD => {
            let p: RpcTextPanelSetContentParams = of(params)?;
            json!({"id": p.id, "blocks": told(&p.blocks)})
        }
        TEXT_PANEL_FOCUS_METHOD | TEXT_PANEL_DISPOSE_METHOD => json!({"id": of::<RpcTextPanelParams>(params)?.id}),
        CLIPBOARD_WRITE_METHOD => json!({"text": of::<RpcClipboardWriteParams>(params)?.text}),
        MESSAGE_SHOW_METHOD => {
            let p: RpcMessageShowParams = of(params)?;
            json!({"message": p.message, "severity": told(&Severity::from(p.severity))})
        }
        ISSUE_PUBLISH_METHOD | ISSUE_RESOLVE_METHOD => {
            let p: RpcIssueParams = of(params)?;
            json!({"key": p.key, "message": p.message, "remedy": p.remedy})
        }
        STATUSLINE_SET_METHOD => {
            let p: RpcStatuslineSetParams = of(params)?;
            json!({"text": p.text, "side": told(&p.side)})
        }
        PICKER_OPEN_METHOD => {
            let p: RpcPickerOpenParams = of(params)?;
            let items: Vec<PickerItem> = p.items.into_iter().map(Into::into).collect();
            json!({"id": p.id, "title": p.title, "items": told(&items)})
        }
        _ => json!(of::<RpcEmptyParams>(params).map(|_| json!({}))?),
    })
}

/// For each method: something red accepts, then the same with one thing changed.
fn requests() -> Vec<(&'static str, Value)> {
    let edit = json!({"range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 3}}, "text": "ONE", "expected_text": "one"});
    let action = json!({"id": "go", "key": "Alt-g", "label": "Go", "group": "Turn", "description": "Goes on", "compact_label": "g", "priority": "secondary", "enabled": false, "show_in_header": false});
    let block = json!({"id": "b", "kind": "user", "format": "code", "language": "rust", "text": "fn a() {}"});
    let item = json!({"id": "a", "label": "A", "detail": "more", "data": {"n": [1, null]}});
    let accepted: Vec<(&str, Value)> = vec![
        (DOCUMENT_CREATE_METHOD, json!({"text": "{}\n", "syntax": "json"})),
        (DOCUMENT_SHOW_METHOD, json!({"document_id": "$other", "target": "vertical"})),
        (DOCUMENT_WATCH_METHOD, json!({"document_id": "$current"})),
        (DOCUMENT_UNWATCH_METHOD, json!({"document_id": "$current"})),
        (DOCUMENT_SNAPSHOT_METHOD, json!({"path": "two.txt", "document_id": "$other", "include_document_id": true, "include_selection": true})),
        (DOCUMENT_APPLY_METHOD, json!({"path": "one.txt", "document_id": "$current", "allow_inactive": true, "expected_revision": "0", "label": "tidy", "edits": [edit]})),
        (DOCUMENT_UNDO_METHOD, json!({"path": "one.txt", "document_id": "$current", "allow_inactive": true, "transaction_id": "1"})),
        (CONFIG_GET_METHOD, json!({})),
        (STORAGE_GET_METHOD, json!({"key": "last"})),
        (STORAGE_SET_METHOD, json!({"key": "last", "value": {"n": [1, 2.5, null]}})),
        (STORAGE_DELETE_METHOD, json!({"key": "last"})),
        (TEXT_PANEL_CREATE_METHOD, json!({"id": "log", "side": "bottom", "width": 12, "title": "Log", "actions": [action]})),
        (TEXT_PANEL_SET_ACTIONS_METHOD, json!({"id": "log", "actions": [action]})),
        (TEXT_PANEL_SET_CONTENT_METHOD, json!({"id": "log", "blocks": [block]})),
        (TEXT_PANEL_FOCUS_METHOD, json!({"id": "log"})),
        (TEXT_PANEL_DISPOSE_METHOD, json!({"id": "log"})),
        (MESSAGE_SHOW_METHOD, json!({"message": "Hello", "severity": "warning"})),
        (ISSUE_PUBLISH_METHOD, json!({"key": "k", "message": "It broke", "remedy": "Fix it"})),
        (ISSUE_RESOLVE_METHOD, json!({"key": "k", "message": "", "remedy": ""})),
        (STATUSLINE_SET_METHOD, json!({"text": "ok", "side": "left"})),
        (STATUSLINE_CLEAR_METHOD, json!({})),
        (PICKER_OPEN_METHOD, json!({"id": "p", "title": "Pick", "items": [item]})),
    ];
    let mut all = Vec::new();
    for (method, params) in accepted {
        all.push((method, params.clone()));
        all.extend(odd_values().into_iter().map(|odd| (method, odd)));
        // serde also takes the fields in order, without their names.
        let fields: Vec<Value> = in_order(method).iter().map(|name| params[*name].clone()).collect();
        for length in 0..=fields.len() {
            all.push((method, Value::Array(fields[..length].to_vec())));
        }
        all.push((method, Value::Array([fields, vec![json!(1)]].concat())));
        all.extend(changed(&params).into_iter().map(|params| (method, params)));
        for name in ["id", "key", "text", "message", "remedy", "syntax", "document_id", "expected_revision", "transaction_id"] {
            if params.get(name).is_some() {
                all.extend(texts(name).into_iter().map(|text| (method, with(&params, name, text))));
            }
        }
        if params.get("actions").is_some() {
            for name in ["id", "key", "label", "group", "description", "compact_label"] {
                all.extend(action_texts(name).into_iter().map(|text| (method, with(&params, "actions", json!([with(&action, name, text)])))));
            }
            let named = |id: String, key: &str, enabled: bool| json!({"id": id, "key": key, "label": "Go", "enabled": enabled});
            for (first, second) in [(true, true), (true, false), (false, true), (false, false)] {
                all.push((method, with(&params, "actions", json!([named("a".into(), "Alt-g", first), named("b".into(), "Alt-g", second)]))));
            }
            all.push((method, with(&params, "actions", json!([named("a".into(), "Alt-g", true), named("a".into(), "Alt-h", true)]))));
            all.push((method, with(&params, "actions", (0..16).map(|n| named(format!("a{n}"), "", true)).collect())));
            for count in [16, 17] {
                all.push((method, with(&params, "actions", json!({"$copies": [{"id": "go", "label": "Go"}, count]}))));
            }
        }
    }
    for count in [4096, 4097] {
        all.push((PICKER_OPEN_METHOD, json!({"id": "p", "items": {"$copies": [{"id": "a", "label": "A"}, count]}})));
    }
    for length in [1024 * 1024, 1024 * 1024 + 1] {
        all.push((DOCUMENT_CREATE_METHOD, json!({"text": {"$repeat": ["x", length]}})));
        all.push((STORAGE_SET_METHOD, json!({"key": "a", "value": {"$repeat": ["x", length - 2]}})));
    }
    all.push((CLIPBOARD_WRITE_METHOD, json!({"text": {"$repeat": ["x", 1024 * 1024 + 1]}})));
    all.extend(odd_values().into_iter().filter(|odd| !odd.is_object()).map(|odd| (CLIPBOARD_WRITE_METHOD, json!({"text": odd}))).filter(|(_, params)| !params["text"].is_string()));
    all.push((CLIPBOARD_WRITE_METHOD, json!({})));
    for (path, id) in [("one.txt", "$other"), ("none.txt", "$current"), ("two.txt", "$other")] {
        all.push((DOCUMENT_SNAPSHOT_METHOD, json!({"path": path, "document_id": id})));
        all.push((DOCUMENT_APPLY_METHOD, json!({"path": path, "document_id": id, "expected_revision": "0", "edits": []})));
        all.push((DOCUMENT_UNDO_METHOD, json!({"path": path, "document_id": id, "transaction_id": "1"})));
    }
    all
}

/// The order in which red declares the fields.
fn in_order(method: &str) -> &'static [&'static str] {
    match method {
        DOCUMENT_CREATE_METHOD => &["text", "syntax"],
        DOCUMENT_SHOW_METHOD => &["document_id", "target"],
        DOCUMENT_WATCH_METHOD | DOCUMENT_UNWATCH_METHOD => &["document_id"],
        DOCUMENT_SNAPSHOT_METHOD => &["path", "document_id", "include_document_id", "include_selection"],
        DOCUMENT_APPLY_METHOD => &["path", "document_id", "allow_inactive", "expected_revision", "label", "edits"],
        DOCUMENT_UNDO_METHOD => &["path", "document_id", "allow_inactive", "transaction_id"],
        STORAGE_GET_METHOD | STORAGE_DELETE_METHOD => &["key"],
        STORAGE_SET_METHOD => &["key", "value"],
        TEXT_PANEL_CREATE_METHOD => &["id", "side", "width", "title", "actions"],
        TEXT_PANEL_SET_ACTIONS_METHOD => &["id", "actions"],
        TEXT_PANEL_SET_CONTENT_METHOD => &["id", "blocks"],
        TEXT_PANEL_FOCUS_METHOD | TEXT_PANEL_DISPOSE_METHOD => &["id"],
        MESSAGE_SHOW_METHOD => &["message", "severity"],
        ISSUE_PUBLISH_METHOD | ISSUE_RESOLVE_METHOD => &["key", "message", "remedy"],
        STATUSLINE_SET_METHOD => &["text", "side"],
        PICKER_OPEN_METHOD => &["id", "title", "items"],
        _ => &[],
    }
}

fn with(params: &Value, name: &str, value: Value) -> Value {
    let mut params = params.clone();
    params[name] = value;
    params
}

/// The value with one field missing, added or replaced, at every depth.
fn changed(value: &Value) -> Vec<Value> {
    match value {
        Value::Object(fields) => {
            let mut all = vec![with(value, "extra", json!(1))];
            for (name, field) in fields {
                let mut fewer: Map<String, Value> = fields.clone();
                fewer.remove(name);
                all.push(Value::Object(fewer));
                all.extend(odd_values().into_iter().chain(changed(field)).map(|changed| with(value, name, changed)));
            }
            all
        }
        Value::Array(items) if items.len() == 1 => changed(&items[0]).into_iter().map(|item| json!([item])).collect(),
        _ => Vec::new(),
    }
}

/// Texts around the limits of 64 to 1,024 bytes, and characters that aren't allowed everywhere.
fn texts(name: &str) -> Vec<Value> {
    let mut all: Vec<Value> = [" ", "\t", "\u{a0}", "a:b", "a\nb", "a\u{7f}b", "a\u{85}b", "a\u{200b}b", "é", "0", "-1", "+1", "007", " 1", "1.0", "18446744073709551615", "18446744073709551616", "$other", "999999"].map(|text| json!(text)).to_vec();
    let limits: &[usize] = if matches!(name, "message" | "remedy") { &[1024] } else { &[128] };
    for limit in limits {
        all.push(json!({"$repeat": ["x", limit]}));
        all.push(json!({"$repeat": ["x", limit + 1]}));
        all.push(json!({"$repeat": ["é", limit / 2]}));
        all.push(json!({"$repeat": ["é", limit / 2 + 1]}));
        all.push(json!({"$repeat": [" ", limit + 1]}));
    }
    all
}

fn action_texts(name: &str) -> Vec<Value> {
    let limit = match name { "id" | "key" | "compact_label" => 64, "label" | "group" => 128, _ => 512 };
    let mut all = vec![json!(" "), json!("a\nb"), json!({"$repeat": ["x", limit]}), json!({"$repeat": ["x", limit + 1]}), json!({"$repeat": ["é", limit / 2 + 1]})];
    if name == "key" {
        all.extend(["a", "A", "Enter", "ctrl-enter", "Ctrl-Enter", "Ctrl+x", "Ctrl-x", "alt-x", "Alt-Ctrl-x", "Shift-Tab", "Shift-BackTab", "F5", "F13", "Space", "Ctrl-", "Ctrl-Ctrl-x", "é", "ab", "<C-x>", "Esc", "?", "-", "Alt--"].map(|text| json!(text)));
    }
    all
}
