model: ada
effort: high
kind: review

# Look for differences in how red loads its config

Review `red/config` against the Rust it was ported from: `config.rs`, `config/`, `action.rs`, `action/`, `keymap.rs` and `notification.rs` in `rust/red/src`. Each Blood file names its source at the top. **Improvement 10** in `IMPROVEMENTS.md` decodes the TOML once and names each setting once.

A mistake here changes how red behaves for one user only, and nobody notices. Look hardest at recovery from a bad setting, at how layers and command line overrides merge, at key bindings, and at settings that no recording has. The recordings in `red/config/fixtures` pass.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
