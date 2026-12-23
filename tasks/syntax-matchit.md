model: astra
effort: high
kind: translate
write: red/syntax/matchit/brackets.blood
write: red/syntax/matchit/document.blood
write: red/syntax/matchit/groups.blood
write: red/syntax/matchit/pairs.blood
write: red/syntax/matchit/tokens.blood
check: blood check && blood lint red/syntax && blood test red/syntax -k red.syntax.matchit

# Port matching brackets and keywords

Replace every `todo.port` in the files above with the code of the Rust lines it names, in `rust/red/src/matchit.rs`. The signatures and tests are finished. `red/syntax/fixtures` has the answers for 11,012 cursor positions.

- **Brackets get looked up on every key** (`brackets.blood`). The cache is valid for one revision of one buffer. In a file of 10 MB, an edit and the lookup after it take no longer than in Rust red. Measure it and say what you found. The comments say how the scan can start near the cursor. Use that only if the answers stay the same, also inside strings and comments that began far above.
- **`%`** compiles its patterns once per language and config, not once per key, if the signatures allow it. If they don't, say what you'd change.
- Languages and their registry are another job. Their tests still fail.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. There are no improvements in this task. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
