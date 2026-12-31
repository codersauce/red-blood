"""red's own benchmarks, for one editor. red/speed.json has Rust red's numbers, which only show roughly what to expect."""
import fcntl
import json
import os
import pty
import re
import select
import signal
import statistics
import struct
import subprocess
import sys
import tempfile
import termios
import time
from pathlib import Path

import no_browser  # The program of this file runs with our PATH.

from .files import RED

ROOT = Path(__file__).resolve().parents[2]
SCRIPTS = RED / "scripts"
ROUNDS = 3
PARTS = ["typing", "search", "picker", "startup", "scroll", "replay"]

# From docs/performance.md: how much slower or bigger it may be, and the most it may take.
LIMITS = {"startup ms": (1.25, None), "scroll event p95 us": (1.2, 16000), "typing event p95 us": (None, 16000),
          "search event p95 us": (None, 16000), "picker event p95 us": (None, 16000), "scroll output KiB": (1.25, None)}


def run_all(binary, only, save, against):
    """Prints the numbers. Returns whether they break a limit."""
    rounds = [measure(binary, only) for _ in range(ROUNDS)]
    numbers = {name: round(statistics.median(each[name] for each in rounds), 1) for name in rounds[0]}
    other = json.loads(against.read_text()) if against else {}
    broken = False
    for name, number in numbers.items():
        spread = " ".join(f"{each[name]:g}" for each in rounds)
        note = f"  Rust red {other[name]:g}" if name in other else ""
        times, most = LIMITS.get(name, (None, None))
        if (most and number > most) or (times and name in other and number > times * other[name]):
            note, broken = note + "  TOO SLOW", True
        print(f"{name:<28}{number:>10g}   ({spread}){note}")
    if save:
        save.write_text(json.dumps(numbers, indent=2) + "\n")
    return broken


def measure(binary, only):
    """One round of the chosen benchmarks."""
    numbers = {}
    for scenario in [part for part in ("typing", "search", "picker") if part in only]:
        cycles = {"typing": 200, "search": 15, "picker": 15}[scenario]
        text = run("interaction_bench.py", "--binary", binary, scenario, "--cycles", cycles)
        numbers[f"{scenario} event p50 us"], numbers[f"{scenario} event p95 us"] = percentiles(text, "event")
    if "startup" in only:
        numbers["startup ms"] = statistics.median(startup(binary) for _ in range(5))
    if "scroll" in only:
        with tempfile.TemporaryDirectory() as folder:
            run("keyboard_scroll_bench.py", "--binary", binary, "--layout", "editor", "--phases", "down", "--delay-ms", 10,
                "--output", Path(folder) / "scroll")
            numbers |= scrolling(Path(folder) / "scroll")
    if "replay" not in only:
        return numbers
    replay = [json.loads(line) for line in run("edit_replay_bench.py", "--binary", binary).splitlines() if line.startswith("{")]
    for case in replay:
        numbers[f"replay {case['scenario']} ms"] = case["event_ms"]
    return numbers


def startup(binary):
    """Milliseconds until the file is on the screen. red asks the terminal which keys it knows, and waits up to two
    seconds. The benchmarks above never answer that, so this has a terminal of its own that does."""
    with tempfile.TemporaryDirectory() as home:
        folder = Path(home, "red")
        folder.mkdir()
        Path(home, "red-blood").symlink_to("red")  # the port's own folder until the release
        (folder / "config.toml").write_text("show_whats_new = false\nfetch_release_notes = false\n")
        began = time.monotonic()
        child, terminal = pty.fork()
        if child == 0:
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 50, 120, 0, 0))
            os.environ.update(XDG_CONFIG_HOME=home, TERM="xterm-256color")
            os.execv(binary, [str(binary), "--root", str(RED), "--config-override", "lsp.enabled = false",
                              str(RED / "src/editor.rs")])
        seen = b""
        try:
            while b"Central" not in seen:
                if not select.select([terminal], [], [], 10)[0]:
                    raise SystemExit(f"{binary} showed nothing for 10 seconds")
                asked = b"\x1b[?u" in seen
                seen += os.read(terminal, 65536)
                if not asked and b"\x1b[?u" in seen:
                    os.write(terminal, b"\x1b[?0u\x1b[?1;2c")
            return (time.monotonic() - began) * 1000
        finally:
            os.kill(child, signal.SIGKILL)
            os.close(terminal)
            os.waitpid(child, 0)


def run(script, *arguments):
    done = subprocess.run([ROOT / "tools/limited", "--gb", "8", "--seconds", "120", "--", sys.executable, "-B", SCRIPTS / script,
                           *map(str, arguments)], cwd=RED, capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"{script} failed:\n{done.stdout[-1500:]}\n{done.stderr[-1500:]}")
    return done.stdout


def percentiles(text, label):
    fields = re.search(rf"^{label}\s+\d+\s+(\d+)\s+(\d+)", text, re.M)
    return float(fields.group(1)), float(fields.group(2))


def scrolling(folder):
    """While a key is held, Rust red's events leave out drawing, which it does afterwards. The port's include it. Only the
    processor time covers the same work in both."""
    down = json.loads((folder / "results.json").read_text())["down"]
    keys = down["timings"]["event key"]
    return {"scroll event p50 us": float(keys["p50_us"]), "scroll event p95 us": float(keys["p95_us"]),
            "scroll output KiB": down["output_bytes"] / 1024, "scroll processor ms": down["process_cpu_seconds"] * 1000}
