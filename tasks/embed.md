model: astra
kind: translate-unproven
write: pkg/embed/
write: pkg/embed_check/
check: blood check && blood lint pkg/embed pkg/embed_check && blood test pkg/embed pkg/embed_check && pkg/embed_check/check

# Put files into the program

red has 185 themes, its plugins and its syntax queries inside the binary, about 4.2 MB in 320 files. Blood can't do that by itself, but a package can link C. Create `pkg/embed`:

- **`pkg/embed/make-embed`,** a Python script with only the standard library. It gets folders and writes a small C file into the package that wants the files. The contents come in with the assembler's `.incbin`, so they aren't stored twice in git, and the C file has a line for each file with its path, size and SHA-256, sorted by path. `--check` says whether the C file is up to date, without writing. Its output must not depend on the computer or the folder it runs in.
- **A Blood library** to read them: find a file by its path, list the files below a folder in order, and read the contents as bytes, or as text (`str`, checked once for valid UTF-8, with a clear error). Nothing gets copied when looking at a file, if Blood allows a view of memory that lives as long as the program. Say so if it doesn't. Finding a file shouldn't search all of them.
- **Changed files must end up in the program.** Find out what Blood looks at when it decides whether to compile a C file again. Since `.incbin` hides the files from it, the hashes in the C file have to do that. Show with a test that changing a file and running the script changes the program.
- **`pkg/embed_check`:** a small program with a few files: an empty one, one with zero bytes, one with a name that isn't ASCII, one in a nested folder, two with the same content. `check` is a script that builds it in release mode, compares every file with what the program prints, and changes a file as described above, in a temporary copy. It takes less than 30 seconds.

It has to work with Clang 16 on Linux and with Apple's on macOS, for arm64 and x86-64. Read-only data goes in the section where each system wants it.

`README.md` with an example. `pkg/skim` shows the form.
