model: ada
effort: high
kind: review

# Review: an agent's tools, and how it reads the project

An agent's program sends these calls, so their arguments can be anything. Compare the code with the Rust:

| Blood | Rust |
|---|---|
| `red/agent/arguments.blood`, `red/agent/agent_tools/` | `rust/red/src/agent_tools.rs` and `agent_tools/` |
| `red/agent/inline_context/` | `rust/red/src/inline_context.rs` |
| `red/system/workspace_paths/agent_files.blood`, `red/system/workspace_access.blood` | the walks in `agent_tools/dispatch.rs` and `inline_context.rs`, and `rust/red/src/workspace_access.rs` |
| `red/search/{ignore,walk}.blood` | `rust/red/crates/red-workspace-search/src/lib.rs`, and the `ignore` crate's `dir.rs` with its default settings |

Improvement 25 belongs here. `EditorToolHost` and the timeouts of tools aren't ported yet, they come with the providers. The recordings come from `tools/recorder/red_parts/agents/{tools,project}.rs`.

Look for these first:

- A path that gets out of the workspace, into version control's own files or to a secret, that Rust refuses: links, `..`, other spellings, a folder that's replaced by a link between the check and the read, names that aren't UTF-8.
- Arguments that serde refuses or accepts and this reader doesn't, and the reverse: numbers, unknown and repeated fields, null, enums, lists for structs.
- `apply_text_edits`: UTF-16 positions, CRLF, edits that touch or overlap, insertions at the same place, `old_text` that doesn't match.
- Ignore rules: `.gitignore`, `.ignore`, `info/exclude` and Git's global file only count as in the `ignore` crate, with nested repositories, linked worktrees and folders above the root.
- The programs of Git that an inline request starts: what a hostile repository or environment could make them do that Rust prevents, and that none outlives its time limit.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, and what happens when a step fails halfway.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
