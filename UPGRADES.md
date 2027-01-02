# Moving to a newer Blood

What we learned from each new version, so that the next evaluation can start here. Mistakes in Blood itself are in `BUGS.md`.

| | 0.0.22 to 0.0.25 | 0.0.25 to 0.0.26 | 0.0.25 to 0.0.28 |
|---|---|---|---|
| State | moved on 2026-12-28 (PR 52) | tried on 2026-12-28 and skipped, the port stays on 0.0.25 | tried on 2026-12-30, and the user said yes to the move on the same day |
| Refused by the first `blood check` | 170 definitions | 658 definitions, 692 of 695 messages about packages that aren't listed | 3 definitions |
| Source changed by hand | about 32 files | 7 files, 15 lines | 3 files, about 15 lines, and one test helper moved |
| Changes that nothing refuses, and that needed a repair | 3 | none found | 1, the completion scripts |

## How to try a version

1. Make a worktree and a cache folder (`BLOOD_CACHE_DIR`) of its own. Don't change `~/.blood/default`.
2. Put the version into `workspace.blood`, run `blood pkg update`, then `tools/declare-packages`.
3. Run `blood check --all-errors`. Before changing code, try whether the older version accepts the new form too. Then the change can go into main before the move.
4. Look for changes that nothing refuses: read `UPGRADE.md` and `api-diff.txt` of the release, compare the sources of the parts of `std` and the packages that we use, and run the same program with both versions.
5. Try the mistakes in `BUGS.md` again. Ways around them may be able to go.
6. Run every test, also those right in `red/` (`blood test red/*_tests.blood`). `blood test` with each package's folder leaves them out.
7. Run `blood check` before any tests if the cache is empty.
8. Build the finished program before anything long runs. `blood check` and `blood lint` don't notice if code outside of tests uses something from a test file.

## 0.0.30

**Tried on 2026-12-31 and 2027-01-01, branch `blood-30-trial`.** 0.0.29 was tried first, and 0.0.30 came out in the middle of that. It only repairs mistakes and changes no public signature, so the big runs were done with 0.0.30 only. Nobody has moved yet.

**It builds after one change,** and 0.0.28 accepts it too: whoever reads or writes a file that red was given (`/dev/fd/3`), watches files or gives back a lock has to declare `std.os.Libc`. `Buffer` does the first, so it reaches 46 signatures and 2 tests in 22 files. No other line changes (branch `declare-libc`, 8d800223). The rule is new in 0.0.29.

`blood lint` gives 15 new hints, `omitted_default_field`, and still ends with 0.

**It behaves the same.** All on b7e47afa, which is main c5ab7938 with that change and the new packages:

| What | Result | Cache |
|---|---|---|
| `blood check` | nothing refused | empty |
| Tests of all packages | 4,064 run, 0 failed | the trial's own |
| The editor's tests | 1,845 run, 0 failed | a new store |
| All recordings, and those with plugins | 3,679 and 454, line by line as with 0.0.28 (c30d6ef6) | the trial's own |
| Recordings with terminals and Flare's | 145 and 113, all pass | the trial's own |
| Finished program: `check-editor`, `check-tty` | 62 of 62, 25 of 25 | |
| Finished program: `check-sessions`, alone and both ways with c30d6ef6 | pass | |
| `crash-red`, `--start`, `check-recovery` | 200 crashes and 278 checks, 0 failed. Only the known seed 80 differs from Rust red | the trial's own |
| Completion scripts, 500 command lines, watched files | the same as c30d6ef6 | |
| 17 zip archives, 16 of them unsafe | the same 16 are refused, with other messages | the trial's own |
| Seven programs that compare numbers, texts, JSON and regular expressions | the same lines as with 0.0.28 | the trial's own |

**Builds are a little faster,** measured on the second Mac (M3 Max) with the same source, one version after the other and nothing beside them. `n` says how many runs, without it it's one:

| | 0.0.28 | 0.0.30 |
|---|---|---|
| Release build from nothing (n=2) | 103 s, 17.8 GB | 91 s, 17.1 GB |
| Release build after a small change (n=2) | 25 s, 5.3 GB | 20 s, 5.4 GB |
| Release build without a change (n=2) | 6.7 s, 5.5 GB | 6.0 s, 5.4 GB |
| `blood check` after a small change | 20 s, 4.5 GB | 18 s, 4.0 GB |
| Tests: pickers and theme browser | 60 s, 19.3 GB | 58 s, 18.3 GB |
| Tests: comments, macros, shortcuts, substitute | 46 s, 17.5 GB | 45 s, 17.5 GB |
| Tests of `red/detach` | 48 s, 14.0 GB | 48 s, 13.0 GB |
| Tests of `red/terminal_recordings` | 42 s, 13.1 GB | 41 s, 12.5 GB |
| The finished program | 45.5 MB | 43.5 MB |
| Quitting, in the middle (n=60) | 81 ms | 79 ms |

