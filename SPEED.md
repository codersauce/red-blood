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

- **Instructions: 1.49 times fewer than Rust red** over all scenarios. Worse in 4 of them: Start with 60 MB of text, Start with 60 MB of text and move at once, Move and type in long wrapped lines, Type in a text file.
- **Time: 1.04 times as fast as Rust red** over all scenarios. Worse in 9 of them: Start with 60 MB of text and move at once, Start with 60 MB of text, Start with a text file and move at once, Start without a file, Quit, Start with a text file, Start with a Rust file, Start with a Rust file, no plugins, Type in a text file.

| Scenario | Instructions | Time | Rust red, p50 and p95 | Port, p50 and p95 | Memory, MB | Output, KB | Commit, date, load, Mac |
|---|---|---|---|---|---|---|---|
| Start without a file | 1.25 (1.25 to 1.26) | **0.61 (0.56 to 0.69)** | 67.9 and 67.9 ms | 111.6 and 111.6 ms | 17 → 16 | 5 → 5 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Start with a text file | 1.34 (1.34 to 1.35) | **0.67 (0.57 to 0.72)** | 66.7 and 66.7 ms | 104.6 and 104.6 ms | 18 → 17 | 12 → 13 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Start with a Rust file | 1.23 (1.23 to 1.23) | **0.73 (0.69 to 0.77)** | 75.7 and 75.7 ms | 103.4 and 103.4 ms | 20 → 19 | 20 → 20 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Start with a Rust file, no plugins | 1.13 (1.12 to 1.14) | **0.79 (0.70 to 0.82)** | 54.8 and 54.8 ms | 68.2 and 68.2 ms | 13 → 12 | 10 → 10 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Start with 60 MB of text | **0.64 (0.64 to 0.64)** | **0.38 (0.37 to 0.38)** | 97.3 and 97.3 ms | 259.6 and 259.6 ms | 210 → 271 | 13 → 13 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Start with a text file and move at once | 1.34 (1.34 to 1.35) | **0.58 (0.57 to 0.59)** | 58.5 and 58.5 ms | 102.4 and 102.4 ms | 18 → 18 | 13 → 13 | 5dffc412, 2026-12-26, 1 to 2, M3 Max |
| Start with 60 MB of text and move at once | **0.64 (0.64 to 0.64)** | **0.33 (0.31 to 0.34)** | 84.9 and 84.9 ms | 257.8 and 257.8 ms | 210 → 271 | 13 → 13 | 5dffc412, 2026-12-26, 1 to 1, M3 Max |
| Type in a text file | **0.97 (0.96 to 0.97)** | **0.94 (0.92 to 0.97)** | 2.4 and 7.7 ms | 2.2 and 9.3 ms | 19 → 18 | 41 → 41 | 5dffc412, 2026-12-26, 1 to 2, M3 Max |
| Type in a Rust file | 1.20 (1.18 to 1.26) | 1.09 (1.09 to 1.17) | 3.3 and 7.8 ms | 3.2 and 6.9 ms | 27 → 24 | 115 → 116 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Type whole blocks in a Rust file | 1.24 (1.18 to 1.30) | 1.19 (1.12 to 1.22) | 5.3 and 27.9 ms | 4.8 and 25.4 ms | 27 → 26 | 201 → 200 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Type in a Markdown file | 1.74 (1.73 to 1.74) | 1.06 (1.06 to 1.09) | 17.7 and 20.0 ms | 16.4 and 19.7 ms | 35 → 37 | 50 → 51 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Move and type in long wrapped lines | **0.82 (0.82 to 0.82)** | 1.07 (0.98 to 1.17) | 2.3 and 12.3 ms | 1.6 and 17.1 ms | 21 → 27 | 42 → 54 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Search in a Rust file | 1.68 (1.66 to 1.69) | 1.24 (1.14 to 1.39) | 1.2 and 2.4 ms | 1.2 and 1.9 ms | 21 → 20 | 55 → 53 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Search in 2 MB of Rust | 2.55 (2.54 to 2.56) | 3.15 (2.89 to 3.42) | 9.2 and 18.1 ms | 1.6 and 5.8 ms | 39 → 44 | 308 → 302 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Find a file by its name | 1.65 (1.64 to 1.66) | 1.43 (1.16 to 1.49) | 3.6 and 25.8 ms | 3.3 and 11.4 ms | 24 → 20 | 96 → 108 | 5dffc412, 2026-12-26, 2 to 4, M3 Max |
| Scroll a Rust file with j | 1.67 (1.67 to 1.68) | 1.57 (1.51 to 1.60) | 6.7 and 8.2 ms | 4.3 and 4.8 ms | 22 → 21 | 1177 → 1177 | 5dffc412, 2026-12-26, 3 to 4, M3 Max |
| Scroll Markdown with the wheel | 1.82 (1.81 to 1.82) | 1.58 (1.52 to 1.59) | 6.4 and 14.4 ms | 3.9 and 11.7 ms | 29 → 27 | 685 → 685 | 5dffc412, 2026-12-26, 2 to 4, M3 Max |
| Half pages through 2 MB of Rust | 1.83 (1.82 to 1.84) | 1.84 (1.74 to 1.91) | 10.1 and 15.1 ms | 4.8 and 9.7 ms | 31 → 46 | 837 → 797 | 5dffc412, 2026-12-26, 3 to 4, M3 Max |
| Jump around in 60 MB of text | 2.30 (2.29 to 2.31) | 2.05 (1.88 to 2.12) | 7.6 and 14.6 ms | 4.4 and 5.2 ms | 459 → 459 | 112 → 108 | 5dffc412, 2026-12-26, 2 to 3, M3 Max |
| Save the session twice with 60 MB of text | 1.10 (1.09 to 1.10) | 1.18 (1.13 to 1.22) | 3.8 and 5.3 ms | 3.1 and 4.7 ms | 766 → 707 | 2 → 2 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Delete, undo and redo in 2 MB of Rust | 1.25 (1.24 to 1.25) | 1.18 (1.11 to 1.25) | 13.8 and 15.8 ms | 11.6 and 12.8 ms | 26 → 33 | 231 → 226 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Paste 1 MB, undo and redo it | 1.01 (1.01 to 1.01) | 1.02 (0.99 to 1.11) | 7.2 and 29.6 ms | 6.8 and 27.2 ms | 31 → 33 | 31 → 31 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Open the Git screen and move in it | 1.71 (1.71 to 1.72) | 1.40 (1.31 to 1.46) | 2.2 and 2.8 ms | 2.1 and 2.4 ms | 22 → 21 | 35 → 33 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Move and scroll in a detached session | 1.52 (1.52 to 1.53) | 1.54 (1.49 to 1.81) | 10.0 and 12.0 ms | 6.7 and 7.6 ms | 21 → 19 | 770 → 770 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| Four seconds without a key | 7.86 (7.75 to 7.98) | - | - | - | 21 → 19 | 0 → 0 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |
| The same in a detached session | 5.58 (5.41 to 5.65) | - | - | - | 20 → 20 | 0 → 10 | 5dffc412, 2026-12-26, 2 to 3, M3 Max |
| Quit | 1.21 (1.20 to 1.22) | **0.66 (0.62 to 0.74)** | 44.3 and 44.3 ms | 64.7 and 64.7 ms | 21 → 19 | 0 → 0 | 5dffc412, 2026-12-26, 2 to 2, M3 Max |

