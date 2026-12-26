"""The unchanged Rust red in .rust/red-plain. After the pin has moved, the build of the old one is still there."""
import re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def pinned_commit():
    return re.search(r"^red=(\w+)", (ROOT / "tools/recorder/setup").read_text(), re.M)[1]


def pinned_red():
    """Where the program is. Stops if it's missing or not the red that `setup` pins. `record-all` notes what it built."""
    commit = pinned_commit()
    built = ROOT / ".rust/red-plain/target/built"
    found = built.read_text().strip() if built.exists() else "a build that doesn't say what it was made from"
    if found != commit:
        sys.exit(f".rust/red-plain has to be Rust red {commit[:9]}, and it's {found}. `tools/recorder/record-all red-plain` builds it.")
    return ROOT / ".rust/red-plain/target/release/red"
