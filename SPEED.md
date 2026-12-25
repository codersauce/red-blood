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

- **Instructions: 1.05 times as fast as Rust red** over all scenarios. Slower in 7 of them: Start with 60 MB of text, Jump around in 60 MB of text, Quit, Type in a text file, Type in a Rust file, Paste 1 MB, undo and redo it, Move and scroll in a detached session.
- **Time:** not measured yet, this needs a quiet Mac.

| Scenario | Instructions | Time | Rust red, p50 and p95 | Port, p50 and p95 | Memory, MB | Output, KB | Commit, date, load |
|---|---|---|---|---|---|---|---|
| Start without a file | 1.04 (1.03 to 1.05) | - | - | - | 16 → 15 | 5 → 5 | 6fa4cda9-dirty, 2026-12-25, 185 to 195 |
| Start with a text file | 1.08 (1.05 to 1.11) | - | - | - | 18 → 20 | 12 → 12 | 6fa4cda9-dirty, 2026-12-25, 185 to 195 |
| Start with a Rust file | 1.09 (1.06 to 1.10) | - | - | - | 19 → 20 | 19 → 19 | 6fa4cda9-dirty, 2026-12-25, 185 to 195 |
| Start with a Rust file, no plugins | 1.05 (1.03 to 1.06) | - | - | - | 13 → 14 | 10 → 10 | 6fa4cda9-dirty, 2026-12-25, 184 to 195 |
| Start with 60 MB of text | **0.36 (0.35 to 0.39)** | - | - | - | 210 → 516 | 13 → 6 | 6fa4cda9-dirty, 2026-12-25, 184 to 195 |
| Type in a text file | **0.62 (0.56 to 0.67)** | - | - | - | 19 → 21 | 25 → 25 | 6fa4cda9-dirty, 2026-12-25, 190 to 198 |
| Type in a Rust file | **0.70 (0.69 to 0.72)** | - | - | - | 27 → 27 | 34 → 34 | 6fa4cda9-dirty, 2026-12-25, 191 to 199 |
| Type in a Markdown file | 1.07 (1.06 to 1.07) | - | - | - | 38 → 36 | 25 → 25 | 6fa4cda9-dirty, 2026-12-25, 194 to 209 |
| Search in a Rust file | 1.03 (1.01 to 1.06) | - | - | - | 21 → 21 | 55 → 53 | 6fa4cda9-dirty, 2026-12-25, 193 to 198 |
| Search in 2 MB of Rust | 1.40 (1.39 to 1.40) | - | - | - | 43 → 94 | 308 → 302 | 6fa4cda9-dirty, 2026-12-25, 191 to 198 |
| Find a file by its name | 1.22 (1.15 to 1.44) | - | - | - | 23 → 21 | 94 → 108 | 6fa4cda9-dirty, 2026-12-25, 194 to 199 |
| Scroll a Rust file with j | 1.27 (1.15 to 1.30) | - | - | - | 22 → 23 | 1177 → 1177 | 6fa4cda9-dirty, 2026-12-25, 193 to 202 |
| Scroll Markdown with the wheel | 1.38 (1.28 to 1.47) | - | - | - | 30 → 32 | 685 → 685 | 6fa4cda9-dirty, 2026-12-25, 193 to 202 |
| Half pages through 2 MB of Rust | 1.59 (1.21 to 1.66) | - | - | - | 40 → 96 | 837 → 797 | 6fa4cda9-dirty, 2026-12-25, 197 to 203 |
| Jump around in 60 MB of text | **0.44 (0.37 to 0.49)** | - | - | - | 210 → 640 | 168 → 170 | 6fa4cda9-dirty, 2026-12-25, 196 to 202 |
| Delete, undo and redo in 2 MB of Rust | 1.08 (0.85 to 1.13) | - | - | - | 41 → 50 | 231 → 226 | 6fa4cda9-dirty, 2026-12-25, 197 to 202 |
| Paste 1 MB, undo and redo it | **0.94 (0.94 to 0.96)** | - | - | - | 31 → 35 | 31 → 31 | 6fa4cda9-dirty, 2026-12-25, 197 to 203 |
| Open the Git screen and move in it | 1.30 (1.11 to 1.52) | - | - | - | 22 → 22 | 35 → 33 | 6fa4cda9-dirty, 2026-12-25, 197 to 209 |
| Move and scroll in a detached session | **0.96 (0.96 to 0.98)** | - | - | - | 21 → 21 | 770 → 770 | 6fa4cda9-dirty, 2026-12-25, 198 to 209 |
| Four seconds without a key | 3.64 (3.44 to 4.22) | - | - | - | 20 → 20 | 0 → 0 | 6fa4cda9-dirty, 2026-12-25, 197 to 209 |
| The same in a detached session | 2.23 (2.06 to 2.29) | - | - | - | 20 → 22 | 0 → 10 | 6fa4cda9-dirty, 2026-12-25, 198 to 209 |
| Quit | **0.62 (0.53 to 0.62)** | - | - | - | 20 → 20 | 0 → 0 | 6fa4cda9-dirty, 2026-12-25, 203 to 209 |

<!-- End of the table -->

## What was tried

| Step | Expected | Measured | Kept |
|---|---|---|---|

## Ideas that would also help Rust red

