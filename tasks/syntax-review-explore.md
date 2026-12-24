model: ada
effort: high
kind: review

# Look for differences in code exploring

Review `red/syntax/explore/` against the Rust it was ported from, `explore.rs` and `explore/` in `rust/red/src`. Each Blood file names its source at the top. The panel (`explore_ui`) isn't ported yet, so its missing parts are no finding. Improvement 15 in `IMPROVEMENTS.md` belongs to it: the tree comes from `red/syntax/document.blood`.

Look hardest at which files the index reads and skips (ignore files, links, names that aren't UTF-8, size limits), what happens when an index run is cancelled or its buffer closes halfway, positions in text that isn't ASCII, how the session follows the cursor and goes back, and the order of results with equal rank.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
