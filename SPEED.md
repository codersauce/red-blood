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

- **Instructions: 1.32 times fewer than Rust red** over all scenarios. Worse in 4 of them: Start with 60 MB of text, Type in a text file, Type in a Rust file, Save the session twice with 60 MB of text.
- **Time:** not measured yet, this needs a quiet Mac.

| Scenario | Instructions | Time | Rust red, p50 and p95 | Port, p50 and p95 | Memory, MB | Output, KB | Commit, date, load, Mac |
|---|---|---|---|---|---|---|---|
| Start without a file | 1.06 (1.04 to 1.08) | - | - | - | 16 → 15 | 5 → 5 | 42876950, 2026-12-25, 56 to 65, M5 Max |
| Start with a text file | 1.15 (1.12 to 1.17) | - | - | - | 18 → 19 | 12 → 12 | 42876950, 2026-12-25, 56 to 65, M5 Max |
| Start with a Rust file | 1.11 (1.07 to 1.12) | - | - | - | 19 → 20 | 19 → 19 | 42876950, 2026-12-25, 56 to 65, M5 Max |
| Start with a Rust file, no plugins | 1.08 (1.04 to 1.09) | - | - | - | 13 → 13 | 10 → 10 | 42876950, 2026-12-25, 60 to 71, M5 Max |
| Start with 60 MB of text | **0.51 (0.49 to 0.74)** | - | - | - | 209 → 517 | 13 → 13 | 42876950, 2026-12-25, 60 to 63, M5 Max |
| Type in a text file | **0.83 (0.81 to 1.00)** | - | - | - | 19 → 20 | 25 → 25 | 42876950, 2026-12-25, 60 to 80, M5 Max |
| Type in a Rust file | **0.94 (0.87 to 1.02)** | - | - | - | 27 → 27 | 34 → 34 | 42876950, 2026-12-25, 71 to 80, M5 Max |
| Type in a Markdown file | 1.87 (1.85 to 1.89) | - | - | - | 37 → 38 | 25 → 25 | 42876950, 2026-12-25, 61 to 77, M5 Max |
| Search in a Rust file | 1.16 (1.01 to 1.21) | - | - | - | 21 → 21 | 55 → 53 | 42876950, 2026-12-25, 61 to 73, M5 Max |
| Search in 2 MB of Rust | 2.27 (2.19 to 2.30) | - | - | - | 42 → 72 | 308 → 302 | 42876950, 2026-12-25, 52 to 69, M5 Max |
| Find a file by its name | 1.41 (1.36 to 1.44) | - | - | - | 22 → 21 | 96 → 108 | 42876950, 2026-12-25, 52 to 57, M5 Max |
| Scroll a Rust file with j | 1.41 (1.34 to 1.44) | - | - | - | 22 → 22 | 1177 → 1177 | 42876950, 2026-12-25, 46 to 55, M5 Max |
| Scroll Markdown with the wheel | 1.56 (1.49 to 1.62) | - | - | - | 30 → 30 | 685 → 685 | 42876950, 2026-12-25, 46 to 52, M5 Max |
| Half pages through 2 MB of Rust | 1.93 (1.93 to 2.00) | - | - | - | 30 → 74 | 837 → 797 | 42876950, 2026-12-25, 45 to 52, M5 Max |
| Jump around in 60 MB of text | 2.55 (2.25 to 2.75) | - | - | - | 459 → 889 | 112 → 108 | 42876950, 2026-12-25, 47 to 70, M5 Max |
| Save the session twice with 60 MB of text | **0.98 (0.96 to 0.98)** | - | - | - | 768 → 1013 | 2 → 9 | 42876950, 2026-12-25, 57 to 69, M5 Max |
| Delete, undo and redo in 2 MB of Rust | 1.14 (1.12 to 1.23) | - | - | - | 40 → 65 | 231 → 227 | 42876950, 2026-12-25, 57 to 70, M5 Max |
| Paste 1 MB, undo and redo it | 1.04 (0.70 to 1.38) | - | - | - | 30 → 35 | 31 → 31 | 42876950, 2026-12-25, 55 to 62, M5 Max |
| Open the Git screen and move in it | 1.31 (0.85 to 1.53) | - | - | - | 23 → 22 | 38 → 40 | 42876950, 2026-12-25, 55 to 64, M5 Max |
| Move and scroll in a detached session | 1.26 (1.19 to 1.31) | - | - | - | 22 → 22 | 770 → 780 | 42876950, 2026-12-25, 52 to 60, M5 Max |
| Four seconds without a key | 3.45 (1.75 to 3.65) | - | - | - | 20 → 20 | 0 → 0 | 42876950, 2026-12-25, 49 to 63, M5 Max |
| The same in a detached session | 2.21 (1.37 to 2.58) | - | - | - | 20 → 22 | 0 → 10 | 42876950, 2026-12-25, 49 to 60, M5 Max |
| Quit | 1.01 (1.01 to 1.07) | - | - | - | 20 → 20 | 0 → 0 | 42876950, 2026-12-25, 49 to 57, M5 Max |

