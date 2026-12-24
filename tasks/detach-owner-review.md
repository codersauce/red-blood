model: ada
effort: high
kind: review
on: signatures-editor-programs

# Review the sessions that outlive the terminal

`red --detach=NAME` starts an owner without a terminal, and `--attach` shows it. The Rust is `src/headless/mod.rs`, the functions about sessions in `src/main.rs` (`attach_session`, `paint_detached_delta`, `start_detached_owner`, `wait_for_detached_owner`, the core session), and the files under `src/session_ipc`. The Blood is `red/detach/*.blood` (without `client*.blood`), `red/program_sessions.blood` and the calls to it in `red/program.blood` and `red/program_hosts.blood`. Another model wrote it. `red/editor/detached/`, `red/detach/client*.blood` and `red/session` aren't part of this review.

Someone's unsaved text lives in the owner. So find every way in which it can lose text, hang, use a whole processor core, or let somebody in who doesn't have the token. `tools/check-sessions` and the tests next to the code show what's already covered. Look hardest at what they can't show:

- **A client that behaves badly:** half a message, a message of the largest size, many connections at once, one that never reads, one that leaves in the middle of a clipboard question. The editor's own work has to go on meanwhile. Rust red waits for its clients at some of these places, and the port doesn't on purpose.
- **The order at the end:** quitting, `--stop`, an error in a turn, and an owner whose services fail to start. Follow `run_with_hosts`, `own_session`, `own_pickers`, `serve_session` and `DetachedEditorCore.shutdown`. Is the session snapshot always written, does every worker end, and are the socket, the token and the PID file removed only after that?
- **Starting:** two `--detach` with one name at the same time, an owner that dies before it answers, files with names that aren't UTF-8 or start with `-`, and an old socket from a crash.
- **Waking up:** the owner has no timer (improvement 7). Is there any event after which it sleeps although there's work: a worker's answer, a timer of a plugin, a save that's waiting, a client that connects while the loop is busy?
- **The attached terminal:** a paste in many pieces, a resize during an answer, a lost owner, and whether the terminal is restored after every kind of end.
- **Descriptors:** which ones the owner inherits, and which ones its children inherit.

Two differences are known: Rust red's client reports "Broken pipe" after quitting an attached session, and Rust red's owner ends when it can't accept another client. The port does neither.

Prove a finding with a small test in the style of `red/detach/owner_tests.blood` if you can. Your sandbox may refuse sockets, so say which findings you only read in the code. Reply with the findings, the worst first, each with the file and line in both versions, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
