# Porting guide

How we write this port. Every Codex worker gets this file with its task, so keep it short and current.

## Code style

People will read, review and maintain this code, so write it for them.

- **One topic per file.** Start each file with a comment that says what it holds and which Rust file it comes from. Split a file by topic before it reaches 500 lines.
- **Small functions.** A function does one job and fits on a screen, about 40 lines. Split a longer Rust function into named steps, in the same order.
- **Clear names.** Keep red's names, so the two versions can be compared. Give new helpers full words, such as `register_name`, not `reg_nm`.
- **Read from top to bottom.** Public types and functions come first, and the private helpers they use come below them.
- **Comments say why**, or state a rule the code relies on. Keep the Rust's doc comments. Don't narrate what the next line does.
- **Plain over clever.** No dead code, commented-out code or options nobody uses.
- **Blood's own style.** Follow Blood's style and naming guides, and leave no `blood lint` findings.

Splitting red's big files and functions is expected, as long as the behavior stays the same. `src/editor.rs` has 51,000 lines, so its parts go into separate files by feature. Where the port can't follow the Rust's structure, say so in the file's first comment.

## How Rust patterns look in Blood

The pilot fills this in, starting from "Look-alikes" in `RESEARCH.md`.
