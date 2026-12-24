model: ada
effort: high
kind: translate
write: red/syntax/document.blood
write: red/syntax/document_tests.blood
check: blood check && blood lint red/syntax && blood test red/syntax -k red.syntax.document

# Port the shared syntax tree of a buffer

Fill in the bodies of `red/syntax/document.blood`. This is improvement 15 in `IMPROVEMENTS.md`: one tree per buffer for text objects, indentation, task lists and exploring, updated from the list of edits (improvement 1, `edits_since` in `red/text/buffer/`). In Rust each of them parses on its own: `rust/red/src/textobjects.rs` 319 to 420, `syntax_indent.rs` 340 to 400, `editor/markdown_lists.rs`, `explore/analyze.rs`.

- The limits stay as they are: 2 MB, 1,500 ms for text objects, 25 ms for indentation, 16 buffers. The comments in the file say what each user gets when a limit is hit.
- After a timeout tree-sitter's parser goes on where it stopped unless it's reset. It must never do that with another text. A later caller with more time gets a complete tree.
- An edit list that's gone, too long, or from another branch of the undo tree leads to a new parse, never to a wrong tree. Rows and columns of an edit are in bytes and count `\n` only.
- A worker's tree is only taken if the buffer, revision, language and generation still match.
- Every parser and tree is closed once, on every path.

**Tests**

- Random edits on the files in `red/syntax/fixtures/samples` and `real`, 200 per file, with `Buffer`'s own functions, also several edits between two questions, undo and redo. After each step compare the updated tree with a new parse: kinds, ranges and errors of all nodes. tree-sitter can repair broken code in another way after an edit than in a new parse. If trees differ, don't loosen the comparison. Count these cases by language in your reply, with the shortest example, and make the test say that both trees are valid for the text: the same length, and every node inside its parent.
- A parse that runs out of time (with a tiny budget through a private function), then the same with enough time, then with an edit in between.
- A worker's job that's accepted, and one that's stale for each of the four reasons.
- Memory: 20,000 edits and questions in a file of 200 KB don't make the process grow.
- Measure an edit and the next question in `samples/rust.rs` and in a file of 1 MB, next to a new parse of the same text.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
