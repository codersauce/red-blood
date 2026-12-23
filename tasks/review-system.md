model: ada
effort: high
kind: review

# Look for differences in red's files, locks and saving

Review `red/system` against the Rust it was ported from: `private_storage.rs`, `publication.rs`, `file_io.rs`, `editor/file_watch.rs` where `workspace_access` names it, `clipboard.rs`, `clipboard/transport.rs`, `framing.rs`, `logger.rs`, `perf.rs` and `utils.rs` in `rust/red/src`. Each Blood file names its source at the top. **Improvement 4** in `IMPROVEMENTS.md` replaces eight ways to save a file by `red/system/save`, so compare that part with all eight.

This code decides whether red loses work or leaks private files, so look hardest at `save`, `private_storage`, `publication` and `workspace_access`: permissions at every moment, links, a full disk, a crash between two steps, two editors at once, and a lock whose owner is gone.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
