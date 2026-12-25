
/// Added by tools/recorder/record-tmux.
pub(super) mod record {
    use super::*;
    use serde_json::{json, Value};

    /// Everything that the scanner treats in its own way, next to things that only look like it.
    const PIECES: [&str; 96] = [
        " ", " ", " ", " ", "\t", "\n", "\n", "\n", "\r\n", "\\\n", "\\\n", "\\\r\n", "\\", "\\\\", "\\\\\n", "\"", "\"", "\"",
        "'", "'", "#", "#", "##", "#{", "#{", "#{?", "}", "}", "#(", "#(", ")", ")", "#S", "#W", "#x", "#[fg=", "]", "$",
        "$ ", "${", "${", "$a", "${b_1}", "${b-1}", "$HOME", "$é", "$9", "^", "^A", "^ ", "C-", "C-s", "M-x", "M-", "x C-",
        "fooC-x", "%if", "%if ", "%elif ", "%endif", "%else\t", "%hidden ", "%ifx", " %if ", "-", "-g", "-gx9", " -a", "é", "λ-x",
        "_", "=", "A=", "a_1=", "set=", "9a=", ";", "set", "set-option", "bind-key", "status-left", "mouse", "on", "next",
        "none", "colour16", "color255", "color0", "colour007", "color256", "42", "4２", "TODO", "NOTE", "\\101", "\\u00e9",
    ];

    fn next(seed: &mut u64) -> usize {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        (*seed >> 11) as usize
    }

    fn found(text: &str) -> Value {
        let mut spans = vec![];
        scan(text, |range, group| spans.push(json!([range.start, range.end, format!("{group:?}")])));
        json!([text, spans])
    }

    pub fn print() {
        let palette: Vec<Value> = (0..=255u8)
            .map(|n| {
                let style = super::palette(n);
                let Some(Color::Rgb { r, g, b }) = style.fg else { unreachable!() };
                json!([r, g, b, style.bg.is_some()])
            })
            .collect();
        println!("{}", json!(palette));
        let example = include_str!("tmux.conf");
        println!("{}", found(example));
        println!("{}", found(&example.replace('\n', "\r\n")));
        for (word, _) in std::collections::BTreeMap::from_iter(WORDS.iter()) {
            println!("{}", found(word));
        }
        let mut seed = 0x9e3779b97f4a7c15;
        for i in 0..4000 {
            let length = 2 + next(&mut seed) % (4 + i / 100);
            let text: std::string::String = (0..length).map(|_| PIECES[next(&mut seed) % PIECES.len()]).collect();
            println!("{}", found(&text));
        }
    }
}
