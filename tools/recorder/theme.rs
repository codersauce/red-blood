//! Writes down the styles that red makes of themes, for `red/theme/fixtures`. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/theme/recorder.rs`, where it can ask private code.
//! Colors are written as red prints them, and styles as `TEXT on BACKGROUND bold italic underline`.
use std::path::Path;

use serde_json::{json, Map, Value};

use super::{layout, surface::*, vscode, SelectionForegroundPriority, Style, Theme, ThemeMode, ThemeStyleSpec, UiStyle};
use crate::color::*;

/// Scopes that the highlighter, Markdown and diffs ask for, some with parents and aliases.
const SCOPES: [&str; 42] = [
    "comment", "keyword", "string", "function", "function.method", "function.macro", "function.method.builtin.x",
    "type", "type.builtin", "constructor", "property", "variable", "variable.parameter", "variable.builtin",
    "constant", "constant.builtin", "escape", "operator", "attribute", "label", "tag", "punctuation.bracket",
    "punctuation.delimiter", "punctuation", "heading.1.markdown", "heading.6.markdown",
    "markup.heading.setext.1.markdown", "punctuation.definition.heading.markdown", "markup.bold", "markup.italic",
    "punctuation.definition.list.begin.markdown", "markup.raw.block.markdown", "markup.raw.inline.markdown",
    "punctuation.definition.raw.markdown", "punctuation.definition.quote.begin.markdown",
    "markup.underline.link.markdown", "markup.inserted.diff", "markup.deleted.diff", "markup.changed.diff",
    "no.such.scope", ".leading.dot", "",
];

const COLORS: [&str; 60] = [
    "#1e1e2e", "#1E1E2E", "#1e1e2e80", "#abc", "#abcd", "#000000ff", "#ffffff00", "transparent", "Transparent",
    "black", "WHITE", "red", "green", "blue", "yellow", "cyan", "magenta", "gray", "Grey", "orange", "", " ", "#",
    "##", "#1", "#12", "#12345", "#1234567", "#123456789", "##abc", "##112233", "#ggg", "#gggggg", "#12345g",
    "#1122gg", "#11223344", "#112233gg", "#+1+2+3", "#-1-2-3", "#+f", "#+f0", "# 1 2 3", " #112233", "#112233 ",
    "1e1e2e", "rgb(1, 2, 3)", "transparent ", "#é", "#ébc", "#é1é1", "#1éé1", "#€€", "#ééé", "#éééé", "#aé",
    "#1é1234", "#𝄞ab", "#𝄞", "ſed", "blacK",
];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join("colors.jsonl"), lines(colors()))?;
    std::fs::write(folder.join("bundled.jsonl"), lines(bundled()?))?;
    std::fs::write(folder.join("imports.jsonl"), lines(imports()?))?;
    Ok(())
}

fn lines(values: Vec<Value>) -> String {
    values.iter().map(|value| format!("{value}\n")).collect()
}

fn colors() -> Vec<Value> {
    let mut answers: Vec<Value> = COLORS
        .iter()
        .map(|text| {
            // A cut inside a character ends red.
            let parsed = std::panic::catch_unwind(|| parse_rgb(text));
            match parsed {
                Err(_) => json!({"parse": text, "panics": true}),
                Ok(Err(error)) => json!({"parse": text, "error": error.to_string()}),
                Ok(Ok(color)) => json!({"parse": text, "color": color.to_string(), "light": color.is_light()}),
            }
        })
        .collect();
    let mut random = Random(7);
    for index in 0..400 {
        let mut pick = |other: Option<Color>| match (random.below(8), other) {
            (0, _) => Color::Rgb { r: 0, g: 0, b: 0 },
            (1, _) => Color::Rgb { r: 255, g: 255, b: 255 },
            (2, Some(Color::Rgb { r, g, b })) => Color::Rgb { r: r ^ 1, g, b: b ^ 7 },
            (3 | 4, _) => {
                Color::Rgba { r: random.byte(), g: random.byte(), b: random.byte(), a: random.byte() }
            }
            _ => Color::Rgb { r: random.byte(), g: random.byte(), b: random.byte() },
        };
        let front = pick(None);
        let back = pick(Some(front));
        let minimum = [0.5, 1.08, 3.0, 4.5, 7.0, 18.0, 30.0][index % 7];
        answers.push(json!({
            "front": front.to_string(),
            "back": back.to_string(),
            "blend": blend_color(front, back).to_string(),
            "opaque": concrete_rgb(Some(front), back).to_string(),
            "fallback": concrete_rgb(None, back).to_string(),
            // The last digits depend on the computer's math library.
            "contrast": format!("{:.4}", contrast_ratio(front, back)),
            "minimum": minimum,
            "readable": ensure_minimum_contrast(front, back, minimum).to_string(),
        }));
    }
    answers
}

