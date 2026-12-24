model: astra
effort: high
kind: translate
write: red/syntax/textobjects/service.blood
write: red/syntax/textobjects/patterns.blood
write: red/syntax/textobjects/captures.blood
write: red/syntax/highlighter/query.blood
write: red/syntax/syntax_indent/events.blood
write: red/syntax/syntax_indent/indentation.blood
check: blood check && blood lint red/syntax && tools/limited --gb 6 --seconds 300 -- blood test red/syntax -k red.syntax.textobjects -k red.syntax.syntax_indent

# Port text objects and indentation

Fill in the bodies of the files above. The Rust is `rust/red/src/textobjects.rs` and `rust/red/src/syntax_indent.rs`. `captures.blood` is there for you to split `service.blood` if it gets too long.

- `red/syntax/document.blood` owns the tree of the buffer (improvement 15 in `IMPROVEMENTS.md`), so nothing here parses. The limits of the queries stay: 150 ms and the widening windows for text objects, 15 ms and 100,000 events for indentation.
- Positions are lines and characters in the editor and bytes in tree-sitter. Convert through the rope, never by copying the file.
- `scoped_query` in `red/syntax/highlighter/query.blood` already splits a query by kind for the language store. Move that code to `structural_query` in `patterns.blood`, and let the store call it, so that there's only one. Change nothing else in `query.blood`.
- Ask `edits_since` before reusing captures of an older revision. If you're not sure that they still hold, ask the query again.

The tests are in `red/syntax/recorded/` and beside the code, and the recordings in `red/syntax/fixtures`. All tests of these two areas pass at the end.

Measure `cif` in the middle of `fixtures/real/main.rs` right after an edit, and the indentation of a new line there.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
