model: ada
effort: xhigh
kind: signatures
write: pkg/cmark/
check: blood check && blood lint pkg/cmark

# Design the Markdown parser

red shows Markdown in the editor and in popups, with the crate `pulldown-cmark`. Declare our port, `pkg/cmark`: the package file, all types and functions, and the tests that compare us with the recordings. Three jobs write the bodies after that, at the same time: you the blocks, and two others the small scanners and what's inside the lines. So the files have to be split along those three parts, and each part needs its own test.

**What there is**

- `third_party/pulldown-cmark`: the Rust, 0.13.6. About 7,000 lines without tests and tables.
- `pkg/cmark/fixtures/texts.jsonl`: 5,308 texts with the tree after the first pass and all events. The README explains it.
- Where red uses it: `rust/red/src/editor/markdown_{conceal,links,tables,math,images,mermaid}.rs`, `markdown_outline.rs`, `ui/markdown.rs`.

**What red needs**

- The five extensions in the recordings: tables, strikethrough, task lists, alerts (`ENABLE_GFM`) and math. Leave out all the others with everything that only they need: footnotes, wikilinks, metadata, heading attributes, definition lists, superscript, subscript, smart punctuation. Also the writing of HTML, serde and SIMD.
- Events with their positions in the text, the defined references, and a function that gets asked about broken links. All callers read all events, except one that stops early in a code block.

**What matters**

- **The same results,** also for odd texts. Keep the Rust's order of operations inside the functions, so that both can be compared, but choose the data structures that fit Blood. Closures can't be stored in Blood, so events probably come as a list, or get handed to a function one by one. Say what you chose and why.
- **Speed.** red parses the whole text after each change. On this kind of computer the Rust needs 0.31 ms for 55 KB, 0.17 of them for the first pass. Texts such as `[` or `*a_ ` 20,000 times in a row take it 0.03 to 4 ms, and never quadratic time. Point out where it has limits for that (`HtmlScanGuard`, `link_ref_expansion_limit`, lower bounds in `InlineStack`, nesting limits), because they're easy to lose. Texts that appear unchanged in the source shouldn't be copied before someone needs them.
- **Files under 500 lines,** one topic each. `firstpass.rs` and `parse.rs` have about 2,500 lines each, and some functions of 400. Plan how those get split, by moving code into functions with a name that says what they do. `parse_line` and `handle_inline_pass1` are the difficult ones.
- Tables such as the entities and punctuation come from a script that reads the Rust files, as in `pkg/unicode/make-text-tables`. Say who writes it.

**What to write**

- Doc comments on everything public, with an example at the top of the main file. Bodies call `todo.port("FILE:LINE NAME")`, with `todo` as a dependency (see `pkg/wrap` in the git history, or `pkg/unicode`).
- `blocks_tests.blood`: all recorded trees and definitions. `cmark_tests.blood`: all events and broken links. Both say how many ran, and show the first five differences in a way that helps to find the cause. The scanners have no recordings, so list which of them need tests of their own, and what those should cover.
- Changing the recordings isn't allowed. If one seems wrong, say so.

**Reply with** the design decisions, what you rejected, and for each of the three jobs: its files, the Rust lines it covers, and what it has to know from you.
