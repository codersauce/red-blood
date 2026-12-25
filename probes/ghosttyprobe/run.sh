#!/bin/sh
# The two trials for red's terminals, on macOS or Linux: Ghostty's library, and a shell in a pseudo-terminal.
# expected.txt is what the same steps print with red's own crate. With --rust, this makes it anew and compares.
#
#     probes/ghosttyprobe/run.sh [--rust] [DOWNLOADS]
#
# LIBRARY can name a folder that fetch-library has already filled.
set -eu
export PATH="$HOME/.blood/bin:$PATH"
here=$(cd "$(dirname "$0")" && pwd)
rust=
if [ "${1:-}" = --rust ]; then rust=yes; shift; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
downloads=${1:-$work/downloads}

cp -R "$here" "$here/../ptyprobe" "$work/"
if [ -n "${LIBRARY:-}" ]; then
    rm -rf "$work/ghosttyprobe/lib"; cp -R "$LIBRARY" "$work/ghosttyprobe/lib"
else
    "$here/../../pkg/ghostty/fetch-library" "$work/ghosttyprobe/lib" "$downloads"
fi

echo "== Ghostty's library: the same as with red's crate"
(cd "$work/ghosttyprobe" && blood run --release main > "$work/found.txt")
diff "$here/expected.txt" "$work/found.txt" && echo "all $(wc -l < "$work/found.txt" | tr -d ' ') lines are the same"

echo "== A shell in a terminal of its own"
(cd "$work/ptyprobe" && blood build --release main -o "$work/pty")
"$work/pty"

if [ -n "$rust" ]; then
    echo "== red's crate again"
    (cd "$here/rust" && GHOSTTY_RELEASE_DIR=$(cd "$downloads" && pwd) CARGO_TARGET_DIR=$work/target cargo run -q --offline > "$work/rust.txt")
    diff "$here/expected.txt" "$work/rust.txt" && echo "expected.txt is still right"
fi
