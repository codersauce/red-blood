"""An editor in a terminal of our own. Every key waits for the answer to the one before, so both editors draw equally often."""
import contextlib
import fcntl
import os
import pty
import re
import select
import shutil
import signal
import struct
import tempfile
import termios
import time
from pathlib import Path

from no_browser import SYSTEM_PATH
from red_version import NOTHING_NEW

from . import counters

ROWS, COLUMNS = 50, 120
FRAME_END = b"\x1b[?2026l"  # Both editors end each picture with it.
# What terminals answer at the start: the kind of terminal, the keyboard, and the size of a cell. Both editors wait for
# that, and each question needs its own answer, because the port asks one of them twice to know when all are in.
ANSWERS = {b"\x1b[c": b"\x1b[?62;22c", b"\x1b[?u": b"\x1b[?0u", b"\x1b[16t": b"\x1b[6;20;10t"}
QUESTION = re.compile(b"|".join(map(re.escape, ANSWERS)))
QUIET = 0.02  # Seconds without output after which a key's work counts as done.
CONFIG = """\
show_whats_new = false
fetch_release_notes = false
{top}
[updates]
mode = "off"
[clipboard]
enabled = false
[lsp]
enabled = false
"""
ALL_PLUGINS = ["agent", "barbecue", "buffer_picker", "cool_search", "fidget", "git", "indent_guides", "inlay_hints",
               "lsp_symbols", "neotree", "project_search", "session_restore", "theme_browser"]