Two parts of the measurement are missing, because the disk got too full: short repeated runs of `blood test` after a comment or no change, and `blood test --list`.

**The finished program is as fast as before.** `tools/time-red` played 32 scenarios with both builds in turns, 5 rounds each: 1.00 in time and 1.01 in instructions over all of them, where more than 1 means that 0.0.30 is better. Saving the session twice with 60 MB of text took longer with 0.0.30 in all 5 rounds (0.85 in time, from 0.80 to 0.98), with the same number of instructions. Over 20 more rounds it was the same (0.99, from 0.88 to 1.18), so that was chance.

### What changes without a word from the compiler

| Change | What it means for us |
|---|---|
| With an empty cache, `blood test` refuses tests that use helpers of another package, until `blood check` has run once | 0.0.28 runs them right away. Tried with `red/ui`. `tools/test-parts`, `tools/check-linux` and `tools/linux/check` check first anyway, and `PORTING.md` asks for it. `tools/real-servers` does it now. The workflow `terminal-tests.yml` needs it too, and that change waits for the user's yes (branch `terminal-tests-check`). Not tried in 0.0.29. |
| A store from 0.0.28 can't be opened, and neither can 0.0.28 open one from 0.0.30. The message is `store recovery failed: DiskFault.Corrupt` | Nothing is damaged, and a new store is made where there's none. Only `tools/test-parts` uses one. It has the version in its name now (`.blood/store-0.0.30`), so the older one can go once nobody needs the older version: it takes over 10 GB. |
| `zip` checks the names in an archive by itself (0.0.29) | We only use it on Windows, which we don't build for. |
| `regex` and `watch` are largely rewritten (0.0.29) | Nothing found: see the table above. |

**Mistakes that we have ways around:** none of those tried is gone. That's 39 small examples, `LenderKilled` in `red/filetype` and the buffer that grows (`BUGS.md`).

**Stricter in 0.0.30:** a borrowed local can't be set again while something still borrows from inside it. No place of ours is refused, and 216 small forms with short texts are refused or right in 0.0.28 too. So it points to no mistake in red.

**Not tried:** Linux, Codex's jail, and long use by a person.

### If we move

- `declare-libc` goes into main before that.
- The version in `workspace.blood`, `tools/own-blood` and `tools/linux/install-blood`, then `package.lock` and `third_party/blood-packages`. All of that is on the branch.
- The commit on `blood-30-trial` for the test tools: the store's name, and a check before the tests.
- The complete round, also on Linux.

## 0.0.28

**Tried on 2026-12-30, branch `blood-28-trial`.** 0.0.27 came out a few hours before it and was skipped. The user said yes to the move on the same day.

**It builds after three changes,** and 0.0.25 accepts them too:

| Place | What 0.0.28 refuses | The change |
|---|---|---|
| `run_agent_files` in `red/editor/agent/service.blood` | `fork` with a service that a `provide` inside of the `scope` gives. This rule is new in the release notes. | The `provide` goes around the `scope`. |
| `red/program.blood` | A function that isn't `main` provides a layer that needs C code, and doesn't say so. Also a new rule. | `red.plugin.AuthorAlarm` is in the bundle `Host`. |
| `read_comment_id` in `red/editor/inline/popup.blood` | A borrowed text that later gets a new one. The rule is in the release notes, but this code was correct. | A small function and early returns. |

`blood lint` now also looks at `pkg`. It found two functions that only tests use, `parse_keys` and `StringHost.keys` in `pkg/vimlet_host`. They're in test files now. The 58 entries for packages were all there already.

**Faster and smaller,** measured on the second Mac (M3 Max) with the same source, one version after the other. Most are single runs, `n` says how many:

