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
- **No language server runs**, and nothing gets sent over the network or to the clipboard.
- **What neither editor controls** isn't in the instructions: the terminal, macOS starting a program, and Git, which runs as a program of its own.
- A few scenarios are kept aside (`--spare`). They show now and then whether a gain also holds where nobody looked.

`tools/time-red --self-test RED` shows that this works. The same program twice came out at 0.96 to 1.00 in five scenarios, and single pairs were off by up to 13%, at a load of 230. With a millisecond of work added to each write, the same scenarios fell to between 0.72 and 0.92.

## The board

<!-- The table, written by tools/time-red -->

- **Instructions: 1.61 times fewer than Rust red** over all scenarios. Worse in 2 of them: Start with 60 MB of text, Start with 60 MB of text and move at once.
- **Time: 1.30 times as fast as Rust red** over all scenarios. Worse in 3 of them: Quit, Start with 60 MB of text and move at once, Start with 60 MB of text.

| Scenario | Instructions | Time | Rust red, p50 and p95 | Port, p50 and p95 | Memory, MB | Output, KB | Commit, date, load, Mac |
|---|---|---|---|---|---|---|---|
| Start without a file | 1.19 (1.18 to 1.19) | 1.47 (1.26 to 1.55) | 131.7 and 131.7 ms | 89.9 and 89.9 ms | 16 → 15 | 5 → 5 | db1f5d26, 2026-12-26, 3 to 4, M3 Max |
| Start with a text file | 1.30 (1.29 to 1.32) | 1.65 (1.54 to 1.73) | 140.3 and 140.3 ms | 84.0 and 84.0 ms | 17 → 17 | 12 → 12 | db1f5d26, 2026-12-26, 4 to 4, M3 Max |
| Start with a Rust file | 1.19 (1.19 to 1.20) | 1.68 (1.49 to 1.85) | 142.9 and 142.9 ms | 85.2 and 85.2 ms | 19 → 19 | 19 → 19 | db1f5d26, 2026-12-26, 3 to 4, M3 Max |
| Start with a Rust file, no plugins | 1.12 (1.11 to 1.12) | 2.33 (1.63 to 2.40) | 123.3 and 123.3 ms | 54.8 and 54.8 ms | 12 → 13 | 10 → 10 | db1f5d26, 2026-12-26, 3 to 4, M3 Max |
| Start with 60 MB of text | **0.71 (0.71 to 0.71)** | **0.61 (0.61 to 0.62)** | 148.6 and 148.6 ms | 238.9 and 238.9 ms | 209 → 271 | 13 → 13 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Start with a text file and move at once | 1.30 (1.30 to 1.30) | 1.40 (1.36 to 1.46) | 122.3 and 122.3 ms | 86.4 and 86.4 ms | 17 → 17 | 12 → 13 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Start with 60 MB of text and move at once | **0.71 (0.71 to 0.71)** | **0.56 (0.47 to 0.60)** | 134.6 and 134.6 ms | 237.8 and 237.8 ms | 209 → 271 | 13 → 13 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Type in a text file | 1.31 (1.31 to 1.31) | 1.11 (0.99 to 1.35) | 2.5 and 3.0 ms | 2.2 and 2.5 ms | 18 → 18 | 25 → 25 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Type in a Rust file | 1.34 (1.29 to 1.39) | 1.14 (0.96 to 1.28) | 3.2 and 5.1 ms | 3.2 and 5.0 ms | 24 → 23 | 34 → 34 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Type whole blocks in a Rust file | 1.17 (1.16 to 1.31) | 1.25 (1.00 to 1.35) | 4.2 and 23.7 ms | 3.9 and 19.7 ms | 26 → 27 | 129 → 124 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Type in a Markdown file | 1.99 (1.99 to 2.00) | 1.09 (1.03 to 1.12) | 16.6 and 19.6 ms | 15.6 and 17.3 ms | 38 → 38 | 25 → 25 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Move and type in long wrapped lines | 1.55 (1.53 to 1.55) | 1.42 (1.29 to 1.62) | 2.5 and 3.4 ms | 1.8 and 2.5 ms | 20 → 26 | 36 → 48 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Search in a Rust file | 1.70 (1.66 to 1.71) | 1.10 (0.76 to 1.32) | 1.0 and 1.8 ms | 1.2 and 2.1 ms | 20 → 20 | 55 → 53 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Search in 2 MB of Rust | 3.08 (3.04 to 3.10) | 2.73 (2.35 to 3.95) | 7.2 and 17.3 ms | 1.6 and 5.6 ms | 34 → 43 | 308 → 302 | db1f5d26, 2026-12-26, 2 to 3, M3 Max |
| Find a file by its name | 1.62 (1.61 to 1.64) | 1.53 (1.37 to 1.59) | 2.8 and 27.3 ms | 3.5 and 9.8 ms | 21 → 21 | 96 → 108 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Scroll a Rust file with j | 1.76 (1.74 to 1.77) | 1.52 (1.36 to 1.78) | 6.4 and 7.9 ms | 4.1 and 5.0 ms | 21 → 22 | 1177 → 1177 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Scroll Markdown with the wheel | 1.94 (1.93 to 1.98) | 1.63 (1.29 to 1.94) | 6.4 and 11.7 ms | 4.0 and 8.5 ms | 29 → 27 | 685 → 685 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Half pages through 2 MB of Rust | 2.21 (2.21 to 2.22) | 1.86 (1.73 to 2.87) | 11.1 and 16.1 ms | 4.6 and 9.3 ms | 30 → 45 | 837 → 797 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Jump around in 60 MB of text | 3.31 (3.31 to 3.33) | 2.09 (1.80 to 2.29) | 5.0 and 20.3 ms | 4.9 and 5.4 ms | 458 → 459 | 112 → 108 | db1f5d26, 2026-12-26, 3 to 4, M3 Max |
| Save the session twice with 60 MB of text | 1.10 (1.10 to 1.10) | 1.24 (0.97 to 1.42) | 3.8 and 5.3 ms | 3.0 and 4.5 ms | 767 → 707 | 2 → 2 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Delete, undo and redo in 2 MB of Rust | 1.27 (1.27 to 1.27) | 1.14 (0.99 to 1.38) | 12.7 and 14.0 ms | 11.1 and 12.7 ms | 25 → 34 | 231 → 226 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Paste 1 MB, undo and redo it | 1.09 (1.08 to 1.09) | 1.09 (0.97 to 1.11) | 6.8 and 28.8 ms | 4.9 and 26.8 ms | 30 → 33 | 31 → 31 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Open the Git screen and move in it | 1.76 (1.74 to 1.76) | 1.17 (1.13 to 1.31) | 2.1 and 2.5 ms | 2.2 and 2.6 ms | 22 → 21 | 35 → 33 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Move and scroll in a detached session | 1.58 (1.56 to 1.60) | 1.56 (1.14 to 1.91) | 8.2 and 11.8 ms | 6.3 and 7.7 ms | 20 → 19 | 770 → 770 | db1f5d26, 2026-12-26, 3 to 3, M3 Max |
| Four seconds without a key | 8.08 (7.84 to 8.19) | - | - | - | 20 → 20 | 0 → 0 | db1f5d26, 2026-12-26, 2 to 3, M3 Max |
| The same in a detached session | 5.69 (5.45 to 5.77) | - | - | - | 20 → 20 | 0 → 10 | db1f5d26, 2026-12-26, 2 to 2, M3 Max |
| Quit | 1.13 (1.11 to 1.14) | **0.55 (0.53 to 0.70)** | 35.8 and 35.8 ms | 58.0 and 58.0 ms | 19 → 19 | 0 → 0 | db1f5d26, 2026-12-26, 2 to 2, M3 Max |

