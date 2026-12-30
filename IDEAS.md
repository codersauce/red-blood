# Ideas from the port

Simpler designs that came up while porting, for the port, red or vimlet. **None of them is approved, unless its entry says so.** Nothing here gets built until the user says so. An approved idea moves to `IMPROVEMENTS.md` and `PLAN.md`, with a number and a check of its own.

Bugs go in `BUGS.md`. Line numbers are those of the commits pinned in `PLAN.md`.

## One test program instead of 16

- **Where:** red. The port doesn't have this problem.
- **Today:** 16 files in red's `tests/` contain `mod common`. Each becomes a program of its own, with its own copy of the 28 tests in `tests/common/editor_harness.rs`.
- **Simpler:** one `tests/main.rs` with the 16 files as modules.
- **Saves:** linking 15 programs, and running the same 28 tests 15 more times.
- **Could break:** tests that change something for the whole process, such as an environment variable, would share it. The CI commands that name a test file (`--test editing`) need a filter instead.
- **Effort:** small.

## Workspace search without an index

- **Where:** red's crate `red-workspace-search`, and the port
- **Today:** red keeps a filter over the letter pairs of up to 8,192 files (`src/index.rs`, `src/stamp.rs`), builds it on a thread of its own, and checks each file's length, inode and time before it trusts it. It needs the crate `fff-search`.
- **Simpler:** no index. Every search reads the files, which it does today anyway until the index is ready, and for every regex.
- **Saves:** 248 of 479 lines, a crate, a background thread and memory. In the port, a library that we'd have to write.
- **Could break:** nothing in what's found, since 125 recorded searches gave the same with and without it. Searches get slower in big folders: the port is about level with Rust in red's source, but takes two to three times as long for a rare word in 7,800 files with 60 MB (question 3 in `QUESTIONS.md` has the numbers, with files already in memory). A disk that's slow or not cached would show more.
- **Effort:** none in the port, small in red.

## Compare random keys in red's own tests

You want this one, later, as a change of its own in red.

- **Where:** red
- **Today:** red's tests press keys that someone thought of. None of them shows the jumping view with a large `scrolloff`, or the empty row after `0`, which are both in `BUGS.md`.
- **Simpler:** a test that presses random keys, and checks rules that always hold: the cursor is visible, a key that does nothing changes nothing, and a full paint gives the same screen as the partial ones.
- **Could break:** nothing, since it only adds a test.
- **Effort:** small. `tools/compare-keys` has the generator.

## One function for the error frames of TOML files

`red/config` and `red/plugin/package/manifest_errors.blood` both draw the line, the column and the marks below a mistake in a TOML file, as Rust's `toml` does. One function in `red.text` that takes the text, the place and the message could serve both.

- **Gain:** one place to fix, and the same look for sure.
- **Cost:** small. Both have recordings.
- **My advice:** yes, when one of them needs a change anyway.

## Free large answers of servers away from the editor's loop

- **Where:** `red/lsp`, and red
- **Today:** both free a list of completions or symbols where they used it, in the editor's loop. A list of 6 MB takes the port 11 ms, most of a frame.
- **Simpler:** nothing gets simpler. The worker that decodes large messages could also free them.
- **Could break:** nothing that shows. A queue for it needs a limit.
- **Effort:** small.
- **My advice:** only if a real server turns out to send that much. rust-analyzer's lists stay below 1 MB.

## One reader for JSON that words its errors as Rust does

- **Where:** `red/theme/vscode/decode`, `red/language/language_tools/store`, `red/plugin/source` with `metadata`, `red/plugin/calls/decode` and `pkg/lua/json`
- **Today:** each of them rebuilds the messages of Rust's JSON library, such as "EOF while parsing a list at line 3 column 7", because users and plugins see them. The parts overlap: where a message points, how a value is named, and what a missing field says.
- **Simpler:** one package that reads JSON with these messages, and one description of the fields for each type.
- **Could break:** the exact texts. All of them have recordings.
- **Effort:** medium.
- **My advice:** yes, after phase 7, when it's clear what all of them need.

## One copy of the line diff

- **Where:** `red/editing/diff.blood` and `red/plugin/workspace/word_diff.blood`
- **Today:** both hold the same algorithm, from Rust's `similar`. The first compares lines, the second words, with a time limit.
- **Simpler:** one function that compares two lists of numbers, with an optional time limit. Both number their lines or words first.
- **Could break:** nothing that shows. Both have recordings.
- **Effort:** small.
- **My advice:** yes, once the jobs in `red/editing` are finished.

