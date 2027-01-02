# Bugs found while porting

Bugs in red, vimlet, Rust libraries and Blood that came up during the port. Nothing here gets fixed in red or vimlet, and no issue gets filed, unless the user decides so.

**Confirmed** means a small test showed it. **Suspected** means someone read it in the code or reported it.

## Can lose work, hang or crash the installed red

### The port with Helix mode (up to the twenty-second package): after an edit by Flare while typing, the next key ends red

- **How it happens:** in Helix mode, type `i` and some text, ask Flare to edit the file without pressing Escape first, and close Flare. The next letter, Enter, `u`, `U` or `.` ends red, also after a click into another window. Backspace does too if the edit was kept. It happens with and without Flare's own undo. Escape, a paste and the click itself don't end red, but a paste can land in the wrong place.
- **Way out:** press Escape before asking Flare. If Flare has already edited, press Escape before anything else.
- **Where:** the edit ends typing the Vim way, which closes the undo step. Helix mode has a session of its own that stays in Insert, so the next key edits without a step and stops at the assert in `red/editor/edit/replace_range.blood:65`.
- **What's lost:** only the key that ended red. In all 13 cases, `red --resume` brought back the typed text and Flare's change, and typing and undo worked afterwards.
- **Other ways in:** in a test, 41 of red's actions leave the same state when they run while typing, such as opening a file or starting the tutorial. Which of them a user can start that way hasn't been checked. Opening the result of an inline request while typing and a handoff to the agent's pane end red the same way in a test, but haven't been tried in a finished program.
- **Rust red** doesn't stop. It goes on typing, but that text is missing in the undo history (read in 624916cf, `record_replace` in `src/undo.rs`).
- **Status:** tried on 2027-01-02 in a finished program (57acc2cc). Its code for Flare, typing and undo steps is the same as in the twenty-second package. Vim mode isn't affected.
- **To be repaired** in the twenty-third package. Flare's part is in `package-23`, and the repair for all ways is on `helix-typing-step`.

### The port with Helix mode (`main` since b878aac4): after going to another undo branch, a crash loses what was typed since the last snapshot

- **Where:** `Buffer.choose_redo_node` in `red/text/buffer/history.blood`, called by `navigate_felix_history` in `red/editor/felix/navigation.blood`. It chooses the branch for the next redo, but the journal doesn't learn of the choice.
- **How it happens:** in Helix mode, with `base ba`, type `i`, `A`, Escape, `u`, `i`, `B`, Escape and Alt-u. Alt-U, `:earlier` and `:later` do the same if they lead into another branch.
- **What's lost:** after a crash, everything typed since the last snapshot, in all open files. The recovery redoes the wrong branch, notices it (`wrong history target`) and sets the journal aside. A copy stays in `failed-journals`, but red doesn't bring anything back from it.
- **Status:** tried on 2026-12-31 with `kill -9` and `red --resume` (a6a37622). Rust red has no journal, so only the last snapshot counts there. Vim mode doesn't use this function, and no installed package has Helix mode yet.
- **Repaired** on `undo-branch-steps`, for the twentieth package. Test: the random actions in `red/editor/session/replay_journal_tests.blood`, which fail without the repair. A real crash with the repair hasn't been tried yet.

### The port with Helix mode (`main` since b878aac4): after a completion, the next letters land inside the word

- **Where:** `apply_felix_completion` in `red/editor/felix/completion.blood`. It puts the old selection back after the edits, so the selection doesn't move along with them. Rust red sets it before the edits (`src/editor/felix.rs:2251`).
- **How it happens:** in Helix mode, with `foobar` in the first line, type `fo` in the second, accept `foobar` and type `(`. That gives `fo(obar` instead of `foobar(`. Words from open files are affected too, and they're on by default. Snippets aren't.
- **It can end red:** if the completion makes the last line shorter, the selection is behind the end of the text, and the next step stops at an assert in `pkg/rope/convert.blood`.
- **Status:** tried on 2026-12-31 in the finished program against Rust red (a6a37622). The end of red was only tried in a small test (6409fdd7). Vim mode doesn't use this function, and no installed package has Helix mode yet.
- **To be repaired** before the twentieth package.

### red 881ac1915 and the port, in Helix mode: a click into another window while typing ends red

- **How it happens:** in Helix mode, open two files side by side, type `i` and a letter, click into the other file and type another letter.
- **Where:** the click changes the window, but not the mode, and no undo step is open in the other file. Rust red panics in `src/buffer/history.rs:42`, and the port stops at the assert in `red/editor/edit/replace_range.blood:65`. The cause is only read.
- **Status:** tried on 2026-12-31 in both finished programs (port a6a37622). What `--resume` brings back after it is still open. Way out: Escape before the click.
- **To be repaired** in the port before the twentieth package. No installed package has Helix mode yet.

### The port with Helix mode (`main` since b878aac4): `s`, `K` and `*` find wrong places, and `:earlier` with a huge number hangs

- **`$`, `\b`, `\B` and `\z`** match at the end of each selection, as if the text ended there (`query_apply` in `pkg/felix_core/search.blood`). With `foo` and `foobar` in two lines, `%`, `s`, `foo`, Enter, `K`, `^foo$`, Enter and `d` also delete the `foo` of `foobar`. In Rust red, only the first line gets deleted.
- **`:earlier 99999999999`** goes through each of these steps, although nothing is left to undo (`red/editor/felix/dispatch.blood:171`). Rust red stops at once.
- **Status:** tried on 2026-12-31 in the finished program (a6a37622) against Rust red. **To be repaired** before the twentieth package.

### The port with Mermaid diagrams (`main` since b878aac4): a short diagram in a Markdown file can end red or fill the memory

- **Where:** `pkg/merman_parse` and `pkg/merman_ascii`, called by `Source.text` in `red/ui/mermaid`. Red draws diagrams while it lays out the window, and Rust red has `markdown_mermaid` on by default. Answers from an agent take the same way.
- **These end the program at once** (`integer_overflow`): in `block-beta`, `columns 99999999999999999999999` or `a:4000000000000000000 b`. In `gantt`, a duration such as `99999999999999999d`, the start date `9223372036854775807-01-01`, or the same number with `dateFormat X`.
- **An ordinary class diagram ends it, too,** if a name has a letter outside ASCII, such as `class Größe` (`utf8_boundary` in `merman_parse/class_relations.blood`, `match_class_rel_at`). Umlauts in flowcharts, gantt charts and ER diagrams are fine.
- **This fills the memory:** `space:99999999999` in `block-beta`. It passed 4 GB within 4 seconds. The original stops at 200,000 entries.
- **This keeps red from answering keys for 2 seconds:** a `gantt` chart of 6.7 KB with 300 excluded days and 120 tasks.
- **Why:** numbers from the diagram are used without a check. Rust red gives each drawing a deadline that can stop it in the middle (`OperationControl::with_deadline` in `src/mermaid.rs`), but the port has no such limit. `Source.text_timed` would at least measure the time afterwards, but only tests call it. The editor and the conversations call `Source.text`, which doesn't.
- **Repaired on 2026-12-31** for the twentieth package (d3d68b2d and the commits before it). Numbers are checked, one budget of steps covers all diagrams of a layout, and a drawing that would lose an edge, a label or a frame shows its source instead. 100,000 broken diagrams from random changes didn't end the program.
- **One more way to end red was found and repaired the same day** (8923e833), before the twentieth package: a `gantt` chart whose `dateFormat` has letters outside ASCII, such as `YYYY年MM月DD日`, with a date that fits it. Since then, 1.8 million random diagrams with such letters in their settings didn't end the program.
- **Still wrong in gantt charts:** `hh:mm A` draws 02:30 PM as 02:30, and a date with the name of a month is refused. The repair comes with the twenty-second package.
- **Still off by default,** in Markdown files and in conversations, because some ordinary diagrams stay source text and others are drawn less tidily than by the original. Builds of `main` from before PR 60 need `markdown_mermaid = false` in the settings.
- **No installed package has had this mistake.**

### The port up to the fourteenth package, and red 881ac1915: after undo in Insert mode, a crash loses what comes after it

- **Where:** `replay_transaction` in `red/editor/edit/transactions.blood` and in `src/editor.rs:27732`. Insert mode opens an undo step that starts at the present revision. Undo or redo moves on to another revision, but the open step keeps the old number. The check of a saved session refuses that history: "undo-tree root child 1 starts at an inconsistent revision".
- **What you need for it:** a key of your own for `Undo` or `Redo` in `[keys.insert]`, or a plugin that calls `documents.undo` while you're in Insert mode. The author template `edit.lua` does. There's also a way with the default keys: type in the line that an agent's inline change has just replaced, click the note "✓ Applied" while still in Insert mode, and press `u` on its card. In Rust red, `inline_change_can_undo` in `src/editor/inline_changes.rs:109` doesn't count the letters of the open step as a newer change.
- **What's lost after a crash:** `red --resume` opens an older snapshot. If there's none, Rust red refuses to start. Neither red writes another snapshot of that window, so everything typed from then on is missing. The port says "Later edits are missing", and red says little or nothing.
- **What's lost after `:q`:** the folder's saved workspace has the same mistake, so the next start doesn't show texts without a name. If an older version of the workspace can be read, the next quit replaces the damaged one: the port keeps it as `damaged.json` and says so, and Rust red deletes it without a word. Otherwise it stays where it is.
- **Without a crash:** if you've typed letters before the undo, it hits the wrong ones. `AFIRST`, Escape, `0i`, `XYZ` and undo turn `XYZfile a.txtFIRST` into `XYZfile a.RST`. And after an agent has turned `one` into `1`, `gg0iNEW`, a click on its note and `u` turn `NEW1` into `one` and a new line `W1`.
- **Way out:** press Escape before you undo.
- **Status:** tried on 2026-12-29 with the finished fourteenth package and 881ac1915: a key of one's own, the plugin and the agent's note, the last with a stand-in for the agent. In the port, 9 of 14 ways to undo while typing lost text after a crash.
- **The same gap when a plugin reverts an older step** (`documents.revert`, `revert_transaction` in `red/editor/edit_history.blood` and `src/editor.rs:9511`): the letters of the open step don't count when red looks for the place. If the same text stands at the wrong place, red changes that. A plugin turns `file` into `A`, you type `A ` before it, and the revert gives `file A` instead of `A file`. Otherwise it only says that there's a conflict. The history stays sound, so a crash loses nothing. What you type after it becomes one undo step for each letter. Those letters can also land in the wrong place: Rust red leaves the cursor in its old column, and the port put it one letter too far left at the end of a line. Ctrl-U and Ctrl-W then delete words that nobody typed, because red still has the insertion's old start. `u` brings them back.
- **Repaired in the port,** in the fifteenth package: undo, redo and the revert end the open step first, and Insert mode starts a new one where they arrive. So the letters just typed are the first thing that undo takes back. The card of an agent's change doesn't offer `u` while there are newer letters. Tests: `red/editor/edit/undo_in_insert_tests.blood`, `red/editor/inline/undo_while_typing_tests.blood`, and `undo_while_typing_comes_back`, `note_after_undo_while_typing` and `agents_note_while_typing` in `tools/check-unsaved`.
- **Known limit:** a session that already has such a history isn't repaired. `--resume` still opens the older snapshot, but keeps a copy of the newest one, see the next entry.

### The port up to the fourteenth package, and red: `red --resume` deletes the newest snapshot if it can't read it

- **Where:** `keep_damaged_snapshot` in `red/session/journal/damaged_snapshot.blood`. It only copied a file that could be read and had a damaged journal block. In Rust red, `load_optional` in `src/session.rs`, as in "a damaged saved workspace is deleted without a word".
- **What happens:** the newest snapshot of a crashed session is empty, cut off, no valid JSON, or its undo history doesn't fit. `--resume` opens the one before it and says nothing about the damage. The next save then deletes the newest one, although its text can be whole.
- **What's lost:** in a session of the port, the journal usually brings everything back all the same. Not if the mistake is in the undo history, because then the replay fails too, and not in a session of Rust red, which has no journal. Then what was typed since the snapshot before it is gone.
- **Way out:** copy the folder `sessions` before the first `--resume`. It's in `~/.config/red-blood`, or in `~/.config/red` for Rust red.
- **Status:** tried on 2026-12-29 with the finished fourteenth package and five kinds of damage, for sessions of the port and of 881ac1915. In the port, repaired in the fifteenth package: a copy goes to `failed-journals/` before anything replaces the file, and a message names it. Tests: `red/session/journal/damaged_snapshot_tests.blood` and `damaged_copy_is_kept` in `tools/check-unsaved`.
- **Known limits:** a file above the size limit of a snapshot can't be copied, and neither can a link or a folder with that name. red never writes such a thing. `--resume` then leaves the session as it is and names it. It reads the newest snapshot of a session without a journal once more, to see if it's damaged.
- **Known gap:** if the newest snapshot has both a journal block of a newer red and a damaged undo history, the port treats it as damaged. It makes the copy and then replaces the file, so the text isn't lost. Read in the code.
- **Another known gap:** if `--resume` has set a journal aside and red crashes again during its first save, the next `--resume` can stop with "missing journal". That takes two different snapshots with the same number, which only a made-up test has. The journal is in `failed-journals`, with a copy of the newest snapshot, so no text is lost. Read in the code. The ordinary way goes on: tried on 2026-12-29 with the finished fourteenth package, with a crash at 14 moments around that save.

### The port with Helix mode (`main` since b878aac4): after a formatter, the next letters go into the first line

- **Where:** `rebase_felix_views_for` in `red/editor/felix/input.blood`, called by `finish_document_edit` in `red/editor/documents/changes.blood`. A formatter replaces the whole text, and Helix's selection goes to the start of what was replaced.
- **How it happens:** in Helix mode, with `one`, `two` and `six`, press `j`, and let a formatter add a line, by hand or on save. The cursor is still drawn further down, but `iZ` types into the first line.
- **After a reload,** the letters go to the right place, but the cursor is drawn at its old one until the next key. **While you type,** a reload that changes your own line moves the insertion to the end of that line.
- **What's lost:** nothing, `u` brings everything back.
- **Status:** tried on 2026-12-31 in a test with 36 cases, on the nineteenth package joined with `main`. For `main` itself, only read in the code: it replaces the text there in the same way. In Rust red 881ac1915, a formatter replaces the whole text, too (read, not tried).
- **Repaired** on `with-helix`, for the twentieth package. Test: `red/editor/felix/outside_edits_tests.blood`. No installed package has Helix mode yet.

### red 881ac1915 and the port: after `VjI`, a click into another file in Insert mode types into that file

- **Where:** `pending_select_action`, the actions that Escape repeats in the other lines of the selection. It doesn't know which file it belongs to.
- **How it happens:** no key of your own is needed. File A has `one`, `two` and `six`, and B is open in a split with `other`, `last` and `end`. Select `two` and `six` with `Vj`, press `I`, type `cd`, click behind `end` in B, type `y` and press Escape. B's third line is `cdeyndy` instead of `endy`, and `six` gets nothing.
- **With a key of your own for `NextWindow`,** A is affected too: its first selected line gets the `y` from B, because Escape also repeats the change of window. After going back to A before Escape, A is right, but B has the `y` twice.
- **Only after `V` and `I`.** After `I` or `A` on a Ctrl-V block, the other file only gets what was typed there, and the second line of the block stays without the text.
- **What's lost:** nothing, but there's text that nobody typed, and a save writes it to the disk. `u` in B takes it back in both, one letter at a time.
- **Way out:** press Escape before you click into another file or go there.
- **In the same file,** a click after `VjI` does something similar: `cd`, a click behind `one`, `y` and Escape give `oneyy`. No repair is planned for that.
- **Status:** tried on 2026-12-31 by Port agents in real windows with homes of their own, 881ac1915 and the installed eighteenth package: the same text in all 19 cases.
- **Repaired in the port** after the nineteenth package, on `rows-in-own-file`: once you're in B, Escape types nothing for A's other lines any more, also not after going back to A. So `six` doesn't get `cdz` then. `follow_insertion` in `red/editor/insert_keys/stop.blood` ends them. A look at a terminal still changes nothing. Test: `red/editor/edit/rows_in_own_file_tests.blood`.

### red 881ac1915 and the port up to the fifteenth package: if a file changes on disk while you're in Insert mode, your next letters can go into another line

- **Where:** `reload_changed_file` in `src/editor/file_watch.rs` and `red/editor/file_watch/conflicts.blood`. red reloads a file without unsaved text by itself, and puts the cursor back on its old line number.
- **How it happens:** open a file with `file one two`, press `A`, and let another program add the line `above` before it. Then type `two`: the file says `abovetwo`. It needs neither a key of your own nor a plugin, only Insert mode without unsaved letters, for example after `A` while an agent or a formatter works on the same file. Ctrl-U there deletes the old text of that line.
- **Way out:** press `u`, or look where the cursor is before you type.
- **An external formatter on save does the same** (`replace_document_text` in `red/editor/save/before_format.blood`, `format_current_buffer_with_external` in `src/editor/save.rs`): with `on_save = true` and a key for saving in Insert mode, a formatter that adds or removes lines above sends the next letters into another line. With `"Ctrl-x" = "Save"` in `[keys.insert]`, a file with the line `file`, and a formatter that puts `above` in front: `Aone`, Ctrl-x, `two` gives `abovetwo` and `fileone`. One that a language server runs doesn't, because the cursor follows that.
- **Ctrl-U, Ctrl-W and Backspace go on in that other line:** right after the change, they delete old text there. `u` brings it back. Tried on 2026-12-30 with the finished fifteenth package and 881ac1915, both the same.
- **Ctrl-U after an edit by a language server,** by a formatter, or by a completion that adds a line above: it deletes the whole line, also the old text in it. `u` brings that back.
- **Status:** tried on 2026-12-29 with the finished fourteenth package and 881ac1915, both the same.
- **Repaired in the port** on `edits-while-typing`: in Insert mode, the cursor stays with its text, and so does the start of the insertion. Ctrl-U then deletes what was typed, before and after such an edit, and nothing older. Outside of Insert mode, since `selection-after-reload`: after a reload, a formatter or trimming, cursor, running selection and window follow the text. After an agent's or a server's edit, they're as in Rust red 881ac1915. Tests: `outside_edits_tests.blood`, `outside_edits_random_tests.blood` and `edits_while_typing_tests.blood` in `red/editor/edit`.

### red 0.18.1: after a selection with the mouse in Insert mode, `.` runs the typed text as commands

- **What happens:** in Insert mode you double-click a word, or drag over some text. Escape ends the selection, and you're back in Insert mode. You type something and press Escape. Now `.` doesn't insert that text again, it runs its letters as commands. After `dd`, the line is gone. Other texts can change, yank or record something.
- **What's right:** the text that you type goes into the file as it should. A single click does no harm. `ZQ` doesn't quit.
- **In Neovim** (0.12.1, tried with `i`, Ctrl-o, `v`, Escape, `dd`, Escape, `.`), `.` inserts the text again.
- **Where:** `record_semantic_change_event` in `src/editor.rs:12595`, and `red/editor/repeat/record.blood` in the port. It collects the keys of a change from its start. The selection ends the insertion, and after Escape a new change starts when Insert mode is already on. So the key that started Insert mode is missing, and `.` plays the letters in Normal mode.
- **With a count or in a macro** it's the same: `2.` deletes two lines.
- **Way out:** `u` takes the change back, after `2.` once for each line. Or press Escape twice after the selection, and then `i` again.
- **Related:** in both reds, Ctrl-o, `v` and Escape in Insert mode end in Normal mode, in Neovim in Insert mode.
- **Status:** tried on 2027-01-01 in the finished twenty-first package and in Rust red 0.18.1, both alike. Found with seed 8721 of `tools/compare-keys --more`. There, `q b` was typed, and `.` started to record a macro in Rust red.
- **Repaired in Rust red** on the branch `fix/dot-after-mouse-selection` (3eeb81bcf, 08e9546f2 for macros, and ced5f7181 for `J`, `gJ`, `gq` and `gc`), which isn't released yet. A click or a selection that moves the cursor ends the recorded insertion, and a new one starts at the new place. A click on the cursor's own place doesn't.
- **Repaired in the port** on `dot-after-mouse` in the same way. So after a click, too, `.` repeats only what was typed after it. Before, it repeated the letters from before the click as well. After a command on the selection, such as `d` or `c`, `.` repeats the text typed after it, or the command if nothing was typed. `J`, `gJ`, `gq` and `gc` are repeated on as many lines as the selection had, and a count before `.` doesn't matter for them, as in Neovim. Helix mode has an insertion of its own and stays as it was. Tests: `red/editor/insert_keys/mouse_tests.blood` and `red/editor/felix/typing_with_mouse_tests.blood`.
- **Not part of it:** playing macros that were recorded with the mouse. They hold only the typed keys.
- **New with that repair in Rust red:** after `u`, `U` or `~` on a mouse selection in Insert mode, `gv` selects one character too many, and after a triple click also the next line. `d` then deletes it, and `u` brings it back. It's the entry "`gv` selects one character too many after a change", which a mouse selection didn't have before. The port selects the same text again, as Neovim does (`gv selects the same text after a command on a mouse selection` in `red/editor/insert_keys/mouse_tests.blood`). Red has repaired it in #685 (e8f10ba73), which isn't released yet.
- **Also new with it in Rust red:** press the mouse behind the end of a line in Insert mode, drag into the next line, and press `y`. The next letter then goes in front of the line's last one: `abqc` instead of `abcq`. Red notes the place for the way back to Insert mode only for commands that change the text, and in Normal mode the cursor can't stand behind the last letter. The port isn't affected, because it limits the cursor only after the whole step (`a command that changes nothing leaves the place behind a line for typing` in the same file).

### red 0.18.1 and the port: redo after a click in Insert mode puts the cursor where the click was

- **What happens:** in `Ab Cd Ef`, press `i`, type `x`, and select a word further right with the mouse. Press `u` for lower case, type `Y`, press Escape, then `uuu` and Ctrl-r. The `x` comes back, but the cursor is where the mouse was pressed or one place before it, not at the `x`.
- **In Neovim** (0.12.1) the cursor is at the `x`.
- **Why:** the undo step of the `x` ends only when the selection starts. So it notes the cursor from after the click.
- **What's lost:** nothing, the text is right.
- **Red's repair of `.`** (the entry above) moves that cursor one place to the right, and the port follows it. Both reds are wrong with and without it.

### red 881ac1915 and the port: after a key to another file in Insert mode, Ctrl-U can delete older text there

- **Where:** `insertion_stop` in `src/editor/insert_keys.rs` and `red/editor/insert_keys/stop.blood`. It keeps the place where the insertion started in the old file.
- **How it happens:** it needs a key of your own in `[keys.insert]`, such as `"Ctrl-x" = "NextBuffer"` or `"NextWindow"`. Type `X` at the end of a line in one file, press the key, and type `abc` in front of `words` in the line `two words` of the other. Ctrl-U then leaves `words`: `two ` is gone as well.
- **What's lost:** nothing for good, `u` brings it back.
- **Status:** tried on 2026-12-30 with the finished fifteenth package and 881ac1915, both the same.
- **In the port,** `edits-while-typing` starts the insertion anew in the other file. Test: `red/editor/edit/outside_edits_tests.blood`.
- **A terminal isn't such a file:** the insertion waits while one is in front, as in Rust red (recording `random_8` in `terminal_windows.jsonl`), and so do its undo step and several cursors. If an agent, a server, a reload, a formatter or a revert changes the file meanwhile, the insertion ends and starts anew when you come back. Then Ctrl-U and Ctrl-W delete only what you type from there. Several cursors go on as one, and `I` in Visual mode no longer writes into the other rows. If Insert mode ends in the terminal, the undo step in the file ends, too. Tests: `red/editor/edit/waiting_insertion_tests.blood`.

### red 881ac1915: after a language server's rename while you type, the cursor is behind the word instead of in front of it

- **Where:** a server's edit in the file you're typing in, here through an agent's `lsp_apply_edit`.
- **How it happens:** a file with the lines `old` and `old = old`. Press `i` in front of the first `old`, and let an agent rename all three to `renamed`. The cursor is on the last letter of the new word (column 6). The next letter would go in there.
- **In Neovim 0.12.2,** with `vim.lsp.util.apply_text_edits` and the same edits, the cursor stays in front of the word: `x` gives `xrenamed`.
- **What's lost:** nothing.
- **Status:** read from the recording (row 239, step 12 in `red/editor/fixtures/agent_servers.jsonl`), not tried in 881ac1915. Whether red's pull request 677 changes it isn't known. With the pin that contains it, the row gets recorded again.
- **In the port,** the cursor stays in front of the word since `edits-while-typing`. For that, the recording changed in this one place, with the user's yes (`QUESTIONS.md`, "Decided").

### red 881ac1915 and the port: reverting a step with several Backspaces puts the letters back in the wrong order

- **Where:** `revert_transaction` in `src/editor.rs:9511` and `red/editor/edit_history.blood`. It puts several deletions at one place back in the reverse of the order in which they happened. That's right for a deletion and a new text at one place, but not for one Backspace after the other.
- **How it happens:** in `xyfoo`, move to the `f`, press `i` and Backspace twice, then Escape. Open the edit history with `:AgentHistory` and press `r` on that step: the line is `yxfoo`. If the cursor starts one letter further right (`a` instead of `i`), it's `xfyoo`.
- **Way out:** `u` takes the revert back. Undo itself always gives the right text, so press `u` instead if the step is the newest one.
- **Status:** tried on 2026-12-30 with the finished fifteenth package and 881ac1915, both the same.
- **Fix:** work out each place in the text as it is after the reverts before it, newest first, as undo does. The port still does the same as Rust red.

### red 881ac1915 and the port: after `I` in Visual mode, a line added above sends the letters into the wrong rows

- **Where:** `pending_select_action` in `src/editor.rs` and `red/editor/edit/blocks.blood`. It keeps the numbers of the selected rows until Escape.
- **How it happens:** press `vjI` on two lines, and let another program add a line above before you type. Then `XY` and Escape: the letters are in the new line and the first of the two, not in the second.
- **What's lost:** nothing, `u` takes the letters out again.
- **Status:** tried on 2026-12-30 with the finished fifteenth package and 881ac1915, both the same.
- **Repaired in the port** on `selection-after-reload`, as in red's pull request 677: the other rows move along with their lines, and only rows whose line is gone are given up. Tests: `outside_cases_tests.blood` and `outside_edits_places_tests.blood` in `red/editor/edit`.
- **A reload by a key of your own** after `VjI` counts as something you typed, so the port repeated it for each row, and it took the letters away again. The port leaves it out now. Rust red has the same code. Not tried there.

### red 881ac1915 and the port: a completion that also edits lines above can empty a line that has only spaces

- **Where:** `generated_indent` in `src/editor.rs` and `red/editor/completion/apply.blood`. It remembers the line whose indent nobody has touched by its number, and a completion doesn't change it.
- **How it happens:** a line with only spaces, an indented line below it, and `o` there. Take a suggestion before you type a letter, one that adds two lines above, such as an import. When you leave Insert mode or the line, the old line with the spaces is now at that number and loses them. The same happens if the completion removes lines above.
- **What's lost:** only spaces, never a line with letters. `u` brings them back. It's easy to miss, because the line looks the same.
- **Status:** tried on 2026-12-30 with the finished fifteenth package and 881ac1915: Escape, an arrow and a click, all the same.
- **The same behind the command line:** open it with a key of your own in Insert mode, right after `o` on an indented line. If an agent, another program, a forced reload, a formatter or a language server adds or removes a line above in the meantime, another line with only spaces can lose them as soon as you type somewhere else in Insert mode. Tried on 2026-12-31 for a changed file, with the finished seventeenth package and 881ac1915, both the same (`behind_command_line.py` in `.jobs/undo-trials`).
- **Repaired in the port** on `edits-while-typing`, both. Tests: `outside_edits_tests.blood` and `outside_edits_endings_tests.blood` in `red/editor/edit`.

### The port: a change from outside moves a running selection off its text (open for agents and servers), and up to the eighteenth package, Ctrl-U with several cursors deletes older text

- **A running selection** (`v`, `V`, Ctrl-V) keeps its line numbers when a reload, a formatter, an agent or a language server changes the file. In a file with the lines a, b, c and d, `jVj` selects b and c. If a line arrives above them after that, `d` deletes a and b after a reload, and one line too many after an agent's or a server's edit. In Normal mode, the cursor keeps its line number after a reload or a formatter, so `dd` hits another line.
- **Several cursors in Insert mode:** if the file changes while you type, only one cursor goes on, and the others are dropped without a word. It has also lost the place where the typing started, so Ctrl-U deletes back to the start of the line and Ctrl-W to the start of the word. With aa, bb and cc, cursors in column 1 of the first two lines, `i`, a new line above, `XY` and Ctrl-U, the old `a` in front is gone, too. Without a change from outside, both keys stop at the right place.
- **What's lost:** nothing for good, `u` brings it back.
- **Way out:** press Escape and select again if the file changed. With several cursors, no Ctrl-U or Ctrl-W after such a change.
- **Status:** tried on 2026-12-31 in tests. The several cursors on 56ba4f75, whose program is the eighteenth package's, after a reload and an agent's edit. The selection on the branch `selection-after-reload`, with all six: an agent, a changed file, a forced reload, a formatter by hand and on save, and a language server. Rust red's pull request 677 repairs both, but for a running selection I only found a new text from a file, a formatter or an agent there, no server's edit (read, not run).
- **Still open after an agent's or a language server's edit:** in Normal and Visual mode, the cursor and a running selection are as in Rust red 881ac1915, so `d` can delete one line too many. Recordings of agents and servers say where the cursor is then. The finished repair for these two is on the branch `front-follows-text` (2f21114d). It comes with the pin that contains red's pull request 677, with new recordings.
- **Repaired in the port** for the nineteenth package, on `selection-after-reload`:
  - After a reload, a formatter or trimming, cursor, running selection and window stay with their text (`red/editor/edit/front_places.blood`). The selection always ends at the cursor, also if a line got shorter. A window at the start of the file goes on showing it while the cursor is visible, as Rust red's recording `a_program_moves_the_lines` wants it. A file that isn't in front opens where it did before this package. Tests: `front_places_tests.blood`, "the cursor and a running selection stay at their text after a reload or a formatter" in `outside_cases_tests.blood`, and "a file that isn't in front keeps its line number, and after an agent's edit its line" in `waiting_insertion_tests.blood`.
  - For all six: all cursors go on, and Ctrl-U and Ctrl-W stop where the typing started (`move_inserting_cursors` in `red/editor/multi_cursor/insert_keys.blood`). Tests: "every cursor stays at its text" and "cursors in lines that become one line delete no older text" in `outside_cases_tests.blood`.

### red 881ac1915 and the port: an agent's edit or a forced reload while you type lands in your own undo step

- **Where:** `begin_transaction_with_origin` does nothing while a step is open (`src/undo.rs:351`, `red/text/undo/history.blood`). An agent's edit (`src/editor.rs:9102`, `red/editor/agent/write.blood`) and `ReloadFile(true)` (`src/editor.rs:21753`, `red/editor/actions/files.blood`) then go on in the user's open step and end it.
- **The agent's edit:** it needs nothing but Insert mode. One `u` then takes back both, the agent's edit and what you typed, and redo brings both back. The step counts as yours, not the agent's. After it, each letter you type is an undo step of its own, and Ctrl-U deletes the line back to its start, also what was there before. `u` brings that back. Letters that you type between the agent's reading and its edit are safe: red refuses that edit as out of date. And if the file has unsaved text, red asks before the edit. Tried in both reds with a stand-in for the agent.
- **The forced reload:** it needs a key of your own in `[keys.insert]`. The letters you just typed are gone, and neither `u` nor redo brings them back, because one step has the letters and the reload. Outside of Insert mode, `u` brings them back. Tried on 2026-12-29 with the finished fourteenth package and 881ac1915.
- **A plugin's edit above a new line with an indent:** if you open a line with `o` above a line that has only whitespace, a plugin deletes a line above both, and you press Escape, then red can delete the whitespace of the old line instead of the new one's. `u` brings it back. Read in the code, in the port.
- **An external program that undoes its own edit in the file you're typing in:** Ctrl-U still counts from where you started typing before, so it can delete old text. Read in the code, in the port.
- **Way out:** press Escape before a reload, or when you see that the agent edits the same file.
- **Formatting by hand while you type** does the same: one `u` takes back the letters and the formatting. The text is right. Tried on 2026-12-30 with the finished fifteenth package and 881ac1915.
- **After an arrow key and such an edit,** each letter is an undo step of its own.
- **Repaired in the port** on `edits-while-typing`: `edit_while_typing` in `red/editor/edit/outside.blood` ends the open step, gives the edit one of its own and lets the typing go on in a new one. An edit that changes nothing leaves everything as it was. A plugin's edit still behaves as in Rust red (question 7 in QUESTIONS.md). Tests: `outside_edits_tests.blood` and `edits_while_typing_tests.blood` in `red/editor/edit`.

### red 881ac1915 and the port: after a formatter or another program has changed the file, `gv` and `:'<,'>` can cover all of it

