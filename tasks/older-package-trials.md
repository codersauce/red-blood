# Trials for every package that writes short snapshots

If something bothers the user, they go back to an older package. So each new package is tried with older ones, as finished programs, each with a home of its own. This holds for every package from the second step of improvement 35 on.

**The older ones:**

- **The package before this one.** That's the way back that is most likely.
- **443a92b2,** the oldest version to go back to. It stays in the list as long as somebody may go back that far.
- **288d2aac** stands for everything before 443a92b2. It has to refuse.

**What has to come out:**

| Trial | With | Right if |
|---|---|---|
| **1. Back after a crash, and a crash there.** The new package crashes in one of 12 states: with a short snapshot, an edit, a whole one behind a short one, `:w`, an undo, a second `--resume`, a change by another program. The older one opens the session, something is typed, and it crashes too. Then both open it again. 1.2 MB and 600 bytes | all three | The package before and 443a92b2 show the text and keep what was typed. 288d2aac stops with "unknown format" in each state with version 2, and no file changes. The small file never gets version 2, so 288d2aac goes on there |
| **2. Forward after a crash.** The older package crashes with unsaved text, and the new one opens it, undoes the edit and quits | the package before, 443a92b2 | The text, the undo and `:q` are right. The journal isn't set aside |
| **3. Back after a normal end.** The new package quits with the big file unchanged, and the older one runs `--resume`, also after a crash of its own with another file | all three | Its own unsaved work comes first. Without any, 288d2aac refuses the session, and the others open it |
| **4. The new package alone:** each state, also with a damaged `latest.json` | itself | Every text comes back |
| **5. Open terminals,** there and back | the package before | `--resume` brings the texts back. A terminal isn't one of them, and its program ends with the crash |

Trials 1 to 4 decide whether a package may be handed over. Number 5 only matters if the package changes terminals or sessions.

**Not needed for each package:** Rust red with a session of the port (their folders are separate in a real installation), and a session with a number that no red knows yet. Both belong to a change of the snapshot's or the journal's form. Such a change also needs new states in trial 1.

**What it takes:** on the second Mac, trial 1 took about two minutes per older version, and the script for 2 to 4 took under four minutes. They ran with limits of 10 and 14 GB and need no build besides the package.

**The scripts** aren't in the repository yet. They are on this Mac in `/Users/fcoury/code/red-port.audit/.jobs/speed/trials/`: `older.py` (1), `trial.py` (2 to 4) and `terms.py` (5). One case of `trial.py` fails because of the script: "reader beside a session of a red to come, with unsaved work of its own" looks for a folder name that is cut off on the screen.
