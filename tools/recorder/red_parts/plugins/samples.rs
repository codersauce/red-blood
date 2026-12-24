//! Arguments for each host call, as Lua text: good ones, every way to leave one out, and wrong ones in every place.
use serde_json::{json, Value};

use crate::plugin_contract::host_api::{signature_parameters, HostCall};

/// Stands for a Lua function in a JSON sample.
const FUNCTION: &str = "@function";

pub fn arguments(call: &HostCall) -> Vec<String> {
    let parameters = signature_parameters(&call.signature);
    let parameters: Vec<_> = parameters.iter().filter(|(name, _, _)| *name != "callback").collect();
    let good: Vec<Vec<Value>> = parameters.iter().map(|(name, kind, _)| good(&call.name, name, kind)).collect();
    let first: Vec<String> = good.iter().map(|samples| lua(&samples[0])).collect();
    let mut all: Vec<String> = (0..=first.len()).map(|count| first[..count].join(", ")).collect();
    all.push([&first[..], &["\"extra\"".to_string()]].concat().join(", "));
    let with = |place: usize, text: String| {
        let mut arguments = first.clone();
        arguments[place] = text;
        arguments.join(", ")
    };
    for (place, samples) in good.iter().enumerate() {
        all.extend(samples[1..].iter().map(|sample| with(place, lua(sample))));
        all.extend(ODD.iter().map(|text| with(place, text.to_string())));
        for sample in samples.iter().take(3).filter(|sample| sample.is_object() || sample.is_array()) {
            all.extend(changed(sample).iter().map(|sample| with(place, lua(sample))));
        }
    }
    let mut seen = std::collections::HashSet::new();
    all.retain(|arguments| seen.insert(arguments.clone()));
    all
}

/// Tried in every place, whatever belongs there.
const ODD: &[&str] = &[
    "nil", "red.json.null", "true", "false", "0", "7", "-1", "1.5", "2.0", "-0.5", "3000000000", "9007199254740993", "1e300", "\"\"", "\"text\"", "\"7\"",
    "\" 7\"", "\"+7\"", "\"-7\"", "\"1.5\"", "\"é 世界\"", "\"a\\nb\"", "{}", "red.array()", "{ 1, 2 }", "{ \"x\", \"y\" }", "{ a = 1 }",
    "{ a = { b = red.json.null } }", "f", "{ f }", "{ 1, x = 2 }", "0 / 0", "\"\\xff\"",
];

fn wrong() -> [Value; 12] {
    [
        json!(null), json!(true), json!(7), json!(-1), json!(1.5), json!(2.0), json!(5_000_000_000_u64), json!("text"), json!([]), json!(["x"]),
        json!({}), json!({"left": null}),
    ]
}

/// The sample with one thing changed: a field missing, another kind of value, or a field that nobody knows.
fn changed(sample: &Value) -> Vec<Value> {
    let mut all = Vec::new();
    match sample {
        Value::Object(fields) => {
            for (name, value) in fields {
                let mut without = fields.clone();
                without.remove(name);
                all.push(Value::Object(without));
                for other in wrong().into_iter().chain(changed(value)) {
                    let mut with = fields.clone();
                    with.insert(name.clone(), other);
                    all.push(Value::Object(with));
                }
            }
            let mut more = fields.clone();
            more.insert("unknown_field".into(), json!(1));
            all.push(Value::Object(more));
        }
        Value::Array(items) => {
            for (place, item) in items.iter().enumerate() {
                for other in wrong().into_iter().chain(changed(item)) {
                    let mut with = items.clone();
                    with[place] = other;
                    all.push(Value::Array(with));
                }
            }
        }
        _ => {}
    }
    all
}