<!-- End of the table -->

**What the table says.** It's from the quiet M3 Max (2026-12-26, from 5:00 to 5:21), with the port at 5dffc412 and Rust red at the new pin, 881ac191. **2x isn't reached yet:** the time is 1.04 times as fast. With the old pin it was 1.30. The port didn't get slower, Rust red got faster:

- **Since this table, typing in text is no longer slower than in Rust red:** 1.17 in time with 3352b2a3 ("What was tried"). The next complete table will have it.
- **Starting:** Rust red no longer waits 60 ms for the terminal. The port before the new pin and after it start equally fast (1.01 to 1.05, five pairs), with the same instructions. Both editors ask the terminal the same questions, and neither waits for a missing answer. Of the nine scenarios that are slower by the clock, seven are starts.
- **Typing in a text file** is at 0.94, which is within what counts as "the same". Since the new pin, both editors look for suggestions at each new word, also after a word that had none left. The port was at 0.86, and long wrapped lines at 0.84, until it drew the letter before the search, see "What was tried".
- **Processor time** is 1.55 times less than Rust red's, instructions are 1.49 times fewer.
- **Drawing** didn't change with the new tables for the widths of characters: scrolling, half pages, searching and Markdown take the same instructions as at 62c2b3f3, to within 1%.
- **Kept aside** (`--spare`, three rounds): 1.44 for instructions and 1.13 for the time. Slower by the clock are the start with a Lua file (0.64) and selecting (0.89). Typing in Lua is at 0.98. **Since then** (seven rounds, load 2 to 5): selecting is at 1.34 and typing in Lua at 1.01, so only the start with a Lua file is still slower (0.67).
- **How exact the times are:** the same program twice came out at 0.95 to 1.01 in four scenarios, and at 0.89 for quitting. So a time between about 0.9 and 1.1 means "the same". Instructions were at 0.98 to 1.01.
- **What else ran there:** nothing of ours, load 1 to 4, no swap in use.

