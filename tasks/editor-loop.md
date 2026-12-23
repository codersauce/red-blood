model: ada
effort: xhigh
kind: translate-unproven
write: red/editor/run_loop.blood
write: red/editor/service_background.blood
write: red/editor/construct.blood
write: red/main.blood
write: red/startup.blood
write: red/cli.blood
write: red/cli_tests.blood
check: blood check && blood lint red

# The main loop, startup and options

Replace every `todo.port` of step 3b in the files you may write. This task includes **improvement 7** from `IMPROVEMENTS.md`, and nothing else in there.

- One wait: a key, a resize, a timer or a worker's result wakes the loop. An idle editor uses no processor time, apart from the timers that the settings ask for.
- The terminal gets restored after quitting, an error, Ctrl-Z, a hangup and a closed terminal. `red/preview` does this today and has tests. A crash of the program itself is handled the same way as there.
- `red/main.blood` keeps the old preview behind `USE_EDITOR` until I switch it. Both have to compile.
- Startup reads the config, the theme and the files in the Rust's order, and reports the same problems. An option that isn't ported yet says so by name and ends with status 2.
- Write `red/cli_tests.blood` with the tests from `rust/red/src/cli.rs` for the options that phase 3 has, and one that tries each deferred option.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
