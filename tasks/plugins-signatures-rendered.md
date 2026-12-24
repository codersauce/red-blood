model: ada
effort: high
kind: signatures
write: red/ui/markdown/
write: red/ui/markdown.blood
write: red/ui/text_link.blood
write: red/ui/text_link_tests.blood
write: red/ui/rendered_tests.blood
check: blood check && blood lint red/ui

# Declare how red shows Markdown, code and diffs in panels, with the tests

Declare every type and function that other files need from `rust/red/src/ui/markdown.rs` and `rust/red/src/ui/text_link.rs`, with a doc comment where the name doesn't say enough. Bodies call `todo.port("src/ui/markdown.rs:LINE name")`, except for those of one or two lines. Three later jobs write the bodies at the same time, so declare the private functions that they share, too, and put each body into one of these groups of files:

1. `text_link`, `markdown/spans`, `markdown/wrap`
2. `markdown/types`, `markdown/renderer`, `markdown/lines`
3. `markdown/table`, `markdown/code`, `markdown/diff`

Improvements: none. The names follow the Rust. A file of the package can also be `red/ui/markdown.blood` instead of a folder with `types`, if that reads better.

- **Who uses it:** panels and workspaces of plugins, hover, completion documentation, signature help, release notes, and the history of inline agents. Rust's callers show what they need: `rg "markdown::|text_link::" rust/red/src`.
- **The highlighter is a parameter**, as in Rust, because plugins and the editor have different ones. Look at `red/syntax/highlighter/` for what's there. Without one, code has no colors.
- `pkg/cmark` replaces `pulldown_cmark`, `red.editing.diff` or `line_hunks` the crate `similar`, and `red.theme.DiffPalette` exists.
- Long conversations get rendered again when the window changes its width. So spans should be cheap: think about when a text can be borrowed or shared instead of copied, but keep it simple.

**Write the tests now.** They compile and fail when they run.

- Translate the Rust tests in both files, except those that test private helpers that don't exist here.
- `rendered_tests.blood` replays `red/ui/fixtures/links.jsonl` (4,064 texts) and `rendered.jsonl` (2,009 rows). `tools/recorder/red_parts/rendered.rs` shows how they were recorded. Compare every field. Each kind of row (`plain`, `wrap`, `markdown`, `code`, `source`, `diff`) gets a test of its own that counts its rows, and `markdown` gets several, so that they run at the same time. A failure names the line of the recording and the first rendered line that differs, with both versions.

If a signature turns out to be hard, or you see a likely bug in the Rust, say so in your reply, with the file, the line and the shortest input. Follow `PORTING.md`.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