## Say why a plugin's program ended

- **Where:** `red/plugin/registry/rpc_events.blood`, and red
- **Today:** when the program of a JSON-RPC plugin ends on its own, both only say "RPC connection closed".
- **Better:** add its exit code or signal, and the last line that it wrote to stderr.
- **Could break:** nothing but that message.
- **Effort:** small. The program service already knows both.
- **My advice:** yes, it helps whoever writes such a plugin.

## Type on while a formatter outside of red works

- **Where:** `red/editor/save/formatter.blood`
- **Today:** a save waits for Prettier and the like, as in Rust red. Until the program ends, red shows nothing and takes no keys, for up to 30 seconds if it hangs.
- **Simpler:** nothing gets simpler. The save could wait in the background, as it already does for language servers.
- **Could break:** macros and `:wqa` go on with the formatted text, and that's recorded. They'd still have to wait.
- **Effort:** medium.
- **My advice:** yes, but after the port.

## Small helpers that exist several times

- **Where:** `red/lsp`, `red/plugin/rpc`, `red/editor/shell_command`, `red/syntax/formatter`, `red/language/language_tools/store`, `red/theme/vscode/decode`
- **Today:** `red/providers` needed four things for all of its programs, and they're in `red/system` now: starting a program that speaks in messages (`json_rpc.MessagePrograms`), the words for how a program ended (`exit_status`), the place of a mistake in JSON (`json_problem`), and JSON with sorted keys (`sorted_json`). Other packages have their own copies: two of the first, four of the second, two each of the others. About six private functions also find a file's real path like Rust's `canonicalize`.
- **Simpler:** everybody uses the shared ones.
- **Could break:** nothing that shows. All of them have recordings.
- **Effort:** small, but it touches files of three sessions.
- **My advice:** yes, when no other session works in those files.

## Read Claude's trust setting away from the editor's loop

- **Where:** `red/providers/claude/process/launch.blood`, and red
- **Today:** before a conversation starts, both read `.claude.json` in the editor's loop. It may be up to 16 MB.
- **Simpler:** nothing gets simpler. The worker that reads transcripts could do it.
- **Could break:** the order of the first error messages. They're recorded.
- **Effort:** small.
- **My advice:** only if such a file turns out to be slow. Measure it in the live test.

## Let `3i` add its text three times while a call's parameters show up

- **Where:** `only_shows_suggestions` in `red/editor/file_vim.blood`, and red
- **Today:** the answer of a language server about a call's parameters ends the count, as in Rust red (`BUGS.md`). Whether `3ifoo(` works depends on how fast the server is.
- **Better:** treat that answer like suggestions, which already leave Insert alone.
- **Could break:** nothing. The recorder's copy of red needs the same change, so that recordings can still be compared.
- **Effort:** small.
- **My advice:** yes.

## Stop what a language server leaves behind when it ends by itself

- **Where:** `server_spec` in `red/lsp/client/launch.blood`
- **Today:** when red stops a server, the programs that it started go too. When a server ends or crashes by itself, they stay, as in Rust red.
- **Better:** `end_group: true`, which the program service already has.
- **Could break:** servers that start a helper on purpose and expect it to be there next time, such as a compiler that stays warm. It would only start more slowly.
- **Effort:** one line and a test.
- **My advice:** no, unless you ever see such leftovers.

## Quit even while a disk doesn't answer

- **Where:** `ServerHost.find_servers` in `red/editor/language_servers/host.blood`
- **Today:** red looks for a file's servers on a worker. On a network drive that hangs, that worker can hang too, and quitting waits for it after the terminal is back. Rust red freezes completely there, and can't even be quit.
- **Better:** look in a program of its own, which red can stop.
- **Could break:** each lookup gets a little slower.
- **Effort:** medium.
- **My advice:** not now.

## Prepare the last snapshot while the preferences are saved

This was called "Save the preferences and the last snapshot at the same time while quitting" before.

