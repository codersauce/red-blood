# Speed

How fast the Blood port is next to Rust red, step by step. **The goal is twice as fast:** over all scenarios, the geometric mean of Rust red's cost divided by the port's is at least 2.0, and no scenario is slower than in Rust red.

## How it's measured

`tools/time-red RUST PORT` plays the same keys in both editors, in turns: the same files, settings, plugins and window (50 rows, 120 columns). Both are release builds, the port with `--lto thin`. Rust red is the unchanged copy at the pin.

- **Above 1.00, the port is faster.** Every number is the middle of the pairs, with the least and the most in brackets.
- **Instructions** count everything the editor's process does, in all threads. They hardly depend on what else runs on this Mac, so they lead while it's busy.
- **Time** is what someone waits for: from the key until the editor has drawn its answer. Every key waits for the last one, so both editors draw equally often. A gain only counts as final once the time agrees on a quiet Mac.
- **No language server runs**, and nothing gets sent over the network or to the clipboard.
- **What neither editor controls** isn't in the instructions: the terminal, macOS starting a program, and Git, which runs as a program of its own.
- A few scenarios are kept aside (`--spare`). They show now and then whether a gain also holds where nobody looked.

`tools/time-red --self-test RED` shows that this works. The same program twice came out at 0.96 to 1.00 in five scenarios, and single pairs were off by up to 13%, at a load of 230. With a millisecond of work added to each write, the same scenarios fell to between 0.72 and 0.92.

## The board

<!-- The table, written by tools/time-red -->
<!-- End of the table -->

## What was tried

| Step | Expected | Measured | Kept |
|---|---|---|---|

## Ideas that would also help Rust red

