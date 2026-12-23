//! Writes down which brackets and keywords red pairs up, and which language it finds, for `red/syntax/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/syntax.rs`, where it can ask private code.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Value};

use super::{lines, Random};
use crate::buffer::Buffer;
use crate::config::{MatchitConfig, MatchitLanguageConfig};
use crate::highlighter::{Highlighter, LanguageRegistry};
use crate::matchit::{find_motion, find_unmatched_group, select_around, BracketMatchCache, MatchDirection, MatchMotion};
use crate::theme::Theme;
use crate::undo::{TextPosition, TextRange};

const TEXTS: [(&str, &str); 12] = [
    ("", ""),
    ("rust", "fn outer<'a>(x: &'a str) -> char {\n    let c = '{'; // ( not this\n    'l: loop { if x[0] == \"}\" { break 'l; } }\n}\n"),
    ("javascript", "const a = '(' + `[`; /* { */\nfunction f(x) { return [x, {y: (1)}]; }\n"),
    ("c", "#if A\nint a[3];\n#elif B\n  # if C\n{\n  #endif\n#else\n}\n#endif\n/* a ( b */ int f(void) { return (1); }\n"),
    ("bash", "if a; then\n  if b; then x; fi\nelif c; then\n  y \"if\"\nelse z\nfi # if\n"),
    ("html", "<div class=\"a\">\n  <p>世界 <b>x</b><br></p>\n  <DIV></DIV>\n</div>\n<img/>\n"),
    ("ruby", "begin\n  middle\n  begin\n  end\nmiddle\nend\n[}(])\n"),
    ("", "((a) [b {c\n} d] e)\n)\n("),
    ("", "世(界[é]\r\n)e\u{301}\r{}\n\n  (x)"),
    ("python", "def f(a, b='('):\n    return {\"]\": [a, (b)]}  # )\n"),
    ("rust", "/* outer { /* inner ( */ ) */ { \"a \\\" }\" }\n// {\n}"),
    ("tsx", "const x = <A b={() => { return '}' }}>\n<B/>{y}</A>;"),
];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join("pairs.jsonl"), lines(pairs()))?;
    std::fs::write(folder.join("random_pairs.jsonl"), lines((0..200).map(random_pairs)))?;
    std::fs::write(folder.join("languages.jsonl"), lines(languages()?))?;
    Ok(())
}

fn configs() -> Vec<MatchitConfig> {
    let own = [("ruby", vec![vec!["begin", "middle", "end"]]), ("rust", vec![vec!["loop", "break"], vec!["let", "(", "="]]), ("bash", vec![vec!["then"], vec!["x", "y", "z"]])];
    let languages = own.into_iter().map(|(name, groups)| {
        let groups = groups.into_iter().map(|group| group.into_iter().map(str::to_string).collect()).collect();
        (name.to_string(), MatchitLanguageConfig { groups })
    }).collect();
    let pair = |open: &str, close: &str| [open.to_string(), close.to_string()];
    vec![
        MatchitConfig::default(),
        MatchitConfig { languages, pairs: vec![pair("(", ")"), pair("<", ">"), pair("世", "界"), pair("|", "|"), pair("begin", "end")], ..MatchitConfig::default() },
        MatchitConfig { enabled: false, ..MatchitConfig::default() },
    ]
}

fn at(position: TextPosition) -> Value {
    json!([position.line, position.character])
}

fn motion(found: Option<MatchMotion>, start: TextPosition) -> Value {
    let Some(found) = found else { return Value::Null };
    let range = found.range_from(start);
    json!([at(found.target), at(found.target_end), format!("{:?}", found.kind), span(range)])
}

fn span(range: TextRange) -> Value {
    json!([at(range.start), at(range.end)])
}

/// Every question about every position of a text, including one past the end of each line.
fn ask(text: &str, language: &str, config: &MatchitConfig) -> Vec<Value> {
    let language = (!language.is_empty()).then_some(language);
    let buffer = Buffer::new(None, text.to_string());
    let mut cache = None;
    let mut answers = Vec::new();
    let mut positions = Vec::new();
    for (line, content) in text.split('\n').enumerate() {
        positions.extend((0..content.chars().count() + 2).map(|character| TextPosition::new(line, character)));
    }
    positions.push(TextPosition::new(text.split('\n').count() + 1, 3));
    for position in positions {
        let answer = catch_unwind(AssertUnwindSafe(|| {
            let directions = [MatchDirection::Forward, MatchDirection::Backward];
            json!([
                at(position),
                directions.map(|direction| motion(find_motion(text, position, language, config, direction), position)),
                directions.map(|direction| motion(find_unmatched_group(text, position, language, config, direction), position)),
                select_around(text, position, language, config).map(span),
                BracketMatchCache::is_configured_delimiter(&buffer, position, config),
                BracketMatchCache::matching_position(&mut cache, &buffer, position, config, language).map(at),
            ])
        }));
        answers.push(answer.unwrap_or_else(|_| json!([at(position), "panics"])));
    }
    answers
}

