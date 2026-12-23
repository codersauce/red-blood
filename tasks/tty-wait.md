model: ada
effort: high
kind: translate
write: pkg/tty/reader.blood
write: pkg/tty/source.blood
write: pkg/tty/mode.blood
write: pkg/tty/cleanup.blood
write: pkg/tty/package.blood
write: pkg/tty/reader_tests.blood
write: pkg/tty/signals/
write: pkg/tty/waker.blood
write: pkg/tty/README.md
write: pkg/tty_check/probe.blood
check: blood check && blood lint pkg/tty pkg/tty_check && blood test pkg/tty pkg/tty_check && python3 -B tools/check-tty

# One wait for keys, resizes and wakes, without polling

The terminal reader is merged. All 25 scenarios match, and the review found one thing to change: once a waker is shared, `wait_ready` looks for wakes every 10 ms. `PLAN.md` ("One wait") promises a loop that sleeps until something happens. The background workers will wake it for every result, so the reader has to do the same.

`tools/check-tty` now measures it, and fails: a wake takes 8.9 ms (the limit is 1 ms, and I expect far less than 0.1), and an idle second takes 200 context switches (the limit is 25).

**What I'd try first.** `std.os.term_wait_ex` waits for the terminal, SIGWINCH and a wake pipe in one call. `std.os.term_wake_open` opens that pipe and returns a `TermWakeHandle`. The runtime function that writes to it is `blood_term_wake`. The source of `term_wake_open` names it, and Blood's own `pkg/terminal` calls it, but `std` has no public function for it. A pipe of our own as `extra_fd` works too, with public functions only. Take the one that's simpler and safe, and say why.

Then the `Poller` has nothing left to do. Remove it, with its registrations, its event list and everything that kept the two queues in step. The result should be shorter than what's there now.

**What changes for callers.** `Reader.waker` returns a type of ours, `tty.Waker`, because `std.sys.Waker` belongs to the poller. Keep `wake` and `release`, and let several threads share one waker. Change `pkg/tty_check/probe.blood` only as far as this type needs. Leave its commands, reports and measurements as they are, and don't change `tools/check-tty` or the recordings.

**What the check can't see, so tell me how you checked it:**

- A wake that arrives before the wait begins, during a read, or together with a key or a resize isn't lost. Several wakes before one wait may count as one.
- A wake after the reader was closed does nothing. It must never write to a file descriptor that has been closed or reused.
- Closed input still doesn't make the program spin, and it still notices wakes and resizes.
- Every way out closes what was opened, also after a setup that failed halfway.
- Linux x86-64 and arm64 behave the same way. List what you couldn't test there.

Try one more thing and report it: does reading from `/dev/tty` work on macOS now when stdin is a pipe? In red it fails, because kqueue refuses `/dev/tty`. Don't add code for it.

Also write `pkg/tty/README.md`, about as long as `pkg/unicode/README.md`: what the package does, a short example of a loop that reads events and gets woken, how a program restores the terminal after a crash, and where the code comes from. The licence is in `third_party` or in `rust/red/vendor/crossterm`.
