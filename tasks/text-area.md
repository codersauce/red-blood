model: astra
effort: high
kind: translate
write: red/editing/textarea/
write: red/editing/package.blood
check: blood check && blood lint red/editing && blood test red/editing --all-reaching

# The text area and the one-line field

Fill in the bodies in `red/editing/textarea/`: `line_field.blood`, `area.blood` and `vim.blood`. The Rust is `rust/red/src/editing/textarea.rs` and `rust/red/src/editing/textarea/vim.rs`. A text area is the small editor inside prompts and agent dialogs, with its own Vim state, registers and undo. The signatures are decided and merged, so keep them. If one can't work, say so in your reply and change as little as possible.

This task includes improvement **13** from `IMPROVEMENTS.md` for `line_field.blood`, and nothing else in there. One field with options replaces seven copies in red. The table at the top of `red/ui/line_field.blood` lists the seven presets and their Rust files. Read each of those Rust files where it edits its query, because the field has to do exactly what each one does today.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- `red/editor/file_vim/` drives the same Vim engine for files, with a borrowed rope as its text. Do it the same way here, and don't copy the whole text per key. Anything both could share but can't without touching `red/editor` goes into your reply.
- **An edit that fails halfway may not leave text and undo history apart.** `red.text.buffer` has the transactions for that.
- Port every unit test of both Rust files under its name, in `area_tests.blood` and `vim_tests.blood`. Add tests in `line_field_tests.blood` for each of the seven presets: typing, pasting text with line breaks and control characters, the byte limit at its edge, erasing a character made of several code points, and a movable cursor in the middle of one. Take each expected value from the Rust function named in the table, by reading it closely, and name that function in the test.
- The 200 recorded prompt sessions in `red/ui/fixtures/prompts.jsonl` play these files through `red/ui/prompt_buffer`. That's the next job. Its `todo.port` bodies stay as they are.
- Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
