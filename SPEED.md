# Speed

How fast the Blood port is next to Rust red, step by step. **The goal is twice as fast:** over all scenarios, the geometric mean of Rust red's cost divided by the port's is at least 2.0, and no scenario is slower than in Rust red.

**The second goal is memory:** no scenario takes clearly more than in Rust red. An idea that gains speed with a lot of memory says so in its row.

**The order:** first the scenarios below 1.00, then typing and scrolling, which people feel most. Crash safety comes before speed: changes to quitting and snapshots are reviewed by Ada and Port core before they're handed over, and in doubt a sync stays.

## How it's measured

`tools/time-red RUST PORT` plays the same keys in both editors, in turns: the same files, settings, plugins and window (50 rows, 120 columns). Both are release builds, the port with `--lto thin`. Rust red is the unchanged copy at the pin. Every row says which Mac it comes from. On the second one, the M3 Max, nothing else runs. Rust red is built there with Rust 1.98.1, and with 1.99.1 on the M5 Max.

- **Above 1.00, the port is faster.** Every number is the middle of the pairs, with the least and the most in brackets.
- **Instructions** count everything the editor's process does, in all threads. They hardly depend on what else runs on this Mac, so they lead while it's busy.
- **Time** is what someone waits for: from the key until the editor has drawn its last picture for it. Each key waits until the one before is answered. A gain only counts as final once the time agrees on a quiet Mac.
- **Why the last picture:** until the evening of 2026-12-25 the clock stopped at the first one. But for keys that belong together, such as `dd` or `:%s/a/b/g`, Rust red already draws one for the first key, and the port only the finished answer. So the macro looked nine times slower than in Rust red, though it's done sooner. No time from before is in the table.
- **A picture that comes more than 20 ms after the one before isn't counted.** The suggestions often come 25 to 35 ms after a letter. So a version that shows them sooner can look slower: typing with many Chinese characters came out at 0.93, and at 1.09 and 1.13 with a wait of 100 ms (2026-12-31). The other way round, an old version looked faster at the end of a very long line than it was, because its second picture came too late to be counted. The bytes written gave it away: a quarter of the new version's. `spare-type-signs` and `spare-line-end` wait 100 ms. The other scenarios for typing still wait 20 ms.
- **No language server runs**, and nothing gets sent over the network or to the clipboard.
- **What neither editor controls** isn't in the instructions: the terminal, macOS starting a program, and Git, which runs as a program of its own.
- A few scenarios are kept aside (`--spare`). They show now and then whether a gain also holds where nobody looked.

`tools/time-red --self-test RED` shows that this works. The same program twice came out at 0.96 to 1.00 in five scenarios, and single pairs were off by up to 13%, at a load of 230. With a millisecond of work added to each write, the same scenarios fell to between 0.72 and 0.92.

## The board

<!-- The table, written by tools/time-red -->

- **Instructions: 1.44 times fewer than Rust red** over all scenarios. Worse in 5 of them: Move by words in a very long line with é, 漢 and 👋, Start with 60 MB of text, Start with 60 MB of text and move at once, Paste 1 MB, undo and redo it, Type in a text file with an é in each line.
- **Time: 0.97 times as fast as Rust red** over all scenarios. Worse in 13 of them: Move by words in a very long line with é, 漢 and 👋, Start with 60 MB of text and move at once, Start with 60 MB of text, Start for the second time and jump to the end at once, Start with a text file and move at once, Start without a file, Quit, Start with a text file, for the second time, Start without a file, for the second time, Start with a text file, Start with a Rust file, Start with a Rust file, no plugins, Type in a text file with an é in each line.

| Scenario | Instructions | Time | Rust red, p50 and p95 | Port, p50 and p95 | Memory, MB | Output, KB | Commit, date, load, Mac |
|---|---|---|---|---|---|---|---|
| Start without a file | 1.22 (1.22 to 1.23) | **0.59 (0.56 to 0.63)** (busy) | 70.0 and 70.0 ms | 115.3 and 115.3 ms | 17 → 16 | 5 → 5 | e352852d against 881ac191, 2026-12-29, 6 to 7, M3 Max |
| Start with a text file | 1.31 (1.31 to 1.32) | **0.67 (0.61 to 0.71)** (busy) | 69.1 and 69.1 ms | 103.0 and 103.0 ms | 18 → 18 | 12 → 12 | e352852d against 881ac191, 2026-12-29, 6 to 6, M3 Max |
| Start without a file, for the second time | 1.21 (1.19 to 1.21) | **0.66 (0.59 to 0.70)** | 66.3 and 66.3 ms | 100.8 and 100.8 ms | 17 → 16 | 5 → 5 | e352852d against 881ac191, 2026-12-29, 4 to 5, M3 Max |
| Start with a text file, for the second time | 1.28 (1.28 to 1.29) | **0.65 (0.62 to 0.67)** | 64.5 and 64.5 ms | 99.8 and 99.8 ms | 18 → 18 | 12 → 12 | e352852d against 881ac191, 2026-12-29, 3 to 4, M3 Max |
| Start with a Rust file | 1.21 (1.21 to 1.21) | **0.77 (0.70 to 0.88)** | 76.5 and 76.5 ms | 101.2 and 101.2 ms | 20 → 19 | 20 → 20 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Start with a Rust file, no plugins | 1.11 (1.10 to 1.11) | **0.80 (0.62 to 0.86)** | 53.4 and 53.4 ms | 66.4 and 66.4 ms | 13 → 13 | 10 → 10 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Start with 60 MB of text | **0.73 (0.73 to 0.73)** | **0.48 (0.47 to 0.50)** | 97.9 and 97.9 ms | 204.7 and 204.7 ms | 210 → 271 | 13 → 13 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Start with a text file and move at once | 1.31 (1.31 to 1.32) | **0.56 (0.51 to 0.60)** | 57.7 and 57.7 ms | 102.7 and 102.7 ms | 18 → 18 | 13 → 13 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Start for the second time and jump to the end at once | 1.16 (1.15 to 1.16) | **0.48 (0.45 to 0.52)** | 50.4 and 50.4 ms | 99.7 and 99.7 ms | 16 → 17 | 14 → 22 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Start with 60 MB of text and move at once | **0.73 (0.73 to 0.74)** | **0.39 (0.36 to 0.40)** | 81.6 and 81.6 ms | 210.8 and 210.8 ms | 210 → 272 | 13 → 13 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Type in a text file | 1.35 (1.35 to 1.35) | 1.15 (1.07 to 1.34) | 2.7 and 8.4 ms | 2.6 and 5.8 ms | 19 → 19 | 41 → 41 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Type in a Rust file | 1.44 (1.22 to 1.54) | 1.19 (0.94 to 1.23) | 3.7 and 8.4 ms | 3.7 and 6.6 ms | 27 → 26 | 115 → 115 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Type whole blocks in a Rust file | 1.39 (1.34 to 1.40) | 1.21 (1.20 to 1.39) | 5.6 and 30.0 ms | 5.3 and 24.8 ms | 27 → 26 | 201 → 199 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |
| Type in a Markdown file | 1.82 (1.82 to 1.82) | 1.08 (1.05 to 1.11) | 17.6 and 19.9 ms | 16.3 and 19.1 ms | 36 → 39 | 50 → 50 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Move and type in long wrapped lines | 1.52 (1.51 to 1.53) | 1.33 (1.11 to 1.59) | 2.6 and 12.7 ms | 1.9 and 7.0 ms | 21 → 22 | 42 → 54 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Type in a text file with an é in each line | **0.91 (0.90 to 0.91)** | **0.96 (0.83 to 0.97)** | 2.8 and 9.1 ms | 2.9 and 9.3 ms | 19 → 19 | 41 → 41 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Move by words in a very long line with é, 漢 and 👋 | **0.22 (0.22 to 0.22)** | **0.38 (0.33 to 0.40)** | 6.9 and 19.7 ms | 16.2 and 45.9 ms | 23 → 22 | 57 → 56 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Search in a Rust file | 1.83 (1.83 to 1.84) | 1.29 (1.12 to 1.34) | 1.6 and 2.6 ms | 1.5 and 2.1 ms | 21 → 20 | 55 → 53 | e352852d against 881ac191, 2026-12-29, 2 to 2, M3 Max |
| Search in 2 MB of Rust | 3.42 (3.40 to 3.42) | 2.75 (2.05 to 2.76) | 9.5 and 17.4 ms | 2.1 and 6.2 ms | 36 → 35 | 299 → 293 | e352852d against 881ac191, 2026-12-29, 2 to 2, M3 Max |
| Find a file by its name | 1.63 (1.63 to 1.65) | 1.42 (1.34 to 1.75) | 4.4 and 27.9 ms | 3.9 and 9.0 ms | 24 → 22 | 100 → 112 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Scroll a Rust file with j | 1.67 (1.67 to 1.68) | 1.51 (1.38 to 1.69) | 7.3 and 8.6 ms | 4.8 and 5.7 ms | 23 → 22 | 1230 → 1230 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Scroll Markdown with the wheel | 1.82 (1.82 to 1.83) | 1.51 (1.38 to 1.59) | 7.1 and 14.5 ms | 4.5 and 12.6 ms | 29 → 28 | 685 → 685 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Half pages through 2 MB of Rust | 1.96 (1.96 to 1.96) | 1.78 (1.68 to 2.19) | 11.0 and 15.7 ms | 5.3 and 10.0 ms | 32 → 39 | 832 → 791 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Jump around in 60 MB of text | 2.31 (2.30 to 2.33) | 2.01 (1.88 to 2.87) | 7.5 and 15.6 ms | 4.6 and 5.3 ms | 459 → 398 | 112 → 108 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Save the session twice with 60 MB of text | 1.18 (1.17 to 1.18) | 1.20 (1.07 to 1.50) | 4.0 and 5.7 ms | 3.3 and 4.8 ms | 766 → 769 | 2 → 2 | e352852d against 881ac191, 2026-12-29, 2 to 3, M3 Max |
| Delete, undo and redo in 2 MB of Rust | 1.32 (1.32 to 1.33) | 1.30 (1.28 to 1.41) | 12.7 and 14.6 ms | 9.7 and 11.0 ms | 29 → 35 | 240 → 235 | e352852d against 881ac191, 2026-12-29, 2 to 2, M3 Max |
| Paste 1 MB, undo and redo it | **0.81 (0.80 to 0.81)** | 1.05 (1.00 to 1.20) | 7.3 and 29.0 ms | 6.8 and 27.8 ms | 31 → 33 | 31 → 31 | e352852d against 881ac191, 2026-12-29, 2 to 2, M3 Max |
| Open the Git screen and move in it | 1.75 (1.72 to 1.76) | 1.28 (1.19 to 1.58) | 2.4 and 2.9 ms | 2.4 and 2.5 ms | 22 → 21 | 35 → 33 | e352852d against 881ac191, 2026-12-29, 2 to 2, M3 Max |
| Move and scroll in a detached session | 1.54 (1.53 to 1.54) | 1.55 (1.46 to 1.59) | 11.0 and 12.4 ms | 7.5 and 8.5 ms | 21 → 20 | 770 → 770 | e352852d against 881ac191, 2026-12-29, 2 to 2, M3 Max |
| Four seconds without a key | 8.31 (8.23 to 8.34) | - | - | - | 21 → 20 | 0 → 0 | e352852d against 881ac191, 2026-12-29, 2 to 4, M3 Max |
| The same in a detached session | 6.15 (6.06 to 6.32) | - | - | - | 21 → 20 | 0 → 0 | e352852d against 881ac191, 2026-12-29, 3 to 4, M3 Max |
| Quit | 1.19 (1.18 to 1.20) | **0.62 (0.40 to 0.64)** | 44.3 and 44.3 ms | 75.3 and 75.3 ms | 21 → 20 | 0 → 0 | e352852d against 881ac191, 2026-12-29, 3 to 3, M3 Max |