pub fn lua(value: &Value) -> String {
    match value {
        Value::Null => "red.json.null".into(),
        Value::String(text) if text == FUNCTION => "f".into(),
        Value::String(text) => format!("{text:?}"),
        Value::Array(items) if items.is_empty() => "red.array()".into(),
        Value::Array(items) => format!("{{ {} }}", items.iter().map(lua).collect::<Vec<_>>().join(", ")),
        Value::Object(fields) if fields.is_empty() => "{}".into(),
        Value::Object(fields) => {
            let fields: Vec<String> = fields.iter().map(|(name, value)| format!("[{name:?}] = {}", lua(value))).collect();
            format!("{{ {} }}", fields.join(", "))
        }
        other => other.to_string(),
    }
}

/// Good values for one parameter. The first one stands in while other parameters get tried.
fn good(call: &str, name: &str, kind: &str) -> Vec<Value> {
    let style = json!({"fg": {"Rgb": {"r": 1, "g": 2, "b": 3}}, "bg": null, "bold": true, "italic": false});
    let spec = json!({"foreground": ["editor.foreground"], "background": [], "bold": true, "italic": null});
    let segment = json!({"text": "main.rs", "style": null, "semantic": null});
    let row = json!({"id": "a", "path": "src/a.rs", "expanded": null, "kind": "file", "segments": [segment], "right_segments": []});
    let position = json!({"line": 1, "character": 2});
    let range = json!({"start": position, "end": {"line": 1, "character": 4}});
    match (call, name) {
        ("AgentListSessions", "scope") => return vec![json!("red"), json!("workspace"), json!("all")],
        ("AgentSetModel", "selection") => return vec![json!({"model": "m", "effort": "high"})],
        ("AgentPromptWithContext", "context") => return vec![json!({"uri": "file:///a", "text": "t"})],
        ("GenerateCommitMessage", "context") => return vec![json!({"branch": "main", "staged_diff": "+a", "recent_commits": "b"})],
        ("SetTextPanelHeaderDetail", "detail") => {
            return vec![json!({"text": "Codex", "secondary": "high", "compact_text": "C", "action": "models", "shortcut": "m"})]
        }
        ("OpenConfirm", "options") => {
            return vec![json!({"accept_label": "Yes", "cancel_label": "No", "destructive": true, "rows": [[{"text": "a", "style": style}]]})]
        }
        ("OpenLocation", "target") => return vec![json!("current"), json!("horizontal"), json!("vertical")],
        ("UpdateOverlay", "rows") => return vec![json!([["line", {"fg": null, "bg": null, "bold": false, "italic": false}]])],
        ("EnterTextPanelContext", "options") => {
            return vec![json!({"key": "k", "query": "q", "tabs": [{"id": "red", "label": "Red", "compact_label": "R"}], "tab": "red", "tab_shortcut": "Tab"})]
        }
        ("SetTextPanelPreview", "preview") => {
            return vec![json!({"session_id": "s", "prompt": "p", "response": "r", "error": "", "loading": true})]
        }
        ("InlayHints", "range") => return vec![range],
        ("EditHistory", "scope") => return vec![json!("workspace")],
        ("OpenReadonlySplit", "preview") => {
            return vec![json!({"key": "k", "name": "n", "text": "a\nb", "line": 1, "syntax": "rust", "side": "left"}), json!({"key": "k", "text": ""})]
        }
        ("OpenScratchBuffer", "commands") => return vec![json!({"submit": "S", "cancel": "C", "syntax": "gitcommit"})],
        ("RestoreEditorState", "snapshot") => return editor_states(),
        ("ResolveThemeStyle", "style") => return vec![spec],
        ("ListRuntimeAssets", "kind") => return vec![json!("themes"), json!("theme"), json!("plugins"), json!("plugin")],
        ("SearchWorkspaceContent", "options") => {
            return vec![json!({"pattern": "a", "regex": false, "hidden": true, "ignored": false, "generation": 3, "preview": false})]
        }
        ("FileOperation", "operation") => return vec![json!({"kind": "create", "path": "a"})],
        ("DocumentApply", "options") => {
            let edit = json!({"range": range, "text": "x", "expected_text": "y"});
            return vec![json!({"path": "a.rs", "expected_revision": 3, "label": "l", "edits": [edit]})];
        }
        ("DocumentUndo", "options") => return vec![json!({"path": "a.rs", "transaction_id": "t"})],
        ("RecordCursorMoved", _) => return vec![json!({"cause": "key", "from": {"x": 1, "y": 2}, "to": {"x": 3, "y": 4}, "mode": "Normal"})],
        ("RecordModeChanged", _) => return vec![json!({"cause": "key", "from": "Normal", "to": "Insert"})],
        ("RecordSearchHighlighted", _) => return vec![json!({"source": "key", "term": "a", "direction": "Forward"})],
        ("RecordSearchCleared", _) => return vec![json!({"term": "a"})],
        ("SpawnProcess", _) => {
            return vec![
                json!({"command": "true", "args": ["a"], "cwd": "/", "stdin": "in", "env": {"LANG": "C"}, "raw_output": true}),
                json!({"command": "no-such-program"}), json!({"command": "false"}), json!({"command": "true", "cwd": "/no/such/folder"}),
                json!({"command": "true", "env": {"PATH": "/"}}),
            ]
        }
        _ => {}
    }
    match kind {
        "String" => vec![json!("a")],
        "bool" => vec![json!(true)],
        "i32" | "i64" => vec![json!(1)],
        "[String]" => vec![json!(["one", "two"])],
        "PickerItem" | "[PickerItem]" => picker_items(),
        "PickerOptions" => vec![json!({
            "external_filter": true, "placeholder": "p", "initial_query": "q", "initial_selection": "a", "status": "s", "badges": ["b"], "busy": true,
            "actions": [{"key": "ctrl-x", "action": "split", "label": "Split"}], "preview": {"text": "t"}, "item_layout": "label_first",
            "presentation": "compact"
        }), json!({"actions": [{"key": "x", "id": "old name"}]})],
        "PickerHandlers" => ["selected", "changed", "query", "action", "cancelled"].iter().map(|name| json!({*name: FUNCTION})).collect(),
        "ComposerHandlers" => ["submitted", "cancelled"].iter().map(|name| json!({*name: FUNCTION})).collect(),
        "[Decoration]" => vec![json!([{"buffer_index": 0, "anchor": "eol", "line": 1, "column": 2, "text": "t", "style": style, "priority": 3,
            "repeat_linebreak": true, "only_whitespace": true}])],
        "[GutterSign]" => vec![json!([{"buffer_index": 0, "line": 1, "text": "+", "style": {"fg": null, "bg": null, "bold": false, "italic": true}, "priority": 1}])],
        "Location" => vec![json!({"path": "a.rs", "line": 1, "column": 2, "column_encoding": "utf-16"})],
        "OverlayConfig" => ["top", "bottom", "avoid_cursor"].iter().map(|align| json!({"align": align, "x_padding": 1, "y_padding": 0,
            "relative": "editor", "max_width": 9, "overflow": "truncate_right", "truncate_marker": "~"})).collect(),
        "WindowBarConfig" => vec![json!({"edge": "top", "priority": 1, "overflow": "truncate_right", "truncate_marker": "~",
            "style": {"semantic": "editor.background", "style": null}})],
        "[WindowBarSegment]" => vec![json!([{"id": "a", "text": "t", "style": {"semantic": spec, "style": {"fg": null, "bg": null, "bold": false, "italic": false}},
            "tooltip": "tip", "action": "open"}])],
        "WorkspaceConfig" => vec![json!({"title": "t", "detail_ratio": 60, "min_two_pane_width": 80, "min_stacked_height": 10, "detail_wrap": false,
            "detail_diff_highlights": "smart_words", "notify_detail_navigation": false})],
        "WorkspaceModel" => workspace_models(&segment),
        "PanelConfig" => vec![json!({"side": "right", "width": 20, "title": "T", "composer": {"placeholder": "p", "rows": 2},
            "header_actions": [], "surface": spec, "border": null})],
        "[PanelRow]" => vec![json!([row, {"id": "b", "kind": "directory", "path": null, "expanded": true, "segments": [{"text": "b", "style": style, "semantic": spec}]}])],
        "TreePanelSpec" => trees(&row),
        "[TextPanelBlock]" => vec![json!([{"id": "a", "kind": "agent", "format": "code", "language": "rust", "text": "t"}, {"id": "b", "text": "u"}]),
            json!([{"id": "a", "format": "markdown", "text": "t"}]), json!([{"id": "a", "language": "rust", "text": "t"}])],
        "[TextPanelHeaderAction]" => vec![json!([{"id": "a", "key": "x", "label": "L", "group": "g", "description": "d", "compact_label": "l",
            "priority": "essential", "enabled": false, "show_in_header": false}])],
        "TextPanelStatus" => vec![json!({"busy": true, "label": "Working", "stream": true})],
        "Json" => vec![json!({"a": [1, null, "x"]}), json!([1.5, true])],
        _ => panic!("no sample for {call} {name}: {kind}"),
    }
}

