model: ada
effort: high
kind: review

# Review what plugins ask of language servers

Plugins can ask for the symbols of a document or of the workspace, for references, and for inlay hints. The port is in `red/editor/plugins/{server_requests,server_answers,protocol}.blood` and `red/plugin/calls/language.blood`. The rest is a few lines each: `red/editor/language_servers/{requests,documents}.blood`, `red/editor/lookups/state.blood`, `red/editor/plugins/{requests,background}.blood` and `red/plugin/rpc/params.blood`. `git show f3d22b0c` shows all of it.

It ports `rust/red/src/editor.rs`: the requests at 10958 to 11235, the answers at 13965 to 14028, the errors at 14161 to 14305, and the payloads at 25635 to 25870 and 29774 to 29844. Rust keeps a map for each kind of question. Here the manager keeps the question together with its request (improvement 16).

Also review `git show ea702081`: after `o` or `O`, plugins hear of the mode and the cursor too, as in Rust, where `src/editor/file_vim/apply.rs:223` runs an action of its own.

One difference is known, please don't report it: Rust knows within the request that a file has no server. Here a worker looks for the servers, so that answer can come a turn later.

Look hardest at:

- **Every question gets exactly one answer.** A server that stops, a reload of the languages, a request that times out, a buffer that's closed or renamed in between, a plugin that's gone by then. Compare each with Rust.
- **The decoding.** Plugins see serde's error texts. Which of two errors comes first, unknown and missing fields, null, sequences in place of objects, numbers out of range, floats, duplicate keys.
- **Deep or huge answers.** Symbols nested thousands of levels deep, or a list of a hundred thousand: does the port crash, or freeze the editor where Rust doesn't?
- **Paths.** A file outside of the workspace, a name that isn't UTF-8, an address that isn't a file, spaces and `%` in names, a relative buffer name.
- **The current document.** Which buffer and which revision an answer belongs to, if the user switches the buffer or edits before it arrives.
- **`o` and `O`:** with a count, repeated with `.`, in a macro, and from a mapping with several actions. Does a plugin hear of each change once, in Rust's order?

The recordings in `red/fixtures/plugins/servers.jsonl` show 22 sessions of the whole Rust editor, and all of them match. So look at what they don't show.

Prove a finding with a small test if you can. Reply with the findings, the worst first, each with file and line, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
