model: ada
effort: xhigh
write: pkg/cmark/tree.blood
write: pkg/cmark/items.blood
write: pkg/cmark/allocations.blood
write: pkg/cmark/containers.blood
write: pkg/cmark/blocks.blood
write: pkg/cmark/lists.blood
write: pkg/cmark/paragraphs.blood
write: pkg/cmark/tables.blood
write: pkg/cmark/line.blood
write: pkg/cmark/line_markers.blood
write: pkg/cmark/literal_blocks.blood
write: pkg/cmark/definitions.blood
check: blood check && blood lint pkg/cmark && blood test pkg/cmark/blocks_tests.blood

# Find the blocks of a Markdown text

Write the bodies of the twelve files above. Together they are the first pass of pulldown-cmark, from `third_party/pulldown-cmark/firstpass.rs`, `tree.rs` and parts of `parse.rs`. The section "Blocks" in `pkg/cmark/README.md` has the Rust lines for each file, and the rules that are easy to miss. Read it first, with "Caller contract".

The scanners are done and match the Rust on 2,568 texts, so call them and don't write a second version. If one gives a wrong answer, tell me instead of working around it.

- `blocks_tests.blood` compares every node and definition with the Rust for 5,308 texts. It has to pass as it is. If a recorded answer seems wrong, stop there and say why.
- Keep the Rust's names and order of operations, so that both can be compared. Leave out the branches for extensions that we don't have.
- A document is parsed again while someone types in it. So no copies of text that stays as it is, and no allocation per line or per node beyond what the tree and its side tables need.
- Take linear time wherever the Rust does. `tools/recorder/cmark/speed.rs` has the texts that make a careless version slow: nested quotes and lists, long tables, unclosed HTML and definitions.
- Each file stays under 500 lines, and functions stay short enough to read in one go. `parse_line` in the Rust is one long loop, so give each marker a function, as the signatures suggest. A new file needs a name in the `write:` list, so tell me if you miss one.
- The second pass comes later. Its files stay as they are.
