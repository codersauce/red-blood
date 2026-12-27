"""What the trials of tools/check-older share: a home for one trial, and how red is started and read in it."""
import importlib.machinery
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def load(name):
    """A tool next to this file, whose name isn't one that `import` takes."""
    loader = importlib.machinery.SourceFileLoader(name.replace("-", "_"), str(Path(__file__).resolve().parent / name))
    module = importlib.util.module_from_spec(importlib.util.spec_from_loader(loader.name, loader))
    sys.modules[loader.name] = module
    loader.exec_module(module)
    return module


crash_files = load("crash-files")
crash_red = crash_files.crash_red
check_sessions = load("check-sessions")
ESCAPE = crash_red.SENT["Escape"]
MORE_CONFIG = '\n[updates]\nmode = "off"\n[terminal]\nshell = "/bin/sh"\n'


class Home:
    """An empty home, which is gone after the trial, with every red that still runs in it."""

    def __init__(self, with_reader=False):
        self.path = Path(tempfile.mkdtemp(prefix="older-")).resolve()
        self.windows, self.copies = [], 0
        if with_reader:  # Then crash_files.User can read every open text.
            crash_files.prepare(self.path)
        else:
            _, self.file = crash_red.empty_home(self.path, completion=False)
        self.config = self.path / ".config/red"
        self.folder = self.path / "folder"
        with open(self.config / "config.toml", "a") as file:
            file.write(MORE_CONFIG)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        for window in self.windows:
            if not window.ended:
                window.end()
        shutil.rmtree(self.path, ignore_errors=True)

    def open(self, program, *args):
        """Starts red, which may also refuse to."""
        window = crash_red.Window(str(program), self.path, *args)
        window.ended = False
        self.windows.append(window)
        return window

    def start(self, program, *args):
        window = self.open(program, *args)
        assert window.wait_for(rb"NORMAL"), f"{shown(args)} doesn't start: {screen(window)}"
        window.read(0.9)
        return window

    def text(self, window):
        """The text in the window, as red itself writes it into another file."""
        self.copies += 1
        window.seen = b""
        return crash_red.written(window, self.path / f"copy-{self.copies}", ESCAPE)

    def latest(self):
        """The newest snapshot of all sessions in here."""
        return max((self.config / "sessions").glob("*/latest.json"), key=lambda path: path.stat().st_mtime_ns)

    def number(self):
        """What the newest snapshot's journal block says about its form, or 0 without such a block."""
        return json.loads(self.latest().read_text()).get("red-blood.journal", {}).get("version", 0)

    def user(self, window):
        user = crash_files.User(self.path, crash_files.random.Random(1), False)
        user.window = window
        return user


def shown(args):
    return " ".join(["red", *(Path(arg).name if "/" in arg else arg for arg in args)])


def screen(window, length=300):
    return repr(" ".join(crash_files.plain(window.seen).split())[-length:])


def end(window, sign=None):
    window.ended = True
    return window.end(sign)


def quits(window, keys=":qa!\r"):
    window.type(ESCAPE + keys)
    status = end(window)
    assert status == 0, f"{keys.strip()} ends with status {status}: {screen(window)}"


def until(condition, what, window=None, seconds=8):
    limit = time.time() + seconds
    while not condition():
        assert time.time() < limit, f"{what}{f': {screen(window)}' if window else ''}"
        window.read(0.05) if window else time.sleep(0.05)


def running(word):
    """The programs with this word in their command line."""
    listed = subprocess.run(["ps", "-Ao", "pid=,args="], capture_output=True, text=True).stdout.splitlines()
    return [int(line.split()[0]) for line in listed if word in line and int(line.split()[0]) != os.getpid()]