class Editor:
    """One run of one editor, in an empty home. `measure` starts the counting, `finish` ends it."""

    def __init__(self, binary, folder, environment=None):
        self.binary, self.folder = binary, folder
        self.home = Path(tempfile.mkdtemp(prefix="r")).resolve()  # short, because a session's socket allows 103 characters
        self.environment = {"HOME": str(self.home), "PATH": SYSTEM_PATH, "TERM": "xterm-256color",
                            "COLORTERM": "truecolor", "SHELL": "/bin/sh", **(environment or {})}
        self.process = self.owner = None
        self.before = None
        self.output = 0
        self.memory = 0.0
        self.used = counters.Counters()
        self.first, self.done = [], []  # milliseconds until the first and the last picture after each key

    # --- Running it ---

    def open(self, *arguments, plugins=True, wait=0.4):
        """Starts the editor. The time until the first picture and the last one count like those of a key."""
        self.write_config(plugins)
        self.run([*arguments])
        self.answer_to(None, quiet=wait, most=30)

    def write_config(self, plugins=True):
        folder = self.home / ".config/red"
        if folder.exists():
            return
        folder.mkdir(parents=True)
        (folder.parent / "red-blood").symlink_to("red")  # the port's own folder until the release
        (folder / "config.toml").write_text(CONFIG.format(top="" if plugins else f"disabled_plugins = {ALL_PLUGINS}"))
        (folder / "preferences.json").write_text(NOTHING_NEW)

    def run(self, arguments):
        self.seen = b""
        self.began = time.perf_counter()
        self.process, self.terminal = pty.fork()
        if self.process == 0:
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLUMNS, 0, 0))
            os.chdir(self.folder)
            os.execve(self.binary, [str(self.binary), *map(str, arguments)], self.environment)
        os.set_blocking(self.terminal, False)

    def press(self, keys, quiet=QUIET, most=20):
        """Presses keys that belong together, such as `gg`, and waits until the editor has drawn its last picture for them.

        Rust red draws one for the first key of `dd` already, and the port only the finished answer, so the first
        picture says little about them. What comes after the last one, such as a blinking cursor, doesn't count."""
        self.began = time.perf_counter()
        self.answer_to(keys if isinstance(keys, bytes) else keys.encode(), quiet, most)

    def press_until(self, keys, sign, most=20):
        """Presses keys and waits for the end of the first picture that shows `sign`, a pattern for bytes.

        For windows where a program keeps printing, because no picture there is the last one. The sign has to be
        something that only these keys can bring to the screen."""
        self.began = time.perf_counter()
        rest = memoryview(keys.encode())
        seen = b""
        while not (shown := sign.search(seen)) or FRAME_END not in seen[shown.end():]:
            if time.perf_counter() - self.began > most:
                raise SystemExit(f"{self.binary} didn't show {sign.pattern!r} within {most} seconds")
            readable, writable, _ = select.select([self.terminal], [self.terminal] if rest else [], [], 0.5)
            if writable:
                rest = rest[os.write(self.terminal, rest[:4096]):]
            if readable:
                data = self.read()
                if not data:
                    raise SystemExit(f"{self.binary} ended after {keys[:20]!r}")
                seen = (seen if shown else seen[-16:]) + data
        took = (time.perf_counter() - self.began) * 1000
        self.first.append(took)
        self.done.append(took)

    def answer_to(self, keys, quiet, most):
        first = done = last = None
        rest = memoryview(keys or b"")
        tail = b""  # what may be the beginning of a question, or of the picture's end
        while True:
            now = time.perf_counter()
            if first and not rest and now - last > quiet:
                break
            if now - self.began > most:
                raise SystemExit(f"{self.binary} gave no answer to {(keys or b'its start')[:20]!r} within {most} seconds")
            pause = quiet - (now - last) if first and not rest else 0.5
            readable, writable, _ = select.select([self.terminal], [self.terminal] if rest else [], [], max(pause, 0.0005))
            if writable:
                with contextlib.suppress(BlockingIOError):
                    rest = rest[os.write(self.terminal, rest[:4096]):]
            if readable:
                data = self.read()
                if not data:
                    raise SystemExit(f"{self.binary} ended after {(keys or b'its start')[:20]!r}")
                last = time.perf_counter()
                tail += data
                if not rest and FRAME_END in tail:
                    first, done = first or last, last
                asked = list(QUESTION.finditer(tail)) if keys is None else []
                for question in asked:
                    os.write(self.terminal, ANSWERS[question[0]])
                handled = max(asked[-1].end() if asked else 0, tail.rfind(FRAME_END) + 1)
                tail = tail[handled:][-16:]
        self.first.append((first - self.began) * 1000)
        self.done.append((done - self.began) * 1000)

    def read(self):
        try:
            data = os.read(self.terminal, 1 << 20)
        except OSError:
            return b""
        self.output += len(data)
        return data

    def rest(self, seconds):
        """Lets the editor do whatever it does while nobody types."""
        end = time.perf_counter() + seconds
        while (left := end - time.perf_counter()) > 0:
            if select.select([self.terminal], [], [], left)[0] and not self.read():
                raise SystemExit(f"{self.binary} ended while nobody typed")

    def settle(self):
        """Waits until the editor has finished what it does in the background."""
        busy = True
        while busy:
            before = self.count()
            self.rest(0.5)
            busy = (self.count() - before).processor_ms > 25

    def quit(self, keys):
        """Ends the editor. The time counts until the process is gone."""
        self.began = time.perf_counter()
        os.write(self.terminal, keys.encode())
        while not os.waitid(os.P_PID, self.process, os.WEXITED | os.WNOHANG | os.WNOWAIT):
            if select.select([self.terminal], [], [], 0.0005)[0]:
                self.read()
            if time.perf_counter() - self.began > 10:
                raise SystemExit(f"{self.binary} doesn't quit")
        took = (time.perf_counter() - self.began) * 1000
        self.first.append(took)
        self.done.append(took)

    def leave(self):
        """Ends the editor with `:q` and keeps its home, so that the next `open` starts where a user would."""
        self.quit(":q\r")
        os.close(self.terminal)
        os.waitpid(self.process, 0)
        self.process = None

    # --- Counting ---

    def measure(self):
        """Counting starts here. Before `open`, it includes the start."""
        self.before = self.count() if self.process else counters.Counters()
        self.output, self.first, self.done = 0, [], []

    def finish(self):
        self.used = self.count() - self.before

    def count(self):
        total = counters.Counters()
        for pid in filter(None, (self.process, self.owner)):
            each, memory = counters.read(pid)
            total += each
            self.memory = max(self.memory, memory)
        return total

    def find_owner(self, session):
        """The process that keeps a detached session."""
        self.owner = int((self.home / f".config/red/run/{session}.pid").read_text())

    def close(self):
        for pid in filter(None, (self.owner, self.process)):
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
        if self.process:
            os.close(self.terminal)
            os.waitpid(self.process, 0)
        shutil.rmtree(self.home, ignore_errors=True)
