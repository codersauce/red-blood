model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/links/follow.blood
write: red/editor/markdown/links/follow_tests.blood
write: red/editor/state/markdown.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown follow"

# Follow links in Markdown files

Fill in the bodies of `red/editor/markdown/links/follow.blood` from `rust/red/src/editor/markdown_links.rs` (214 to 501), and `clear_link_destination` from `rust/red/src/editor.rs:20575`. `g x` opens the link under the cursor, `C-w x` opens it in a window next to it, which later links use again. No improvement is included.

- Everything about the target gets checked before anything changes: a missing file, a missing heading or a line that doesn't exist leaves buffers, windows and the jump list as they were. Keep the Rust's messages word by word.
- The index of links comes from the document (`document.blood`), which another worker writes right now. Use `markdown_link_index` as the only place that reads it, and give it a hand-made document in your tests.
- Web addresses go through `open_external_url` in `red/editor/external_url.blood` with its check of the scheme. **No test may start `open` or `xdg-open`.** Use the fake child from `external_url_tests.blood`.
- `red/fixtures/markdown.jsonl` has 30 sessions named `follow_*`, with files, jumps and splits. They can't run before everything is connected. Read them to see what red does.
- The tests' names contain "markdown follow", so that the check at the top runs all of them. Port the Rust's tests in `markdown_links.rs` by name.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write other parts of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