- **Where:** the port, `shutdown_with_plugins` in `red/editor/turn.blood`, `save_last_values` in `red/editor/prompt/saves.blood`, and the order of the steps in `red/session/write_directory.blood`
- **Today:** quitting takes 75 ms on the M3 Max, and 44 in Rust red. The port has the disk write everything down 10 times, one after the other, which takes 47 ms, and Rust red three times for 16 ms. The steps are in `SPEED.md`, "The three slowest scenarios, step by step".
- **The snapshot itself has to wait.** This entry said before that it could be written during the second save of the preferences. That's wrong: it would then call the plugins' last values unsaved, and red would have to write it again. That's why red waits there.
- **Better:** two of its steps don't depend on the preferences, the journal's sync and the copy of the snapshot before it. They could run during the second save. Every sync stays, and so does the order of everything that belongs to the session.
- **Saves:** about 9 of the 75 ms, estimated. On this disk, two saves at the same time take 6.7 ms, and 11.2 one after the other.
- **Could break:** this comes near saving and crash recovery. The older snapshot would be replaced a little earlier than today, and a slow disk or an error in one must not hold up or hide the other.
- **Effort:** medium: a review by Ada and Port core, and `crash-red`.
- **My advice:** not now. 9 ms at the very end are hard to notice, and it stays slower than Rust red anyway.

## Check the recovery copy while the disk writes it

- **Where:** the port, `check_written` and `read_windows` in `red/session/checked_generation.blood`, and `publish_with_decoder` in `red/session/write_directory.blood`
- **Today:** the writer's thread writes the copy, waits for the disk, and then reads the file back. While reading, it compares every byte with what it holds in memory, computes the SHA-256, and checks that the text is valid JSON. With 60 MB, the SHA-256 takes 20 ms and checking the text 12 ms. The port takes no key until all of this is done.
- **Better:** a second thread computes the SHA-256 and checks the text from memory, while the first one waits for the disk. The file is still read back in full, and every byte still gets compared. The SHA-256 only counts if that comparison finds no difference, so it's the file's own.
- **Saves:** up to 28 of the 205 ms with 60 MB, estimated. That's how long the disk takes. It helps the later copies of big files too, but nobody waits for those. With small files it saves next to nothing.
- **Could break:** this comes near crash recovery, because the SHA-256 decides later which copies red trusts. No sync goes away and none comes later. A copy whose text isn't valid must still be refused as today.
- **Effort:** small to medium: a review by Ada and Port core, and `crash-red`.
- **My advice:** only if "Take keys while the first snapshot is written" doesn't get built. That one takes away the whole wait.

## Take keys while the first snapshot is written

- **Where:** the port
- **Today:** right after the first picture, the port writes a snapshot of the session and takes no key until it's on the disk, because the crash journal builds on it. From the start until the first key is answered it takes 107 ms with a small file and 293 ms with 60 MB. In Rust red it's 63 and 94 ms. It writes its first snapshot only after about five seconds. (M3 Max, 2026-12-26, in a home already in use)
- **Better:** take keys at once, and keep the journal's records in memory until the snapshot is there. Then write them behind it, in the same order.
- **Saves:** most of the wait for the first key, so about 28 ms with a small file and 175 ms with 60 MB. That's how long the port saves before it takes the key. What would be left is an estimate: about 79 and 100 ms.
- **Could break:** a crash in that short time loses what was typed in it. Now nothing can be typed then, and Rust red can lose up to five seconds. If the snapshot fails, the records in memory have to be handled like a journal that couldn't be opened.
- **Effort:** medium to large, because it touches crash safety: a review by Ada and Port core, and `crash-red`.
- **Decided on 2026-12-26: yes, after the beta.** The user knows that a crash in that moment can lose what was just typed. Conditions: a review by somebody other than the author, crash tests that hit exactly this moment, nothing that was on disk before gets lost or damaged, a later crash recovers as today, and the release notes say what changes. **On hold since that afternoon:** the user wants a simpler explanation first, see `QUESTIONS.md`.

## Read the plugins' source code on other threads

