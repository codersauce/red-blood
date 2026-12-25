# Local terminal programs

This is the process half of `src/embedded_terminal/session.rs` for macOS and Linux.
These are signatures. The operations trap at `todo.port` pending implementation.
The source in `tasks/terminal-programs-signatures.md` has gaps and no original line
numbers. The numbers in the traps count from the first line of its session.rs excerpt.

## Two lifetimes

Open one Service with red's version and agent pager table. Pass the raw environment
through Setup once. Fork `serve` in the editor's scope, with its existing wake callback.
Only the worker reads, writes, launches and waits for children. Keep the mailbox lock
short. Never hold it across spawn, poll, file lookup, notification or a wait for exit.

A Terminal lives until window close. An Id lives from run to begin or window close.
Allocate both with `std.sync.next_unique_id`. Key poll events by run and source,
never by fd. A stale request or readiness event cannot reach the next command.
All PTY and watch descriptors and the unreaped child each have one linear owner.
The mailbox lends the master only under its lock for short ioctls and signal keys.
Revoke that loan before deregistering and closing. Check the run and PID again
after a name or directory lookup.

## Example in red.terminal.programs

With the service running and a screen already sized, start one command.

```blood
let window = service.terminal()?
let id = service.run(window, options, cols, rows)?
```

On wake check `service.launch(id)`. Pending may already accept input. Failed
carries the full diagnostic. Started remains visible even for an immediate exit.
Feed one chunk at a time. Check the six millisecond budget after each chunk and
schedule another tick if it runs out.

```blood
match service.try_recv(id) {
    .Chunk(bytes) => feed_screen(bytes),
    .Empty => waits_for_more = true,
    .Disconnected => drained = true,
}
let status = service.exit(id)
```

Remember when the screen first sees a status. Report it once when drained,
after 500 ms if waiting for more, or after 2 s if continuously printing.
Schedule that tick even without another wake. Keep reading until begin or release.
Only the screen knows whether the command was interactive and which shell it
recognized. After a read check foreground, and compare program names for an
exec in place. Unknown foreground is busy while running. An exited run is idle.

Use `stop(id)` to keep the last output. Use `begin(window)` to discard a
finished run before another command. Use `release(window)` to close the window.
At editor shutdown call `end_programs()`, join serve, check its result and
consume the endpoint with `Service.close(move service)`.

## Launch and delivery

- Resolve home even with a valid cwd. Use a directory if it exists, otherwise
  HOME, the account home or `/`. Search explicitly cwd-relative names there
  only. For other relative names search the child's PATH against that directory.
  Keep portable-pty's ordered diagnostics, including an absent PATH, and its
  separate absolute-path errors. Prefix open failures with “Could not open a
  terminal” and spawn failures with “Could not start” and the requested shell.
- red always supplies a shell. Preserve the original argv[0], with `-c` and
  the unmodified line only for Some. The login-shell branch is unreachable.
  Resolve SHELL from an executable environment or account shell, then `/bin/sh`.
  Overlay the inherited entries, even an invalid SHELL, as CommandBuilder does.
  Set TERM=xterm-256color, COLORTERM=truecolor, TERM_PROGRAM=red and
  TERM_PROGRAM_VERSION. Apply all agent pagers only for agents. Remove LINES,
  COLUMNS and TERMCAP. Sort by raw key and pass one value per name.
- Use posix_spawn with SETSID, an empty signal mask and default CHLD, HUP,
  INT, QUIT, TERM and ALRM. Undo red's watched dispositions and SIGPIPE ignore.
  Open the slave as fd 0 in the new session without O_NOCTTY to acquire the
  controlling terminal. Duplicate to 1 and 2. Close inherited extras with Darwin
  CLOEXEC_DEFAULT or Linux close actions for those in /proc/self/fd without the flag. Preserve umask.
- Protect Darwin fd creation through CLOEXEC and failure cleanup with WatchedSpawn.
  Use atomic CLOEXEC where available. Release the guard before native spawn.
  Size before spawn and reconcile any later resize under the publication lock.
  Live resizes use TIOCSWINSZ directly, with zero pixel sizes.
- Linux releases the setup slave after spawn. On macOS keep it until leader
  exit and a nonblocking drain to would-block, respecting output credit across
  turns. Then close it and resume ordinary reads. Read readiness alone cannot
  save a short program's output from last-slave close. Holding the slave delays
  EOF if a still-running child closes its streams. Discarding a run also drops
  the hold. Never wait for EOF to publish status.
- Rotate among ready masters. Pause reads at 16 chunks of at most 64 KiB.
  Taking a chunk wakes the poller. Keep exit and write interest independent.
  Read through hangup until zero or a terminal error, including Linux EIO.
- Use InputQueue for both submission limits, 16 MiB for a user and 64 KiB for
  replies. Time the active piece with Clock from its first attempt. Retry its
  suffix on readiness. A failed write seals input, leaving output readable.
  On writer teardown attempt LF and nonzero VEOF, tracking short writes even
  there. Discard or shutdown must never wait for a nonreader.
- For a stuck queue only, use live ISIG and VINTR, VQUIT or VSUSP to recognize
  a single user byte. Clear waiting input, signal the foreground group and
  flush the slave input with TCIFLUSH. Preserve the active piece.

## Exit and quit

Observe the leader with waitid(WNOWAIT | WNOHANG) on a kqueue exit watch or
pidfd, probing immediately and using timed probes if the watch fails. Report code
1 for signals or wait failure. ECHILD revokes authority. Serialize natural
retirement against stop. Reap with waitpid(WNOHANG) as soon as the last signal
that needs the leader's identity is settled. Never wait for output credit to reap.

Stop samples the foreground before sending HUP to it and the first group.
Exclude numbers below 2. Keep one deadline per group, 500 ms after HUP.
Pin the session leader through escalation. A distinct foreground leader must
still belong to that session and group. Once a leader is gone, require
`is_leftover` immediately before either signal. Check for an absent leader
and an existing group. POSIX cannot make that check atomic with killpg.

On natural agent exit, save verified leftovers after reap. If the window has
already closed, move them straight to the grace list. Keep the window record
until all its runs have transferred their obligations. Leave the user's own
background jobs alone. Never start a second grace on quit.

A release or quit during spawn covers the late result too. Check controls,
watches and grace deadlines even when a master is full. Join only after
scheduled kills and owned reaps. After SIGKILL retain a probe-only record
until the targeted group is gone or its identity changes. Release the leader
pin before probing for disappearance so a zombie cannot prevent its own reap.
Report cleanup errors, including a group that cannot be confirmed gone. A stalled native
launch can delay the worker and its join. A crash leaves only the system's
hangup on last-master close.
