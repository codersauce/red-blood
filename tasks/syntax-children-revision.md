model: ada
effort: high
kind: signatures
write: red/system/children/
write: red/system/package.blood
check: blood check && blood lint red/system && blood test red/system

# Revise the design of the service that runs all child programs

`red/system/children/` holds your signatures for improvement 3. `tasks/syntax-children-design.md` was the task, with its guarantees and traps. I reviewed the design. Its core stays: mailboxes under a short lock, one poll worker, linear descriptors, write tickets, `waitid` with `WNOWAIT`, and the `WatchedSpawn` lock. These decisions change:

1. **A program that ends by itself leaves its children alone.** Killing the rest of its group would take git's credential cache with it, or an `:!server &`. Rust doesn't do it either, and `IMPROVEMENTS.md` promises that. Only a stop kills the group: a cancel, a limit, `release` of a running program, or quitting.
2. **`End.Leader` means: when the leader has ended, read what's in the pipes at that moment, close them, reap and report `Finished`.** Nothing waits for programs that were left behind. `End.Drained` waits for both outputs to close and keeps the leader unreaped until then, so a stop can still reach the group safely. With that, `Exited` isn't needed as an event of its own, because `Finished` has the status. Drop it, unless you find a caller that needs both.
3. **`keep`** only says what quitting does with a group whose leader has already ended by itself, as after `:!server &`: it stays. A leader that's still running gets stopped on quitting, also with `keep`, as `kill_on_drop` does in Rust. No `SETSID` anywhere, because it changes what a program can do with the terminal.
4. **Sharing red's process group must be possible.** `red plugin install` runs `git clone` from a terminal: Ctrl-C has to reach git, and git has to be able to ask for a password. A program in its own group would be stopped by SIGTTIN and hang. In that mode a stop only signals the leader. Use it for `git clone` and `curl`, and wherever else Rust's behavior depends on it.
5. **`run` may have no limit in time.** Rust has none for `git clone`, `git` for exploring and downloads without a configured one, and a slow network must not break them. Cancelling still ends them at once.
6. **No reaper that outlives the service.** When red ends, the system reaps what's left. `serve` only returns what's pending. Inside the editor, all callers of `run` pass the service.
7. **Launching.** Start each program in a task forked in `serve`'s scope, so a slow `posix_spawn` holds up nobody else. If Blood can't express that, launch on the service's thread and say so in the doc comment. `run` without a service launches directly.
8. **ENOEXEC:** `execvp` and `posix_spawnp` run a script without a `#!` line through `/bin/sh`, and Rust relies on that. Do the same.
9. JSON-RPC plugins keep 16 KiB of stderr, as in Rust. The 64 KiB in my task were wrong. `MAX_CHILDREN` becomes 64, because EMFILE gets reported anyway.

**Files.** `service.blood` would go far beyond 500 lines. Split it: `service` (the handle and mailboxes that callers see), `driver` (the poll worker), `launch` (pipes, `PATH`, `posix_spawn`), `descriptors` or whatever you find clearer. Break `turn` and `launch` into the functions that a reader would expect, each with its signature, a doc comment of one to three sentences and `todo.port`. The long comments above them now mix rules for several functions: move each rule to the function that keeps it, and cut what the code will show by itself. Someone has to be able to fill in `output`, `launch`, and `service` with `driver` at the same time, in three jobs, without changing a signature.

Also write `red/system/children/README.md`, at most 60 lines, for people who use or change the service: the states of a program, who owns what, what happens on each kind of stop, and how a caller uses it, with one short example for a long-running program and one for `run`. Plain words, short sentences.

Reply with what changed beyond these points, the revised table for the four callers that move now (formatter, `git clone`, `git` for exploring, download), and what's still unverified.
