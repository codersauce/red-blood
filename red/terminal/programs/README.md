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
or after 500 ms waiting for output (2 s if output continues). Schedule
that deadline even if there are no more wakes.

`stop(id)` preserves final output. After exit or launch failure, use
`begin(window)` to discard the run and reuse the screen. Agent leftovers
belong to the window until `release(window)`. User background jobs may
continue. On quit, call `end_programs()`, join the worker, check its
result and call `Service.close(move service)?`.

## Safety rules

- Keep waits, spawn and notification outside the mailbox lock. Invalidate
  borrowed numbers before close or reap. Unique poll tokens prevent stale
  events from reaching a reused descriptor.
- Protect both PTY ends from inheritance. Give the child its own session
  and controlling terminal for job control. Never run Blood after fork.
- Keep reading through exit. Darwin can hold the leader until output drains,
  even for one line. Include the first read in an idle worker’s launch turn
  and keep the setup slave through the drain. Pause at 16 queued chunks,
  allowing one extra read after escalation to free kernel space.
- Only the worker reaps, even if the window closed during launch. Pin the
  leader through the 500 ms hangup grace and recheck every target in
  `may_signal`. POSIX group checks and signals cannot be atomic. A crash
  leaves only the kernel’s hangup, which a program can ignore.
