model: ada
effort: high
kind: review

# Look for differences in windows, line differences, themes and text

Review `red/editing`, `red/theme` and the files of `red/text` outside `buffer/` and `undo/` against the Rust they were ported from. Each Blood file names its source at the top. **Improvements 1 and 12** in `IMPROVEMENTS.md` touch them.

`red/editing/window/follow_edits.blood` is by a model like you, so leave it out. Look hardest at splits that get closed or resized in an odd order, at windows that are too small, at line differences in files with no line break at the end or with a million equal lines, at tabs with several widths, and at colors with transparency.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