**Starting, in milliseconds** (the same run): until the first picture, until the last one, and until a `j` pressed at the first picture is answered:

| Start | First picture, Rust red → port | Last picture | First key answered |
|---|---|---|---|
| Without a file | 49 → 78 | 68 → 112 | - |
| Text file | 49 → 70 | 67 → 105 | 59 → 102 |
| Rust file | 57 → 70 | 76 → 103 | - |
| 60 MB of text | 78 → 82 | 97 → 260 | 85 → 258 |

**That's the first start in a new home,** because the scoreboard gives each run an empty one. In a home already in use, the difference is smaller (medians of 11 or 12 starts each, 2026-12-26, three editors in turns, load 3 to 5, M3 Max):

| Start, until the first picture | New home, Rust red → port | Home already in use |
|---|---|---|
| Without a file | 54 → 86 | 53 → 70 |
| Text file | 53 → 75 | 54 → 70 |
| Without a file, no plugins | 44 → 64 | 42 → 47 |
| Text file, no plugins | 43 → 52 | 41 → 47 |

`start-again-empty` and `start-again-text` measure that from now on. By the last picture, they're at 0.67 and 0.64 of Rust red's speed, with 1.25 and 1.29 times fewer instructions.

**Sessions** (`tools/time-sessions`, medians, the same night), Rust red → port: a letter 4.5 → 5.4 ms, the wheel 8.4 → 7.7, a whole redraw 9.6 → 9.0, a paste of 1.5 MB 187 → 183, coming back 68 → 66. An hour before, the wheel was at 1.5 → 1.6 and the redraw at 15.0 → 15.4, so only the difference between the two says something. The paste is settled: in both runs of this night the port was slightly faster.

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

## Where 2x can't be reached

- **Starting.** The port is slower by the clock (0.58 to 0.79), though it needs fewer instructions (1.13 to 1.34) and less processor time. **Where an everyday start goes,** with a text file and in a home already in use (M3 Max, alone, 2026-12-26, medians of 16 starts each in turns, port a7af376d):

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
- **Starting with 60 MB of text.** The port writes its first snapshot right after the first picture, because the crash journal builds on it, and Rust red writes its first one about five seconds later. **Until that snapshot is on the disk, the port takes no key.** The text is there sooner than in Rust red (51 against 104 ms), but a `j` pressed at that moment is answered after 126 ms, and after 7 in Rust red. So with 60 MB one can work after about 177 ms, and after 111 in Rust red. On the M3 Max it's 258 and 85. **Where that time goes** (a profile on the M3 Max, 2026-12-26): the snapshot takes 122 ms in a thread of its own. 47 are for writing the file, nearly all of it waiting until the disk really has it, 17 for bringing the text into the snapshot's format, and 58 for reading the file back and checking it, mostly SHA-256. With a small file it's 63 against 84 ms, though the `j` itself takes 29 against 5 (M5 Max, seven starts each, 2026-12-25). This page said before that nobody waits for this snapshot, which was wrong. The two scenarios that move at once show it now. A way out is in `IDEAS.md`. It touches crash safety, so it isn't built.
- **Quitting.** The terminal is free again after about 0.5 ms, but the shell's prompt only comes once red has ended. That takes about 50 ms, in Rust red 21 to 25. On the M3 Max it's 65 and 44. Most of the time is waiting for the disk: with a 100 KB file, the port asks it 10 times to write everything down, which takes 39 to 46 ms, and Rust red twice, for 13 to 16 ms (M5 Max, 2026-12-25). Four of the ten are for the preferences, which the port saves before the plugins' last word and again after it, and Rust red doesn't sync them at all. The others are for the snapshot, the one before it, and the journal. With a 1.4 MB file it was 8 in an earlier version. After that, up to 18 ms go into freeing memory that macOS would take back anyway: the index of `:explore` and the syntax trees. Blood has no way to skip that. That's what crash safety costs, and it stays.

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

