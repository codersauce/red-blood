model: astra
effort: medium
kind: translate
write: red/syntax/markdown_fence.blood
write: red/syntax/markdown_fence_tests.blood
write: red/syntax/markdown_outline.blood
write: red/syntax/markdown_outline_tests.blood
write: red/syntax/markdown_recordings_tests.blood
check: blood check && blood lint red/syntax && blood test red/syntax

# Port Markdown's code blocks and headings

Fill in the bodies of `red/syntax/markdown_fence.blood` and `red/syntax/markdown_outline.blood`, which call `todo.port` now. The Rust is `rust/red/src/markdown_fence.rs` and `rust/red/src/markdown_outline.rs`. Port it as it is. No improvement belongs to this task.

- `pkg/cmark` is the Markdown parser that stands in for `pulldown-cmark`. Its README says what it covers. Use the same two extensions as the Rust, and take the headings' titles from the same events: text, code, soft and hard breaks. Offsets count bytes in the source.
- `heading_slug` needs lower case, white space and letters of all of Unicode, as Rust's `char` and the crate `unicode_ident` have them. Look in Blood's library and in `red/text` first. If something is missing, say so in your reply and don't approximate.
- A line ends with `\n`, and the Rust drops a `\r` before it. Keep both.

**Tests**

- Translate all tests of both Rust files into `markdown_fence_tests` and `markdown_outline_tests`, with a sentence as name and the same inputs and expected values.
- `markdown_recordings_tests` plays `red/syntax/fixtures/markdown.jsonl`. `tools/recorder/red_parts/markdown.rs` wrote it from Rust red and shows what each field means. Compare every field of every line. A mismatch has to say which text, which field and which line differ. The recordings that end with `ranges` and `slugs` belong to it too.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show.
- Never change a recording or leave one out. If one can't pass because of `pkg/cmark`, reply with the shortest input, what Rust red answers and what the port answers.

Reply with what a reviewer should look at first, and anything in the Rust that looks like a bug: file, line and shortest input.
