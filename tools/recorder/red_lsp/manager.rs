//! Asks red which features it finds in a server's answer. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/lsp/manager/recorder.rs`.
use serde_json::{json, Map, Value};

use super::*;
use crate::lsp::{TextDocumentSyncCapability, TextDocumentSyncKind};

const METHODS: [&str; 28] = [
    "textDocument/completion", "completionItem/resolve", "textDocument/hover", "textDocument/signatureHelp", "textDocument/definition",
    "textDocument/typeDefinition", "textDocument/implementation", "textDocument/declaration", "textDocument/references",
    "textDocument/documentHighlight", "textDocument/documentSymbol", "workspace/symbol", "textDocument/codeAction", "textDocument/formatting",
    "textDocument/rangeFormatting", "textDocument/rename", "textDocument/prepareRename", "textDocument/foldingRange",
    "textDocument/prepareCallHierarchy", "textDocument/semanticTokens/full", "textDocument/inlayHint", "textDocument/diagnostic",
    "textDocument/selectionRange", "textDocument/codeLens", "textDocument/onTypeFormatting", "workspace/executeCommand",
    "textDocument/documentLink", "custom/method",
];

const KEYS: [&str; 30] = [
    "positionEncoding", "textDocumentSync", "selectionRangeProvider", "hoverProvider", "completionProvider", "signatureHelpProvider",
    "definitionProvider", "typeDefinitionProvider", "implementationProvider", "referencesProvider", "documentHighlightProvider",
    "documentSymbolProvider", "workspaceSymbolProvider", "codeActionProvider", "codeLensProvider", "documentFormattingProvider",
    "documentRangeFormattingProvider", "documentOnTypeFormattingProvider", "renameProvider", "foldingRangeProvider", "declarationProvider",
    "executeCommandProvider", "workspace", "callHierarchyProvider", "semanticTokensProvider", "inlayHintProvider", "diagnosticProvider",
    "experimental", "documentLinkProvider", "colorProvider",
];

/// Moves everything the servers wait for: later if `back` is set, because the clock went on while nothing happened.
pub fn postpone(manager: &mut LspManager, by: std::time::Duration, back: bool) {
    manager.clients.values_mut().for_each(|client| super::super::client::recorder::scripted::postpone(client, by, back));
}

pub fn features() -> Vec<Value> {
    let values = [
        json!(null), json!(true), json!(false), json!(0), json!(1), json!(2), json!(3), json!("utf-16"), json!("utf-7"), json!("x"), json!([]), json!({}),
        json!({"workDoneProgress": true}), json!({"workDoneProgress": 1}), json!({"resolveProvider": true}), json!({"resolveProvider": false}),
        json!({"prepareProvider": true}), json!({"prepareProvider": false}), json!({"triggerCharacters": [".", ":"], "retriggerCharacters": [","]}),
        json!({"triggerCharacters": "."}), json!({"commands": ["a"]}), json!({"commands": []}), json!({"firstTriggerCharacter": "}"}),
        json!({"identifier": "x", "interFileDependencies": true, "workspaceDiagnostics": false}), json!({"interFileDependencies": true}),
        json!({"codeActionKinds": ["quickfix", "source.organizeImports", "mine.own"]}), json!({"codeActionKinds": [1]}),
        json!({"legend": {"tokenTypes": ["a"], "tokenModifiers": []}, "full": true}),
        json!({"legend": {"tokenTypes": ["a"], "tokenModifiers": []}, "full": false}),
        json!({"legend": {"tokenTypes": ["a"], "tokenModifiers": []}, "full": {"delta": true}, "range": true}),
        json!({"legend": {"tokenTypes": ["a"], "tokenModifiers": []}}), json!({"full": true}),
        json!({"id": "x", "documentSelector": null}), json!({"workspaceFolders": {"supported": true, "changeNotifications": "id"}}),
        json!({"openClose": true, "change": 2, "save": {"includeText": true}}), json!({"change": 7}), json!({"save": 1}),
    ];
    let mut all = vec![answer(json!({}))];
    for key in KEYS {
        all.extend(values.iter().map(|value| answer(Value::Object(Map::from_iter([(key.to_string(), value.clone())])))));
    }
    all
}

/// Red either refuses the whole answer or finds these features in it.
pub fn answer(capabilities: Value) -> Value {
    let result = json!({"capabilities": capabilities});
    let read = match serde_json::from_value::<crate::lsp::InitializeResult>(result) {
        Ok(read) => read.capabilities,
        Err(error) => return json!({"capabilities": capabilities, "refused": error.to_string()}),
    };
    let methods: Vec<&str> = METHODS.into_iter().filter(|method| supports_method(&read, method)).collect();
    let sync = read.text_document_sync.as_ref();
    let change = match sync.and_then(TextDocumentSyncCapability::change_kind) {
        None => json!(null),
        Some(TextDocumentSyncKind::None) => json!("none"),
        Some(TextDocumentSyncKind::Full) => json!("full"),
        Some(TextDocumentSyncKind::Incremental) => json!("incremental"),
    };
    json!({
        "capabilities": capabilities, "methods": methods, "change": change, "save": sync.and_then(TextDocumentSyncCapability::save_include_text),
        "completion": read.completion_provider.as_ref().and_then(|provider| provider.trigger_characters.clone()),
        "signature": read.signature_help_provider.as_ref().map(|provider| json!([provider.trigger_characters, provider.retrigger_characters])),
    })
}
