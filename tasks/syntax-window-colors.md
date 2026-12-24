model: astra
effort: high
kind: translate
write: red/syntax/highlighter/viewport.blood
write: red/syntax/highlighter/viewport_tests.blood
check: blood check && blood lint red/syntax && tools/limited --gb 6 --seconds 300 -- blood test red/syntax -k 'red.syntax.highlighter.viewport' -k 'red.syntax.highlighter.Fish highlights' -k 'red.syntax.highlighter.Markdown fence lookback' -k 'red.syntax.highlighter.Markdown keeps' -k 'red.syntax.highlighter.Python highlights' -k 'red.syntax.highlighter.YAML' -k 'red.syntax.highlighter.a scrolled' -k 'red.syntax.highlighter.context-independent' -k 'red.syntax.highlighter.forced YAML' -k 'viewport spans' -k 'offscreen shebang'

# Port the colors of the part of a file that's on the screen

Fill in the bodies of `red/syntax/highlighter/viewport.blood`. The Rust is `rust/red/src/editor.rs` 6132 to 6330 with `ViewportHighlightEntry`. `Highlighter` in `highlight.blood` is ported, and this file decides which lines it gets to see.

- Improvement 14 in `IMPROVEMENTS.md` belongs to this task. The Rust keeps spans and repairs them with text comparisons. The port keeps the syntax tree of the part that was parsed, applies the edits from `edits_since` to it, parses again and runs the query. The functions marked with † in `PLAN.md` aren't ported.
- **Which part of the file gets parsed must not change,** because the colors in broken or cut-off code depend on it. The recordings say for each step which lines the Rust parsed. That includes the margins after an edit and after scrolling, the start of a Markdown fence, the languages that need their beginning, and dropping the margin when the part is over 512 KiB.
- An edit above the part moves it. An edit across its first or last line, or a change that `edits_since` can't describe, leads to a new parse, never to a wrong tree.
- The port caches by window and the Rust by buffer. `parse_extent` says what that means for a second buffer in the same window.
- After a parse that failed or was cut short, the old entry stays usable or is gone, but never half new.

The tests are `viewport_tests.blood` beside it and `red/syntax/recorded/viewports_tests.blood`, with the recordings in `red/syntax/fixtures/viewports.jsonl`. All pass at the end. (`every bundled structural query` is another job's.)

Then add a random test of your own in `red/syntax/highlighter/viewport_tests.blood` only if it stays fast: edits and scrolls in one window, where the answer of the kept tree equals a cold window that parses the same part. Print the seed. Where a syntax error makes tree-sitter repair the code differently, count it and name the languages in your reply instead of ignoring it.

Measure, on `fixtures/real/main.rs` and on the same file 40 times over: a key typed in the middle, one line scrolled, and a jump. Say what takes the time.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