- **Where:** the port. Rust red already prepares its plugins on several threads.
- **Today:** at every start, the main thread reads the source code of the 13 bundled plugins, 47 files with 478 KB, and that of the SDK 13 times over. An everyday start takes 42 ms until the first picture and 31 in Rust red, and 8 of these 11 ms are the plugins (`SPEED.md`, "Where 2x can't be reached").
- **Better:** four threads turn the source code into Lua's bytecode, each with an interpreter of its own that's thrown away afterwards. The main thread only loads the finished bytecode, in the same order as today, and the SDK is read once.
- **Saves:** about 5 of the 8 ms. A timing test outside of red, with the port's copy of Lua and the same files (M3 Max, alone, medians of 31 processes each):

  | Way | Main thread |
  |---|---|
  | Today: read all source code | 7.5 ms |
  | Load finished bytecode, nothing else | 1.1 ms |
  | 2 threads make it, the main thread loads it and waits where it has to | 3.9 ms |
  | 3 threads | 2.7 ms |
  | 4 threads | 2.2 ms |
  | 8 threads | 2.2 ms |

  Making the bytecode alone takes 6.4 ms on one thread, 3.6 on two, 2.8 on three and 2.2 on four. So about 3 of the 8 ms would be left, and a start would take about 37 ms. In red itself, reading the source code took 9.4 ms in a profile, so it may save a little more. Handing the bytecode to `pkg/lua` isn't in these numbers.
- **Error messages stay the same.** Loading the bytecode of all 49 files and writing it again gives the same bytes, and those include every file name, line and variable name. Twelve plugin errors gave the same text and the same traceback both ways, apart from one table's address in memory, which is a different one in every run. A file with a mistake in it would be read by the main thread as today, so its message can't change.
- **Could break:** loading damaged or foreign bytecode can crash Lua. So only bytecode that red has made itself in the same start may be loaded, straight from memory. Files from the disk stay source code only, as `pkg/lua` demands today (mode "t"). The memory limit of each plugin counts a little differently, because reading source code needs more memory for a moment than loading bytecode.
- **Effort:** medium. `pkg/lua` needs two new calls, and the loader in `red/plugin/lua` has to know a plugin's files before it runs them.
- **My advice:** yes, after the terminals and Flare. It touches nothing that saves.

## Sync the new session's folder while the plugins load

- **Where:** the port. Rust red doesn't sync this folder before the first picture.
- **Today:** each start creates a folder for its session and waits until the disk has it, before red does anything else. That takes 4.5 ms of each start (`open_or_create_session_child` in `red/session/directories.blood`).
- **Better:** create and lock the folder as today, but let another thread do the sync while red opens the file and loads the plugins. Red waits for it before it takes the first key and before it writes the first snapshot or opens the journal.
- **Saves:** up to 4.5 ms until the first picture. This is an estimate, nothing is measured. Together with the idea above, an everyday start would take about as long as in Rust red.
- **Could break:** nothing can be lost as long as the wait comes before the first key, because nobody has typed anything until then. But a sync that fails is noticed later, when the terminal is already taken over, and has to end the start with the same message as today. If the power goes in these milliseconds, the folder can be missing, and there's nothing in it yet.
- **Effort:** small to medium, but it touches crash safety: a review by Ada and Port core, and `crash-red`.
- **My advice:** only together with "Take keys while the first snapshot is written", because both change the same order of steps. By itself, 4.5 ms aren't worth it.

## Text outside ASCII: what's left after counting in groups

Counting characters like `é` and emoji in groups is built (`count-in-groups`, see "What was tried" in `SPEED.md`). Both leftovers were measured again on 2026-12-29 (the fourteenth package, M3 Max, alone, three rounds). They're separate ideas, and neither comes near saving or crash recovery.

**1. Count a line only up to the cursor**

- **Where:** `clamp_cursor_to_line` in `red/editor/selection.blood`. Rust red does the same work in its function of the same name.
- **Today:** after each key, red counts all characters of the cursor's line, only to see whether the cursor is behind its end. In a line of about 29,000 characters, with `é`, 漢 and 👋 in it, that's 498 of 648 ms of work while moving by words, or 77%. In Rust red it's 134 of 283 ms.
- **Better:** stop counting one character behind the cursor. `graphemes_in` can already do that. The special case for lines above 512 KB, which reads the line's beginning for the same reason, may no longer be needed then.
- **Saves:** nearly all of the 498 ms while the cursor is near the beginning of the line, as in this scenario. That would leave about 150 ms, half of what Rust red needs. This is an estimate, nothing is built. The further right the cursor is, the less it saves, and at the end of the line nothing. Lines in plain ASCII don't need to be counted, so nothing changes for them.
- **Could break:** the cursor's place at the end of a line, in insert mode, and with characters made of several parts. The result has to be the same for each position, which a test can compare with the full count.
- **Effort:** small, a few lines and the test.
- **My advice:** yes. It's the most gain for the least work here.