<!-- End of the table -->

**After the merge of `main` (7d558e5d) it's 1.30,** counted once more for all scenarios on 2026-12-25. Quitting fell to 0.72 (0.67 to 0.78), and saving the session to 0.95. The rest moved within its spread. The reason for quitting: some plugins, such as the file tree, store a value just before red ends. The last snapshot then calls it unsaved, and since N18 red writes that snapshot a second time once the value is in the file. That's correct, but it happens at every quit with these plugins. It's repaired since, see "Write the last snapshot once" below, and the table shows it after the next full count.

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
| **Snapshots with less memory.** Equal texts are encoded and kept once, the file is written in pieces, the texts go once they're written, and the finished file is compared in windows of 1 MB instead of being read as a whole | 260 MB at the start with 60 MB, from adding up what's held | 518 → 271 MB. Start with 60 MB: 1,670 → 1,210 million instructions, Rust red 840. No scenario needs more instructions than before | yes, waiting for its review |
| **Write the last snapshot once** while quitting. Some plugins store a value just before red ends. The last snapshot now waits until it's saved, for 100 ms at most, so it needn't be written again. After a signal it doesn't wait | Back to about the cost before the merge, 1.01 | Quitting: 57 → 43 million instructions, Rust red 42, medians of five runs each. That's 0.98, so still just below 1. The time isn't measured yet | yes |
| **Plugin records in place, together with everything else so far** (78236c4c, five runs each) | Typing above 1 | Against Rust red: typing 1.23 in text, 1.11 in Rust and 1.94 in Markdown, scrolling 1.69 in Rust and 1.84 in Markdown, starting 1.16 and 1.19, quitting 1.05 | yes, after PR 29 |
| **Typing: don't parse for a word that can't close a block.** For each letter of a line's first word, red parses the text and asks whether the word ends a block. In the bundled languages only fixed words and brackets do, so `let` needs no parsing in Rust. Languages from packages go the full way | 10 to 13% for typing in Rust, as the parsing took 13% there | **Typing a line in Rust takes 23% fewer instructions, together with the next step** (1,256 → 965 million, five pairs; this step alone 10%). Typing whole blocks, where the code is broken at each Enter, takes 7% fewer (3,020 → 2,805). Without the catching up it would be 32%, but then some indentations change. Text and Markdown stay the same. Broken code needs care, because there the parser's result depends on the trees before. So red remembers at which eight places at most it skipped a parse, and catches up on them if the next tree has an error. All of that shares the one time limit of the question, and if it isn't enough, the newest tree counts. That needs no copy of the text while typing, and one during the catching up. With that, all of about 26,000 answers are the same as with a parse for each word, in 14 languages and with the editor's own steps. | yes, not in `main` yet |
| **The margin check only looks at the whole window near its edges** (ec630a89). After each key, red asks up to three times whether the cursor keeps its distance to the window's edges. A row with the whole margin above and below answers that alone | About 4% for typing in text, as the check took 6% and two thirds of it go | **Typing in text takes 6% fewer instructions** (674 → 633 million, 6 to 16% in five pairs), in Rust 4 to 6%, and in long wrapped lines about 2%. The same answers as before for 22 cursor positions in each of 1,584 windows, with and without comments | yes, not in `main` yet |
| **All of this together** (a203ba03, five runs each) | | **Instructions**, Rust red's divided by the port's: typing 1.31 in text, 1.44 in a line of Rust and 1.25 in whole blocks. Measured before with ec630a89: 1.94 in Markdown, 1.63 in long wrapped lines, 1.20 for starting with a Rust file. **Processor time**, on a busy Mac: 1.14 in text, 1.23 and 1.21 in Rust. So typing isn't 1.44 times as fast, it takes 1.44 times fewer instructions | |
| **The theme for plugins** goes through JSON each time a plugin asks for the editor's state | Little: 1% of typing in text | Not built | no |
| **Color only what an edit changed** | At most 14% of a key in Rust | Not built. A color can depend on neighbors outside the changed part, so it could differ from Rust red | no |
| **A faster hash than SHA-256** to recognize a snapshot that was copied | 30 ms less for each 60 MB | Trial: 43 → 13 ms, but only 4% fewer instructions, and all of it in the background. Not worth a weaker check | no |

