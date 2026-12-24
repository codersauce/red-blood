# Child programs

Open one Service. Fork serve in the editor's task scope.
Call shutdown, join serve, inspect the pending IDs, then close the service.
No reaper lives past serve. The OS takes over when red exits.

## From start to finish

- Queued. A mailbox owns the spec, write tickets and events. Its lock is short.
- Launching. A scoped task owns setup and hands the pipes and leader to the poll worker.
- Running. Only the worker reads, writes, signals and reaps. Full output queues pause reads.
- Ending. Natural exit leaves descendants alone, unless end_group is set. Leader saves the bytes already
  in each pipe and closes it. Drained waits for both outputs to close.
  The leader stays unreaped until red can give up the right to signal it.
- Finished. Saved output and partial messages come before the final status.
  Closed includes any known leader status. Pending means cleanup is still owed.
  The worker retries while serving. A pending job still takes a slot.

## Stops

Own makes a new group. Shared keeps terminal access in red's group.
Stops target the whole new group or just the shared group's leader.
Any program in the session can join a group, as in Rust red. It then gets stopped with it.
Kill acts now. Interrupt sends SIGINT. Finish flushes writes and closes stdin.
The grace ends with the leader. Then kill any survivors before reaping. A deadline or rejected sink
requests Kill. A framing limit follows the stream's policy.
Release discards events and stops a running job, even during launch.
Quit stops all running jobs. Only a naturally ended, still-owned keep group
is spared on quit. A job that's released or quit while it starts is stopped
with everything it started, even if it ended by itself in the meantime. An earlier explicit stop wins. Redirect background output
if the job needs to write after red closes its pipes.
Quit allows two seconds of grace and two for cleanup across all jobs.
A stalled native spawn can delay the scope's join.

## Examples in red.system.children

For a long-running server, supply raw argv and a bounded stdin pipe.
Pass None to wake the editor or share a worker's waker.
```blood
let spec = Spec { argv: move argv, stdin: .Pipe { messages: 16, bytes: 65536 }, stdout: .Lsp }
let id = service.start(move spec, .None)?
let ticket = service.write(id, request)?
```
On each wake, drain next(id) until None or Finished. Written covers all
tickets up to its number. Retry Full on credit. InputFailed fails the rest.
Call close_input for EOF, stop to cancel, or release if you stop reading.
For JSON-RPC plugin diagnostics use Tail with MAX_DIAGNOSTIC_BYTES (16 KiB).

Only `Service.run` and `Service.run_here` wait. The editor calls the first on a
worker, the command line the second, where nobody serves. Callers that can be
in both need `Programs`, with the layer `Shared` or `Alone`. No timeout is required. Cancelling the
worker's task stops the command.
```blood
let spec = Spec { argv: move argv, group: .Shared, stderr: .Null }
let report = service.run(move spec, b"", { stream, bytes =>
    accept_chunk(stream, bytes)
})?
```
The caller's accept_chunk bounds storage and returns false to stop.
Check the report's errors, cleanup and status. A nonzero exit is data.
