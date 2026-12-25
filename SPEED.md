# Speed

How fast the Blood port is next to Rust red, step by step. **The goal is twice as fast:** over all scenarios, the geometric mean of Rust red's cost divided by the port's is at least 2.0, and no scenario is slower than in Rust red.

**The second goal is memory:** no scenario takes clearly more than in Rust red. An idea that gains speed with a lot of memory says so in its row.

**The order:** first the scenarios below 1.00, then typing and scrolling, which people feel most. Crash safety comes before speed: changes to quitting and snapshots are reviewed by Ada and Port core before they're handed over, and in doubt a sync stays.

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
| **Color only what an edit changed** | At most 14% of a key in Rust | Not built. A color can depend on neighbors outside the changed part, so it could differ from Rust red | no |
| **A faster hash than SHA-256** to recognize a snapshot that was copied | 30 ms less for each 60 MB | Trial: 43 → 13 ms, but only 4% fewer instructions, and all of it in the background. Not worth a weaker check | no |

## Where 2x can't be reached

- **Starting.** macOS alone takes 42 million instructions before the port does anything, and 59 for Rust red (measured with `--version`). An empty start takes 278 against 331 in all. For 2x, everything else would have to take half as long as now. The biggest parts are loading the plugins (18%), compiling the color queries (13%) and reading the settings (9%).
- **Starting with 60 MB of text.** The port writes its first snapshot right away, because the crash journal builds on it, and Rust red writes its first one about five seconds later. So this scenario measures the port's snapshot against nothing. It happens in the background: nobody waits for it.
- **Quitting.** Most of the time is waiting for the disk. With a 1.4 MB file, the port asks it 8 times to write everything down, Rust red twice. After that, up to 18 ms go into freeing memory that macOS would take back anyway: the index of `:explore` and the syntax trees. Blood has no way to skip that. That's what crash safety costs, and it stays.

## Where the memory goes

Measured with the build of 4777b546, one run each.

- **60 MB of text:** 519 MB in the port, 458 in Rust red, once both have written their first snapshot. The board shows 516 against 210, because Rust red writes its first snapshot after about five seconds, when the scenario is already over. Both numbers are true, so both stay here.
- **What the port holds then:** the text and its saved state (128 MB), the same two again for the snapshot (134), their finished JSON (126), and while writing, that JSON once more as a whole (126). The last two steps aren't needed: the JSON can go to the file in parts, and the texts can go once it's written. In an unchanged file, both texts are the same, so one is enough.
- **2 MB of Rust:** 46 MB in the port, 38 in Rust red after the start. Half pages take the port to 95 and Rust red to 29. The cursor is saved with the buffer, so the port copies and encodes all of it again after scrolling, and freed blocks stay with the program.

## Ideas that would also help Rust red

From profiles of Rust red at the pin. None of them has been tried there.

- **Typing: the state for plugins** is put together again after each key, for 15% of the time, also if no plugin asks for it.
- **Typing: the current folder** is asked from macOS on every key (`getcwd`, 6%), and the project folder is looked at for Git's branch. Both could be remembered for a moment.
- **Typing: splitting lines into characters as people see them** takes 11%. Lines that are plain ASCII don't need it.
- **Session snapshots:** every five seconds Rust red reads and decodes the last snapshot in full before it writes the next one, only to see that it's good. It could remember the file's stamp from when it wrote it. With 60 MB open that's about half of the work.
- **Markdown tables** are all laid out again after each key, and that's about 40% of the time for a key in a file with many tables. The port now moves the rows of unchanged tables over.
- **A build with profile data (PGO)**, for the release only.

