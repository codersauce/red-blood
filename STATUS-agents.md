# The fourth port session: phase 10, "Agents"

On branch `phase-10` in `~/code/red-port.agents`. The first session owns `STATUS.md`, `main`, all merges and pushes. Last updated 2026-12-24, 12:42.

**Ready to merge:** nothing yet.

**Now:** parts 1 to 5, all of `red/agent`, are written and agree with 8,000 recorded answers of Rust red. Two reviews are done, and what they found is fixed. Next is the full suite, and then I hand them over. Meanwhile I record part 6, Codex.

## Files I'm changing

Before each area I read the same list in `STATUS.md`, `STATUS-syntax.md` and `STATUS-plugins.md`.

- `red/agent/` and `red/providers/`
- `red/search/`: `ignore`, `walk`, `global_ignore` (new) and `ignore_lines` (new). `red/text/{unicode_utils,indent}.blood`: Rust's `trim` and `lines` for everybody
- `red/system/{workspace_access,utils}.blood` and `red/system/workspace_paths/agent_files.blood` (new)
- `red/editing/printed_diff.blood` (new), `red/session/disk.blood`, `red/config/schema/features.blood`: moved a diff and a type to where everybody can use them
- `tools/recorder/red_parts/{agents,providers}.rs`, `agents/` and `providers/` (new), and their lines in `red_parts/mod.rs` and `setup`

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

| What | Why | Commit |
|---|---|---|
| The ledger is a plain value that gets told what the backend did. In Rust it owns the backend. | Improvement 27. It can be tested without a program, and the editor never waits for one. | 00619a26 |
| No error for a backend without inline assist or commit messages | Both providers offer them, so nothing could raise it. | 00619a26 |
| No log lines for events that come too late | Nobody could act on them. | 00619a26 |
| A model stays the JSON object that the provider sent | Plugins get that object. The typed fields are read from it. | 00619a26 |
| The place of an inline comment has no buffer number | Rust doesn't save it either. The editor's part keeps it (improvement 26). | 00619a26 |
| Diffs in the saved history have no time limit | With one, the same edit gave different texts on a busy Mac. An edit has at most 128 KiB. | 00619a26 |
| Changed lines of an edit with a lone carriage return are counted right | Rust red can crash there (`BUGS.md`). | 00619a26 |
| `.gitignore` and Git's global ignore file only count in a repository, also for project search and the file picker | They counted everywhere in the merged code. Its tests ran inside this repository, so none noticed. | ead55ffe |
| Ignore files are read as in the crate `ignore`: `.jj` counts as a repository, a submodule's `info/exclude` doesn't, and Git's second settings file is read too. A path with a space still counts (`PLAN.md`) | Found by the review of the tools. It holds for project search and the file picker too. | with this row |
| The review of the tools was done by another Claude model | Codex's own filter stopped Ada's review of the code that keeps agents out of secret files. I didn't reword the task to get around it. | - |

## Differences from Rust red that stay

All small, and found by the review of the tools:

- An ignore file over 4 MiB is left out. Rust red reads it.
- A JSON object in a tool's answer has its fields in the order they're written. Rust red sorts them.
- The texts of three errors: a number like `-0` or `1e2` where a whole one belongs, a path with a NUL, and a folder that can't be read.
- An entry whose kind the file system doesn't tell, and that's gone when red asks, ends the listing of its folder for an inline request. Rust red only leaves out the entry.

## Questions

None.

## Who wrote what

The first four areas overlap: I worked on them side by side.

| Area | Rust lines | Start and end | Written by | Mistakes found later, and by what |
|---|---|---|---|---|
| 1 and 2. Shared types, the running turn | 3,500 with tests | 12-24, 11:38 to 12:04 | me | An event after a close wasn't covered: found by changing the code on purpose, then by a new recording. Rules were applied when an event came instead of when it's read, and an old loss could end a newer turn: Ada's review |
| 3. Conversations | 633 | 12-24, 11:49 to 12:04 | me | A folder that's gone counted as the same folder, trims that only know ASCII, and two forms of the same saved conversation: Ada's review |
| 4. Tools | 1,850 | 12-24, 11:40 to 12:18 | me | The user's environment could switch off the protection for Git commands, six differences in ignore rules (some older), an empty map for a choice, too many open folders in a deep project: the review by another Claude model |
| 5. Inline requests and history | 2,240 | 12-24, 11:40 to 12:18 | me | The order of two checks: the recording. A lost carriage return, a time limit for diffs, a revision that grew without a change: Ada's review |
