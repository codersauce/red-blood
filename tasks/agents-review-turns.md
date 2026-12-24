model: ada
effort: high
kind: review

# Review: the running turn, conversations and the inline history

This code decides which answers of an agent still count, and what's kept of a conversation. Compare it with the Rust:

| Blood | Rust |
|---|---|
| `red/agent/agent_backend/` | `rust/red/src/agent_backend/{ids,types,events,backend,ledger}.rs` |
| `red/agent/agent_conversation.blood` | `rust/red/src/agent_conversation.rs` |
| `red/agent/inline_assist.blood` | `rust/red/src/inline_assist.rs` |
| `red/agent/inline_history/` | `rust/red/src/inline_history.rs` and `inline_history/` |
| `red/editing/printed_diff.blood` | the private diff in `rust/red/src/session.rs` and in `inline_history.rs` |

Improvements 25, 26, 27 and 28 in `IMPROVEMENTS.md` belong here. The ledger is a plain value here instead of an object that owns the backend, so the later provider code passes it what the backend did. It dropped one error on purpose: every backend offers inline assist and commit messages. The recordings come from `tools/recorder/red_parts/agents/`.

Look for these first:

- An event of an old turn, or one after a stop, that reaches the new turn. A turn that never ends, or ends twice. Work through each order in which a stop, its refusal, the end of a turn, a lost program and a new prompt can meet.
- The limits on waiting events, transcripts, answers and saved history, and what gets dropped first at each.
- `InlineHistory` counts its size as it changes instead of encoding everything. Find a change after which the count is wrong.
- A saved history of Rust red that the port refuses, reads differently or writes in another form. Also the other way round.
- `InlineChangeSummary` differs on purpose where a carriage return stands alone, because Rust red crashes there (`BUGS.md`).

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
