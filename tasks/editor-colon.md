model: astra
effort: high
kind: translate-unproven
write: red/commands/
write: red/editor/prompt/
write: red/editor/command_mode.blood
write: red/editor/actions/app.blood
write: red/editor/actions/files.blood
check: blood check && blood lint red/editor && blood lint red/commands && blood test red/commands

# The `:` commands

Replace every `todo.port` of step 3b in `red/commands/colon.blood`, `red/editor/prompt/`, `command_mode.blood`, `actions/app.blood` and `actions/files.blood`. This task includes the first part of **improvement 11** from `IMPROVEMENTS.md`, and nothing else in there. The comments in `colon.blood` say how today's four lists differ, and every difference that a user can notice stays.

Write `red/commands/colon_tests.blood`:

- Translate the Rust tests of `command_palette.rs`, `command.rs` and `command_completion.rs` that are about `:` names, short forms, `!` and completion, and aren't in `red.config.command` yet.
- One test goes through all 95 Rust spellings, every prefix of each, with and without `!`, and compares what runs with a table made from the Rust. Say in a comment how you got the table. Read the Rust for it, and never write an expected value that you only took from your own code.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
