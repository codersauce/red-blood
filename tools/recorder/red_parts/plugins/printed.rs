//! Turns what Rust's `{:?}` prints into JSON, so that the port can compare requests field by field.
//!
//! - A struct becomes an object, and a struct with one unnamed field becomes that field.
//! - An enum's case becomes its name, or an object with its name and what it holds, as serde writes enums.
//! - `None` becomes null, and `Some(x)` becomes x. serde_json's own values become what they stand for.
use serde_json::{json, Map, Number, Value};

/// The structs with named fields. Every other name with fields is an enum's case.
const STRUCTS: &[&str] = &[
    "AttachedImages", "BufferStateSnapshot", "ConfirmationOptions", "ConfirmationSegment", "CursorStateSnapshot", "Decoration", "DocumentEdit",
    "EditorStateSnapshot", "GutterSign", "ModelSelection", "OverlayConfig", "PanelConfig", "PanelDivider", "PanelPlacement", "PanelManagerSnapshot", "PanelRow",
    "PanelSegment", "PanelSessionSnapshot", "PickerItem", "PickerKeyAction", "PickerOptions", "PluginLocation", "Position", "Query",
    "Range", "RenderedWindowBar", "SessionPreviewRequest", "SessionQuery", "Style", "TextPanelBlock", "TextPanelComposerConfig", "TextPanelComposerSnapshot",
    "TextPanelContextOptions", "TextPanelContextTab", "TextPanelHeaderAction", "TextPanelHeaderDetail", "TextPanelPreview",
    "TextPanelSessionSnapshot", "TextPanelStatus", "TextPanelYank", "TextPosition", "TextRange", "ThemeStyleSpec", "TreeDirectory", "TreePanelModel",
    "TreeRow", "UiAction", "Visibility", "WindowBarConfig", "WindowBarHitRegion", "WindowBarSegment", "WindowBarStyle", "WindowManagerSnapshot",
    "WorkspaceAction", "WorkspaceConfig", "WorkspaceDocument", "WorkspaceDocumentLine", "WorkspaceModel", "WorkspaceRow",
    "WorkspaceSearchOptions",
];
const WRAPPERS: &[&str] = &["Some", "PickerHandle", "ComposerHandle", "RequestId", "Bool", "Number", "String", "Cell", "RefCell"];

pub fn to_json(text: &str) -> Value {
    let mut reader = Reader { text, at: 0 };
    let value = reader.value();
    assert_eq!(reader.at, text.len(), "left over: {}", reader.rest());
    value
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn skip(&mut self, token: &str) -> bool {
        let found = self.rest().starts_with(token);
        self.at += if found { token.len() } else { 0 };
        found
    }

    fn value(&mut self) -> Value {
        match self.rest().chars().next().expect("a value") {
            '"' => Value::String(self.string()),
            '[' => { self.at += 1; Value::Array(self.list("]")) }
            '(' => { self.at += 1; Value::Array(self.list(")")) }
            '{' => { self.at += 1; Value::Object(self.fields()) }
            '-' | '0'..='9' => self.number(),
            _ => self.named(),
        }
    }

    fn string(&mut self) -> String {
        let end = 1 + self.rest()[1..].char_indices().scan(false, |escaped, (at, c)| {
            let ends = c == '"' && !*escaped;
            *escaped = c == '\\' && !*escaped;
            Some((at, ends))
        }).find(|(_, ends)| *ends).expect("the end of a string").0;
        let inner = self.rest()[1..end].to_string();
        self.at += end + 1;
        let mut text = String::new();
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                text.push(c);
                continue;
            }
            text.push(match chars.next().expect("an escape") {
                'n' => '\n', 'r' => '\r', 't' => '\t', '0' => '\0',
                'u' => {
                    let code: String = chars.by_ref().skip(1).take_while(|c| *c != '}').collect();
                    char::from_u32(u32::from_str_radix(&code, 16).unwrap()).unwrap()
                }
                other => other,
            });
        }
        text
    }

    fn list(&mut self, end: &str) -> Vec<Value> {
        let mut items = Vec::new();
        while !self.skip(end) {
            items.push(self.value());
            self.skip(", ");
        }
        items
    }

    fn fields(&mut self) -> Map<String, Value> {
        let mut fields = Map::new();
        self.skip(" ");
        while !self.skip("}") {
            let name = if self.rest().starts_with('"') { self.string() } else { self.word() };
            assert!(self.skip(": "), "expected a field at {}", self.rest());
            let value = self.value();
            fields.insert(name, value);
            let _ = self.skip(", ") || self.skip(" ");
        }
        fields
    }

    fn word(&mut self) -> String {
        let end = self.rest().find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(self.rest().len());
        let word = self.rest()[..end].to_string();
        self.at += end;
        word
    }

    fn number(&mut self) -> Value {
        let end = self.rest().find(|c: char| !matches!(c, '0'..='9' | '-' | '+' | '.' | 'e' | 'E')).unwrap_or(self.rest().len());
        let text = self.rest()[..end].to_string();
        self.at += end;
        serde_json::from_str::<Number>(&text).map(Value::Number).unwrap()
    }

    fn named(&mut self) -> Value {
        let name = self.word();
        assert!(!name.is_empty(), "expected a name at {}", self.rest());
        match name.as_str() {
            "true" => return json!(true),
            "false" => return json!(false),
            "None" | "Null" => return Value::Null,
            "Array" if self.rest().starts_with(" [") => { self.at += 1; return self.value() }
            "Object" if self.rest().starts_with(" {") => { self.at += 1; return self.value() }
            _ => {}
        }
        if self.skip("(") {
            let mut held = self.list(")");
            let held = if held.len() == 1 { held.remove(0) } else { Value::Array(held) };
            return if WRAPPERS.contains(&name.as_str()) { held } else { json!({name: held}) };
        }
        if self.skip(" {") {
            let fields = Value::Object(self.fields());
            return if STRUCTS.contains(&name.as_str()) { fields } else { json!({name: fields}) };
        }
        Value::String(name)
    }
}
