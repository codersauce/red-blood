model: astra
kind: translate-unproven
write: pkg/trash/
check: blood check && blood lint pkg/trash && blood test pkg/trash

# Move to the trash on file systems without an exclusive rename

`pkg/trash` moves files with `renameat2(RENAME_NOREPLACE)`, or `renamex_np(RENAME_EXCL)` on macOS. Some file systems don't have that, NFS and some FUSE ones for example, and there deleting always fails now. The Rust crate works there. Add a second way that still can't overwrite anything:

- **Not a folder:** make a hard link at the destination, which fails if something is there, then remove the source. If removing fails, remove the new link again and report the first error. The file is never gone in between. Links get linked themselves and not followed (`linkat` without `AT_SYMLINK_FOLLOW`; check what macOS does).
- **A folder:** create an empty folder at the destination, which fails if something is there, then rename the source over it. The system refuses that when the new folder isn't empty any more. If renaming fails, remove the empty folder again and report the rename's error.

Use it only when the exclusive rename says that it isn't supported: `ENOTSUP`, `EOPNOTSUPP`, `ENOSYS` or `EINVAL`. `EINVAL` also comes from moving a folder into itself, which has to stay an error and leave everything as it was. `EXDEV` stays an error too, and so does a file system that has neither hard links nor the exclusive rename.

The second way can't be reached on macOS, so make it a function of its own that a test can call directly. Test: a file, a folder with something in it, a link, a broken link, a destination that exists (file, folder, link), a source that's missing, a source that can't be removed because its folder is read-only, and a folder moved into itself. After every failure, compare the source and the destination with what was there before.

Correct the README where it says that unsupported renames fail.