- **Where:** `src/undo.rs:157` and `update_mark_anchors` in `red/editor/edit/anchors.blood`. If an edit replaces the text around a selection, the start of the selection goes to the start of the new text, and its end behind it. A reload and a formatter program replace the whole text at once, also if only one line is different.
- **What happens:** you select a line and leave Visual mode. Then the file changes on disk, you reload it with `:e!`, or a formatter program changes it on save. It doesn't matter which line it changes. After that, `:'<,'>s/…` works on the whole file, and `gv` selects all of it. If nothing in the file changes, the range stays right.
- **Less far:** a language server that replaces the selected line, also when it formats on save, makes the range one line too long. If it changes another line, the range stays right. An agent's edit does the same in the port's tests. Rust red also replaces whole lines there (`src/editor.rs:9000`), but that's only read in the code.
- **Mode:** the same in Normal and Insert mode.
- **Shortest test:** a file with `one`, `two words`, `three`, `four` and `five`. Press `jV` and Escape, let another program turn `four` into `four more`, wait for the reload, and type `:'<,'>s/^/>/`. All five lines get a `>`. In Neovim 0.12.2 it's only the second line, after `:e`, with `autoread`, and if a script replaces the line.
- **Way out:** select the lines again right before `gv` or `:'<,'>`. One `u` takes the replacement back. In the seventeenth package, a second `u` takes back the outside change too, and then the range is right again. In Rust red it stays too long.
- **Only in the port:** if the new text has as many characters as the old one, the range stays right.
- **Status:** tried on 2026-12-31 with the finished seventeenth package and 881ac1915 (`selection_ends.py` in `.jobs/undo-trials`), found by a test on `edits-while-typing`.
- **Marks and the jump list, too:** `'a`, `` `a ``, `'A` and Ctrl-O go to the last line after a changed file, a forced reload or a formatter program, and `` `. `` to the first one. `d'a` then deletes everything between. After a server has replaced the marked line, they are one line too low. Tried in the same way (`places_after.py`).
- **Repaired in the port** on `selection-after-reload`: `red/editor/edit/kept_places.blood` compares the old and the new text of such a replacement, and the selection, marks and jumps stay with their lines, also after undo, redo and a revert. Tests: `places_after_outside_edits_tests.blood` in the same folder. The expected lines come from Neovim 0.12.2.

### The port: if somebody else splits or joins the line you're in, the cursor or a running selection can end up in the other half

- **Where:** `red/editor/edit/outside.blood` for typing and `red/editor/edit/front_places.blood` for the other modes. Both know where whole lines went, but not that one line has become two.
- **What happens while you type:** a file has the line `abcd`. Press `i` in front of the `c`, and let a formatter or an agent turn the line into `ab` and `cd` before you type a letter. The next letter goes behind `ab`, not in front of `cd`. It only happens right at the new line break.
- **In Normal and Visual mode:** if a formatter splits or joins the line, the cursor and the start of a running selection stay in the first half's line, so `x` or `d` hits another text. After an agent's or a server's edit, a running selection stays as in Rust red 881ac1915, and so does the cursor after an agent's.
- **What's right:** marks, the last selection (`gv`), and text that you've started to type, also with Ctrl-U.
- **What's lost:** nothing for good, `u` brings it back.
- **Status:** tried on 2026-12-31 on `with-helix` with 560 cases: eight ways to split or join, an agent, a changed file, a forced reload, a formatter by hand and on save, and a language server in two ways. Of 112 each, the cursor is wrong in 15 if nothing is typed yet and in 50 in Normal mode, and a running selection in 70. Rust red wasn't tried.
- **No repair yet:** it waits for red's pull request 677, which gets one of its own. `red/editor/edit/split_lines_tests.blood` has all cases and the numbers of the wrong ones, which a repair has to bring down to 0.

### The port: after an edit from outside that changes nearly every line of a long file, a second window can be off by a line

- **Where:** `paired_lines` in `red/editing/paired_lines.blood`. If comparing the texts takes longer than 250 ms, the changed lines pair by their place. If lines were also added or removed, a place is off by as many.
- **What happens:** with 2 MB, every line changed and two lines added above, the other window went along by one line instead of two. The text is right. Before `selection-after-reload`, the window jumped to the end of the file.
- **Status:** measured on 2026-12-31, in one run each. Not tried in Rust red.

### The port: a mark whose line is gone from the end of the file shows the next line that's added there

- **What happens:** delete the last two lines from outside, one with the mark `a`. `'a` goes to the last line that's left. If somebody then adds a line at the end, `'a` goes to that one. `u` brings the mark back to its old line with the text.
- **Way out:** set the mark again.
- **Status:** found on 2026-12-31 by red's random test (`lines_random_tests.blood`) with other seeds, such as 210, 565 and 938. Not repaired: moving the mark to a line that's still there would make undo lose its old place. Neovim 0.12.2 keeps the line number after a reload, so its mark also ends up on new lines, and `u` brings it back, too.
- **Red's pull request 677** does it the other way (read, not run): `move_marks` puts such a mark on the last line that's left, with its place and its fallback. It stays there when a line is added, but `u` probably can't bring it back to its old line.

### red 881ac1915 and the port: a file that another program empties and writes again is shown empty in between

- **Where:** `OpenFileWatcher` in `src/editor/file_watch.rs` and `red/editor/file_watch/watcher.blood`. It reported the empty file at once.
- **What happens:** all marks and the cursor went to the first line, because the empty text had no other place.
- **Repaired in the port** on `selection-after-reload`, as in red's pull request 677: an emptied file has 0.75 s to get its new text. A file that stays empty is shown empty after that. Test: `red/editor/edit/outside_marks_tests.blood`.

### The port: `u` of a reload can bring back an older selection although a newer one is still there

- **Where:** `replay_replacements` in `red/editor/edit/replace_range.blood`. `removes_text` looks at the whole replaced text, and a reload in Normal mode replaces all of it. So the newer selection counts as gone.
- **What happens:** `gv` and `:'<,'>` have the selection from before the reload. No text changes.
- **Status:** only read in the code, in the review of 2026-12-31. `main` does the same, and Neovim always goes back to the older selection there. Not repaired.

### The port: some edits from outside are compared twice

- **Where:** `commit_agent_edit` in `red/editor/agent/write.blood` compares the text for the places and again for the lines that change, both within the same 250 ms. If one comparison takes 125 to 250 ms, the second one can give up, and places then only keep their line. Undo and redo compare once in `replay_replacements` and once for the windows, each with 250 ms of its own.
- **What happens:** very long files take longer than necessary, up to half a second for `u`. The text is right.
- **Status:** only read in the code, in the review of 2026-12-31. Not repaired.

### The port up to the thirteenth package: after `J`, a replacement over the selection also changes the line below

- **Where:** `update_mark_anchors` in `red/editor/edit/anchors.blood`, since 263d06e5 (2026-12-24), so in every package so far. The end of a selection stays on its character if an edit keeps the number of characters. `gv` needs that after `~` and `r`. `J` puts a space where a line break was, and that keeps the number too. Only the line of the mark wasn't worked out again, and the range `'<,'>` reads that line.
- **What happens:** you join the lines of a selection and then replace something in `'<,'>`. The line below the joined one changes as well, although it was never selected. It doesn't have to be the selection itself: a `J` further up in the file does the same, and `r` with Enter further up takes the line above along. `gJ` doesn't, because it puts nothing in between.
- **Shortest test:** a file with the lines `one bee`, `two cat dog`, `three`, `four bird` and `last`. After `2GVjJ`, Escape and `:'<,'>s/\w+/X/e`, the fourth line is `X bird`. Rust red and Neovim 0.12.2 leave it alone.
- **Way out:** select the lines again right before `:'<,'>`. One `u` takes the replacement back.
- **Saved sessions:** a session saved by one of these packages can still bring a wrong line along. It's right again after the next edit in that file, or the next selection.
- **Status:** confirmed in 443a92b2 and in the eighth, ninth, tenth, twelfth and thirteenth package. Repaired with PR 55, in the fourteenth package, and `red/editor/edit/selection_range_tests.blood` fails without it. Found by `tools/compare-keys --more`, seed 7197.
- **Still different after the repair,** without a change of the text: after `VjJ`, `` `> `` goes to the start of the second part, and in Rust red and Neovim to the end of the line. That isn't about joining: after `Vj` and Escape alone, both reds keep the cursor's column for `` `> ``, and Neovim takes the end of the line. After `r` with Enter over two characters, `'>` is one line lower than in Neovim.

### red 0.18.0 and the port up to the ninth package: an agent's `RM -rf` runs without a question in a terminal that you handed over

- **Where:** `looks_destructive` in `src/agent_tools/terminal.rs`, and in the port in `red/terminal/approval/checks.blood`. Both look for `rm`, `sudo` and `doas` in small letters. A Mac's disk usually ignores the case, so `RM` starts `rm`.
- **What happens:** you hand one of your terminals to Claude Code or Codex so that it may run commands there. Red still asks before `rm -rf x` and `sudo ls`. With `RM -rf x` or `SUDO ls` it doesn't, and the command runs.
- **Since when:** in the port since it has terminals, in red's releases since 0.18.0.
- **Way out:** hand no terminal over, or watch what runs there.
- **Shortest test:** `tools/check-editor RED asks_before_harm`, with the stand-ins for both agents. It deletes a file of its own.
- **Status:** confirmed on macOS with Codex's stand-in in the installed port e5926675, and with small tests for both agents. `sudo` only with the small tests. Rust red 0.18.0 has the same code there and wasn't tried. No model was ever seen writing a command that way.
- **Fixed in red** with #661 (ac77eb881), which will be in 0.18.1. **The port** does the same from the tenth package on.

### red 0.18.0 and the port up to the ninth package: `red --resume` refuses if the crashed session's folder is gone

- **Where:** `src/startup.rs:61`, and in the port `prepare_session_editor` in `red/startup.blood`. Both change into the session's folder first, and end if that fails.
- **What happens:** red crashes with unsaved text, and the folder in which it was started gets deleted or renamed, for example a worktree. From then on, every `red --resume` ends with "Error: No such file or directory (os error 2)". The text is still there, even if its file is in another folder. But red doesn't say which folder is missing, and it always chooses the same session again.
- **Way out:** make an empty folder with the same path. Then `red --resume` shows the text. The path is the `cwd` in the newest `latest.json` under `sessions`, in red's settings folder.
- **Shortest test:** `mkdir gone; cd gone; red ../text`, type a word, wait seven seconds, `kill -9`, `cd ..; rmdir gone; red --resume`.
- **Status:** confirmed on macOS with the finished Rust red 0.18.0 and the ninth package. Both refused twice, and both showed the text once the folder was there again.
- **Fix:** start in the current folder, say which one is missing, and leave the saved session of the current folder alone.
- **For the port** that should come with `unsaved-after-crash`. There, a crashed session goes before newer ones, so one like this would block all others.

### red 0.18.0 and the port up to the ninth package: `red --stop` on a full disk ends the session, and unsaved text is lost

- **Where:** `shutdown` in `src/editor.rs`, and in the port `finish_session_writes` in `red/editor/session/snapshot.blood`. Both only log it when the last recovery copy can't be saved. By then `--stop` has its answer already.
- **What happens:** a detached session has unsaved text, and the disk is full. `red --stop NAME` ends it with status 0 and no message. What didn't fit onto the disk is gone, also for `red --resume`. While you type, red does warn: "Crash recovery is not being saved; check free space and permissions or reduce open-buffer size".
- **Way out:** make room before you stop the session, or attach and save with `:w` first.
- **Shortest test:** a home on a disk image of 24 MB, `red --detach=work text`, wait about five seconds, fill the disk, type a word, detach, `red --stop work`, make room, `red --resume`. Rust red shows the file as it is on the disk. In the port a single word survived, because its journal still had room for it. Of a line and 3,000 pasted lines, only the first line came back.
- **Status:** confirmed by Port catch-up on macOS with the finished Rust red 0.18.0 and the eighth package. The ninth has the same code there and wasn't tried.
- **Fix:** save before the answer. If that fails, `--stop` says why and the session goes on. Planned for the port in a branch on top of `stop-waits`.

### red 0.17.0 and newer (881ac1915): `d`, `c`, `y`, `>` or `<` in the listing of a folder locks the keyboard

- **Where:** `drive_file_vim` in `src/editor/file_vim.rs:404` (245 in 0.17.0). In a listing it refuses every key before Vimlet sees it. But the operator already waits for its motion by then, and so every key after it goes there too: Escape, Ctrl-C and `:`.
- **What happens:** open a folder with `:e folder` or `red folder` and press `d`. From then on red only says "Directory buffers are read-only". No command runs any more, so you can't save unsaved text in other files, and you can't quit. Clicking, Ctrl-w and the pickers' keys don't help either. A count before `f` (`2f`) and a register before `gc` do the same, and in Rust red `gu` does too.
- **Way out:** close the window or run `kill PID` from another terminal, start `red --resume`, and open the file with `:b FILE`. Port core tried that with the port. Rust red 0.17.0 loses what you typed since the last snapshot that way (see "closing the window or `kill`" below).
- **Shortest test:** `:e folder`, `d`, Escape, `:q`.
- **Status:** confirmed in the real programs, with the recorder's copy of 881ac1915 and with the port 888d003b, by `tools/check-escape`. Not tried with the installed red 0.17.0, where the code is the same.
- **Fix:** let Escape through to Vimlet in a listing, because it changes no text, and end the waiting operator with every other refused key.
- **The port** does that since `listing-keys`.

