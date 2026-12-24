model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/lists.blood
write: red/editor/markdown/fence.blood
write: red/editor/markdown/outline.blood
write: red/editor/markdown/lists_tests.blood
write: red/editor/markdown/fence_tests.blood
write: red/editor/markdown/outline_tests.blood
write: red/editor/prompt/ex_commands.blood
write: red/editor/actions/dispatch.blood
write: red/editor/actions/pickers.blood
write: red/editor/input/key_actions.blood
write: red/editor/input/keymap_hints.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown task" && blood test red/editor --timeout 120 -k "markdown outline" && blood test red/editor --timeout 120 -k "code block"

# Tick tasks, jump by headings and copy code blocks

Fill in the bodies of `lists.blood`, `fence.blood` and `outline.blood` in `red/editor/markdown/`, and connect them to their keys and commands. The Rust is `rust/red/src/editor/markdown_{lists,fence,outline}.rs`, and `rust/red/src/editor.rs` 9484, 16271 to 16293, 17049 to 17082 and 19164. No improvement is included.

- `g T` ticks a task or takes the tick away. It's one step for `u`, `.` repeats it as in the Rust, and a count works as in the sessions `tasks_with_a_count`.
- Space o and `:MarkdownOutline` show the headings in a picker. When a language server claims Space o, or the file isn't Markdown, see how Rust red decides. Choosing a heading jumps there, moving through the list doesn't edit the text.
- `:yank-code-block` copies the block under the cursor into the register, with the Rust's message.
- `startup_markdown_injections` only finds the languages at the start of a file. Nothing calls it yet, leave it that way.
- `red.syntax` has the parsing already (`task_state_byte` and `markdown_outline`). Use it, don't write a second one.
- `red/fixtures/markdown.jsonl` has sessions named `tasks*`, `outline_*` and `copy_blocks`. Play them with `blood run red/play_recordings.blood -- --file markdown --name tasks`. Drawing Markdown isn't connected yet, so they may still differ in what's on the screen, but not in text, cursor or registers.
- The tests' names contain "markdown task", "markdown outline" or "code block", so that the check at the top runs all of them.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- `tasks/notes-markdown.md` has the table of places, with Rust and Blood lines. The Blood lines moved a little since then. `document` keeps one text per revision but each part parses it with its own options, and local pictures load during the paint.
- Two other sessions work in `red/editor` too. In files that aren't about Markdown, add as few lines as you can, and don't reorder or rename anything.
- **A buffer that isn't Markdown must cost nothing new:** one check of its language, no copies, no parses, no new entry in a cache. Every frame and every key press goes through this code.
- **Never change a recording, a skip list or a comparison.** If a session can't pass, say why in your reply.
- Also port the unit tests of the Rust by name that the earlier jobs left out because they needed the editor. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, the sessions that still fail with a reason for each group, and anything that you could not express or test.