- **Still more than Rust red,** on the M3 Max on 2026-12-26: the start with 60 MB (210 → 271), half pages (31 → 46), undo (26 → 33) and search (39 → 44) in 2 MB of Rust, and long wrapped lines (21 → 27). In an earlier measurement with two runs, Rust red took 41 to 64 MB for half pages, so that one varies.
- **What the last repairs cost:** saving the session twice took 647 MB before them (e8d461fc).
- **Saving twice with 60 MB** took more processor time than in Rust red here (898 against 611 ms, busy M5 Max). On the quiet M3 Max it's about the same: 806 against 830 ms.
- **What it was:** besides the text and its saved state, the port held both again for the snapshot, their finished JSON, that JSON once more while writing, and the whole file once more while checking it.
- **Starting with 60 MB** still takes more than in Rust red, which writes its first snapshot only after five seconds. Then it's at 459.
- **Freed memory still counts.** macOS keeps big blocks that a program has freed and goes on counting them. At rest, Rust red has 84 MB in use and 439 counted. So only a lower peak helps.

## Not tried yet

- **Starting: take keys while the first snapshot is written.** See `IDEAS.md`.
- **Quitting: save the preferences and the last snapshot at the same time.** See `IDEAS.md`.
- **No SHA-256 for snapshots that the writer still has.** It could compare the file with the bytes it holds. A quarter of the time of a start with 60 MB is hashing, all of it in the background.
- **Starting: read the plugins' source code on other threads.** 9.4 of the 15 ms that the plugins take are Lua turning source code into its own bytecode. An interpreter can't change threads, but bytecode can. Threads with an interpreter of their own could read the sources, and the main thread would only load the finished bytecode. The SDK would be read once instead of 13 times. I expect 5 to 8 ms less per start, which leaves about the 4.5 ms for the session's folder. How long loading bytecode takes isn't measured. Files from plugins must still count as source code only, never as bytecode, and error messages have to keep their lines. It touches nothing that saves.

## Ideas that would also help Rust red

From profiles of Rust red at the old pin, a9af0d1f. None of them has been tried there.

- **Typing: the state for plugins** is put together again after each key, for 15% of the time, also if no plugin asks for it.
- **Typing: the current folder** is asked from macOS on every key (`getcwd`, 6%), and the project folder is looked at for Git's branch. Both could be remembered for a moment.
- **Typing: splitting lines into characters as people see them** takes 11%. Lines that are plain ASCII don't need it.
- **Session snapshots:** every five seconds Rust red reads and decodes the last snapshot in full before it writes the next one, only to see that it's good. It could remember the file's stamp from when it wrote it. With 60 MB open that's about half of the work.
- **Typing: the parse for the indentation** runs for each letter of a line's first word. In the bundled languages a word like `let` can never close a block, so it could be skipped.
- **Markdown tables** are all laid out again after each key, and that's about 40% of the time for a key in a file with many tables. The port now moves the rows of unchanged tables over.
- **Selecting: the readable color** is looked for again in each selected cell (`apply_selection_for_points`), though most cells have the same style as the one before. In the port that was most of a key's work with several lines selected. Rust red has the same loop, but I haven't measured its share there.
- **A build with profile data (PGO)**, for the release only.

