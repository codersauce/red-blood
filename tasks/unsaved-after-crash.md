# Unsaved text after a crash: what changes in a session's files

By Port catch-up on 2026-12-27, first written before the code. It follows red #648 (bf8d02c20) and #652 (64f6b643b), which come after 0.18.0.

**The mistake,** in the port and in Rust red 0.18.0. No text gets lost, but it's hidden:

1. After a crash, a plain start says nothing about the unsaved text.
2. red crashes with unsaved text. A later window has a change too, and you discard it with `:qa!`. Then `--resume` brings back the discarded text, because it's newer.

## The note in `editor.lock`

Each recovery session is a folder with an `editor.lock`, which the running editor holds. So far the file is empty.

- **Form:** the five bytes `open` and a line feed. Only the length counts, nobody reads the words. Empty means that the editor ended in order.
- **It's written** right before the first snapshot, in the writer's thread, and only with the light sync that keeps the order. The full sync of the snapshot then also covers the note, so it survives a crash of the whole computer without a sync of its own. The first key does wait for it, because red answers that key only once the first snapshot is there (found by Port speed). How long that takes still has to be measured, and on Linux also what the light sync costs. A crash between the two does no harm, because without a snapshot there's nothing to bring back. If writing fails, the snapshot still comes, the next one tries again, and red logs it.
- **It's taken away** when red quits because the user asked for it, after the last snapshot and after the journal is closed. It stays after a signal, a closed terminal window, an error, and `--stop`.
- **It's read** at two moments: at a plain start in the background, and when `--resume` chooses a session. Both then ask whether there's text to miss: unsaved text of a file, or a text without a name that isn't blank. With a journal, that and the snapshot say so. A session of Rust red has none, so `--resume` compares its files with the disk, as Rust red does. The search in the background never touches the files and folders of old sessions, because a network drive that doesn't answer would hold up the snapshots and the end of red. There it rather says too much. It says nothing about a text without a name that the saved session of its folder has, because the next start there shows it.

| Who | Writes or removes it | What it does with a note |
|---|---|---|
| Rust red 0.16 and older | No | Doesn't know the file |
| Rust red 0.17 and 0.18.0 | No | Only claims the file. Never looks inside |
| Rust red 0.18.1, as of d9c5bcd40 | Yes | As above |
| Port, 6th package (443a92b2) and 8th (77acd65e) | No | Only claims the file. Checks its kind, owner and links, never its length |
| Port, `smaller-snapshots` | No | The same code as the 8th for this file. Its short snapshots can only be opened by the 6th package or newer |
| Port with this branch | Yes | As above |

The code of the 6th, the 8th and `smaller-snapshots` that opens and checks the file is the same as in `main`, compared function by function. I didn't look at the 7th: the user never had it.

**Tried** with the finished 8th package, two older ones and Rust red 0.18.0, with the note and the new field put in by hand: each opens the session, shows the text, protects what's typed there, and saves it. None refuses, and none changes the note. Rust red 0.17 was only read.

**Old and new versions together:**

- An older red crashes: there's no note. Everything stays as today.
- An older red resumes a session with a note and quits: the note stays. At worst the next start of the new red gives one hint too many. If that older red crashes later with another text, the first `--resume` shows the text that was discarded, and the second one the other text.
- The note never deletes anything and never protects from deleting. The cleanup keeps its own rules.

## A scratchpad that was closed on purpose

After `--resume`, the window takes over the folder's saved scratchpads. The port keeps those that the recovered session doesn't have. That's safe, but it also brings back one that you had closed on purpose.

Red's snapshot says which saved state the editor had opened. In #648 (`workspace_generation`) that was only its number, and **the number alone isn't enough.** If the newest saved file is damaged, red goes on from the one before it, and the same number comes round again. The same happens if somebody deletes the folder `workspace-sessions`. Then a scratchpad that the window had never shown could count as closed, and get lost. I found that by reading, and "red bug fixes" confirmed it with a test and repaired it (#655, 2432fabb9 on `main`).

The port writes the same field as the repaired red:

    "opened_session": { "generation": 2, "saved_at_ms": 1798400000000 }

Both are 0 if the folder had no saved state. The field is missing if quitting mustn't simply replace the saved state, because that still has texts this window doesn't show. After `--resume`:

- If both numbers fit the saved state, a missing scratchpad was closed on purpose, and stays closed.
- In any other case everything is kept, as today: another number or time, no field, or a damaged one. At worst a closed scratchpad comes back once.

A second window that only adds its texts to the saved state now also writes a new time. It used to keep the old one, so number and time could both come round again. That's from the repair in red, too.

Older versions: the port carries unknown fields along. Rust red 0.18.0 leaves them out once it has resumed. Both are fine: a missing field means "keep everything", and one that was carried along only counts as long as nobody has saved the folder's state since.

## Which session `--resume` takes

As today, a session whose text is nowhere else goes first, and one that a crash interrupted while it was being replayed. New, right after these: a session with a note and with text to miss. Only then the time decides.

The hint is red's, once, in the bottom line: "`red-blood --resume` brings back unsaved text." It doesn't come after `--resume` itself. The search runs in the background, so the start doesn't wait.

## Checks, before the code

- Through the finished program: a plain start after a crash gives the hint. After a crash and a discarded change in a second window, `--resume` shows the crash's text. The same with an empty second window. A normal quit, also with `:qa!`, gives no hint. A signal does.
- `tools/check-older`: a crash in the new version, with the 8th package in between, there and back.
- `tools/crash-files`: a second window whose text gets discarded.
- Scratchpads: closed on purpose stays closed. One from another window stays. With a damaged newest file, all stay.
- Red's own tests of `abandoned.rs` and `workspace.rs`.