fn picker_items() -> Vec<Value> {
    vec![
        json!([{"id": "a", "icon": "i", "label": "L", "kind": "k", "annotation": "an", "detail": "d", "data": {"z": 1, "a": [null]}, "matches": [[0, 1]],
            "detail_matches": [[0, 1]], "preview": {"path": "a.rs", "line": 1, "column": 2, "matches": [[0, 1]]}}]),
        json!([{"id": "a", "label": "L", "icon": {"text": "i", "role": "r"}, "preview": {"text": "t", "language": "rust"}}]),
        json!([{"id": "a", "label": "L", "icon": {"kind": "folder", "role": "r"}}, {"id": "b"}]),
    ]
}

fn workspace_models(segment: &Value) -> Vec<Value> {
    let line = json!({"id": "l", "text": "+a", "kind": "added", "old_line": null, "new_line": 1, "hunk_id": "h", "data": {"x": 1}});
    vec![
        json!({"header": [segment], "rows": [{"id": "r", "selectable": true, "depth": 1, "path": "p", "segments": [segment], "right_segments": [], "data": null}],
            "detail": [[segment]], "footer": [], "status": "s", "detail_title": "d", "paired_columns": true}),
        json!({"detail_document": {"path": "p", "lines": [line], "added": 1, "removed": 2, "total_lines": 3, "truncated": true}}),
        json!({"actions": [{"hint": {"id": "stage", "key": "s", "label": "Stage", "group": "g", "description": "d", "compact_label": "S", "compact_key": "s",
            "trigger": "s", "priority": "primary", "modes": ["normal"], "enabled": true}, "focus": "rows", "sections": ["a"], "selection": "x",
            "change_only": true, "hunk_only": true}]}),
    ]
}

