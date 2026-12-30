# Porting guide

How we write this port. Every Codex worker gets this file with its task, so keep it short and current.

## Code style

People will read, review and maintain this code, so write it for them. The finished `vimlet/` sets the standard. Before you start, read the files that the rules below name.

- **One topic per file.** Start each file with a comment that says what it holds and which Rust file it comes from. Split a file by topic before it reaches 500 lines.
- **Small functions.** A function does one job and fits on a screen, about 40 lines. Split a longer Rust function into named steps, in the same order.
- **Clear names.** Keep red's names, so the two versions can be compared. Give new helpers full words, such as `register_name`, not `reg_nm`.
- **Read from top to bottom.** Types come first, then the public functions, then the private helpers they use, as in `vimlet/registers.blood`.
- **Clear boundaries.** Fields are private unless callers need them, and limits have a name and a comment. Others reach what a type owns only through its functions, as with `registers` and `registers_mut` in `vimlet/engine/session.blood`.
- **Comments say why**, or state a rule the code relies on, such as "Inner words count spaces as a group, except when crossing a line break" in `vimlet/motion/objects.blood`. Keep the Rust's doc comments. Don't narrate what the next line does.
- **Plain over clever.** No dead code, commented-out code or options nobody uses.
- **Blood's own style.** Follow Blood's style and naming guides, and leave no `blood lint` findings. A long signature has one parameter per line, and blank lines separate the steps of a function, as in `vimlet/engine/edits/operator.blood`.

Splitting red's big files and functions is expected, as long as the behavior stays the same. `src/editor.rs` has 51,000 lines, so its parts go into separate files by feature. Its structure can't simply be carried over, so take the most care there: give each part its own types, boundaries and order. Where the port can't follow the Rust's structure, say so in the file's first comment.

## How Rust patterns look in Blood

The examples compile with Blood 0.0.25. Add a pattern when it comes up a second time.

**Code that isn't ported yet** calls `todo.port` with its place in the Rust. It ends the program, so nothing pretends to work. The signature is already final:

```blood
pub fn undo(mut buffer: Buffer) -> bool {
    todo.port("src/undo.rs:441 undo")
}
```

**Changing what's inside an enum.** `match` gives you a copy or a read-only view, so a change made there is lost. Take the value out, change it, and put it back. Nothing gets copied:

```blood
let pending = std.mem.replace(mut engine.pending, move .None)
engine.pending = match move pending {
    .None => .None,
    .Operator { name, counts } => {
        let counts = move counts
        counts.push(count)
        .Operator { name: move name, counts: move counts }
    },
}
```

**A list inside a value that a function takes and returns.** Move the list into a local before you change it:

```blood
pub fn with_log(move engine: Engine, line: str) -> Engine {
    let log = std.mem.take(mut engine.log)
    log.push(line.clone())
    engine.log = move log
    move engine
}
```

**`&dyn Trait`.** Blood has no trait objects. If callers bring their own types, make the function generic. If red knows every type, make it an enum.

**`Rc`, `RefCell` and stored closures.** One value owns the data, and functions that need it get it as an argument. Store an enum that says what to do instead of a closure.

**`async`.** Code that only awaits other functions becomes plain code. Code that really waits goes into a worker, which may only wait in Blood's own calls. A worker that waits inside C keeps its thread, and there are only as many as cores.

**Errors.** `Result` becomes `fails { E }`, and `?` stays. Keep `Option` where the Rust has it.

**`Drop` that has to run.** A lock, a hold on a buffer's history or a claim becomes a `linear struct`, so the compiler refuses code that forgets to give it back. Let the function that takes it back accept an `Option`, and defer it right away. To give it back earlier, pass `views.take()`. The deferred call then finds `None`:

```blood
let views = manager.track_views(mut buffer, scope, tabs, height)
defer manager.adjust_views(mut buffer, move views)
```

