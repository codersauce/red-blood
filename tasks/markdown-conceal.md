model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/conceal/types.blood
write: red/editor/markdown/conceal/parse.blood
write: red/editor/markdown/conceal/html_map.blood
write: red/editor/markdown/conceal/html_tags.blood
write: red/editor/display_layout/markdown.blood
write: red/editor/markdown/conceal/parse_tests.blood
write: red/editor/markdown/conceal/html_tests.blood
write: red/editor/display_layout/markdown_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "conceal"

# Hidden Markdown syntax

Fill in the bodies of `red/editor/markdown/conceal/{types,parse,html_map,html_tags}.blood` from `rust/red/src/editor/markdown_conceal.rs` (1 to 993), and in `red/editor/display_layout/markdown.blood` the functions of `Concealment` and `LineConcealments` and `merge_ranges`, from `rust/red/src/editor/display_layout.rs` (221 to 371). They find the bytes of a line that aren't shown: markers of emphasis, links, code, alerts, HTML tags and `==marks==`. No improvement is included.

- Leave `image_line_segments`, `wrap_concealed_line_segments` and `image_rows_with_declaration` in `display_layout/markdown.blood` as they are. They belong to a later job.
- `parse_concealment` calls `inline_formula` for formulas. Another worker writes that right now, so test with formulas switched off and name the tests that need it.
- The tests' names contain "conceal", so that the check at the top runs all of them. There have to be at least the Rust's own tests for `parse`, tags, alerts and marks, with the same inputs and results.
- The parser gives nested and overlapping ranges. A file with 2 MiB of `*a*` or `<b>` has to stay linear.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write the rest of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
