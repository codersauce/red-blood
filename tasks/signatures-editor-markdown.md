model: ada
effort: high
kind: signatures
write: red/editor/markdown/
write: red/editor/display_layout/
write: red/editor/scroll/rows.blood
write: red/editor/state/
check: blood check && blood lint red/editor

# Declare Markdown and pictures in the editor

Write the types and signatures for how the editor shows Markdown, so that other workers can fill in the bodies file by file. The Rust is `rust/red/src/editor/markdown_*.rs` (blocks, conceal, fence, frontmatter, images, links, lists, math, outline, tables) and the parts of `editor.rs` and `editor/rendering.rs` that call them: `editor.rs` 1492 to 1520, 5503 to 5575, 6590 to 7084, 7847, 9484, 9824, 16271 to 16293, 17049 to 17082, 17944, 18314 to 18396, 18537 to 18567 and 19164; `rendering.rs` 1418, 1539, 1667, 1690, 2171, 4034 and 4054. The tables in `PLAN.md` decide the files, all under `red/editor/markdown/`. This task includes improvements **8** and **19** from `IMPROVEMENTS.md`, and nothing else in there.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- State goes into `red/editor/state/`, next to what belongs with it. New fields have defaults, so nothing that exists today has to change. Everything that works today keeps working: the guards in `state/later.blood` stay as they are.
- **Don't connect anything.** Other sessions change `actions/`, `events/`, `input/`, `prompt/`, `mouse/` and `rendering/` right now. Say in your reply exactly which arm, key or command has to call what, with file and line in the Rust and in the port.
- **Mermaid is left out.** `markdown_mermaid.rs` isn't ported: a Mermaid fence stays source text, as with `markdown_mermaid = false`.

**What to look at closely**

- **Improvement 8.** `display_layout/segment.blood` has `RowKind` with four kinds, and `cache.blood`, `lines.blood` and `scroll/rows.blood` have the memory per line and the walker. Table, image and block rows need their payloads, and the memory has to know everything that changes a row: options, the revealed range, the image states, the width. Text rows are by far the most common and must not get more expensive. Keep every point under "Keep", above all that drawing looks for blocks before images, and scrolling does it the other way round.
- **Improvement 19.** One parsed document per file and revision, which tables, links, blocks, concealment, the outline and formulas all read. Say who owns it, when it's thrown away, and how an edit during a paint is ruled out. The modules parse with different options today, and results depend on it: `~~x~~` isn't struck in tables, for example. List each module's options and how one document serves them. Pictures on disk are checked once per paint, a changed picture shows with the next paint, and `markdown_images = "off"` reads and downloads nothing.
- `pkg/cmark`, and in `red/syntax` the outline and the fences, exist already. Use them where they give what the Rust uses.
- **Pictures.** Loading, decoding and downloading may not hold up the main loop. `red/system/children/` has the service for child programs, `red/system/` the background jobs. Say for each step where it runs, what wakes the loop, what cancels it, and what limits its memory. Keep the Rust's limits.
- Blood's `image` package decodes PNG, JPEG and GIF. Its pixels are the same as Rust's for 8-bit PNG and for GIF. They differ by at most 1 of 255 for 16-bit PNG and by at most 4 for JPEG, which is a known difference. Its `resample` rounds like Pillow, not like Rust, so `images/resample` ports the filters of Rust's `image` crate 0.25.10 (`imageops/sample.rs`) instead.
- What goes to the terminal has to be the same bytes in the same order: kitty, iTerm2 and Sixel, inside tmux too, and what gets deleted at the end. Say how the parts can be tested without a terminal.

**What proves the bodies later**

- `red/editor/markdown/fixtures/questions.jsonl`: 1,029 direct questions to the Rust, each `[question, input, answer]`, about decoding, resizing, cells, grids, terminals, lines with pictures, dialogs over pictures, formulas and placeholders. `tools/recorder/graphics.rs` shows how each was asked. Every function asked there needs a signature that a test can call directly.
- `red/fixtures/markdown.jsonl` (223 sessions) and `red/fixtures/pictures.jsonl` (146) with whole screens and, in the field `graphics`, what goes to the terminal. `sent` in `tools/recorder/graphics.rs` describes the format.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a split into jobs that can be done at the same time, with the files and the questions or recordings of each, what has to be connected afterwards, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
