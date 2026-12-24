model: ada
effort: high
kind: signatures
write: red/plugin/filesystem/
write: red/plugin/process/
write: red/plugin/companion.blood
write: red/plugin/source.blood
write: red/plugin/metadata.blood
write: red/plugin/modules.blood
write: red/plugin/document_symbols.blood
write: red/plugin/timer_stats.blood
check: blood check && blood lint red/plugin

# Write the types and signatures of red's plugin files, programs and sources in Blood

Declare these parts of red's plugin system, so that other workers can fill in the bodies independently, file by file. The Rust is in `rust/red/src/plugin`. Read `PORTING.md`, improvement 3 in `IMPROVEMENTS.md`, `red/system/children/README.md` and `pkg/lua/README.md` first.

**Included improvements:** 3 (one service runs all child programs). No others.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own docs.

**What to write**

- Every type with its fields, variants and doc comments, and every function that more than one file uses, with its final signature.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/plugin/process.rs:175 spawn")`. Bodies of up to three lines can be ported right away. Trivial derives and constants are finished code, not signatures.

**Files**

- `filesystem/create`, `filesystem/remove`, `filesystem/paths`, `filesystem/braces` from `filesystem.rs`. The workspace's root is a parameter, because the port doesn't look up the current folder. Rust moves files to the trash with the crate `trash`. On macOS that asks Finder through `osascript`, and on Linux it follows the FreeDesktop trash specification, which can also restore. Declare what's needed for both.
- `process/manager` from `process.rs`: permissions, limits, and events for the plugin that started a program. It runs on the program service, which replaces the threads and pipes. Say which of its features each rule uses: lines up to 256 KiB, raw output up to 2 MiB, 16 programs for each plugin, and 16 events waiting for the editor.
- `companion` from `companion.rs`, also on the program service. Rust waits for the answer in an async call. The port must not block the editor, so a call starts, and its result arrives later. Requests to one companion wait for each other, as in Rust.
- `source` from `source.rs`, `modules` from `lua/source.rs`, `metadata` from `metadata.rs`: a plugin's entry, its modules, the files that a reload watches, and `package.json`. `pkg/lua` asks for one module at a time and gets its text back. Leave out Husk packages and Husk's language profiles, but a plugin whose entry is a Husk file has to be refused with a clear message.
- `document_symbols` from `document_symbols.rs`, reading `lua.Data` instead of Husk's values. `timer_stats` from `timer_stats.rs`, as a value that the plugin host owns, not a global.

**Reuse what exists:** `red/system/file_io`, `red/system/framing`, `red/plugin/package/` for installed packages and manifests, `red/assets/bundled.blood` for bundled plugins, `red/assets/plugin_manifest.blood`.

**Decisions that matter most**

- **Who owns a program.** A program ends with its plugin, also when the plugin is replaced or the editor ends. Say how, given that the service itself is shared with language servers and formatters.
- **Services are parameters of the tests.** Each file and program access goes through a service that a test can provide.
- **Nothing is lost.** File operations change the user's files. Keep the order of checks and changes exactly, and say in the doc comment of each function what it leaves behind when it fails halfway.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, and with anything in the Rust that you couldn't express or that looks like a bug.
