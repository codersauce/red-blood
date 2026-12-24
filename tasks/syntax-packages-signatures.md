model: ada
effort: high
kind: signatures
write: red/plugin/
write: red/assets/plugin_manifest.blood
write: red/assets/plugin_contract/
write: red/system/download.blood
check: blood check && blood lint red/plugin red/assets red/system && blood test red/assets

# Declare how language packs and plugins get installed

Write the type and function signatures behind `red plugin install`, `update`, `list`, `enable`, `disable`, `remove` and `catalog`, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. The tables in `PLAN.md` decide the packages and files. This task has no improvements from `IMPROVEMENTS.md`, but number 4 is finished in `red/system/save/`, so use it, and number 3 replaces the way programs get started in phase 4.

**Files**

- `red/system/download`: `download.rs`. Downloads go through `curl`, without a shell, with the limits, the redirect rules, the timeouts and the headers that the callers in `package.rs` and `catalog.rs` set on `reqwest`. The size limit has to hold while the data arrives, not only at the end. `update.rs` will use this too, in phase 11.
- `red/assets/plugin_contract/catalog`: `plugin_contract/catalog.rs`, plus `RED_HOST_API_VERSION` and the supported versions from `plugin_contract.rs`
- `red/assets/plugin_manifest`: `assets/plugin_manifest.rs`
- `red/plugin/catalog`: `plugin/catalog.rs`
- `red/plugin/package/`: `plugin/package.rs`, split as `PLAN.md` says into `manifest`, `validate`, `installation`, `prepare`, `activate`, `installed`, `trust`, `update`, `review`, `artifacts`, `rules`, `archive` and `records`
- The few functions of `plugin/registry.rs` that these call, in the file the plan gives them. Nothing else from the registry.

**What's different**

- Husk isn't ported. A package with a Husk entry point has to be refused with a clear message. Name that message in your reply.
- Approving a grammar is `red/lsp/grammar.blood`, which another job declares right now from `src/grammar.rs`. Name in your reply which of its functions you need, with their arguments, and keep the places that call it in one file.
- Archives come through Blood's `tar` package, plus gzip from wherever Blood has it. Check early that both exist and can stop at our limits for size and number of files before they allocate. If something is missing, say so instead of writing your own.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures. The TOML and JSON on disk must stay readable by Rust red, and the other way around, including unknown and missing fields.
- Every function with its final signature, including private helpers that more than one file uses. Each body calls `todo.port("FILE:LINE NAME")`. Bodies of up to three lines can be ported right away.
- **This code decides what red trusts.** Keep every check, its order and its message: paths that leave the package, links, checksums, size limits, the trust in a catalog's URL, and what a user has to confirm again after an update. A half-finished install must never replace a working plugin, so make the folder that's being prepared a `linear struct` if that helps.
- `async` becomes plain code. Say which functions wait for the network or a program, because they'll run on a worker.
- Find out who uses each function in the rest of red before you decide what's public.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, the order in which the files can be filled in and which can be done at the same time, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
