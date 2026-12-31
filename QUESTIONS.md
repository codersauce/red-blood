# Questions for the next stop

As of 2026-12-31. Eight are open: 1, 2, 3, 4, 6, 7, 18 and 19. Question 19 is the most important one. None of them is urgent. Everything else is below as "I'd do it like this unless you object".

## Please decide

1. **Should red take keys while it writes its first recovery copy?** On hold: you lean towards yes and wanted a simpler explanation first. Measured since: in 35 of 35 starts, seven of red's own plugins had already asked for something, and then early keys aren't safe. So with the default settings it would save nothing. My advice is to drop it, together with the idea about syncing the session's folder. The first key stays slower than in Rust red then, 107 against 63 ms.
2. **May two ideas make the first picture come sooner?** (`IDEAS.md`) Today it's there after 73 ms in the port and 58 in Rust red. Getting the plugins ready on several threads saves about 5 ms and touches nothing that saves your work. Syncing the session's folder beside other work saves up to 4.5 ms, touches crash safety, and only makes sense together with taking keys earlier (question 1). I recommend yes to the first one, after the terminals and Flare, and to drop the second one if you drop question 1.
3. **Should red wait with loading a changed file as long as you can still redo something?** If you have unsaved lines, another program changes the file, and you undo the last of your lines, red loads the version from disk at once. Ctrl-r then does nothing, because your lines are on another branch of the undo history: `u`, `g-` and Ctrl-r bring them back. Rust red does the same, so nothing is lost and nothing is different. Port agents found it with random runs. I'd leave it, unless it bothers you. If it does, please change it in Rust red too.
4. **May red take over a paste in one piece?** (`IDEAS.md`, "Look only for the end of a paste") Today it checks after every byte whether the paste is complete. That's up to 18 of the 28 ms for 1 MB, and nothing that one notices for a few lines. The risk is small: the same text has to arrive in the same way, and new tests and a review by another model would check that. My advice is yes, but it can wait.
5. *Answered: yes, see "Decided" below.*
6. **May `red --resume` open the newest texts even if only their undo history is broken?** Today both editors then go back to the older recovery copy, and what was typed since is missing. The port would open the newest texts, say that undo is gone for that file, and keep the damaged copy. For that, two tests that come from Rust red have to expect the newest text instead of the older one, in twelve cases. The known cause gets repaired anyway (undo in Insert mode), so this is a safety net against mistakes that nobody knows yet, and for sessions that already have it. My advice is yes. Since then, Rust red has a repair that does the same. It's finished but not published, and its complete checks are still running. If the user publishes it, the port follows with the next pin, and this question is settled.
7. **May a plugin's edit while the user types behave differently from Rust red?** Today, in both editors, the cursor stays in its column when a plugin inserts text before it, so the next letters land in the wrong place, in the worst case in another line. One `u` takes back the plugin's edit and the letters typed before it. The port would let the cursor follow its text, and give the plugin's edit an undo step of its own, as it will for an agent's edit. For that, two recordings from Rust red (`edits_while_typing` and `undo_after_typing`) have to expect something else. My advice is yes. Until then, it stays as in Rust red.
8. *Answered: yes, see "Decided" below.*
9. *Answered: yes, see "Decided" below.*
10. *Answered: yes, see "Decided" below.*
11. *Answered: yes, see "Decided" below.*
12. *Answered: yes, see "Decided" below.*
13. *Answered: yes, see "Decided" below.*
14. *Answered: yes, see "Decided" below.*
15. *Answered: yes, see "Decided" below.*
16. *Answered: yes, see "Decided" below.*
17. *Answered: yes, see "Decided" below.*
18. **May six of red 0.18.1's own recordings expect something else at their last step?** They're the ones named `a_key_that_only_joins_lines_ends_visual_mode_too`, and they end with `gv` after lines were joined. Rust red then selects the whole joined line, the port only the text that was selected before, as Neovim does (`PLAN.md`). It's the difference that the port already has today. My advice is yes: all steps before the `gv` get compared as usual, and the last one with Neovim's selection. If you say no, the port selects the whole line, as Rust red does. It's only needed for the move to 0.18.1.
19. **May `red --resume` try again after it ended early, and then show your text plainly?** Today, if red is killed while it restores a crashed session, the next `--resume` opens an older snapshot. What you typed after that snapshot, normally up to five seconds, is only in an archive on the disk. And if the text itself ends red at the first picture, each `--resume` can end again. I'd change two things:
    - **One more try:** the next `--resume` repeats your newest edits again. Only if that ends twice in a row do they go to the archive.
    - **A careful start:** if restoring worked but the first picture ended red twice, red shows your newest text without colors, diagrams, pictures and plugins, and says so.

    For that, red writes a small new file beside the session, which older packages should ignore. That gets tested with them. A text that ends red then does so once more than today, before it's shown plainly. My advice is yes, for the twenty-second package. Rust red has no such record of each key, so it's a decision of the port alone.