fn trees(row: &Value) -> Vec<Value> {
    let root = json!({"id": "root", "kind": "directory", "path": null, "expanded": null, "segments": [{"text": "root"}]});
    let child = |id: &str, kind: &str| json!({"id": id, "kind": kind, "path": null, "expanded": null});
    let tree = |children: Value, expanded: Value| json!({"root": root, "children": children, "expanded": expanded});
    vec![
        json!({"root": root, "children": [{"parent": "root", "rows": [row]}], "expanded": ["root"]}),
        tree(json!([{"parent": "root", "rows": [child("a", "directory"), child("b", "file")]}, {"parent": "a", "rows": [child("c", "file")]}]), json!(["root", "a"])),
        tree(json!([{"parent": "root", "rows": [child("a", "file"), child("a", "file")]}]), json!([])),
        tree(json!([{"parent": "root", "rows": [child("root", "file")]}]), json!([])),
        tree(json!([{"parent": "root", "rows": [child("notice:x", "file")]}]), json!([])),
        tree(json!([{"parent": "gone", "rows": []}]), json!([])),
        tree(json!([{"parent": "root", "rows": [child("b", "file")]}, {"parent": "b", "rows": []}]), json!([])),
        tree(json!([{"parent": "root", "rows": []}, {"parent": "root", "rows": []}]), json!([])),
        tree(json!([{"parent": "root", "rows": [child("a", "directory")]}, {"parent": "a", "rows": [child("b", "directory")]}, {"parent": "b", "rows": []}]), json!(["a", "b"])),
        tree(json!([]), json!(["root", "gone"])),
    ]
}