/// A theme for other recorders.
pub fn bundled_theme(name: &str) -> anyhow::Result<Theme> {
    super::load(name, Path::new("/nonexistent"))
}

/// A theme in VS Code's format, for other recorders.
pub fn parse(contents: &str) -> anyhow::Result<Theme> {
    vscode::parse_vscode_theme_contents(contents)
}

fn bundled() -> anyhow::Result<Vec<Value>> {
    let nowhere = Path::new("/nonexistent");
    crate::assets::bundled_theme_files().iter().map(|(name, _)| Ok(answers(name, &super::load(name, nowhere)?))).collect()
}

/// Everything a theme says, asked and derived.
fn answers(name: &str, theme: &Theme) -> Value {
    let contents = [
        Style::default(),
        Style { fg: Some(Color::Rgb { r: 200, g: 90, b: 30 }), bold: true, underline: true, ..Style::default() },
        Style { fg: Some(Color::Rgba { r: 20, g: 90, b: 230, a: 140 }), bg: Some(Color::Rgba { r: 250, g: 250, b: 210, a: 90 }), italic: true, ..Style::default() },
    ];
    let surface = SurfacePalette::new(theme, &theme.style);
    let popup = SurfacePalette::new(theme, &theme.ui_style.popup);
    let diff = DiffPalette::new(theme);
    let tones = [Tone::Success, Tone::Warning, Tone::Error, Tone::Info, Tone::Hint];
    json!({
        "file": name,
        "name": theme.name,
        "mode": theme.mode().label(),
        "colors": theme.colors.iter().map(|(key, color)| (key.clone(), json!(color.to_string()))).collect::<Map<_, _>>(),
        "tokens": theme.token_styles.iter().map(|token| json!([token.name, token.scope, style(&token.style)])).collect::<Vec<_>>(),
        "editor": style(&theme.style),
        "gutter": style(&theme.gutter_style),
        "statusline": [style(&theme.statusline_style.outer_style), style(&theme.statusline_style.inner_style), theme.statusline_style.outer_chars.iter().collect::<String>()],
        "ui": ui(&theme.ui_style),
        "line_highlight": maybe(&theme.line_highlight_style),
        "bracket_match": maybe(&theme.bracket_match_style),
        "find_match": maybe(&theme.find_match_style),
        "find_match_highlight": maybe(&theme.find_match_highlight_style),
        "selection": maybe(&theme.selection_style),
        "cursor": maybe(&theme.cursor_style),
        "error": maybe(&theme.error_style),
        "scopes": SCOPES.iter().map(|scope| theme.get_style(scope).as_ref().map(style)).collect::<Vec<_>>(),
        "derived": {
            "inline_comment": style(&theme.inline_comment_style()),
            "inline_comment_guide": style(&theme.inline_comment_guide_style()),
            "current_inline_comment": style(&theme.current_inline_comment_style()),
            "current_inline_comment_guide": style(&theme.current_inline_comment_guide_style()),
            "inline_comment_arrow": style(&theme.inline_comment_arrow_style()),
            "current_line_number": style(&theme.current_line_number_style()),
            "editor_selection": style(&theme.editor_selection_style()),
            "editor_bracket_match": style(&theme.editor_bracket_match_style()),
            "list_selection": style(&theme.list_selection_style()),
            "popup_background": theme.concrete_popup_bg().to_string(),
        },
        "on_contents": contents.iter().map(|content| json!({
            "matched_bracket": style(&theme.matched_bracket_style(content)),
            "cursor": style(&theme.synthetic_cursor_style(content)),
            "terminal_cursor": theme.terminal_cursor_color(content).to_string(),
            "readable": style(&theme.ensure_text_contrast(content)),
            "divider": style(&theme.active_divider_style(content, &theme.style)),
            "divider_on_popup": style(&theme.active_divider_style(content, &theme.ui_style.popup)),
            "selected_content_first": style(&theme.selected_style(content, &theme.editor_selection_style(), SelectionForegroundPriority::Content)),
            "selected_selection_first": style(&theme.selected_style(content, &theme.list_selection_style(), SelectionForegroundPriority::Selection)),
        })).collect::<Vec<_>>(),
        "tones": tones.map(|tone| json!([theme.tone_color(tone).map(|color| color.to_string()), theme.tone_color_or_default(tone).to_string()])),
        "surface": palette(&surface),
        "popup": palette(&popup),
        "cards": [card(&surface, false, false), card(&surface, true, false), card(&popup, false, true), card(&popup, true, true)],
        "diff": [style(&diff.added), style(&diff.removed), diff.added_text.to_string(), diff.removed_text.to_string(), diff.added_marker.to_string(), diff.removed_marker.to_string(), style(&diff.hunk)],
    })
}