## Where 2x can't be reached

- **Starting.** macOS alone takes 42 million instructions before the port does anything, and 59 for Rust red (measured with `--version`). An empty start takes 278 against 331 in all. For 2x, everything else would have to take half as long as now. The biggest parts are loading the plugins (18%), compiling the color queries (13%) and reading the settings (9%).
- **Starting with 60 MB of text.** The port writes its first snapshot right after the first picture, because the crash journal builds on it, and Rust red writes its first one about five seconds later. **Until that snapshot is on the disk, the port takes no key.** The text is there sooner than in Rust red (51 against 104 ms), but a `j` pressed at that moment is answered after 126 ms, and after 7 in Rust red. So with 60 MB one can work after about 177 ms, and after 111 in Rust red. With a small file it's 63 against 84 ms, though the `j` itself takes 29 against 5 (M5 Max, seven starts each, 2026-12-25). This page said before that nobody waits for this snapshot, which was wrong. The two scenarios that move at once show it now. A way out is in `IDEAS.md`. It touches crash safety, so it isn't built.
- **Quitting.** The terminal is free again after about 0.5 ms, but the shell's prompt only comes once red has ended. That takes about 50 ms, in Rust red 21 to 25. Most of the time is waiting for the disk: with a 100 KB file, the port asks it 10 times to write everything down, which takes 39 to 46 ms, and Rust red twice, for 13 to 16 ms (M5 Max, 2026-12-25). Four of the ten are for the preferences, which the port saves before the plugins' last word and again after it, and Rust red doesn't sync them at all. The others are for the snapshot, the one before it, and the journal. With a 1.4 MB file it was 8 in an earlier version. After that, up to 18 ms go into freeing memory that macOS would take back anyway: the index of `:explore` and the syntax trees. Blood has no way to skip that. That's what crash safety costs, and it stays.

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

- **Still more than Rust red:** the start with 60 MB, half pages and undo in 2 MB of Rust. In an earlier measurement with two runs, Rust red took 41 to 64 MB for half pages, so that one varies.
- **What the last repairs cost:** saving the session twice took 647 MB before them (e8d461fc).
- **Saving twice with 60 MB** takes fewer instructions than in Rust red now (3,700 against 3,876 million), but more processor time (898 against 611 ms). So it isn't done yet.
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