fn editor_state() -> Value {
    let window = |lines: Value| json!({"kind": "window", "buffer_index": 0, "vtop": 1, "vleft": 0, "skipcol": 0, "wrap": true, "cx": 2, "cy": 3,
        "scroll_lines": lines, "scroll_height": 9, "vx": 4});
    let window = json!({"kind": "vertical", "ratio": 0.5, "left": window(json!(null)), "right": window(json!(5))});
    json!({"version": 1, "cwd": "/w", "saved_at": 5, "current_buffer_index": 0,
        "buffers": [{"index": 0, "path": "a.rs", "dirty": false, "cursor": {"x": 1, "y": 2}, "viewport_top": 0}],
        "window_layout": {"active_window_id": 0, "root": window},
        "panels": {"panels": [{"id": "p", "kind": "text", "visible": true, "z_index": 1, "side": "left", "vertical_size": 20, "horizontal_size": null,
            "selected_row_id": "r", "row_scroll": 1, "text": {"follow_tail": true, "scroll_anchor": 1, "cursor": 2, "focus": "composer",
            "composer": {"text": "draft", "cursor": 3}}}], "focused": "p"}})
}

/// Two good states, then other ways to write the windows. Red accepts most of them.
fn editor_states() -> Vec<Value> {
    let window = json!({"kind": "window", "buffer_index": 0, "vtop": 1, "vleft": 0, "cx": 2, "cy": 3, "vx": 4});
    let in_order = json!(["window", 0, 1, 0, 0, true, 2, 3, null, 9, 4]);
    let by_number = json!({"kind": 0, "buffer_index": 0, "vtop": 1, "vleft": 0, "cx": 2, "cy": 3, "vx": 4});
    let roots = [
        json!({"kind": "horizontal", "ratio": 0.25, "top": window, "bottom": {"kind": "vertical", "ratio": 1, "left": window, "right": window}}),
        json!({"kind": "horizontal", "ratio": 0.25, "top": window}),
        json!({"kind": "horizontal", "ratio": 0.25, "top": by_number, "bottom": in_order}),
        json!(["horizontal", 0.5, in_order, window]),
        json!(["vertical", 0.5, window]),
        json!({"kind": "window", "buffer_index": 0, "bufferIndex": 1, "vtop": 1, "vleft": 0, "cx": 2, "cy": 3, "vx": 4}),
        json!({"kind": "vertical", "ratio": 0.5, "left": window, "right": {"kind": 3}}),
        json!({"kind": "tab"}),
        by_number,
    ];
    let mut states = vec![editor_state(), older_editor_state()];
    for root in roots {
        let mut state = editor_state();
        state["window_layout"]["root"] = root;
        states.push(state);
    }
    let mut twice = editor_state();
    twice["savedAt"] = json!(6);
    states.push(twice);
    states
}

/// The names that red wrote before 0.4, without panels.
fn older_editor_state() -> Value {
    json!({"version": 1, "cwd": "/w", "savedAt": 5, "currentBufferIndex": 0, "buffers": [],
        "windowLayout": {"activeWindowId": 0, "root": {"kind": "window", "bufferIndex": 0, "vtop": 1, "vleft": 0, "cx": 2, "cy": 3, "vx": 4}}})
}
