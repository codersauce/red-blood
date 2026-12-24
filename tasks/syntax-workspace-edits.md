model: astra
effort: high
kind: translation
write: red/lsp/workspace_edit/prepare.blood
write: red/lsp/workspace_edit/apply.blood
write: red/lsp/workspace_edit/workspace_edit_tests.blood
check: blood check && blood lint red/lsp && blood test 'red.lsp.edits of several files agree with recordings 1 to 220' && blood test 'red.lsp.edits of several files agree with recordings 221 to 440' && blood test 'red.lsp.edits of several files agree with recordings 441 to 659' && blood test red/lsp/workspace_edit/workspace_edit_tests.blood red/lsp/workspace_edit/secure

# Prepare, apply and undo edits of several files

Fill in every body in `red/lsp/workspace_edit/prepare.blood` and `apply.blood`. The Rust is `rust/red/src/lsp/workspace_edit.rs`, up to line 675 and from 1200 on. `secure/` next to it has the finished file access, `types.blood` the types.

- 659 recordings say what the Rust refuses, prepares, changes and restores: `workspace_edit/recordings_tests.blood`. Never change it. The texts of refusals must be the same, so the order of checks must be too.
- Mistakes here destroy files. After a failure in the middle, everything that was changed goes back, but nothing that somebody else changed meanwhile is overwritten. A failed sync of the folder after a file was replaced also counts as changed (`published`).
- The doc comments say where the port is stricter than the Rust: ownership is checked before anything is restored (improvement 4). If a recording disagrees with a doc comment, the recording decides, and you say so in your reply.
- Avoid copies: a plan can hold 64 MiB.
- Functions that open the workspace's folder need `WorkspaceDirectories`. The tests use `WorkspaceFiles` from `secure/secure_tests.blood`, because the sandbox can't open folders above the project. The two public functions provide `WorkspaceHost`.
- If `apply_resource_sequence` needs `WorkspaceDirectories`, keep it in its `needs`, else drop it.

**Rules**

- `red/lsp/` and `red/language/` have the signatures with doc comments, which hold the design. Read improvements 3, 5, 16, 17 and 18 in `IMPROVEMENTS.md` first, then `PORTING.md`. Rust red decides everything else, also the words of messages.
- Don't change signatures that other files use. If one doesn't fit, say so in your reply. Private helpers are up to you.
- Port the Rust's unit tests of what you fill in, by name, into the test file. Leave out those that need code of others, and list them in your reply.
- Files stay under 500 lines, functions at about 60. Don't touch other files.
- In your reply: what differs from the Rust and why, what you couldn't test, and likely bugs in the Rust with file, line and shortest input. Leave bugs as they are.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
