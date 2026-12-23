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
check: blood check && blood lint pkg/tty pkg/tty_check && blood test pkg/tty pkg/tty_check && python3 -B tools/check-tty

# Read from the terminal, switch its mode, and clean up after a crash

Fill in every `todo.port` that's left in `pkg/tty`. You wrote these signatures, and they're final. The parser and the input buffer are done and tested.

**The check:** `tools/check-tty` runs `pkg/tty_check/probe.blood` in a pseudo-terminal, in 25 scenarios. It compares what the program reports, the bytes it prints and the mode it leaves the terminal in with recordings of red's own crossterm (`pkg/tty/fixtures/terminal.json`). Don't change the check or the recordings. If you think one is wrong, say so. Repeat it ten times at the end, because these are timing-dependent.

**What the check can't see, so write it carefully and tell me how you checked it:**

- **It has to run on Linux too** (x86-64 and arm64), and you can only run macOS. Constants, structure layouts and signal numbers differ. Take them from Blood's own `std`, or write down where each number comes from.
- **Every way out closes what was opened,** also when the third of five steps fails.
- **An input that has ended** (`read` returns 0, or a hang-up is reported) must not make the program spin. In crossterm a closed terminal reports nothing and the wait goes on. Choose what's right for Blood's level-triggered poller, and describe it in one sentence at the function.
- **A resize during a read, a wake-up during a resize, and a signal during a wait** lose nothing and don't end the program.
- **Several windows can resize quickly.** Crossterm sends one event for all signals that are pending. Do the same.
- On macOS, crossterm can't read keys when stdin isn't the terminal, because kqueue refuses `/dev/tty`. If Blood's poller has the same limit, `open` fails with an error, as red does. If it doesn't, all the better.
- If you need C code for the signal, keep it to a few lines in `pkg/tty/signals/`, and say why Blood can't do it alone.

In your reply, list what's untested on Linux.
