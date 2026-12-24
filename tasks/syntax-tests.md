model: astra
effort: high
kind: tests
write: red/syntax/recorded/
write: red/syntax/highlighter/highlight_tests.blood
write: red/syntax/highlighter/markdown_tests.blood
write: red/syntax/highlighter/viewport_tests.blood
write: red/syntax/textobjects/service_tests.blood
write: red/syntax/syntax_indent/indentation_tests.blood
write: red/syntax/explore/explore_tests.blood
check: blood check && blood lint red/syntax

# Write the tests for colors, text objects, indentation and exploring

The signatures in `red/syntax` are final, but most bodies still end the program with `todo.port`. So your tests compile and can't pass yet. Others port the code at the same time and can't change your tests, so translate them exactly. The Rust is in `rust/red/src`.

**1. The recordings**, in `red/syntax/fixtures`. `tools/recorder/red_parts/{samples,colors,structure,explore}.rs` and `tools/recorder/viewport.rs` wrote them from Rust red and show what each field means. The players go into `red/syntax/recorded/`, one file per subject, with the shared parts (edits, `hash`, styles as text) in a file of their own.

- `colors.jsonl`: all spans of 30 files. `distinct` is the theme `fixtures/distinct.json`, `default` is the theme without a file.
- `color_edits.jsonl`: the number and hash of the spans after each edit, with a fresh parse.
- `viewports.jsonl`: the visible rows while someone scrolls and types, through `viewport_highlight_spans` with one `Viewport`. Also check `parsed`, the part of the file that red read. Rust red answers in two ways after a few edits of broken code: `hash` is what it showed, and `fresh` is what a new highlighter shows. The port may give either of the two there. Without `fresh`, only `hash` is right.
- `objects.jsonl`, `object_edits.jsonl`: selections, motions and swaps at many positions, also after edits. Use one buffer that gets edited, so that the tree is updated and not parsed anew.
- `indents.jsonl`, `indent_edits.jsonl`: the same for indentation. `hash` is the answer of a new indenter for all lines, and `kept`, where it's there, is that of the one that followed the edits. The port may give either of the two.
- `explore.jsonl`, `explore_sessions.jsonl`: the analysis, and random questions and actions of a session.

Each test runs all of its recordings, and goes on after a file that differs. When it fails it shows how many steps differ and the first few, with file, step, the answer and the expected one. It also checks how many it ran. Make one test per recording file and language where that makes a failure easier to place. A test that takes more than ten seconds in the end has to be split.

**2. Rust's own tests.** Translate them with a sentence as name, the same inputs and the same expected values:

- `highlighter.rs`, from `fn markdown_html_blocks_and_inline_tags_use_html_scopes` on, and `highlighter/markdown_inline.rs` and `markdown_lists.rs`. Leave out Husk, and the tests that only ask whether old captures were reused, whether a cache was hit, or what stays in a cache: improvement 14 in `IMPROVEMENTS.md` drops those. Where such a test also compares with a fresh parse, keep that part. Others translate the tests about the registry, installing languages, commits and `.conf` files.
- `editor.rs`: the tests whose names begin with `viewport_highlight`, and those about YAML, Python, Fish, Blood and Markdown fences in a viewport (39850 to 40350). Where they look into the cache for `start_line`, ask the viewport.
- `textobjects.rs` (12), `syntax_indent.rs` (7, with `tests/fixtures/indent/bundled.json`: copy it to `red/syntax/recorded/indent.json`), and `explore/` (15).

If a signature gives a test no way to ask, say so instead of leaving the test out silently.

**Rules**

- Follow `PORTING.md`. Tests read like the ones in `red/syntax/matchit`.
- Don't change a recording, `package.blood` or the code.

Reply with the list of tests that you left out and why, and anything in the Rust that looks like a bug: file, line and shortest input.
