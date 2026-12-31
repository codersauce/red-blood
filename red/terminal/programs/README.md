# Local terminal programs

One scoped worker runs all local PTYs for red’s terminal screens. Open the
service on the editor thread to capture its environment. Fork
`service.serve(notify)` once and let the callback wake the editor.

```blood
let service = Service.open(version)?
let window = service.terminal()?
let id = service.run(window, options, cols, rows)?
```

## From launch to exit

Input and resizes can arrive while `service.launch(id)` is Pending. On each
wake check every run for failure or progress. For a started run, receive
until Empty, Disconnected or the 6 ms screen budget expires.

```blood
match service.try_recv(id) {
    .Chunk(bytes) => feed_screen(bytes),
    .Empty => waits_for_more = true,
    .Disconnected => drained = true,
}
let status = service.exit(id)
```

Schedule another tick if the budget expires. Check the foreground after
reading. Exit and EOF are independent. Report exit once, after draining
or after 500 ms waiting for output (2 s if output continues), but never
while `service.has_unread_output(id)` says that the worker is behind. Schedule
that deadline even if there are no more wakes.

`stop(id)` preserves final output. After exit or launch failure, use
`begin(window)` to discard the run and reuse the screen. Agent leftovers
belong to the window until `release(window)`. User background jobs may
continue. On quit, call `end_programs()`, join the worker, check its
result and call `Service.close(move service)?`.

## Launch and cleanup

The worker waits for exec outside the mailbox lock. Linux requires glibc
2.34. After SETSID, the spawn actions open the slave as the controlling
terminal, duplicate stdin onto stdout and stderr, change directory and
close descriptors from 3 up. On macOS, `spawn.c` forks, claims the slave
with `setsid` and `TIOCSCTTY`, then uses SETEXEC with CLOEXEC_DEFAULT.
Only native code runs in the child. A close-on-exec pipe reports setup
errors. The parent reaps a failed child before returning the error.
A script that doesn't name its program (ENOEXEC) starts again with
`/bin/sh`, in a new terminal, because the first try hung up its own.

## Safety rules

- Keep waits, spawn and notification outside the mailbox lock. Invalidate
  borrowed numbers before close or reap. Unique poll tokens prevent stale
  events from reaching a reused descriptor.
- Protect both PTY ends from inheritance. Darwin needs `WatchedSpawn`
  while creating and marking the master and the error pipe close-on-exec.
  Release it before opening the slave, forking or waiting for exec.
- Keep reading through exit. Darwin can hold the leader until output drains,
  even for one line. Keep the setup slave through that drain. Pause at 16
  queued chunks, allowing one extra read after escalation to free kernel space.
- Probe after arming NOTE_EXIT or a pidfd. An idle worker sleeps until
  the watch fires. Without a watch, space probes 10 ms apart, including
  when the one-shot event arrives just after a negative probe. Use
  `waitid(WNOWAIT)` to observe exit, withdraw the PID and reap immediately.
  A failed wait gives only that terminal code 1.
- Recheck each target in `may_signal`. Never signal a number below 2.
  After reap the first group must be a leftover. A foreground leader must
  still lead its group in the original session. If it has ended, somebody
  must still run in the group. Darwin answers `getsid` and `getpgid` with
  ESRCH for a leader that wasn't collected yet, even between the two calls.
  POSIX group checks and signals cannot be atomic.
- Closing a window seals the input. What waits still gets written, then LF
  and VEOF, so a program that ignores the hangup can finish by itself.
  All of it only after the hangup, or a half-typed command would run.
- Check ending groups about every 10 ms. Forget vanished groups and try
  SIGKILL once after 500 ms. Signals are best effort. For a program that red
  may not signal, such as `sudo`, there is no grace. It loses its terminal
  after 100 ms, so that the kernel hangs up, and stays in `unreaped` until
  it has ended and the worker runs again. On quit allow up to 100 ms for the
  last reaps. A broken poller ends the worker after cleanup. A crash
  leaves only the kernel’s hangup, which a program can ignore.
