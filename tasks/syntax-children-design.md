model: ada
effort: high
kind: signatures
write: red/system/children/
write: red/system/package.blood
check: blood check && blood lint red/system && blood test red/system

# Design the service that runs all child programs

Rust red starts long-running programs in eight places and short ones in about 15. Each place has its own rules for stopping them and for full pipes, and some of them freeze the editor or leave programs running. The port gets one service instead: improvement 3 in `IMPROVEMENTS.md` (read all of it, and row 3 in the last table of `PLAN.md`). Write its types and function signatures in `red/system/children/`: `spec`, `service`, `output` and `run`. Another worker fills in the bodies, and a third writes tests against your signatures before that. A mistake here freezes the editor or leaves programs running, so think the hard cases through now.

**Start from** `probes/childprobe/main.blood`, which works on macOS and Linux arm64, and from the rows about it in `RESEARCH.md`. PLAN.md, "Main loop and background work", says how workers and the main loop talk. `red/program.blood`, `red/session_writer.blood` and `red/system/save/saver.blood` show how that looks in the port today.

**The callers.** Read each one in `rust/red/src`. Every rule that you find there has to fit into the spec, although only the last three get moved now:

- `plugin/process.rs`: lines or raw output with limits, 16 queued events, an environment built from a list
- `plugin/rpc.rs` 440 to 900: a write that takes more than 10 s fails, 64 KiB kept of stderr, a graceful end with a grace period
- `plugin/companion.rs`: one request at a time, full environment
- `lsp/client.rs` 200 to 560, 700 to 780 and 1774 to 1900: frames with headers, a tail of stderr lines, "exited" versus "closed its stdout"
- `copilot.rs` 478 to 560, `codex/mod.rs` 620 to 760, `claude/launch.rs` 84 to 330 (a write may take 30 s)
- `editor/shell_command.rs`: a process group, Ctrl-C to it, one second of grace, then the end. Output keeps coming while it runs. The filter sends a whole buffer in and keeps all output.
- `language_tools/store.rs` 280 to 330: a group with a limit of 420 s
- short ones: `formatter.rs` 140 to 281, `update.rs` 780 to 880 (it retries ETXTBSY), `rustup.rs` 140 to 168, `plugin/package.rs` 870 to 900, `explore/index.rs` 489, `download.rs`. In the port: `red/syntax/formatter.blood`, `git_clone` in `red/plugin/package/prepare.blood`, `red/system/download.blood`, `git` in `red/syntax/explore/index/review.blood`

**What the service has to guarantee**

1. A caller never waits for a program. It queues bytes and gets an answer at once, also when the queue is full or the program is gone. Only `run` waits, and it has a limit in time.
2. One program never holds up another. That covers one that stops reading, one that floods its output, and a caller that doesn't fetch its events. In the last case that program's pipe stays unread until there's room, without the loop spinning.
3. All memory has a limit, per program and in both directions. Say in the spec what happens at each limit.
4. Stopping always comes to an end: ask, wait, then kill the group, then reap, also when the program ignores the request, has already ended, or left children behind. Quitting the editor stops everything in a time that can be stated. Only programs that the caller asked to keep, such as those from `:!server &`, live on.
5. Afterwards no zombie, no process of a stopped group and no open descriptor is left, also when starting fails halfway.
6. No signal ever goes to a process number that has been reaped, because another program may have it by then. A group's number stays taken as long as its leader hasn't been reaped, so the order of killing and reaping matters. `waitid` with `WNOWAIT` may help.
7. The last output before the end isn't lost, and neither is a message cut off in the middle: the caller learns that it was incomplete. Whether the end is reported when the program ends or when its output closes is the caller's choice, because children that were left behind can hold the output open.

**Traps to have an answer for.** Say in the doc comment of the function concerned what it does:

- `std.sys` hides pipes, so descriptors are raw. Who owns each one, and who closes it on every way out? A `linear struct` lets the compiler check it.
- Programs started elsewhere at the same moment (`std.sys.spawn_io`, the clipboard) must not inherit our pipes, or a server never notices that red is gone. Linux has `pipe2`, macOS doesn't.
- A pipe that nobody reads any more counts as writable forever. SIGPIPE has to be ignored in red, but not in the programs. Neither may they inherit a signal mask.
- `posix_spawnp` returns its error instead of setting `errno`. Check that Blood's `spawn_attrs` reports a missing program as such.
- Rust looks a program up in the `PATH` of the new environment, when that was changed, and resolves a relative path in the new folder. `posix_spawnp` uses our own `PATH`. Language servers have `env.PATH` in their config.
- Paths and arguments that aren't UTF-8 have to work. `red/syntax/explore/index/review.blood` shows how `std.sys` takes them. If `ProcSys` can't, say what would.
- The program can end before its end is watched (ESRCH from kqueue). `pidfd_open` can be missing or forbidden in a container.
- macOS allows 256 open descriptors by default. Count what each program costs.
- A worker may only wait in Blood's own calls (`PORTING.md`, "async"). Every C call has to return at once.
- `kill` can fail, and a program can hang in the kernel after SIGKILL. The service still goes on.
- A command such as `red plugin install` runs `git` and `curl` without an editor. `run` has to work there without a service thread, with the same code underneath, not a second copy. A caller can also be cancelled while it waits (`abort_if_cancelled` in `red/system/download.blood`), and `curl`'s output is used while it arrives.

**Shape**

- Callers bring no closures that get stored (`PORTING.md`). Decide how events reach a worker or the main loop, and what wakes it. `red.system` mustn't know the terminal or the editor.
- JSON is decoded elsewhere. The service only cuts output into lines, frames with a `Content-Length` header, or pieces as they come. The rules of `read_lsp_frame` and `framing.rs` for damaged and oversized input stay, and so do their texts.
- A test needs to see how many programs and descriptors the service still holds. Time comes from `std.sys.Clock`, so tests can move it.
- Keep it as small as the rules allow. PLAN.md expects 750 lines instead of 1,900. A setting that no caller needs doesn't exist.
- Types, constants and derives are finished code. Each function that isn't trivial calls `todo.port` with the place in the Rust that it replaces. Files stay under 500 lines. No `pub` without a caller outside the file.

`blood lint` must stay clean. Since nothing calls the new functions yet, it may report `unwired_export` for tested ones only, so don't add tests.

Reply with:

1. The design in at most a page: who owns what, the life of a program as a list of states, and the way of one message in each direction.
2. A table: each Rust caller, and the spec it would use. Name every difference that a user could notice, and every rule of the Rust that you dropped.
3. The answer to each trap in a sentence.
4. The tests that the bodies have to pass, one line each, with what's checked afterwards. Include the times when two things happen at once.
5. What you tried out, and what you couldn't express or verify.
