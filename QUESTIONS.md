# Questions for the next stop

As of the morning of 2026-12-26. Eight need your answer, the ones for the beta first. Everything else is below as "I'd do it like this unless you object".

## Please decide

For the beta:

1. **Is the beta only for you for now?** Then these can wait: where releases come from, who signs them, the second push to the public repo, and where people report problems. A new version gets installed by hand until then, because `:update` needs an address and a key. I recommend yes.
2. **May the build of the Linux packages run once in the private repo?** It's `packages.yml`, for x86-64 and arm64. It publishes nothing and stops after 30 minutes each. I recommend yes, otherwise the beta stays on macOS, whose package is there already.
3. **May the beta for Linux x86-64 need a processor with AVX2?** Rust red doesn't. I recommend yes, and before the release we measure what it costs to go without.

For the terminals and Flare, whose pull requests wait only for this:

8. **May eleven recordings go onto the list of known differences, `red/fixtures/later.tsv`?** I recommend yes. The suite fails without them.
    - **Ten only count the commands in the palette.** Rust red has 122. The terminals' branch has 121 without Flare's command, which is the one recording `a_dialog_over_a_terminal`. Flare's branch lacks the terminals' commands, and that's nine. With the terminals' row, one test also expects 36 recordings instead of 37, until Flare is in. These ten rows go again once both are in `main`, because the suite fails on a listed recording that passes.
    - **One is a visible difference that stays for now:** `lsp_code_action`, explained below under "New differences".

For later:

4. **May Port catch-up try Flare with your real Claude Code and Codex?** That's a few short questions about a test file, with your accounts. So far only a stand-in answered. I recommend yes, because nothing else shows whether Flare really works.
5. **May two ideas make the first picture come sooner?** (`IDEAS.md`) Today it's there after 73 ms in the port and 58 in Rust red. Getting the plugins ready on several threads saves about 5 ms and touches nothing that saves your work. Syncing the session's folder beside other work saves up to 4.5 ms, touches crash safety, and would come together with taking keys earlier, which you've approved. I recommend yes to both, after the terminals and Flare.
6. **Two things in the jail:**
    - **May I look at which credentials the Codex workers can see there?** Only at the names, never the values. Codex warns: "This command will run with unmasked credentials." I recommend yes, before the next big round of jobs. Any change there stays with you.
    - **May I delete the leftover folder `worktrees/red-port.plugins-registry-rpc`?** A stopped job left it behind. I recommend yes, after a look inside.
7. **May I clean up the port's folder on the second Mac?** 240 GB were free there at 9:51, and about 90 GB of ours can go. Everything in the list can be built again, and all of it is in `~/port`. I recommend yes to both:
    - **Now, about 90 GB:** Blood's build store `big/.blood/store-main` (75 GB), Rust red for recording in `big/.rust/on-main` (11 GB), an old build in `big/.rust/red-plain/target` (2 GB), and about 1.3 GB of logs and old builds that the six sessions listed in their status files. The first test runs after that take 2 to 6 minutes longer.
    - **Later, the store alone,** whenever fewer than 150 GB are free. It grew by 75 GB in under eight hours, and Blood never makes it smaller by itself.
    - I'd only do it while nothing runs there. Blood's own command, `blood cache prune`, is no better: it leaves out 19 GB, and it also deletes from `~/.cache/blood`, which isn't ours.

## I'd do it like this unless you object

**The beta**
- It comes as a package, not as a build on your Mac as `PLAN.md` says.
- On macOS it needs version 15 and an Apple processor. Blood can't build for Intel Macs.
- `red-blood --version` keeps saying "red 0.17.0 (red-blood, beta 1)".
- The first start says "Install plugins and packs again". Rust red has nothing like it. The longer text was cut off in a window of 80 columns.

**New differences from Rust red that would stay**
- **Suggestions that arrive while the window changes its size** appear right below the cursor. Rust red leaves the list three rows away.
- **`]f` after an edit in code with syntax errors** can go to a slightly different place. The port updates one syntax tree per file (improvement 15), and Rust red parses the whole file again for each jump. In a file that was just opened, both agree. You accepted the same for colors and indents.
- **Linux: a file on another drive where you may not create a trash folder** stays, with "Permission denied". Rust red now copies it to the trash in your home folder, and a change made meanwhile can get lost.
- **Flare, not in the beta:** if you ask Flare for a code action and no language server is running, Flare's window stays at the bottom in the port. In Rust red it jumps to the top. The recording `lsp_code_action` shows it, and it gets a row in `later.tsv`.
- **Terminals, not in the beta:** if red closes a terminal whose program it may not end, such as `sudo`, text that the program hasn't read yet is lost. Rust red still delivers it. That's rare, and waiting would hold up closing.

**After the beta**
- **The licences of Ghostty's library go into the package** when the terminals get connected. By our reading, all of them only ask that their text comes along. One thing for you to know before a public release: the library contains a list of 297 characters that Ghostty took from a file of kitty's documentation, and kitty is under GPL 3. The file says it's an excerpt of Unicode's own data, whose licence is included. I see no problem in it, but that's a judgement, not legal advice. Rust red uses the same library, so it's the same question there.
- **Blood stays at 0.0.22 for the beta.** 0.0.21 and 0.0.22 can compile one kind of nested loop wrongly (Blood's PR #4872, fixed in 0.0.23). Port syntax searched all the code of the beta de4e223b for all three platforms, and no loop in it is compiled that way. The same check runs before every package. The move to 0.0.23 comes afterwards as work of its own, because it has other breaking changes.
- The terminals come next. They're the largest part still missing, and only a try by hand shows what recordings can't.
- The port fixes a bug that both have: in Markdown, text below a code block can get the color of code after scrolling up (`G` and three times Ctrl-U in a window of 80x24).
- The port gets repaired where a plugin's program can't be started. If a key of yours runs such a command and then does more, Rust red does the rest and the port drops it. Nothing quits or gets lost.
- Quitting keeps saving the settings and then the session. Doing both at once would save up to 10 of 65 ms (estimate) and touches crash safety.

## Decided

On 2026-12-26:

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