<!-- End of the table -->

**What the table says.** It's from the quiet M3 Max (2026-12-29, from 05:56 to 06:18), with the fourteenth package's program (e352852d, Blood 0.0.25) and Rust red at the pin, 881ac191. **2x isn't reached yet:** the time is 0.97 of Rust red's speed.

**New since the twelfth package: text with characters like `é` is faster, and everything else is the same.** The thirteenth and fourteenth package changed nothing else that these scenarios notice.

| Rust red's cost divided by the port's | Twelfth package (85945c8a) | Now | Now, without the two for `é` |
|---|---|---|---|
| Instructions | 1.35 | **1.44** | 1.56 |
| Processor time | 1.55 | **1.60** | 1.70 |
| Time | 0.95 | **0.97** | 1.00 |
| Time, without starts and quitting | 1.24 | **1.28** | 1.40 |
| Scenarios, and those with a time | 32 and 30 | 32 and 30 | 30 and 28 |

**The fourteenth package against the twelfth,** seven rounds in turns (M3 Max, alone, 2026-12-29). Above 1.00, the fourteenth is better:

| Scenario | Instructions | Time | Spread of the time |
|---|---|---|---|
| `type-accents` | 1.81 | **1.43** | 1.35 to 1.59 |
| `words-accents` | 3.67 | **1.49** | 1.46 to 1.55 |
| `type-text` | 1.01 | 1.03 | 0.96 to 1.18 |
| `type-rust` | 0.99 | 1.02 | 0.84 to 1.08 |
| `detached` | 1.00 | 1.00 | 0.79 to 1.21 |
| `undo` | 1.00 | 0.98 | 0.73 to 1.02 |
| `start-text` | 1.00 | 1.03 | 0.87 to 1.06 |
| `start-again-text` | 1.00 | 1.01 | 0.97 to 1.22 |
| `start-rust` | 1.00 | 1.02 | 0.98 to 1.06 |
| `quit` | 1.00 | 0.91 | 0.75 to 1.02 |

Quitting looked slower here and in the table (68 → 76 ms), so it was measured again by itself: 1.01 in 25 rounds (0.72 to 1.30), 72.7 and 73.2 ms. It waits for the disk, and that varies.

- **Text with many characters outside ASCII is still the slowest thing after the start.** Moving by words in a line of about 29,000 characters with many of them takes 16.2 ms, and 6.9 in Rust red (medians). It was 18.2 with the twelfth package. A letter in a line with one `é` takes 2.9 ms now, and 2.8 in Rust red. It was 4.6. What's left is in `IDEAS.md`.
- **The first key after an everyday start is answered after 107 ms, and after 63 in Rust red** (measured by itself on 2026-12-26, `start-again-key` says 100 and 50). That's what one feels most, and saving is the bigger part of it. Below is where the 44 ms go.
- **Everything else after the start is at least as fast as in Rust red:** 1.40 times over 17 scenarios. The slowest is pasting 1 MB, at 1.05, so the same.
- **The eleven others that are clearly slower by the clock** are the ten starts and quitting, all of them because the port makes sure that work is safe on the disk, or because of the plugins ("Where 2x can't be reached").
- **Clearly better since 9284ad1e,** the table before the twelfth package: starting with 60 MB of text, 260 → 205 ms (0.36 → 0.48), from the smaller recovery copies. Searching in 2 MB needs 3.42 times fewer instructions than Rust red instead of 2.54.
- **Clearly worse since 9284ad1e: pasting 1 MB needs a quarter more instructions,** 394 → 496 million with the twelfth package. That's 0.81 against Rust red, and it was 1.01. The time is the same as before (1.04 → 1.05). It happened in two steps:
  - **About 15% with PR 48** (Flare, switched off in a normal build). **The cause is the compiler, not our code** (looked at on 2026-12-29): `pkg/tty` is the same before (443a92b2) and after (0ab643f3). For each pasted byte, `parse_event` asks `parse_csi` whether the paste is complete. Before, `parse_csi` was built into `parse_event`. Since then it's a function of its own, and its answer of 56 bytes is copied once more for each byte. That's about 61 instructions for a byte, 335 → 398 million for 1 MB (M5 Max, two rounds, from the machine code of both packages). Escape, undo and redo need the same as before. Why the compiler decides differently isn't known. `@inline` doesn't change it ("What was tried"). What would help is in `IDEAS.md`, "Look only for the end of a paste".
  - **+9% with Blood 0.0.25,** see "Blood 0.0.22 and 0.0.25".
