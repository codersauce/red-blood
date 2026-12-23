model: ada
effort: xhigh
write: pkg/cmark/cmark.blood
write: pkg/cmark/iterator.blood
write: pkg/cmark/inline.blood
write: pkg/cmark/spans.blood
write: pkg/cmark/delimiters.blood
write: pkg/cmark/links.blood
write: pkg/cmark/inline_links.blood
write: pkg/cmark/link_stack.blood
write: pkg/cmark/emphasis.blood
write: pkg/cmark/bench.blood
write: pkg/cmark/README.md
write: pkg/cmark/package.blood
check: blood check && blood lint pkg/cmark && blood test pkg/cmark

# Resolve inlines and give out Markdown events

Write the bodies of the nine files above, the second pass of pulldown-cmark and its iterator. With them, `pkg/cmark` is finished. The section "Inlines and events" in `pkg/cmark/README.md` has the Rust lines for each file, mostly in `third_party/pulldown-cmark/parse.rs`, and the rules that are easy to miss. Read it first, with "Caller contract".

The scanners and the first pass are done and match the Rust. If one gives a wrong answer, tell me instead of working around it.

- `cmark_tests.blood` compares every event, its range, the callbacks for unknown links and the definitions with the Rust for 5,308 texts. All tests have to pass as they are. If a recorded answer seems wrong, stop there and say why.
- Keep the Rust's names and order of operations, so that both can be compared. Leave out the branches for extensions that we don't have.
- Take linear time wherever the Rust does. `tools/recorder/cmark/speed.rs` has the texts that make a careless version slow, and Rust's times are printed by its `speed` command. Write the same texts as `bench.blood`, with their size doubled as well, so that quadratic time shows. Everything a benchmark uses has to be in `bench.blood` or the library itself, not in a file of tests.
- Rust needs 0.31 ms for the 55 KB text on my Mac. Aim for the same, and tell me what you measured in the jail for both, if you can build the Rust there, or for ours alone.
- No allocation per event for text that stays as it is.
- Files stay under 500 lines, and functions stay short enough to read in one go.

**Then finish the package.** Take the dependency on `todo` out. Turn the README from a handoff into a description for its users, like `pkg/skim/README.md`: what it does, a short example that you ran, the rules callers have to know, the odd limits that we keep, and where it comes from. `LICENSE-pulldown-cmark` and `LICENSE-unicase` are there. The tables with Rust lines can go, since each file names its origin.