<!-- End of the table -->

**What the table says.** It's the first complete one from a quiet Mac (2026-12-26, from 00:26 to 00:44). The port's code is that of `main` at 80c6febd. **2x isn't reached yet:** the time is 1.30 times as fast, and three scenarios are slower than in Rust red. "Where 2x can't be reached" says why.

- **Processor time** is 1.67 times less than Rust red's.
- **Instructions say more than the clock does.** Typing in Markdown takes half as many, but the time is only 1.09 times as fast. The clock is what counts.
- **The two scenarios that move at once are new.** Without them, as in the older tables, instructions are at 1.68 and the time at 1.35.
- **Kept aside** (`--spare`, three rounds): 1.48 for instructions and 1.18 for the time. Typing in Lua is at 1.02 and 0.81 (0.80 to 1.14), and replacing in the whole file at 1.47 and 0.97. The time in Lua varies too much to say who's faster.
- **How exact the times are:** the same program twice came out at 0.94 to 1.00 in four scenarios, and at 1.34 for quitting. Single pairs were off by up to 18%, and by 57% for quitting. So a time between about 0.9 and 1.1 means "the same". Instructions were at 0.96 to 1.00.
- **What else ran there:** a Chrome tab that kept one of the 16 cores busy, and nothing of ours. Two runs from the evening before aren't used, because a forgotten search ran beside them.

**Sessions** (`tools/time-sessions`, medians, the same night), Rust red → port: a letter 5.5 → 5.2 ms, the wheel 1.9 → 1.7, a whole redraw 15.3 → 13.6, coming back 61 → 65. A paste of 1.5 MB took 167 → 228 ms (least 163 → 168), and 155 → 137 on the M5 Max right after that. So it varies, and the next comparison has to look at it again.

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

## Where 2x can't be reached