**2. Suggestions: check the common letters first**

- **Where:** `word_character` in `red/editor/completion/words.blood`, and `is_keyword_char` in `red/text/unicode_utils.blood`
- **Today:** while typing, the search for suggestions looks up in a table whether each character outside ASCII belongs to a word. With one `é` in each line, that's 270 of 682 ms of work, or 40%. The whole search takes 466 ms, and 193 in Rust red.
- **Better:** answer for the common letters, such as `é`, with one comparison, and ask the table only for the rest.
- **Saves:** up to 1.7 ms of work for each key in such a file, estimated. By the clock, a key takes about as long as in Rust red already (2.9 against 2.8 ms).
- **Could break:** nothing, if a test compares the short way with the table for every character there is.
- **Effort:** small.
- **My advice:** yes, but after the first one.

## Look only for the end of a paste

- **Where:** the port, `Parser.advance` in `pkg/tty/input.blood`. Rust red's modified crossterm has the same loop.
- **Today:** a terminal sends a paste between two marks. The port takes each byte by itself, adds it to what it has, and asks each time whether that's a complete key or report. In a paste the answer is no until the closing mark arrives.
- **What it costs:** about 18 ms and 221 million instructions for 1 MB, 267 since Blood 0.0.25 (a small program with only this parser, M5 Max in use). The whole answer to such a paste takes about 28 ms in both editors (M3 Max). In red itself, the parser is 52% of the processor time while pasting (samples of the thirteenth package, 2026-12-29). About 61 instructions for each byte are only there because the answer "not complete yet" is copied once more since PR 48 (`SPEED.md`, "What the table says"). `@inline` doesn't bring those back (tried, "What was tried"). With this idea, the parser wouldn't ask for each byte any more, so they'd go as well.
- **Better:** once the opening mark is there, take over the bytes in one piece and only look for the closing one. The mark can be split between two reads, so the last five bytes have to be looked at again.
- **Saves:** not measured. At most the 18 ms for each MB, and nothing for a paste of a few lines, which takes less than a tenth of a millisecond.
- **Risk:** small. The same bytes have to give the same events. The recordings of crossterm in `pkg/tty_check` cover the parser and stay as they are.
- **Tests it needs,** each against what the parser does today:
  - the opening and the closing mark split at every place, and a read that ends inside of one
  - control characters in the paste, a second opening mark, and the beginning of a closing mark that turns out to be text
  - bytes that aren't valid UTF-8, also right before the closing mark
  - keys that follow the closing mark in the same read
  - a paste whose end never comes, and one that a hangup cuts off
- **My advice:** yes, but later. It's small and safe, and only people who paste very much notice it. Port core asks the user, without hurry.

## Send a detached session's answer before the background work

- **Where:** the port, `drive_owner` in `red/detach/server.blood`. Rust red sends it at once.
- **Today:** the owner puts the answer to a key in the queue, then does a round of background work, and sends the answer after that.
- **Better:** try to send it right away. If the window doesn't take all of it, the rest goes out as today.
- **Saves:** at most 7 to 11% of the owner's time for a letter, about 0.2 to 0.3 ms, in every kind of text. That's the background work's share in the profile, not a measured gain.
- **Could break:** the owner tells the editor that a picture was seen once it's sent. That would come before the background work instead of after it, so messages that disappear by themselves could count from a moment earlier. When a key quits red, or another client stops the session, the last answers have to go out in the same order as today. `check-sessions` and the recordings of `red/detach` cover both.
- **Effort:** small.
- **My advice:** yes, measured in pairs.

## Write an unchanged file's text only once in a snapshot

Built, and in `main` with the tenth package. The measured numbers are in `SPEED.md`.