fn pairs() -> Vec<Value> {
    let mut rows = Vec::new();
    for config in configs() {
        for (language, text) in TEXTS {
            // A lone \r starts a line in Rust red but not here, so leave these texts to `random_pairs` without it.
            let text = text.replace("\r{", "{");
            rows.push(json!({"config": config, "language": language, "text": text, "answers": ask(&text, language, &config)}));
        }
    }
    rows
}

fn random_pairs(seed: u64) -> Value {
    const PIECES: [&str; 28] = [
        "(", ")", "[", "]", "{", "}", "'", "\"", "\\", "//", "/*", "*/", "\n", " ", "a", "'a", "if", "fi", "else", "elif", "#if", "#endif", "#else", "<b>", "</b>", "世", "\r\n", "#",
    ];
    let mut random = Random(seed + 1);
    let text: String = (0..random.below(40)).map(|_| PIECES[random.below(PIECES.len())]).collect();
    let language = ["", "rust", "bash", "c", "cpp", "html", "python", "javascript"][random.below(8)];
    let config = &configs()[0];
    json!({"language": language, "text": text, "answers": ask(&text, language, config)})
}

/// Names, files and first lines, asked of the bundled languages.
fn languages() -> anyhow::Result<Vec<Value>> {
    let registry = Arc::new(LanguageRegistry::bundled());
    let highlighter = Highlighter::with_registry(&Theme::default(), Arc::clone(&registry))?;
    let ids = highlighter.language_ids();
    let mut rows = vec![json!({"ids": ids, "highlighted": ids.iter().map(|id| registry.has_highlighter(id)).collect::<Vec<_>>(),
        "providers": ids.iter().map(|id| registry.provider_for(id)).collect::<Vec<_>>(),
        "prefix": ids.iter().map(|id| highlighter.requires_document_prefix(Some(id))).collect::<Vec<_>>()})];
    let names = ["", "rs", ".rs", "RS", "Rust", "js", "JSX", "ts", "md", "markdown", "sh", "zsh", "c++", "h", "py3", "yml", "gitcommit", "git-commit", "ps1", "xyz", "m", "markdown_inline", "html", "Dockerfile", "makefile", "s", "t"];
    for name in names {
        rows.push(json!({"name": name, "id": highlighter.language_id_for_name(name), "extension": highlighter.language_id_for_extension(name),
            "matching": highlighter.matching_language_ids(name), "injection": registry.id_for_injection_name(name), "highlighted": registry.has_highlighter(name), "provider": registry.provider_for(name)}));
    }
    let files = [
        "a.rs", "a.RS", "dir.d/b.py", "Makefile", "makefile", ".bashrc", "x.tar.gz", "a", "a.", ".rs", "a.d.ts", "COMMIT_EDITMSG", "Cargo.lock", "Cargo.toml", ".gitignore", "a.jsonc", "tsconfig.json",
        "a.blood", "a.fish", "a.hk", "a.zsh", "a.h", "a.hpp", "a.mjs", "a.tsx", "a.html", "a.yaml", "config", ".git/config", "a.conf", "a.lua", "a.md", "README", "/etc/hosts", "世界.rs", "Dockerfile", "a.ps1", "a.unknown",
    ];
    let sources = ["", "#!/bin/sh\n", "#!/usr/bin/env python3\nx\n", "#!/usr/bin/env -S deno run\n", "#!/usr/bin/fish", "#! /bin/zsh -l\n", "#!/usr/bin/env FOO=1 bash\n", "#!nothing\n", "# vim: ft=rust\n", "<!DOCTYPE html>\n", "%YAML 1.2\n"];
    for (index, file) in files.iter().enumerate() {
        rows.push(json!({"file": file, "id": highlighter.language_id_for_file(Some(file)), "tool": highlighter.tool_language_for_file(file),
            "sources": sources.iter().skip(index % 3).step_by(3).map(|source| json!([source, highlighter.language_id_for_source(Some(file), source)])).collect::<Vec<_>>()}));
    }
    for source in sources {
        rows.push(json!({"source": source, "id": highlighter.language_id_for_source(None, source), "tool": highlighter.tool_language_for_shebang(source.lines().next().unwrap_or("")),
            "detected": registry.detect_filetype(None, source).filetype}));
    }
    Ok(rows)
}