**`&mut self` on the editor.** `Editor` is split into groups such as `Documents`, `Screen` and `Layout`. A function takes the groups it needs, with `mut` only for those it changes. Then text can be read while the screen changes, and nobody copies a buffer to please the compiler. Only what can run any other action takes the whole `Editor`. Pass a group's own field, `mut editor.screen`, not a copy.

**Where Rust draws, it also settles the view:** `render` fixes the scroll position before it paints. The port paints once per round, so a place where Rust draws between two keys needs `settle_editor_view`, or the next key starts from an old view. The order matters too: a bounds check before or after the cursor fix can give different views.

**A test double for a trait object** is a service with two layers, one for the program and one for tests.

**A closure that calls its own function again** fails with `bad_callback` in Blood 0.0.20, for example while reading a tree. Walk the outer level with a loop, as `decode_split` does with a cursor in `red/plugin/calls/request.blood`. The same goes for a `fork` in a function that forks itself, and only `blood build red.main` says so. For one worker per item, use `std.tasks.parallel_for`, as in `red/editor/languages/startup_colors.blood`.

### Look-alikes

These compile, but behave differently from the Rust they resemble.

- **Overflow** ends the program, also in release builds. Rust's release build wraps silently. Where the Rust relied on that, as in a hash, use `wrapping_add` or `wrapping_mul`. Elsewhere, keep plain arithmetic, and `saturating_sub` stays `saturating_sub`.
- **Regex alternatives:** `a|ab` on `ab` matches `a` in Rust, but `ab` in Blood's default search. Use the ordered search, `regex.pike`.
- **`.clone()` copies everything**, also for a whole text. A Ropey clone is nearly free. Borrow, or pass a view.
- **Looking into a big value copies it**, if it has texts in it: `for x in items` and `let .Some(x) = slot` each copy the whole struct several times. For a struct of a few hundred bytes or more, on a path that runs for each key, use the index and a view: `let item: view Item = items[i]` copies nothing. In a `Vec<Option<Item>>` even that doesn't help, so mark empty places in the struct itself, as `PluginRecord.vacant` does.
- **`Vec` methods that clone:** `get`, `slice`, `find` and `filter`. Prefer `get_view`, `view_of()[a..b]`, `find_index` and `retain`.
- **Only a line feed ends a line**, and a `\r` right before it belongs to the ending. Any other `\r` is text (improvement 32). Rust red also breaks lines at VT, FF and other characters, and many places check for `\n` or `\r` themselves. Don't copy those checks: ask `rope` for lines, `at_line_end` in vimlet, or one helper per area.
- **`trim` only knows ASCII** in Blood, and `trim_view`, `trim_start` and `trim_end` too. Rust's take away all Unicode whitespace. Use `trim_text`, `trim_text_start` and `trim_text_end` from `red.text.unicode_utils`.
- **`lines()` drops a `\r` at the very end of the text.** Rust keeps it, because no line feed follows. Use `text_lines` from `red.text.unicode_utils`.
- **The environment of a program:** `.Replace` of `red.system.children` passes on every entry, and a program reads the first of a name. Take the old one out before you add yours. Rust's `.env()` replaces it.
- **Text positions are bytes.** Slicing `text[a..b]` inside a character ends the program, as in Rust. Rust's `chars()` gives characters, Blood's gives `u32`.
- **A slice that you pass on directly gets copied:** `text[at..].starts_with(x)` copies everything from `at` on (measured with 0.0.25, 22 µs for 1.5 MB). In a loop over a long text that's quadratic. Use `text.matches_at(at, x)`, or give the slice a name first, as in `let rest: view str = text[at..]`.
- **Arguments can change each other:** in `f(p, g(mut p))`, `f` may get `p` after `g` changed it (Blood issue #917). Copy `p` first.
- **`Map` keeps insertion order** until something is removed, and Rust's `HashMap` has none. Sort where the Rust sorts. Use `std.SecureMap` for keys that come from outside.
- **Unicode versions:** Blood knows Unicode 18, Rust 17. `is_alphanumeric` differs for 12,833 characters, and Blood's `upper_char` gives one character where Rust gives `SS` for `ß`. Use `unicode.is_alphanumeric`, and `transform_case` from vimlet, or compare every character with Rust.
- **Printing an enum** with `$x` gives `KeyCode.Esc`, while Rust's `{:?}` gives `Esc`. Where a user or a config sees the text, use `red.text.variant_name`.
- **Printing an `Option`** with `$x` gives `Some { value: 1 }`. Take it apart first where the text matters.
- **A tuple of borrowed texts** as a return value, `(view str, view str) from { x }`, could pass `blood check` in Blood 0.0.20 and then fail to build. The small test of that bug passes in 0.0.22, so new code may use one.
- **`priv` holds between packages.** Since 0.0.22, one package can't read another one's `priv` fields, not even in tests. Within a package it still can. Where the owner has a rule to protect, give it a small function that answers the question (`Buffer.holds_changes`, `UndoHistory.replay_target`). Make the field `pub` only where it's plain data. The compiler names only the first such field of an expression, so check again after each round.
- **Calling another package's methods:** since 0.0.23, a package lists every package whose methods it calls in its `package.blood`, with what that one may use (`caps`), also if it gets the value from a third one. `blood check` names what's missing.
- **Going through characters:** `rope.Chars` isn't a `std.Iter` any more, because Blood 0.0.25 refuses that (`BUGS.md`). Write `while chars.next() is .Some(c)`. For a `str`, `for c in text.chars()` still works.
- **Generic code that keeps a `T` beside JSON** in a table needs `T: Storable`, or 0.0.25 takes the value for borrowed (`BUGS.md`).
- **Errors of files:** EPERM is `.NotPermitted` since 0.0.24, and only EACCES is `.Denied`. A `match` without it doesn't compile, but a condition such as `kind is .Denied` changes silently, so ask for both.
- **`blood check` can accept what the build refuses** (`LenderKilled` in `BUGS.md`). After a bigger change, build the program too.
- **Failing inside a lock:** `Mutex.with` takes closures that can fail. `with_try` is gone since 0.0.22.
- **Clean-up after a crash:** Blood skips `defer`, while Rust runs `Drop` during a panic.
- **Program arguments:** `std.os.args()[0]` is the first argument, not the program's name.
- **Memory shared with C:** a view doesn't keep its buffer alive (Blood issue #717). Keep the buffer in a local until C is done with it.

### Packages and tests

- **`package does not declare capability .Ffi`** also appears if a package has `ffi` but one that depends on it doesn't say `allow_ffi: true`. Every `Dep` on a package that reaches C needs it, tests included.

- **A package's `caps` reach everything that uses it.** A capability that only its tests need goes into `test_caps`, or five other packages have to allow it too.
- **Expected values come from running the Rust:** from its tests, or from recordings in `fixtures`. Never work one out by hand.
- **Tests go into files of their own,** next to the code: `detector.blood` has `detector_tests.blood`. Shared helpers for tests end in `_tests.blood` too, such as `helpers_tests.blood`. A normal build leaves those files out, so a helper in any other file breaks it, although `blood check` and `blood test` pass. Run `blood build red` before a merge.
- **Private helpers** are shared by all files of a package, so their names have to be unique in it. Name them after their topic, such as `parser_take_count`.
- **A test that names a missing function breaks every test in its package.** The signatures come first.
- **`blood lint` takes your files or packages,** as in `blood lint vimlet`. Without a name, it also reports on packages that aren't ours.
- **"no method" in another test file** also appears if the method is public but needs a private `bundle` or takes a private struct. Make those public too.
- **A private name with a dot belongs to its file.** `priv fn Popup.scroll_by` and `priv layer Colors.Plain` are only found in the file that declares them. Elsewhere Blood says "no trait impl" or "unsupported construct: provide". Name them without a dot, such as `priv layer NoColors`, if other files need them.
- **Only a program's start can provide host services** such as `langpack.Runtime`, not even for a call that never uses them. Put a small private service of your own in between, with one layer that needs the host and one that does nothing. `CodeColors` in `red/ui/markdown/code.blood` lets a popup lay out its text before anyone lends it a highlighter.
- **Run the editor under one `provide` only.** Two calls of the same big function with different layers, such as one with real terminals and one as a fallback, compile everything below it twice. For the whole editor, that was 7 GB more memory and a bigger program. Put the choice inside one layer, as `Service.broken` in `red/terminal/programs/service.blood` does.
- **An `@export` gets compiled into every program and test that has its package and any C source file in it,** with all that it reaches, because the C code could call it. Nearly all of red has C in it, so a function that runs the editor is only exported by a package that no other one needs and that has no tests, such as `red/recording_player`: in `red.editor` it cost each test about 10 GB.
- **Files in memory** (`std.sys.MemFs`) have no current folder, and red can't create a file there, because it writes new ones with system calls on the folder. Give a test `DiskInFolder` instead: the whole disk is then a temporary folder (`red/editor/recordings/disk.blood`).
- **Inside `with_document_edit`, nobody has heard of the edit yet.** What needs the servers or plugins to know the new text has to wait until it closes, as `wants_diagnostics` does.
- **Closures can't use services,** so a helper that starts servers or files can't take the test's body as a closure. Give each body a name in an enum, and let the helper call it (`red/lsp/live_tests.blood`).
- **A scripted service isn't enough.** The program service reports a missing program later, through its events, but the script failed at once, so the wrong message went unnoticed. Each service also needs a test with the real thing.
- **A test needs a check on every path.** `let .Some(x) = y else { return }` can pass without checking anything, so write `else { assert false; return }`.
- **A test must not depend on how fast the machine is.** A time budget that ends early gives another result on a busy Mac. Give the test one without a limit, as `Documents.without_time_limits()` does, and test the budget itself apart, with a clock that the test sets.
- **Run `blood check` first.** `blood test` shows only what the chosen tests reach, and says it for each test again.
- **`blood check` also sees the helpers of tests.** Code that calls one passes the check and fails in the real build. After writing code for the editor, run `blood build red.main` or play a recording.
- **A worker can't read the live environment.** Give it `std.sys.Env.Snapshot`, the copy from the start (`red/editor/state/children.blood`).
- **A `fork` takes along every service that its function `needs`,** also those that it never uses there. If one of them can't go to a worker, only `blood build red.main` says so, as `worker_violation`. Give the worker a function of its own that needs less.
- **A binding with several actions** can also end what the user was typing. Before you treat a change as one of a kind, look at the mode in which it started, as `record_semantic_change_event` does.
- **One build per folder.** A second `blood build` or `blood test` there, or an edit to a `.blood` file, cancels the first one ("superseded").
- **A test run that needs far too much memory** may be building tests that you didn't choose: with 8 or more from one folder of a package, Blood often builds the whole folder. Add a small test file from another folder (`BUGS.md`).
- **A method for another file is `pub fn Type.name`.** With `priv` the type seems to have no such method, also in the same package. For the element of a `for x in mut list`, use a plain function instead: `advance(mut x)`.
- **A `fork` only reads what it captures.** Pass state that both sides change in a `Mutex`, and hand over a linear value in a `Mutex<Option<T>>`.
- **A method on a type is only visible in other files if both are `pub`.** `priv fn Type.name` and `priv layer Type.Name` stay in their file. Free functions, plain layer names and fields can be `priv` and are still visible in the whole package.
- **A failed `assert` inside a `scope` with live workers hangs the test.** Collect what you found, leave the scope, and compare then.
- **`std.sys.Fs.resolve` accepts a path whose end doesn't exist.** Rust's `canonicalize` fails there. Ask `stat_follow_os` first.
- **`.clone()` on what a function returns as a `view` gives a view again.** Use `.to_owned()` to keep it.
- **Tests with a clock never start everything at 0.** Let time pass before the step that starts a time limit. Otherwise a limit that starts from an old time looks right.
