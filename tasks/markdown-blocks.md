model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/blocks/layout.blood
write: red/editor/markdown/frontmatter.blood
write: red/editor/markdown/math.blood
write: red/editor/markdown/blocks/layout_tests.blood
write: red/editor/markdown/frontmatter_tests.blood
write: red/editor/markdown/math_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown questions formula"

# Formulas, front matter and block rows

Fill in the bodies of `red/editor/markdown/blocks/layout.blood` from `rust/red/src/editor/markdown_blocks.rs` (1 to 410), and of `frontmatter.blood` and `math.blood` from `markdown_frontmatter.rs` and `markdown_math.rs`. A block is a range of source lines that red shows as drawn rows. No improvement is included.

- Mermaid diagrams are left out, so nothing produces edges or labels for them. Keep the roles, because plugins and tests can still supply blocks.
- `find_blocks` in `math.blood` parses the text with formulas alone switched on, and `frontmatter` reads the leading lines without a parser.
- `block_line_segments` and `layout_blocks` put each row's content into `views`, and the segment's `payload` is its index there plus one (`display_layout/segment.blood` and `state/layout.blood` describe it).
- Widths are display columns, counted as `red.text` does. Some symbols are wide, and letters can have combining accents.
- `script_char` and the maps for raised and lowered letters are in `conceal/html_tags.blood` and finished.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write the rest of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
