model: astra
effort: high
kind: translation
write: red/lsp/types/
check: blood check && blood lint red/lsp && blood test red/lsp/types

# Fill in the typed parts of a language server's messages

Write every body in `red/lsp/types/` that still calls `todo.port`. The Rust is `rust/red/src/lsp/types.rs`. Follow `PORTING.md` and improvement 17 in `IMPROVEMENTS.md`.

Most of the bodies read or write JSON by hand because serde does something that `@derive(std.Json)` can't: untagged enums, numbers for enums, missing against null, fields that are kept as they came. Look at the attributes in the Rust for each type. What serde refuses, the port refuses, and what it ignores, the port ignores.

Port the tests of `types.rs` that concern these types to `red/lsp/types/types_tests.blood`, with the same expected values. Add small cases of your own for every type that you read or write by hand: each variant, a missing field, null, a wrong kind, and a number out of range. Take the expected values from the Rust source, not from what the port answers, and name the line where it isn't obvious.

Don't change signatures without need. No stubs may remain in this folder. If you see a likely bug in the Rust, name the file, line and shortest input.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
