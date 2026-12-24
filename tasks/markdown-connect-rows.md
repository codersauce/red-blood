model: ada
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown" && blood test red/editor/display_layout --timeout 120 && blood test red/editor/scroll --timeout 120

# Show Markdown in the editor

All parts exist: tables, hidden markup, rendered blocks, links, and the document that holds them. Nothing calls them yet. Fill in `red/editor/markdown/tables/scroll.blood`, the one file with open bodies, and connect everything, so that the editor lays out, draws, scrolls and clicks Markdown files as Rust red does. This includes improvements **8** and **19** from `IMPROVEMENTS.md`, with their "Keep" points. Pictures stay out: a later job connects them. Leave a picture's rows, `ImageHost`, `ImageStage` and `observe_graphics` alone, but don't build anything that makes them harder to add.

- **Layout and frames** (`geometry/window_layout.blood`, `rendering/frame.blood`): prepare the documents and windows once before painting. Compare the generation of the Markdown rows before both viewport caches are used, in `viewport_matches` too. An old layout after a change, a switched option or a moved cursor is the most likely mistake here.
- **Drawing** (`rendering/content.blood` and the path that repaints only the cursor's rows): blocks, then tables, then source, and HTML and alerts on top of source. Highlights have to cover lines that a block hides.
- **Moving and scrolling** (`state/later.blood`, `actions/motions.blood`, `actions/scrolling.blood`, `selection.blood`, `scroll/`): `expanded_markdown_active` counts pictures, `markdown_tables_or_blocks_active` doesn't. The Rust looks at blocks first in one place and at pictures first in another. Keep each.
- **Mouse, selection and the cursor's column** go through the row that was painted, before the click reveals the source under it.
- **Switches:** `:markdown-tables`, `:markdown-conceal`, `:markdown-extended-marks`, `:markdown-frontmatter` and `:markdown-math`, and the row restored when a mode changes. Mermaid stays out.
- `red/fixtures/markdown.jsonl` has 223 sessions of Rust red. Play them with `blood run red/play_recordings.blood -- --file markdown`. Its other options are in that file. Most of the ones without links and pictures have to pass. The two sessions of tables in `lib.jsonl`, named `editor.markdown_tables`, belong here too.
- Play all other recordings at the end as well (`--all`). Files that aren't Markdown must play as before.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- `tasks/notes-markdown.md` has the table of places, with Rust and Blood lines. The Blood lines moved a little since then. `document` keeps one text per revision but each part parses it with its own options, and local pictures load during the paint.
- Two other sessions work in `red/editor` too. In files that aren't about Markdown, add as few lines as you can, and don't reorder or rename anything.
- **A buffer that isn't Markdown must cost nothing new:** one check of its language, no copies, no parses, no new entry in a cache. Every frame and every key press goes through this code.
- **Never change a recording, a skip list or a comparison.** If a session can't pass, say why in your reply.
- Also port the unit tests of the Rust by name that the earlier jobs left out because they needed the editor. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, the sessions that still fail with a reason for each group, and anything that you could not express or test.
