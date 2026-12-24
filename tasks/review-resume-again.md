model: ada
effort: high
kind: review

# Review two fixes for `red --resume`

Commit `050cd76` fixes the first two findings of an earlier review. The main session wrote it. "Crash safety" in `PLAN.md` says what has to hold.

- **A `--resume` that ends with an ordinary error,** such as a missing folder or a disk that refuses the first snapshot, left the marker of a crash behind. The next `--resume` then showed the older snapshot and set the journal aside. Now such an error takes the marker back, so the next one repeats the journal. Only a crash or a trap may leave the marker.
- **An insertion that was open at a crash** was ended during the restore without a journal record. If `latest.json` was damaged later, the older snapshot couldn't repeat the edits that followed. Now the first snapshot after the resume still has the open step, and a journal record ends it.

Look for ways in which these changes lose an edit, leave the session claimed, bring back a journal that was already set aside, or keep `--resume` from ever opening the session again. The last one matters most: an error that comes from the restored text itself would now come back every time. Is there one, and would a trap have caught it before?

**How to review**

- Prove each finding with a small test or program in a scratch folder, and give the shortest way to get there. Say so when you couldn't run it.
- `red/editor/session/resume_twice_tests.blood`, `red/session/journal/read_tests.blood` and `tools/crash-red` hold the new tests. Say which mistake they'd miss.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments.
- Reply with the findings, the worst first, each with file and line. Leave out matters of taste. If a part is fine, say so in one line.
