# Moving to a newer Blood

What we learned from each new version, so that the next evaluation can start here. Mistakes in Blood itself are in `BUGS.md`.

| | 0.0.22 to 0.0.25 | 0.0.25 to 0.0.26 |
|---|---|---|
| State | moved on 2026-12-28 (PR 52) | tried on 2026-12-28 and skipped, the port stays on 0.0.25 |
| Refused by the first `blood check` | 170 definitions | 658 definitions, 692 of 695 messages about packages that aren't listed |
| Source changed by hand | about 32 files | 7 files, 15 lines |
| Changes that nothing refuses, and that needed a repair | 3 | none found |

## How to try a version

1. Make a worktree and a cache folder (`BLOOD_CACHE_DIR`) of its own. Don't change `~/.blood/default`.
2. Put the version into `workspace.blood`, run `blood pkg update`, then `tools/declare-packages`.
3. Run `blood check --all-errors`. Before changing code, try whether the older version accepts the new form too. Then the change can go into main before the move.
4. Look for changes that nothing refuses: read `UPGRADE.md` and `api-diff.txt` of the release, compare the sources of the parts of `std` and the packages that we use, and run the same program with both versions.
5. Try the mistakes in `BUGS.md` again. Ways around them may be able to go.

## 0.0.26

**The user decided on 2026-12-28 to skip it.** The next version gets a trial of its own. The move would be small, but we'd gain nothing that we noticed:

- The mistakes of 0.0.25 that we have ways around are all still there: `LenderKilled`, a value with a recursive type that counts as borrowed in generic code (hence `Storable`), a map inside of a map, a cursor that moves its own text, and the order of arguments.
- A growing buffer still needs too much memory: 112 MB for a file of 60 MB, with both versions.
- It refuses three more kinds of correct code (`BUGS.md`, "New in 0.0.26").
- Skipping costs little. The entries for packages and the 15 lines work with 0.0.25 too.

**Passed with 0.0.26:** `blood check`, `blood lint`, and 3,715 tests in 49 packages.

**Not run:** the tests of `red/editor`, `red/detach` and `red/terminal_recordings`, a release build, its size and speed, the recordings and the crash checks. They need more than 10 GB, or the finished program.

### What changes without a word from the compiler

| Change | What it means for us |
|---|---|
| `{ CONST }` in a pattern always makes a new variable, and never compares with the constant (#7118) | Nothing. No pattern in our code has one. Write `{ CONST: CONST }` in new code. |
| `wyhash` and `WyHash` give other values | Nothing. `red/plugin/workspace/word_diff.blood` and `red/editing/diff.blood` group equal lines with them within one comparison, and nothing gets stored. |
| `Pull` in `std.json` checks right after a value whether `,`, `}` or `]` follows | Nothing. In 4,872 broken texts both versions refuse the same ones, with the same message and place. In 742 of them 0.0.26 stops one value earlier. |
| Small values are no longer views in patterns, after `??` and after `?` (#9371) | Only what the check refuses: a needless `.to_owned()` on a number. |
| `Vec.cap` in the VM | Nothing. It only matters for code that runs while compiling, and we have none that uses it. |
| `zip` also accepts zeros after the end of a file | It accepts more files than before. We didn't try it. |
| `tar` ignores the size of a symbolic link | Not tried. |
| `walk` treats patterns with an escaped slash differently | Not tried. It may fix part of the entry on `private\/` in `BUGS.md`. |
| `regex` and `image` are largely rewritten | Same results in 13,032 lines of output from both versions. |
| `watch` changed | Only partly read, and the part for macOS not at all. |
| `blood` with a `--db` that isn't its own ends with 2, and `blood daemon` is gone | Nothing. Only `tools/test-parts` uses `--db`, with its own store. |

Two more programs gave the same output with both versions: 130,300 lines of numbers and texts, and one line for each Unicode character. So did 5,483 JSON texts that end too early.
