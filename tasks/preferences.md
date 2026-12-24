model: ada
effort: high
kind: improve
write: red/onboarding/preferences/
check: blood check && blood lint red/onboarding && blood test red/onboarding

# Port the preferences file

Port `rust/red/src/preferences.rs` to `red/onboarding/preferences/`: `types`, `store` and `files`, with the tests beside them (`types_tests`, `store_tests`, `files_tests`). It holds histories, the picker's filters, panel sizes, what the user has seen, and trusted folders. Write the signatures, the code and the tests in this one task, because nothing else depends on it yet.

This task includes **improvement 4** from `IMPROVEMENTS.md`, and nothing else in there. `red.system.save` has the writing thread (`saver.blood`) and the options for this kind of file (`Settings.Preferences`). Today two open windows overwrite each other's search history. In the port each one saves only its own changes: it submits a change, and the saver reads the file again under a lock, applies the change and writes. So a store holds the values, and every function that changes one also returns or records the change. The editor owns the saver and hands changes on, so the functions here don't wait for a disk.

**What has to hold**

- The file stays the same JSON, with the same names and defaults. Rust red 0.17.0 and the port can read each other's files. A field that the port doesn't use yet (plugin storage, panel layouts, tutorial progress) is kept as it is, and so is a field that nobody knows, if Rust keeps it.
- A damaged or missing file loads as an empty store and gets reported, as in Rust. Links and foreign files are refused, as in Rust.
- Limits, duplicates and the order in the histories are Rust's. When two windows add to the same history, both entries are there afterwards, the later one last. The limit applies to the result.
- `record_command_deferred` and the flush: keep what the user sees, and say how the saver replaces it.
- A plugin's own storage belongs to phase 7. Its file and functions stay out, but the data passes through unchanged.

**Tests.** Translate each of the 31 tests in `preferences.rs` that concerns something ported here. Keep its name as a sentence, its inputs and its expected values. List in your reply what you left out and why. Add tests with two stores on one file, and with a writer that gets stopped between the steps of a write (`red/system/save/failure_tests.blood` shows how).

**Rules**

- Follow `PORTING.md`. The code reads as well as `red/system/save/saver.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Port bugs as they are, except those that improvement 4 fixes, and name them in your reply.
- `red/startup.blood` and `red/editor/state/prompt.blood` have a small `Preferences` of their own today. Don't change them. Say in your reply how the editor should use yours.
- You can't change `package.blood`. If you need a dependency or a capability, name it.

Reply with what a reviewer should look at first, the design in a few sentences, and what you couldn't test.
