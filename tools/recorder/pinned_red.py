#!/usr/bin/env python3
"""Checks the copies of Rust red in .rust. After the pin has moved, the old ones are still there.

    tools/recorder/pinned_red.py plain       stops if .rust/red-plain isn't the pinned red
    tools/recorder/pinned_red.py recorder    stops if `setup` has to run again for .rust/red, .rust/vimlet and .rust/crossterm
    tools/recorder/pinned_red.py note        notes what these three are made from. `setup` does that last
"""
import atexit, hashlib, re, sys, time
from pathlib import Path

RECORDER = Path(__file__).resolve().parent
ROOT = RECORDER.parents[1]
sys.path.append(str(ROOT / "tools"))
import no_browser  # Whoever asks for a copy of red starts it.
MADE_FROM = ROOT / ".rust/red/target/made-from"  # `setup` replaces everything in there but target
START = time.time()


def pinned_commit(name="red"):
    return re.search(rf"^{name}=(\w+)", (RECORDER / "setup").read_text(), re.M)[1]


def pinned_red():
    """Where the program is. Stops if it's missing or not the red that `setup` pins. `record-all` notes what it built."""
    commit = pinned_commit()
    built = ROOT / ".rust/red-plain/target/built"
    found = built.read_text().strip() if built.exists() else "a build that doesn't say what it was made from"
    if found != commit:
        sys.exit(f".rust/red-plain has to be Rust red {commit[:9]}, and it's {found}. `tools/recorder/record-all red-plain` builds it.")
    return ROOT / ".rust/red-plain/target/release/red"


def sources():
    """The pins, and a digest that also changes with a patch. The recorders' own files aren't in it, so they can be tried out."""
    files = [RECORDER / "setup", *sorted(RECORDER.glob("*.patch"))]
    digest = hashlib.sha256(b"".join(file.read_bytes() for file in files)).hexdigest()[:12]
    return f"red {pinned_commit()[:9]}, vimlet {pinned_commit('vimlet')[:9]}, setup and patches {digest}"


def check_recorder():
    wanted = sources()
    found = MADE_FROM.read_text().strip() if MADE_FROM.exists() else "nothing says what it's made from"
    if found != wanted:
        sys.exit(f".rust/red is old. Needed: {wanted}. There: {found}. Run `tools/recorder/setup`. "
                 "It replaces .rust/red, so save changes of your own with `tools/recorder/save-patch` first.")
    atexit.unregister(name_the_branch)  # Some recorders check twice.
    atexit.register(name_the_branch)


def name_the_branch():
    """Red's status line shows the branch. Says so at the end if it got into a recording and isn't `main`."""
    git = ROOT / ".git"
    if git.is_file():  # in a worktree
        git = ROOT / git.read_text().removeprefix("gitdir: ").strip()
    head = (git / "HEAD").read_text().strip()
    if head == "ref: refs/heads/main":
        return
    written = [file for file in (ROOT / "red/fixtures").rglob("*.jsonl") if file.stat().st_mtime >= START]
    if any(re.search(r"\ue0a0 \w", file.read_text()) for file in written):
        branch = head.removeprefix("ref: refs/heads/") if head.startswith("ref: ") else "a commit without a branch"
        print(f"Recorded on {branch}, and the status lines show that. Use tools/recorder/on-main.", file=sys.stderr)


def note():
    target = MADE_FROM.parent
    # mbx, a cache for Cargo, can put a link here and later clear what it points to.
    if target.is_symlink() and not target.exists():
        target.unlink()
    target.mkdir(exist_ok=True)
    MADE_FROM.write_text(sources() + "\n")


if __name__ == "__main__":
    asked = {"plain": pinned_red, "recorder": check_recorder, "note": note}
    if not sys.argv[1:] or not set(sys.argv[1:]) <= set(asked):
        sys.exit(__doc__)
    for name in sys.argv[1:]:
        asked[name]()
