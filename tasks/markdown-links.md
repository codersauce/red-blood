model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/links/index.blood
write: red/editor/markdown/outline.blood
write: red/editor/markdown/lists.blood
write: red/editor/markdown/fence.blood
write: red/editor/markdown/links/index_tests.blood
write: red/editor/markdown/outline_tests.blood
write: red/editor/markdown/lists_tests.blood
write: red/editor/markdown/fence_tests.blood
write: red/syntax/syntax.blood
write: red/syntax/live.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown link" && blood test red/editor --timeout 120 -k "markdown outline" && blood test red/editor --timeout 120 -k "markdown task" && blood test red/editor --timeout 120 -k "markdown fence"

# Links, the outline, tasks and copying code

Fill in the bodies of `red/editor/markdown/links/index.blood` from `rust/red/src/editor/markdown_links.rs` (1 to 213), `outline.blood` from `markdown_outline.rs`, `lists.blood` from `markdown_lists.rs`, and `fence.blood` from `markdown_fence.rs` and `editor.rs:9484`. No improvement is included.

- `LinkIndex.parse` uses tables and strike-through and wants to hear about references without a definition. `cmark.Parser.next_with_broken_link_callback` gives those. The headings with their names for links come from `red.syntax.markdown_outline.headings`.
- `links/follow.blood` isn't part of this job.
- Task markers: `red.syntax.document.task_state_byte` exists, but `red.syntax.Trees` doesn't offer it to the editor yet. Add that in `red/syntax/`, in the way its other functions are offered, with as few lines as possible, because another session works in that package.
- `open_markdown_outline` opens a picker. `red/editor/pickers/` and `red/editor/actions/pickers.blood` show how the editor opens one. Selecting an entry jumps and adds to the jump list, and doesn't change the text or the undo history.
- Copying a code block and toggling a task go through the same functions as every other yank and edit (`red/editor/edit/`), so undo, registers and the message line behave the same.
- The names of the tests contain "markdown link", "markdown outline", "markdown task" and "markdown fence", so that the check at the top runs all of them.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write the rest of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
