model: ada
effort: high
kind: signatures
write: red/ui/prompt_buffer/
write: red/ui/selection.blood
write: red/ui/line_field.blood
write: red/ui/package.blood
write: red/editing/textarea/
write: red/editing/package.blood
check: blood check && blood lint red/ui && blood lint red/editing

# Declare red's text fields in Blood

Write the types and signatures of everything that people type text into outside a file: the multi-line prompt with its small Vim and its history, and the fields of one line. Other workers fill in the bodies, and the plugin session builds its text panels on these types, so they have to be right the first time. The Rust is `rust/red/src/editing/textarea.rs`, `editing/textarea/vim.rs`, `ui/prompt_buffer.rs` and `ui/selection.rs`. "UI and command palette" in `PLAN.md` decides the files. This task includes the text fields of **improvement 13** in `IMPROVEMENTS.md`, and nothing else in there.

**Files**

- `red/editing/textarea/`: `area` and `vim`. `TextArea`, `EditState`, `RegisterContent`, `TextAreaOutcome`.
- `red/ui/prompt_buffer/`: `buffer`, `events`, `history_search`. `PromptBuffer`, `PromptInput`, `PromptKeyPolicy`, `first_prompt_line`, `normalize_prompt_newlines`.
- `red/ui/selection`: `SelectionViewport` and `FollowTailViewport`. It's small, so port it completely, with Rust's own tests in `selection_tests.blood` if you like.
- `red/ui/line_field`, for improvement 13: one field for the seven places that the improvement lists. Read all seven in the Rust. Options say what differs, above all what Backspace removes and what happens to pasted lines. Put a table of the seven with their options in the comment on top or in your reply.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/ui/prompt_buffer.rs:367 handle_event")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- Find out who uses each function in the rest of red before you decide what's public: `ui/agent_composer.rs`, `ui/inline_assist.rs` and `plugin/panel.rs` come in later phases, but their calls count. Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.
- The keys come as `tty.Event`, widths and graphemes from `red.text`, the layout from `red.text`'s text layout, and Vim commands from `vimlet`, as in `red/editor/file_vim`.

**Decisions that matter most**

- **A text area has a real `Buffer`,** but it never joins the editor's documents, and nothing in it may change a file, a register of the editor or its undo tree. Say who owns the `BufferIds`, since Rust draws them from a global counter.
- **No key may copy a whole prompt of 128 KB more often than Rust red does.**
- **`red/ui/fixtures/prompts.jsonl`** has 200 recorded sessions, and `tools/recorder/red_parts/dialogs.rs` says in `prompt` how they were played. Check that your signatures can play them and give every value that a step records.

Don't write other tests into the project. Reply with the design decisions, each in a few sentences, what callers have to do differently from the Rust, in which order the files can be filled in, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
