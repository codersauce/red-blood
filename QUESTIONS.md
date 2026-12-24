# Questions for the next stop

Nothing waits for these. Each has a recommendation, which the work follows until you decide.

1. **May I create the public repo `fcoury/red-blood-libs` and push the smaller copy?** It holds the libraries, vimlet and what their checks on Linux x86-64 need, without the editor. You see its file list first.
2. **May the port keep the old file whole when the disk runs full during a save?** Rust red can cut it off (`BUGS.md`, "a full disk can cut off the file you save"). The port would write the part beyond the old end first. If that fails, it removes that part again, and the old file is untouched. It costs nothing in normal saves. I recommend it. Until you decide, the port does what Rust red does.
3. **May red's older actions behave like the keys?** Improvement 9 sends every edit through vimlet, so there's one way to delete, change, yank and paste. Rust red still has a second one, which only your own key bindings, the command palette and plugins reach, and `gJ`. It differs in small ways: `x` and `dw` don't fill the register `-`, line deletes don't fill `1`, and a count on `.` after `gJ` joins too many lines. 47 recordings show such differences, and the port does what Vim does in each. They need new expected values, in a commit of their own. I recommend it.
4. **May the last 38 Helix recordings be marked as left out?** The port has no Helix mode, as you decided, and 50 such recordings are marked already. These 38 became visible with editing.

## Decided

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
