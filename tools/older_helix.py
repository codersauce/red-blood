"""Trials of tools/check-older: Helix mode and Mermaid diagrams, and then back to a version that has neither.

The new version opens two files in two windows, in Helix mode, with diagrams on and with a key that only Helix mode has. The
older one resumes the session, types and ends, and so on in turns. Each time, no text is lost, both windows are there,
preferences.json keeps what was in it, and nobody writes into config.toml. The older version starts in Vim mode and says that
it has no Helix mode. It ignores the setting for diagrams. An older version that has Helix mode itself is left out. From Port
syntax.
"""
import json
import random
import shutil
import signal

from older_home import ESCAPE, Home, crash_files, end, quits, screen

ENDINGS = {"it's killed": signal.SIGKILL, "it's asked to end": signal.SIGTERM, "its terminal is closed": signal.SIGHUP}
README = "# Plan\n\n```mermaid\ngraph LR\n  Start --> Finish\n```\n\nlast line é漢\n"
CODE = "fn main() {\n    work();\n}\n"
WORDS = "typed é漢"
PREFERENCES = {
    "command_history": ["markdown-mermaid", "sort -r", "w"], "search_history": ["needle"],
    "picker_history": {"files": ["main.rs"]}, "plugin_storage": {"somebody:words": {"a": [1, 2, None], "b": "é😀"}},
}


def has_helix(program):
    """Each version either has the names of Helix's commands, or the message that it can't do Helix mode."""
    content = program.path.read_bytes()
    has_it, says_no = b"FelixTypedCommand" in content, b"Helix mode is not available in this version" in content
    assert has_it != says_no, f"nothing shows whether {program.name} has Helix mode, so has_helix needs a new sign"
    return has_it


def left_out(new, back_to):
    """Why some versions have no trials here."""
    if not has_helix(new):
        return [f"no trials with Helix mode, because {new.name} doesn't have it"]
    return [f"no trials of the way back from Helix mode with {older.name}, because it has Helix mode, too"
            for older in back_to if has_helix(older)]


def trials(new, back_to, refusing):
    if not has_helix(new):
        return
    for older in back_to:
        if has_helix(older):
            continue
        name = f"Helix mode in {new.name}, then {older.name}, in turns"
        for ending, sign in ENDINGS.items():
            yield f"{name}: {ending}", back_and_forth, (new, older, sign, True)
        yield f"{name}: no setting for diagrams", back_and_forth, (new, older, signal.SIGKILL, False)
        yield f"{name}: only starts and quits", settings_stay, (new, older)


class Reader(crash_files.User):
    """In Helix mode, red has no keys of the user's own, so the plugin's command gets typed."""

    def ask_for_texts(self):
        folder = self.home / "texts"
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir()
        self.window.type(f"{ESCAPE}:WriteTexts\r")


