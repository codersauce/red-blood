model: ada
effort: high
kind: review

# Look for differences in the screen grid, dialogs and bars

Review `red/ui` against the Rust it was ported from: `ui/` in `rust/red/src`, and the parts of `editor/rendering.rs` that the files name. Each Blood file names its source at the top. **Improvement 12** in `IMPROVEMENTS.md` draws dialogs over the current frame.

Everything that red shows goes through this code. Look hardest at characters that take two cells or none, at text cut off at an edge, at very small and very large screens, at the bytes sent to the terminal when only part of the screen changed, and at time and memory for a typical frame of 200 by 60 cells.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
