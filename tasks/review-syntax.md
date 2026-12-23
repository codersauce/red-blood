model: ada
effort: high
kind: review

# Look for differences in brackets, languages and the registry

Review `red/syntax` and `red/language` against the Rust they were ported from: `matchit.rs`, `highlighter.rs` and `language.rs` in `rust/red/src`. Each Blood file names its source at the top. The tasks include none of the improvements. Highlighting itself comes in phase 5.

Look hardest at brackets in text that isn't ASCII, in comments and strings, over many lines and in a file of 100 MB, at patterns from a user's config, and at which package or setting wins when two name the same language.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