- **Where:** the port. Rust red's snapshots also have the text twice.
- **Today:** a snapshot has each buffer's text as `contents` and once more as `saved_contents`, even if both are the same. With a text of 61 MB, the snapshot has 124 MB. (The third copy, `disk_contents`, is only there for files up to 8 MB.)
- **Better:** leave `saved_contents` out if it's the same text. All syncs, the reading back and every check stay.
- **Saves at the start:** with 60 MB, about 45 of the 175 ms that pass before the first key, and next to nothing with small files. This is an estimate: a script that writes, syncs, reads and hashes the same bytes outside of red takes 131 ms for the whole snapshot and 86 for half of it (M3 Max, alone, medians of 15 rounds, 2026-12-26). The spread is wide, 46 to 59 ms for writing the whole one. **Measured in red** on 2026-12-27 (M3 Pro, branch `smaller-snapshots`): 52 ms sooner, and 138 instead of 184 ms from the first picture to the first answered key. With small files there's no difference.
- **Saves later:** every later snapshot of a big unchanged file gets smaller too. Space and wear are now measured, and as expected (`tasks/smaller-snapshots.md`):
  - **Space:** a session keeps two snapshots, so about 124 instead of 248 MB.
  - **Wear:** each later snapshot writes both files in full, the new one and the copy of the last one. That's also about 124 instead of 248 MB each time. Moving the cursor is enough for a new one, at most every five seconds, so up to 1.5 instead of 3 GB a minute.
  - **Nothing** while the file has unsaved changes. Then both texts are needed.
- **The safest form:** the writer leaves the field out only if it has compared both texts itself and the buffer also counts as unchanged. The `dirty` flag alone is never enough. It has to be off as well, because that's how a reader tells "the same text" from "saved text unknown". The port already compares them (`Buffer.is_as_saved` and `encode_buffer`), so this costs nothing new.
- **Could break:**
  - Repeating the journal takes a missing `saved_contents` literally (`replay_document_image` in `red/editor/session/replay_journal.blood`). For the snapshot's own buffers it would have to mean "the same text", and for the journal's records it has to stay literal. If this goes wrong, a restored file can count as saved when it isn't, or a good journal can be refused.
  - A port from before this change would read the new snapshots literally too, so going back to an older version after a crash needs a test or a new version number.
- **Before anybody builds it:** Rust red has to restore such a snapshot, tried and not only read. By its code it can (`from_session_snapshot` in `src/buffer.rs`).
- **Effort:** small, but it touches crash safety: a review by Ada and Port core, `crash-red`, and a measurement in red itself.
- **Looked at and not safe:** only pointing at the file instead of writing its text. Another program can change that file, red's own `:w` overwrites it in place, and a hash would notice this but not bring the text back. A copy-on-write clone of the file only works on the same APFS volume, and still needs a comparison with the text in memory, a sync and a file format of its own.
- **Approved on 2026-12-26,** for after the beta. It's improvement 35 in `IMPROVEMENTS.md` now, with the user's conditions. It doesn't depend on "Take keys while the first snapshot is written".

## Wake up less often while nobody types

- **Where:** the port. Rust red looks for input every 10 ms, so it wakes up even more often.
- **Today:** macOS counts about 80 wake-ups a second for an idle red with a file, and about 36 without one. It's the same with and without plugins, in a text or a Rust file, and in a folder with or without Git. An open terminal adds none. Measured with the beta (4f1e8cae) on an M5 Max on 2026-12-26, language servers off. The count is higher than the number of times that red really starts working, because one round of the main loop counts three times:

  | What wakes red | Times a second | Counted wake-ups a second |
  |---|---|---|
  | The main loop checks the window's size every 100 ms (`TERMINAL_SIZE_RECONCILE_INTERVAL` in `red/editor/run_loop.blood`) | 10 | 30 |
  | With a file: the worker for changes on disk empties its queue every 50 ms (`WATCH_PUMP_INTERVAL` in `red/editor/file_watch/worker.blood`) | 20 | 40 |
  | With a file: the main loop compares the open files' times every 250 ms, as Rust red does (`OPEN_FILE_POLL_INTERVAL`) | 4 | about 4 |
  | Something short in the main thread once a second, cause not found | 1 | 6 to 8 |

- **How that was found:** the wake-ups come in exactly these rhythms, and only the main thread and one other use processor time. Small programs with nothing but one of these waits count one wake-up each, and the size check adds a second one. Where the round's third comes from isn't known.
- **Ruled out:** plugins and their timers, highlighting, Git, terminals, the wait for signals, and waits that end too early.
- **Better, in two separate steps:**
  1. **Look at the file watch's queue every 250 ms.** The main loop compares the files that often anyway. A change by another program then shows after at most a quarter of a second, instead of about 50 ms.
  2. **Check the size once a second.** The system reports a new size by itself (SIGWINCH), and that already wakes red at once. The regular check is only there in case that gets lost.
