# Taking keys while the first snapshot is written: the order of steps

**Nothing here is built.** The user approved the change on 2026-12-26, for after the beta (`IDEAS.md`, "Take keys while the first snapshot is written"). This page is for the review before anybody writes code. All of it was read in the code of e034e5da. The times were measured on the M3 Max on 2026-12-26.

**The proposal:** an ordinary start takes keys right after the first picture. The journal's records of these keys wait in memory until the snapshot is on disk and the journal is open. Then they're written behind it, in the same order. Before red saves a file, quits or suspends, it waits for the snapshot, as it does today. It also stops taking keys if the snapshot takes longer than a second.

**`--resume` stays exactly as it is today,** and so does a session without a terminal. An ordinary start gets a new folder of its own, so nothing in the new order can touch an older session.

## Today

Each start makes a new folder, `sessions/editor-UUID`. "Main" is the thread that takes the keys, and "writer" the one that writes snapshots.

| Step | Thread | What happens | On disk after it |
|---|---|---|---|
| A | main | Make the folder, sync its parent, lock `editor.lock` | An empty session |
| B | main | Open the files, give each an ID for the journal, start the writer, load the plugins | |
| C | main | **Draw the first picture** | |
| D | main | Freeze the text, the undo history and the windows at position 0 of a new stream, and send them to the writer | |
| E | writer | Write the snapshot into a temporary file. **Sync 1** | A temporary file |
| F | writer | Rename it to `latest.json`. **Sync 2**, of the folder | **The text as it was opened** |
| G | writer | Read it back, compare it, and answer | |
| H | main | Sync `latest.json` and the folder once more. **Syncs 3 and 4** | |
| I | main | Write the journal's first record into a temporary file. **Sync 5**. Rename it to `journal`. **Sync 6**, of the folder | An empty journal |
| J | main | Open the journal, read it through. **Sync 7** | |
| K | main | Ask the writer to clean up old sessions | |
| L | main | **Take the first key.** Each action writes its record before the next key counts | Every key |

- **Steps D to J take 28 ms with a small file and 175 ms with 60 MB.** The syncs of the main thread in H to J take about 16 ms of that, with any file.
- **Keys typed during C to K** wait in the terminal. A crash loses them today, too, but red hasn't shown them yet.

## The new order

A to D stay as they are. Then the main thread doesn't wait:

| Step | Thread | What happens |
|---|---|---|
| L1 | main | Take keys, draw, and collect the records in memory |
| E to G | writer | As today, at the same time |
| H to K | main | As today, as soon as the answer is there: before the next key, and also between the actions of a macro |
| M | main | Write the collected records into the journal, the oldest first, before the next key |
| L | main | As today |

**H to J stay on the main thread.** A key that arrives just then waits up to 16 ms, once per start. Moving them to the writer would avoid that. But then the lock and the open journal have to move between threads, and those are the parts where a mistake is most expensive. I'd build it this way first and measure. My estimate of 79 instead of 107 ms is for a key that's there at the first picture, and it only needs this version.

## Rules

1. **Only an ordinary start.** `--resume` keeps waiting, also when it finds no journal to repeat. So does a session without a terminal, and a start that couldn't make its folder.
2. **The snapshot holds nothing that a record repeats.** When it's frozen, no action may be open and no record may be waiting. Otherwise a replay would do the same edit twice. Plugins can't cause that today, because their requests are only handled after L. If something is there all the same, the journal starts over first, as it does after a late start (`start_journal_over`).
3. **While the journal isn't open yet, that's no error.** Today a record without a journal counts as a failure: it warns, and tries again after five seconds (`flush_journal`, "journal is not open"). This needs a state of its own, with no warning, no second attempt and no second snapshot.
4. **A record is only dropped if the snapshot failed,** and never without the warning.
5. **Before red changes a file, it waits for step M.** That's for every save and rename, because of this case: `:w` writes the new text, red crashes, and the snapshot has the old text and calls it saved. `--resume` would show the old text with a warning, and the next `:w` would write it over the newer file. Today that can't happen, because the edits are in the journal before the save.
6. **Before red quits or suspends, it waits for step M,** also on a signal or after an error.
7. **After one second, red waits as it does today.** Keys that come later wait in the terminal, and none get lost. The user approved "that short moment". On a slow disk or a network folder, it could be many seconds. The limit counts from step D, and macros have to respect it too.
8. **No sync goes away,** and none moves behind something that needs it.