| | 0.0.25 | 0.0.28 |
|---|---|---|
| Release build from nothing (n=2) | 102 s, 17.5 GB | 92 s, 16.0 GB |
| Release build after a small change (n=3) | 41 s, 13.4 GB | 25 s, 4.7 GB |
| Release build without a change (n=3) | 14 s, 13.4 GB | 7 s, 4.9 GB |
| `blood check` after a small change | 27 s, 6.5 GB | 18 s, 3.8 GB |
| Tests: pickers and theme browser | 66 s, 17.8 GB | 56 s, 16.8 GB |
| Tests: comments, macros, shortcuts, substitute | 64 s, 19.4 GB | 41 s, 15.4 GB |
| Tests of `red/detach` | 59 s, 24.7 GB | 45 s, 12.4 GB |
| Tests of `red/terminal_recordings` | 52 s, 22.8 GB | 38 s, 11.6 GB |
| `blood test red/filetype` again (n=5) | 4.3 s, 1.7 GB | 3.2 s, 1.0 GB |
| `blood test --list` for one file of `red/editor` | 4.4 s, 2.3 GB | 0.5 s, 0.1 GB |
| The finished program | 45.3 MB | 42.6 MB |

**It behaves the same, but for one mistake that the trial missed:** 5,447 tests in 52 packages pass. The tests right in `red/` weren't among them. One of those failed in the complete Linux round before the move, and showed the change to the completion scripts below. The recordings give the same lines with both versions, also those that fail or wait for later work. `check-tty`, `check-editor`, `check-sessions` (also with an owner or a client from 0.0.25), `crash-red`, `crash-red --start` and `check-recovery` pass.

**The finished program is about as fast.** `tools/time-red` played 32 scenarios with both builds in turns, 5 rounds each. The start, typing and scrolling differ by less than the spread. Pasting needs a quarter fewer instructions, but the same time. Typing in a Rust file looked slower in the first 5 rounds (0.87 in instructions), but over 15 rounds it's 1.02.

**Not tried:** Codex's jail, and long use by a person.

### What changes without a word from the compiler

| Change | What it means for us |
|---|---|
| `std.cli` writes other completion scripts, and the release notes don't say so | bash, zsh and fish also offered red's own options after a command, where red refuses them. PowerShell and Elvish offered `--detach[=<SESSION>]`. Both are repaired in `red/cli/completions.blood`, with a test. Two things got better: hidden options no longer show, and fish knows commands inside of commands. The answers to 500 random command lines are the same with both versions. |
| `regex` no longer ends a repeat too early if something in it can be empty | A mistake that we have today is gone (`BUGS.md`). In 13,916 small cases 0.0.28 agrees with Rust each time. In 13,032 lines of the older comparison, only two differ, both for this reason. |
| `watch` looks up the real spelling of a name on the Mac | After `a.txt` becomes `A.txt`, a language server hears that the old name was deleted, where 0.0.25 said "changed". red itself does the same with both, with saved and unsaved text. 180 quits each took as long as before. |
| `walk` has new code for patterns | Nothing. Both versions give the same answers for 6,000 random lists of rules with 72,000 paths. The entry on braces and `private\/` in `BUGS.md` stays. |
| `zip` accepts zeros after the end of a file, and `tar` ignores the size of a symbolic link | Read, not tried. They accept more files than before. |
| C pointers with a type have to come from `std.ffi` | Nothing. Our C parts pass bytes, texts and numbers, and none uses `Ptr`, `MutPtr` or `CFn`. |
| Blood puts a folder `ffi-symbols` into the package folder (`BLOOD_PKG_CACHE`) | `tools/blood-packages` took each used copy for an incomplete one and made another, 12 MB with each run. Repaired. |
| The finished program can depend on what was built with the same cache before. We don't know whether that's new: nobody has tried it with 0.0.25 | Seen once and repeated: f08f0af4 gives another file after builds of two older commits than with an empty cache. Only the places of some C variables and thread variables differ. Whoever compares checksums builds from an empty cache (`BUGS.md`). |

The programs that compare numbers and texts (130,300 lines), Unicode characters and JSON that ends too early (5,483 lines) gave the same output.

**Mistakes that we have ways around:** two are gone.

- `blood test` no longer checks everything again at each run after a test file was removed, so nobody has to run `blood check` in between.
- Reading a big struct no longer copies it. New code needs no care for that any more. The code that we changed for it can stay as it is.

The others were tried again and are still needed: the ones for 0.0.25, for the three wrong refusals from 0.0.26, and for #717, #917 and #1610.

### The move

Besides the three changes: the version in `workspace.blood`, `package.lock`, `third_party/blood-packages`, `tools/own-blood` and `tools/linux/install-blood`. `tools/test-parts` could pack its parts tighter now.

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