- **Memory:** within 4 MB of Rust red nearly everywhere. The start with 60 MB takes more (210 → 271 MB), and so do half pages (32 → 39) and undo (29 → 35) in 2 MB of Rust. Jumping around in 60 MB takes less (459 → 398).
- **The files are a little different from the table of 9284ad1e.** Since the twelfth package's table, the scenarios with Rust files open red's source at the pin, and before that it was an older one (`src/editor.rs` has 53,226 instead of 51,558 lines). Both editors always open the same file. The twelfth package with both versions (instructions, three rounds, M5 Max): the average changes by less than 1%. Of the differences above, that explains none, only that undo went from 1.25 to 1.32.
- **Small files start as fast as before the repair for big ones** (`read-big-files`). The twelfth against the eleventh package, 15 rounds: 0.99 (0.86 to 1.12) for the first start and 1.01 (0.86 to 1.08) for the second. Instructions are at 1.00.
- **Processor time** is 1.60 times less than Rust red's. Three scenarios need clearly more: moving by words with many characters outside ASCII, and the two starts with 60 MB.
- **Kept aside** (`--spare`, three rounds, with 9284ad1e): 1.55 for instructions and 1.18 for the time. Selecting is at 1.32, typing in Lua at 1.02, and repeating a macro at 0.98, which is within what counts as "the same". Only the start with a Lua file is slower (0.70).
- **A detached session** (`tools/time-sessions`): a letter takes 6.1 ms and 5.0 in Rust red (0.82) in the test's text, which has emoji and Chinese characters in every line. In plain ASCII text the port is faster, see "Sessions" below. The wheel is at 1.09 and a whole redraw at 1.10. A paste and coming back are the same in both (1.02 and 1.01).
- **How exact the times are:** the same program twice came out at 0.95 to 1.01. So a time between about 0.9 and 1.1 means "the same". Instructions were at 0.99 to 1.00.
- **What else ran there:** nothing of ours, load 2 to 4, and up to 7 in the first two starts.

**Until the first key is answered,** in a home already in use (M3 Max, alone, 2026-12-26, medians of 24 starts each in turns, 8 with 60 MB, half a second between them). `G`, pressed at the first picture, jumps to a line that nothing else can bring to the screen, so no other picture counts:

| Milliseconds | Small text file, Rust red → port | Without plugins | 60 MB of text |
|---|---|---|---|
| Until the first picture | 58 → 73 | 47 → 50 | 90 → 91 |
| The first snapshot, and opening the journal | 0 → 28 | 0 → 32 | 0 → 175 |
| Answering the key | 5 → 5 | 5 → 3 | 4 → 3 |
| **From the start until the key is answered** | **63 → 107** | **52 → 84** | **94 → 293** |

