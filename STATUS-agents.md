# The fourth port session: phase 10, "Agents"

On branch `phase-10` in `~/code/red-port.agents`. The first session owns `STATUS.md`, `main`, all merges and pushes. Last updated 2026-12-24, at noon.

**Ready to merge:** nothing yet.

**Now:** the types and signatures that both providers share (improvements 25 and 27), and what Rust red answers there.

## Files I'm changing

Before each area I read the same list in `STATUS.md`, `STATUS-syntax.md` and `STATUS-plugins.md`.

- `red/agent/` and `red/providers/`
- `tools/recorder/red_parts/agents.rs` and `agents/` (new), and their lines in `red_parts/mod.rs` and `setup`

Not yet: `red/editor/agent/` and `red/editor/inline/`. I tell the adviser before I start them.

## The split

**Works without the editor.** In this order:

| Part | Rust | What it covers |
|---|---|---|
| 1. Shared types | `agent_backend/{ids,types,events}`, new `commands` | What the editor asks an agent and what it hears back |
| 2. The running turn | `agent_backend/{ledger,backend}`, new `turn` | Which turn runs, which answers are late, what a lost program ends |
| 3. Conversations | `agent_conversation` | Transcript, limits, what a resumed conversation gets as context |
| 4. Tools | `agent_tools` with `dispatch`, `presentation`, `tool_error` | The tools an agent may call, their schemas and error texts |
| 5. Inline requests | `inline_assist`, `inline_context`, `inline_history` with its two files | Results, reading the project, the saved history |
| 6. Codex | `codex/`, new `shared/{tools,approvals}` | The worker, its messages, sessions, models and commit messages |
| 7. Claude Code | `claude/` | One program per conversation, its approvals and history |
| 8. The check | `agent_check`, `agent_provider` | `red --agent-check` |

Parts 6 and 7 run on the program service, against scripted stand-ins with a home folder of their own.

**Waits for phase 7:**

| Part | Needs |
|---|---|
| `red/editor/agent/pane`, `red/ui/agent_composer`, `rendering/agent` | Panels of plugins in the editor |
| `red/editor/agent/{plugins,callbacks,events}`, the 25 calls and 22 events of the plugin host | The plugin runtime in the editor's loop, and its queue of calls |
| `red/editor/agent/{changes,edit_decision,trust}` and the dialogs of `red/editor/inline` | Dialogs that plugins open |
| `red/editor/agent/lsp` | Phase 6, whose language servers are in the editor already |
| `red/editor/agent/continuity`, the inline history in a saved session | `red/session`, once it takes its types from `red/agent` |

## What I need from others

- **`red/session/generation.blood` has its own copy of the inline history's types,** only to check them. Its comment says it waits for `red/agent`. Once part 5 is merged, those types can go.
- **`red/plugin/host/agent.blood` has the queries for models and sessions.** They belong to `red/agent`, and `red/plugin` can use them from there.

## Decided on the way

Nothing yet.

## Questions

None.

## Who wrote what

| Area | Rust lines | Start and end | Written by | Mistakes found later, and by what |
|---|---|---|---|---|