fn card(panel: &SurfacePalette, selected: bool, own: bool) -> Value {
    let color = |r, a| own.then_some(Color::Rgba { r, g: 60, b: 90, a });
    let colors = SurfaceCardColors {
        background: color(10, 200),
        selected_background: color(90, 120),
        border: color(170, 255),
        selected_border: color(240, 30),
    };
    let card = SurfaceCardPalette::new(panel, selected, colors);
    json!([palette(&card.content), style(&card.edge), style(&card.cap)])
}

fn palette(palette: &SurfacePalette) -> Value {
    json!([
        style(&palette.surface), style(&palette.primary), style(&palette.secondary), style(&palette.muted),
        style(&palette.accent), style(&palette.success), style(&palette.warning), style(&palette.error),
        style(&palette.info), style(&palette.divider),
    ])
}

fn ui(ui: &UiStyle) -> Value {
    json!({
        "popup": style(&ui.popup), "popup_border": style(&ui.popup_border), "popup_title": style(&ui.popup_title),
        "dialog": style(&ui.dialog), "dialog_border": style(&ui.dialog_border), "dialog_title": style(&ui.dialog_title),
        "picker_item": style(&ui.picker_item), "picker_selected_item": style(&ui.picker_selected_item),
        "picker_prompt": style(&ui.picker_prompt), "muted": style(&ui.muted), "deprecated": style(&ui.deprecated),
    })
}

fn maybe(option: &Option<Style>) -> Option<String> {
    option.as_ref().map(style)
}

pub fn style(style: &Style) -> String {
    let color = |color: Option<Color>| color.map_or("-".to_string(), |color| color.to_string());
    let mut text = format!("{} on {}", color(style.fg), color(style.bg));
    for (set, name) in [(style.bold, " bold"), (style.italic, " italic"), (style.underline, " underline")] {
        if set {
            text.push_str(name);
        }
    }
    text
}

