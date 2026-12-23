model: astra
effort: low
kind: question

# List what this machine offers

We're about to port code here and need to know what we can rely on. Find out by running commands, and don't guess. Answer with a short Markdown table, one line per item, with exact versions and values:

- the system and its version, the processor, how many cores you can use, memory and free disk space
- Blood's version, where it's installed, and whether `BLOOD_PKG_CACHE` or other `BLOOD_*` variables are set
- the C compiler that Blood uses here and its version
- Python 3, Git, `rg`, `cargo`, `nvim` and `make`: the version, or "missing"
- which folders you can write to, and whether your home folder is one of them
- whether a Python script can open a pseudo-terminal, start another program, and bind a Unix socket in your folder
- whether the network works. One attempt is enough.
- how long `blood new probe && cd probe && blood test` takes the first time, how long a second `blood test` takes, and how long `blood build --release` takes
- whether the C probe in `probes/trapprobe` builds and runs with the commands from `probes/run.sh`

Below the table, list anything that failed, with its exact error message, and any time or memory limit you can see.
