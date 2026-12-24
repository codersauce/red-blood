model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/conceal/view.blood
write: red/editor/markdown/tables/view.blood
write: red/editor/markdown/blocks/view.blood
write: red/editor/markdown/images/view.blood
write: red/editor/markdown/conceal/paint_tests.blood
write: red/editor/markdown/tables/paint_tests.blood
write: red/editor/markdown/blocks/paint_tests.blood
write: red/editor/markdown/images/paint_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown paint"

# Paint tables, blocks, pictures, alerts and HTML

Fill in the bodies of the painting functions: `paint_markdown_alert_segment` and `paint_markdown_html_segment` in `red/editor/markdown/conceal/view.blood` (`rust/red/src/editor/markdown_conceal.rs` 1089 to 1221), `alert_color` there, `render_projected_segment_in_window` in `tables/view.blood` (`rendering.rs` 3047), `paint_markdown_block_segment` in `blocks/view.blood` (`markdown_blocks.rs` 709), and `paint_markdown_image_segment` in `images/view.blood` (`markdown_images.rs` 2740 to 2850). Leave every other body in these files alone. Another worker fills them in right now. No improvement is included.

- They get a finished row in a `MarkdownPaint` and draw its cells. They may not read files, parse, or change the editor.
- Rows can be cut off on the left and right. Wide letters at the edges, and the space for line numbers and signs, work as in the plain text painter in `red/editor/rendering/content.blood`.
- Colors come from the theme when painting, with the Rust's fallbacks.
- `ImageStage` and its functions come from another worker (`images/runtime.blood`). Call them. For your tests, use block characters and the placeholder, which send nothing to the terminal.
- The tests' names contain "markdown paint", so that the check at the top runs all of them. Take the cells and colors they expect from the Rust's tests (`rust/red/src/editor/markdown_*.rs`) or from `red/fixtures/markdown.jsonl`, where every screen has all its cells with their styles.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write other parts of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
