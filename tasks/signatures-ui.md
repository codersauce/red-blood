model: ada
effort: high
kind: signatures
write: red/ui/
check: blood check && blood lint red/ui

# Declare the base of red's user interface in Blood

Write every type and function signature of the part of `red.ui` that phase 3 needs, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src/ui`, plus `terminal_output.rs`. "Architecture" and "Which Blood files each big Rust file becomes" in `PLAN.md` decide the packages and files. This task includes **improvement 12** from `IMPROVEMENTS.md`, and nothing else in there.

**Files**

- `render_buffer/cells`, `render_buffer/text`, `render_buffer/diff`, `dialog`, `geometry`, `icons`, `spinner`, `terminal_output`, `ui`, `view`, `statusline_layout/styles`, `confirmation/layout`, `confirmation/dialog`, `action_bar/action`, `action_bar/bar`, `action_bar/pack`, `action_bar/menu`.
- New, for improvement 12: `dialogs`.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/ui/render_buffer.rs:325 set_text")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away. See `red/system` and `red/text` for how effect rows and linear arguments stay checked.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.

**Decisions that matter most**

- **`Dialog` is a closed enum (improvement 12).** It starts with the kinds that phase 3 has, such as `Confirmation` and the action menu, and later phases add theirs. Read all 22 types that implement `Component` in `ui/mod.rs:130` and look at who calls each of its 34 methods. Keep as shared calls only what every dialog really answers: draw, events, size, cursor and the like. Everything that asks for one kind of dialog becomes a `match` in its caller. Put a table of the 34 in your reply: shared, a match, or gone. `probes/deriveprobe` shows how Blood writes the code that passes shared calls on. Dialogs get the theme when they're drawn and don't keep a copy.
- **`RenderBuffer` holds every cell of the screen** and gets compared with the last one for each paint. A cell should be small, without an allocation of its own for normal text, but it has to hold long grapheme clusters, too. Decide how, measure the diff of two 200 by 60 screens in a small program, and give the numbers.
- **`terminal_output` writes with `pkg/tty`.** Read its README. The bytes that red sends are recorded in `red/fixtures/editing.jsonl` only as screens, so the port may group its bytes differently if the screen ends up the same. Say what you kept.
- **Theme types** come from `red.theme`, actions and settings from `red.config`, widths and graphemes from `red.text`.
- **Drawing never fails in practice.** The Rust returns `anyhow::Result` everywhere. Find out which errors can occur, and leave the rest out.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
