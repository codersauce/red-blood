model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown"

# Follow links in the editor

`red/editor/markdown/links/` exists, and nothing calls it yet. Connect it. The Rust is `rust/red/src/editor.rs` 20560 to 20578, 4344, 24066 and 29567, and `rust/red/src/editor/markdown_links.rs`.

- `g x` and `C-w x` follow the link under the cursor. The keys are in the default settings already.
- The window that `C-w x` opened stays the target for later links until it's closed or cleared. Closing windows and buffers has to keep that table right (`panes/layout.blood`, `windows.blood`, `documents/buffers.blood`).
- A jump by a link goes into the jump list, except where Rust red leaves it out.
- **No test may start `open` or `xdg-open`.** Use the fake child from `external_url_tests.blood`.
- `red/fixtures/markdown.jsonl` has 30 sessions named `follow_*`. Play them with `blood run red/play_recordings.blood -- --file markdown`.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- `tasks/notes-markdown.md` has the table of places, with Rust and Blood lines. The Blood lines moved a little since then. `document` keeps one text per revision but each part parses it with its own options, and local pictures load during the paint.
- Two other sessions work in `red/editor` too. In files that aren't about Markdown, add as few lines as you can, and don't reorder or rename anything.
- **A buffer that isn't Markdown must cost nothing new:** one check of its language, no copies, no parses, no new entry in a cache. Every frame and every key press goes through this code.
- **Never change a recording, a skip list or a comparison.** If a session can't pass, say why in your reply.
- Also port the unit tests of the Rust by name that the earlier jobs left out because they needed the editor. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, the sessions that still fail with a reason for each group, and anything that you could not express or test.