## What happens when

| Case | Today | New |
|---|---|---|
| **A key before the snapshot is ready** | Waits in the terminal | Works at once. Its record waits in memory |
| **`:w` in that moment** | Waits in the terminal | Rule 5: waits for step M, then saves as today |
| **`:q` in that moment** | Waits in the terminal | Rule 6: waits for step M, then writes the last snapshot as today |
| **Ctrl-Z in that moment** | Waits in the terminal | Rule 6 |
| **The disk is full, or the text is too large** | red goes on without crash recovery, warns, and tries again after 5 seconds | The same. The collected records are dropped, because the next snapshot that works holds all of the text |
| **The snapshot is there, but the journal can't be opened** | The same | The same. `latest.json` has the text as it was opened |
| **The writer ends without an answer** | The same | The same |
| **`--resume` of an old session** | Waits until the marker is gone and the journal is open | Unchanged (rule 1) |
| **`--resume` right after a crash in that moment** | Its own first snapshot takes the place of `latest.json` only once it's complete, and the old one stays as `previous.json`. A second crash before that changes nothing | Unchanged (rule 1) |
| **A second red on the same file** | Has a session folder of its own. Only the file is shared, and red notices changes to it | Unchanged |
| **A second red with `--resume` in that moment** | Can't get the lock of the folder, or finds no snapshot in it, and looks for another session with unsaved work | Unchanged |
| **A plugin edits text right after the start** | Its record goes into the journal | Its record waits in memory, like that of a key |

**The answer is read in one place today,** `persist_session_snapshot`, which also calls `go_on_without_snapshot` if it's an error. Reading it between the actions of a macro needs a second place, and that one has to do the same. Otherwise the next turn sends a second "first" snapshot that already has the edits, while their records are still waiting. That would break rule 2.

## A crash at each step

| Crash | On disk | `--resume` today | `--resume` new |
|---|---|---|---|
| **A to E** | No snapshot | Finds nothing in this folder, and offers an older session if there is one | The same. **Keys typed until then are gone** |
| **F to H** | `latest.json` | The text as it was opened | The same. **Keys typed until then are gone** |
| **I and J** | `latest.json`, and perhaps an empty `journal` | The text as it was opened | The same. **Keys typed until then are gone** |
| **M** | `journal` with some of the records | - | The text after the last whole record |
| **L** | Everything | The text after the last key | The same |

- **An older session with unsaved work** comes first in the first three rows, because the new one has none. It stays as it is in every row. The clean-up only comes after step J, and only takes sessions without unsaved work.
- **The crash message** says "Run red-blood --resume to get your edits back". In the first three rows of the new order, that isn't true for the keys typed in that moment. I'd leave the message as it is, because it's registered before the start and right for all the time after that.

## Questions for the review

1. **Is rule 2 enough?** Can anything reach the frozen copy and the records, for example an insert that began before the freeze, the release notes, or the welcome page?
2. **Is rule 5 complete?** Three places change files that are open: saving (`write_document` in `red/editor/save/write.blood`), the plugins' file requests, such as a rename in the file tree (`red/editor/plugins/file_requests.blood`), and a rename by a language server (`red/editor/language_servers/edits.blood`). All three have to wait. Is there a fourth, and do programs that red starts, such as a shell command or an agent, have to wait too?
3. **Does H to K between the actions of a macro cause trouble?** Today, a snapshot's answer is only read between turns.
4. **Can the limit of one second be kept,** also inside a macro?
5. **Is it right to leave H to J on the main thread at first?**
6. **Which crash isn't in the table?**

## Checks before the change

They pass against today's port, and show that they hit the moment:

- **A crash at every step from C to M,** with keys typed in that time, with an empty home and with an older session that has unsaved work. A copy of the port stops at the step and says so. Then it gets SIGKILL. `--resume` has to show the text after a whole number of actions, or the older session, whose files have to be the same bytes as before.
- **The same with `:w` and `:q`** typed in that time. The file on disk is never newer than what `--resume` shows.
- **The same for `--resume` itself,** which has to come back with the same text as today.
- **A full disk and a snapshot that takes longer than a second,** with keys typed meanwhile.

## For the release notes

> Right after it starts, red-blood now takes your first keys without waiting for its first recovery copy. If it crashes in that moment, usually a few hundredths of a second, what you just typed is lost. Files and older sessions aren't affected.
