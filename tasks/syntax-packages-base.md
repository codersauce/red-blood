model: astra
effort: high
kind: translate
write: red/assets/plugin_contract/catalog.blood
write: red/assets/plugin_contract/catalog_tests.blood
write: red/assets/plugin_manifest.blood
write: red/assets/plugin_manifest_tests.blood
write: red/system/download.blood
write: red/system/download_tests.blood
write: red/plugin/registry/validate.blood
write: red/plugin/catalog.blood
write: red/plugin/catalog_tests.blood
write: red/plugin/package/manifest.blood
write: red/plugin/package/manifest_tests.blood
write: red/plugin/package/records.blood
write: red/plugin/package/records_tests.blood
check: blood check && blood lint red/assets red/system red/plugin && blood test red/assets red/system red/plugin

# Port the files that describe plugin packages, the catalog and downloads

Fill in the bodies of the files above, which call `todo.port` now. The Rust is in `rust/red/src`: `plugin_contract/catalog.rs`, `assets/plugin_manifest.rs`, `download.rs`, `plugin/catalog.rs`, the host versions in `plugin/registry.rs`, and in `plugin/package.rs` the manifest, its record on disk and the small functions that `records.blood` names. Installing, archives and approvals are other jobs. No improvement belongs to this task.

- Unknown fields, missing fields, defaults, the order of the checks and the messages are Rust's. Rust red 0.17.0 and the port read each other's records and manifests, so what the port writes has the same fields in the same order.
- Versions follow Rust's crate `semver`: `^0.23`, `>=0.4, <0.9`, pre-releases, build data. Compare `VersionReq` of Blood's package with it, and say where they differ.
- Downloads run `curl` until improvement 3 (`IMPROVEMENTS.md`) comes in phase 4. Keep the child process in one private function. Only HTTPS, also after a redirect, with the Rust's limits of size, time and redirects, no config file of the user, and no shell. A URL is one argument after `--` or `--url`, so that none can be read as an option. The size limit holds while the bytes arrive, not only at the end. The Rust's proxy settings come from the environment, as with `reqwest`.
- `red/system` has private files, atomic writes and transactions. Use them.

**Tests.** Translate the tests of `plugin_contract/catalog.rs` (1), `assets/plugin_manifest.rs` (3) and `plugin/catalog.rs` (4), and those of `plugin/package.rs` that only read or check a manifest or a record, with a sentence as name and the same inputs and expected values. Tests don't use the network. Test downloads with a small script in place of `curl` that a private function takes as an argument: too many bytes, an error status, a slow answer, and the exact arguments.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
