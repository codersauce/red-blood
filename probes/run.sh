#!/bin/sh
# Rebuilds and runs the six probes behind RESEARCH.md. The script is tested on macOS arm64 only.
# Needs Blood, a C compiler, and the crates that building red downloads into ~/.cargo.
# Everything is built in a temporary folder that is removed at the end.
set -eu
export PATH="$HOME/.blood/bin:$PATH"
here=$(cd "$(dirname "$0")" && pwd)
source_file=${1:-$HOME/code/red/src/editor.rs}
crate() { ls -d "$HOME"/.cargo/registry/src/*/$1 | tail -1; }

work=$(mktemp -d)
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
cp -R "$here/luaprobe" "$here/tsprobe" "$here/trapprobe" "$here/deriveprobe" \
    "$here/childprobe" "$here/poolprobe" "$work/"

echo "== Lua 5.5: requests, an error, a runaway loop, a million round trips"
cd "$work/luaprobe"
mkdir c/lua
cp "$(crate 'lua-src-551.*')"/lua-5.5.1/*.[ch] c/lua/
blood run --release main

echo "== C tree-sitter: load a Rust pack, recover from broken code, parse $source_file"
cd "$work/tsprobe"
mkdir packs
cp -R "$(crate 'tree-sitter-0.25.*')/src" c/ts-src
cp -R "$(crate 'tree-sitter-0.25.*')/include" c/ts-include
grammar=$(crate 'tree-sitter-rust-0.24.*')/src
cc -O2 -shared -fPIC -I "$grammar" "$grammar/parser.c" "$grammar/scanner.c" -o packs/rust.dylib
cp "$source_file" big.rs
blood run --release main

echo "== Traps: a C host survives one, a Blood program exits with 101"
cd "$work/trapprobe"
blood build --emit cdylib --emit-header core.h -o libcore.dylib
cc host.c -L. -lcore -Wl,-rpath,"$work/trapprobe" -o host
./host
blood run --release main || echo "exit status $?"

echo "== Derives: settings listed from nested structs, and an enum that forwards calls to its dialog"
cd "$work/deriveprobe"
blood run --dev demo.main  # `dbg` prints nothing in release builds

echo "== Child programs: one thread looks after four of them, and notices when each one ends"
cd "$work/childprobe"
blood run --release main

echo "== Workers: how many can wait at once, with two threads in the pool"
cd "$work/poolprobe"
BLOOD_THREADS=2 blood run --release main
