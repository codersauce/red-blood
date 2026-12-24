//! Asks red's release notes. Part of `tools/recorder`, not of red. `setup` puts it at `src/whats_new/recorder.rs`.
use std::path::Path;

use serde_json::{json, Value};

use super::*;
use crate::recorder::{lines, Random};

const LINES: [&str; 30] = [
    "", "", "# Changelog", "### Features", "### Features", "### Bug Fixes", "### Performance", "###  bug fixes ", "### Chores", "#### Features",
    "- **editor:** New thing ([#2](https://github.com/codersauce/red/issues/2)) ([abcdef0](https://github.com/codersauce/red/commit/abcdef0123456789))",
    "- Two ([abcdef0](https://github.com/a/b/commit/abcdef0)) and ([1234567](https://github.com/a/b/commit/1234567890)), closes [#3](x)",
    "- Short hash ([abcdef](https://github.com/a/b/commit/abcdef))", "- Capitals ([ABCDEF0](https://github.com/a/b/commit/ABCDEF0))",
    "- Nested ([abcdef0](https://github.com/a/commit/abcdef0/commit/abcdef01))", "- No owner ([abcdef0](https://github.com//commit/abcdef0))",
    "- Elsewhere ([abcdef0](https://gitlab.com/a/b/commit/abcdef0))", "-  \u{a0}Spaces\t([abcdef0](https://github.com/a/b/commit/abcdef0))  ",
    "- ([abcdef0](https://github.com/a/b/commit/abcdef0))", "- Unfinished ([abcdef0](https://github.com/a/b/commit/abcdef0)", "* Star", "  - Indented",
    "- Größe 世界 👍", "- Plain", "- Plain\r", "## Installation", " ## Checksums ", "## Full Changelog", "## Contributors", "Text [0.4.0]",
];
const HEADINGS: [&str; 14] = [
    "## [0.5.0](https://example.test/0.5) (2026-08-13)", "## [0.4.0]", "## [v0.3.0](x)", "## [vv0.2.1]", "## [0.5.0-rc.1]", "## [0.10.0]", "## [next]", "## [0.4]",
    "## 0.4.0", "## [0.4.0", "# [0.4.0]", "## [0.5.0+build.2]", "## [01.2.3]", "## []",
];
const VERSIONS: [&str; 13] = ["0.5.0", "0.5.0", "0.4.0", "0.3.0", "0.2.1", "0.9.0", "0.10.0", "0.5.0-rc.1", "0.5.0+build.2", "next", "", "v0.5.0", " 0.5.0"];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    let version = env!("CARGO_PKG_VERSION");
    let mut found = Vec::new();
    for seen in [None, Some(version), Some("0.16.0"), Some("0.14.2"), Some("0.1.0"), Some("9.0.0"), Some("x")] {
        let notes = ReleaseNotes::bundled(version, seen);
        found.push(json!({"bundled": version, "seen": seen, "markdown": notes.markdown, "highlights": notes.highlights_markdown(), "url": notes.release_url}));
    }
    for campaign in campaigns() {
        found.push(json!({"campaign": campaign, "highlights": notes("## x", "0.5.0").campaign_highlights(&campaign)}));
    }
    found.extend((0..150).map(changelogs));
    found.extend((0..100).map(releases));
    std::fs::write(folder.join("whats_new.jsonl"), lines(found))?;
    Ok(())
}

fn notes(markdown: &str, version: &str) -> ReleaseNotes {
    ReleaseNotes { version: version.into(), markdown: markdown.into(), release_url: "https://example.test/notes".into(), published_at: None }
}

fn campaigns() -> Vec<String> {
    let story = |title: &str, channels: &str| format!("[[stories]]\ntitle = \"{title}\"\nchannels = {channels}\n");
    let many: String = (0..8).map(|number| story(&format!("Story {number}"), "[\"x\", \"in_app\"]")).collect();
    let start = "version = \"0.5.0\"\n";
    vec![
        format!("{start}{}{}", story("Jump to annotated source", "[\"in_app\"]"), story("Social only", "[\"x\"]")),
        format!("{start}{many}"),
        format!("{start}{}", story("Nowhere", "[]")),
        format!("{start}{}", story("Wrong kind", "\"in_app\"")),
        format!("{start}{}{}", story("Fine", "[\"in_app\"]"), story("Number", "[\"in_app\", 3]")),
        format!("{start}{}[[stories]]\nchannels = [\"in_app\"]\n", story("Fine", "[\"in_app\"]")),
        format!("{start}{}[[stories]]\ntitle = \"No channels\"\n", story("Fine", "[\"in_app\"]")),
        format!("{start}extra = true\nstories = []"),
        start.into(),
        "version = \"next\"\nstories = []".into(),
        "version = \"0.6.0\"\nstories = []".into(),
        "version = 5\nstories = []".into(),
        "not valid toml = [".into(),
        String::new(),
    ]
}

fn text(random: &mut Random, most: usize, headings: usize) -> String {
    let mut found = Vec::new();
    for _ in 0..random.below(most) {
        found.push(if random.below(headings) == 0 { HEADINGS[random.below(HEADINGS.len())] } else { LINES[random.below(LINES.len())] });
    }
    found.join("\n") + ["", "\n", "\n\n"][random.below(3)]
}

fn changelogs(seed: usize) -> Value {
    let mut random = Random(seed as u64 * 97 + 3);
    let changelog = text(&mut random, 60, 6);
    let version = VERSIONS[random.below(VERSIONS.len())];
    let seen = [None, Some(VERSIONS[random.below(VERSIONS.len())])][random.below(2)];
    let notes = ReleaseNotes::from_changelog(&changelog, version, seen);
    json!({"changelog": changelog, "version": version, "seen": seen, "markdown": notes.markdown, "highlights": notes.highlights_markdown(), "url": notes.release_url})
}

fn releases(seed: usize) -> Value {
    let mut random = Random(seed as u64 * 113 + 29);
    let mut release = json!({});
    release["tag_name"] = json!(["v0.5.0", "v0.5.0", "v0.5.0", "v0.5.0", "0.5.0", "v0.6.0"][random.below(6)]);
    if random.below(8) > 0 {
        release["body"] = json!(text(&mut random, 25, 9));
    }
    if random.below(3) > 0 {
        release["html_url"] = [json!("https://github.com/codersauce/red/releases/tag/v0.5.0"), json!("https://github.com/x"), Value::Null][random.below(3)].clone();
    }
    if random.below(5) > 0 {
        let days = ["2026-08-13T21:03:28Z", "2026-08-03T21:03:28Z", "2026-12-31T23:30:00-03:00", "2026-01-01T00:10:00+09:00", "2026-02-30T00:00:00Z", "2026-08-13", "", "soon"];
        release["published_at"] = json!(days[random.below(days.len())]);
    }
    if random.below(3) == 0 {
        release["draft"] = [json!(false), json!(false), json!(false), json!(true), json!("no")][random.below(5)].clone();
    }
    let mut payload = release.to_string();
    if random.below(20) == 0 {
        payload.truncate(9);
    }
    let fallback = notes(&text(&mut random, 40, 5), "0.5.0");
    let answer = match ReleaseNotes::from_github_json(payload.as_bytes(), "0.5.0", &fallback) {
        Ok(found) => json!({"markdown": found.markdown, "url": found.release_url, "published_at": found.published_at, "highlights": found.highlights_markdown()}),
        Err(error) => json!({"error": error.to_string()}),
    };
    json!({"payload": payload, "bundled": fallback.markdown, "answer": answer})
}