## I'd do it like this unless you object

**The twentieth package**
- **Mermaid diagrams: count the work instead of the time.** Rust red stops drawing after 200 ms. The port would count its steps and stop after a fixed number of them, chosen so that it takes less than 200 ms on this Mac. Then the same file looks the same on every computer. A diagram that needs more stays visible as source text, as in Rust red.
- **A Mermaid diagram that would lose something stays source text,** and red says what would be missing. Of 2,800 ordinary diagrams, that's 629: none of the sequence and Git diagrams, but about every third flowchart, class, state or ER diagram. It goes away as merman's own way of drawing arrows comes in.
- **Six of the readers for Mermaid stay simpler than merman's for now:** flowchart, class, state, block, architecture and C4. The valid diagrams that we tried are read right, but of the invalid ones, the port draws some that Rust red refuses. Porting them exactly is about 13,000 lines of Rust more, and I'd decide that after the arrows.
- **Helix mode: `:earlier 3` goes back three steps.** Rust red only goes back one, whatever the number is.
- **Helix mode: a click into another window while typing.** Rust red ends there. In the port, you go on typing in the other file, and each file gets its own undo step.
- **Searches: `.*foo|.*bar` finds the first half first.** In `a foo bar`, `s` in Helix mode selects `a foo` and ` bar` in the port, as Perl's rules say. Rust red selects the whole line, because of a mistake in Rust's regex library. It takes two halves with the same start, and a start that can have several lengths.
- **`:!` and filters: Ctrl-c also stops a program that the command left behind,** as long as it still holds the output. Rust red ignores Ctrl-c then, and only quitting ends the wait. The port has always done it this way.

**The beta**
- It comes as a package, not as a build on your Mac as `PLAN.md` says.
- On macOS it needs version 15 and an Apple processor. Blood can't build for Intel Macs.
- `red-blood --version` keeps saying "red 0.17.0 (red-blood, beta 1)".
- The first start says "Install plugins and packs again". Rust red has nothing like it. The longer text was cut off in a window of 80 columns.

**New differences from Rust red that would stay**
- **After `VjI` and a click into another file in Insert mode,** Escape types nothing for the other lines any more. Today both reds put text into the other file that nobody typed there (`BUGS.md`). The other lines of the first file stay without the text. They do now as well, except if you go back to the first file before Escape: today they get it then, and after the repair they don't. It comes after the nineteenth package.
- **Suggestions that arrive while the window changes its size** appear right below the cursor. Rust red leaves the list three rows away.
- **`]f` after an edit in code with syntax errors** can go to a slightly different place. The port updates one syntax tree per file (improvement 15), and Rust red parses the whole file again for each jump. In a file that was just opened, both agree. You accepted the same for colors and indents.
- **Linux: a file on another drive where you may not create a trash folder** stays, with "Permission denied". Rust red now copies it to the trash in your home folder, and a change made meanwhile can get lost.
- **Flare, not in the beta:** if you ask Flare for a code action and no language server is running, Flare's window stays at the bottom in the port. In Rust red it jumps to the top. The recording `lsp_code_action` shows it, and it gets a row in `later.tsv`.
- **Terminals, not in the beta:** if red closes a terminal whose program it may not end, such as `sudo`, text that the program hasn't read yet is lost. Rust red still delivers it. That's rare, and waiting would hold up closing.

