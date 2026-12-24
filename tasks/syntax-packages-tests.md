model: astra
effort: high
kind: tests
write: red/plugin/package/tests/
check: blood check && blood lint red/plugin

# Write the tests for installing plugin packages

The signatures in `red/plugin/package/` are final, but the bodies that install, unpack, review and activate still end the program with `todo.port`. So your tests compile and can't pass yet. Another worker ports the code and can't change your tests.

Translate the tests of `rust/red/src/plugin/package.rs` (from `mod tests` on) into files in `red/plugin/package/tests/`, split by subject: catalog archives, grammars and approvals, GitHub, RPC and companions, local packages, updates and removal. A sentence as name, the same inputs, the same expected values and messages. Leave out what only Husk needs, and the tests that `red/plugin/package/manifest_tests.blood` and `red/plugin/catalog_tests.blood` already have, once you see them there. Another job writes those now: they're the tests that only read or check a manifest or a record.

- **No network.** The Rust's tests start a small server or a local Git repository. `red/plugin/package/artifacts.blood` and `prepare.blood` show where a download and `git` start. A local repository works the same way here. For downloads, use what the signatures offer. If they offer nothing, write the test against the function after the download, and list it in your reply.
- **A folder of its own per test,** which is removed afterwards. No test may look at the user's config folder.
- Archives are built in the test with the `tar` and `gzip` packages. Also build bad ones by hand, byte by byte, which those packages may refuse to write.

Add these, because a mistake here destroys someone's plugins or runs foreign code:

- An archive with `..`, an absolute path, a link, a device, the same path twice, a file below a file, 1,025 entries, more than 256 MiB when unpacked (a zip bomb), a size in the header that's a lie, and data after its end. Nothing outside the staging folder is touched, and nothing is left behind.
- An installation that gets stopped at each step of `activate`, by an injected failure if the signatures allow it. Afterwards the old version works, or the new one, and the next installation succeeds.
- Two installations and an update at the same time.
- A grammar that changes between the review and the activation.

Reply with the list of tests that you left out and why, and anything in the Rust that looks like a bug: file, line and shortest input.
