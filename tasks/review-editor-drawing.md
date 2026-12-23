model: ada
effort: high
kind: review

# Review: drawing the editor

Compare `red/editor/rendering`, `red/editor/display_layout` and `red/editor/geometry` with `rust/red/src/editor/rendering.rs` and the lines of `editor.rs` that the comments name. Improvement 7 is included: drawing changes nothing, and `rendering/motion.blood` plans which rows to paint.

274 of red's recordings pass, each with a full and a partial frame, so look at what they don't show: windows of one to five cells, wide characters at edges, very long lines, tabs with `vleft`, wrapped selections, block selections over short lines, matches of a search across lines, themes without backgrounds, every section of the status line at every width, several windows on one document, and messages that disappear. Write a scratch test that plays random keys of step 3b in small and large windows, and compares the partial with the full frame after each. Every difference is a finding.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
