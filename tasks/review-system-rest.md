model: ada
effort: high
kind: review

# Compare five small system files with Rust red, line by line

Nobody has compared these with the Rust yet:

| Blood | Rust |
|---|---|
| `red/system/clipboard.blood`, `red/system/clipboard/transport.blood` | `src/clipboard.rs` |
| `red/system/logger.blood` | `src/logger.rs` |
| `red/system/perf.blood` | `src/perf.rs` |
| `red/system/framing.blood` | `src/framing.rs` |
| `red/system/utils.blood` | `src/utils.rs` |

Look for inputs on which both behave differently: empty and very long texts, characters outside ASCII, limits that are off by one, the order of attempts, messages, what happens after an error, and what stays open after one. `PORTING.md` says how Rust patterns are written in Blood. "Differences from Rust red" in `PLAN.md` lists what's meant to differ, for example that the log file gets opened again for each entry. `BUGS.md` lists the mistakes in Rust red that are already known.

**How to review**

- Prove each finding with a small test or program in a scratch folder, and give the shortest way to get there. Say so when you couldn't run it.
- Don't touch the real clipboard. The tests show how to stand in for it.
- Say which finding a test in the repo should have caught, and which line of Rust shows the right behavior.
- If something is wrong in Rust red as well, list it separately. The port keeps those.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments.
- Reply with the findings, the worst first, each with file and line. Leave out matters of taste. If a file is fine, say so in one line.
