model: ada
effort: high
kind: review

# Review how red deals with plugins that are programs of their own

Such a plugin is a child process that talks JSON-RPC with red over stdin and stdout. It asks red for things (`red/…` requests), answers commands, and gets events. You haven't seen this code. Someone else wrote it, and only parts of it were reviewed.

**The port:**

- The connection and its messages: `red/plugin/rpc/`, `red/system/json_rpc/`
- Starting, handshake, commands, ownership and stopping: `red/plugin/registry/rpc*.blood`
- Carrying requests out: `red/editor/plugins/{program_requests,programs,waiting,work,background,requests}.blood`
- Helper programs that plugins start: `red/plugin/process/`, `red/plugin/companion.blood`, `red/plugin/runtime/{companions,process}.blood`
- Child processes in general: `red/system/children/`, with its README. It was reviewed before, so look at how it's used rather than at how it works.

**It ports** `rust/red/src/plugin/{rpc,registry,process,companion}.rs`, the RPC parts of `rust/red/src/editor.rs` (from line 24850, and `rpc_` elsewhere) and `rust/red/src/editor/rpc_commands.rs`. The protocol is in `rust/red/docs/RPC_PLUGIN_PROTOCOL.md`.

The question behind all of this: **a plugin is broken, or somebody wrote it carelessly. Does the editor stay usable, does the user's text stay safe, and does the user learn what's wrong?** Look hardest at:

- **Too much.** Endless output without a line end, a message right at and over each limit, thousands of small requests in one turn, a flood on stderr, deeply nested JSON, events that pile up while the plugin doesn't read. Is there a limit for each queue and for the work of one turn? Can memory grow without end? Do keys still get through?
- **Too little.** No handshake, no answer to a command, half a message and then silence, an answer after the time limit, a plugin that never reads its input. Does every wait end, and does whatever waits (a macro, a key, a dialog, quitting) go on afterwards?
- **The wrong order.** An answer nobody asked for, two answers to one request, a used or strange request ID, requests before the handshake or after shutdown, an edit that refers to an older revision or another file, an answer for a panel or picker that belongs to another plugin.
- **The end in the middle.** The program dies during the handshake, during a command, in the middle of a message, with requests that red still has to answer, during a reload, while red quits. Is everything it owned (panels, watches, gutter signs, statusline texts, callbacks) cleaned up, and only that? Can a restarted plugin get answers that were meant for the one before?
- **Permissions.** Every host call that a program can make, compared with Rust red's list: does each check the owner, what the manifest declares, and `plugin_permissions` in the settings? Can a plugin reach another one's storage, panels, commands or settings? Which environment variables does it get, and can values end up in the log?
- **What stays after red ends.** The program, its own children, helper programs, sockets and temporary files, after a normal quit, `:qa!`, an error at the start, a crash, `kill -9`, and in a detached session.

Compare each point with Rust red. Where both do the same and it's bad for the user, report it too and say so, because it goes into our list of bugs in Rust red. `BUGS.md` has the known ones, please don't repeat those.

Prove a finding with a small test in your own folder if you can. A plugin for it can be a short Python script. Reply with the findings, the worst first, each with file and line, what a user would notice, whether Rust red has it too, and the repair. Then name in one short list what you looked at and found in order. Leave out matters of taste, and don't change any files of the project.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
