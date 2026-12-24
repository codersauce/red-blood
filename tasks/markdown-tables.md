model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/tables/types.blood
write: red/editor/markdown/tables/parse.blood
write: red/editor/markdown/tables/project.blood
write: red/editor/markdown/tables/types_tests.blood
write: red/editor/markdown/tables/parse_tests.blood
write: red/editor/markdown/tables/project_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown table"

# Tables with aligned columns

Fill in the bodies of `red/editor/markdown/tables/{types,parse,project}.blood` from `rust/red/src/editor/markdown_tables.rs`: 1 to 166, 487 to 1129. They read the tables of a file and lay each one out with aligned columns, where every drawn cell knows its source column. No improvement is included.

- Tables parse with only tables switched on, so `~~x~~` keeps its marks in a cell.
- `project_row`, `project_delimiter` and `projected_segment` add their row to `projections`, and the segment's `payload` is its index there plus one (`display_layout/segment.blood` and `state/layout.blood` describe it).
- The names of the tests contain "markdown table", so that the check at the top runs all of them. Most tests in the Rust need the whole editor. Port those that need only `parse` and `layout`, and take what they expect from them.
- Word wrapping in cells uses the port of `TextLayout` in `red.text`. Wide letters, tabs in both editing models, and narrow windows where not every column fits are the difficult cases.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write the rest of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