- **Five of the 12 problems in red 0.17.0** listed in [PLAN.md](PLAN.md#problems-in-rust-red-that-the-port-fixes): a stuck language server freezes the editor, a reload during a save loses that save and makes `:q` hang, a plugin that can't save ends the editor, a crash while saving can empty the settings file, and a stuck plugin helper holds up quitting. The first three are confirmed with `probes/redproblems/run.py`, the last two suspected.

### red 0.17.0 (881ac1915): red goes on without its terminal

- **Where:** `try_read` in `vendor/crossterm/src/event/source/unix/mio.rs`. A closed terminal gives an empty read, and that counts as "nothing yet". Nothing else looks whether the terminal is still there.
- **What happens:** if the terminal closes and red doesn't get the signal for it (SIGHUP), red goes on where nobody sees it, with 1.5 % of a processor. With the port, `--resume` then said that the session is still open in another window. Not tried with Rust red.
- **Way out:** `kill PID`. With the port, the unsaved text came back with `--resume` after that, also after `kill -9`. Not tried with Rust red.
- **Shortest test:** `trap '' HUP; red FILE` in a terminal, and close its window.
- **Status:** confirmed on macOS with the recorder's copy of 881ac1915: still there 20 seconds later, both when the terminal closes at once and after 14 seconds. Not tried on Linux.
- **Fix:** end after several empty reads right after each other. A single one can be a Ctrl-D in line mode.
- **The port** had this too, up to the eighth package. Its check only asked `poll`, which says nothing about it on macOS, so red ended only when it had something to draw. A Ctrl-D in line mode also left it without a keyboard for good. Both are repaired since `closed-terminal`, with tests in `tools/check-tty` and `tools/check-editor`.

### The check `blood_moments` can fail if the computer stalls

- **Where:** `shapes_after` in `tools/check-editor`, and `MAX_STEPS_PER_FRAME` and `GIVE_UP` in `red/blood_mode/flow.blood`.
- **What happens:** the check waits a fixed time for each piece of the animation, and then wants a second without any drawing. If red falls behind, it draws the blood more slowly instead of jumping, for up to 9 seconds, as Rust red's `flow.rs` does. Then it's still drawing when the check wants silence: "red still draws".
- **Measured:** after `:blood`, red normally stops drawing after 4.6 seconds, and the check waits 6.5. With red stopped for 2.5 seconds in the middle, it stops after 7.1. The ninth package and the tenth's candidate do the same.
- **Seen:** once on 2026-12-28 with a724cacf, on a Mac with other work. After that 23 of 23 passed, and 23 of 23 with the ninth.
- **Status:** likely the cause, not proven, because the failed run has no times. Only the check is affected. It stays as it is for now.

### The check `one_last_snapshot` can fail on a loaded computer

- **Where:** `one_last_snapshot` in `tools/check-editor`, and `save_last_values` in `red/editor/prompt/saves.blood`.
- **What happens:** when red quits, it waits at most 100 ms for the preferences to be saved. If that takes longer, it writes the session with the mark that a plugin's value isn't saved yet, and later a corrected session. The check wants to see only one. Nothing gets lost.
- **Seen:** once on 2026-12-28 with the ninth package, on a loaded Mac. The files of that run show the corrected session with all values. After that it passed 20 of 20, and 20 of 20 with the eighth package, which has the same code.
- **Status:** explained from the code and those files. The 100 ms weren't measured in that run.

### The check `crash-files --replaced` read the file too early on a busy computer

- **Where:** `run` in `tools/crash_replaced.py`, up to the fifteenth package.
- **What happened:** after `:w!`, the check waited until red had drawn nothing for 0.4 seconds, read the file, and only then asked red whether the text is saved. If red stalled for longer than that, it saved in between. The check then said "red counts user-7-end as saved, but it was never in the file at that path".
- **Seen:** once in 60 runs on 2026-12-29 with 730763a0 (seed 22). The line is in the file of that run, with the 43 bytes that red reported. Red wrote it 0.4 seconds before it answered the check. Nothing was lost.
- **Shown:** with red stopped for 1.2 seconds right after `:w!`, the check fails with this message in 4 of 4 runs, two with 730763a0 and two with the fourteenth package.
- **Status:** repaired in the check. It asks red first and then reads the file. It also compares the times: if red counts the text as saved, the file must not be newer than red's answer. A slow red passes now. Tried with a red that really counts a text as saved a second before it's in the file: found in 20 of 20 runs. In 6 of them the check read the file 1.5 seconds after the answer, and only the times gave it away. The fifteenth package's program passes 12 of 12 there, and all 60 runs of the check on a Mac and on Linux.

### The port up to the fifteenth package: quitting sometimes takes up to a second on a busy Mac, and `quits_by_key` can fail then

- **Where:** `DarwinWatch.close` in Blood's package `watch` (`darwin.blood`), which red calls for its file watcher when it quits. The check is `quits_by_key` in `tools/check-editor`.
- **What happens:** closing stops the streams of FSEvents and then waits for their queue with `dispatch_sync`. On that queue, macOS signs the stream off with its own service for file events (`f2d_unregister_rpc`). If that service answers late, red waits, with everything saved already. The check waits 0.7 seconds after the key, then changes the size of the window and reports that red ended with that.
- **Measured** on 2026-12-29 with 730763a0 and the fourteenth package in turn, on a Mac with other work, eight at once. Three cases that quit, 200 runs each per program: normally 0.04 to 0.14 seconds, at most 1.15, over 0.7 seconds 4 times with 730763a0 and once with the fourteenth. 200 more runs per program of the repeated change alone: 9 times over 0.7 seconds with each. Every run ended with the right status. The cases that have to go on did so in all 600 runs per program.
- **Shown by** `sample`, started when red was still there 0.3 seconds after the key. It caught red waiting in 5 runs, 3 with 730763a0 and 2 with the fourteenth, and all 5 wait in that place. In the other 4 samples red was gone too soon to tell.
- **Seen in the check:** once on 2026-12-29 with 730763a0. That run left an orderly quit behind, with nothing lost. It took 0.87 seconds between the last snapshot and the end. That fits, but there's no sample of that run.
- **Not looked at:** whether Rust red waits in the same way, and Linux.
- **Status:** open. The check stays as it is for now. Its message could name the case, the status and the time. When red quits, the system cleans up the watcher anyway, so red might not have to wait for it at all. That needs a look at what else relies on the wait.

### The port up to the ninth package: letters typed within milliseconds before the window closes are lost

- **Where:** `run_turns` in `red/editor/interactive_turns.blood` and `drain_input` in `red/editor/run_loop.blood`. Red reads many keys at once, handles them for a few milliseconds and draws. If drawing fails because the terminal is gone, red ends, and the keys that it has read but not handled are gone. After SIGHUP it's the same.
- **What happens:** the check `closed_terminal` typed "unsaved" and closed the terminal in the same moment. `--resume` showed "uns". With the eighth package and SIGHUP, six runs each: the word was complete in 1 of 6 when the terminal closed at once, in 3 of 6 after 20 ms, and in all 6 after 200 ms and after a second.
- **Rust red 0.17.0** had no session to resume in any of these 24 runs, not even a second after the word. That's the entry about closing the window or `kill`.
- **Status:** confirmed on macOS. It stays as it is for the ninth package, because nobody types that fast before closing a window, and a repair changes the main loop.

### red's `main` since #650 (b4459e206, not in 0.18.0): a short command from Claude Code can keep red busy for minutes

- **Where:** `Line::read` and `Line::add` in `src/claude/rules.rs`. `eval`, `trap`, `alias` and the shells read their words as a line of their own, and the walk through the tree reads the same text again. Inside each other, that grows exponentially. `MAX_DEPTH` and `MAX_COMMANDS` don't count it.
- **What happens:** with any rule for Bash that denies or asks, `eval $(eval $(eval $(… a)))` with 20 levels (161 bytes) takes 1.7 to 2 s, with 22 levels (177 bytes) 4.8 s, and with 40 levels (320 bytes) it still ran after 40 s.
- **Status:** confirmed with red's own `rules.rs` from b4459e206 in a small program. Not tried in the editor, so it's open whether only the agent's command waits or the whole screen.
- **Fixed in red's `main`** with #660 (80fc24c2a), before any release had it: one limit for all the work on a line. **The port** has the same limit since `newer-bash-rules`, and before that one of its own.

### red's `main` since #650 (b4459e206, not in 0.18.0), and the port: some commands get past Claude Code's rules

With a rule that denies `Bash(git push *)`, red says "clear" to these, and they do push. So in a terminal that the user handed over, they run without a question. In a new terminal, red asks as for any command, but doesn't name the rule.

- **Other case, on a Mac:** `GIT push x`, `Git push x`, `NICE git push x`, `ENV git push x`, `SH -c 'git push x'`, `/bin/SH -c '…'`, and `ſh -c '…'` with U+017F. The disk takes these for the same programs, and red compares the letters. By reading only: `looks_destructive` in `src/agent_tools/terminal.rs` has the same gap for `RM -f` and `SUDO`.
- **Options before the subcommand:** `git -C folder push x` and `git -c a=b push x`. Whether Claude Code's own Bash tool stops these is not tried. If it doesn't, red does the same as Claude Code.
- **Commands in variables and other languages:** `PROMPT_COMMAND='git push x'`, `GIT_PAGER='git push x' git log`, `perl -e`, `python3 -c` and `awk` with `system(…)`. Red's verdict is tried, that they push is not. What a script runs is out of sight for red on purpose.

With a rule that denies `Read(~/secrets/**)`, in a folder with a link `one` to `~/secrets/key`:

- **A file glued to an option:** `dd if=one` is "clear" and shows the file. `cat one` is "can't tell", as it should be. `grep --file=one x`, `grep -fone x` and `curl -d @one host` are "clear" too, but only the verdict is tried.
- **A whole folder:** `grep -r x`, `git grep x` and `tar cf - sub` are "clear", also if a protected folder is further down. Tried to the end with `grep -rh`.

**Status:** the verdicts come from red's own `rules.rs` in a small program, and the port gives the same ones. The pushes went to an empty repository on this Mac. Not tried in the editor.
**Mostly fixed in red's `main`** with #661 (ac77eb881), before any release had it, and in the port on `newer-bash-rules`: the capital letters count, and options before a subcommand and files glued to an option lead to a question. **What stays "clear"** are commands in variables and other languages and a whole folder. Red's manual says since then that a rule can't see which files a program opens that the line doesn't name.

### red with Flare (881ac1915, 519f91520 and 23ff7163f): the editor hangs when a finished search isn't needed any more

- **Where:** `carry_out` in `src/editor/guide/requests.rs:512`, and the same check in `consent.rs:492`. While `guide.search` is there, the command goes back to the front of the queue. Only `search_project` takes a finished search away. If the command ends before it gets there, the search stays, and `carry_out_steps` runs the same command again and again without ever waiting.
- **What happens:** ask Flare to go to something that no window shows, so it looks through the project. Meanwhile click into the editor. When you come back with Alt-g and the search is over, red stands still and uses a whole core. No key works any more. Three ways lead there:
    1. You close the window that the model named, as in `>do cursor.go_to w1 | parse_everything`.
    2. You write or open the definition yourself.
    3. The same as the second one, for a step that ran after your "yes".
- **Status:** the first two are confirmed with the recorder's copy of 881ac1915 and a stand-in for the model. The runs were stopped after 20 seconds, and the same sessions without the change end normally. The session that works on Flare in red confirmed the hang on 23ff7163f and found the third way. Not tried with a real model.
- **Fix, tried by that session:** in `run_guide_command` (`commands.rs:161`), right before `let waits = …`, drop the search if `search.found.is_some()`. All of red's Flare tests pass with it, and four new ones for this.
- **Not this way:** our first proposal dropped the search in `requests.rs` and `consent.rs`. That ends the hang, but `waits` still counts the finished search as running, so a failed jump doesn't stop the steps after it. With `>do edit.join 2` as the next step, the join changes another file.
- **Also:** `skip_approved` in `consent.rs` can leave a search behind. That's only untidy.
- **Fixed in red's `main`** with #640 (70695f2d3), in another way: a step says itself that it waits for a search, a search that no step wants is dropped, and an offer replaces one that is still searching.
- **The port** does the same. `red/editor/detached/guide_search_tests.blood` has the four cases and a fifth: before it took over red's fix, the port ran an offer twice if the user chose it while another one was still searching.

### red 0.17.0 and newer: joining lines from Visual mode by a command ends the editor, and Flare can do it

- **Where:** `join_line_range` in `src/editor.rs`. It clears `selection` and `selection_start`, but red stays in Visual mode. The next drawing sets a selection without a start, and the one after that ends at `self.selection_start.unwrap()` in `update_selection_end`.
- **With Flare** (881ac1915, and the same code is in 519f91520): select a line with `V` or some text with `v`, press Alt-g and ask to join lines. As soon as the model answers with `edit.join 2`, red panics.
- **Without Flare:** a key of your own for `JoinLines` or `JoinLinesKeepSpaces` in Visual mode, without `EnterMode = "Normal"` after it. red ends with the next key. The default keys `J` and `gJ` have it and are safe.
- **Status:** confirmed. The key with the installed red 0.17.0 (`[keys.visual_line]`, `"F5" = { JoinLines = 2 }`), Flare with the recorder's copy of 881ac1915 and a stand-in for the model. Not tried with a real model, or with 519f91520.
- **Fix:** end Visual mode in `join_line_range`, or let `update_selection_end` start at the cursor if there's no start.
- **In red,** #638 (23ff7163f) is meant to fix it. Not tried with Flare.
- **The port** ends Visual mode after such a command (improvement 9).

### red: after a crash, `red --resume` may never show the crashed file

- **Where:** `has_unsaved_work` in `src/session.rs:682`. A text without a name always counts as unsaved, also after `:q` has kept it for the next start. So its session wins over every older one.
- **By hand,** in an empty folder with a file `a.txt`:
    1. `red`, type a few words, `:q`. It doesn't ask, because the next `red` shows them again.
    2. `red a.txt`, type something, and close the terminal's window.
    3. `red`, then `:q`.
    4. `red --resume` shows only the words from the first step, however often you try. What you typed into `a.txt` is still in `~/.config/red/sessions/`, but no command shows it.
- **Status:** confirmed with the recorder's copy of 881ac1915 and an empty home, with `kill -HUP` in place of closing the window.
- **Fix:** offer sessions first whose unsaved work isn't also in the workspace's file.
- **The port** does that. Found while looking for ways to lose text.
- **Still open in the port:** a text without a name that you delete on purpose stays in the old sessions of all windows that had it. Each of them then offers it again, one `--resume` after another, before an older crashed file. Every time it gets one step further, so nothing is lost.

### red: quitting after `red --resume` deletes a text without a name

- **Where:** `src/startup.rs:82`. `--resume` claims the workspace without reading it. Quitting then writes the resumed window's view over it (`persist_workspace_on_quit` in `src/editor/workspace_session.rs`).
- **By hand,** in an empty folder with a file `a.txt`:
    1. `red`, type a few words, `:q`.
    2. `red a.txt`, type something, and close the terminal's window.
    3. `red --resume`, then `:wq` or `:qa!`.
    4. `red` shows only `a.txt`. The words from the first step are gone.
- **Status:** confirmed like the one above.
- **Fix:** when `--resume` claims the workspace, remember its texts without a name that the resumed session doesn't have, and write them again when it quits.
- **The port** does that. If it can't read the workspace, it doesn't write to it.

### red: a damaged saved workspace is deleted without a word

- **Where:** `load_optional` and `write_with_fault_and_directory_hook` in `src/session.rs`, from line 594. If `latest.json` can't be read, red takes `previous.json` and says nothing. The next save then removes the damaged file.
- **By hand,** in an empty folder: `red`, type `apple`, `:q`. Again `red`, type `banana`, `:q`. Cut the last ten bytes off `latest.json` in the newest folder of `~/.config/red/workspace-sessions/`. `red` now shows only `apple`, and after `:q` no file has `banana` any more, although the damaged one still had it.
- **Status:** confirmed with the recorder's copy of 881ac1915 and with the port, each in an empty home. Found by Ada in the review `kept-texts-review`.
- **How likely:** red writes the file completely before it gets its name, so it takes a damaged disk or another program.
- **Fix:** before the save, move the damaged file aside, and say so.
- **The port** moves the damaged file to `damaged.json` next to it, before anything replaces it, and says so in red. It keeps only the last one per folder.

### Port: narrow gaps when another program writes at the same moment

The first three were found by Ada in the review `safe-saves-review`, by reading. None of them has been tried.

- **A damaged workspace file that another program replaces:** red checks `latest.json` and then renames it to `damaged.json` (`move_damaged_aside` in `red/session/damaged_workspace.blood`). If something puts a good file there in between, although red holds the lock, that one gets the name `damaged.json`, and red goes on with the version before it. Nothing is deleted. Other windows of red respect the lock.
- **A forced save that fails on a new file:** red then removes the empty file that it made (`remove_empty_file` in `red/text/buffer/disk.blood`). If another program puts a file with text there between the check and the removal, that file is deleted. Rust red doesn't have this: it leaves the empty file, and the next `:w` then takes it for somebody else's.
- **A "save as" that's refused while an older save waits for its formatter,** in a key's own list that quits afterwards: red takes the older save for this one, and quits after it. The text is in its own file then, only the copy is missing.

- **A known limit: another program writes into the crash journal, and only the file's times could show it.** While red checks the journal before it saves a snapshot (`scan_growing_journal` in `red/session/journal/read.blood`, the same since 2d009533 of 2026-12-23), it notices a write that keeps the length only by the file's times. Some Linux systems move those on in steps: 4 ms on kernel 5.15, where 19,992 of 20,000 quick pairs of writes got the same times. A write in the same step as red's own last one stays unseen, and the snapshot is saved.
  - **No text gets lost by it.** The snapshot itself has all texts. It's the same as a write right after the check, which no check can see. Reading the journal later finds the damage by its checksums: the test "every cut and byte flip yields only intact actions or an error" in `red/session/journal/read_tests.blood` flips a bit in each byte (`check_flips`).
  - **Rust red** has no journal. Reading ours twice for each snapshot would take time and only make the gap smaller, so it stays.

On a drive that doesn't number its files, red asks before it repairs a file that its own save broke, as for any file that somebody else has changed. That's the safe side, and `:w!` still works. The second review tried this one.

### The port up to the seventeenth package: a macro that stops early also ends what comes after it

- **Where:** `stop_macro` and `close_macro` in `red/editor/input/macro_play.blood`. They treated the limit of 10,000 keys, too deep nesting and an empty register like an error.
- **What happens:** if a macro reaches the limit while typing, the port goes back to Normal mode, and it forgets half a command such as `d`. After all three, the rest of a key binding doesn't run, such as `x` in `[{ PlayMacro = "b" }, "DeleteCharAtCursorPos"]`.
- **What should happen:** as in Rust red, the macro ends and nothing else changes. Insert mode stays, a `w` after the `d` deletes a word, and the binding goes on.
- **Shortest test:** `qboabcde`, Escape, `q3000@b` and then `l`. Rust red types the `l`, the port moves the cursor.
- **Status:** found by `tools/compare-keys` (seed 7327 with `--more`), confirmed in a terminal with 881ac1915. The text of the macro itself and `u` are the same in both, and so are real errors and Ctrl-C. No text gets lost. Repaired in the eighteenth package: these three only end the macro (`end_macro`), with tests in `macro_end_tests.blood`.

### Port: going back two versions after a crash can leave new text unprotected (known limit)

- **Where:** 443a92b2, the first version that reads short snapshots. It doesn't know yet that a session has to keep version 2 (`leaves_short_snapshot` in `red/session/write_directory.blood`, since f4832fa2).
- **What happens,** in exactly this order:
    1. The new port, with the second step of improvement 35, has a file of at least 1 MB without unsaved changes. Its `latest.json` is short and has version 2.
    2. It crashes, and `red --resume` runs with 443a92b2. That version reads the short snapshot and shows the right text.
    3. Its first snapshot is whole and has version 1. The short one becomes `previous.json`, with version 2.
    4. 443a92b2 crashes too, before its second snapshot. The second one would make `previous.json` version 1 as well, and the gap would be closed.
    5. `red --resume` runs with a port from before 443a92b2, such as 288d2aac. It can read `latest.json`, so it shows the text and lets you type. But it refuses to write a snapshot because of `previous.json`, and says "Crash recovery is not being saved".
    6. If that port crashes as well, what was typed in step 5 is gone. Everything from before is still there.
- **How to avoid it:** don't go back further than 443a92b2, the sixth package. Going back one version is safe: 443a92b2 reads the session and protects it, and an older version stops with a message.
- **Status:** confirmed with finished programs on 2026-12-27, in one of six cases. It stays as it is, because an installed 443a92b2 can't be changed any more.

### Port: Rust red in the port's own folder can leave a session that an old port can't protect (known limit)

- **What happens,** in exactly this order:
    1. The port leaves a session with a short snapshot, and Rust red goes on with it.
    2. Rust red writes one snapshot and stops. Its `latest.json` has no journal block, and the short one with version 2 is `previous.json`.
    3. A port from before 443a92b2 opens the session. It moves the journal to `failed-journals`, and can't write its first snapshot.
- **It ends** with the next snapshot that Rust red writes, because then `previous.json` is one of its own.
- **When it can happen:** only if somebody points Rust red at the port's folder. The port has one of its own.
- **Status:** found by the second review of improvement 35, 2026-12-27. Accepted by Port core.

### Port and red: another program that writes into the same file during a save can spoil it, and red says "written"

- **Where:** `write_buffer_contents` and `ensure_still_there` in `red/text/buffer`, and `write_buffer_contents` in Rust red's `src/buffer.rs`.
- **What happens:** before a save, red compares the file with what it last saw there, and asks if it's different. After it, the port only checks that it's still the same file, not what's in it. If another program writes into that file in between, the file can end up with a mix of both texts, or with the other one, and the text counts as saved.
- **How likely:** it takes a program that writes in place, without respecting red's lock, in the very milliseconds of the save. Most programs put a new file in the place of the old one, and the port notices that.
- **What's left of the text:** red compares open files with the disk about every quarter of a second. So it soon loads what's in the file into the window, without a question, because the text counts as saved. `u` brings the text back. After `:wq` nothing shows it: red has ended, and the file has the mix.
- **Status:** read in the code, not tried. The tests in `disk_meddling_tests.blood` replace or remove the file, they don't write into it.
- **Fix:** see "Read a saved file back before saying written" in `IDEAS.md`.

### Port, repaired: a discussion about a few lines never got into the agent's window

- **What happened:** with `A` on an inline answer, or "ask Agent" for its comment, the agent's window opened without the draft, and red said "Plugin call StageInlineAssistHandoff is not ported yet". The discussion stayed in the inline history. With Flare switched on, `Tab` in Flare did the same.
- **Cause:** `apply_plugin_request` in `red/editor/plugins/background.blood` refused nearly all actions of the agent and of completion that came through the plugins' queue. That was right until these areas were ported, and the inline requests came a day later (88377bdf, 2026-12-25). So it never worked in the port. A plugin of the user's that ran such an action got the same message.
- **Why no test noticed:** the recordings of inline requests start the action, but none follows the draft through the queue into the window. The try of Flare in a finished program did (2026-12-27).
- **Now:** the queue takes every action, as Rust red's does. A test beside the other ones for panels fails without that, and `tools/check-editor` hands over an answer and a comment as the user does (`inline_discussions`). It passes in Rust red too.

### red (881ac1915): `:bd` closes a removed file without asking, and its text is gone

- **Where:** `detach_backing_file` in `src/buffer.rs:838`, called at `src/editor.rs:26084`. It doesn't mark the buffer as unsaved, though the message says "Removed file kept open as an unsaved scratch buffer".
- **By hand:**
    1. In an empty folder: `echo "precious words" > a.txt; echo other > b.txt; red a.txt b.txt`
    2. Ctrl-e opens the file tree. Type `/a.txt`, then Ctrl-Enter.
    3. `d`, then `y`. The file is gone from the disk, and the tab says `[No Name]`.
    4. Ctrl-w l, then `:bd`. red closes the text without a word. Neither `red` nor `red --resume` has it.
- **Not lost:** with `:q` or `:qa`. They don't ask either, but the workspace keeps a text without a name, and `red` in the same folder shows it again. If something was changed before the removal, `:bd` asks. After `T` instead of `d`, the file should still be in the trash (not tried).
- **Status:** confirmed with the recorder's copy of 881ac1915 and an empty home. The code for the removal is the same in v0.17.0, 519f91520 and bbf225723. Those weren't tried.
- **Fixed in red** with #642 (7d8321b76), after 0.17.0: the text counts as unsaved until it's saved, also after undo and `--resume`. An empty file still closes without a question.
- **The port** does the same.

### red 0.17.0: closing the window or `kill` loses the last words and leaves the terminal broken

- **Where:** there's no handler for it in `src/`.
- **What happens:** after `kill PID`, a closed session or Ctrl-C from outside, the shell stays in raw mode on the editor's screen. The same goes for `kill -TSTP` while red is paused. `reset` helps.
- **What gets lost:** what you typed since the last snapshot, also when you close the terminal's window. Type a few words, wait two seconds, close the window: `red --resume` shows the text without them. A plugin's program that ignores its closed input goes on running after `kill`.
- **Status:** confirmed by the session that audited the port, and the lost words by Port plugins with the installed red.
- **Fixed in red** with 3e11bc81d (#588) and dcd769fe7 (#593), except for the next entry.
- **The port** puts the terminal back, stops its programs and keeps every word. It has five seconds for that. After that it gives the terminal back without waiting for anything, as the newer red does.

### red after 0.17.0 (61a8e0b51, #617): two ways around the check for repositories on another computer

#617 keeps red from reading a repository on a network share by itself. Two cases still do. Only Windows has such paths, so there it matters.

- **A folder that's opened through a link.** `git_stays_local` in `src/utils.rs` checks the folders above the path as it's written. Git and the crate `ignore` start from the real place. If `link` leads to `checkout/src`, nobody checks `checkout/.git`, which can name a share.
- **A `.git` file with a relative path.** red's check resolves it from the checkout, but `resolve_git_commondir` in `ignore` 0.4.26 does it from the working directory. With `sub/.git` naming `decoy`, red looks at `sub/decoy` and the crate reads `decoy/commondir` in the project's folder. That one can name a share.
- **Status:** confirmed on macOS with red's own functions from 61a8e0b51 and `ignore` 0.4.26, where `//tmp/x` stands for a share. In both cases the exclude list "on the share" was read and hid a file. Not tried on Windows. Git itself wasn't tried either, only the walk.
- **Fix:** also check the ancestors of the canonical path, and make the crate's reading of `.git` files unnecessary: switch `git_exclude` off when a `.git` file has a relative path, or add the checked list by hand.
- **The port** checks both places, and all three walks get the path of the exclude list from the check (`git_exclude_list`).

### red after 0.17.0 (9ca8e4c1d): closing the window can still lose the last words

- **Where:** `watch` in `src/termination.rs`. It takes any second signal for "don't wait any longer". When a window closes, the system and the shell both send a hangup, right after each other. So red ends before it has written its snapshot.
- **Test:** start red in a zsh, wait six seconds, type a few words and close the window half a second later. The words were in the snapshot in 7 of 15 runs. With the unchanged 0.17.0 it was 0 of 12, with the port 15 of 15. With bash it was 3 of 3 for both.
- **Always with a paused red in bash:** press `Ctrl-Z`, then close the window. Bash sends a hangup and a `kill` within the same millisecond, and red writes no snapshot at all.
- **Fix:** don't count a second hangup, and give red a second to save after the first signal in any case. After that, a second `kill` or Ctrl-C can still end the wait.
- **The port** does it that way. The cases `hangups` and `hangup and kill` of `ended_from_outside` in `tools/check-editor` check it.

### red 0.18 (1fee481a7): a paste during the start can run as keys

- **Where:** `give_back` in `src/images/terminal/asked.rs`, together with `scanner.rs` in detty 0.2.0. What's typed while red asks the terminal is given back read by read. If a read ends right after the first byte of a paste, Escape, then Escape counts as a key, and everything after it too: `ESC`, then `[200~x ESC[201~`.
- **Why it matters:** in Normal mode, pasted text that runs as commands can change the file. It takes a paste within the first half second and a connection that cuts it at exactly this byte.
- **Status:** suspected in red. Ada showed that detty keeps this cut, and that the port's parser, which works like crossterm's, makes keys of it. The newer red itself didn't run.
- **The port** forgets a cut inside the two marks around a paste.

### red 0.18 (1fee481a7): two rare cases where pictures are sent although they can't be shown

- **An old `TMUX_PANE`:** detty finds the pane by its process, but `tmux_colors.rs` takes the variable. If they name different panes, one can count for Kitty and the other for the exact colors. Suspected, the port does the same.
- **`LC_TERMINAL=iTerm2` that came through ssh into Zellij:** iTerm2 pictures stay on after Zellij has said its name. Suspected, the port does the same.

### red 0.17.0: Ctrl-O and Ctrl-I stop working after "Go to definition" without a language server

- **Where:** `Action::GoToDefinition` in `src/editor.rs:20293` and `completed_definition` in `:10045`. Without a server that knows definitions, the request gets the number 0, and red waits for its answer forever. If a server answers with an error, red never forgets the request either.
- **What happens:** press `gd` in a file without a language server, such as a text file, or while the server refuses to answer. From then on, `Ctrl-O` and `Ctrl-I` do nothing in any file until red restarts, because red keeps them for after the answer. A later `gd` that works doesn't help. No text is lost.
- **Fix:** `tools/recorder/red-jumps.patch`: wait only for requests with a number, and count an error as an answer. Confirmed with the recordings `a_definition_without_a_server` and `a_definition_that_fails`. The port doesn't have the problem.

### red 0.17.0: `:w ~name/file` and a deleted starting folder end the editor

- **Where:** `src/editor/save.rs:879` for `:w` and `:saveas`. The error of a path that can't be resolved goes all the way up and ends red.
- **What happens:** you type `:w ~bob/x`, with the home folder of somebody else. red ends with `Error: unsupported home path "~bob/x"`, also with unsaved text. `:w new.txt` and `Ctrl-P` do the same after the folder that red was started in has been deleted.
- **Status:** confirmed with the installed red in an empty home. `red --resume` brought the text back.
- **The port** shows the message and stays open.

### red 0.17.0: a macro or `.` that quits ends the editor with an error

- **Where:** `drain_macro_replay` and `replay_semantic_change` in `src/editor.rs`. They answer a quit with an error ("macro attempted to quit the editor"). The main loop only catches the errors of language servers, so this one ends red, though the words sound like a refusal.
- **What happens:** you play a macro with `:q`, or with `:q!` and unsaved text. red ends with exit code 1 and `Error: macro attempted to quit the editor`. With `:q` and unsaved text, it stays open and says so. A key of your own that changes text and then quits does the same with `.`.
- **Shortest test:** `:register a :q<CR>`, then `@a`.
- **Status:** confirmed with the installed red in an empty home. `red --resume` brought the unsaved text back, as after a plain `:q!`. At 881ac1915 only read in the code.
- **The port** shows the message after a macro and stays open. After `.` it ends as red does. `quits_by_key` in `tools/check-editor` tries it.

### red 0.17.0: text from the shell disappears after a refused `:w` and an undo

- **Where:** `Buffer::write` and `read_disk_contents` in `src/buffer.rs`, and `service_open_file_changes` in `src/editor/file_watch.rs`. After a refused save, red compares the file with what it loaded. What came through `/dev/fd/N` or `/dev/stdin` can be read only once, so this time it's empty, and red calls that a change on disk.
- **What happens:** the undo makes the text clean again. A clean text with a change on disk gets loaded again, so the window is empty. red calls it saved, and `:q` ends without a question.
- **Shortest test:** `red <(printf 'one\ntwo\n')`, then `ix`, Escape, `:w`, `u`. The same with `printf 'one\ntwo\n' | red /dev/stdin`. Another `u` brings the text back.
- **Status:** confirmed with the installed red in an empty home, and with 9ca8e4c1d. Port core had the suspicion.
- **The port** doesn't look for changes in such a file. `text_from_the_shell` in `tools/check-editor` tries it.

### red: `red /dev/stdin` in a terminal freezes when you save

- **Where:** `read_disk_contents` in `src/buffer.rs`, and the reads for `:e!` and `:diffdisk`. They read the path again and wait for the end of the input. The terminal is in raw mode by then, so no key ends it.
- **What happens:** after `:w`, `:w!`, `:e!` or `:diffdisk`, no key works any more, also with unsaved text.
- **Shortest test:** `red /dev/stdin`, type `one`, Enter and Ctrl-D, then `:w`. To get out, `kill` red from another terminal.
- **Status:** confirmed on macOS with 9ca8e4c1d in an empty home. In one try, `red --resume` found nothing to bring back after the kill. Not tried with the installed red.
- **The port** refuses `:w`, `:e!` and `:diffdisk` there, and also `:e /dev/stdin` later on. `text_from_the_shell` in `tools/check-editor` tries it.

### red on Linux: saving text from the shell freezes the editor

- **Where:** `write_buffer_contents` in `src/buffer.rs` of 9ca8e4c1d. Linux opens the reading end of the shell's pipe for writing too. `ensure_backing_file_unchanged` then waits for the end of a pipe that red itself keeps open.
- **What happens:** after `red <(git diff)` and `:w`, no key should work any more. `:w!` should write into a pipe that nobody else reads and call the text saved, and with more than the pipe holds (usually 64 KiB) it should freeze as well.
- **On Linux, reading should freeze too** with `red >(command)`, where red waits for the end of a pipe that it could write to itself.
- **Status:** suspected, read in the code and not tried. In the port, the CI run of PR 27 timed out in the test for it. macOS refuses to open the pipe.
- **The port** uses the descriptor that it got instead of opening the path again.

### red 0.17.0: a named pipe freezes the editor

- **Where:** `read_disk_contents` in `src/buffer.rs:741`, and the reads for `:e` and `:diffdisk`. Opening a named pipe waits until another program opens it too.
- **What happens:** after `:e pipe`, or when another program replaces your open file with a pipe, no key works any more, also with unsaved text.
- **Shortest test:** `mkfifo pipe`, then `:e pipe`. To get out, run `echo > pipe` in another terminal.
- **Status:** confirmed in both editors by the session that audited the port. `red --resume` works after a `kill`.
- **Fixed** in red 3e11bc81d (#588), which isn't released yet.
- **The port** does the same as that version: it says "is a pipe or socket, not a file" and goes on, also for a pipe that you name when you start it. `red <(git diff)` still works. `:w! PIPE` writes into a pipe if a program is reading it, and waits a second at most.

### red 0.17.0: "Overwrite" can replace a version that you never saw

- **Where:** `open_disk_conflict_dialog` in `src/editor/file_watch.rs:357`. The answer is a forced save, which doesn't look at the file again.
- **What happens:** `:diffdisk` shows how the file on disk differs from yours. While you read, another program saves it once more. The dialog keeps showing the old difference, and `y` overwrites the newer text without a word.
- **Status:** confirmed in both editors by the same session.
- **Fixed in red** with 3e11bc81d (#588).
- **The port** asks again, with the new difference. It compares while it holds the file's lock, as the newer red does.

### red 0.17.0: `:s foo` saves the text to a new file

- **Where:** `src/editor.rs:15595` and `src/command.rs:135`. With a space after it, `s` counts as the short form of `saveas`.
- **What happens:** in Vim, `:s foo` is a mistyped substitution. Red writes the whole text to a new file `foo`, and the buffer is called `foo` from then on, so the next `:w` doesn't reach the file you opened.
- **Status:** confirmed in both editors by the same session. A file that exists isn't overwritten.
- **The port** does the same. You decided on 2026-12-25 that it stays in both.

### red 0.17.0: Ctrl-C during a long repeat types stray letters

- **Where:** `src/editor/file_vim/apply.rs:39` and `src/editor.rs:12806`. Ctrl-C ends the current round of a counted `.`, but not the count itself. Every round that's left still plays its first key.
- **What happens:** type `ix Escape`, then `50000.`, and press Ctrl-C after a second. 1,659 rounds were done, and red then put 48,341 stray `i`s into the text. It also took 7 more seconds.
- **Status:** confirmed with the release build, twice.
- **Until it's fixed:** press `u` after such a Ctrl-C, and look at the text before you save.
- **Fix:** leave the count's loop when the replay is cancelled, as the loop of a macro does.
- **The port** stops at once and keeps the rounds that were done.

### red 0.17.0: typing in front of a block changes only its first line

- **What happens:** `Ctrl-v jj I X Escape` should write "X" in front of three lines. If the list of suggestions opens meanwhile, as it does by default, only the first line gets it. The cause is the bug below, "after a list was open, arrow keys and Delete do nothing until you leave Insert".
- **Status:** confirmed by the same session. The port does it right.

### red 0.17.0: starting a detached session again after a crash deletes its unsaved text

- **Where:** `src/startup.rs:91`. The owner of `--detach=NAME` always keeps its recovery data in `sessions/detached-NAME`. A normal editor gets a new folder each time.
- **What happens:** the owner of a session dies with unsaved text, by a crash, a kill or a restart of the Mac. Then you type `red --detach=NAME` again, which is what you'd naturally do. red says nothing about the old text and starts over in the same folder. Your first edit moves the old snapshot to `previous.json`, the second one deletes it.
- **Shortest test:** `red --detach=work a.txt`, type something, wait two seconds, `kill -9` the process in `~/.config/red/run/work.pid`, start it again, and make two edits a few seconds apart. Nothing in `~/.config/red/sessions` has the first text any more.
- **Status:** confirmed with the release build in an empty home.
- **Until it's fixed:** after a crash, run `red --resume` before you start the same session again. A plain `red --detach` always uses the name `default`, so it's affected too.
- **Fix:** if the folder has unsaved work, start in a new one, or always use a new one, as normal editors do.
- **The port** always uses a new one, so `red --resume` finds the old text.

### red 0.17.0: an inline edit whose new text has a lone carriage return can crash the editor

- **Where:** `InlineChangeSummary::new` in `src/inline_history.rs:156`. It counts the lines of the new text by `\n` only. The diff from `similar` also ends a line at a `\r` without `\n`, so its line numbers can go past the end of the list: index out of bounds.
- **What happens:** you ask for an inline edit, and the new text contains a `\r` that isn't part of `\r\n`. The agent can write one, or keep one that was already in the selected lines. red applies the edit and then ends while it notes which lines changed (`complete_inline_history_turn_at`, `src/editor/inline_history.rs:1473`). What you changed since the last snapshot of the session is lost. If there's no crash, the marks can be on the wrong lines.
- **Shortest test:** `InlineChangeSummary::new("a\nend", "\nb\nc\rc\r")`.
- **Status:** the crash in that function is confirmed: 74 of 300 generated texts in `red/agent/fixtures/change_summaries.jsonl`. That an applied edit gets there was only read in the code, not tried in a running editor. In red 881ac1915, the pin for 0.18, the function still counts by `\n` only, and `Cargo.lock` still has `similar` 2.6.0 (read in the code, not run).
- **Until it's fixed:** save before an inline edit in a file with lone carriage returns.
- **Fix:** take the positions from the diff's own lines.
- **The port** does that. Found by the recorder for inline history.

### red 0.17.0: showing the agent's conversation again crashes the editor when it's docked at the bottom or top

- **Where:** `focus_panel` and `restore_panel_focus` in `src/plugin/panel.rs:4055` and `:4071`. They lay out the pane for a terminal of `usize::MAX` columns. Panes on the left and right have a width of their own, but one at the top or bottom gets the full width, and the frame around a message of yours is `"▄".repeat(width)`: `capacity overflow`.
- **What happens:** dock a conversation at the bottom with `Ctrl-w J`, move the focus from the input to the messages, hide the pane, and show it again (`AgentToggle`). red ends at once. What you changed since the last snapshot of the session is lost. Any plugin that calls `red.ui.focus_panel` for such a pane does the same.
- **Shortest test:** a plugin with a text panel that has a block of kind `user`, moved to the bottom, then `red.ui.set_panel_visible(id, false)`, `(id, true)` and `red.ui.restore_panel_focus(id)`.
- **Status:** confirmed with the release build and such a plugin. On the right side, or without a message of yours, nothing happens. Not tried with a real agent.
- **Fix:** give both functions the terminal's real width, as all the others get it.
- **The port** will do that. Found by the recorder for panels.

### red 0.17.0: a damaged PNG in a Markdown file crashes the editor

- **Where:** `png` 0.18.1, which red gets through `image` 0.25.10: `src/decoder/transform/palette.rs:74`. A palette whose length isn't divisible by three, together with a `tRNS` chunk, reads past the end of the palette: `range end index 3 out of range`. red calls the decoder in `decode_image_bytes`, `src/editor/markdown_images.rs:2027`.
- **What happens:** red ends within two seconds after opening a Markdown file that shows such a picture. **Pictures from web addresses do it too,** so somebody else's file, or a picture that changes on a server, can end your red. What you changed since the last snapshot of the session is lost.
- **Shortest test:** a 64 by 64 palette PNG with a `PLTE` chunk of 5 bytes, a `tRNS` chunk of 3 bytes and correct checksums, and `![](bad.png)` in a Markdown file.
- **How likely:** by accident almost never, because the checksums have to be right. On purpose it's easy.
- **Status:** confirmed with the release build, from disk and from a local web server.
- **Until it's fixed:** `markdown_images = "off"` in the settings avoids it.
- **Fix:** run the decoder inside `std::panic::catch_unwind` and treat a panic as "unsupported image". Also report it to the `png` crate.
- **The port** shows the picture's text instead. I tried 6,000 damaged pictures, and none ended it. 18 of them end Rust red.

### red 0.17.0: a flag split by markup in a Markdown table crashes the editor

- **Where:** `merge_cell_graphemes` in `src/editor/markdown_tables.rs:764`. It joins the pieces of a cell that markup has split. Flags consist of two letters each, so with one letter before a code span and two inside it, the letters pair up differently once joined. The loop then reads past the last piece: `index out of bounds`.
- **What happens:** red ends as soon as it opens a file with such a table, or when you paste one. The file can't be opened with red until something else changes it, or `markdown_tables` is off. What you changed since the last snapshot of the session is lost. `red --resume` brings back the rest.
- **Shortest test:** a Markdown file with the lines ``🇦`🇧🇨`|`` and `-|`.
- **How likely:** rare, because it takes single flag letters next to markup.
- **Status:** confirmed with the release build, by opening and by pasting.
- **Fix:** once the pieces are used up, take the last one again.
- **The port** did that until branch `catch-up`, which follows red 77c52609: there each displayed character knows its own part of the source. Found by the worker for the tables.

### red 0.17.0: a plugin that closes its own buffer can throw away your unsaved file

- **Where:** `CloseScratchBuffer` in `src/editor.rs:10762`. It deletes the active buffer with `force` if its number fits, without checking that a plugin opened it. Numbers move up when an earlier buffer closes, and get used again.
- **What happens:** the Git plugin remembers the number of the buffer with the commit message, and closes that number later. Open a commit message, close it with `:bd!` instead of `:q`, then open and change another file. If you now run "Cancel Git message" or "Submit Git message", red closes that file, and your changes are gone.
- **Shortest test:** change a file that's the only buffer, then let a plugin call `red.buffers.close_scratch(0)`. An empty buffer is left.
- **It can also commit your file's text:** with a file in place of the closed message, "Submit Git message" makes a commit with the text of that file as its message. Tried with the pinned red (`git_message` in `tools/check-editor`).
- **Status:** the call is confirmed with the recorder's copy of Rust red.
- **Fixed in red** with ee5bda74f, after 0.17.0: a plugin can only close a buffer that it opened itself, and the Git plugin knows its message by the buffer's ID.
- **The port** does the same. Found by Ada.

### red 0.17.0: a plugin that undoes its edit while you type deletes the wrong text

- **Where:** `undo_plugin_document_transaction` in `src/editor.rs:25483`. For Lua plugins it doesn't look whether you have an open Insert mode step. It takes back the plugin's older edit below your typing, at positions that no longer fit. For JSON-RPC plugins the open step is ended first, so the undo is refused.
- **What happens:** a plugin inserts `XYZ` into `local first`, you type `abcd` at the start of the line, and the plugin undoes its edit. red deletes `cal` instead of `XYZ`. Pressing `u` then ends at `lo XYZfirst`, so the original text can't be reached anymore.
- **Shortest test:** `red.documents.apply` before `first`, then `i`, `abcd`, then `red.documents.undo` with the id from the first call.
- **Status:** confirmed with the recorder's copy of Rust red. None of the bundled plugins does this by itself.
- **Fix:** refuse the undo while a step with changes is open.
- **The port** does that, with the message for "no longer the latest change". No recording shows the difference.
- **Related, ported as it is:** an edit from a Lua plugin while you type becomes part of your own step. `u` takes back both, and the plugin can't undo its edit, because the step belongs to you.

### red 0.17.0: `o`, an arrow key and Escape crash the editor

- **Where:** `cleanup_generated_indent` in `src/editor.rs:18177`, called when Insert mode ends. It removes the indentation of a line that stayed empty. An arrow key has already ended the undo step by then, and `replace_observing` in `src/buffer/history.rs:41` panics if text changes outside one. It's an `assert!`, so release builds have it too.
- **What happens:** in an indented line, press `o` or Enter in Insert mode, then Left or Up, then Escape. If the new line still has nothing but its automatic indentation, red ends at once. What you changed since the last snapshot of the session is lost.
- **Shortest test:** a Python file with the line `    a = 1`. Go to that line and press `o`, Left, Escape.
- **Status:** confirmed with the release build.
- **Fixed after 0.17.0** with #597. The pin 881ac1915 has the fix, and the port agrees with it in the random runs that differed here before.
- **Fix:** only clean up while an undo step is open (`self.transaction_active() && self.cleanup_generated_indent()`), as the end of `execute_action_inner_body` already does. The indentation then stays. Neovim keeps it after Left as well, and removes it after Up or Down.
- **The port** doesn't crash, and it treats the indentation as Neovim does. Found with random editing keys (`tools/compare-keys --edit`).

### red 0.17.0: joining a selection and pressing dot ends the editor

- **Where:** `resolved_command` in vimlet's `src/engine/edits.rs`. Dot after a command on a selection goes through it, and `Join` is missing there. vimlet answers with an error, and red passes that on until it leaves the main loop.
- **What happens:** select some lines, press `J`, then `.`. red ends with `Error: file Vim input: host result does not match the outstanding operation`. What you changed since the last snapshot of the session, up to five seconds, is lost.
- **Shortest test:** a file with three lines, then `vjJ.`.
- **Status:** confirmed with the release build. The open pull request for vimlet doesn't fix it.
- **Fix:** let dot join as many lines from the cursor as the selection had, as Neovim does.
- **Fixed in red** with bbf225723 (#639), after 519f91520, as proposed here. Read, not tried.
- **The port** does that. Found by `tools/crash-red`.

### red 0.17.0: `--resume` can drop the notes you left in a folder's workspace

- **Where:** `red --resume` claims the saved workspace of the folder without reading it, and replaces it when red quits (`src/startup.rs:82`).
- **What happens:** you start red in a folder without a file, type something into the unnamed buffer, and quit with `:q`. red keeps that text for the next start. Then you open a single file there, red crashes, you run `red --resume` and quit. From then on a plain start only shows that file. Your text is still in the older session's folder under `sessions/`, but `--resume` opens the newest one, so you'd have to look for it by hand.
- **Shortest test:** `red`, `iscratch words`, Escape, `:q`. Then `red a`, change it, wait six seconds, kill red. Then `red --resume`, `:wq`, and `red`.
- **Status:** confirmed with the release build.
- **Fix:** if the workspace holds unsaved text that the resumed session doesn't have, leave the workspace alone when quitting.
- **The port** keeps them, see "quitting after `red --resume` deletes a text without a name" above. Found by Ada in the review `review-session-hookup`.

### red 0.17.0: an agent's edit can put lines in the wrong order, and red saves them

- **Where:** `hunks_from_diff` in `src/editing/line_hunks.rs:55`. It trusts the positions that the diff library `similar` 2.6.0 returns. When `similar` tidies up its result, some positions of inserted and deleted lines stay as they were before, while the lengths are right.
- **What happens:** an agent hands red the new text of a file. red works out the changed lines, applies them, and saves the file (`apply_agent_contents`, `src/editor.rs:8953`). With wrong positions the file ends up with lines swapped, and nobody gets told. `u` brings the old text back.
- **How often:** in 14 of 3,774 real changes from red's own history, about 1 in 270. It takes repeated lines near a change, such as empty lines or closing braces.
- **Shortest test:** `line_hunks("a\n\n", "\n\nb")`, applied to the first text, gives `"\nb\n"`.
- **Fix:** don't read positions from the result. Go through it, and add up the lengths of the old and the new lines. Tested: all 14 come out right, and the other 3,760 give the same changes as today.
- **Status:** confirmed in Rust red by applying the changes, not with a live agent.
- **The port** adds up the lengths, as you approved. That changed 6 of 400 recordings. Found by Ada in the review of `red/editing`.

### red 0.17.0: an agent's edit can overwrite your unsaved changes

- **Where:** `preserves_unsaved_edits` in `src/buffer.rs:666`. It compares what you changed since the last save with what the agent wants to change, and trusts the positions from `similar` 2.6.0, like the bug above.
- **What happens:** with a wrong position, an edit that touches your unsaved text counts as harmless. red applies it without asking. `u` brings your text back. The opposite happens too: red refuses an edit that doesn't touch your changes.
- **Shortest test:** save `ba`, change it to `aa`, and let the agent propose `ba`. The function says that your change is preserved.
- **How often:** in 247,923 random cases with texts of up to nine characters, it wrongly allowed 2,100 and wrongly refused 1,195. Longer real texts weren't measured.
- **Fix:** add up the lengths, as above.
- **Status:** confirmed by calling the function in Rust red, not with a live agent.
- **The port** finds the differences with its own code, and refuses the case above. Phase 10, which connects it to agents, compares more cases.

### red 0.17.0: a pattern in a plugin can freeze the editor

- **Where:** `limited_state` in `src/plugin/lua/mod.rs:109`. It stops a plugin after 2,000,000 Lua instructions, but a whole `string.find`, `match`, `gmatch` or `gsub` counts as one.
- **What happens:** plugins run on the editor's thread. A pattern that has to try many combinations can keep it busy for minutes, and nothing stops it.
- **Shortest test:** `('a'):rep(26):find(('a?'):rep(26) .. ('a'):rep(26))` takes 1.9 seconds, and every two letters more take four times as long. Run `tools/recorder/record-crates lua`, then `.rust/crates/release/crates lua-slow-pattern`.
- **Status:** confirmed in red too. `red plugin check` was still busy with `('a'):rep(3000):match(('.-'):rep(6) .. 'b')` after ten seconds. Rare in practice, because it takes an unusual pattern.
- **Fixed in red** with 2805ba88b, after 0.17.0.
- **The port** ends such a pattern after about 0.1 seconds and names the line.

### red 0.17.0: a plugin's draft can keep a processor busy after red is gone

- **Where:** `supervise` in `src/plugin/author/worker.rs:49`. `red plugin check`, `test` and `try` run the plugin in a second red, and only the first one watches the 15 seconds. `kill_on_drop` doesn't help when the first one gets killed.
- **What happens:** the second red goes on for as long as the plugin does. One of our recordings left one that ran for more than two hours, with up to 91% of a processor.
- **Test:** `tools/check-editor RED killed_red`. It kills `red plugin try` with SIGKILL while an endless command runs. The worker is still there 30 seconds later.
- **Status:** confirmed with 9ca8e4c1d and by the leftover process.
- **Fixed in red** with a9907bfcd (#614), which isn't released yet: the second red ends itself after 20 seconds.
- **The port** does the same. The living parent still reports the timeout after 15 seconds.

### red 0.17.0 on Linux: a damaged file in the trash ends the editor

- **Where:** `list` in `src/freedesktop.rs:140` of the crate `trash` 5.2.6. It expects a `=` in every line of an info file but the first, and panics if there's none. red calls it on the editor's thread (`restore_paths` in `src/plugin/filesystem.rs:300`).
- **What happens:** if any info file in any of your trash folders has such a line, even an empty one at the end, undoing a deletion in the file tree ends red. The file in question doesn't have to be the damaged one.
- **Shortest test:** on Linux, an info file with an empty line at its end, then `trash::os_limited::list()`.
- **Status:** read in the code, not run, because the function doesn't exist on macOS. Macs aren't affected. Fixed in `trash` 5.4.0, which red uses since the pin 881ac1915: lines without a `=` don't matter, and a damaged file is skipped.
- **The port** does the same. Found by Astra in the job `trash`.

### red 0.17.0: a misspelled action in a key group stops red from starting

- **Where:** `merge_at_path` in `src/config.rs:2323`, which `load_user_toml` uses while it recovers from a mistake. It expects a table where red's own config has a single action, and panics.
- **What happens:** a config turns a built-in key into a group, and one action in the group is wrong. Instead of reporting the mistake, red ends. The same config without the mistake works, and so does a group with nothing but mistakes. red reads the config at startup, and again when a language pack gets installed or removed while it runs (`src/editor.rs:3329`), so unsaved changes could be affected too.
- **Shortest test:** a `config.toml` with

  ```toml
  [keys.normal]
  j = { a = "MoveUp", b = "Nope" }
  ```

- **Status:** confirmed by calling `load_user_toml`. The second case is read in the code.
- **The port** reports the mistake, as you approved. The valid actions of the group count. Found by Astra in the job `config-actions`.

### red 0.17.0: one damaged package stops red from starting, even if it's disabled

- **Where:** `inventory` in `src/plugin/package.rs:1159`. It reads the manifest of every installed package and gives up at the first one that it can't read. `finalize_runtime_config` in `src/startup.rs:169` passes that error on, and red ends. `active_packages` leaves out the disabled ones only after that.
- **What happens:** a package's `red-plugin.toml` is missing or has a mistake in it. For a package installed with `--path`, it's enough to rename or delete your folder. red then ends with `Error: failed to read plugin manifest …`, whatever file you open. `red --resume` ends too, so after a crash you can't get to your unsaved text. `red plugin list` fails with the same message, which doesn't name the package or say what helps.
- **Shortest test:** `red plugin install --path DIR`, `red plugin disable ID`, rename `DIR`, `red a.txt`.
- **Status:** confirmed with the installed red in an empty home, with a missing folder and with a broken manifest.
- **Until it's fixed:** `red plugin remove ID` still works. The ID is the folder's name in `~/.config/red/plugins`.
- **Fix:** at the start, leave out a package that can't be read, and say so in a message that names it. Don't read the manifests of disabled ones there.
- **Fixed in red** with 3e11bc81d (#588). Two gaps are left there: if the installation record itself is broken, `red plugin install` fails, although the message says to install the package again. Only `red plugin remove` helps. And `red plugin update --all` skips a damaged package without a word.
- **The port** does what the newer red does, with recordings from it, also in the two gaps. Found by Ada in the review `plugins-review-session-data`.

### red 0.18.1 and the port: a detached session that can't start on a full disk doesn't say why

- **Where:** `bind_session` in `src/session_ipc/endpoint.rs`, and `wait_for_detached_owner` in `red/detach/owner.blood`. The session's process ends with "No space left on device", but its output goes to `/dev/null`.
- **What happens:** on a full disk, `red --detach=work text` waits, and then only says "detached owner did not create its socket; run red --self-check". The self-check is about something else. No text is lost.
- **Only the port up to the seventeenth package:** the same happens with the name of a session that was ended with `kill`, as `red --stop` suggests on a full disk. Rust red starts there, because it takes the old folder again. The port wanted a new folder for crash recovery, and `claim_session` in `red/startup.blood` only went on without one in a normal window.
- **Also:** without a terminal, `--attach` to a session that's gone says "/dev/tty: Unknown error: 6" in the port, because it looks for the terminal first. Rust red says "Connection refused (os error 61)", and so does the port in a terminal.
- **Way out:** make room, then start it again.
- **Status:** tried by Port catch-up on macOS on 2026-12-30, with the published 0.18.1 and the port at 82cb54f2 and 08b3ac91.
- **Fix:** since the eighteenth package, the port starts with the name of a killed session. A new name still fails there as in Rust red, and the message stays as it is until Rust red has a better one.

### The port: after dismissing the warning about crash recovery, only a hint about older text is left

- **Where:** `sync_persistent_notification` in `red/editor/notifications/persistent.blood` doesn't publish a dismissed warning again, and `report_unsaved_text` in `publish.blood` doesn't say which session it means.
- **What happens:** a detached session runs on a full disk, and an earlier one with its name was killed with unsaved text. Once the warning is dismissed, each later window shows "`red-blood --resume` brings back unsaved text." That's only true for the killed session. What's typed in this one is only in memory until there's room.
- **Shortest test:** `red-blood --detach=work text`, type something, wait six seconds, fill the disk, `kill -9` the session's process, and start it again with the same command. Then `:messages`, Enter, Esc, Ctrl-\, and `red-blood --attach work`.
- **Way out:** make room. `red-blood --stop work` refuses while text would be lost.
- **Status:** tried by Port catch-up on macOS on 2026-12-30 with 3100c75f, which is in the eighteenth package. The port up to the seventeenth doesn't start that session at all.
- **Fix:** none planned. All windows of a session belong to the same person, who has read the warning by then. The hint could name the session that it means.

### red 0.17.0: a full disk can cut off the file you save

- **Where:** `write_contents` in `src/buffer.rs:912`. It overwrites the file in place, and only then sets its new length.
- **What happens:** if the file has grown and the disk runs out of space, the start of the new text is already in the file, and its end is missing. red shows "No space left on device" and keeps the text open and modified, so saving again after making room repairs it. If you quit without saving, or the editor ends first, the end of the old file is gone.
- **Shortest test:** on a small HFS+ volume with 300 KB free, open a file of 70,000 lines, copy 60,000 of them above the first line, and save. 10,000 of the old lines are missing from the file.
- **Status:** confirmed with the release build on HFS+. On APFS, the usual file system of a Mac, the same test left the file unchanged. Linux file systems that overwrite in place, such as ext4, should behave like HFS+, but that wasn't tested.
- **Fix:** reserve the space for the longer file before writing, or keep a copy until the save is complete, as Vim does.
- **The port** keeps the old file whole, as you approved. It writes the part beyond the old end first, and puts the old bytes back if a later step fails. If even that fails, it says that the file is damaged, the text counts as unsaved until it's written again, and a plain `:w` repairs the file. Found by Ada in the job `signatures-editor-save`.

### red 0.17.0: saving a file can write the text of another buffer

- **Where:** `complete_failed_format_save` in `src/editor/save.rs:304`. After formatting it looks for the buffer by its file's name, and two buffers can have the same name.
- **What happens:** with format on save, a `:w other.rs` waits for the formatter. Open the first file again in the meantime. If the formatter's answer is no good, red cancels the save and gives the first buffer its old name back, so now two buffers have that file. Saving the second one writes the text of the first to disk. The message says "saved unformatted", and the second buffer still counts as unsaved, so quitting warns you. If you trust the message, the file has the wrong text.
- **Shortest test:** a server that answers `5` when asked to format. In `a.rs`: `x`, `:w b.rs`, `:e a.rs` before the answer, `xx`, then `:w`, with an answer that has an edit.
- **Status:** confirmed by a recording with Rust red.
- **Fix:** remember the buffer's number, not its name, as the rest of the save already does. Rust red also sends servers wrong changes for such a pair, because it compares each buffer with the other one's text.
- **The port** saves the right buffer without formatting it and says why, and it sends servers the whole text. Found by Ada in the job `syntax-edits-review`.

### red 0.17.0: one letter in a snippet can replace the whole file

- **Where:** `transform_snippet_anchors` and `selected_snippet_range` in `src/editor/snippet.rs:384` and `:352`. The places of a snippet follow every edit, also one that replaces much more than the place.
- **What happens:** you accept a suggestion with places to fill in, such as `turn(left, right)`, and `left` is selected. Before you type, a language server changes the file and sends the whole text, as many do for formatting or organizing imports. The selected place then covers the whole file, and your next letter replaces all of it. `u` brings the text back.
- **Shortest test:** the above, with a server that answers with one edit from the first line to behind the last.
- **Status:** confirmed with a recording of Rust red and a stand-in server.
- **Fix:** end the snippet when an edit from outside reaches over the edge of one of its places.
- **The port** does that. Found by Ada in the review `syntax-completion-review`.
- **Text right beside a place counts as part of it, too:** if somebody inserts text exactly where the selected place starts or ends, such as a line above a place at the start of its line, your next letter replaces that text as well. `u` brings it back. Read in the code of both, and repaired in the port on `edits-while-typing`. Test: `red/editor/edit/outside_edits_snippet_tests.blood`. What changes inside a place still belongs to it.

### red 881ac1915 and the port: after Enter inside a snippet, Tab and a letter replace the whole line

- **Where:** Enter in Insert mode replaces the whole line with two, and `transform_snippet_anchors` in `src/editor/snippet.rs:384` (`follow_snippet` in `red/editor/snippet/session.blood`) then moves all places to the edges of that line.
- **How it happens:** at the end of `head `, take a suggestion with places, so that the line is `head f(one, two)`. Press Enter, Tab and `b`: the line is `b`, and `head` is gone as well.
- **Way out:** `u` brings it back.
- **Status:** tried on 2026-12-30 with a stand-in for a server, the finished fifteenth package and 881ac1915, both the same.
- **Fix:** let the places follow the line break that Enter adds, or end the snippet.

### red and the port: after a crash during "save as", the text can have the old name

- **Where:** in the port `request_format_on_save` in `red/editor/save/format.blood`. While the formatter works, the buffer already has the new name, but the journal doesn't hear of it, because the save can still fail.
- **What happens:** `:w new.txt` with a formatter, and a crash before it answers. `--resume` shows the text under the old name. No text gets lost.
- **Status:** suspected, only read in the port's code. In red the last snapshot decides which name comes back.

### red with #648: a hint about text that the next start shows anyway

- **What happens:** you keep a text without a name in a folder and close the terminal window instead of quitting. Each time, the next start says that `red --resume` brings back unsaved text, although that text is on the screen already. It goes on until you've resumed and quit once for each closed window. Nothing gets lost, but soon nobody reads the hint any more.
- **Where:** `has_text_to_miss` in `src/session/abandoned.rs`. It never looks at the folder's saved session.
- **Status:** confirmed by Port speed with the port at fcb34d5e, which did the same. In Rust red only read.
- **In the port** the search looks there now. It still says nothing if that folder is gone, because it leaves the folders and files of old sessions alone. `--resume` does look, and shows the text.

### red with #648, and rarely the port: the hint about unsaved text can be wrong

Nothing gets lost in any of these, and only the last one was tried.

- **red: shown for a saved file of more than 8 MB.** The search reads files only up to that size, so a larger one always counts as different from its snapshot. The port goes by its journal, which has every save. Only after a crash of Rust red it can say one hint too many, because there the port's search doesn't compare with the file at all.
- **Port: not shown while the disk is full.** The search starts once the new window has its first snapshot. Rust red starts it independently.
- **Both: a text that was discarded can come first.** The new red crashes, an older version resumes that session, discards the text with `:qa!`, and crashes later with another one. Then `--resume` first shows the discarded text, and the other one the second time.
- **Both: another message can cover the hint,** such as "GitHub Copilot is available" at a first start. `:messages` has it, and the next start shows it again. Seen by Port speed in the port.

### red, and the port: starting a detached session tells of text that you've discarded

- **What happens:** you stop `red --detach=work` with unsaved text, bring it back with `red --resume`, and discard it with `:qa!`. The next `red --detach=work` still says that `--resume` brings back unsaved text. A normal start doesn't. Nothing gets lost.
- **Where:** `has_unsaved_detached_work` in `red/session/old_sessions.blood`, from `SessionStore::for_detached_owner` in red's `src/session.rs`. It only asks whether the last snapshot of that name has unsaved text, not how the session ended.
- **Status:** tried with the port at 1d363c8d. In Rust red up to b4459e206 only read. The port stays like red: sessions of older versions have no note about how they ended, so asking for one would hide the text of a real crash.

### The port: two errors in a row during `red --resume` can leave typed text only in the archive

- **When:** red has written `replaying.json`, then a check right after that fails, and removing the file fails, too. The next `--resume` takes it for a crash during the last one. It puts the journal away and opens the older snapshot.
- **What's lost:** nothing on the disk, the journal is in `failed-journals`. But red doesn't bring back what was typed after the snapshot, although the journal is fine.
- **Where:** the two `errdefer` lines with `clear_marker` in `begin_replay`, `red/session/journal/set_aside.blood`. They drop the second error. `recover_session_journal` already tells of it for the time after that.
- **Status:** found by Ada in the review of `resume-goes-on`, only read, not tried. It was there before that branch. Rust red has no journal.

### The port: if a `red --resume` ends early, the last seconds of typing are only in the archive, and red says so once

- **When:** red ended with unsaved text, and the next `red --resume` ends too, before it has drawn the text and saved a new snapshot. That can be a crash or a `kill -9`. In the trial, this moment was about 0.1 seconds long.
- **What happens:** the `--resume` after that opens the last snapshot and moves the journal to `failed-journals`. This is on purpose, because a text that ends red would otherwise do it again each time (`PLAN.md`, "If repeating the journal goes wrong"). A message says that later edits are missing and where the journal is. Later starts don't say it again.
- **What's missing on the screen:** what was typed after the last snapshot. Red saves one every five seconds, and in the trial up to 4.8 seconds were missing. Nothing gets lost on the disk.
- **Rust red** has no journal, so after every crash it brings back the last snapshot only, not just after a second one. In the same trial, up to 4.8 seconds were missing there too, and they weren't on the disk either.
- **Which ends do this:** a crash or `kill -9`, also right at the first picture. After Ctrl-C, `kill` or a closed terminal, the next `--resume` shows everything.
- **The simplest way out, before the next try:** delete `replaying.json` in the session's folder, then `red --resume`. Tried after one and after two early ends, each time complete. If it was the text itself that ended red, it does so again.
- **How to get the text back after the next try:** complete in all eight trials.
  1. Close red. In red's folder, copy the session's folder `sessions/editor-…` to another place, because these steps replace what's in it.
  2. Delete `previous.json` in the session's folder. The folder must not have a `replaying.json` any more.
  3. Copy `base.json` from `failed-journals/failed-…` over `latest.json`, and `journal` from there over `journal`.
  4. Start `red --resume` and save the text. If it was the text itself that ended red, it does so again.
- **Status:** tried on 2026-12-31 with the eighteenth, the nineteenth and a build of the twentieth package (8add11ce), stopped with `kill -9` while `replaying.json` was there, and with Rust red 881ac1915.
- **Repair:** one more try before the journal goes into the archive (question 19, the user said yes). It's written on `resume-ends-early` for the twenty-second package. `tools/check-early-end` tries it with the real program.

### The port: a text that ends red when it's drawn can end every `red --resume`

- **When:** the last snapshot already has everything, and red ends while it draws the first picture. Then there's nothing to repeat from the journal, so red leaves no marker, and the next `--resume` does the same again. The one after that, too.
- **Also with newer edits in the journal,** if the snapshot before them has such a text. The first `--resume` ends, the second puts the journal into the archive, and still ends.
- **What's lost:** nothing on the disk. But nobody sees the text, and red doesn't say why it ends.
- **Way out:** switch off what ends red, if you know it, then `red --resume`. In the trial that was `markdown_mermaid`, and all the text came back. If there's a `replaying.json` in the session's folder, delete it first.
- **Status:** tried on 2026-12-31 with a build of the twentieth package (8add11ce), diagrams switched on and the `gantt` chart from the entry about Mermaid: four of four starts ended. For the nineteenth it's only read in the code, because no text is known that ends it. Rust red has no marker at all, so it probably does the same, but that hasn't been tried.
- **Repair:** after two early ends in a row, a start without diagrams, pictures, colors and plugins, on the same branch (`PLAN.md`, "If repeating the journal goes wrong").

### The port: `red --resume` can name a session that it can't read only once

- **When:** several crashed sessions have unsaved text, and the journal of the newest one is missing although its snapshot needs it. `--resume` opens the next text and names the folder that it left alone. If that red ends without saving, for example in another crash, the next `--resume` opens the same text again and says nothing about the folder.
- **What's lost:** nothing on the disk, the folder stays as it was. But somebody who missed the first message can forget that there's more unsaved text.
- **Why:** `SessionStore.resume_beside` in `red/session/resume.blood` only puts sessions into `left.unreadable` that it has chosen itself. After the first `--resume`, the text that was brought back is the newest and comes first, so the unreadable one isn't tried any more. Sessions without a readable snapshot (`left.damaged`) are named every time, and so is one with a damaged `replaying.json`, because that one is always chosen first.
- **It's named again** once the brought-back text is saved and red has quit in order. If no other unsaved text is left, `--resume` ends with "missing journal" and the folder.
- **Shortest test:** with `Desk` from `tools/check-unsaved`:
  1. Type "OLDER" in `a.txt` and end red with SIGKILL, then the same with "NEWER" in `b.txt`.
  2. Delete `journal` in the folder of the newest session.
  3. Start `red --resume`: it shows "OLDER", and `:messages` names the folder. End it with SIGKILL.
  4. Start `red --resume` again: it shows "OLDER", and `:messages` doesn't name the folder.
- **Status:** seen with the finished program of cf555e51 on 2026-12-28, and repaired the same day (PR 54, the thirteenth package). The search looks at every session anyway, and now also remembers those that can never be opened although they have unsaved text in their snapshot or a journal that can't be used. Which one opens is the same as before. The shortest test is now `unreadable_is_named_every_time` in `tools/check-unsaved`. The eleventh package opened nothing at all in this case. Rust red has no journal.
- **Still not named each time (known limits):**
  - Two sessions that both ended in the middle of a `--resume`. The newer one comes first, and the other one only shows up once that one is done.
  - A session that only gets stuck when red writes, for example because its folder has an access list or `failed-journals` isn't private.
  - A session whose snapshot has nothing unsaved and whose journal is missing. Nobody knows if there was more, and there's nothing left to bring back.
  - A session whose lock can't be read, because nobody can tell if a window still has it open.
  - A session whose archive is there but cut off or changed. The search only looks whether its files are there and private.
- **Known limit of the second look:** it holds the lock of a session that looks damaged for a moment. Another `red --resume` that wants the same session just then waits up to about 100 ms, and could then pass over it.

### The port, repaired: a disk error can make `red --resume` open an older text

- **When:** the newest snapshot of a crashed session has a damaged journal block, and the disk can't read the snapshot before it or the journal at that moment.
- **What happens:** `--resume` normally goes back to the snapshot before it and brings everything back from the journal. With the disk error, it called the session damaged and opened an older text with unsaved work instead. The next try could have opened the right one.
- **What's lost:** nothing on the disk, and the message names the folder. But somebody could go on with the older text.
- **Why:** `select` in `red/session/generation.blood` dropped that error. It was found by reading, in the review of `names-damaged-sessions` on 2026-12-28.
- **Status:** repaired on the same branch. `select` still chooses the same snapshot, so nothing changes for saving and for detached sessions, but it passes the error on. `--resume` now ends with it, as with any other disk error, and the next try starts with the same session. The error only counts if going back could have worked: without a journal, or with a finished archive, an unreadable `previous.json` doesn't stop `--resume`. Tests: "if only the disk keeps --resume from going back behind a damaged snapshot, the next one still can" and "a snapshot that the disk can't read stops --resume only if it's needed for the way back".
- **What's left:** if `previous.json` stays unreadable, red opens the text from the archive but can't save the session after that, and warns that crash recovery isn't being saved, as with a full disk. Saving files isn't affected.

### The port: while a session ends, its owner can run without a pause for up to five seconds

- **When:** somebody stops the session but doesn't take the answer, and the attached window has typed something meanwhile. Nobody reads that any more, so its socket stays ready, and the owner never sleeps. Read by Port core, not tried.
- **Fix:** in `wait_for_work` in `red/detach/server.blood`, leave out the attached window while the session is ending.

### The port: `red --stop` in rare cases with a damaged or blocked journal

Both found by Ada in `red/editor/session/before_stop.blood` and only read, not tried.

- **It can say yes too early:** if the journal on the disk was damaged without changing its length, red doesn't notice, because it only looks at the file's identity and length. If the last snapshot then fails, too, `--resume` loses the edits since the snapshot before it. Reading and checking everything before each stop would take too long for that.
- **It can refuse although there's room:** if only the journal can't be written, red doesn't get as far as a new snapshot, because it syncs the journal first. The session goes on, and `:w` or `:qa!` helps. That's the safe side.

### The port: a snapshot of a newer red isn't recognized while the session is open

- **Where:** `read_slot` in `red/session/checked_generation.blood`. Seen by reading (2026-12-28, Ada's review of 3c8103c7), not tried.
- **What happens:** once red has written a snapshot, it only trusts its own ones. If somebody puts a newer red's `latest.json` into the folder of the open session, red takes it for a damaged file and replaces it with its next snapshot. Rust red looks at the version first and refuses.
- **How likely:** somebody has to copy the file in by hand, because the open session's lock keeps a second red out. At the start, both editors refuse a newer snapshot.
- **Fix:** ask an unknown file for its version (`check_prefix`) before it counts as damaged. That only costs something for a file that isn't ours.
- **Beside it, only at exactly 256 MB:** `check_oversized` and `check_prefix` ask whether a token begins on the last byte that may be read, and Rust asks whether that byte was used. If a word such as `true` is cut off there, Rust refuses to replace the file, and the port probably does. It has no practical effect.

## red and vimlet

- **The other seven of the 12 problems** are in the same table.

### red 881ac1915, in Helix mode: a click behind the end of a wrapped line can put the cursor on its last letter

- **When:** the window starts inside a wrapped line, a row above the visible ones has a tab, and the click goes behind the end of the line's last row. Anywhere else, the cursor goes behind the last letter.
- **What happens:** `i` and `X` make `enXd` out of `end`. The port gives `endX`, and so does red without the tab. Tried in eight small cases, with one line of 306 letters in a window 57 columns wide.
- **Where:** `src/editor/display_layout.rs`, lines 1228 to 1246. The changes of columns of the hidden rows stay in the list for the first visible one.
- **The port** stays as it is. A click there is the only difference.

### red after 0.18 (881ac1915): after your first message to the agent, the focus jumps back to the pane while you type in the file

- **Where:** `commit_sent_prompt` in the bundled agent plugin's `pane.lua:67`. After the first message in a new pane, it focuses the message field once the message has reached the agent, even if you have left the pane by then.
- **What happens:** open the pane, send a message, and go back to the file to type while the agent still starts. As soon as it has started, the rest of your words lands in the message field, and Enter would send them to the agent. The file stays in Insert mode, so the next command you type there becomes text, such as "O". Nothing is deleted, but the word in the file is cut off.
- **Shortest test:** a stand-in for Codex, a new pane, "go on", yes to the question about trust, and typing in the file right away. "user-0-end" becomes "user-0" in the file and "-end" in the message field.
- **Status:** confirmed in the real programs with `tools/crash-agents` before it waited for the agent (3d8f753e): in 16 of 80 runs with the port, and in Rust red with the same seeds.
- **The port** does the same, because it's the same plugin.

### red after 0.18 (881ac1915): a message that the agent refused can still share a terminal

- **Where:** `handle_agent_pane_request` in `src/editor/agent_pane_host.rs`. It notes the terminals that a message mentions before it asks whether the queue has room. If the queue is full, red says "Agent follow-up queue is full", but the mention stays.
- **What happens:** the next message that goes to the agent shares the terminal, although it doesn't name it. The agent gets the end of its text and may read the rest.
- **Shortest test:** fill the queue with 16 messages while the agent works, send "look at @shell", which gets refused, and let the next one from the queue go out.
- **Status:** confirmed in the port by a test. Red's own test for its repair does the same.
- **Repaired in red** in 56f619ef7 (#643). **The port** has that repair too, without the part for Flare.

### red (881ac1915, also in `main` a9907bfcd): a message shares the terminals of the messages behind it

- **Where:** `share_mentioned_terminals` in `src/editor/shared_terminals.rs`. All waiting messages share one list of mentions, and the first one that goes out takes the whole list.
- **What happens:** while the agent works, you send "go on" and then "what went wrong in @shell?". As soon as "go on" goes out, the agent gets the end of the terminal's text and may read the rest. The message that names the terminal goes out without that text. If you discard the queue in between, the agent can still read the terminal, although no message named it. It stays readable for the whole conversation, until you press Ctrl-w Enter in the terminal, or its shell ends.
- **What you see of it:** the message "Codex can read @shell", which comes too early, and the terminal's title.
- **Status:** confirmed in the port by three tests (4aba2341, on `mentions-taken`), before the port had its repair. For Rust red only read in the code, which is the same.
- **Repaired in red** in b8c1e59f8 (#651), for 0.18.1: each message keeps its own mentions, and shares them once the agent has it. **The port** has that repair too.

### red (0.18.0, also in `main` b8c1e59f8): Ctrl-w Enter does nothing in a terminal that no agent can use yet

- **Where:** `add_control_keys` in `src/editor/terminal_windows.rs`. It only assigns the key if `active_terminal_control` finds something to take back.
- **What happens:** the sentence that says how to share the terminal never shows. And what #651 added for this key, taking the terminal out of a message that waits, can't be reached: the message shares the terminal when it goes out. Discarding the message helps.
- **Status:** confirmed in the installed 0.18.0, with a home of its own, and in the port with `tools/check-editor taken_from_a_waiting_message`. The session that repairs red confirmed it on `main`.
- **Repaired in red** in d9c5bcd4 (#653), for 0.18.1: the key works in every terminal of the user's own, except with `disable_ai`. It also took some of the user's own key bindings away there, which e03a7092 (#654) repaired. **The port** does the same as both together (`PLAN.md`).

### red 0.18 (881ac191): after `--resume`, the pictures that the agent looked at are missing

- **Where:** `shows_session` in the bundled agent plugin's `recovery.lua`
- **What happens:** at the start red shows its own copy of the conversation, which has only the texts. When the agent program has loaded the conversation, with the pictures it read, the plugin keeps the copy because it already shows that conversation. The activity line of the step is missing too. Nothing is lost: opening the conversation from the list of sessions shows the pictures.
- **Status:** seen in the port with the real Claude Code. For Rust red only read in the code: the plugin is the same file, and `restore_agent_plugin_state` in `src/editor.rs` sends the same event.
- **The port** does the same.

### red 0.17.0: what you type at the end of a long paragraph isn't visible

- **Where:** `ensure_cursor_visible`, `check_bounds` and `buffer_line_visible_from` in `src/editor.rs`. To follow the cursor, red is content if any row of its line is visible. The margin of three lines (`scrolloff`) then moves the window up, also if the cursor's own row leaves it.
- **What happens:** with red's default settings in a window of 80 x 24, a paragraph is one long line that takes about ten rows or more. At its end, press `A` and type. Once the text starts a new row, it lands below the window, and nothing shows. The text itself is right.
- **Shortest test:** 20 paragraphs of 749 letters and a dot, with empty lines between them, then `21GA` and a few letters. In Markdown with links it already happens after `A`, because the links show in full there.
- **Status:** confirmed with the installed red in an empty home: plain text with 750, 900 and 1,200 letters, Markdown from 600 letters on.
- **In the newest red** (9ca8e4c1d), #596 repairs it for typing. **What's left:** right after `A` in a Markdown paragraph with links (tried with 1,200 and 1,500 letters), the cursor's row is still hidden until you type a letter.
- **Repaired completely** on red's `main` in 119a2d73e (#616): the check now looks for the row with the cursor, not for any row of the line. Read in its code, not tried in the real program.
- **The port** on `main` has it too. On `catch-up` it's repaired, also right after `A` (`red/editor/scroll/wrapped_tests.blood`), and gets to `main` with the new pin.

### red 0.17.0: a line number of another file shows below an agent's edit

- **Where:** `paint_agent_preview` in `src/editor/rendering.rs:2288`. If the window has no bar at the top, red makes room for the title and lowers the height by one. Then it clears the area from the old first row with the new height, so it misses the last row.
- **What happens:** with Follow on, an agent changes a file that's shorter than the window. The last row of the preview still has the line number of the file underneath.
- **Status:** seen in the recordings of Rust red (`red/editor/fixtures/agent_preview.jsonl`, walk 4).
- **The port** does the same.

### red 0.17.0: an inline request about the last line leaves out its end if the line has emoji families or accents

- **Where:** `current_line_range` in `src/editor.rs:26958`. For a last line without a line break it takes `length_for_line`, which counts what the user sees as one character, as the number of code points.
- **What happens:** the cursor is on the last line, `日本語 wide 👩‍👩‍👧 line é`, and you press `Space i`. The agent gets the line without its last four characters. If it proposes an edit, the new text replaces only that part, and `ne é` stays behind it. Undo brings the old line back.
- **Shortest test:** a file with only that line and no line break at its end. A line break, or a selection with `V`, avoids it.
- **Status:** seen in the recordings of Rust red (`red/editor/fixtures/inline_requests.jsonl`, walk 34).
- **The port** does the same.

### red 0.17.0: "Inline answer" opens on top of the comment that it belongs to

- **Where:** `anchored_view` in `src/editor/surfaces.rs`. While another popup is open, there's no cursor on the screen, so red takes the cursor's place inside its window. That misses the window's own place and the rows of comments above the line.
- **What happens:** ask something with `Space i`, wait for the answer, and press `v` in its popup. The answer covers the rows of the comment instead of opening below the line.
- **Status:** seen in the recordings of Rust red (`red/editor/fixtures/inline_requests.jsonl`).
- **The port** does the same.

### red 0.17.0: on a Mac, an agent that checks a plugin gets cut-off paths of a folder that's already gone

- **Where:** `plugin_check` in `src/editor/agent_plugins.rs` checks a copy of the plugin in a temporary folder, and then replaces the copy's path in the answer with the plugin's own.
- **What happens:** Lua shortens the name of a file to 60 characters in its messages. A Mac's temporary folder already has 48, so the message has `...` and the end of the copy's path. The replacement doesn't find the path, and the agent reads about a file that it can't open.
- **Status:** seen in the recordings of Rust red (`red/editor/fixtures/agent_plugin_calls.jsonl`). With a short temporary folder the paths are right.
- **The port** does the same.

### red 881ac1915: Flare's snow keeps painting while nobody can see it

- **Where:** `moves` and `draw` in `src/ui/guide_light.rs`. While the user is elsewhere or has a serious question to answer, `draw` leaves out the snow and the sparks, but `moves` still says that the next frame looks different.
- **What happens:** on a day with a surprise, red paints equal frames for up to six seconds. Nothing is wrong on the screen.
- **Status:** confirmed with the port's copy of these functions, which gives the same frames as red's in every recording.
- **The port** does the same.

### red 881ac1915: Flare's private folder can be read by others, and can stay behind

- **Where:** `src/guide/voice.rs`, which makes the folder `red-flare-…` for the program behind Flare.
- **What happens:** the comment calls the folder private, but it gets the usual mode 0755. Claude Code's briefing is in it. And if the editor ends while Codex is still being set up, the folder stays in the temporary folder.
- **Status:** the mode is read from the code and the folder that stays was seen while the port was written. The briefing has no text of the user's, so it's harmless.
- **The port** uses mode 0700 and always takes the folder away.

### red 881ac1915: Ctrl-R in Flare's line puts a whole line above the typed text

- **Where:** the line in which you type to Flare, with a register that holds a whole line, such as after `yy`.
- **What happens:** the line from the register comes before the words that are already there, not at the cursor.
- **Status:** seen with the recorder's copy. Not compared with Neovim.
- **The port** does the same.

### red 881ac1915: Flare's `u` can take away a split that the user made

- **Where:** `Undo::note_step` in `src/editor/guide/undo.rs`. A step that changed nothing puts the earlier checkpoint back, but `left` is noted again with the user's windows in it.
- **What happens:** let Flare split a window, press Esc and split once more yourself. Then ask Flare for a window that already has the focus, and press `u`. Both splits are gone. Without the last question, `u` isn't offered, which is right. No text gets lost.
- **Status:** confirmed with the recorder's copy.
- **The port** does the same.

### red 881ac1915: a definition that Flare asked for can still move the cursor after you stopped it

- **Where:** `stop_guide` in `src/editor/guide/requests.rs` leaves the request to the language server alone.
- **Status:** suspected, from reading the code.
- **The port** does the same.

### red 0.17.0: the guided tour stops at "press u to undo"

- **Where:** `TutorialSession::observe` in `src/tutorial.rs` waits for `Action::Undo`. Since vimlet, the key `u` arrives as `Action::VimletInput`.
- **What happens:** in the first lesson of `:tutorial`, you type `i`, a letter, Escape and `u`, as asked. The letter goes away, but the tour stays at the same step.
- **Status:** confirmed with the release build. `:tutorial next` skips the step. Learn Red (`:learn`) isn't affected, because its lessons don't use vimlet's keys.
- **The port** notices the undo and goes on.

### red 0.17.0: the cursor can be shown on the wrong row at the end of a file

- **Where:** `render` in `src/editor/rendering.rs:1410`. It follows the cursor, checks the bounds, paints, and then `render_diff` calls `draw_cursor`, which follows the cursor once more. With a last line taller than the window and a `scrolloff`, the bounds check and following the cursor disagree, so the view moves after the paint.
- **What happens:** the screen shows the line before the last at the top, but the cursor stands on the first row, on text that isn't its own. The next key moves the view back.
- **Test:** a window of 60x14 with `scrolloff = 3` and `breakindent`, two lines in `a.py`, the second one longer than the window once it's indented. Press `G`, `d`, `d`, `p`. The cursor is on line 2, which starts on the sixth row, and red puts it on the first.
- **Status:** confirmed with the recorder in the pinned red and in 9ca8e4c1d, and the order of the calls with a debugger. Rare, and the text is right.
- **Also with `gc`:** a small window makes it less rare. In 881ac1915, `3gcw` on the last line, 121 characters in a window of 13 columns and 8 rows, does it too (random run 130197). The recording shows it: red paints line 145 at the top and the cursor's line 146 on the sixth row, but says that its view starts with line 146, and puts the cursor on the first row. That `draw_cursor` moves the view here as well comes from reading red's code, without a debugger.
- **The port** paints the same view and has the cursor on its line.

### red 0.17.0: Escape doesn't cancel a count

- **Where:** `event_to_key_action` in `src/editor.rs:25885`. The count is only cleared once a key has an action. Escape has none in Normal mode, and neither do unknown keys such as `gp`.
- **What happens:** you type `2`, change your mind, press Escape and then `dd`. Red deletes two lines. Pressing Escape several times doesn't help.
- **Shortest test:** a file with three lines and the keys `2`, Escape, `dd`. Red leaves one line, Neovim leaves two.
- **Status:** confirmed with the release build and with Neovim 0.12.1.
- **Fix:** clear the count on Escape, and after a key that does nothing.
- **Decided on 2026-12-25:** Escape cancels the count, in Rust red from 0.18 on and in the port with the next pin. Until then the port does the same as 0.17. Found by `tools/compare-sessions --suggestions`.

### red 0.17.0: `--self-check` passes with an unreadable theme

- **Where:** `bundled_theme_files` in `src/assets.rs:327` leaves out a built-in theme that isn't valid UTF-8, and `src/self_check.rs` only looks at the files it gets.
- **What happens:** a release with such a file would pass its own check, and the theme would be missing. No theme is damaged today. Read in the code by Ada, not tried.
- **The port** does the same.

### red 0.17.0: Ctrl or Alt with a letter types the letter in Insert mode

- **Where:** `src/editor.rs:17123`.
- **What happens:** `Ctrl-w`, `Ctrl-u` and `Ctrl-r` type "w", "u" and "r". In Vim they delete a word, delete the line and insert a register. `Ctrl-c` types "c" and doesn't leave Insert mode. The docs don't mention it, and anyone used to Vim runs into it within minutes.
- **Status:** confirmed in both editors by the session that audited the port. The port does the same. Whether red should follow Vim here is a decision for you.

### red 0.17.0: one folder without read permission breaks the file picker

- **Where:** `src/workspace_paths.rs:245`.
- **What happens:** in a small project the list is empty. In one with 6,000 files only a part of them shows up, a different one each time, so files are missing without a clear sign.
- **Status:** confirmed in both editors by the same session.

### red 0.17.0: a setting for one plugin can stop the pickers for symbols and references

- **Where:** `plugins/lsp_symbols.lua:48`. Any `[plugin_config.X]` of your own replaces red's whole default table, and `lsp_symbols` ends at the start because its part is gone.
- **What happens:** for example, `[plugin_config.barbecue]` with one setting is enough.
- **Status:** confirmed in both editors by the same session.

### red 0.17.0: a lesson of Learn Red swallows what other parts of red still had to do

Read in the code by Ada, not tried in red.

- **A file that waits for its formatter** isn't written if you start a lesson before the answer comes. The lesson refuses every action except its own, also the one that saves the file. The port asks you to start the lesson after the save.
- **A language server that wants to change files** never gets an answer during a lesson. The port says no at once.
- **A plugin's preview** can disappear during a lesson, and its window comes back without a buffer. The port keeps the preview.

### red 0.17.0: after a lesson of Learn Red, the file name above the text is gone

- **Where:** `notify_editor_event_changes` in `src/editor.rs:7840` closes the bars of your own windows when the lesson opens its window. Afterwards they come back with the same IDs, and `plugins/barbecue.lua` thinks that they still have their bars.
- **What happens:** `:learn`, Enter, `:learn quit`. The line with the file name is missing until the window shows another file.
- **Status:** confirmed in Rust red 881ac1915 on 2026-12-26. `:tutorial` isn't affected, because it gives your windows new IDs.
- **The port** keeps the bars.

### red 0.17.0: quitting the editor inside an attached session ends with an error

- **Where:** `src/headless/mod.rs:205`. After the last frame the owner only closes the connection. `attach_session` in `src/main.rs` then sends its next heartbeat and gets `Broken pipe`.
- **What happens:** `:qa!` in a session that you attached to ends with `Error: Broken pipe (os error 32)` and status 1, though everything went well.
- **Shortest test:** `red --detach=work a.txt`, then `:qa!`.
- **Status:** confirmed with the release build, every time.
- **The port's** owner says that it stopped, and its client ends normally. With an owner of Rust red it shows the same error.

### red 0.17.0: a file given to `--detach` can be taken for an option or a command

- **Where:** `start_detached_owner` in `src/main.rs:797` passes the files on without `--` before them.
- **What happens:** with `red --detach=work -- plugin`, the owner gets `plugin` as a command, not as a file. The session never starts, and red says so after five seconds.
- **Status:** suspected, from reading the code.
- **The port** puts `--` before the files.

### red 0.17.0: a FIFO in place of a session's PID file hangs red

- **Where:** `src/session_ipc/endpoint.rs:132`. `session_is_active` reads the PID file with `read_to_string`, which waits until somebody writes into a FIFO. Reading the token file has the same problem (`src/headless/mod.rs:334` and `343`).
- **What happens:** `red --detach=x` and `red --attach=x` never return. Only somebody who may write into `~/.config/red/run` can cause it, so it's no danger from outside.
- **Shortest test:** `mkfifo ~/.config/red/run/x.pid` next to a socket and a token with that name, then `red --attach=x`.
- **Status:** confirmed with red's own function. The port refuses anything but a regular file.

### red 0.17.0: an attached terminal makes room for any row number

- **Where:** `src/main.rs:1201` and `1311`: `rows.resize_with(patch.row + 1, …)`. A row of `usize::MAX` overflows, and a merely big one takes all memory.
- **Status:** found by reading. It takes a broken or hostile owner, which could do worse anyway. The port refuses rows from 4096 on.

### red 0.17.0: changed rows may never reach an attached terminal

- **Where:** `src/headless/mod.rs:198`. The owner redraws in the background, then a piece of a big paste arrives that isn't the last, then a heartbeat. The client's revision goes up without the rows that changed.
- **Status:** suspected. A test of the port's version is being written.

### red 0.17.0: with tables off, a click in Visual mode can hit another character

- **Where:** `src/editor/mouse.rs:297`. A press ends Visual mode, which hides Markdown's markup again. Red remembers the rows from before the press only if tables are on.
- **What happens:** the click is looked up in rows that aren't on the screen yet, so the cursor lands beside the character under the mouse.
- **Status:** found by reading, not tried. The port uses the rows on the screen in all of Markdown.

### red 0.17.0: after a list was open, arrow keys and Delete do nothing until you leave Insert

- **Where:** `continue_file_vim` in `src/editor/file_vim.rs:171`. The Vim engine types the text in Insert mode. Opening or closing a list, such as suggestions, the file picker or the command palette, is an action that it doesn't know. So red ends the engine's Insert, although the editor stays in Insert mode.
- **What happens:** from then on Left, Right, Up, Down, Home, End and Delete do nothing, because only the engine handles them (`src/editor.rs:17169`). They work again after Escape. And `2o`, `b`, Escape adds one line instead of two if suggestions were open. `3i`, `3a`, `3A` and `3O` behave the same. `3.` makes three steps for undo instead of one. After `iax`, an emoji with a skin tone in two parts, Escape and `.`, the cursor is one place too far to the right.
- **Shortest tests:** a file with the line `alpha beta`. `oal`, Tab, Left, `x` gives `alphax` instead of `alphxa`. `2ob`, Escape adds one line.
- **Status:** the count is confirmed with the release build, the arrow keys with recordings of the unchanged editor: in 600 random sessions, Left and Home did nothing in 9 of 9 cases after an accepted suggestion. Seven older recordings in `dialogs.jsonl` show it after the palette and the pickers. Neovim moves the cursor and adds two lines.
- **Fix:** `tools/recorder/red-suggestions.patch`. Opening and closing suggestions leaves the engine alone, and an arrow key or Delete gives Insert back to it. That's about 15 lines.
- **The port** does the same as the patch. After an accepted suggestion, the count is still lost, as in Rust red. Found by `tools/compare-sessions` and random sessions with completions.

### red's `main`, since b6baa4b75 (#601): after an arrow key, the next letter replaces the selected place of a snippet

- **Where:** `execute_file_or_native_action` in `src/editor/file_vim.rs:355`. An arrow key in Insert mode goes to the Vim engine and returns before `finish_snippet_after_action` runs (`src/editor.rs:23088`). So the snippet's place stays selected, also when the cursor is elsewhere. Red 0.17.0 doesn't have this, because the arrow keys did nothing there (see above).
- **What happens:** you accept `turn(left, right)`, and `left` is selected. Left, then `x` gives `turn(x, right)` instead of `turnx(left, right)`: a word disappears that isn't at the cursor. `u` brings it back. Also, after Up to another line, Tab jumps back into the snippet.
- **Shortest test:** the recording `leaving_a_snippet` in `red/fixtures/completions.jsonl`, from step 10.
- **Status:** confirmed by playing that recording with red 119a2d73e, with and without the line below. The code is the same in e139aa0c2.
- **Fix:** call `finish_snippet_after_action` after such a key, too, with a motion if it was an arrow, Home or End. `tools/recorder/red-suggestions.patch` on `next-recorder` does that.
- **The port** has always done it right.

### red 0.17.0: `gv` selects one character too many after a change

- **Where:** `capture_last_visual_selection` in `src/editor.rs:26177`. The end of the selection is a mark on its last character. An edit that replaces that character moves the mark behind the new text (`src/undo.rs:157`).
- **What happens:** select the last word of a line, change it with `U`, `~`, `rx` or `c`, then press `gv`. The selection now has the line break too, so `d` joins the line with the next one. It's the same after `J` if the selected line was empty behind the cursor (`V`, Escape, `Jgv` on a line with only `#`): red goes to the end of the joined line, and Neovim and the port to its start.
- **Shortest test:** a file with the lines `one bee` and `two`, and the keys `wveUgvd`. red leaves `one two`, Neovim leaves `one ` and `two`.
- **Status:** confirmed with the release build and with Neovim 0.12.2.
- **Fix:** keep the mark on the last character of the new text, for example by moving a mark right behind the selection instead, and stepping back one character for `gv`.
- **The port** does what Neovim does, also in the middle of a line, where Rust red selects one character too many (`veUgvd`). Since the seventeenth package that holds for the start of the selection too: after `wve`, Escape and `g~~`, `gv` selects the word, and in Rust red everything from the start of the line. Found by `tools/compare-keys --edit`.

### red 0.17.0: Markdown below a code block can lose its colors after scrolling up

- **Where:** `viewport_highlight_spans` in `src/editor.rs:6322`. For its colors, red parses the window and as many lines above it. If that starts inside a code block, the block's last line looks like the start of another block, and everything below counts as code. `markdown_fence_start` is there to prevent that, but it looks from the top of the window and not from where the parse starts.
- **What happens:** headings, bold text, links and code below the block all get the one color of a code block. Ctrl-L doesn't bring the colors back.
- **Shortest test:** a Markdown file with 15 lines of text, a Python block of 20 lines (it ends in line 38) and 60 more lines of text, in a terminal of 80 by 24. After `G` and three times Ctrl-U, everything on the screen is green.
- **Status:** confirmed with red's own code in the recorder. The code is the same in the newest red, 519f91520.
- **Fix, not tried:** call `markdown_fence_start(buffer, parse_start)`.
- **The port** does the same. Found by `tools/compare-keys --explore`, seed 170199.

### red 0.17.0: a new line above can leave the first line starting in its middle

- **Where:** red keeps `skipcol`, how much of a long wrapped first line is scrolled away, when an edit changes which line is first. The next line then starts at that offset too.
- **What happens:** scroll into a very long wrapped line, then press `O`. The window starts at another line, but red still leaves out as many columns as before, so that line shows from its middle. It's only drawn wrong. The text and the cursor are right.
- **Shortest test:** a window of 30 by 9 with `scrolloff = 99` and a file that starts with a few long lines, and the keys `o`, Escape, `312a)`, Escape, `O`. red keeps a `skipcol` of 130.
- **Status:** confirmed with red's own code in the recorder, not in a terminal.
- **The port** starts the line at its beginning. Found by `tools/compare-keys --edit`, seeds 70216 and 70283.

### red 0.17.0: a comment above a long last line hides the cursor

- **Where:** `reveal_last_wrapped_line` in `src/editor.rs:28465`. It scrolls down row by row until the end of the file's last line is in view. A comment above that line goes together with the line's first row, and the cursor can be in that row.
- **What happens:** the last line wraps, has a comment above it, and both don't fit into the window. With the cursor at the start of the line, red scrolls it out of view, scrolls back at the next step, and so on. The cursor is drawn on a wrong row.
- **Test:** a window of 30 by 9 with `wrap`, and a file that ends with a line of 109 characters and an empty line. Put a comment of two lines on the empty line and delete it with `d G`, so the comment moves to the long line.
- **Status:** confirmed with red's own code in the recorder (walk 93 of `red/editor/fixtures/inline_comments.jsonl`), not in a terminal.
- **Fix:** `tools/recorder/red-comments.patch`: the line's first row stays when the cursor is in it. Only that one walk of 120 changed.
- **The port** does the same as the patched red.

### red 0.17.0: `dd` can delete two lines at a form feed

- **Where:** red's text buffer uses `ropey` with its default features (`Cargo.toml:122`), which also end a line at VT, FF, NEL, U+2028, U+2029 and a lone `\r`. vimlet's `line_end` (`src/text.rs:101`) only ends one at `\n`.
- **What happens:** red shows `one\ftwo` as two lines. `dd` on either of them deletes both, and so does `:2` followed by `dd`. `$` stops on the form feed, so `x` there joins the two lines, and `D` does nothing. Line numbers after it are higher than in Neovim.
- **Shortest test:** the text `one\ftwo\nthree\nfour\n` and the keys `j`, `dd`. red leaves `three\nfour\n`, Neovim `one\ftwo\nfour\n`.
- **Status:** confirmed in red 0.17.0 for all six characters, compared with Neovim 0.12.1. `u` brings the text back.
- **The port** fixes it: only a line feed ends a line.

### vimlet 0.2.1: `$` and `D` stop before a carriage return that ends the file

- **Where:** `line_end` in vimlet's `src/text.rs:101`. It drops a `\r` before the end of the text, although only a `\r\n` ends a line.
- **What happens:** with the text `ab\r` and no line feed, `D` on the `a` leaves the `\r` behind. Neovim 0.12.1 deletes all three characters, and its `$` goes to the third one instead of the second.
- **Shortest test:** `(&"ab\r").line_end(0)` gives 2 instead of 3.
- **Status:** confirmed. It only matters for a file whose last character is a `\r`.
- **The port** fixes it with one rule for line endings (improvement 32), as does [vimlet's pull request 7](https://github.com/codersauce/vimlet/pull/7). Found by Ada in the job `vimlet-signatures`.

### vimlet 0.2.1: `l` can't move past a carriage return inside a line

- **Where:** `normal_cursor` in vimlet's `src/motion.rs:289`. It treats every `\r` as the end of the line and moves the cursor back.
- **What happens:** with the text `a\rbc`, `l` stays on the `a` however often you press it. `w` does get past it. In Neovim, `l` moves on to the `\r` and then to `b`.
- **Shortest test:** the text above and the key `l`.
- **Status:** confirmed in vimlet. It only matters for files with a `\r` in the middle of a line.
- **The port** fixes it as above. Found by Astra in the job `vimlet-resolver`.

### vimlet 0.2.1: `cc` fails on a line that starts with a lone carriage return

- **Where:** `cc!<Esc>` on the text `\ra\n\r`, with the cursor on the first line. The engine answers `StaleResult`, meaning that the text changed behind its back.
- **Status:** confirmed with vimlet's `trace` example. Such lines are very rare. The port does the same.

### red 0.17.0: a color with accents or symbols in a theme file ends the editor

- **Where:** `parse_rgb` in `src/color.rs:117`. It cuts the text after "#" at fixed places, and `#1éé1` or `#€€` have a letter there that takes several bytes.
- **Status:** confirmed by calling the function. A typing mistake like that in a theme of your own is unlikely.
- **The port** reports the color as invalid. So does red 77c52609, for every wrong digit.

### red 0.17.0: saving a setting could double carriage returns

- **Where:** `src/config.rs:2781`. If every line of `config.toml` ends in `\r\n`, it replaces each `\n` of the new text by `\r\n`, also one that already has a `\r` before it.
- **Status:** confirmed for the function, but red's settings don't run into it. They're written with `toml_edit`, which turns every `\r\n` into `\n` first.
- **The port** keeps the line endings as they are. Found by Ada in the job `signatures-system`.

### red 0.17.0: plugins don't hear when a long line scrolls the window sideways

- **Where:** `ensure_cursor_visible` in `src/editor.rs:28494` moves the window while red draws. For keys, red draws after `notify_editor_event_changes` (line 7644) has told the plugins.
- **What happens:** with `wrap = false`, `$` in a long line scrolls the text sideways, but there's no `viewport:changed`. Plugins also keep reading the old `vleft`, until something else refreshes it.
- **Status:** confirmed by a recording.
- **The port** sends the event, with the right column.

### red 0.17.0: a package that's replaced at the wrong moment gets another one's approval, or is removed

- **Where:** `Action::PluginManagerTrustConsent` in `src/editor/package_actions.rs:381`, and `apply_plugin_manager_operation` in `src/editor.rs:341`.
- **What happens:** the question about native grammars reads the package's name first and the digests of its files second. If another red installs a different version in between, the question shows the old name with the new files, and "Approve exact bytes" approves the new ones. "Remove" and "Disable" only know the package's ID, so they also hit a version that arrived after you opened the list.
- **Status:** suspected. It takes two editors, and for the first one a moment of a few milliseconds.
- **The port** asks again if the package has just changed, and refuses to remove or switch off another version than the one you chose. Found by Ada in the review of the package screens.

### red 0.17.0: a value that a plugin has deleted can come back after a crash

- **Where:** `merge_plugin_storage_snapshot` in `src/preferences.rs:564`, called at `src/editor.rs:27555`. After a crash, it adds every value of the session's snapshot that `preferences.json` lacks. It can't tell a deleted value from a lost one.
- **What happens:** a plugin deletes a value with `red/StorageDelete`. That's in `preferences.json` at once, but the snapshot is up to five seconds older, or more if nothing on the screen has changed since. If red crashes before the next one, `red --resume` puts the deleted value back, also on disk. Only plugins that are programs of their own can delete values, the ones in Lua have no call for it.
- **Shortest test:** install red's `examples/rpc-hello-plugin` (its `red_api` has to be raised to `^0.23.0`). Type something, run `:RpcStorage`, type again, and wait seven seconds. Then run `:RpcStorageClear`, `kill -9` red within half a second, and start `red --resume`. `rpc-hello:count` is back in `preferences.json`.
- **Status:** confirmed with the installed red in an empty home. With seven seconds between deleting and the crash, the value stayed deleted.
- **Fixed in red** with 9521de7c8 (#589): the snapshot says whether saving the values had failed. If not, and if `preferences.json` can be read, `--resume` leaves the values alone.
- **The port** does the same as the newer red. Its preferences are saved by a thread of their own, so its snapshot also calls a value unsaved while that's still going on. Found by Ada in the review `plugins-review-session-data`.

### red 0.17.0: an empty preview can be edited

- **Where:** `insert_str` in `src/buffer.rs:1009`. It takes another path for an empty text, which doesn't ask whether the buffer is read-only, while line 1098 does.
- **Status:** suspected. Nothing in red seems to call it for a preview.
- **The port** keeps it. Found by Ada in the job `signatures-text`.

### red 0.17.0: `[picker.icons]` can never be set

- **Where:** `known_schema_path` in `src/config.rs:2110`. It knows `picker.icons.style`, but not the table `picker.icons` itself.
- **What happens:** red reports the table as unknown and ignores it, in every config.
- **Status:** confirmed by a recording, and in both editors by the session that audited the port.
- **The port** keeps it, since its answers have to match. Found by Ada in the job `signatures-config`.

### red 0.17.0: smaller mistakes confirmed by recordings or small tests

None of them loses work, and the port does the same unless noted.

| Where | What happens |
|---|---|
| `src/ui/signature_help.rs:198` | If a server marks an overload that doesn't exist, such as the third of two, the popup says `2/2` and shows the first one. The port does the same. Confirmed with recordings. |
| `src/ui/signature_help.rs:46` | If a server names one parameter by its place and the next by its text, and both are called the same, the popup marks the first one twice. For `f(x,x)` with the labels `[2, 3]` and `"x"` the second `x` never lights up. The port does the same. Confirmed with recordings. |
| `src/window.rs:1361` | Restoring a layout with one missing file loses the whole layout. The comment at line 1624 says that only happens when every file is missing. |
| `src/editor.rs:27044`, `replace_range`, with `src/window.rs:957` | Enter in one window can move the view of another window on the same file to an empty place. It happens if the other window's view starts at the end of a long wrapped line, you press Enter at that end, and the new line gets a big indent, as after an open bracket. red lets the other windows follow after each replacement. After the line break, their view falls to the start of the new line, and it stays there when the indent arrives as a second replacement. So the other window shows the rows of the indent and pushes its text down. Seen in red 0.18.1's release build in a window of 50 by 13 with `wrap` and `scrolloff = 0`. Line 2 is `w1` to `w30`, ` (aZ ` and `v1` to `v30`, with 19 short lines around it. Keys: Ctrl-w `v`, `10j`, Ctrl-w `w`, `j`, `fZ`, `C`, Enter. **The port** lets them follow once per key, so the other window's text stays where it was, except that it also goes to the new line, to the end of its indent. **Neovim 0.12.1** with `smoothscroll` keeps the view in the long line. An open difference. Found by `tools/compare-keys --more`, seed 8454. |
| `src/window.rs:1540` | After an edit in another window, a wrapped line can stay scrolled past the cursor, as in recording 346 of `follow_edits.jsonl`. |
| `src/window.rs:1810` | `set_active` with a number that doesn't exist leaves no window marked as active. |
| `src/assets.rs:300,624` | A file of the wrong kind is accepted: `resolve_plugin("unicode_demo.md")` finds one. |
| `src/ui/render_buffer.rs:482` | Comparing a grid with fewer cells than its size says panics. Only tests make such a grid. |
| `src/ui/render_buffer.rs:573` | `dump(true)` drops the first character after a change of style. Only used for debugging. |
| `src/action/keys.rs:50` | An empty list of actions counts as a motion. |
| `src/editing/line_hunks.rs:70` | With a lone `\r` in the text, the differences between two versions can carry too little of the new text. `"\n\r"` and `"\r\ra"` show it. |
| `src/unicode_utils.rs:190,202` | `"\r\n"` counts as two positions but one character. |
| `src/unicode_utils.rs:413` | The column after the emoji variant of `#` is 1, although `display_width` says that it's 2 wide. |
| `src/config.rs`, `log_file` | `--check-config` reports a problem, CFG303, if red's config folder doesn't exist yet, because it can't open the default log there. A normal start creates the folder. |
| `src/main.rs:496` | `red plugin update --all` ends with status 0 even if an update failed. If a package can't be read, the message says `Failed to update registry` and doesn't name the package. |
| `src/plugin/package.rs`, `set_enabled`, `remove` | Before the first installation, `red plugin disable NAME` says that it can't claim the packages folder, not that NAME isn't installed. |
| `src/tutorial.rs`, the tutorial's practice text | The practice file shows `println!(\"Total: {}\", …)` with the backslashes, because a raw string in the Rust escapes its quotes. The port shows the same. |
| `src/tutorial.rs` | The tour's first step says "Press Insert: Ctrl-c to return to Normal mode", because Ctrl-c sorts before Esc since #591. The port does the same. |
| `src/editor.rs:4254`, `start_tutorial` | The card with the first step only shows after the next key that changes something. The port shows it at once. |
| `src/cli.rs:327` | `red plugin install OWNER/REPO --catalog-url URL` ignores the URL without a word, although the option needs `--catalog`. |
| `src/main.rs` | A start that fails because there's no terminal still writes a complete session. The next `red --resume` then opens the file of that start. The port leaves nothing. |
| `src/config.rs:2723` | Saving the layout of the status line deletes the comments above `[statusline]`, also those at the top of the file if it's the first table. The port only loses the ones directly above it. |
| `src/config.rs` | Wrong kinds of value, such as `plugin_config = 3`, are ignored without a message. |
| `src/editor/rendering.rs:3874` | The message of a problem covers the label of a Markdown alert, as in "ℹ Not■ problem 7". |
| `src/session/workspace.rs`, `save` | Two copies of a text without a name. A plain window shows it, and a second one from `--resume` has it, too. If the plain one quits first, the other adds its copy to the saved workspace. Nothing gets lost. Read in the code by Ada, and the port does the same. |
| `src/editor.rs`, `--resume` | After a crash, a file that you hadn't changed comes back with its old text if another program changed it meanwhile. After a second `--resume` nothing says that it's old. `:w` refuses, so nothing gets overwritten. |
| `src/ui/completion.rs:861` | After `co; co`, with the list of suggestions open in between, the list doesn't come back until Enter or Escape. The newer Rust red (9521de7c8) fixes that for typed characters. After Tab or a paste, the emptied list still stays (read in the code, not tried). |
| Not searched | The first typed character removes the background of the current line. It's back after Enter or Escape. |
| `src/editor/file_vim/bindings.rs:64` | Select text with the mouse in Insert mode, press `u`, `U` or `~`, then Escape and `.`. The dot types that letter into the text: `Gh` becomes `uGh`, `UGh` or `~Gh`. What you type after the change comes after it, as in `uYGh`. Replacing with `r` repeats correctly. Recorded in `red/fixtures/next/mouse_insert.jsonl`. The port does the same. |
| `src/editor/mouse.rs` | The wheel over another window that can't scroll any further makes it the active one, but the status line shows that only after the next key. The port shows it at once. |
| `src/cli.rs:172` | `red completions bash` ends with status 101 if its output is a pipe that's closed already. The port ends quietly. |
| `src/editor/learning.rs:34` | Wrong arguments for `:tutorial` and `:learn` show nothing, because the usage text is never drawn. The port does the same. |

- **`:explore` in a window of five rows or less** still makes room for its sidebar, but paints nothing there. The stripe has the terminal's own colors instead of the theme's (`explore_sidebar_rect` in `src/editor/explore_ui.rs:651`). The port does the same for now.

### red 0.17.0: smaller mistakes read in the code

| Where | What happens |
|---|---|
| `src/editor.rs:20293,22270` | If you switch to another window or file after `gd`, the answer still moves the cursor there. A `Ctrl-O` that waited for it then uses that window's list of jumps. Recorded for files in `a_definition_that_comes_late`. The port does the same. |
| `src/editor.rs:20546` | If the file of a definition can't be opened, `gd` still moves the cursor to that line, but in the file you're in, and the error disappears. Found by Ada. The port does the same. |
| `src/editor.rs:13564,13636` | If you close a file and open it again while a rename or a list of code actions is on its way, the server's edit can go into the wrong place of the new text. red compares names and counters, and the counter starts at 0 again. Found by Ada. The port refuses such an edit. |
| `src/editor/signature_help.rs:252` | The answer about a call's parameters ends a counted insert, so `3i` adds the text only once if it comes before Escape. Suggestions had the same problem, which the port fixed. Found by Ada. The port does the same here. |
| `src/editor.rs:25914`, `src/editor/signature_help.rs:98` | Turning the mouse wheel over another window can take the parameters of a call along into it. Found by Ada. The port does the same. |
| `src/editor.rs:22062` | After `p` or `P` with `formatting.on_paste`, red asks the server to format the pasted lines before it tells the server about them. A server that checks the range against its text can refuse or format other lines. The port sends the same messages in the same order. |
| `src/editor/buffer_do.rs:67` | `:wa` counts a buffer as written once it no longer looks changed. If you only added spaces at line ends, and another program has changed the file, red removes the spaces, refuses to write, and still says "wrote 1 buffer". `:wqa` then quits. Nothing of yours is lost. The port reports the conflict and stays open. |
| `src/editor.rs` line 30634, `classify_git_status` | A file that was added to Git and then deleted from the folder counts as a conflict in the file tree. Git reports it as `AD`, which isn't one of its codes for conflicts. The port does the same. |
| `src/editor/shell_command.rs` line 339, `cancel_child` | Suspected. Ctrl-C on `:!sleep 21 & sleep 20` leaves the program in the background running. red sends the interrupt to the whole group, but shells start such programs so that they ignore it, and red only kills the group if the shell itself doesn't end within a second. |
| `src/editor/notifications.rs` line 939 | Suspected. `D` in `:jobs` also removes old notices, not just finished jobs, and counts them as jobs. |
| `src/editor.rs` line 3488, `config_diagnostics_banner` | Suspected. After `:config-diagnostics`, red notes that the problems were seen but never uses that for the message about them. |
| `src/editor/notifications.rs` line 577 | If the message history is full, the warning that red can't back up unsaved work doesn't show anywhere. The port shows it in the status line. |
| `src/editor.rs` line 30285, `git_status_listing` | Suspected. red reads the state of the folder for its cache only after Git has ended. If a file appears in between, plugins get the list without it, for up to 250 ms. |
| `src/editor.rs` line 16868, `complete_command_line` | Suspected. red ignores it when the command line refuses a completion. With files whose names contain a line break, pressing Tab twice after `:e a` then completes from a text that isn't there. |
| `src/lsp/mod.rs:144,199` | Printing a request to a language server panics if its parameters are longer than 100 bytes and byte 100 is inside a character. Nothing in red prints one today. The port leaves the function out. |
| `src/lsp/mod.rs:331` | A progress message whose parameters hold a list called `diagnostics` is taken for a diagnostics report, because red tries that form first whatever the method says. No server sends that. The port does the same. |
| `src/copilot.rs:544` | Before Copilot has answered its first message, red keeps 32 commands and drops the rest without a word. Pressing sign-in or sign-out that often in a few seconds is unlikely. Not tested. |
| `src/lsp/workspace_edit.rs:829,847` | The check for a regular file also lets symbolic links through. Only something that swaps a file for a link in the middle of a rename across files could use that, since red looks for links before. The port asks for exactly a regular file. |
| `src/codex/mod.rs:2741` | If Codex sends more than 8 MiB in one message, red reads the start to find out which request it answers. A number that's cut off there counts as a whole one, so `10` can become `1`. It takes 8 MB of spaces before the number, so it won't happen by itself. Not tested. |
| `src/editor/shell_command.rs:339` | Ctrl+C on `:!sleep 21 & sleep 20` only stops the second `sleep`. Shells let background programs ignore Ctrl+C, and red only kills the group if the shell itself is still there after the grace time. The command goes on as running, and another Ctrl+C does nothing. Confirmed with the release build. The port's program service kills the whole group. |
| `src/ui/action_bar.rs:947,979` | In a window of eight by five cells, a menu has no room for its actions and shows an empty box, but Enter still runs the selected one, even if that's "Delete". The port does the same, which was tested. |
| `src/ui/action_bar.rs:562,871` | An action bar one cell wide can write into the cell next to it: with an empty label, which still gets a separator, and with the Arabic ligature `لا`, which counts as one cell but gets drawn on two. |
| `src/editor/rendering.rs:1767` | After `j`, a wrapped line that the cursor leaves may stay highlighted on its second row. The other way round, a wrapped line that the cursor enters, for example with `L` or `6j`, only gets the background on one row, and the line number can keep its old color. red only repaints the rows where the cursor was and is. The port repaints the whole line. Seen in both finished programs with `tools/compare-starts`. |
| `src/editor/rendering.rs:3265` | A theme whose cursor line has no background gets no highlighting of matching brackets. |
| `src/matchit.rs:161` | A pair of two equal characters, such as `["\|", "\|"]`, never gets a partner. |
| `src/undo.rs:515,675` | If two edits get joined after a jump back to an older branch, the check of a restored session rejects the undo tree. A macro would have to do it, and I found no way to get there. |
| `src/plugin/package.rs:424` | A plugin's `companion.command` may be a link to a program outside the package. The check follows the link and doesn't look where it leads. Whoever installs a package trusts its program anyway, so little is lost. |
| `src/grammar.rs:144` | A native grammar is a link to an approved file. Someone points the link to another file, which was never approved. With `trusted = true` in the settings, that counts as a first consent and the new file gets loaded, although red asks again when the content of the same file changes. |
| `src/grammar.rs:227` | Approvals are kept by path, and bytes that aren't UTF-8 are replaced first. Two grammars whose names differ only in such bytes share one approval, but the content still has to match. |
| `src/formatter.rs:35,161` | A file given as a bare name, such as `a`, has an empty folder, and the formatter can't start there. That happens with every `:w NAME` or `:saveas NAME` in the current folder: the file gets saved, but unformatted, with "failed to launch formatter". The next plain `:w` formats it. The port does the same. |
| `src/markdown_fence.rs:33` | The last line of a Markdown file loses a carriage return at its end when red looks for code blocks, even without a line feed after it. The port keeps it. |
| `src/textobjects.rs:712` | In a query of your own, a capture on the line after its pattern, such as `(block)` and then `@function.outer`, gets lost. Text objects then find nothing. |
| `src/explore/index.rs:448` | Code exploring overlooks a changed file whose name starts or ends with a space, because it trims the names that `git diff` prints. |
| `src/explore/mod.rs:786` | A name that you follow while exploring is remembered without its file. In another file with the same function at the same place, the same name counts as followed too. |
| `src/plugin/package.rs:1960` | A package from the catalog installs even if the end of its archive is missing or damaged, because unpacking stops at the first empty block. The checksum of the whole file is checked before, so it takes a wrong entry in the catalog. |
| `src/plugin/runtime.rs:3585` | A plugin that asks for the brightness of a color such as `#€€` ends the editor, because red cuts the text in the middle of a character. The same goes for `red.color.blend`. The port answers as for any other text that isn't a color. Not tested. |
| `src/plugin/runtime.rs:1774`, `lua/resources.rs:127` | `red.ui.close_window_bar("a", nil)` closes the whole bar, but red still counts it as the plugin's, because it looks at the number of arguments. Another plugin can't use the name `a` until this one is unloaded. |
| `src/plugin/runtime.rs:1416`, `lua/resources.rs:52` | A plugin that clears decorations or gutter signs without a name clears those called `default`, even if they belong to another plugin. With the name written out, red refuses. |
| `src/plugin/workspace/diff.rs:33` | A changed line whose text starts with `-` or `+` shows no changed words, because red takes `--a` for a file header. The same goes for a change next to `\ No newline at end of file`. |
| `src/plugin/workspace.rs:542` | In the Git status, select the second of two equal added lines and refresh. The selection jumps to the first. |
| `src/plugin/workspace.rs:840` | Below a hunk that's followed by folded metadata, a click selects the hidden line. |
| `src/plugin/workspace.rs:1942` | With a preview that can't get the focus next to the files, a click on the preview selects the file at the same height. |
| `src/ui/markdown.rs:953,824` | A carriage return at the very end of a file is missing in a diff. If a file holds one in the middle, a diff in a conversation can show a line twice, because red counts its lines in two ways. |
| `src/editor.rs:6150` | The last line of a file has no colors if the file doesn't end with a line feed, because red counts only finished lines there. A JSON file with just `0` shows it. |
| `src/textobjects.rs:290` | Swapping parameters can swap values of two unrelated tuples, as in `(1,);(2,);`, because a tuple doesn't count as a list of its own. |
| `src/textobjects.rs:698` | In a query of your own, a pattern without parentheses, such as `_ @call.outer`, is ignored without a message. |
| `src/ui/diagnostic_info.rs:285` | If the code of a problem, such as `E0308`, wraps to the next row of the popup, it gets the color of the message instead of its own. The port does the same. |
| `src/ui/completion.rs:159,852` | A character that accepts an item, such as `.`, counts for the whole list. If only `cow` names it, typing `c.` with `cat` selected inserts `cat.`. Confirmed with the recording `a_commit_character_of_another_item`. The port does the same. |
| `src/editor/completion_resolve.rs:283,302,360` | If a server can't send the details of a picked item, such as its imports, red writes a message about it. The action that inserts the item clears the message before it's drawn, so you never see why the import is missing. |
| `src/editor.rs:28775` | While the list of suggestions is open, a server changes a line elsewhere. If you type one more letter and accept an item, its import goes to the old place, and wrong text is left there: `LETst one` instead of `const one`. Without the letter, red says that the item is stale, and the port says so in both cases. Confirmed with a recording. |
| `src/editor.rs:29123` | An item inserts `cat` and replaces the letter behind it with `X`. If both start at the same place, red writes `Xatc` instead of `catX`. The port gets it right. Confirmed with a recording. |
| `src/editor.rs:29100` | Accepting a word that's already complete tells the server about a change that changes nothing. The port stays silent. |
| vimlet, repeated Insert | `2ob` below an indented line only indents the first new line. Neovim indents both. The recording `a_count_and_suggestions` shows it. The port does the same. |
| `src/editor.rs:12932` | A server reports problems for a file that isn't open. When you open it with `:e`, the messages show up without the signs next to the line numbers, until the next report. Neovim shows the signs at once, and so does the port. |
| `src/editor/diagnostics.rs:285` | If a server writes a range backwards, with the end before the start, an edit in front of it can compute a column below zero. A debug build panics there, and the installed red gets a huge number instead. Found by reading the code, not tried. The port moves both ends together. |
| `src/lsp/manager.rs:1504` | After a report that makes no sense, red says "Language server … stopped", but the server runs on. Red ignores what it says and repeats the message with every other bad report. The port stops the server. |
| `src/plugin/package.rs:357` | For a name that a plugin manifest sets twice inside braces, such as `a={b=0,b=1}`, the message points at the first one instead of the second. |
| `src/clipboard.rs:320` | "text kept in Red's register" appears twice for a detached copy of more than 1 MB. |
| `src/command.rs:135` | `e` finds the command `edit` as the initials of its one word, so a command that should need its full name doesn't. |
| `src/editor.rs:16023` | `:p`, `:ps`, `:cd` and `:L` do nothing, and show no message. The command list takes them for the initials of `plugins`, `plugin-status`, `config-diagnostics` and `LspStatus`, but only the full names run. |
| `src/editor.rs:16124` | `:wa!` ignores the `!`. |
| `src/editor.rs:20957` | The action `MoveLineToViewportBottom` does nothing for a line on the screen. It only acts on a cursor below the window, which never happens. red binds no key to it, but a user can. |
| `src/editor.rs:29954` | Restoring a session limits the cursor's column by a line's number of code points, but the column counts characters. After a line with accents gets shorter, the cursor can end up past its end. |
| Locks for shared files on macOS | Two programs that create the same lock at once can fail with "no such file". The port tries once more. |
| `src/editor.rs:7874`, `check_bounds` | If `scrolloff` is at least half the window's height, the view jumps up and down with every key, because the upper and the lower margin take turns. It takes a small window, such as a split with 6 rows and `scrolloff = 4`. Vim limits the margin to half the window. With `wrap = true` red does so too, but only in one of two places. |
| `src/editor.rs:5860`, `horizontal_scroll_settings` | The same happens sideways if `sidescrolloff` is about half the window's width. |
| `src/editor.rs:22613` | After `0` or `^` in a first line that's partly scrolled out, with a `scrolloff`, an empty row appears on top, until the view moves again. |
| `src/editor.rs:29217`, `ensure_cursor_visible` | After a far jump to the end of a long wrapped line, the first Ctrl-y moves the cursor but not the text. If the view has to move by more rows than the window has, red takes the row's number times the width as its start (`skipcol`). A tab or a wide character that didn't fit has moved the real start further left: 128, and red remembers 130. Ctrl-y then only goes from 130 to 128. Seen with `G`, `k`, `$`, Ctrl-y in a window of 7 rows with 26 columns of text. Tried on 2027-01-02 in Rust red 0.18.1 and in the finished twenty-first package, both alike. **Open difference:** in one recording the port already has 128 right after the jump (seed 8565 of `tools/compare-keys --more`, shortened to `C-n C-n i ( Tab Esc C-Down $`). The rows on the screen are the same. Why it takes another way only there isn't known. |
| `src/editor.rs:5546`, `layout_for_window` | In Markdown, the last line of the window can stay empty until the view moves. It happens if the window starts with a table row or picture that `skipcol` hides, for example with `wrap = false` after moving past a picture. red reads as many lines as the window has rows, and the hidden one counts too. The port does the same (`hidden_row_1` in `markdown_motions.jsonl`). |
| `src/editor/rendering.rs:1670` | If the last line is taller than the window and there's a `scrolloff`, `G` shows it from its start, and the next full paint moves the view up by the margin. In red 119a2d73e, a window of 4 rows then draws from one line earlier than it says it does, so the cursor sits on the wrong line until the view moves (a trial recording: `G`, Ctrl-w `s`, `gg`, Ctrl-w `j`). The port draws the cursor on its line. `tools/compare-keys` also finds it with seed 7424 (`--edit`). Seed 7402 (`--more`) looks the same, but its cause isn't followed in the code. |
| `src/editor.rs`, motions | A movement that goes nowhere, such as `3k` on the first line, takes away the cursor that red draws and shows the terminal's instead, until the next key. |
| `src/main.rs:319` | If red ends with a panic, the terminal keeps sending mouse and color reports, because the panic hook forgets those two. |
| `src/editor/save.rs:969` | A binding such as `["Save", { Quit = true }]` quits even if the save failed, and the changes are lost. It takes a binding of your own. `:wq` waits for the save. The port runs nothing after the failed save. |
| `src/editor.rs:27872` | `:wq` in a file that's formatted by its language server: if a program is still running in a terminal, red saves and then stays open without a word. After a plain `:q` it says what's running. Nothing is lost, and `:q!` quits. The port says it in both cases. |
| `src/editor.rs:17342` | Two backticks don't jump back to the last position, although two apostrophes do. red asks for a letter instead. |
| `src/editor.rs:19548` | A jump to a mark in a closed file that can't be opened any more puts the mark into the file on the screen. |
| `src/editor.rs:15469` | A digit of another script, such as `٣`, starts a count and then adds nothing to it. |
| `src/ui/keyboard_shortcuts.rs:161,344` | The search field of the shortcuts takes at most 4,096 bytes, but checks that before each character. A last accented one can go over by up to three bytes, which does no harm. The port does the same. |
| `src/workspace_paths.rs:139` | On macOS and Linux, a file named `a\b` appears as `a/b`, a file `b` in a folder `a` that doesn't exist. The port does the same. |
| `src/ui/file_picker.rs:417` | Ctrl-E in the file picker would also react to releasing the key and switch the hidden files off again. It can't happen today, because red never asks terminals to report releases (`src/keyboard.rs:105`). |
| `src/ui/picker.rs:1342,4175` | A plugin's picker action on a capital letter, such as `Shift-A` or `A`, never runs. The binding is compared in lowercase, the pressed key isn't. The port does the same. |
| `src/ui/picker.rs:1000` | If a plugin selects another row in its picker, the preview keeps the scroll position of the old row. All other ways to change the row reset it. |
| `src/ui/file_picker/search.rs:187`, `src/ui/file_picker.rs:500` | Typing `a::` in the file picker finds files with `a`, but marks matches for `a:`. The line number at the end is cut off twice in one place and once in the other. |
| `src/ui/statusline_layout.rs:190` | In the status line's layout, `x` on a field that isn't used jumps to the last field in that list and changes nothing. |
| `src/ui/confirmation.rs:633` | If a plugin's question has a choice with the key `k`, that key moves the selection up instead. |
| `src/utils.rs:22` | Without `HOME`, even an absolute path in the settings is refused. |
| `src/buffer.rs:884` | If another program replaces the file while red saves it, red writes to the old, now unreachable file and still says "written". The moment is very short. A test that replaced the file right after the port had opened it confirmed it there. The port now looks at the path again after writing, and keeps the text unsaved. |
| `src/buffer.rs`, saving over a file | red doesn't ask the system to write the text to the disk (`fsync`). If the whole computer crashes seconds after "written", the text can be gone, and `--resume` doesn't have it either, because it counted as saved. Only read, not tried. The port syncs, which takes half a millisecond on a Mac. |
| `src/editor.rs:27206` | `:q` closes a file that was deleted on disk without asking, if it has no changes. The text on the screen was the last copy. |
| `src/editor/save.rs:969` | The binding `["ForceSave", { Quit = true }]` on a new buffer without a name quits, although the save failed. Same cause as the binding with `Save` above, and also fixed in the port. |
| `src/editor.rs:23803` | Pasting a block of one row into an empty buffer adds a line. |
| `src/editor.rs:9345` | If a plugin's or language server's notification fails while red reverts a change in another file, that file stays on the screen. |
| `src/editor.rs:27922` | A crash session with fields that red doesn't know, for example from an older plugin, may lose them the next time it's saved. |
| `src/editor.rs:23296` | Insert before a block (`VjI`), paste two lines and press Escape: red repeats the paste on the rows that the block had before, although the paste moved them. `a` and `b` turn into `X`, `X`, `YYa`, `b`. Seen in the port, which has the same loop. |
| `src/editor.rs:18749`, `leave_insert` in the port | If you leave a file in Insert mode without Escape and come back, a Backspace over the start of a line and then Escape leave the cursor one column too far right. With `one` and `two`, `ji`, Backspace and Escape put it on the `e` (`x` gives `ontwo`), as in Neovim 0.12.2. With `NextWindow` and back in between, it's on the `t` (`x` gives `onewo`). In a file that you only entered that way, it's the same: with `above` and `other`, Neovim is on the `e` (column 4 from 0), and red one further. Tried with a key of your own for the other window. After such a change, vimlet's insertion doesn't go on. red's own way out of Insert mode only steps left if the cursor is behind the place where the insertion started, and here it's in the line above. Tried on 2026-12-31 in real windows with 881ac1915 and the port, both the same. The port stays like that. |
| `src/editor.rs:19287` | The action `ReplaceLineAt` counts what's seen as one character but cuts by code points, so an accented line keeps some of its end. red binds no key to it. |
| `src/editor.rs:28013` | While an agent's spinner turns, red saves the whole session again every five seconds, even without a change. The port only saves what changed (improvement 28). |
| `src/editor.rs`, file watching | If another program changes a file between the moment red reads it and the moment it notes the file's state, red doesn't notice. The moment is very short. |
| `src/editor.rs`, saved workspaces | A file with exactly one undo step, saved and closed with the workspace, comes back without its undo history. |
| `src/editor.rs:12858` | Recording a macro leaves out the Delete key, although red understands `<Delete>` when it plays one. Putting `<Delete>` into a register loses it too (`:23401`). |
| `src/buffer/history.rs:46` | In a read-only preview, a refused replacement can still end up in the undo history. The editor turns previews away before that, so I found no way to get there. |
| `src/lsp/client.rs:1813` | Quitting can hang if a language server stopped reading and 512 messages wait for it, because the limit of one second only starts after `shutdown` got into the queue. It belongs to the first of the five problems at the top, a stuck server that freezes the editor. The port's queues never wait. |
| `src/lsp/client.rs:1235,1378` | red still answers a server's question for its settings after the server refused to start. The port stops such a server. |
| `src/lsp/client.rs:272` | A toolchain called `beta-.` counts as an official one, so red would offer to install rust-analyzer for it. rustup never prints such a name. The port does the same. |
| `src/lsp/manager.rs:968` | If your settings start rust-analyzer with `rustup run --install stable rust-analyzer`, red takes `--install` for the name of the toolchain and can't ask Cargo for the project's folders. The port does the same. |
| `src/lsp/workspace_edit.rs:404` | A language server that renames a file with invalid UTF-8 and edits it in the same step works on a text with replacement characters. A direct edit of such a file is refused. The port does the same. |
| `src/lsp/workspace_edit.rs:347` | A language server that renames an open file twice in one step, from `a` to `b` to `c`, is refused, because `b` isn't on the disk yet. The port does the same, and a recording shows it. |
| `src/language_tools/discovery.rs:164` | If a language server's name has a colon, such as `a:b`, red doesn't offer to set it up when it's missing, because it takes only `a` as the name. Read in the code, not tested. The port does the same. |
| `src/language_tools/store.rs` | Red never deletes an installed language tool. Each upgrade keeps the old folder, and "Forget" only drops the choice. Servers with their npm packages can take hundreds of megabytes each, in `~/.config/red/language-tools` or `$XDG_DATA_HOME/red/language-tools`. The port does the same, as recorded. |
| `src/language_tools/profiles/selection.rs:271`, `src/rustup.rs:141` | Red says "Rustup installed rust-analyzer for …" after choosing a profile, even if the component was already there and red installed nothing. That happens if you install it yourself while red's question is open. Read in the code, not tested. The port does the same. |
| `src/language_tools/store.rs:568`, `src/language_tools/mod.rs:224` | Choosing a program with *Locate* shows only its path in the question, and red reads the file after you confirm. If something replaces the file while the question is open, red selects the new one. Offers for servers that red found itself carry the hash across the question. Read in the code. The port does the same. |
| `src/lsp/workspace_watch.rs:117`, notify's `fsevent.rs` | On a Mac, red tells a language server that a deleted file has changed, and that a changed file is new, if the file was created while red ran. macOS repeats old flags with each event, and notify turns them into several events whose last one wins. Even 25 seconds after the file was created. Most servers read the file again and notice. Confirmed with the release build and a stand-in server. The port looks at the disk and says what's true. |
| `src/editor/diagnostic_cache.rs:316,354` | The problems that red keeps for its next start can look current although they aren't. If you fix a file outside red that isn't open, and red then writes down the problems of its project for another reason, it stores the old problem with the hash of the fixed file. After the next start the problem shows until the server is ready. Suspected by Ada from the code. The port does the same. |
| `src/editor/diagnostic_cache.rs:183,351` | A server can have settings of its own for one project. If only those change, red still shows that server's old problems after a start, because it compares only the general settings. Suspected by Ada from the code. The port does the same. |
| `src/editor/diagnostic_cache.rs:371,491` | Two editors in one project overwrite each other's kept problems, because each writes the whole file. After a start, some can be missing or old until the server is ready. Suspected by Ada from the code. The port does the same. |
| `src/copilot.rs:146` | Copilot may see a file that's a link to a file that doesn't exist yet, even if the link leads out of the project or to an excluded name such as `.env`. Links to existing files are checked. So only text that you type into such a new file, before you save it, could reach Copilot. The port does the same, and a recording shows it for a link inside the project. |
| `src/editor.rs:23490` | Deleting whole lines at the end of a file counts what's seen as one character but cuts by code points. If the last line has no line break and holds an `é` made of two code points, triple-clicking it in Insert mode and deleting leaves the accent behind. The port does the same. Not tested. |
| `src/lsp/client.rs:870` | If a server puts off an agent's question about problems, for example because it's still loading, the agent only hears that when its time is up, after up to 20 seconds. red asks the server again by itself but doesn't pass that answer on. A recording shows it. The port does the same. |
| `src/editor/agent_lsp.rs:1140` | An agent hears "not received" about a file that one server has found to be fine, if another server with problems in it has crashed. After a file was closed and opened again, it can also hear "already reported" although the reports are gone. Recordings show both. The port does the same. |
| `src/editor/agent_lsp.rs:429,467` | A rename by an agent can go into the wrong place of a file with unsaved changes, if the file belongs to another server. red tells the server only about its own files, but takes its edits for every open file of the project. An example is a crate's name in an unsaved `Cargo.toml`. The agent sees the wrong place in the preview, and undo takes it back. Found by reading the code. The port does the same. |
| `src/editor/agent_lsp.rs:1250` | `lsp_prepare_rename` may crash red if the file is open under a path outside of the project, for example through a linked folder. Suspected from the code. The port answers with an error. |
| `src/editor/agent_lsp.rs:454` | A server hears twice of each file that you opened after the start, once an agent asks about any file. It then checks the same text again. The port does the same. |
| `src/editor.rs:26662` | Deleting the lines of a comment at the end of a file keeps the line break before it. `jdgc` on `x` and `//`, with an empty last line, leaves a blank line. The port does the same. |
| `src/ui/messages.rs:193,380` | If the question about an installation is open while you search the messages, Escape cancels the installation, although the footer says "clear". The port does the same. |
| `src/command_completion.rs:251` | Tab after `:s!` offers files, although `!` separates the parts of a substitution there. The port does the same. |
| `src/ui/prompt_buffer.rs:411` | Ctrl-J during a search inside a prompt adds a line break to the prompt instead of the search. The port does the same. |
| `src/ui/keyboard_shortcuts.rs:370` | In a small window, a click on the row where the hidden search field would be starts a search. At 80 by 10, click at column 4, row 4 and press `q`. The port does the same. |
| `src/ui/picker/themes.rs:269`, `src/ui/picker.rs:1239` | Typing in the theme picker sends a plugin message for each key, although no plugin asked for it. The port does the same. |
| `src/ui/picker.rs:3780` | The preview of a line that ends in the middle of a UTF-8 character drops the broken bytes without a word. Broken bytes anywhere else refuse the preview. The port does the same. |
| `src/ui/info.rs:41` | In a window three columns wide, the frame of the small info box doesn't fit. The port does the same. |
| `src/ui/keymap_hints.rs:104`, `src/ui/dialog.rs:126` | The box with the next keys registers its place on the screen twice, which does no harm. |
| `src/command_palette.rs:1598` | A binding that repeats a command, such as `2` times `Save`, isn't shown next to that command if the action is wrapped once more. Read in the code, not tested. |
| `src/ui/picker.rs:1671` | In a picker three cells wide, the icon gets drawn over the frame. The port does the same. |
| `src/editor/multi_cursor.rs:118` | With several cursors in one split, a change in another file on the screen can hide them, because red compares the wrong file's version. Read in the code, not tested. The port does the same. |
| `src/editor.rs:16335` | A binding with the action `Substitute` whose last line comes before the first replaces up to the end of the file, because the number of lines wraps around. `:s` checks its range first. The port does the same. |
| `src/editor.rs:30634` | The Git status for plugins calls a file with status `AD` a conflict. That status only means that a new file was staged and then deleted. Read in the code, not tested. The port does the same. |
| `src/editor/file_vim/apply.rs:189` | `q` and `@` get lost right after a `gc` or `gq` over a selection. After `vgcqax`, red is in Insert mode and has typed an `x`, where Neovim records a macro. Confirmed with `tools/compare-keys --keys "v g c q a x"`. The port records it. The same happens after `gJ` over a selection, and with 881ac1915 also some keys later (`V j g c Esc y l 4 0 w q`). After `gJ`, `yy` also moves the cursor to the start of the line, seen with `V g J y y`. And `gv` right after `gJ` does nothing, seen with `V g J g v` (seed 7242 of `--edit`). |
| `src/undo.rs:874`, `red/text/undo/revert.blood` | A step made with `cw`, `cc` or `s` can't be reverted, neither with `r` in red's edit history (`:AgentHistory`) nor by a plugin, even if nothing was edited after it. The message says "later edits changed the same text", which isn't true: the step's own insertion stands where its deletion was, and that counts as a conflict. `r`, `dw` and `i` can be reverted. Nothing is lost, and `u` works. Confirmed in both reds with `cwA`, `ccA` and `sA`. |
| `src/editor.rs:12675`, `red/editor/repeat/record.blood` | `.` also repeats an undo in Insert mode, if you have a key for it. After `iA`, Escape, `i`, undo, `B`, Escape, a `.` in another line takes back the last change, wherever it is, before it types `B`. `u` brings that back. Confirmed in both reds. |
| `red/editor/file_vim.blood` (`leave_file_insert`) | A key of your own that runs a command in Insert mode cancels the repeats of a count: `3iX`, that key and Escape gives one `X`, not three. This also happens if the command changes nothing, or if a revert has a conflict or belongs to another file. Tried on 2026-12-29 with the finished fourteenth package and 881ac1915, both the same. |
| `src/editor.rs` (`revert_transaction`) | If a plugin reverts its edit while you type right in front of the changed word, Rust red changes the wrong text and the next letter goes into the word. A plugin turns `file` into `A`, you type `A ` before it, and the revert and `z` give `fizle A`. The port gives `A zfile`. In the fifteenth package it was `A filez`, and there Escape after an undo or a revert while typing left the cursor one place too far right. Both are repaired on `edits-while-typing`. Test: `red/editor/edit/undo_in_insert_tests.blood`. |
| `src/editor/multi_cursor.rs:139` | If somebody else edits the file while you type with several cursors, such as an agent or another program, only one of them goes on. The others are gone, and what you type next is missing there. In `ab`, `ab`, type `1` with two cursors, save with a key of your own, let another program add a line above, and type `Y`. That gives `1Yab`, `1ab`: Rust red's cursor keeps its line number, so it types in the other cursor's line. `u` takes back everything. Repaired in the port on `selection-after-reload`: every cursor goes on at its text. Test: `red/editor/edit/outside_cases_tests.blood`. Tried on 2026-12-30 in 881ac1915 and in the port (`cursors_typing.py` in `.jobs/undo-trials`). |
| `src/editor/multi_cursor.rs:139` | After such an edit, Ctrl-U with several cursors can delete older text, too. In `ab`, `ab`, type `xy` at the end of both lines with two cursors, save with a key of your own, let another program add a line above, and press Ctrl-U: that gives an empty line and `abxy`. Without the added line, both lines are `ab` again. `u` brings everything back. Tried on 2026-12-30 in 881ac1915 and the finished fifteenth package, both the same (`cursors_ctrl_u.py` in `.jobs/undo-trials`). `main` still did it on 2026-12-31, after a reload or an agent's edit, and Ctrl-W does it, too. Repaired in the port on `selection-after-reload`, with the entry above. |
| `src/editor/multi_cursor.rs` | If a key of your own opens another file while you type with several cursors, the undo step in the old file stays open, and each letter in the new file is a step of its own. Nothing is lost, and `u` works in both files. The steps are from a trial on 2026-12-31 with 881ac1915 and the finished seventeenth package, both the same (`behind_command_line.py` in `.jobs/undo-trials`). The open step is from a test of the port. Repaired in the port on `edits-while-typing`. Test: `red/editor/edit/outside_edits_endings_tests.blood`. |
| `src/editor.rs`, inline help | With a key of your own for `InlineAssist` in Insert mode, the agent's result joins the undo step of the letters you just typed, and the step carries your name. `u` takes back both, and your letters only come back together with the result. In Normal mode, the result is a step of its own, in the agent's name. Type `abc`, press the key, ask for a change, and let the result arrive. Tried on 2026-12-30 with the stand-in agent in 881ac1915 and the finished fifteenth package, both the same (`inline_key.py` in `.jobs/undo-trials`). |
| `red/editor/file_vim.blood` (`leave_file_insert`) | The same edits cancel the repeats of a count: `3iX`, a line added above, `Y` and Escape give `XY` once, not three times. This belongs to the entry about `3iX` and a key of your own. Tried in the port on 2026-12-30. |
| `src/editor.rs`, marks of a selection | After `Vrf` or `V~`, the range `'<,'>` covers one line too many. `Vrf` and then `:'<,'>s/x*/Z/` change two lines, in Neovim one, and so with `V~`. Confirmed. The port changes one. It's the same after a replacement with a line break that keeps the length: with `one two`, `v$h`, Escape, `:s/(\w)(\w)$/a\r/` and then `:'<,'>s/^/#/`, Rust red changes two lines, the port and Neovim one. |
| `src/undo.rs:157`, marks of a selection | After deleting a selection and `u`, the end of the selection comes back one character too far, because undo puts the text in front of the mark. After `Vd` that's the start of the next line. So `2GVd`, `u`, `gvd` deletes two lines, and `:'<,'>` changes two, where Neovim takes one. The shortest keys: `v`, `x`, `u` on an empty line, then `:'<,'>s/\w//` takes a letter from the next line. A macro does it too: Ctrl-v, Escape, `qa:'<,'>s/^/x/`, Enter, `q`, `2cc`, Escape, `u`, `@a` also changes line 2. After `wved`, `u`, `gvd`, the space behind the word goes as well. It's the same if the selected line gets deleted later with `dd` and comes back. If the line above it does (`3GV`, Escape, `2Gdd`, `u`), the range starts one line too early. After `c`, `p`, `>` and `yp`, `u` leaves the range right. Confirmed with 881ac1915 and Neovim 0.12.2. **The port** did the same up to the fifteenth package. Since the seventeenth, it remembers both ends for every state that undo and redo reach, as Neovim does, because following Rust red would delete a line that nobody selected (decided by the first session, 2026-12-29). Way out in red: select again instead of `gv` or `:'<,'>`, and one `u` takes the change back. |
| `src/undo.rs:157`, text right above a selection | A new line directly above a selected one becomes part of the range: `3GV`, Escape, then `O`, `2Go` or `2Gyy3GP`. `:'<,'>` then changes the new line too, and in Neovim it doesn't. Text that comes in exactly at the start of a selection goes behind the mark `'<`. Confirmed with 881ac1915 and Neovim 0.12.2. The port does the same as red. It also brings such a range back with `u`, together with the older selection: after `ggyy2GVj`, Escape, `2GP`, `Gonew`, Escape, `V`, Escape, `u`, the port's range has the pasted line and the two selected ones. Neovim has the two, and in red `:'<,'>` changes nothing there. |
| `src/editor.rs`, `finish_semantic_change_event`, probably | After a macro that undoes something, `.` does nothing. In `one`, `qauqx@a.` leaves `one`, where Neovim deletes the `o` again. `xu.` without a macro works. Confirmed with 881ac1915 and Neovim 0.12.1, found by `tools/compare-keys` (seed 7476 with `--more`). Why the change gets lost isn't clear yet. The port repeats it, as Neovim does. |
| `src/editor.rs`, the question of `:s///c` | After the answer `a`, which replaces the rest, `.` starts Insert mode: `:s/e//c`, Enter, `a`, `.`. After `y`, `l`, `n` and `q` it doesn't. In Neovim, `.` doesn't start Insert mode after `a` either. Confirmed with 0.18.1 and Neovim 0.12.2. No text is lost, and Escape leads back. The port does the same. Found by `tools/compare-keys --more` (seed 8155): a macro that undoes something hides it in Rust red, see the row above. |
| `src/undo.rs:157`, marks of a selection | After `gq` over several lines, the range has a line too many: `Vjgq` makes one line of two, and then `gvd` or `:'<,'>` also takes the line below, which nobody selected. In Neovim it's only the joined line. Confirmed with 881ac1915 and Neovim 0.12.2. **The port** does the same, also in the fourteenth package. After `u` it's right since the seventeenth package. |
| `src/editor/file_vim`, the last line of a file | `dd` or `Vd` on the last line also takes the line break before it, so the file ends without one. In `one` and `two`, `Gdd` and `:w` leave `one` without a line break, Neovim leaves one. Confirmed with 881ac1915 and Neovim 0.12.2. The port does the same as red. |
| `src/editor/file_vim`, `V` in Visual mode | `V` after `v` doesn't take whole lines: `vlVd` deletes two characters, in Neovim the line. Confirmed with 881ac1915 and Neovim 0.12.2. The port does the same as red. |
| `src/editor.rs`, `join_line_range` | `:join` over an empty line leaves a space at the end, as after `:2,4j` with two empty lines. If the first line is empty, there's a space at the start. Neovim leaves none, and neither does red's own `J`. The port leaves none. |
| vimlet's `engine/put.rs`, join | `J` in Visual mode with only one line selected does nothing. Neovim joins at least two lines (`:help v_J`), and so does red's own `gJ`. The port does the same as red for both. |
| vimlet's `engine/put.rs`, join, and `src/undo.rs:157` | After `J`, marks inside the joined lines move to the start or the end of the joined line, because vimlet replaces all of it at once. So `gv` selects the whole line, even if only a few characters were selected, and `gvd` or `gv~` changes all of it. Shortest: `one two` and an indented `three four`, then `wvjJ`, Escape, `gvd`. red deletes the whole line, Neovim leaves `one hree four`. It's the same if the selection was made earlier and `J` comes from the line above, and after undo and redo. `` `a `` jumps to the end of the line. Confirmed with 881ac1915 and Neovim 0.12.2. **The port** did the same up to the fifteenth package, also after `gJ`. Since the seventeenth, both ends of a selection stay on their text, as in Neovim, because following Rust red would delete text that nobody selected (decided by the first session, 2026-12-29). Ordinary marks stay as in Rust red. |
| vimlet's `parser.rs`, Enter | In Normal mode, Enter isn't a motion. `d Enter`, `y Enter` and `c Enter` do nothing, where Neovim takes two lines. Confirmed with `tools/compare-keys --keys "j d Enter"`. The port does the same. Right after a `gc` over a selection it does work in red, because vimlet then still thinks that it's in Visual mode (see the entry about `q` and `@`). There the port does nothing. |
| `src/editor.rs`, windows | After `3gcw` in the middle of a wrapped line at the top of a split window, red's screen starts one line further up than red itself thinks. Seen once, with random keys (seed 130197 of `--more --colors`). The port has the line that's on the screen. |
| `src/editor/guide/requests.rs`, `guide_handover`, with `replace_mentions` | Flare's handover to the agent can mention a terminal that the user didn't name, and sending that draft lets the agent read it. What the model or an earlier question said is quoted without its `@`, but only one: `@@shell` becomes `@shell`. The user sees the draft before sending it. Confirmed with the two functions of 881ac1915 on their own, not in a whole session. Repaired in red with #643 (56f619ef7, 2026-12-26), which is newer than the pin. The port has that repair on `flare-terminals`, with red's test. |
| `src/editor/agent_pane_host.rs:181`, `src/editor.rs:10376` | A message to the agent with `@shell` in it is refused because the queue is full. The mention stays, and the next message that goes out shares that terminal. A message that waits in the queue has the same effect on the one before it. Read in the code. #643 (56f619ef7, 2026-12-26) repairs the full queue in red, but not the waiting message. The port still does both (`red/editor/agent/requests.blood`, `.AgentSubmit`). |
| `src/editor/terminal_windows.rs:316,331` | Two terminals get the names `@Make` and `@make`, because new names are compared exactly. Looking one up ignores upper and lower case, so both mean the older one, also when the agent gets to read it. A name that ends in `-` can't be mentioned at all. Read in the code. The port does the same. |
| `src/editor/guide/undo.rs`, `note_step`, and `commands.rs:156` | After a request to Flare that changed nothing, `u` still takes back the one before it. But red then notes the present windows as what that one left behind, so `u` also takes back what the user did to the windows in between. Read in the code. The port does the same. |
| `src/editor/terminal_windows.rs`, `open_terminal_at` (its error branch) | A terminal can't start, for example because `terminal.shell` is wrong. Closing its split evens out the sizes of the other windows and ends the zoom, so the layout isn't what it was. If a panel had the focus, the file window under it can be another one afterwards. When Flare's step opened it through `terminal.toggle`, that could count as having worked, and the next step would work on the other file. Read in the code, by GPT-Ada. The port does the same. |
| `src/editor/shared_terminals.rs:653` | An agent's command in the user's terminal asks something after the user has already taken the terminal back. red then says "@shell needs you · Ctrl-w Enter in it takes it back", but it's already theirs, and Ctrl-w Enter would now stop the agent from reading it. Seen in the recordings of `record-shared-terminals`. The port does the same. |
| `src/editor/terminal_windows.rs:528,535`, `src/editor.rs:20508` | Typing into a terminal while the agent has control should say "The agent has control · Ctrl-w Enter takes it". The user never sees it: the same key also redraws the screen as an action, and every action deletes the message first. The same goes for "Nothing runs here" and "The agent has your shell". red's own test looks at the message before that action runs. Found when the port ran the action too. Read in Rust's code, not tried there. The port does the same. A fix would be to let `Refresh` keep the message. |
| `src/editor.rs`, `<` and `>` | The column that the cursor returns to stays the old one. After `$` and `v<`, red draws the cursor at the end of the line, although the status line says column 1. The next `j` goes to that column too. The port does the same. Seen with `tools/compare-keys --keys "$ v < j"`. |
| `src/editor.rs`, vimlet's host | If red refuses a command during Insert mode, vimlet goes back to Normal mode while red stays in Insert, with the undo step still open. |
| `src/plugin/tree.rs:453` | In a plugin's tree, a folder with files and a notice, such as "Cannot read", draws two rows as the last branch (`└`). Read in the code. The port does the same. |
| `src/plugin/tree.rs:65,615` | A file without a name in a plugin's tree counts as a row but isn't drawn. The bundled file tree always sends names. Read in the code. The port does the same. |
| `src/plugin/tree.rs:588` | The file tree has no title when red's folder is `/`. Read in the code. The port does the same. |
| `src/plugin/decoration.rs:104` | If two plugins put the same decoration on a line, and one of them removes its own, the other one's can change its place. Read in the code. The port does the same. |
| `src/plugin/overlay.rs:246` | A plugin's overlay that's one column wide still draws a spinner of two columns. Read in the code. The port does the same. |
| `src/plugin/window_bar.rs:332,351` | In a window that's too narrow for a wide character, the bar above it skips that character and shows the text after it. Read in the code. The port does the same. |
| `src/plugin/workspace.rs:1889` | In the Git status with two columns, a click on the preview without a document can select a file in the same screen row. A click below a diff can select its hidden last line. Read in the code. The port does the same. |
| `src/plugin/companion.rs`, `process.rs` | If a plugin gets reloaded while its program is still sending, the new version can receive the old one's last output. Read in the code. The port drops that output, because it belongs to improvement 3. |
| `src/plugin/companion.rs:225` | What a plugin's companion says without being asked, red takes as the answer to the next call. A companion that closed its output fails the next call instead of starting again. Recorded in `red/plugin/fixtures/companions.jsonl`. The port starts it again in both cases. |
| `src/plugin/companion.rs:225`, `src/editor.rs` (`rpc_host_request`, `publish_plugin_issue`) | Nothing limits what a broken plugin can pile up: a companion's progress reports, documents without a name, stored values (the whole settings file is written for each) and messages, where one plugin can push out all others. Read in the code and tried with the port. The port has a limit for each. |
| `src/plugin/filesystem.rs` | Between the check of a path and the change itself, another program could swap a folder for a link that leads out of the project. Read in the code, and only something hostile would do it. The port keeps the same order of checks. |
| `src/plugin/runtime.rs` (reload) | When a plugin's reload fails, red goes back to the old version. What the old version's `state_export` changed in its own memory stays changed. Read in the code. The port does the same. |
| `src/plugin/runtime.rs:1085` | A timer that a plugin starts while it exports its state for a reload still fires afterwards, although nobody owns it any more. Reported by a worker, read in the code. The port does the same. |
| `src/plugin/runtime.rs` (`CloseWindowBar`) | A plugin that clears a bar without naming a window closes the whole bar, but still counts as its owner. Read in the code. The port does the same. |
| `src/ui/text_link.rs:201` | `a:0:1` in a text becomes a link to line 1 of a file called `a:0`. A position on line 0 should be no link at all. |
| `src/plugin/filesystem.rs:579` | Creating files from a pattern may make a few more than the limit of 256, because names without braces aren't counted: `{{0..255},x}` gives 257. |
| `src/plugin/process.rs:327` | Unloading a plugin stops its programs, but the last event of one can still reach the plugin that's loaded next under that name. The port drops it, which improvement 3 calls for. |
| `src/plugin/timer_stats.rs` | `:dt` always lists no timers, because nothing calls the functions that count them. Only a tool for debugging. |
| `src/plugin/runtime.rs:3656` | A plugin that stops watching a folder with the number `-1.0` stops number 1 instead, while `-1` means number -1. A decimal number below zero counts as missing. The port does the same. |
| `src/plugin/lua/source.rs:62` | A plugin named as just `init.lua`, without a folder, can't load the modules next to it, because the empty folder name counts as "not there". `./init.lua` works. The port does the same. |
| `src/ui/text_link.rs:58` | In Markdown, a link to `Mailto:` with a capital M counts as a file. The port does the same. |
| `src/ui/markdown.rs:1122,1186` | In a pane one column wide, a control character right before a wide one, such as `界`, gets lost. The port does the same. |
| `src/ui/markdown.rs:1447` | A table with only a header, such as `|a` followed by `|-`, isn't shown at all in a pane five columns wide. Reported by a worker, read in the code. The port does the same. |
| `src/editor/markdown_images.rs:2496` | With Sixel, see-through parts of a picture show the color stored under them, so a transparent red pixel becomes red. Reported by a worker, read in the code. The port does the same. |
| `src/editor/markdown_images.rs:1193` | When red asks a terminal for the size of its cells, it stops at the first size it gets, also if that answers another question. A valid answer after it is ignored, and red falls back to the size from the system. Reported by a worker, read in the code. The port does the same. |
| `src/editor/markdown_images.rs:562` | Suspected. If a file with `![](a.png)` gets saved under a name in another folder, red keeps looking for the picture in the old folder until the text changes, because it only checks the revision. |
| `zune-jpeg` 0.5.15 in `Cargo.lock` | JPEG pictures get slightly wrong colors, by up to 4 of 255. Version 0.5.17 fixes it. The port has the right ones. |
| `src/editor/markdown_images.rs:1139` | The answer `i=31;OK` counts as a terminal with Kitty's pictures even without the frame of an escape sequence around it. |
| `src/editor/markdown_images.rs:1953` | Drawn with block characters, a see-through part of a picture shows the color stored under it, as with Sixel. |
| `src/editor/markdown_images.rs:686,2834` | Two splits that show the same line with a picture share one number for it, so only one of the two is kept as drawn. Suspected, reported by Ada. |
| `src/editor/markdown_conceal.rs:1236`, `src/editor/markdown_tables.rs:238` | With several cursors, red shows the source of every line except the last one if the file doesn't end with a line break. Shortest test: the text `*a* *a*`, then Ctrl-N twice. |
| `src/editor/markdown_conceal.rs:751` | `<i>text</em>` counts as a matching pair, because both tags mean italics. |
| `src/editor/markdown_conceal.rs:1147` | The label of `> [!IMPORTANT]` isn't cut at the edge of a narrow split and can cover the next one. Reported by a worker, not tried. |
| `src/editor.rs:6999`, `src/editor/display_layout.rs:943` | Suspected. In a pane two columns wide, scrolling down over the source of `![](x)` can take column 2 of the source for the second row of the picture. |
| `src/ui/markdown.rs:259` | In a pane one column wide, the bar in front of a quote (`>---`) is wider than the pane. Reported by a worker, read in the code. The port does the same. |
| `src/plugin/workspace.rs:3050` | Showing a diff in a column too narrow for a wide character such as `界` treats the rest of the line as visible, although nothing is drawn. No effect was found. Reported by a worker, read in the code. The port does the same. |
| `src/plugin/registry.rs:1716`, `src/editor/rpc_commands.rs:86` | A plugin in another language can answer a command and ask for an edit right after it. If red sees the answer first, it no longer knows which document the command belonged to, so the check that the edit goes to the same document is skipped. Suspected by a worker, not tested. |
| `src/plugin/panel.rs:3508` | If plugins create their panels in another order than before, their saved stacking gets mixed up: `A, B, C` comes back as `A, C, B`. The port does the same. |
| `src/plugin/panel.rs:3565,2597` | When red restores a conversation whose cursor is below the first visible row, its first focus can move the cursor there. The port does the same. |
| `src/plugin/panel.rs:1213,1262` | A picker replaces the code colors of the conversation behind it. After closing it, code there has wrong or no colors until the next change. The port keeps them. |
| `src/plugin/panel.rs:2318` | While an answer streams in, a real `▌` at its end can't be selected or copied. The port does the same. |
| `src/plugin/panel.rs:1946` | In a picker, an empty message from an agent with the ID `session-browser:group:` leaves a search range past the end. Nothing in red makes one. The port does the same. |
| `src/plugin/panel.rs:6345,6423,7681` | In panels one column wide or one row high, a search prefix, the line under the title or the text of the prompt is drawn into the neighboring window. The port only does the first. |
| `src/plugin/panel.rs:2853,4800` | In a conversation, `tb` and then `;` on `abb` doesn't move, because the search finds the `b` that it stands in front of. Vim goes on to the next one. The port does the same as red. |
| `src/plugin/panel.rs:2913` | In a conversation, `w` on `a` with `b c` on the next line skips the `b`, because line ends don't separate words there. The port does the same. |
| `src/plugin/panel.rs:5547` | The search in a panel with rows can have its own prefix. With one that's wider than a cell, such as `>>`, the cursor stands too far left. The port does the same. |
| `src/plugin/panel.rs:5713` | A click into the session picker's search counts cells as characters. After a wide character such as `界` the cursor lands too far right. The port does the same. |
| `src/plugin/panel.rs:5007,5587,5776,5877` | In a conversation with a row of shortcuts, a session picker or a preview, clicks, drags and the cursor count rows in another way than drawing, so they land on a different row. The port uses what's drawn (improvement 24), and so does the recorder's copy of red. |
| `src/plugin/panel.rs:5948` | After dragging a selection at the end of a conversation, the view still follows new messages and moves the text away. The port stays where you dragged, and so does the recorder's copy of red. |
| `src/plugin/registry.rs:875` | A plugin that loads at the start and needs one that loads on demand is stopped with "dependency cycle prevents activation", although there's no cycle. Read in the code. The port does the same. |
| `src/plugin/author/cli.rs:316` | In the results of `red plugin check`, the path of a file can keep the tab from the start of a traceback line. Reported by a worker, read in the code. The port does the same. |
| `src/plugin/rpc.rs:892` | A JSON-RPC plugin may call a method whose name is only spaces, while red refuses to send one itself (line 487). The port does the same. |
| `src/editor.rs:9837`, `src/plugin/registry.rs:1716`, `src/plugin/rpc_commands.rs:86` | A JSON-RPC plugin starts a command in file A, and you switch to file B, which has the same revision number. If the plugin's edit without a target and the command's result arrive together, B can get the edit. Read in the code, not tried. The port keeps the order. |
| `src/file_io.rs:191` | On macOS, `openat` can answer "No such file" if somebody else creates the same file at that moment. red opens the locks of session folders that way, without a second attempt, so a red that shares such a folder could fail to start its snapshots. It's unlikely, because every editor has a folder of its own. In a C program with two threads it happened in 97% of the rounds. The port tries again. |

### red: pasting through the terminal mixes line endings in a Windows file

- **Where:** `Action::InsertPastedText` in `src/editor.rs`. The text gets plain line breaks (`normalize_newlines`), and nothing turns them into the file's own.
- **What happens:** in a file with `\r\n`, press `o` and paste two lines with the terminal's own paste. The new lines end with `\n`.
- **Status:** read in the code of 9ca8e4c1d, not tried there. Port plugins saw it in the port, which does the same.

### vimlet 0.2.1: `o` mixes line endings in a Windows file

- **Where:** `o!` on the first line of `x\r\ny`. The text becomes `x\n!\r\ny`, so the first line loses its `\r`.
- **Status:** seen in vimlet while recording, not checked in red. Neovim doesn't have the problem, because it takes the `\r` out of such a file while it's open.
- **The port** keeps it.

### vimlet 0.2.1: words end at a form feed

- **Where:** `kind` in `src/motion.rs`. It counts VT, FF and NEL as spaces, and Neovim as punctuation, so `w` and `e` stop at different places.
- **Status:** confirmed in vimlet, compared with Neovim. Such characters are rare.
- **The port** keeps it.

### vimlet 0.2.1: `d2i(` does nothing when two pairs touch

- **Where:** `delimited_object` in vimlet's `src/motion/objects.rs:109`. To find the outer pair it goes on searching from the character before the inner one. If that's a `)`, it skips it, as it does when the cursor is on a `)`, and finds the wrong `(`.
- **What happens:** with `((a)(b))` and the cursor on the `b`, `d2i(` and `d2a(` do nothing. Neovim deletes the contents of the outer pair, or all of it. The same goes for `[`, `{` and `<`.
- **Shortest test:** the text above. With a space between the pairs it works.
- **Status:** confirmed in vimlet, compared with Neovim.
- **The port** had it until branch `catch-up`, which follows vimlet 0.2.2. Found by Astra in the job `vimlet-objects`.

### red 0.17.0: a last line without a line break has no syntax colors

- **Where:** `viewport_highlight_spans` in `src/editor.rs:6134`. It takes the number of lines from `Buffer::len`, which counts line breaks, so the last line is missing if nothing ends it.
- **What happens:** the last line is drawn as plain text. A file with a single line and no line break gets no colors at all.
- **Shortest test:** a Rust file with `fn one() {}`, a line break and `fn two() {}`. Only the first line has colors.
- **Status:** confirmed with a recording of Rust red.
- **The port** keeps it. Found by Ada in the review `syntax-colors-review`.

### red 0.17.0: pasting into a very large file can change the contents of a string

- **Where:** `src/editor.rs:18109` and `line_is_ignored` in `src/syntax_indent.rs:109`. When red indents pasted lines, it leaves the inside of a multiline string alone. In a file over 2 MiB, or when a language's query fails, it can't tell where strings are, and treats their lines like code.
- **What happens:** the lines of a pasted raw string can lose indentation that belongs to the string.
- **Shortest test:** copy a function's lines with a raw string in them, and paste them at the start of a Rust file over 2 MiB.
- **Status:** suspected, read in the code. The recorder can't play files of that size.
- **Fix:** paste the text unchanged when red can't tell.
- **The port** keeps it. Found by Ada in the review `syntax-colors-review`.

### vimlet 0.2.1: pasting a line at the end of a file can lose its last character

- **Where:** `paste` in vimlet's `src/engine/put.rs:113`, and the same in `src/engine/edits.rs:222`. When the file doesn't end with a line break, both put one before the text and remove the last character, expecting it to be the line break. They don't check.
- **What happens:** if the copied line has no line break of its own, a real character disappears. red's `YankCurrentLine` and `YankCurrentLines` copy the last line of such a file without one. `yy` and `dd` aren't affected, because vimlet adds it there.
- **Shortest test:** in red, with the text `one\ntwo`, `j`, the action `YankCurrentLine` (from a key you mapped to it), then `p`. The new line says `tw`. Neovim pastes `two`.
- **Status:** confirmed in vimlet and in red 0.17.0. The copied line itself stays as it was.
- **The port** fixes it (improvement 31). Found by Astra in the jobs `vimlet-edits-resolve` and `vimlet-put-visual`.

### vimlet 0.2.1: the cursor is in column 0 after pasting an indented line

- **Where:** `paste` in vimlet's `src/engine/put.rs:113`. The cursor goes to the start of the first pasted line.
- **What should happen:** in Vim it goes to the first letter.
- **Shortest test:** the text `  one\ntwo` and `yyp`. The cursor is at 6 in vimlet and at 8 in Neovim. `ddp` and `P` do the same.
- **Status:** confirmed in vimlet, compared with Neovim. red corrects the cursor itself, except when it also indents the pasted lines: `P` with an unindented line in a Rust function leaves the cursor in column 0.
- **The port** had it until branch `catch-up`, which follows vimlet 0.2.2. Found while recording pastes for improvement 31.

### vimlet 0.2.1: `<C-v>P` at the end of a line pastes lines above instead of below

- **Where:** pasting over a selection by columns, in vimlet's `src/engine/edits.rs:222`.
- **What should happen:** when the selection contains the last character of a line and the register holds whole lines, Neovim pastes them below, also for `P`.
- **Shortest test:** the text `one\ntwo\n` and `yyj$<C-v>P`. vimlet gives `one\none\ntw`, Neovim `one\ntw\none`.
- **Status:** confirmed in vimlet, compared with Neovim. Not tried in red.
- **The port** had it until branch `catch-up`, which follows vimlet 0.2.2. Found while recording pastes for improvement 31.

### vimlet 0.2.1: `~` can leave the cursor in the wrong place

- **Where:** `edit_operator` in vimlet's `src/engine/edits.rs:275`. The cursor goes to where the old character ended, also when the new one is longer.
- **What happens:** `~` on `ŉ` gives `ʼN` with the cursor on the `N`, not after it. On `İ` it asks for a place in the middle of a character. red corrects that, so nothing crashes.
- **Status:** confirmed in vimlet and in red. Only a few rare letters change their length.
- **The port** had it until branch `catch-up`, which follows vimlet 0.2.2. Found by Astra in the job `vimlet-edits-operator`.

### red: eight small ones in plugins, read in the code

- **`src/plugin/registry.rs:1630`:** the first use of a lazy command named `A B` splits the name at the space. Once the plugin is active, only the whole name matches. The port does the same.
- **`src/plugin/registry.rs:2533` to `:2545`:** reload an active JSON-RPC plugin, and again with a missing dependency before the first new program has answered. The first program can still become active, and the error of the second reload disappears. The port does the same.
- **`src/plugin/author/templates.rs:53` and `:95`:** `red plugin new a` can replace an empty folder `a` that another program creates at the same moment. The port refuses.
- `before_exit_all` in `src/plugin/runtime.rs:4327`: if one plugin raises an error there, the plugins after it never hear that red quits. Ported as it is.
- `src/editor/rendering.rs:3189`: in split windows, what plugins draw at the end of a line is measured with the tab width of the active buffer, also in windows with another file. Ported as it is.
- `sync_compact_pane_views` in `src/editor.rs:5212`: in a narrow terminal, closing a panel that isn't on the screen tells its plugin that the panel is `visible`. Ported as it is.
- `src/editor.rs:14664`: in a plugin's workspace, `Ctrl-A` acts like a plain `a`, and so do most other keys with Ctrl. Ported as it is.
- `src/editor.rs:14988`: after `2j` in a panel with rows, the count stays, so the next key can use it again. Ported as it is.
- **Status:** suspected. The workers noticed them while porting, and no test shows them yet.

### red 0.17.0: after a resize, plugins hear of the cursor too late

- **Where:** `process_editor_event` in `src/editor.rs:11949` holds events back while it handles the new size, and nothing sends them afterwards.
- **What happens:** the next motion reports the position from before the resize as its start. Until then a plugin can draw from old data. After a resize and a search, the indent guides mark the wrong block until you move the cursor.
- **Status:** confirmed by a recording (`indent_guides_javascript_js_without_completion`, step 63). Harmless.
- **The port** does the same.

### red 0.17.0: an agent's file tools disagree about which files are off limits

- **Ignored files outside a repository:** the walk behind `list_files` and `search_files` only counts `.gitignore` below a `.git`, as Git does. `read_file` counts it everywhere (`agent_context_path_is_ignored`, `src/workspace_access.rs`). So an agent finds a file in the list and then hears that it's "ignored by the workspace".
- **Folders with a secret name:** for an inline request, everything in a folder such as `secrets/` is off limits. The agent pane only looks at the file's own name, so `list_files` and `search_files` show `secrets/value.c` with its text, without `allow_sensitive_paths`.
- **Status:** confirmed by `red/agent/fixtures/projects.jsonl`. The port does the same.

### red 881ac1915: `A` in a comment's window does nothing

- **Where:** `handle_event` in `src/ui/hover_info.rs:420`. It only takes a comment's keys without a modifier, but a capital letter arrives with Shift.
- **What happens:** ask for something with Space `i`, close the answer with Escape, open its comment with Space `v`, and press `A` for "ask Agent". Nothing happens. The other keys are small letters, and they work.
- **By another way:** `F1` lists what the comment can do, and Enter on "ask Agent" works.
- **Status:** confirmed in both finished programs with a stand-in for Codex. The port does the same for now.
- **Fix:** also accept Shift for a capital letter.

### red: a focused popup jumps away from the text when the terminal changes size

- **Where:** `anchored_view` in `src/editor/surfaces.rs:36`. It asks `render_cursor_position` for the text's cursor, which answers nothing while a dialog has the focus. Then it takes the place inside the window for a place on the screen.
- **What happens:** split the window, press `K` twice in the right one, and make the terminal larger or smaller. The popup moves to the left window. A popup without the focus stays where it belongs.
- **Status:** confirmed with the recording `random_lookups_45`. The port does the same for now.
- **Fix:** let `anchored_view` find the text's cursor whether or not a dialog has the focus.

### red 881ac1915: a command that a Codex rule forbids becomes a question when a later check fails

- **Where:** `RuleChecker::try_check` in `src/codex/terminal.rs`. It asks Codex about each command of a line. An error, such as a check that takes more than ten seconds, leaves the loop with `?` and drops what was found before.
- **What happens:** for `curl x && cargo test`, with a rule that forbids `curl` and a check of `cargo test` that fails, red says "Red could not check it against your Codex rules" and asks. Without the failure it refuses. If you say yes, the forbidden command runs. Where Codex is set to never ask, red still refuses.
- **Fix:** a forbidden command decides the line at once. A failed check counts as "unknown" for that command only, and the others still get checked.
- **Status:** found by Ada and Port terminals, confirmed in Rust red by the session that gives Port terminals its work. Never released.
- **Fixed in red** with 73ff1788a (#631), which also gives the whole line no more than 30 seconds.
- **The port** has the fix and its tests (`red/terminal/approval/rules.blood`), though the pin is older.

### red 881ac1915: a program can make red believe that a command has ended

- **Where:** the marks of shell integration in `src/embedded_terminal/session.rs`. A mark `OSC 133;D` only counts once the shell is in front again and starts a line with a mark `A`. But the exit code of an earlier `D`, which the command itself may have printed, is kept until then.
- **What happens:** a command prints `OSC 133;D;99`, and then the shell asks something with `read`, which also prints an `A`. Red reports the command as ended with code 99, while it may still wait for an answer. Only a program that prints such marks itself does this, so it takes a hostile or a very odd one.
- **Status:** confirmed by Ada with a small test of red's parser. Not tried in a running red.
- **The port** does the same.

### Terminals in red 881ac1915: kept and frozen output loses the gaps that tabs leave

- **Where:** `TerminalSession::transcript` in `src/embedded_terminal/session.rs:1352`, with `sgr::parse`, which drops every escape sequence except colors.
- **What happens:** where a program moved the cursor over empty cells, with a tab or `ESC[5C`, the live window shows the gap, and the kept output doesn't. On macOS, `ls` uses tabs, so `:terminal ls /usr` shows `sbinshare`. The same goes for output frozen with `Ctrl-w [`, and for text copied from it.
- **Shortest test:** `:terminal printf 'sbin\tshare\n'` shows `sbinshare`.
- **Status:** confirmed by running Rust red and the port next to each other. The cause is only read: Ghostty probably writes such a gap as a movement of the cursor. No issue filed.
- **The port** does the same.

### Terminals in red 881ac1915: small slips in windows and in Follow

Read in `src/editor/terminal_windows.rs` and `src/editor/agent_watch.rs` by the workers who translated them. None can lose work.

- **AltGr with a key bound directly to the toggle:** the character is taken as the shortcut instead of going to the program.
- **Two mouse buttons at once in a terminal:** when the second press comes before the first release, the selection and its owner stay behind.
- **Closing the last window of a terminal** doesn't forget which window to return to.
- **Moving the pointer never reaches a program,** even one that asks for it (`?1003h`): `src/editor.rs:12107` drops every movement unless a dialog is open. So one only arrives under a popup that leaves the terminal the keyboard. The code behind it that would pass it on (14683) shows that this wasn't the plan. Red's recorded session `drags_for_the_program` confirms it.
- **The agent's commands:** when the full output replaces the streamed one, the received bytes count twice.
- **More than eight commands:** Follow keeps eight. If red runs all of them for the agent, there can be more. Dropping the oldest can also hit a command that still runs with its window open, or leave Follow pointing at a command that's gone.
- **Status:** suspected, not tried in Rust red.
- **The port** does the same.

### `red --resume` says nothing about a session whose snapshots are both damaged

- **Where:** red, `src/session.rs`, the choice of the session for `--resume`: an error while reading one is only kept as the last error, and that's shown only if no session can be opened.
- **What happens:** if a crashed session has neither a readable `latest.json` nor a readable `previous.json`, `--resume` opens another one, even one without unsaved text, and nothing says that the crashed one is there. If no session can be opened, the error can be about another folder.
- **How sure:** the port did the same, and a test in `red/startup_resume_tests.blood` showed it. In Rust red it's only read.
- **In the port:** repaired in `resume-goes-on`. It opens the same session as before and names the damaged folder.

### red 881ac1915: a slow moment can leave a Mermaid diagram as source text

- **Where:** the 200 ms on the clock in `src/mermaid.rs:35`. They hold for each drawing, also while the computer is busy with something else.
- **Seen:** one of 400 flowcharts with subgraphs got another answer in one of about 60 runs on 2026-12-31, and a state diagram was refused once with "drawing takes too long", and not in 40 runs after that.
- **Cause: likely the clock, but not proven.** merman itself gives the same answer each time.
- **The port** counts steps instead of time, so a diagram is drawn or refused the same way on every computer.

## Codex

### "collab spawn failed" in Codex's error output, seen once and not explained

- **What:** `ERROR codex_core::tools::router: error=collab spawn failed: no thread with id: …`, in the error output of `codex app-server`. red copied it into its log when it quit. Seen once, in the live try of 2026-12-27 with the port and the real Codex (native, medium effort).
- **Right before:** Codex had started `sh wait.sh` in red's terminal, and its reply had ended about three seconds earlier. At about the same second, a shell was opened by hand in the terminal of the finished `sh count.sh`, with Ctrl-w Enter. Whether the two belong together is open.
- **Effect:** none seen. The command ran on, the shell worked, and so did the next message in a new red.
- **Not looked at:** Codex's own files, because the try didn't allow that. Not tried with Rust red.

## Rust libraries

### unicode-width 0.2.1: two variation selectors keep Arabic lam and alef apart

- **Where:** `src/tables.rs:93`, `set_emoji_presentation`, and the same mistake in `set_text_presentation` (121) and `set_vs1_2` (145). Rust reads `a | b & !c` as `a | (b & !c)`, so an earlier selector isn't cleared.
- **What happens:** lam, U+FE01, U+FE0E, alef has a width of 2. It should be 1, as with one selector or none.
- **Shortest test:** `"\u{644}\u{FE01}\u{FE0E}\u{627}".width()`. The two selectors the other way round give 2 as well.
- **Status:** confirmed in 0.2.1 and 0.2.2. Fixed in 0.2.3, which red has used since 1c0e87252 (#585).
- **The port** has the fix since it moved to 0.2.3's tables. Found by Ada and Astra in the job `unicode-width`.

### fuzzy-matcher 0.3.7: a score can depend on the rows before it

- **Where:** `src/skim.rs:690`, `build_score_matrix`. A matcher reuses its cells, and a matching cell keeps the `bonus` of an earlier row.
- **What happens:** in red's pickers, a row can score slightly differently depending on the rows above it. It takes a doubled letter in the pattern and the row. In random texts made for this, 94 of 40,000 scores changed. In ordinary ones, none did.
- **Shortest test:** `/_fO_fOf` with the pattern `ffo` scores 60 with a new matcher, and 61 after some other rows. Run `tools/recorder/record-crates`, then `.rust/crates/release/crates skim-history`.
- **Status:** confirmed. 0.3.7 is the newest version.
- **The port** keeps it, so that rows stay in the same order.

### textwrap 0.16.1: a hyphen at the end hides the last place to break

- **Where:** `src/word_separators.rs`, `find_words_unicode_break_properties`. It removes breaks after a hyphen, and then always drops the last one left, which should be the end of the text. If the text ends in a hyphen, that one is already gone.
- **What happens:** the last space isn't seen as a place to break. In red, `gq` on a paragraph that ends in a hyphen can leave its last line too long. Other wrapped texts break inside the word instead.
- **Shortest test:** `foo bar-` with a width of 4 and `break_words(false)` stays on one line. Run `tools/recorder/record-crates wrap`, then `.rust/crates/release/crates wrap-final-hyphen`.
- **Status:** confirmed. Found by Astra in the job `wrap`.
- **The port** keeps it.

### tree-sitter 0.25.10 for Rust: `#any-eq?` accepts matches it should drop

- **Where:** `lib.rs`, `satisfies_text_predicates`. The loops for `EqString` and `MatchString` end in `true`, also when no node fitted.
- **What happens:** `#any-eq?`, `#any-not-eq?`, `#any-match?` and `#any-not-match?` with a text or a pattern filter nothing. red's own queries don't use them, but a language pack could.
- **Shortest test:** `((arguments (_)* @a) @b (#any-eq? @a "missing"))` on `pkg/langpack/fixtures/texts/sample.rs` gives 14 matches instead of none. It's in `queries.jsonl` there.
- **Status:** confirmed with the crate, not in red itself. Found by Ada in the job `langpack-signatures`.
- **The port** keeps it.

### crossterm 0.27, red's copy: small mistakes in the keyboard protocol

- **Where:** `src/event.rs:650`: Caps Lock and Num Lock have the same bit. `src/event/sys/unix/parse.rs`, `parse_csi_keyboard_enhancement_flags`: only the first digit of the terminal's answer is read, so 15 counts as 1. `src/terminal/sys/unix.rs:148`: the question to the terminal is written to `/dev/tty`, which was opened only for reading. That always fails, and stdout gets it instead.
- **What happens:** nothing in red today. It doesn't look at the lock keys, and only checks whether an answer came.
- **Status:** confirmed by reading the code and by the recordings. Found by Ada in the jobs `tty-signatures` and `tty-reader`.
- **The port** kept the first two until branch `catch-up`, which follows red 77c52609. It writes the question to stdout right away.

### crossterm 0.27 on macOS: no input when stdin isn't the terminal

- **Where:** `src/event/source/unix/mio.rs`. It then reads from `/dev/tty`, which macOS's kqueue refuses.
- **What happens:** the first read ends with "Failed to initialize input reader". So something like `git diff | red` can't work on a Mac.
- **Status:** confirmed with crossterm alone, and with red 0.17.0: started with stdin from `/dev/null`, it ends with that message.
- **The port** reads the keys, because it waits with `poll` and not with kqueue. Checked on this Mac with stdin from `/dev/null`: raw mode, letters and arrow keys work.

### trash 5.2.6: moving to a trash on another file system can lose changes

- **Where:** `move_items_no_replace` in `src/freedesktop.rs:560` of the crate, on Linux only. When a rename isn't possible, it copies and then deletes the original.
- **What happens:** what another program writes to a folder between the copy and the deletion is gone. For a link it copies the file behind it, so the link itself is lost.
- **When:** rarely, because red picks a trash on the same mounted folder. It can still happen with btrfs subvolumes and in Docker.
- **Status:** suspected, from the code. In 5.4.0, a link inside a folder stays a link, but the rest is the same. It also happens more often there: if you may not create a trash folder at the top of another drive, the file now goes to the trash in your home folder, so it gets copied.
- **The port** refuses such a move and leaves the file where it is. So on such a drive it can't delete to the trash, and says "Permission denied". Found by Astra in the job `trash`.

### trash 5.2.6: a failed move leaves an empty file behind

- **Where:** `move_items_no_replace` in `src/freedesktop.rs:560` and `restore_all` in line 391, on Linux only. Both reserve the name with an empty file or folder, then rename over it, and don't remove it when the rename fails.
- **What happens:** when red can't undo a deletion, an empty file with the old name can stay in its place, and the next try says that the name is taken. The file itself is still in the trash.
- **Status:** suspected, from the code. Found by Astra in the job `trash-rename`.
- **The port** removes the reserved name again.

### trash 5.2.6: a name with `=` comes back shortened

- **Where:** `list` in `src/freedesktop.rs:136`, on Linux only. It splits the line at every `=` and takes the second part.
- **What happens:** the crate writes `=` as `%3D`, so its own files are fine. A file that another program put into the trash as `Path=/a=b.txt` shows up as `/a`, and red can't undo that deletion.
- **Status:** suspected, from the code. Fixed in 5.4.0.
- **The port** has the fix since it follows 5.4.0.

### ignore 0.4.26: a global ignore file with a space in its path is overlooked

- **Where:** `parse_excludes_file` in `src/gitignore.rs:641`. Its pattern takes the path as `\S+`.
- **What happens:** with `excludesFile = ~/my ignore` in `.gitconfig`, red's workspace search shows files that Git ignores, and reads `~/.config/git/ignore`, which Git doesn't read then.
- **Status:** confirmed for the search, recorded in `red/search/fixtures`.
- **The port** does the same until question 4 in `QUESTIONS.md` is answered.

### red 0.17.0: a typing mistake in the file type table

- **Where:** `crates/red-filetype/src/generated.rs`, the row with `rmpnew`. RPM's files end in `rpmnew`. The table comes from Neovim, so the mistake may be there too.
- **What happens:** `a.json.rpmnew` gets no file type. `a.json.rpmsave` gets `json`, and so does the misspelled `a.json.rmpnew`.
- **Status:** confirmed by running Rust. Found by Astra in the job `filetype-tables`.
- **The port** kept it until branch `catch-up`, which follows red 77c52609.

### red 0.17.0: XHTML documents without an extension count as HTML

- **Where:** `crates/red-filetype/src/generated.rs`, table `TEXT`, the row for `xhtml`. Its pattern has twice as many backslashes as it should, so it looks for real ones.
- **What happens:** a file named `page` that starts with the doctype of XHTML 1.0 becomes `html`, from the next row, instead of `xhtml`.
- **Status:** confirmed by running Rust. Found by Astra in the job `filetype-tables`.
- **The port** kept it until branch `catch-up`, which follows red 77c52609.

### pulldown-cmark 0.13.6: the last line of a code block can lose a carriage return

- **Where:** `append_code_text` and `append_html_line` in `src/firstpass.rs`. They take the second to last byte of a line for the start of `\r\n`, also when the line is the last one and has no line break.
- **What happens:** `"```\na\rb"` shows `ab`. With a line break after it, the `\r` stays.
- **Status:** confirmed by running it. Found by Ada in the job `cmark-blocks`.
- **The port** keeps it.

### pulldown-cmark 0.13.6: a huge table can leave a row open

- **Where:** `parse_table_row_inner` in `src/firstpass.rs`. After filling 262,144 missing cells it stops in the middle of a row and doesn't close it.
- **What happens:** the rest of the text ends up inside of the table. With 600 columns and rows of one cell that starts in row 438. No real document is like that.
- **Status:** confirmed by running it. Found by Ada in the job `cmark-blocks`.
- **The port** keeps it.

### pulldown-cmark 0.13.6: a link's title in a table can lose a pipe

- **Where:** `scan_link_title` in `src/parse.rs`. After `\\|` it goes on to look for a backslash escape at the pipe, and drops the pipe if punctuation follows.
- **What happens:** in a table, `[x](y "a\\|!b")` gets the title `a!b`. It should be `a|!b`, as with `\|`.
- **Status:** confirmed by running it. Found by Ada in the job `cmark-inlines`.
- **The port** keeps it.

### unicase 2.9.0: a letter that folds to three comes out in the wrong order

- **Where:** `Fold::next` in `src/unicode/mod.rs`. `ﬃ` becomes `iff` instead of `ffi`.
- **What happens:** in Markdown, the link label `[ﬃ]` doesn't match a definition written `[ffi]`.
- **Status:** confirmed by the recorded folds in `pkg/cmark/fixtures/tables.json`. Found by Astra in the job `cmark-scan-words`.
- **The port** keeps it.

### regex-syntax 0.8.10: two halves that start the same can find another match

- **Where:** `src/hir/mod.rs:3027`, `lift_common_prefix`. It turns `.*foo|.*bar` into `.*(?:foo|bar)`. That isn't the same: now `.*` takes as much as it can before the two halves get their turn, so the first half no longer comes first.
- **What happens:** in `a foo bar`, `.*foo|.*bar` finds all of it. The first half matches, so it should find `a foo`, as in Perl. With a group around each half, `(.*foo)|(.*bar)`, Rust finds that as well. It takes a common start that can have several lengths, such as `.*`, `a?` or `\w+`.
- **Shortest test:** `a?a|a?b` in `ab` finds `ab` instead of `a`.
- **Status:** confirmed with `regex` 1.12.3 and `regex-automata` 0.4.14. All their engines get the same changed pattern.
- **The port** finds `a foo` and stays that way. In Helix mode with `s`, Rust red then selects the whole line, and the port selects `a foo` and ` bar`. Found with 60,000 random searches in selections, where this was the only difference: `.*\A|[^\n]*.+?` and `n` in `foobar_fooéfoofoobarfoobarab`, with characters 4 to 28 selected backwards. Rust red goes to 0–28, and the port finds nothing, because the first half matches the empty text at the start.

## Blood

Found in 0.0.19. Issues #917, #717 and #1610 are still open. Tried again with 0.0.25 on 2026-12-28 and with 0.0.28 on 2026-12-30: #917 and #717 still give the wrong result there, and #1610 is still refused. #403 and the loop over pairs are fixed.

### A call can change its own earlier argument (issue #917)

- **Where:** the compiler
- **What happens:** in `f(p, g(mut p))`, `f` gets `p` as `g` left it. Blood should refuse the call, as Rust does, or pass the value from before.
- **Shortest test:** `struct P { n: u64 }`, `fn bump(mut p: P) -> u64 { p.n += 1; p.n }` and `fn both(p: P, m: u64) -> u64 { p.n * 10 + m }`. With `n` at 1, `both(p, bump(mut p))` gives 22 instead of 12. Plain numbers aren't affected.
- **Status:** confirmed, also in 0.0.25. The issue is open.
- **The port** works around it: copy the value first (`PORTING.md`).

### C can read memory that Blood has already freed (issue #717)

- **Where:** the compiler
- **What happens:** a local `Vec` or `Bytes` is freed after its last use in Blood, even if C still has a pointer to it. The guide says it lives until the end of the scope.
- **Shortest test:** give a C function the `view_of()` of a 64-byte `Bytes` of `A`, and let it keep the pointer. Don't use the `Bytes` again. Then fill 50 other `Bytes` with `B`, and let C read the first one: it finds a `B`.
- **Status:** confirmed, in debug and release builds, also in 0.0.25 and 0.0.28. The issue is open.
- **The port** works around it: use the buffer again after the C call (`PORTING.md`).

### `blood test` passes when the tested code ends the program with 0 (issue #403)

- **Where:** the test runner
- **What happens:** the checks after `exit(0)` never run, and the test counts as passed.
- **Shortest test:** a test that calls a function with `std.os.exit(0)` in it and then says `assert false`. It passes.
- **Status:** fixed. It passes in 0.0.22, and 0.0.25 says "test process exited with status 0 before returning".
- **The port** works around it: the check also compares how many tests ran (`PLAN.md`, "Risks").

### `blood test` also builds tests that nobody chose, and can need three times the memory

- **Where:** the test runner of 0.0.22, on purpose (`K2_COHORT_WIDEN_MIN` and `k2_cohort_choose_mode` in `compiler/drive/test_run/graph.blood`)
- **What happens:** if 8 or more chosen tests lie in one folder right below the package, it builds all tests of that folder, as long as that adds at most 128. The same goes for a whole package. If they lie in one file, it stays at that file unless the folder is small enough. Only the chosen ones run, and nothing says that others were built.
- **Example:** `red/editor/agent` has 147 tests, so 19 chosen ones are enough. `agent_terminals/calls_tests` and `windows_tests` have 5 and 18. Alone they take 8.2 and 7.6 GB. Together they were stopped at 24.9 GB. With a file from another folder they take 8.4 GB. It's the same on c401efe6. `BLOOD_TEST_COHORT=0` switches the groups off, but doesn't help reliably: 9.3 GB on 0446e582, and stopped at 13.1 GB on c401efe6.
- **Shortest test:** a package with two files of 4 small tests in a folder, and a third one there with 60 long functions and a test for each. With 7 tests chosen from the first two, Blood compiles 2 pieces. With all 8, it compiles 33.
- **Status:** confirmed, also in 0.0.28, where 8 chosen tests of the shortest test make it build 68. It's meant to save time in the next run, so there's no error to report, at most a wish.
- **The port** works around it: `tools/test-parts` puts a part from another folder into such a run. It can't do that if it gets only one folder. Then call `blood test` with a file from another folder too.

### A loop over pairs can calculate with wrong values (Blood's PR #4872)

- **Where:** the compiler of 0.0.21 and 0.0.22, in debug and release builds
- **What happens:** in `while i < n { let j = i + 1; while j < n { … } }`, `i` carries on while a third loop around both raises `n`. The compiler ends the loop over `i` one step early, so the last index runs again in the next round. Nothing says so.
- **Shortest test:** `EXAMPLE` in `tools/check-loops`. `s[0]` is 10 in 0.0.20 and 30 in 0.0.22.
- **Status:** fixed in 0.0.23. The shortest test fails with 0.0.22 and passes with 0.0.25, in a release build. There's nothing to report.
- **The port** isn't affected: `tools/check-loops` found no such loop in `main` de4e223b, on macOS arm64. It runs before every package until the port is on 0.0.23 or newer.

### Programs for Intel Macs don't build, and neither do Linux programs on a Mac

- **What happens:** `blood build --target` fails for an Intel Mac even with an empty program. For Linux, it fails at linking.
- **Status:** confirmed. Details in `RESEARCH.md`, "Status and risks".
- **The port** works around it: Linux programs are built on Linux, and Intel Macs stay on Rust red.

### Not a bug: broken Devanagari text can join two characters

- **Where:** the grapheme rules in `std.text`
- **What happens:** a virama without a consonant before it joins the consonant after it. The Rust crate `unicode-segmentation` 1.13.3 keeps them apart, as the rules did until Unicode 17.
- **Status:** Unicode 18 has changed the rule, so Blood is right. `unicode-segmentation` 1.14.0, which red 881ac1915 uses, joins them too.

### The type checker can refuse a pattern because of an earlier line

- **What happens:** the pattern `.Ctrl('w')` is refused in some functions and accepted in others, depending on whether `std.text.Char` was used before it.
- **Status:** suspected, without a small test yet. Reported by Astra in the job `vimlet-command-line`.
- **The port** isn't affected. The code that compiles is right.

### The quick compiler refuses a tuple that contains a borrowed text

- **What happens:** `blood test` refuses to compile a call that returns a tuple such as `(view str, u64, u64)`: "passes arguments unlike its callee's parameters". Release builds work, and so does `BLOOD_DEV_BACKEND=llvm`.
- **Shortest test:** `fn three(part: view Part) -> (view str, u64, u64) from { part } { (part.text, 1, 2) }`, called with `let (text, a, _) = three(part)`.
- **Status:** fixed. It fails in 0.0.20 and passes in 0.0.22. Found by Ada in the job `rope`.
- **The port** returns a small struct instead (`rope.Chunk`).

### `regex`: the list of required literals can hold alternatives

- **Where:** package `regex`, `RequiredLiteral` in `parse.blood`
- **What happens:** its documentation says that each literal is "guaranteed to appear inside every match". When the list has several, they can be alternatives, so a match has only one of them. A search that skips lines without the first one loses matches.
- **Shortest test:** `regex.parse_runtime_bytes("foo|bar")?.info().required_literals` has both `foo` and `bar`.
- **Status:** confirmed, also in 0.0.25 and 0.0.28. Found by Ada in the job `search-bodies`.
- **The port** uses the list only when it has a single entry.

### `regex`: a repeat ends too early if something in it can be empty

- **Where:** package `regex` of 0.0.25, in `find_first_bytes` and `captures_bytes`
- **What happens:** if one of several choices inside of a repeat can be empty, the search may stop at the first choice. The match is then too short.
- **Shortest test:** `(?:a?|b)*` in `ab` finds only `a`. Rust's `regex` finds `ab`.
- **Status:** confirmed on 2026-12-30, and fixed in 0.0.28. Of 13,916 pairs of a small pattern and a text, 0.0.25 finds something else than Rust in 485, and 0.0.28 in none.
- **The port** has the mistake as long as it stays on 0.0.25: a search in the text or in the project can then mark too little. Such patterns are rare, and nobody has reported one.

### `regex` refuses `[[:foo:]]`, which Rust accepts

- **Where:** package `regex`, named classes inside of brackets
- **What happens:** a name that doesn't exist, as in `[[:foo:]]`, is an error. Rust's `regex` reads it as a class of the letters `:`, `f` and `o` in a class.
- **Status:** still so in 0.0.25 and 0.0.28. Confirmed by the recording `red/search/fixtures/refusals.jsonl`. The other 56 patterns there agree.
- **The port** shows an error for such a pattern in the search, where Rust red searches.

### `blood check` accepts a lock inside a lock that a native test refuses

- **Where:** the compiler
- **What happens:** `blood check` passes, but the native test ends with `malformed`, if the callback of one `with_mutex` calls `with_mutex` of another lock.
- **Shortest test:** in `red/syntax/language_store_tests.blood`, write the body of `compile_locked_slot` directly into `hold_cold_slot`.
- **Status:** reported by Ada, not confirmed by a test of its own. A small one with two `Shared<Mutex<u64>>` passes in 0.0.22 and 0.0.25.
- **The port** works around it: the inner callback is a function.

### The compiler refuses a borrowed text that a function clones (issue #1610)

- **Where:** the compiler, error `view_escapes`
- **What happens:** a borrowed `view str`, from a field or a named local, can't be passed to a function that clones it and then returns or stores the clone. The clone doesn't borrow anything, so Blood should accept it. A function that only reads the text is fine.
- **Shortest test:**

  ```blood
  pub struct Request { pub language: view str }
  fn text(language: str) -> str { language.clone() }

  pub fn length(request: Request) -> u64 { text(request.language).len() }
  ```

- **Status:** confirmed, also in 0.0.21 and 0.0.25. The issue is open.
- **The port** works around it: `red/syntax/syntax_indent/indentation.blood` copies `request.language` first.
- **Maybe the same cause:** the compiler also refuses a number that a callback of `Waiting.update` captures. `mark_dispatched` in `red/lsp/client/requests.blood` takes the entry out and puts it back instead.

### `blood check` accepts borrowed text that the test build refuses

- **Where:** the compiler, error `BorrowedWrite`
- **What happens:** two expressions with borrowed text pass `blood check`, and building the tests then stops with `BorrowedWrite`.
- **Status:** seen twice in `red/editor`, not confirmed by a small test yet.
- **The port** clones the text there.

### Reading a borrowed message through `Option.get()` can go wrong

- **Where:** probably the compiler's ownership rules
- **What happens:** a notification that was borrowed with `Option.get()` had wrong contents when it was read.
- **Status:** suspected, not confirmed by a small test yet.
- **The port** matches on the value with `is .Some(...)` instead.

### `blood build` refuses to load an atomic value through a borrowed field

- **Where:** the compiler, error `invalid_bir (rule 33)`
- **What happens:** `scan.stopping.load(.Relaxed)` passes `blood check` if `stopping` is a `view Atomic<bool>` in a struct. The build then stops, without a place in the code. With `Option<view Atomic<bool>>`, `check` refuses it too.
- **Status:** confirmed in 0.0.22: `fn stops(scan: Scan) -> bool { scan.stopping.load(.Relaxed) }`. In 0.0.25, `check` refuses it too, says why, and names the way around. So it's a rule now.
- **The port** passes the field to a small function that loads it (`is_set`).

### A failed `let assert` inside a loop over moved values reports a double free

- **Where:** the compiler, in the cleanup before the program ends
- **What happens:** in `for note in move notes()`, inside `if note is .Event(event)`, a `let assert` that fails frees the note twice. The program ends anyway, but the message says `double_free` instead of which `let assert` failed. Leaving the loop with `return`, `break`, `fail` or a call's error is fine, and so is a plain `assert`.
- **Shortest test:** an enum with a text in it, a `Vec` of three such values, and `let assert` on another case of the enum in that loop.
- **Status:** confirmed in 0.0.22 with a small test. No issue filed.
- **The port** needs nothing, since the program ends in both cases.

### An ignore rule with a slash in only one of its braces counts for each alternative by itself

- **Where:** the package `walk`, `Ignore.add_line_range`
- **What happens:** `!{public/a.key,b.key}` allows a `b.key` in any folder. In the crate that Rust red uses, a slash anywhere ties the whole pattern to the top folder, so only the topmost `b.key` is allowed. `private\/` excludes nothing, where Rust's crate reads it as `private/`.
- **Shortest test:** the rules `*.key` and `!{public/a.key,b.key}`, and the file `private/b.key`.
- **Status:** confirmed for Copilot's `excluded_patterns`, found by Ada. Git itself knows no braces. Still so in 0.0.25 and 0.0.28, both the braces and `private\/`. No issue filed.
- **The port** matches Copilot's patterns and the ignore files for agents with code of its own (`red/search/exclusions.blood`), which agrees with Rust red on 34,000 random lists and 36,000 paths. Project search, the file picker and an agent's file list still use `walk`.

### New in 0.0.25: a value that has JSON in it counts as borrowed in generic code

- **Where:** the compiler, error `live_view`
- **What happens:** in code with a type parameter `T`, a struct that has both a `T` and a recursive type in it (JSON, or any tree) counts as borrowed from the table it was removed from. So the table can't be changed any more. It even happens if the function only gives back a `bool`.
- **Shortest test:** 0.0.22 accepts it. Without `tree`, or with a normal type instead of `T`, 0.0.25 does too.

  ```blood
  pub enum Tree { Leaf, Node(Vec<Tree>) }
  pub struct Running<T> { origin: T, tree: Tree }
  pub fn put_back<T>(mut table: std.BTreeMap<u64, Running<T>>, id: u64) {
      let .Some(running) = table.remove(id) else { return }
      table.insert(id, move running)
  }
  ```

- **Status:** confirmed in 0.0.25, still so in 0.0.28. No issue filed.
- **The port** works around it: `T: Storable` says that `T` borrows nothing (`red/lsp`, `red/providers/shared/tools.blood`).

### Seen with 0.0.28: a release build can depend on what's in the cache

The same commit gives two different programs, depending on which commits were built before with the same cache. Both work, and both have the same size, strings and symbols. 340 instructions differ, only in the address of a C variable, and thread variables are stored in another order.

- **Example:** `tools/package` at f08f0af4 on a Mac with an Apple processor. With an empty cache, the program is `57cad3e9…`, each time, also from another commit that differs only in documents, and with eight busy loops beside it. After `tools/package` at 34240f3b and `blood build red` at ae4233e4 with the same cache, it's `fae099e6…`. That happened in the round for the sixteenth package, and again when the three builds were repeated from an empty cache on 2026-12-31.
- **Expected:** the same program from the same source.
- **Status:** confirmed. It's not known which of the two earlier builds does it, or which part of Blood. It's rare: with the fifteenth and the seventeenth package, builds with a used cache and from the merge commit gave the same file. No issue filed.
- **The port** gives the user the very file that passed the checks, not a new build. To compare a build with it, start from an empty cache (`BLOOD_CACHE_DIR`). If the sums differ then, look at the used cache first.

### New in 0.0.25: a map inside a map can't be changed through `values_view_mut`

- **Where:** the compiler, error `live_view`
- **What happens:** `insert` into a `Map` that `values_view_mut` lent for writing is refused. `push` into a `Vec` is fine there, and so is passing the inner map to a function with `mut`.
- **Shortest test:** `fn put(mut outer: Map<u64, Map<u64, u64>>, key: u64) { let slot = outer.ensure_default(key); let values = outer.values_view_mut(); values[slot].insert(1, 2) }`
- **Status:** confirmed in 0.0.25, still so in 0.0.28, and accepted by 0.0.22. No issue filed.
- **The port** works around it with a small function (`set_mark` in `red/editor/marks.blood`, `set_layout` in `red/onboarding/preferences/store.blood`).

### New in 0.0.25: a cursor can't move its own borrowed text, in a trait's function or a closure

- **Where:** the compiler, error `view_escapes`
- **What happens:** a struct with two borrowed texts can set one from the other in a plain function. In a trait's function, such as `next` of `std.Iter`, that's refused with "keeps a borrow in param 0". The same goes for a closure that hands such a struct from outside to a plain function with `mut`. Nothing gets out in either case.
- **Shortest test:**

  ```blood
  pub struct Walk { text: view str, chunk: view str }
  impl std.Iter<u64> for Walk {
      fn next(mut walk: Walk) -> Option<u64> { walk.chunk = walk.text
          .None }
  }
  ```

- **Status:** confirmed in 0.0.25, still so in 0.0.28, and accepted by 0.0.22. No issue filed. The closure is a case of its own, but probably has the same cause.
- **The port** works around it: `rope.Chars` has a plain `next`, so a loop is `while chars.next() is .Some(c)` instead of `for c in chars`. `red/syntax/syntax_indent/events.blood` makes its `KeySource` inside the closure.

### New in 0.0.25: `blood check` accepts a loop that `blood build` refuses with `LenderKilled`

- **Where:** the compiler, error `unsupported ownership: BIR ownership rule LenderKilled`
- **What happens:** `rule` in `red/filetype/config.blood` used one `scratch` for two searches in a loop. `blood check` passes, and then the build refuses the second search.
- **Status:** seen in 0.0.25 with the commit before the workaround, no small test yet. Still so in 0.0.28: without `matched_groups`, 8 of the 22 tests of `red/filetype` are refused. 0.0.22 builds it.
- **The port** works around it: the second search has a function with a scratch of its own (`matched_groups`).

### New in 0.0.25: a big buffer that grows keeps the memory that it grew out of

- **Where:** `std.bytes.Bytes`, tried with `read_some_max` on macOS. Smaller buffers and Linux weren't tried.
- **What happens:** the buffer grows in the same steps as in 0.0.22, but the memory of each earlier size still counts as the program's. That's also more work, probably because the bytes are copied. Only the effect is known, nobody has looked for the place in Blood's code.
- **Shortest test:** read a file of 60 MB into a buffer that starts with 16 MB, and look at the memory from outside:

  ```blood
  let contents = std.bytes.Bytes.with_capacity(16 * 1024 * 1024 + std.sys.READ_SPARE)
  while std.sys.Fs.read_some_max(file, mut contents, std.u64.MAX)? > 0 {}
  ```

  | Release build, M5 Max, one run each | 0.0.22 | 0.0.25 |
  |---|---|---|
  | Most memory (`/usr/bin/time -l`) | 61 MB | 112 MB |
  | Instructions | 53 million | 86 million |
  | Memory 2 seconds later (`footprint`) | 59 MB | 107 MB |
  | Memory 2 seconds later, with room for the whole file from the start | 59 MB | 59 MB |

  The difference is 48 MB, the two sizes that it grew out of: 16 and 32 MB.
- **In red:** starting with 60 MB of text took 271 MB at most with 0.0.22 and 321 with 0.0.25, and 3.4% more instructions, in the same time (M3 Max, 5 rounds in turns).
- **Status:** confirmed in 0.0.25 on 2026-12-28, still so in 0.0.28 (112 MB). No issue filed.
- **The port** works around it where it reads files: `FIRST_ROOM` in `red/system/file_io.blood` gives files up to 256 MB all their room from the start. Unused room takes no memory. With that, the start with 60 MB is at 271 MB again. Bigger files still grow.

### Not a bug: since 0.0.23, an error that leaves `main` is printed without its values

- **What happens:** `fail std.sys.io(.UnexpectedEof, "terminal closed")` in `main` prints `blood failure: std.sys.IoError`. In 0.0.22 it was `blood failure: { kind: UnexpectedEof, path: terminal closed }`. An enum of ours only shows its type too, not which of its cases it was. Debug and release builds do the same, on macOS and Linux.
- **Status:** meant that way. Blood's release notes for 0.0.23 say it. Tried with 0.0.22 and 0.0.25.
- **Crashes stay as they were:** a failed `assert`, an index out of range and an overflow still print their kind, the file, the line and a backtrace, also in release builds.
- **The port:** `red` lets no error out of `main`. The probe in `pkg/tty_check` now prints the text itself, because `tools/check-tty` looks for it. `red/play_recordings.blood`, `pkg/embed_check`, `pkg/rope_time`, `pkg/vimlet_host/time.blood` and the old `probes` still let errors out. No check needs their text, but a missing file is only an `IoError` there, without its name.

### From 0.0.22 to 0.0.25: what changes without a word from the compiler

Release notes and `UPGRADE.md` of 0.0.23, 0.0.24 and 0.0.25, and the source of std and of the nine packages of Blood that we use, compared definition by definition. Small programs then ran with both versions. Code that uses one of these still compiles, and does something else.

**These touch us:**

- **JSON that is cut off inside a string, word or number fails with `found: .End`.** It was `.Other`. The place, which is where the string or word begins, and `expected` stay the same. `check_oversized` in `red/session/store.blood` took a damaged file above 256 MB that begins like that for one with only spaces so far, read on, and could then refuse to replace it. Five functions chose another message: `author_json_error`, `author_worker_json`, `installer_json_error`, `store_json_message` and the `syntax_error` of themes. All six now ask for the place too, which is right in both versions, and have tests that fail without that. `red/lsp/grammar.blood` prints the name of the token, so a damaged list of trusted grammars now says "found Token.End" there. That stays.
  - Older than this move, and left as it is: for a string that is cut off, Rust red says "EOF while parsing a string" and points to the end. Only `author_json_error` does that too. The other four say "expected value" and point to where the string starts, or say something else that doesn't mention the end.
- **`EPERM` is `IoKind.NotPermitted`.** It was `.Denied`, which now only means `EACCES`. Its text is "Operation not permitted". The three conditions that need both have both: `pkg/trash/folders.blood`, `red/text/buffer/disk.blood` and `stays_refused` in `red/session/store.blood`.
- **An error that leaves `main` is printed without its values:** the entry above.
- **JPEGs are written with other rounding,** so the files differ by a few bytes. Only `red/images/upload.blood` writes any, for a picture that is too big as a PNG. It needs no change.
- **`sin`, `cos` and `sin_cos` of `f32` can differ in the last digit.** Only the effects of `red/blood_mode` and `red/ui/guide` use them. Their tests pass.
- **`remove_tree` names the file that it couldn't remove,** and no longer the folder. We only pass that on in messages.

**These don't:**

- The order of `Map` and `OrderedMap`, numbers as text and back, JSON that gets written, hashes, sorting, searching and replacing in texts, percent and base64 encoding: 130,300 lines of results, all the same.
- Regular expressions: 12,681 patterns, half of them strings from our own code, each with up to six texts. Matches, groups and refusals are the same. The new limits only choose between ways to search.
- Reading images: 351 PNG, JPEG, GIF and WebP files, most of them damaged. Pixels, refusals and the PNGs written from them are the same.
- `jsonrpc`, `walk` and `semver` are only written differently, except that `walk` also skips an ignore file that gives `EPERM`. `tar`, `toml`, `watch` and `zip` have no change.
- Five vowel signs of Kirat Rai (U+16D63 and U+16D67 to U+16D6A) are one column wide in std, not zero. We have our own table of widths, in `pkg/unicode`.
- Child processes: std ignores `SIGPIPE` while it writes to one that was started with `spawn_stdin`. We only use `spawn_io`, which did that before.
- On macOS, threads wait with `os_sync_wait_on_address` only, which needs macOS 14.4. On an older one the program shouldn't start at all, because the system's loader wouldn't find these functions (not tried). The installer asks for 15, and so did the program built with 0.0.22.

Read, but not run: signals, suspending with Ctrl-Z, and the waiting of threads. For those there are `tools/check-tty`, the checks for sessions and crashes, and the tests of the editor.

### New in 0.0.26: in generic code, a value that comes back from a call can't be changed

- **Where:** the compiler, error `cannot_mutate_immutable_borrow`
- **What happens:** in code with a type parameter `T`, a `T` that a trait's function or another function gave back counts as borrowed. Passing it on with `move` is refused, if the called function changes it.
- **Shortest test:** 0.0.25 accepts it.

  ```blood
  pub trait Part { fn tick(move c: Self, mut changed: bool) -> Self from {} }
  fn twice<T: Part>(move c: T) -> bool {
      let changed = true
      let once = Part.tick(move c, mut changed)
      let again = Part.tick(move once, mut changed)
      let _ = move again
      changed
  }
  ```

- **Status:** confirmed in 0.0.26 on 2026-12-28, still so in 0.0.28. No issue filed.
- **The way around** is the one for 0.0.25's mistake above: `T: Storable`. Four functions need it (`read_record`, `read_record_map` and `read_optional` in `red/config`, and a test in `red/ui`).

### New in 0.0.26: a call inside of another call's closure can't pass the same text

- **Where:** the compiler, error `call_aliases`
- **What happens:** `transaction(root) { … transaction(root) { … } … }` is refused, although both only read `root`. `transaction` is `@inline` and has a type parameter.
- **Shortest test:** `red/system/publication_tests.blood`, "a competing publisher cannot enter until rollback completes", with `root` in both calls.
- **Status:** confirmed in 0.0.26 with a program of 20 lines, still so in 0.0.28. 0.0.25 accepts it. No issue filed.
- **The way around:** a copy of the text for the inner call.

### New in 0.0.26: a loop can't change a list if something borrowed lies next to it

- **Where:** the compiler, error `cannot_mutate_immutable_borrow`
- **What happens:** `for query in mut desk.editor.agents.servers.queries { query.number = 1 }` is refused if `desk` also has a field with the editor's `Services`, which borrows its hosts. Without that field it's accepted, and so is `desk.editor.agents.servers.queries[i].number = 1`.
- **Shortest test:** `struct ProbeA { editor: Editor, services: Services }` in `red/editor`, with that loop. Small structs with the same kinds of fields are accepted, so something about the editor's type matters too.
- **Status:** confirmed in 0.0.26, in two tests of `red/editor`, still so in 0.0.28. 0.0.25 accepts them. No issue filed.
- **The way around:** a loop over the numbers of the entries.

### `blood test` can repeat the whole check at each run

- **Where:** the compiler, its store. The profile of `blood test --self-profile` then names a stage `fallback_full_stage`, and `check` is `0/1`.
- **What happens:** after some edits Blood checks everything again at each test run and doesn't save the result. The tests are right, only slower: with `red/detach`, 54 s instead of 30 s in 0.0.25, and 75 s instead of 28 s in 0.0.22.
- **Shortest way there:** run the tests twice, remove one test file, and run them twice again. A new function in `red/text` costs only about 1.4 s for each run, a new comment nothing.
- **Status:** confirmed in 0.0.22 and 0.0.25, on 2026-12-28. 0.0.28 doesn't do it any more after a test file is removed: with `red/filetype`, 0.0.25 checks everything at each of three runs (6.6 s), 0.0.28 only at the first (then 2.6 s).
- **Way around** before 0.0.28: run `blood check` once. The next test run still checks everything, and the ones after it are quick.

### Since 0.0.23 or later: `blood test` keeps no results for packages that link C

- **Where:** the compiler. It says `test verdict cache disabled for red/detach: native link inputs could not be proved`.
- **What happens:** it runs all tests each time. 0.0.22 takes 10 of the 51 results of `red/detach` from its cache. That made no difference in time that I could measure.
- **Status:** seen in 0.0.25 with eight packages and in 0.0.28 with nine, not tried in 0.0.23 and 0.0.24. It stays the same with the C files of the grammars inside their package. No issue filed.

### Looking at a big struct copies it several times

- **Where:** the compiler, in release builds too
- **What happens:** `for item in items` copies each element about 5 times, and `let .Some(item) = slot` about 13 times inside a loop, although both only read it. That isn't wrong, only slow: the 4,680 bytes of a plugin record were copied so often that it took 12% of the time while typing. `let item: view Item = items[i]` copies nothing.
- **Shortest test:** none yet. Small structs with the same kinds of fields aren't copied. It shows with `red.plugin.PluginRecord` before the commit "Plugins: read records in place": count the calls to `memmove` in `red.plugin.find_command`.
- **Status:** confirmed in 0.0.22, by reading the machine code. Fixed in 0.0.28, tried on 2026-12-30 with two loops over plugin records, one for each form. With 0.0.25 they make 13 and 9 calls, some of which copy a whole record, and need 18 and 20 KB of stack. With 0.0.28 each makes one call, which compares the name. No issue filed.
- **The port** works around it where it matters (`PORTING.md`).