- **Starting.** The times are 1.40 to 2.33 times as fast, but much of that is a fixed wait of 60 ms in Rust red at this pin, see the last heading. With the next pin it may be gone, so this has to be measured again. macOS alone takes 42 million instructions before the port does anything, and 59 for Rust red (measured with `--version`). An empty start takes 278 against 331 in all. For 2x, everything else would have to take half as long as now. The biggest parts are loading the plugins (18%), compiling the color queries (13%) and reading the settings (9%).
- **Starting with 60 MB of text.** The port writes its first snapshot right after the first picture, because the crash journal builds on it, and Rust red writes its first one about five seconds later. **Until that snapshot is on the disk, the port takes no key.** The text is there sooner than in Rust red (51 against 104 ms), but a `j` pressed at that moment is answered after 126 ms, and after 7 in Rust red. So with 60 MB one can work after about 177 ms, and after 111 in Rust red. On the M3 Max it's 238 and 135. With a small file it's 63 against 84 ms, though the `j` itself takes 29 against 5 (M5 Max, seven starts each, 2026-12-25). This page said before that nobody waits for this snapshot, which was wrong. The two scenarios that move at once show it now. A way out is in `IDEAS.md`. It touches crash safety, so it isn't built.
- **Quitting.** The terminal is free again after about 0.5 ms, but the shell's prompt only comes once red has ended. That takes about 50 ms, in Rust red 21 to 25. On the M3 Max it's 58 and 36. Most of the time is waiting for the disk: with a 100 KB file, the port asks it 10 times to write everything down, which takes 39 to 46 ms, and Rust red twice, for 13 to 16 ms (M5 Max, 2026-12-25). Four of the ten are for the preferences, which the port saves before the plugins' last word and again after it, and Rust red doesn't sync them at all. The others are for the snapshot, the one before it, and the journal. With a 1.4 MB file it was 8 in an earlier version. After that, up to 18 ms go into freeing memory that macOS would take back anyway: the index of `:explore` and the syntax trees. Blood has no way to skip that. That's what crash safety costs, and it stays.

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

- **Still more than Rust red,** on the M3 Max on 2026-12-26: the start with 60 MB (209 → 271), half pages (30 → 45), undo (25 → 34) and search (34 → 43) in 2 MB of Rust, and long wrapped lines (20 → 26). In an earlier measurement with two runs, Rust red took 41 to 64 MB for half pages, so that one varies.
- **What the last repairs cost:** saving the session twice took 647 MB before them (e8d461fc).
- **Saving twice with 60 MB** took more processor time than in Rust red here (898 against 611 ms, busy M5 Max). On the quiet M3 Max it's about the same: 806 against 830 ms.
- **What it was:** besides the text and its saved state, the port held both again for the snapshot, their finished JSON, that JSON once more while writing, and the whole file once more while checking it.
- **Starting with 60 MB** still takes more than in Rust red, which writes its first snapshot only after five seconds. Then it's at 459.
- **Freed memory still counts.** macOS keeps big blocks that a program has freed and goes on counting them. At rest, Rust red has 84 MB in use and 439 counted. So only a lower peak helps.

## Not tried yet

- **Starting: take keys while the first snapshot is written.** See `IDEAS.md`.
- **Quitting: save the preferences and the last snapshot at the same time.** See `IDEAS.md`.
- **No SHA-256 for snapshots that the writer still has.** It could compare the file with the bytes it holds. A quarter of the time of a start with 60 MB is hashing, all of it in the background.

## Ideas that would also help Rust red

From profiles of Rust red at the pin. None of them has been tried there.

- **Starting: the answers of the terminal.** At the pin, Rust red always waits 60 ms for them, also when all of them are in. The port asks `ESC[c` once more at the end, and goes on as soon as that is answered. That's most of the time by which its first picture comes sooner. red's `main` leaves this to the library `detty` now, where I haven't looked.
- **Typing: the state for plugins** is put together again after each key, for 15% of the time, also if no plugin asks for it.
- **Typing: the current folder** is asked from macOS on every key (`getcwd`, 6%), and the project folder is looked at for Git's branch. Both could be remembered for a moment.
- **Typing: splitting lines into characters as people see them** takes 11%. Lines that are plain ASCII don't need it.
- **Session snapshots:** every five seconds Rust red reads and decodes the last snapshot in full before it writes the next one, only to see that it's good. It could remember the file's stamp from when it wrote it. With 60 MB open that's about half of the work.
- **Typing: the parse for the indentation** runs for each letter of a line's first word. In the bundled languages a word like `let` can never close a block, so it could be skipped.
- **Markdown tables** are all laid out again after each key, and that's about 40% of the time for a key in a file with many tables. The port now moves the rows of unchanged tables over.
- **A build with profile data (PGO)**, for the release only.