- **Why not sleep until a file changes:** the watch package can do that (`Watch.next_batch` with a wait). But while it waits, nothing outside can wake it, neither a newly opened file nor quitting, so quitting would take up to as long as the wait. It would need a change in the package, which isn't ours.
- **With a language server,** the worker that watches its projects looks every 100 ms (`PROJECT_PUMP_NS` in `red/editor/language_servers/projects.blood`). That adds about 20 wake-ups a second. The table above is without one.
- **Saves:** about 60 of the 80 counted wake-ups with a file, and about 27 of 36 without one. This is an estimate from the table. The processor time is small already: 2 to 3 ms a second here, and about 10 on the second Mac. How much battery that is hasn't been measured.
- **Could break:** the size check also notices a closed terminal and a request to end, and it's the safety net if a worker's wake-up gets lost. So the second step needs tests that a closed window and a signal still end red as fast as today, also with text from a pipe. The first step delays messages about changed files, and tests that wait for them can depend on the 50 ms.
- **Effort:** two numbers, plus tests. The second step touches the main loop, so it needs a review. Before that, it also has to be written down how long a closed terminal can go unnoticed, and what happens to unsaved text in that time.
- **The first step is done** (`calmer-file-watch`, f0cfeb00). Measured on the second Mac on 2026-12-26, the bundle 38f9a085 before and after, in turns:

  | | Before | After |
  |---|---|---|
  | Counted wake-ups a second with a file | 82 | 50 |
  | With a file and a language server | 101 | 69 |
  | Without a file | 38 | 37 |
  | Processor time with a file, in ms a second | 6.0 | 5.2 |
  | A change by another program shows after, typically | 89 ms | 93 ms |
  | 9 of 10 such changes show within | 116 ms | 174 ms |
  | The slowest of 60 | 120 ms | 241 ms |

  The watch package doesn't hold changes back for another 50 ms anymore, because they already come together between two looks.
- **Decided by Port core on 2026-12-26:** the first step on a branch of its own after `read-short-snapshots`, with the wake-ups measured before and after. The second one separately and later.

## Read a saved file back before saying "written"

- **Where:** the port. Rust red doesn't do this either.
- **Today:** after a save, red checks that the file is still the same one, but not what's in it. If another program writes into it during the save, red says "written" although the file has something else (`BUGS.md`).
- **Better:** after the sync, read the file back and compare it with the saved text. If it's different, the text stays unsaved, with a message, as when another program replaces the file.
- **Costs:** about 0.4 ms for 5 MB and next to nothing for 4 KB, where a save takes 2.2 and 0.4 ms today. Measured with a small Python script outside of red on this Mac, which was in use, so it's only a rough number. The file came from the system's memory. A network drive may have to send it once more, which can take much longer.
- **Doesn't help:** if the other program writes after the comparison. The watch for changed files has to notice that, as for any later change.
- **Could break:** a drive that changes texts while it stores them, such as line endings, would never count as saved.
- **Effort:** small, but it touches crash safety: a review by Ada, and a test in which another program writes into the file at each step of a save.

## Open a damaged session's snapshot instead of leaving it alone

- **Where:** the port, `SessionStore.resume_beside` and `recover_session_journal`. Rust red has no journal.
- **Today:** if the journal is missing or `replaying.json` is damaged, `red --resume` leaves the session alone and names its folder. `latest.json` in there often still has most of the text.
- **Better:** open that snapshot, and say clearly that the last changes may be missing.
- **Costs:** nobody may take the older text for the whole one, so the damaged files have to stay as they are next to it. Found by Port core in the review of `resume-goes-on`.

## Say that a detached session is gone

- **Where:** Rust red and the port, `connect_session` (`src/headless/mod.rs`, `red/detach/client.blood`).
- **Today:** if a session's process was ended from outside, for example with the `kill` command that `red --stop` prints on a full disk, `red --attach work` says "Error: Connection refused (os error 61)". The socket's file is still there, but nobody listens.
- **Better:** "The session `work` is no longer running. `red --detach=work` starts a new one."
- **Costs:** one more case where the connection is made. The port keeps red's words until Rust red has it, because nothing gets lost.
- **Effort:** small. Found with `tools/check-sessions` on 2026-12-30.