- **Of the 44 ms with a small file,** 15 come before the first picture (plugins, and the sync of the session's folder), and about 28 from saving after it. Answering the key takes the same time in both.
- **Saving waits for the disk:** seven syncs, 16 of the 28 ms on the main thread and 9 on the writer's. Rust red writes its first snapshot about five seconds later.
- **Taking keys during that time** (question 5 in `QUESTIONS.md`) would bring a small file from about 107 to 79 ms, and 60 MB from about 290 to 100.
- **The later pictures don't hold up the key.** Plugins draw again until about 100 ms after the start, but the key is answered on its own.
- The parts were recorded in starts of their own, so they don't add up exactly. "First key answered" in the next table stops at the last picture after `j`, also if a plugin drew it, and it's from new homes.
- `start-again-key` in `tools/time-red` measures this from now on. It's at 0.48 of Rust red's speed there (0.42 to 0.51), and not at 0.59 as here, because the starts follow each other without a pause.

**Starting, in milliseconds** (the same run as the table): until the first picture, until the last one, and until a `j` pressed at the first picture is answered:

| Start | First picture, Rust red → port | Last picture | First key answered |
|---|---|---|---|
| Without a file | 49 → 80 | 68 → 112 | - |
| Text file | 52 → 71 | 71 → 103 | 55 → 105 |
| Rust file | 54 → 69 | 73 → 100 | - |
| Without a file, for the second time | 49 → 65 | 67 → 99 | - |
| Text file, for the second time | 45 → 70 | 64 → 102 | - |
| 60 MB of text | 77 → 82 | 96 → 206 | 84 → 207 |

**That's the first start in a new home,** because the scoreboard gives each run an empty one. In a home already in use, the difference is smaller (medians of 11 or 12 starts each, 2026-12-26, three editors in turns, load 3 to 5, M3 Max):

| Start, until the first picture | New home, Rust red → port | Home already in use |
|---|---|---|
| Without a file | 54 → 86 | 53 → 70 |
| Text file | 53 → 75 | 54 → 70 |
| Without a file, no plugins | 44 → 64 | 42 → 47 |
| Text file, no plugins | 43 → 52 | 41 → 47 |

`start-again-empty` and `start-again-text` measure that from now on. By the last picture, they're at 0.69 and 0.64 of Rust red's speed, with 1.20 and 1.29 times fewer instructions.

**Sessions** (`tools/time-sessions`, M3 Max, alone, 2026-12-28, 138eaa47 against 881ac191, the middle of four rounds in turns):

| | Rust red | Port | Ratio |
|---|---|---|---|
| A letter | 4.96 ms | 6.05 ms | **0.82** |
| The wheel | 9.26 ms | 8.50 ms | 1.09 |
| A whole redraw | 10.44 ms | 9.53 ms | 1.10 |
| A paste of 1.5 MB | 189 ms | 185 ms | 1.02 |
| Coming back | 67.6 ms | 66.7 ms | 1.01 |

- **A letter is only slower in text with characters outside ASCII.** `time-sessions` has emoji and Chinese characters in every line. Each window with each owner shows that the window and the socket cost the same in both editors, and that all of the difference is in the owner. The owner alone, without a window (middle of three rounds, M3 Max, alone, the same day):

  | A letter | Rust red | Port | Ratio |
  |---|---|---|---|
  | Lines with emoji and Chinese characters | 4.55 ms | 5.60 ms | **0.81** |
  | The same without suggestions | 4.75 ms | 5.31 ms | **0.89** |
  | Plain ASCII | 3.90 ms | 3.34 ms | 1.17 |
  | The same without suggestions | 4.11 ms | 3.15 ms | 1.30 |

  It's not only detached sessions: in a normal window, a single `é` in each line already takes the port from 9.0 to 16.4 million instructions for a letter, and Rust red from 10.3 to 11.3. In a line of about 29,000 characters with many of them, moving by words takes about 40 ms for a key, and 2.5 in Rust red. **Since 2026-12-28 the board has two scenarios with such text.** Before, it didn't show there.

  Counting in groups helps here (`count-in-groups`, "What was tried"). These tables are from before it. `count-to-cursor` and `walk-pieces-once` came after it. One more idea is in `IDEAS.md`: "Send a detached session's answer before the background work".
- **Only compare numbers of the same run.** On 2026-12-26 a letter was at 4.5 → 5.4 ms, and within an hour the redraw went from 15.0 → 15.4 to 9.6 → 9.0.
- **Rust red looks for updates** a second after a start, once a day in each home, also in a detached session. The port doesn't. Until e4d543e3 (2026-12-27), `time-sessions`, `time-letters` and `time-plugins` left that on. With it on and off in turn, only the whole redraw differs: Rust red takes 9.48 ms with it (8.59 to 9.74) and 10.44 without (10.08 to 10.59). Why it's faster with it wasn't looked into. So the ratio there was 0.99 with it, and is 1.10 without.
- **The board isn't affected,** because `tools/time-red` has had updates off from the start. Neither are the terminals, which it measures too.
- **Nothing else was seen running in only one of the two.** In the first four seconds after a start, the list of processes showed no other program, apart from the owner of a detached session. Something very short could be missing there. Switching the release notes off as well makes no difference.

## Terminals inside of red

The port gets its terminals after the beta. **A trial program of the port already keeps up with Rust red, or is faster** (`terminals-trial`, 7c85ba58, against 881ac191 with terminals, M3 Max, alone, 2026-12-26, load 2 to 3). The ratios come from five rounds in turns, and above 1.00 the port is better. The other numbers are medians of five more runs of each editor:

| Scenario | Time | Instructions | Processor time | Time, Rust red → port | Pictures | Most memory, MB |
|---|---|---|---|---|---|---|
| Open a terminal with a short command | 1.97 (1.79 to 2.26) | 2.51 | 1.52 | 37 → 16 ms | 29 → 2 | 18 → 19 |
| Print 20 MB | 59 (58 to 65) | 2.13 | 8.44 | 11.0 → 0.2 s | 532 → 12 | 32 → 29 |
| Type beside a program that prints | 0.97 (0.91 to 1.11) | **0.80** | **0.94** | 2.6 → 2.9 ms | 211 → 292 | 32 → 33 |
| Scroll with `j` beside it | 0.97 (0.95 to 1.01) | **0.67** | **0.86** | 4.3 → 4.2 ms | 229 → 306 | 31 → 31 |
| Four seconds without a key beside 10,000 lines | - | **0.61** | **0.71** | - | 0 → 1 | 32 → 31 |

- **Printing isn't the same work:** the port draws only 12 pictures on the way, and Rust red 532. Nobody can read along at that speed. Nothing gets lost: Port terminals printed 200,000 numbered lines in both editors, saved the history, and all of them were there, whole and in order. Rust red is slow there because it takes in at most 16 KB per round, see "Ideas that would also help Rust red".
- **Typing and scrolling need more instructions because the port draws about 35% more pictures.** It keeps the 15 ms between two pictures exactly, and Rust red draws a little later. A picture for a key also takes along what the program has printed since, where Rust red draws only the letter. So the port shows newer output. A normal picture has the same size in both, about 1,510 bytes.
- **Idling:** an open terminal doesn't wake the port more often, 338 times in four seconds with and without one. Rust red does much less while the keyboard is in the terminal, and only then does the port need more: 43 → 59 ms of processor time with 10,000 lines. With the keyboard in the text it's 211 → 64.

`tools/time-red --terminals RUST PORT` plays the five scenarios. Both programs need a build with terminals: for Rust red, `cargo build --release --features terminal` at the pin. The normal board stays without them.

- **How the time is measured there:** a program that keeps printing has no last picture. So each key brings something to the screen that nothing else can show, a letter that's typed or a new line's first letter, and the clock stops at the end of the first picture with it.
- **The program** (`tools/time_red/printer.py`) prints 3,000 colored lines a second. That's less than half of what Rust red can take in, so both editors get the same amount in the same four seconds.
- **It works:** the same program twice came out at 0.98 to 1.03 in time. With a millisecond of work added to each write, typing fell to 0.71, scrolling to 0.82 and opening to 0.89. Printing only fell to 0.96, because it's mostly waiting. Its instructions fell to 0.62.

## Blood 0.0.22 and 0.0.25

The port moved to Blood 0.0.25 on 2026-12-28 (PR 52). **Nothing got slower by more than the spread.** The price is 50 MB more memory with a file of 60 MB, and more instructions in two places that don't show in the time.

The tenth package (0.0.22) against 7cea2354 (0.0.25), both with `--lto thin`, in turns, on the M3 Max with nothing else running, load 2 to 4, 2026-12-28. Above 1.00, 0.0.25 is better. These are the ones that people feel most, and those with a difference:

| Scenario | Instructions | Time | Most memory, MB | Rounds |
|---|---|---|---|---|
| Start with a text file | 1.00 (1.00 to 1.00) | 1.02 (0.95 to 1.07) | 18 → 17 | 5 |
| Start for the second time with a text file | 1.00 (1.00 to 1.01) | 0.98 (0.87 to 1.03) | 18 → 18 | 5 |
| Start with a Rust file | 1.00 (1.00 to 1.01) | 1.01 (0.92 to 1.11) | 19 → 19 | 5 |
| Start with 60 MB of text | **0.97 (0.96 to 0.97)** | 1.00 (0.98 to 1.01) | **271 → 321** | 5 |
| Quit | 1.00 (1.00 to 1.03) | 1.00 (0.96 to 1.10) | 20 → 19 | 5 |
| Type in a text file | 1.00 (0.99 to 1.00) | 1.00 (0.90 to 1.10) | 19 → 18 | 9 |
| Type in a Rust file | 0.99 (0.84 to 1.16) | 1.01 (0.93 to 1.22) | 25 → 25 | 9 |
| Type whole blocks in a Rust file | 0.96 (0.91 to 1.01) | 0.98 (0.94 to 1.10) | 27 → 26 | 9 |
| Type in a Markdown file | 1.03 (1.03 to 1.03) | 1.01 (1.00 to 1.07) | 39 → 38 | 9 |
| Move and type in long wrapped lines | 1.00 (0.99 to 1.01) | 1.02 (0.85 to 1.17) | 21 → 21 | 9 |
| Paste 1 MB, undo and redo it | **0.91 (0.91 to 0.91)** | 0.99 (0.91 to 1.02) | 33 → 33 | 9 |
| Scroll a Rust file with j | 1.00 (0.99 to 1.00) | 0.98 (0.84 to 1.05) | 22 → 22 | 12 |
| Half pages through 2 MB of Rust | 1.00 (0.99 to 1.00) | 1.00 (0.96 to 1.09) | 37 → 39 | 12 |
| Search in 2 MB of Rust | 1.00 (0.99 to 1.00) | 1.01 (0.97 to 1.08) | 33 → 34 | 5 |
| Jump around in 60 MB of text | 1.00 (0.99 to 1.01) | 1.01 (0.90 to 1.14) | **397 → 448** | 5 |
| Save the session twice with 60 MB of text | 0.99 (0.99 to 1.00) | 1.00 (0.86 to 1.03) | **769 → 819** | 5 |

- **The other scenarios of the board,** without the second start with 60 MB, are between 0.98 and 1.04 in time, with 1.00 inside the spread, and at 0.99 to 1.00 in instructions. The most memory is within 2 MB.
- **50 MB more with 60 MB of text,** the same in both starts: the buffer for reading a file starts at 16 MB and grows. Since 0.0.25, what it grew out of still counts as red's memory, 16 and 32 MB. It stays in use, and saving the session adds nothing to it. `BUGS.md` has a small program for it. Files up to 16 MB aren't affected. **Repaired:** files up to 256 MB now get all their room from the start, and with 60 MB the memory is at 271, 397 and 769 MB again (`tasks/read-big-files.md`).
- **Pasting 1 MB needs 9% more instructions,** all of them where the terminal's input is read. For each pasted byte, `pkg/tty` compares with the two marks around a paste. 0.0.22 built `std.bytes.starts_with` and `ends_with` into that loop, and 0.0.25 calls them. A small program with only this parser needs 267 instead of 221 million instructions for 1 MB, so 46 million more, and red needs 45 million more. The time is the same, about 18 ms (M5 Max in use). An idea that avoids most of this work is in `IDEAS.md`, "Look only for the end of a paste".
- **Indenting in Rust** (five rounds, scenarios of this comparison only): 50 lines again at 1.00 for instructions and 0.98 (0.88 to 1.07) for the time, typing nested blocks at 0.99 and 1.02 (0.96 to 1.03).
- **Moving by words in a very long line** with plain text, one accent every 14 words or many other characters: 0.99, 1.00 and 1.00 for instructions, and 0.99 to 1.00 for the time.
- **Typing in a Rust file varies a lot between runs,** by up to 16% in instructions, with either version. Five rounds gave 0.93 once and 0.98 once, nine gave 0.99. So a single comparison with five rounds says little there.

**Detached sessions** (`tools/time-sessions`, medians of 14 rounds in turns, in milliseconds):

| | 0.0.22 | 0.0.25 |
|---|---|---|
| A letter | 6.1 | 6.1 |
| The wheel | 8.3 | 8.5 |
| A whole redraw | 9.4 | 9.4 |
| A paste of 1.5 MB | 185.7 | 185.2 |
| Coming back | 66.2 | 66.2 |

**A detached session that nobody uses** takes 2.79 ms of processor time a second (2.73 to 2.86), and 2.85 with 0.0.22 (2.83 to 2.87). It wakes up 17.8 and 18.7 times a second. That's from the system's exact counters, three times 100 seconds for each version in turns. `tools/check-sessions` had shown 4, 6 and 8 ms, but it only counts in steps of 2.

## What was tried

| Step | Expected | Measured | Kept |
|---|---|---|---|
| **Text buffer: count characters and line breaks 64 bytes at a time**, not 16 | 5 to 10% while typing, 12% of it was this loop | Instructions: typing 1.10 and 1.14, half pages 1.36, scrolling 1.08 to 1.10, everything else up to 1.04 | yes |
| **Check each snapshot once.** The writer decoded the two files on disk four times for each snapshot. It now remembers what it has checked, by the file's stamp and SHA-256 | Three of four decodes less, for big files | Saving twice with 60 MB: 15.9 → 10.4 billion instructions, Rust red 3.1 | yes |
| **Check a lock by its directory entry** instead of opening the file, twice for each action in the journal | 6% while typing | 4% while typing, 1% for undo, six runs each | yes |
| **Detached: find a message's fields in one pass** instead of one for each field | 60% of the client's time | 1.13 for moving in a detached session, as the session itself does most of the work | yes |
| **Read plugin records in place.** Blood copied all 4,680 bytes to look into an `Option`, about 5 times for each record and loop | Most of the 12% that copying took while typing | Typing 1.29 and 1.19, scrolling 1.15, start with a Rust file 1.07. Part of it may be the plugin work that it builds on | yes |
| **Read and write a snapshot's texts in one pass.** Blood's JSON code goes over each text three times | Trial with 60 MB: writing 520 → 165 million instructions, reading 750 → 420 | Saving twice with 60 MB: 10.4 → 4.6 billion instructions, together with opening the journal without reading the snapshot again. Start with 60 MB: 2.4 → 2.0 | yes |
| **Check the last snapshots without building their texts.** Skipping a JSON text checks it as strictly as reading it: no difference in 400,000 random texts | A quarter of the work when saving 60 MB | Saving twice: 4.5 → 3.35 billion, Rust red 3.9. Start with 60 MB: 2.15 → 1.6, Rust red 0.83 | yes |
| **Look up one line per screen row** instead of two, and check the session's folder with one lookup instead of opening each folder on its path | 5 to 7% while typing | Typing 1.28 in text and 1.11 in Rust, scrolling 1.04, quitting 1.40, five runs each | yes |
| **Markdown: move the rows of unchanged tables over** instead of laying out every table after each key | 1.5 or better, as that was 41% of a key | Typing in Markdown 1.74, and 1.94 against Rust red. Everything else the same | yes |
| **Quitting: save the preferences once** instead of twice | 8 ms less waiting for the disk | The first try still saved twice by mistake. Corrected: 8 syncs instead of 10. The time isn't known yet: the same build took 55 and 94 ms on a busy Mac | yes, for the syncs |
| **Repairs after the review by Ada and Port core.** Before a snapshot replaces the last one, red compares its SHA-256, and not only the file's stamp | Costs a hash of the whole file for each snapshot | Saving twice with 60 MB: 1.17 → 0.98 against Rust red, so it's just below 1 now. Without this, damaged bytes could have replaced the last good snapshot | yes, for safety |
| **Snapshots with less memory.** Equal texts are encoded and kept once, the file is written in pieces, the texts go once they're written, and the finished file is compared in windows of 1 MB instead of being read as a whole | 260 MB at the start with 60 MB, from adding up what's held | 518 → 271 MB. Start with 60 MB: 1,670 → 1,210 million instructions, Rust red 840. No scenario needs more instructions than before | yes |
| **Write the last snapshot once** while quitting. Some plugins store a value just before red ends. The last snapshot now waits until it's saved, for 100 ms at most, so it needn't be written again. After a signal it doesn't wait | Back to about the cost before the merge, 1.01 | Quitting: 57 → 43 million instructions, Rust red 42, medians of five runs each. That's 0.98, so still just below 1. The time isn't measured yet | yes |
| **Plugin records in place, together with everything else so far** (78236c4c, five runs each) | Typing above 1 | Against Rust red: typing 1.23 in text, 1.11 in Rust and 1.94 in Markdown, scrolling 1.69 in Rust and 1.84 in Markdown, starting 1.16 and 1.19, quitting 1.05 | yes |
| **Typing: don't parse for a word that can't close a block.** For each letter of a line's first word, red parses the text and asks whether the word ends a block. In the bundled languages only fixed words and brackets do, so `let` needs no parsing in Rust. Languages from packages go the full way | 10 to 13% for typing in Rust, as the parsing took 13% there | **Typing a line in Rust takes 23% fewer instructions, together with the next step** (1,256 → 965 million, five pairs; this step alone 10%). Typing whole blocks, where the code is broken at each Enter, takes 7% fewer (3,020 → 2,805). Without the catching up it would be 32%, but then some indentations change. Text and Markdown stay the same. Broken code needs care, because there the parser's result depends on the trees before. So red remembers at which eight places at most it skipped a parse, and catches up on them if the next tree has an error. All of that shares the one time limit of the question, and if it isn't enough, the newest tree counts. That needs no copy of the text while typing, and one during the catching up. With that, all of about 26,000 answers are the same as with a parse for each word, in 14 languages and with the editor's own steps. | yes |
| **The margin check only looks at the whole window near its edges** (ec630a89). After each key, red asks up to three times whether the cursor keeps its distance to the window's edges. A row with the whole margin above and below answers that alone | About 4% for typing in text, as the check took 6% and two thirds of it go | **Typing in text takes 6% fewer instructions** (674 → 633 million, 6 to 16% in five pairs), in Rust 4 to 6%, and in long wrapped lines about 2%. The same answers as before for 22 cursor positions in each of 1,584 windows, with and without comments | yes |
| **All of this together** (a203ba03, five runs each) | | **Instructions**, Rust red's divided by the port's: typing 1.31 in text, 1.44 in a line of Rust and 1.25 in whole blocks. Measured before with ec630a89: 1.94 in Markdown, 1.63 in long wrapped lines, 1.20 for starting with a Rust file. **Processor time**, on a busy Mac: 1.14 in text, 1.23 and 1.21 in Rust. So typing isn't 1.44 times as fast, it takes 1.44 times fewer instructions | |
| **The theme for plugins** goes through JSON each time a plugin asks for the editor's state | Little: 1% of typing in text | Not built | no |
| **Color only what an edit changed** | At most 14% of a key in Rust | Not built. A color can depend on neighbors outside the changed part, so it could differ from Rust red | no |
| **A faster hash than SHA-256** to recognize a snapshot that was copied | 30 ms less for each 60 MB | Trial: 43 → 13 ms, but only 4% fewer instructions, and all of it in the background. Not worth a weaker check | no |
| **Suggestions: look at plain ASCII byte by byte** (2a24b4a2), instead of decoding each character | Most of the search, which I took for 20 million instructions at each new word | Instructions: typing text 1.10, wrapped lines 1.14. Time 1.02 and 1.05. Less than expected | yes |
| **Suggestions: the typed letter is drawn first,** then comes the search, as in Rust red (4934aaea, 700ca4cc) | The first letter of a word after 2 ms instead of 8 to 11 | Time: typing text 1.06, wrapped lines 1.30. Instructions 0.97 and 0.99, because there's one picture more | yes |
| **Suggestions: look at a word's first letter before cutting it out of the text** (`speed-words-2`, 9bba7f91) | Most of what the search still costs | Instructions 1.03 and 1.05, time 1.05 and 1.00. The profile shows why: the loop looks at one byte after the other, and that's still 60% of the work for a letter that starts a search | not by itself, but it led to the block search below |
| **Plugins: hand over their 160 editor calls at once** when they load, instead of one by one (`speed-plugins`, fdc7051b) | 3 ms per start: in a timing test, these calls took 4.2 of the 31 ms that a first round of loading takes | Instructions 1.00, time 0.97 to 1.01 in four kinds of start, five rounds each. Building the list costs as much as the calls it saves | no |
| **Suggestions: look for the beginnings of words 64 bytes at a time** (3352b2a3), and read only the words that begin with the right letter | Clearly faster typing in text, because the search was about 60% of the work at the letters that start one | Five rounds against the same code without it: typing text 1.39 in instructions and 1.19 in time, wrapped lines 1.75 and 1.24, Rust 1.13 and 1.11, whole blocks 1.07 and 1.04, Markdown 1.02 and 1.00. **Against Rust red: typing text 1.17 in time, wrapped lines 1.38.** Before that they were at 0.94 and 1.07 | yes |
| **Selecting: work out readable colors once per run of equal cells** (dbdc0ee5, `speed-select`). For each selected cell, red looks for a text color that stays readable on the selection's background, in up to 32 steps. With several lines selected that was 76% of a key | Less than half the processor time for `j` and `k` with a selection | Seven rounds against the same code without it: 1.60 in instructions and 1.44 in time. Against Rust red, 0.92 → **1.34** in time and 1.41 → 2.23 in instructions. `j` and `k` with lines selected went from 1.38 to 0.88 ms of processor time, so 36% less and not half. Five other scenarios stayed the same (0.99 to 1.09) | yes |
| **Count characters outside ASCII in groups** (99988d17, `count-in-groups`). To find a place in the text, red counts characters. A group of 64 or 16 bytes with an `é` or an emoji in it was counted one character at a time | Typing with such characters clearly faster, plain text the same | Nine rounds against the same code without it, M3 Max, alone. **Instructions and time:** typing with one `é` in each line 1.41 and 1.22, with many such characters 1.53 and 1.67, moving by words in a line of about 29,000 characters 6.18 and 2.62. **Plain text:** typing 1.01 and 1.00, moving by words 1.01 and 1.01, in a very long line 1.00 and 0.99. Scrolling, searching, undo and starting with a text file: 1.00 and 0.98 to 1.05. **Against Rust red** (time): `type-accents` 0.68 → **0.91**, `words-accents` 0.28 → **0.39**. A first version needed 0.6% more instructions for typing plain text. Counting the last few bytes in one group as well turned that into 0.8% less. The final version (39c787e1) is measured below | yes, Ada and Port core have read it |
| **`@inline` for the check for a paste's end** (774daf36, `inline-paste-check`). Since PR 48 the compiler makes a function of its own of `parse_csi`, which runs for every byte of a paste ("What the table says") | About 61 instructions less for each byte, so about 60 million of 495 for 1 MB | Nine rounds against the fourteenth package, M3 Max, alone: pasting 1 MB 1.00 in instructions and 1.00 in time, half a megabyte 1.00 and 0.97. Typing and starting 0.95 to 1.01 in time. **The compiler didn't follow the hint:** both programs have the same machine code, instruction by instruction (compared without the numbers in them, such as addresses). `@inline` only becomes LLVM's `inlinehint`, not `alwaysinline`, so LLVM still weighs whether it's worth it | no, it brings nothing |
| **Count a line only up to the cursor** (f23c2da7, `count-to-cursor`). After each key, red counted all characters of the cursor's line, only to see whether the cursor is behind its end | About a quarter of the work while moving by words near the beginning of a very long line with many characters outside ASCII | Nine rounds against the eighteenth package (9152f89e), M3 Max, alone. **Moving by words there: 3.63 in instructions and 3.40 in time** (3.34 to 3.52). Against Rust red 0.38 → **1.37** (1.34 to 1.61). **At the end of such a line:** 1.00 and 1.00 (0.98 to 1.09), because there it still counts nearly all of it. **Plain text, within the spread:** typing 1.01 and 1.02, Rust 1.01 and 0.99, scrolling 1.00 and 0.99, long wrapped lines 1.01 and 1.03 | yes |
| **Letters: answer for the common ones without the table** (91ed5407, `count-to-cursor`). The search for suggestions asks for each character outside ASCII whether it belongs to a word | Up to 40% less work while typing. **That number came from a text with 漢字 and 👋 after every third word,** and this page and `IDEAS.md` wrongly said that it was one with a single `é` in each line | **Many Chinese characters and emoji:** 1.26 in instructions, and 1.13 (1.04 to 1.22) and 1.09 (0.99 to 1.19) in time, two runs with nine rounds each (`spare-type-signs`). The suggestions appear after 26 to 28 ms instead of 32 to 34. Against Rust red it's still 0.82 (0.68 to 0.89) in time and 0.53 in instructions. **One `é` in each line:** 1.01 and 1.00 (0.81 to 1.06), so nothing gained | yes |
| **Go through a line's pieces only once while counting** (b77d10f1, `walk-pieces-once`). A long text is kept in many small pieces. The port looked for the right piece again for each run of ASCII and for each other character, and Rust red doesn't | More than half of the counting in very long lines with many characters outside ASCII | Nine rounds against the same code without it, M3 Max, alone. **Moving by words in such a line: 3.79 in instructions and 1.69 in time** (1.55 to 2.60). Against Rust red 1.37 → **2.20** (2.07 to 2.89). **At the end of the line:** 5.50 and 2.58 (2.52 to 2.93). Against Rust red 0.89 in instructions and **0.93** in time (0.87 to 1.17), before that 0.17 and 0.49. The old time was too good, because it left out a late picture ("How it's measured"). **Everything else, within the spread:** 1.00 in instructions and 0.94 to 1.05 in time for typing text, Rust, one `é` in each line and many such characters, for scrolling and for wrapped lines | yes |
| **Two windows on the same text: a second round of colors only after scrolling** (f5d4a6f4). Since Helix mode, red works out the colors of both windows twice after each letter, because Rust red draws twice there | Typing there as fast as before Helix mode, which made it 0.78 in time (0.71 to 1.09) and 0.70 in instructions | Typing 1.20 in time (0.73 to 1.28). **But the colors were wrong:** of 600 random runs with a split, 28 more than before differed from Rust red, all in colors. The second round is needed: Rust red remembers one parsed section for each file, so the windows push each other's out, and the second time each gets a whole screen of context | no |
| **Two windows on the same text: the first round only notes what it would parse** (e1754657, `walk-pieces-once`). Its colors were thrown away, and only the section it parsed last matters for the second round | The same colors for one round of parsing instead of two | Nine rounds, M3 Max, alone. **Typing in one of two windows: 1.28 in instructions and 1.27 in time** (0.96 to 1.43). Against the package before Helix mode 0.96 and 0.96 (0.91 to 1.55). Typing and scrolling with 2 MB 1.04, only scrolling 1.04, both within the spread. **1,200 random runs with a split** gave exactly the same as with two whole rounds | yes, Port core has read it |

**Counting in groups makes 1 to 3 bytes of plain text slower, and that stays.** Processor cycles for one call of `scan` with 39c787e1, a program that does nothing else, 60 million calls, median of five (M5 Max):

| Plain text | Old | New |
|---|---|---|
| 1 byte | 4 | 15 |
| 2 bytes | 9 | 15 |
| 3 bytes | 13 | 14 |
| 4 bytes | 17 | 15 |
| 8 bytes | 34 | 15 |
| 15 bytes | 61 | 15 |
| 17 bytes, so a group of 16 and 1 | 10 | 21 |
| 65 bytes, so a group of 64 and 1 | 10 | 22 |
| 79 bytes, so a group of 64 and 15 | 71 | 22 |
| A text that is only 1 byte long | 3.5 | 6.3 |
| A text that is only 15 bytes long | 57 | 67 |

- **Why:** the last bytes are now counted together, which costs the same for 1 byte as for 15. Before, each byte was counted by itself. Texts under 16 bytes still are, and take 3 to 10 cycles more than before.
- **Why it stays:** at worst it's about 11 cycles more, a few billionths of a second for a call. From 4 bytes on it's faster, up to four times. A special way for so few bytes would be one more place for a mistake. In red itself, plain text isn't slower, as the next table shows.

**Plain text with the final version** (39c787e1), which also stops when the end lies behind the text. Compared with the twelfth package's program (85945c8a), M3 Max, alone, 2026-12-28 and 29. Above 1.00, the new one is better:

| Scenario | Rounds | Instructions | Time | Spread of the time |
|---|---|---|---|---|
| `type-none` | 21 | 1.01 | 1.00 | 0.90 to 1.19 |
| `type-rust` | 9 | 1.01 | 1.02 | 0.83 to 1.10 |
| `move-none` | 21 | 1.02 | 0.98 | 0.83 to 1.21 |
| `words-ascii` | 9 | 1.01 | 1.05 | 0.99 to 1.35 |
| `scroll-rust` | 9 | 1.01 | 1.01 | 0.94 to 1.13 |
| `pages` | 9 | 1.02 | 1.02 | 0.85 to 1.04 |
| `search-rust` | 9 | 1.01 | 1.01 | 0.85 to 1.35 |
| `search-big` | 9 | 1.01 | 1.02 | 0.85 to 1.40 |
| `undo` | 9 | 1.00 | 1.02 | 1.00 to 1.15 |
| `start-text` | 9 | 1.00 | 1.01 | 0.94 to 1.15 |
| `start-again-text` | 9 | 1.00 | 1.00 | 0.95 to 1.14 |
| `start-rust` | 9 | 1.00 | 1.03 | 0.92 to 1.19 |
| `start-big` | 9 | 1.00 | 1.01 | 0.98 to 1.06 |

Nothing is slower by more than the spread, and nothing needs more instructions. `move-none` is the only one below 1.00: 0.95 in a first run of nine rounds on a busy Mac, and 0.98 in 21 rounds on a quiet one. That's 0.03 ms for a key, with 2% fewer instructions. For comparison, typing with one `é` in each line (`type-one`) is at 1.41 in instructions and 1.22 in time.

## The three slowest scenarios, step by step

Measured on 2026-12-29 with the fourteenth package (e352852d) against Rust red (881ac191), on the M3 Max, alone. The steps come from a log of what each editor asks from macOS, in 10 rounds with 60 MB and 16 for quitting. The shares of the work come from `sample`. Both slow the editors down a little, so the totals are higher than in the table. Nothing is built from this yet. The ideas are in `IDEAS.md`, with what they'd touch.

**Start with 60 MB of text** (0.48 in time, 0.73 in instructions). **Loading the text isn't the problem.** Reading it, checking it and building the rope takes the port about 10 ms, and Rust red about 15. Up to the first picture, a file of 61 instead of 1 MB costs the port 154 million more instructions, and Rust red 457 million (M5 Max, three rounds, as are the nine seconds below). Everything that the port does more comes after the first picture, and none of it is needed for that picture:

| After the first picture (at 92 ms, Rust red 78) | Time |
|---|---|
| Bring the text into the snapshot's format | 17 ms |
| Write the recovery copy, and wait until the disk has it and its folder | 28 ms |
| Read the copy back and check it: SHA-256 is 20 ms, checking the text 12 ms | 43 ms |
| Open the journal: five syncs, one after the other | 21 ms |

- **The rest of the 128 ms** is handing the text over, starting threads and drawing.
- **The scenario compares different work.** It ends before Rust red writes its first copy, which comes about five seconds later. After nine seconds, Rust red has needed 2,390 million instructions and 456 MB of memory, and the port 1,111 million and 273 MB.
- **What could go:** the SHA-256 and the check of the text could run while red waits for the disk anyway. That's up to 28 ms, estimated.

**Move by words in a very long line** with é, 漢 and 👋 (0.38 in time, 0.22 in instructions). After each key, `clamp_cursor_to_line` counts all of the line's 29,000 characters, only to see whether the cursor is behind the end. That's 498 of 648 ms of work, and 134 of 283 in Rust red. **Since `count-to-cursor` it only counts up to the cursor,** and is 1.37 times as fast as Rust red here ("What was tried"). **Since `walk-pieces-once` it also goes through the line's pieces only once,** and is 2.20 times as fast. At the end of such a line, where nearly all of it has to be counted, it's about as fast as Rust red: 0.93 in time (0.87 to 1.17), 0.89 in instructions.

**Quit** (0.62 in time, 1.19 in instructions). It's still the waiting for the disk. The port does less work than Rust red, but syncs 10 times for 47 ms, one after the other. Rust red syncs three times for 16 ms:

| Step, from pressing the key | Port | Syncs | Rust red |
|---|---|---|---|
| Save the preferences | 3 to 17 ms | 2 | 7 to 15 ms, 1 sync |
| Save them again, with what the plugins store at the end | 17 to 29 ms | 2 | - |
| Sync the journal | 29 to 34 ms | 1 | - |
| The last snapshot: a copy of the one before, the new one, and their folder twice | 34 to 59 ms | 4 | 17 to 32 ms, 2 syncs |
| End the plugins and threads | 59 to 68 ms | 0 | 32 to 46 ms, also the end of the program |
| Sync the journal once more | 68 to 72 ms | 1 | - |
| End the program | 72 to 79 ms | 0 | see above |

- **Two saves at the same time are nearly as fast as one** on this disk: 6.7 ms, and 11.2 one after the other (4 KB each, medians of 60 rounds, outside of red). With 120 KB it's 6.6 and 11.8. So overlapping some of the steps would save time without leaving out a sync, about 9 ms by estimate.
- **Even then it stays slower than Rust red,** as long as every sync stays.

## Where 2x can't be reached

- **Starting.** The port is slower by the clock (0.47 to 0.84, without the two starts with 60 MB), though it needs fewer instructions (1.07 to 1.31) and less processor time. **Where an everyday start goes,** with a text file and in a home already in use (M3 Max, alone, 2026-12-26, medians of 16 starts each in turns, port a7af376d):

  | Until the first picture | Rust red | Port | Difference |
  |---|---|---|---|
  | With plugins | 30.9 ms | 42.1 ms | 11.2 |
  | Without plugins | 22.3 ms | 25.5 ms | 3.2 |

  | Part of the 11.2 ms | Difference | Does Rust red do it? |
  |---|---|---|
  | Loading the 13 plugins | +8.0 | Yes, but it prepares them on several threads (7 ms in all, 5 of them waiting for those threads). The port does it one after the other on the main thread, in 15 ms |
  | The new session's folder: create it, and wait until the disk has it | +4.5 | No, nothing of the kind before the first picture |
  | Everything else, such as settings, opening the file, the terminal and drawing | -1.3 | Yes, the port is a little faster there |

  - **The 15 ms for the plugins,** from a profile of ten starts: 9.4 are Lua reading source code (`luaY_parser`), nearly 3 of them for the same SDK, 13 times over. 1.2 are running Lua code, and the rest is setting up the interpreters and registering what the plugins offer. An interpreter belongs to the thread that opened it (`pkg/lua`), so whole interpreters can't be prepared on other threads.
  - **The session's folder** is made and locked before red shows anything (`claim_session`, `pin_session_directory`), so that a crash can't lose it. Each start has a new one, so this isn't only the first start's problem, as this page said before. In a new home there are more folders to sync, up to 16 ms. That's crash safety, and it stays unless the user decides otherwise.
  - **After the first picture,** about 20 ms go into the first snapshot, before red takes a key: 8 waiting for the writer's thread, and 12 opening the journal, 10 of them for four syncs. Rust red writes its first snapshot about five seconds later. See the next point.
  - **Earlier runs said 14 to 17 ms** instead of 11. There, each start came after a pause of half a second, and then everything takes longer in both editors (54 and 70 ms).
  - **What was measured how:** the first table without any tool. The parts come from a log of what each editor asks from macOS, and from `sample`. Both slow a start down, so only the parts' sizes count, and they add up to the first table.

  With the old pin the port was ahead, only because Rust red waited 60 ms for the terminal. macOS alone takes 42 million instructions before the port does anything, and 59 for Rust red (measured with `--version`). An empty start takes 278 against 331 in all.
- **Starting with 60 MB of text.** The port writes its first snapshot right after the first picture, because the crash journal builds on it, and Rust red writes its first one about five seconds later. **Until that snapshot is on the disk, the port takes no key.** The text is there sooner than in Rust red (51 against 104 ms), but a `j` pressed at that moment is answered after 126 ms, and after 7 in Rust red. So with 60 MB one can work after about 177 ms, and after 111 in Rust red. On the M3 Max it was 258 and 85, and since the smaller recovery copies it's 207 and 84. Where that time goes now is above, in "The three slowest scenarios, step by step". With a small file it's 63 against 84 ms, though the `j` itself takes 29 against 5 (M5 Max, seven starts each, 2026-12-25). This page said before that nobody waits for this snapshot, which was wrong. The two scenarios that move at once show it now. A way out is in `IDEAS.md`. It touches crash safety, so it isn't built.
- **Quitting.** The terminal is free again after about 0.5 ms, but the shell's prompt only comes once red has ended. That takes 75 ms on the M3 Max, and 44 in Rust red. Most of it is waiting for the disk, see the steps above. This page said before that Rust red doesn't sync the preferences. That was wrong: the pinned version does it once. After a longer session, freeing memory that macOS would take back anyway can add up to 18 ms (M5 Max, 2026-12-25), for the index of `:explore` and the syntax trees. Blood has no way to skip that. The syncs are what crash safety costs, and they stay.

- **With the smaller recovery copies** (improvement 35, tenth package), a 61 MB file on the M3 Max, 2026-12-28:

  | | Ninth package | Tenth | Rust red |
  |---|---|---|---|
  | Recovery copies on the disk | 248 MB | 124 MB | 248 MB |
  | Written for each copy | 248 MB | 124 MB | 124 MB |
  | Start until the first key is answered | 267 ms | 227 ms | 91 ms |
  | First picture until that key | 192 ms | 137 ms | 3 ms |
  | Most memory | 579 MB | 273 MB | 210 MB |

  A 0.3 MB file takes 106 ms until the first key in the ninth, 109 in the tenth and 60 in Rust red.

  **Beside 20 old, saved sessions,** the ninth package needs a lot more for a moment, because it keeps their texts while it cleans up. The tenth needs at most 192 MB in both measurements. For the ninth there are two measurements:
  - 3,484 MB, with sessions whose newest snapshot has 91 MB (`tasks/smaller-snapshots.md`)
  - 2.1 GB, with 92 MB each, measured with `tools/time-unsaved NINTH 138eaa47 --mb 90 --rounds 2`. `:q` right after the start took 1.1 to 1.9 seconds there, and about 0.1 with the tenth
  - Both on the user's Mac (M5 Max) in use, on 2026-12-28. Why the two peaks differ isn't known. Probably macOS counts freed memory differently from run to run

## Where the memory goes

The highest amount in each scenario, in MB, medians of three runs each on 2026-12-25. "Before" is 7d558e5d on `speed`, "now" is 3a842ee6 on `speed-memory`. The other ten scenarios that were measured are within 3 MB of Rust red:

| Scenario | Rust red | Before | Now |
|---|---|---|---|
| Start with 60 MB of text | 210 | 518 | 272 |
| Jump around in 60 MB of text | 459 | 889 | 459 |
| Save the session twice with 60 MB of text | 768 | 1,013 | 707 |
| Half pages through 2 MB of Rust | 30 | 73 | 46 |
| Search in 2 MB of Rust | 42 | 70 | 42 |
| Delete, undo and redo in 2 MB of Rust | 26 | 45 | 32 |

- **Still more than Rust red,** on the M3 Max on 2026-12-28, by more than 4 MB: the start with 60 MB (210 → 272), half pages (32 → 39) and undo (29 → 35) in 2 MB of Rust. Search and long wrapped lines aren't among them any more (36 → 35 and 21 → 22). In an earlier measurement with two runs, Rust red took 41 to 64 MB for half pages, so that one varies.
- **What the last repairs cost:** saving the session twice took 647 MB before them (e8d461fc).
- **Saving twice with 60 MB** took more processor time than in Rust red here (898 against 611 ms, busy M5 Max). On the quiet M3 Max it's about the same: 806 against 830 ms.
- **What it was:** besides the text and its saved state, the port held both again for the snapshot, their finished JSON, that JSON once more while writing, and the whole file once more while checking it.
- **Starting with 60 MB** still takes more than in Rust red, which writes its first snapshot only after five seconds. Then it's at 459.
- **Freed memory still counts.** macOS keeps big blocks that a program has freed and goes on counting them. At rest, Rust red has 84 MB in use and 439 counted. So only a lower peak helps.

## Not tried yet

- **Pasting: look only for the end of the paste,** instead of checking all of it again as keys for each byte. See `IDEAS.md`. Up to 18 ms for 1 MB, not measured.
- **Starting: take keys while the first snapshot is written.** See `IDEAS.md`.
- **Quitting: prepare the last snapshot while the preferences are saved.** See `IDEAS.md`. About 9 ms, estimated.
- **Starting with 60 MB: check the recovery copy while the disk writes it.** See `IDEAS.md`. Up to 28 ms, estimated.
- **Starting: read the plugins' source code on other threads.** See `IDEAS.md`. A timing test outside of red says 7.5 → 2.2 ms with four threads, so about 5 of the 8 ms that the plugins cost more than in Rust red.
- **Starting: sync the new session's folder while the plugins load.** See `IDEAS.md`. Up to 4.5 ms, not measured.

## Ideas that would also help Rust red

From profiles of Rust red at the old pin, a9af0d1f, unless an entry says something else. None of them has been tried there.

- **Long lines: each key counts the whole line,** several times, only to see whether the cursor is behind its end (`clamp_cursor_to_line`). In a line of 29,000 characters with some outside ASCII, that's 134 of 283 ms of work while moving by words (881ac191). Counting up to the cursor would be enough.
- **Pasting: each byte is checked as a key.** The modified crossterm adds a byte and then calls `parse_event` for everything so far (`vendor/crossterm/src/event/source/parser.rs`), also in the middle of a paste, where only the closing mark matters. The port has the same loop, and there it's most of the time for reading a paste. From reading the code, not measured in Rust red.
- **Typing: the state for plugins** is put together again after each key, for 15% of the time, also if no plugin asks for it.
- **Typing: the current folder** is asked from macOS on every key (`getcwd`, 6%), and the project folder is looked at for Git's branch. Both could be remembered for a moment.
- **Typing: splitting lines into characters as people see them** takes 11%. Lines that are plain ASCII don't need it.
- **Session snapshots:** every five seconds Rust red reads and decodes the last snapshot in full before it writes the next one, only to see that it's good. It could remember the file's stamp from when it wrote it. With 60 MB open that's about half of the work.
- **Typing: the parse for the indentation** runs for each letter of a line's first word. In the bundled languages a word like `let` can never close a block, so it could be skipped.
- **Markdown tables** are all laid out again after each key, and that's about 40% of the time for a key in a file with many tables. The port now moves the rows of unchanged tables over.
- **Selecting: the readable color** is looked for again in each selected cell (`apply_selection_for_points`), though most cells have the same style as the one before. In the port that was most of a key's work with several lines selected. Rust red has the same loop, but I haven't measured its share there.
- **Terminals inside of red take in at most about 1.7 MB a second** on macOS, so a program that prints a lot has to wait for red. 20 MB take 11.6 s, and only 1.3 s of that is work. macOS hands out a terminal's output in pieces of 1,024 bytes, also if the reader offers 64 KB (tried on the M3 Max). The queue holds 16 pieces (`QUEUED_CHUNKS` in `embedded_terminal/session.rs`), so a round of about 10 ms takes in 16 KB at most, long before its limit of 6 ms. Counting bytes instead of pieces, such as 1 MB, would let the 6 ms decide. Not tried. The port's terminals collect small pieces into bigger ones before they count them (`red/terminal/programs/streams.blood`), and don't have this limit: 20 MB take 0.2 s in the trial program.
- **A build with profile data (PGO)**, for the release only.

