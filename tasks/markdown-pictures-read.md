model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/images/hints.blood
write: red/editor/markdown/images/probe.blood
write: red/editor/markdown/images/parse.blood
write: red/editor/markdown/images/hints_tests.blood
write: red/editor/markdown/images/probe_tests.blood
write: red/editor/markdown/images/parse_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown questions probe" && blood test red/editor --timeout 120 -k "markdown questions presentation" && blood test red/editor --timeout 120 -k "markdown questions line"

# Terminals and picture lines

Fill in the bodies of `red/editor/markdown/images/{hints,probe,parse}.blood` from `rust/red/src/editor/markdown_images.rs`: 60 to 187, 1086 to 1361 and 1363 to 1695. They find out what the terminal can show, and read a line that consists of one picture. No improvement is included.

- `probe_terminal` writes to the terminal, waits at most 60 ms and reads the answer. It runs before the editor's own reader starts. Keep the rule that nothing is asked unless standard input is a terminal, and the fallback to the size in pixels from the operating system. Test it with a scripted terminal, as `red/editor/terminal_*_tests.blood` and the tests of `pkg/tty` do, never with the real one.
- The answers can be cut off, repeated or wrong. `da1_has_sixel` calls itself, so make sure a long hostile answer can't use up the stack, and keep the result the same.
- `images_parse_document` gets one text with the starts of its lines. It uses plain CommonMark, as in the Rust, and decides which lines are in code or a comment.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write the rest of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
