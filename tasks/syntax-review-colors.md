model: ada
effort: high
kind: review

# Look for differences in colors

Review `red/syntax/highlighter/`, `red/syntax/language_store.blood` and `red/syntax/document.blood` against `highlighter.rs`, `highlighter/` and `grammar.rs` in `rust/red/src`. Each Blood file names its source at the top. `viewport.blood` and the structural queries are still being ported, so leave them out. Improvements 6, 14 and 15 in `IMPROVEMENTS.md` belong to this code.

Look hardest at memory shared with C (who frees a tree, a parser, a query and a cursor, also after an error), at the limits on time and matches, at injections inside injections, at captures that overlap or have the same range, at text that isn't ASCII or not UTF-8, and at a language that gets reloaded while a job still uses it.


**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