**With red 0.18.0**
- **"What's new" leaves out "See more Mermaid diagrams",** its fifth story, because the port doesn't have Mermaid diagrams. The other stories stay.

**Kept texts and deleted files** (Rust red does the same in both)
- **A file that another program deleted** gets the mark `[DELETED]`, and `:q` closes it without asking if you hadn't changed it. Only a file that red itself removes counts as unsaved.
- **After `red --resume` and `:q!`** the next `red --resume` offers the same session again, before older ones. Remembering that would need a new note in the session's folder, so I'd leave it for now. It's the same after you delete a text without a name on purpose, once for each old session that has it.

**After the beta**
- **The licences of Ghostty's library go into the package** when the terminals get connected. By our reading, all of them only ask that their text comes along. One thing for you to know before a public release: the library contains a list of 297 characters that Ghostty took from a file of kitty's documentation, and kitty is under GPL 3. The file says it's an excerpt of Unicode's own data, whose licence is included. I see no problem in it, but that's a judgement, not legal advice. Rust red uses the same library, so it's the same question there.
- **Blood stays at 0.0.22 for the beta.** 0.0.21 and 0.0.22 can compile one kind of nested loop wrongly (Blood's PR #4872, fixed in 0.0.23). Port syntax searched all the code of the beta de4e223b for all three platforms, and no loop in it is compiled that way. The same check runs before every package. The move to 0.0.23 comes afterwards as work of its own, because it has other breaking changes.
- The terminals come next. They're the largest part still missing, and only a try by hand shows what recordings can't.
- The port fixes a bug that both have: in Markdown, text below a code block can get the color of code after scrolling up (`G` and three times Ctrl-U in a window of 80x24).
- **A plugin's program that can't be started** doesn't need the repair that stood here. Port plugins tried it in both editors: a missing program, or one that isn't executable, gives the same notice, and the rest of the key runs. Only rare cases differ, such as a program for another processor: the port first says "is starting" and then drops the rest of the key. Nothing gets lost.
- Quitting keeps saving the settings and then the session. Doing both at once would save up to 10 of 65 ms (estimate) and touches crash safety.

## Decided

On 2026-12-31, in the afternoon, by you directly:

- **The nineteenth package goes to you exactly as it was tested: yes** (question 15), without Helix mode and Mermaid diagrams, although it isn't in `main` in that form. The twentieth joins them.
- **320 recorded conversations with Claude Code change: yes** (question 16). In `claude_sessions.jsonl`, one settings request gets added before each message, 1,473 in all, and the later request numbers move on. Nothing else changes, and a script checks that.
- **The port gets merman's own way of drawing arrows: yes** (question 17), and its layout where the comparison needs it. Port plugins builds it on a branch of its own, and no package waits for it.
- **Mermaid diagrams are off by default in `main`: yes,** until they're right. `markdown_mermaid = true` or `:markdown-mermaid` still switches them on.
- **The repairs for the Mermaid crashes and for Helix's `]g` get pushed before a package has them: yes.**

On 2026-12-31, through your other Claude session:

- **The port follows your Claude Code rules for `Bash` in red's terminals: yes** (question 9), as red 0.18.1 does. It comes before the move to 0.18.1, as a package of its own.
- **Recordings may change where red itself changed between 881ac1915 and 0.18.1: yes** (question 10). Each reason gets a commit of its own. Never because the port fails a recording. The move comes after the nineteenth package is merged and after question 9's package. The complete round on Linux arm64 with Flare follows after that.
- **"What's new" gets a headline of the port's own: yes** (question 11). "Your unsaved text comes back", and below it "After a crash, Red tells you about unsaved text. Agents see a terminal only when you share it, and detached sessions end cleanly."
- **Typing at the end of very long lines gets faster: yes,** in the twentieth package. Port speed builds it.
- **The test "a step of an agent, seen from two windows" expects only your own line: yes** (question 12). You select line 3, and an agent puts two new lines right above it and removes the first line. `:'<,'>` then reaches only line 4, as in Neovim, instead of lines 2 to 4. It holds for the two places in this test.
- **One recording gets another cursor position: yes** (question 13). It's row 239, step 12 in `red/editor/fixtures/agent_servers.jsonl`, column 0 instead of 6, and only this number. After an agent's rename while you type in front of the word, the cursor is still in front of it, as in Neovim. With the pin that contains red's pull request 677, the row gets recorded again.
- **The exception for two recordings of blocks stays: yes** (question 14). It's the last step of `comment_and_change_case_of_a_block` and `comment_and_replace_a_block` (`red/fixtures/next/block_start.jsonl`). After `U` or `r` on a block, `gv` selects the same block again, as in Neovim.
- **Two small steps make text with characters such as `é` faster: yes** (question 5). Port speed builds them on a branch of its own, with numbers before and after.
- **Two of those ten recordings, `random_completions_15` and `random_completions_46`, get another cursor position: yes,** one column further left after Escape, as in Rust red after Escape and `u`. The text stays the same. It's on `edits-while-typing` and holds for exactly these two.
- **The mistakes that Rust red has too get repaired there: yes.** Your other session has sent the list, so nothing is left to do here.
- **Mermaid diagrams and Helix mode come from the user,** on `mermaid`, `helix`, `integrate`, `harden-mermaid` and `harden-helix`, with worktrees in `.jobs/harden*`. Nobody here touches them or plans either one. `integrate` gets merged only when the user says so, after a full review and all complete checks.

On 2026-12-30, in the session of the trial ("do it"):

- **The port moves to Blood 0.0.28: yes.** It's a pull request of its own after the fifteenth package is merged, with the Linux tests first. The trial's results are in `UPGRADES.md`.

On 2026-12-30, in the same session:

- **Ten recordings with an undo while typing have the port's own values from that undo on** (question 8). The user said yes on 2026-12-30 at 16:34, in the session "Blood 0.0.28 trial". It holds for exactly the ten in `red/fixtures/next/undo_while_typing.jsonl`, and nothing else. They stay unchanged in `completions.jsonl`. The list goes away once the pinned red has its own repair, which 0.18.1 doesn't have.

On 2026-12-28, in the evening, through your other Claude session:

- **Counting characters such as `é` and emoji in groups: yes** (first idea in `IDEAS.md`), as a step of its own. Before the merge: the new counting compared with the old one on many random texts, the recordings, a review by another model, and numbers before and after. Plain text mustn't get slower. The second idea there, sending the answer before the background work, wasn't part of it.
- **`tools/check-unsaved` may change: yes,** in a commit of its own. It may wait until red has noted a save, and a new scene ends red just before that note and requires that no text is lost. The new scene has to fail with a copy of red that loses text.
- **Blood 0.0.26 gets skipped, and the port stays on 0.0.25.** The branch `blood-26-trial` with its notes and the installed version stay for comparison. The lists of packages that newer versions ask for still go into `main`, tested with 0.0.25.

On 2026-12-28, about 13:00, through your other Claude session ("Yes to all 5 questions"):

- **The smaller recovery copies may go into `main` with the tenth package: yes** (improvement 35).
- **Four changed checks may go into `main`: yes.**
  - `tools/crash_start.py`: after a crash and a later `:q!`, `red --resume` has to show the text of the crash, and the discarded text must still be in its own session.
  - The test of the start in `red/startup_tests.blood`: if the session's folder is gone, red starts in the current one.
  - `tools/crash-red`: its ordinary error now needs both folders to be missing. What it expects stays the same.
  - `taken_over` in `tools/check-sessions`: another version of the port reads the journals, so none is set aside. Beside Rust red that's still expected.
- **The crash search for red's start may wait until red has handled all keys: yes.** `tools/crash-red --start` then kills red only once the marks say so. A key that red had finished and that doesn't come back must still fail. It comes in a commit of its own and doesn't hold up the tenth package. The numbers are in `IDEAS.md`.
- **The port moves to Blood 0.0.25 before the first beta for others: yes,** if the Linux round passes. It's a step of its own after the tenth package, with one complete round, so that a mistake can be traced to it. The new pin of red stays apart from it. Port core decides the order: first Blood, then the pin.

On 2026-12-28, just after midnight, through your other Claude session:

- **The next pin may be red 0.18.1 instead of 0.18.0: yes,** if it's out by the time the ninth package is done. It's planned for Tuesday, 2026-12-29, and all its pull requests are merged (red's `main` is at b4459e206). If the ninth package is done first, it doesn't wait for 0.18.1.
- **Two checks may expect the new line "Enter  Take or return control" in the list of keys after Ctrl-w: yes.** They are step 4 of the recording `prefix_shows_its_keys` and one step in `tools/compare-terminals`. Both expect exactly the lines that red's `main` draws there, and both have to fail once the pin has the line itself. The branch is `list-of-prefix-keys`. It gets merged after a review and doesn't restart the ninth package's complete round.
- **Mistakes that Rust red has too** went to the session that repairs red, through your other Claude session and without mentioning the port. Before 0.18.1 it repairs two in the check of Claude Code's `Bash` rules: nested commands that keep it busy practically forever, and commands written with capital letters. Red that goes on without its terminal comes after 0.18.1. For options before `push`, files attached to options and `grep -r`, it first looks at what Claude Code's documentation says. **The next pin is then the 0.18.1 with these repairs.** Nobody here writes to that session.

On 2026-12-27, through your other Claude session:

- **The two crash searches may tell "lost work" apart more exactly: yes to both** (`crash-red-differences` 52e0eaae and `finished-keys` ed383ed4). `tools/crash-red` types the same keys into the port again and only says "lost work" if the port's own texts differ. Other differences still end the run with an error unless somebody names the seed. `tools/crash-files` sees from marks in a copy of red which keys were really finished. Both still kill red at any moment. They go into `main` with the next bundle after Flare.
- **The complete CI run uses one machine with 16 processors for the editor's tests instead of two, and builds the two players for recordings each time: yes to both parts.** It comes with Flare's pull request. An ordinary PR stays as it is.
- **The recording `a_program_returns_other_bytes` may be made again with Rust red: yes.** Its stand-in for a formatter reads the text before it ends. What red is expected to do stays the same, in a commit of its own with the reason (b84bec4b). It comes with the next bundle after Flare. On a Linux machine under load, the old one failed 22 of 2,000 times and the new one never. On the second Mac, neither fails.
- **Flare gets switched on: yes** (2026-12-27, about 21:30), as `BEFORE-FLARE.md` describes it. The yes covers three things:
  - the two commits of the switch, with red's own repair #643
  - the palette's recording, made again from Rust red with all 122 commands, in a commit of its own with the reason
  - one exact exception in a test, for the newer sentence when Codex is missing. It ends when the port follows red 0.18.0.

  Flare comes with the ninth package, together with the repairs for mentioned terminals, and the complete tests run on that one final commit.
- **Before anybody gets a package for Linux on arm64,** a complete round has to pass there with Flare in it.
- **Which message shares a terminal with an agent gets repaired in Rust red too: yes, for 0.18.1.** Port agents describes the mistake to the session that repairs red. Nobody here changes red. If 0.18.1 solves it differently, the port follows it later.
- **The next pin is red 0.18.0,** once Flare is switched on: tag `v0.18.0`, commit 1e992cf47. Changed on 2026-12-28, see above.
- **The seventh package (0ab643f3) wasn't installed.** It stays as the build that Flare's switched-off state was checked with. The user has the eighth (77acd65e) since the evening of 2026-12-27.
- **While you're at this Mac,** only small tests run here. Anything big (complete rounds, container runs, package builds, anything above about 10 GB) goes to the second Mac or waits until you're away.
- **The try with the real Claude Code** may go on now, with the limits from 2026-12-26 below and the three messages that are left.

On 2026-12-26:

- **One try of the agents' terminals with your real Codex and Claude Code: yes** (late in the evening, through your other Claude session). Port agents does it once, after `terminals-connect` is in `main`, with at most six messages for both together, in a throwaway folder with made-up files and with a home of its own for red. Nobody reads or changes anything in `~/.claude` or `~/.codex`, and no keys, tokens or account names get into recordings, logs or commits. Every permission or trust question stays with you, and the try stops there.
- **Paid CI runs only after everything has passed locally** (in the evening, through your other Claude session). `PLAN.md` has the rules under "A paid CI run only starts once everything has passed locally".
- **Ordinary PRs only pay for the small job: yes** (later that evening). The editor's tests run in the CI before each beta or release, and for a PR with the label `complete run`. Before that, the Linux container had shown that it can stand in: the first complete run took 73.5 minutes, all 1,537 editor tests passed with at most 21.7 GB, and only `red/update` fails there, because red publishes no updates for Linux on arm64.
- **A file that you delete while it's open counts as unsaved: yes,** as in Rust red now (#642). The port follows red's fix, and the recording `changes_of_open_files` was made again with it.
- **A snapshot has an unchanged file's text only once: yes** (in the afternoon, through your other Claude session: "Let's apply the idea, it's cool."). Port speed builds it now on a branch of its own, and it goes into `main` after the beta, between Flare and the terminals. Your conditions are in `IMPROVEMENTS.md`, number 35.
- **All the open questions of the morning: yes** (about 13:30, through your other Claude session).
  - **The beta is only for you for now.** Signing, a public download and the public repo can wait.
  - **The Linux packages get built once** in the private repo, up to 30 minutes each. Nothing gets published.
  - **The beta for Linux x86-64 may need AVX2.**
  - **Flare may be tried with the real Claude Code and Codex:** a few short questions about a test file, in a scratch folder. No other settings or logins get touched. If Claude Code's trust question appears, we stop.
  - **The jail:** a look at the names of the credentials, never the values, and no change. The folder `worktrees/red-port.plugins-registry-rpc` could go if all of it is in Git. It was, and it's deleted.
  - **The second Mac:** the listed folders in `~/port` go while nothing runs there. Later, `big/.blood/store-main` alone whenever less than 150 GB is free. Nothing outside of `~/port`, and each path gets checked right before.
  - **Eleven recordings may go into `later.tsv`.** The ten that count commands come off again when terminals and Flare are both in `main`.
- **The port may take keys while it writes its first recovery copy: yes, after the beta.** You know the price: a crash in that short moment can lose what was just typed. With a small file, the first key should then work after about 79 ms instead of 107 (an estimate, Rust red needs 63), and with 60 MB after about 100 instead of 293. The conditions: a review by somebody other than the author, crash tests in `tools/crash-red` that hit exactly this moment, nothing that was on disk before gets lost or damaged, a later crash recovers as today, and the release notes say what changes.
- **With the terminals, one test run in the CI may use up to 24 GB** instead of 20, decided by the user's other Claude session, which had set the rule before it ("smaller groups instead of a higher limit"). The groups are as small as is sensible, and the machines have 64 GB. On the Macs the limits stay. Runs at the same time have to fit together, so at most two. If a group goes above 24 GB, its cause comes first, not a higher limit.
- **What the port answers differently with the new pin** (red 881ac1915, commit 89680d16), yes to all five:
  - 15 sessions wait for Flare and terminals, because the palette counts 122 commands in red and 119 in the port. The tests name the three missing commands and the three missing settings.
  - Six new sessions with Helix mode are left out.
  - Three Copilot sessions waited for Flare, because red writes `guide_greeted` into its settings. On `flare` the port does too, so they pass and left `later.tsv`.
  - Four sessions that copy a line with an action are played with keys (improvement 9).
  - In three sessions the port keeps its own answer: the colors of typed stars in Markdown (improvement 14), another first row for the same screen, and where the last selection began after a `.` that changes nothing.

On 2026-12-25:

- **Red's own `LICENSE` (MIT)** is in the root of the port.
- **Escape cancels a count that you've started,** in Rust red from 0.18 on and in the port. `2`, Escape, `dd` deletes one line, as in Neovim. It comes with the next pin: the behavior and the tests from Rust red, and a commit of its own for the recordings that this rule changes, and only those.
- **The terminals use Ghostty's own C library, `libghostty-vt` 1.0.1,** the version that Rust red uses, without the Rust packages around it. The code comes after the pin and PR 31. Your conditions:
  - **macOS:** the finished library from the official release, checked against its SHA-256. No Zig on your two Macs.
  - **Linux:** built from the official source archive with Zig 0.17.1, in the CI too. The CI's action is pinned to the same commit as in red: `mlugg/setup-zig@d1434d08867e3ee9daa34448df10607b98908d29` (v2.2.1).
  - Addresses and SHA-256 sums are in one file, and a wrong sum stops the build with a clear message.
  - Ghostty's MIT licence goes with the port's third-party notices.
  - The yes covers this library and Zig in the CI. Any other dependency needs a new question.
- **The finish line:** a beta without terminals and Flare, then both of them, then speed. The next pin is a commit on red's `main` that you name, not a release. See `PLAN.md`.
- **The live test with the real Codex and Claude Code** may run.
- **`:s foo` stays as it is,** in Rust red and in the port. It saves the text to a new file named `foo`.
- **Old recovery folders without a lock:** the port deletes them as Rust red does, with exactly its conditions: from before 0.17, more than 30 days old, and no unsaved work. In doubt, a folder stays. Only in the port's own folder, never in the one that Rust red uses. Port catch-up does it (W23 of `CATCHUP.md`).

On 2026-12-24:

- **Four recordings for `later.tsv`:** yes to all. Two drew Markdown tables and pass by now, so they never got in. `comment_templates_follow_the_active_language-6` opens a Husk file, which the port leaves out, and in `damaged_reports` Rust red keeps reading a language server that it says has stopped. Both are listed as "never".
- **The 51 sessions with `photo.jpg` or `gray.png`** may be recorded again with the corrected JPEG decoder, only in the recorder's copy of red. `gray.png` stays a 16-bit picture, so that something tests those.

On 2026-12-23, during steps 3c and 3d:

- **The public repo `fcoury/red-blood-libs`** gets one commit with the 727 files of the reviewed copy (`76b7862`), with three comments changed. Every later push needs your OK.
- **A full disk during a save** leaves the old file whole. A test fails the write at every step, and Ada reviews it.
- **Red's older actions behave like the keys** (improvement 9). The 47 recordings get new expected values in a commit of their own, checked against Neovim where it applies, and listed at the next stop.
- **The last 38 Helix recordings** are marked as left out, each with that reason, unless one checks something that isn't about Helix.

On 2026-12-23, after step 3b:

- 3c may start, and 3d may follow without another stop.
- A count before Ctrl-Z suspends only once.
- Two ideas get built, each in a commit of its own that lists the recordings and random keys it changes: the search preview that stops at the first match, and scroll margins limited to half the window. Random keys in red's own tests come later, as a change in red.
- The public repo gets only the libraries, for now without `red`.

On 2026-12-23 you said yes to all six questions from phase 2:

1. `require` may stop with a clear error inside a `table.sort` or `string.gsub` function.
2. Two recordings of Lua errors were corrected.
3. The port searches the workspace without an index, unless searching feels slow.
4. An `excludesFile` with a space in its path counts, and one recording was corrected.
5. Correcting a wrong expectation of my own in `pkg/cmark` was fine.
6. A public repo, `fcoury/red-blood-libs`, may hold one fresh commit with `pkg`, `vimlet`, `red`, `third_party`, `tools/linux`, `tools/limited`, `tools/check-tty` and the workspace files, under the MIT licence and with GitHub's noreply address. You see the final list of files before the first push, and I ask before every later one.

Also decided that day: only a line feed ends a line (improvement 32), and a color such as `#1éé1` gets reported as invalid.
