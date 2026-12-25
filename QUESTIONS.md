# Questions for the next stop

1. A second push to the public repo, once there's more to fix than the newer checkout action?
2. Where should the port's own releases come from, and who signs them? `:update` needs an address and a public key. It can wait until the port gets packaged.
3. Should Escape cancel a count that you've started to type? In Rust red it doesn't: `2`, Escape, `dd` deletes two lines, in Neovim one. The port does as Rust red until you decide. I recommend that Escape cancels it, in both. See "Escape doesn't cancel a count" in `BUGS.md`.
4. May the port get red's own `LICENSE` (MIT) in its root? The bundled queries say "see LICENSE", and that file is missing here. It has to be there before a release. I recommend yes.

## Decided

On 2026-12-25:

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
