model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/document.blood
write: red/editor/markdown/conceal/view.blood
write: red/editor/markdown/tables/view.blood
write: red/editor/markdown/blocks/view.blood
write: red/editor/state/markdown.blood
write: red/editor/markdown/document_tests.blood
write: red/editor/markdown/conceal/view_tests.blood
write: red/editor/markdown/tables/view_tests.blood
write: red/editor/markdown/blocks/view_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown document" && blood test red/editor --timeout 120 -k "markdown window"

# One text per Markdown file, and what each window shows of it

Fill in the bodies of `red/editor/markdown/document.blood`, `red/editor/state/markdown.blood`, and of `conceal/view.blood`, `tables/view.blood` and `blocks/view.blood`, except for the functions whose names begin with `paint_` or `render_`. Those belong to another worker. The Rust is in `rust/red/src/editor/`: `markdown_conceal.rs` 994 to 1340, `markdown_tables.rs` 167 to 343, `markdown_blocks.rs` 411 to 705, and `rust/red/src/editor.rs` 1492 to 1520, 5503 to 5575 and 20808 to 20840. This is improvement **19** from `IMPROVEMENTS.md`, and the key for improvement **8**.

- A document keeps one copy of the text per file and revision, up to 2 MiB. Each part gets parsed when an enabled feature first needs it, and only once per revision. `copies` and `parses` count that. Show with a test how many copies and parses 100 cursor moves, a split and an edit cause: moves and splits cause none.
- `markdown_row_key` has to hold everything that changes a row, and nothing that changes with scrolling. If something is missing, red shows old rows. If there's too much, every key press lays out the file again. Go through the Rust's `LayoutCacheKey` field by field, and say in your reply where each one went.
- What a mode, a selection, a search or several cursors reveal as source is different for text, tables, pictures and blocks. Port each one as it is, also where they seem to disagree.
- The switches (`:markdown-tables` and so on) change only the current window or the whole editor, as in the Rust, with the same messages.
- The tests' names contain "markdown document" or "markdown window", so that the check at the top runs all of them.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write other parts of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
