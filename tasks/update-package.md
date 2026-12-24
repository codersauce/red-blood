model: ada
effort: high
kind: translate
write: red/update/
check: blood check --all-errors && blood lint red/update && blood test red/update

# Port red's updater

Write the package `red/update/` from `rust/red/src/update.rs`. Leave out the parts for the desktop app (`DesktopRelease`, `desktop_asset`, `check_desktop`). The editor and the command line get connected later, so nothing calls the package yet. Its public functions are `check`, `install`, `automatic` and `managed_session_guard`, with the same messages as in Rust, word for word, and the three prefixes as constants.

This code replaces the user's installed program. A mistake can leave them without an editor or run something nobody signed, so keep the Rust's order of steps: receipt, lock, write test, running version, detached sessions, download, signature, checksum, extraction, a test run of the new program, everything about the installed one once more, and only then the exchange. Every error before the exchange leaves the old program as it is and removes its own temporary files.

**One difference is decided:** the port has no releases of its own yet, and it must never install Rust red's release over itself. So the source of releases is an `Option`, `OFFICIAL_RELEASES` is `.None`, and `check`, `install` and `automatic` then say: "This version of Red has no releases to update from yet." `automatic` fails neither. Where Rust red has the repository, the addresses and the public keys as constants, take a `ReleaseSource` with those fields. The tests set their own.

What's there already, use it instead of writing it again:

- `red/system/download.blood` for downloads with a limit. Put the network behind a small service, so that tests answer without one. `download` only takes HTTPS addresses, and that has to stay.
- `pkg/minisign` for signatures. The signed comment has to name the release's tag, as `signature_comment` does.
- `semver`, `tar`, `zip` and `toml` from Blood, as other packages here use them. `rg` shows how `red/plugin/package` and `red/language` unpack and check archives. Refuse links, other paths and a second program in the archive, as the Rust does.
- `red/system/private_storage.blood` for locks, `red/system/file_io.blood` and `red/system/publication.blood` for files, `red/system/children/` for running programs with limits on time and output, `red/detach/` for the check for detached sessions, `red/system/utils.blood` for error messages.

Rust's updater runs in a program of its own (`red update`), so blocking calls are fine.

Port every test of `update.rs` that isn't about the desktop app, by the same name in words. `candidate_reports_the_selected_version_and_passes_self_check` runs a real red, so replace it with a small shell script that answers `--version` and `--self-check`, as `write_managed_install` does. Take expected values from the Rust tests, never by hand. Sign test releases as the Rust tests do, with a key made for the test. If `pkg/minisign` can only verify, make the fixtures with the Rust crate, keep them in `red/update/fixtures/`, and say how.

Add tests for what the Rust doesn't test: a failure at each step leaves the installed program's bytes, its mode and the folder's list of files unchanged.

Follow `PORTING.md`. Split the work into files that each do one thing, such as receipt and lock, releases, verification, extraction, and exchange. In your reply, list every place where you departed from the Rust, and why.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