class Work:
    """Two files, what has to be in them, and the settings."""

    def __init__(self, home, new, diagrams=True):
        self.home, self.new = home, new
        self.config, self.preferences = home.config / "config.toml", home.config / "preferences.json"
        settings, keys = self.config.read_text(), "[keys.normal]\n"
        assert settings.count(keys) == 1, "the settings have no place for a key"
        self.config.write_text('editing_model = "helix"\n' + ("markdown_mermaid = true\n" if diagrams else "")
                               + settings.replace(keys, f'{keys}"Ctrl-y" = "FelixToggleComments"\n'))
        self.settings = self.config.read_bytes()
        self.preferences.write_text(json.dumps(json.loads(self.preferences.read_text()) | PREFERENCES))
        self.readme, self.code = home.folder / "README.md", home.folder / "main.rs"
        self.on_disk = {self.readme: README, self.code: CODE}
        for path, text in self.on_disk.items():
            path.write_text(text)
        self.texts = dict(self.on_disk)

    def start(self, program, *args):
        window = self.home.open(program.path, *args)
        mode = rb"\bNOR\b" if program == self.new else rb"NORMAL"
        assert window.wait_for(mode), f"{program.name} doesn't start, or in another mode: {screen(window)}"
        window.read(1.2)
        if program != self.new:
            said = " ".join(crash_files.plain(window.seen).split())
            assert "config-diagnostics" in said, f"{program.name} says nothing about unknown settings: {screen(window)}"
        return window

    def add_line(self, window, path, words):
        """A new first line. These keys do the same in Vim and in Helix mode."""
        for keys in (f"{ESCAPE}:e {path}\r", "ggO", words, ESCAPE):
            window.type(keys)
            window.read(0.3)
        self.texts[path] = f"{words}\n{self.texts[path]}"

    def check(self, window, who):
        user = Reader(self.home.path, random.Random(1), False)
        user.window = window
        found = {text.path: text.words for text in user.open_texts(who)}
        for path, text in self.texts.items():
            assert found.get(str(path)) == text, f"{who}: {path.name} is {found.get(str(path))!r}, not {text!r}"
        on_disk = {path: path.read_text() for path in self.on_disk}
        assert on_disk == self.on_disk, f"{who}: the files changed without a save: {on_disk}"

    def check_settings(self, who):
        assert self.config.read_bytes() == self.settings, f"{who} changed config.toml: {self.config.read_text()}"
        now = json.loads(self.preferences.read_text())
        for name, value in PREFERENCES.items():
            if isinstance(value, dict):  # Red's own plugins add theirs.
                same = all(now.get(name, {}).get(key) == kept for key, kept in value.items())
            else:
                same = all(entry in now.get(name, []) for entry in value)
            assert same, f"{who}: {name} in preferences.json is now {now.get(name)}"

    def leave(self, window, sign, who):
        window.read(2.2)  # Until red has written a snapshot.
        end(window, sign)
        layout = json.loads(self.home.latest().read_text())["window_layout"]
        assert (count := windows_in(layout["root"])) == 2, f"{who}: the session has {count} windows: {layout}"
        self.check_settings(who)


def windows_in(node):
    return 1 if node["kind"] == "window" else windows_in(node["left"]) + windows_in(node["right"])


def back_and_forth(new, older, sign, diagrams):
    with Home(with_reader=True) as home:
        work = Work(home, new, diagrams)
        window = work.start(new, str(work.readme))
        shown = crash_files.plain(window.seen)
        assert ("┌" in shown) == diagrams, f"a diagram {'does not show' if diagrams else 'shows'}: {screen(window)}"
        assert diagrams or "Start --> Finish" in shown, f"the diagram's source doesn't show: {screen(window)}"
        window.type(":vsplit\r")
        window.read(0.4)
        if diagrams:
            window.type(":markdown-mermaid\r")  # Off in this window only.
            window.read(0.3)
        work.add_line(window, work.code, "use typed;")
        work.add_line(window, work.readme, WORDS)
        window.type("gll")  # Onto the line break, where the cursor can't stand in Vim's Normal mode.
        work.leave(window, sign, new.name)
        saved = json.loads(home.latest().read_text())["buffers"]
        column, = [text["cursor_x"] for text in saved if text["path"] == str(work.readme)]
        assert column == len(WORDS), f"the cursor is in column {column}, not on the line break"

        for number, program in enumerate((older, new, older)):
            who = f"start {number + 2}, {program.name}"
            window = work.start(program, "--resume")
            work.check(window, f"{who}, resumed")
            if number == 0:
                window.type(f"aZ{ESCAPE}")
                window.read(0.3)
                work.texts[work.readme] = work.texts[work.readme].replace(f"{WORDS}\n", f"{WORDS}Z\n")
                work.check(window, f"{who}, after `a` where the cursor was")
            work.add_line(window, work.readme, f"line {number}")
            work.add_line(window, work.code, f"use line_{number};")
            work.check(window, f"{who}, after typing")
            work.leave(window, sign, who)

        window = work.start(new, "--resume")
        work.check(window, "at the end")
        quits(window)
        work.check_settings("at the end")


def settings_stay(new, older):
    with Home(with_reader=True) as home:
        work = Work(home, new)
        for program in (new, older, new, older):
            quits(work.start(program, str(work.readme)))
            work.check_settings(program.name)