/// Small theme files, alone and with parents, including broken ones.
fn imports() -> anyhow::Result<Vec<Value>> {
    let contents = [
        r##"{"colors":{},"tokenColors":[]}"##,
        r##"{"name":"n","type":"light","colors":{"editor.background":"#fff"},"tokenColors":[],"extra":[1]}"##,
        r##"{"colors":{"editor.background":7,"editor.foreground":"nope","focusBorder":"#12"},"tokenColors":[]}"##,
        r##"{"colors":{},"tokenColors":[{"settings":{"foreground":"#abc","background":"#123"}},{"scope":"a","settings":{"foreground":"#fff"}}]}"##,
        r##"{"colors":{"editor.foreground":3},"tokenColors":[{"settings":{"foreground":"#abc"}}]}"##,
        r##"{"colors":{},"tokenColors":[{"scope":"a","settings":{"foreground":"nope"}}]}"##,
        r##"{"colors":{},"tokenColors":[{"scope":"a","settings":{"background":5}}]}"##,
        r##"{"colors":{},"tokenColors":[{"scope":"a","settings":{"background":{"b":1,"a":[null,true,1.5]}}}]}"##,
        r##"{"colors":{},"tokenColors":[{"scope":["entity.name.type","x.y"],"settings":{"fontStyle":"bold italic underline"}},{"name":"N","scope":"comment, string","settings":{"fontStyle":"BOLD"}},{"scope":"source.css support.type.property-name.css","settings":{}},{"scope":"variable.other.memberx","settings":{"fontStyle":3}},{"scope":[],"settings":{}},{"scope":" keyword ","settings":{}}]}"##,
        r##"{"colors":{},"tokenColors":[{"scope":5,"settings":{}}]}"##,
        r##"{"colors":{},"tokenColors":[{"scope":["a",5],"settings":{}}]}"##,
        r##"{"colors":{},"tokenColors":[{"scope":null,"settings":{}}]}"##,
        r##"{"colors":{},"tokenColors":[{"scope":"a"}]}"##,
        r##"{"colors":{},"tokenColors":[7]}"##,
        r##"{"colors":{}}"##,
        r##"{"tokenColors":[]}"##,
        r##"{"colors":[],"tokenColors":[]}"##,
        r##"{"colors":{},"tokenColors":{}}"##,
        r##"{"name":5,"colors":{},"tokenColors":[]}"##,
        r##"{"name":null,"colors":{},"tokenColors":[]}"##,
        r##"{"colors":{"a":"#111","a":"#222"},"tokenColors":[]}"##,
        r##"[]"##,
        r##"7"##,
        r##""##,
        r##"{"##,
        r##"{"colors":{},"tokenColors":[],}"##,
        r##"{"colors":{},"tokenColors":[]} x"##,
        "// first\n{\"colors\":{\"a\":\"#111\" /* one */},\n\"tokenColors\":[]} // end",
        "{\"name\":\"http://a /* b */\",\"colors\":{},\"tokenColors\":[]}",
        "# not a comment\n{\"colors\":{},\"tokenColors\":[]}",
        "\u{feff}{\"colors\":{},\"tokenColors\":[]}",
        r##"{"colors":{"statusBar.background":"#00000000","statusBar.foreground":"#111","editor.selectionBackground":"#224466cc"},"tokenColors":[]}"##,
        r##"{"colors":{"statusBarItem.prominentBackground":"#0000","statusBarItem.remoteBackground":"#345"},"tokenColors":[]}"##,
        r##"{"colors":{"editor.background":"#10101080","quickInput.background":"#0000","editorWidget.background":"#222"},"tokenColors":[]}"##,
        r##"{"colors":{"quickInput.background":"#33445566","focusBorder":"#0000","input.border":"#777"},"tokenColors":[]}"##,
        r##"{"colors":{"editorBracketMatch.border":"#777"},"tokenColors":[]}"##,
        r##"{"colors":{"editorBracketMatch.background":"#777","editorBracketMatch.border":"#888"},"tokenColors":[]}"##,
        r##"{"colors":{"terminalCursor.foreground":"#777","editorCursor.background":"#888"},"tokenColors":[]}"##,
        r##"{"colors":{"red.inlineCommentBackground":"#44444480","red.inlineCommentForeground":"#555","red.inlineCommentActiveBackground":"#666","red.inlineCommentActiveBorder":"#777"},"tokenColors":[]}"##,
        r##"{"colors":{"editor.background":"#27272b"},"tokenColors":[]}"##,
        r##"{"colors":{"editor.background":"#e4e4e7"},"tokenColors":[]}"##,
        r##"{"colors":{"editorLineNumber.activeForeground":"#777","sash.hoverBorder":"#0000","panelTitle.activeBorder":"#fff","focusBorder":"#abc"},"tokenColors":[]}"##,
        r##"{"extends":7,"colors":{},"tokenColors":[]}"##,
        r##"{"extends":null,"colors":{},"tokenColors":[]}"##,
        r##"{"extends":"  ","colors":{},"tokenColors":[]}"##,
    ];
    let mut answers_so_far = Vec::new();
    for text in contents {
        answers_so_far.push(match std::panic::catch_unwind(|| vscode::parse_vscode_theme_contents(text)) {
            Err(_) => json!({"contents": text, "panics": true}),
            Ok(Err(error)) => json!({"contents": text, "error": format!("{error:#}")}),
            Ok(Ok(theme)) => json!({"contents": text, "theme": answers("", &theme)}),
        });
    }

    let folder = std::env::temp_dir().join(format!("red-themes-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("themes/sub"))?;
    let files = [
        ("child.json", r##"{"extends":"parent.json","name":"child","colors":{"a":"#111","editor.background":"#222"},"tokenColors":[{"scope":"x","settings":{"foreground":"#111"}},{"scope":"child","settings":{}}]}"##),
        ("parent.json", r##"{"extends":" grand.json ","name":"parent","type":"dark","colors":{"a":"#333","b":"#444"},"tokenColors":[{"scope":"x","settings":{"foreground":"#333"}}]}"##),
        ("grand.json", r##"{"name":"grand","type":"light","semanticHighlighting":true,"colors":{"c":"#555","b":"#666"},"tokenColors":[{"scope":"x","settings":{"foreground":"#555"}},{"scope":"grand","settings":{}}]}"##),
        ("no-tokens.json", r##"{"extends":"grand.json"}"##),
        ("nobody-has-tokens.json", r##"{"extends":"only-colors.json","colors":{"a":"#fff"}}"##),
        ("only-colors.json", r##"{"colors":{"b":"#fff"}}"##),
        ("strange-colors.json", r##"{"extends":"grand.json","colors":7}"##),
        ("over-strange-colors.json", r##"{"extends":"strange-colors.json","colors":{"z":"#010101"}}"##),
        ("bundled-parent.json", r##"{"extends":"red.json","colors":{"editor.background":"#010203"}}"##),
        ("andromeda.json", r##"{"extends":"parent.json","name":"mine, not the bundled one"}"##),
        ("self.json", r##"{"extends":"self.json"}"##),
        ("ring-a.json", r##"{"extends":"ring-b.json"}"##),
        ("ring-b.json", r##"{"extends":"ring-c.json"}"##),
        ("ring-c.json", r##"{"extends":"ring-b.json"}"##),
        ("orphan.json", r##"{"extends":"gone.json"}"##),
        ("child-of-orphan.json", r##"{"extends":"orphan.json"}"##),
        ("broken-parent.json", r##"{"extends":"broken.json"}"##),
        ("broken.json", r##"{"colors":"##),
        ("list-parent.json", r##"{"extends":"list.json"}"##),
        ("list.json", r##"[]"##),
        ("bad-tokens.json", r##"{"extends":"grand.json","tokenColors":7}"##),
        ("escape.json", r##"{"extends":"../outside.json"}"##),
        ("absolute.json", r##"{"extends":"/etc/passwd"}"##),
        ("sub/deep.json", r##"{"extends":"sub/deeper.json","name":"deep"}"##),
        ("sub/deeper.json", r##"{"extends":"grand.json","name":"deeper"}"##),
        ("depth-0.json", r##"{"colors":{},"tokenColors":[]}"##),
        ("depth-1.json", r##"{"extends":"depth-0.json"}"##),
        ("depth-2.json", r##"{"extends":"depth-1.json"}"##),
        ("depth-3.json", r##"{"extends":"depth-2.json"}"##),
        ("depth-4.json", r##"{"extends":"depth-3.json"}"##),
        ("depth-5.json", r##"{"extends":"depth-4.json"}"##),
        ("depth-6.json", r##"{"extends":"depth-5.json"}"##),
    ];
    std::fs::write(folder.join("outside.json"), r##"{"colors":{},"tokenColors":[]}"##)?;
    for (name, text) in files {
        std::fs::write(folder.join("themes").join(name), text)?;
    }
    answers_so_far.push(json!({"files": files.iter().map(|(name, text)| (name.to_string(), json!(text))).collect::<Map<_, _>>()}));
    for name in files.iter().map(|(name, _)| *name).chain(["red.json", "none.json", "../outside.json", "./child.json", "sub/../child.json", ""]) {
        let resolved = vscode::resolved_vscode_theme_json(name, &folder).map_err(|error| format!("{error:#}"));
        let loaded = super::load(name, &folder).map(|theme| if name == "red.json" { json!("as bundled") } else { answers(name, &theme) }).map_err(|error| format!("{error:#}"));
        answers_so_far.push(json!({
            "load": name,
            "document": resolved.as_ref().ok().filter(|_| !name.contains("bundled") && name != "red.json"),
            "document_error": resolved.as_ref().err(),
            "theme": loaded.as_ref().ok(),
            "theme_error": loaded.as_ref().err(),
        }));
    }
    std::fs::remove_dir_all(&folder)?;

    let theme = super::load("red.json", Path::new("/nonexistent"))?;
    let words = |list: &[&str]| list.iter().map(|word| word.to_string()).collect::<Vec<_>>();
    let specs = [
        (vec![], vec![], None, None),
        (vec!["editor.foreground"], vec!["editor.background"], Some(true), Some(false)),
        (vec!["nope", "scope:keyword"], vec!["scope:keyword", "scope:nope", "focusBorder"], None, Some(true)),
        (vec!["scope:function.method.x"], vec!["scope:"], Some(false), None),
    ];
    for (foreground, background, bold, italic) in specs {
        let spec = ThemeStyleSpec { foreground: words(&foreground), background: words(&background), bold, italic };
        answers_so_far.push(json!({"spec": spec, "style": style(&theme.resolve_style(&spec))}));
    }
    let modes = [ThemeMode::Dark, ThemeMode::Light].map(|mode| json!([mode.label(), mode.opposite().label()]));
    let sections = layout::StatuslineSection::ALL.map(|section| json!([section.as_str(), section.label()]));
    answers_so_far.push(json!({"modes": modes, "sections": sections, "layout": layout::StatuslineConfig::default(), "icons": layout::PickerIconsConfig::default(), "theme": answers("", &Theme::default())}));
    Ok(answers_so_far)
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % limit
    }

    fn byte(&mut self) -> u8 {
        self.below(256) as u8
    }
}
