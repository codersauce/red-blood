model: ada
effort: high
kind: review

# Review: language servers for agents, above all renames

An agent calls these tools, and its arguments can be anything. A language server sends the edits, and those can be anything too. `lsp_apply_edit` changes files and unsaved texts. Compare the code with the Rust:

| Blood | Rust |
|---|---|
| `red/editor/agent/lsp/{apply,preview,rename}.blood`, `red/lsp/workspace_edit/files.blood` | `rust/red/src/editor/agent_lsp.rs:616`, `860` to `1027`, `1236` to `1380`, and what it uses of `rust/red/src/lsp/workspace_edit.rs` |
| `red/editor/agent/lsp/{types,start,turn}.blood` | `rust/red/src/editor/agent_lsp.rs:1` to `860` |
| `red/editor/agent/lsp/problems.blood`, `red/editor/diagnostics/reports.blood` | `rust/red/src/editor/agent_lsp.rs:1029` to `1235`, `rust/red/src/editor/diagnostics.rs` |
| `edit_prepared_document` in `red/editor/language_servers/edits.blood`, `red/editor/agent/changes.blood` | `apply_prepared_document` in `rust/red/src/editor.rs`, `rust/red/src/editor/agent_changes.rs` |
| `LspManager.cancel_request`, `may_serve`, `look_up` and `server_status` in `red/lsp/manager/` | `rust/red/src/lsp/manager.rs`, `rust/red/src/lsp/client.rs` |

The recording is `red/editor/fixtures/agent_servers.jsonl` with `replay_tests.blood`. It comes from `tools/recorder/editor_agents/servers.rs`. All 268 walks pass.

Look for these first:

- **A rename that goes into a text that the agent hasn't seen.** Between the preview and each step of applying it, the user can type, undo, close and open files, save under another name or rename a file. Another program can replace files and folders, also by links. Another plan or another agent can change the same files. Follow the plan from `start_rename_plan` over the worker to the last change.
- **Half a rename:** is there any way that some files are changed and others aren't, or that the agent hears "applied" about less than everything, or an error although something changed?
- **Files outside of the project, ignored ones and secrets,** in every step: the question, the server's edit, the preview's text and the messages. Also through links, `..`, other spellings and hard links.
- **The same plan twice,** also with two calls at once, by another agent, after its turn, or after the plan ran out.
- **Undo:** one step per file, back to exactly the text from before, also for a file that wasn't open.
- **Answers:** each call must get exactly one while its turn runs. Look for a call that hangs, for example when a server crashes, restarts or never answers, or when red quits or detaches meanwhile.
- **Limits:** the number of questions and plans, sizes, and times.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PLAN.md`, "Differences from Rust red" (at its end "From phase 10, language servers for agents") and `PORTING.md` list what's meant to differ. Don't report that. The three missing functions for the history of inline requests are known.
- If Rust red itself can lose work here, say so in a list of its own.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line. Don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
