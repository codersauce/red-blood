"""What gets timed. Each scenario plays the same keys in both editors, and `measure` says from where on it counts."""
import dataclasses
import os
import re
import shlex
import sys
import time
import typing
from pathlib import Path

from .files import ACCENTS, BIG_RUST, BIG_TEXT, END, LETTERS, LONG_ACCENTS, LONG_LINES, LUA, MANY_SIGNS, MARKDOWN, RUST, SIGNS, TEXT
from .terminal import QUIET

TYPED = "let total = count + first_line(window) * 2; // the rest of it "
BLOCK = "if ready {\rwork(count);\rlet next = Some(1);\r}\r"  # one key at a time, so every line is unfinished for a while
WHEEL_DOWN = "\x1b[<65;40;20M"
ESCAPE = "\x1b"


@dataclasses.dataclass
class Scenario:
    title: str
    play: typing.Callable
    runs: int = 1  # how often one round plays it, for those with a single key to time
    spare: bool = False  # only with --spare, to see whether gains also hold where nobody looked
    terminal: bool = False  # only with --terminals, because both editors need a build that has them
    timed: bool = True  # False if there's no key whose time could be measured


def start(*arguments, plugins=True):
    def play(editor):
        editor.measure()
        editor.open(*arguments, plugins=plugins)
    return play


def start_again(*arguments):
    """A start in a home that's already in use. In an empty one, the editor has to create its folders first."""
    def play(editor):
        editor.open(*arguments)
        editor.leave()
        editor.measure()
        editor.open(*arguments)
    return play


def start_and_move(file):
    """Presses `j` as soon as the text is there, and counts from the start until that's answered, as one time."""
    def play(editor):
        editor.measure()
        editor.open(file, wait=0)
        editor.press("j", quiet=0.4)
        editor.first, editor.done = [sum(editor.first)], [sum(editor.done)]
    return play


def start_and_jump(editor):
    """Presses `G` as soon as the text is there, in a home that's already in use, and counts from the start until the last
    line is on the screen. Other pictures, such as those of plugins, don't count."""
    editor.open(SIGNS)
    editor.leave()
    editor.measure()
    editor.open(SIGNS, wait=0)
    editor.press_until("G", DONE)
    editor.first, editor.done = [sum(editor.first)], [sum(editor.done)]


def keys(file, before, presses, plugins=True, quiet=QUIET):
    """Opens a file, presses some keys that don't count, and then times each of the others.

    What comes more than `quiet` seconds after the last picture doesn't count, such as a late list of suggestions."""
    def play(editor):
        editor.open(file, plugins=plugins)
        for each in before:
            editor.press(each, quiet=0.2)
        editor.measure()
        for each in presses:
            editor.press(each, quiet=quiet)
        editor.rest(0.2)
    return play


def paste(editor):
    editor.open(TEXT)
    text = "one more line of text to paste, with a word or two\r" * 20_000  # 1 MB
    editor.press("Go", quiet=0.2)
    editor.measure()
    editor.press(f"\x1b[200~{text}\x1b[201~", quiet=0.3)
    editor.press(ESCAPE, quiet=0.2)
    for each in ("u", "U", "u"):
        editor.press(each, quiet=0.2)


def idle(editor):
    editor.open(RUST)
    editor.rest(1)
    editor.measure()
    editor.rest(4)


def jump(editor):
    """Both editors save a snapshot of the session every 5 seconds. The jumps fit in the time after one."""
    editor.open(BIG_TEXT)
    editor.press("G", quiet=0.2)
    editor.rest(5.5)
    editor.settle()
    editor.measure()
    for each in ["gg", "50%", "gg", "300000G", "G", "1G", "G"] * 2:
        editor.press(each)


def snapshots(editor):
    """12.5 seconds with a change in each, enough for two snapshots but not for a third."""
    editor.open(BIG_TEXT)
    editor.measure()
    for _ in range(12):
        editor.press("x")
        editor.rest(1 - (time.perf_counter() - editor.began))
    editor.rest(0.5)


def quit_editor(editor):
    editor.open(RUST)
    editor.press(":qa!", quiet=0.2)
    editor.measure()
    editor.quit("\r")


def git_screen(editor):
    editor.open(RUST)
    editor.measure()
    editor.press(":GitDashboard\r", quiet=0.5)
    for key in "j" * 25 + "k" * 15:  # the list has 30 files, and the selected one's changes load a moment later
        editor.press(key)
    editor.press("j", quiet=0.5)


def detached(presses, rest=0.0):
    def play(editor):
        editor.open("--detach=s", RUST, wait=0.6)
        editor.find_owner("s")
        editor.press("20G", quiet=0.2)
        if rest:
            editor.rest(1)
        editor.measure()
        for each in presses:
            editor.press(each)
        editor.rest(rest)
    return play


PRINTER = f":terminal {shlex.quote(sys.executable)} {shlex.quote(str(Path(__file__).with_name('printer.py')))}"
DONE = re.compile(END.encode())
ANY_LETTER = re.compile("|".join(LETTERS).encode())


def beside_a_printing_program(file, press):
    """Splits the window, lets a program print in the lower one, and returns to the text above. With both editors, the
    same four seconds of output count, however fast they answer."""
    def play(editor):
        editor.open(file)
        editor.press("1000G", quiet=0.2)
        editor.press_until(f"{PRINTER} steady\r", re.compile(rb"Compiling"))
        editor.rest(0.5)
        os.write(editor.terminal, b"\x17w")  # back to the text
        editor.rest(0.5)
        press(editor)
    return play


def type_letters(editor):
    os.write(editor.terminal, b"o")
    editor.rest(0.3)
    editor.measure()
    began = time.perf_counter()
    for number, letter in enumerate(LETTERS):
        editor.press_until(" " * (number % 6 == 5) + letter, re.compile(letter.encode()))
        editor.rest(0.02)
    editor.rest(began + 4 - time.perf_counter())


def scroll_lines(editor):
    """Each `j` at the end of the window moves every line up, and so draws every line's letter."""
    os.write(editor.terminal, b"40j")
    editor.rest(0.5)
    editor.measure()
    began = time.perf_counter()
    for _ in range(80):
        editor.press_until("j", ANY_LETTER)
        editor.rest(0.02)
    editor.rest(began + 4 - time.perf_counter())


def print_much(editor):
    editor.open(TEXT)
    editor.measure()
    editor.press_until(f"{PRINTER} 20\r", DONE, most=120)


def open_terminal(editor):
    editor.open(TEXT)
    editor.measure()
    editor.press_until(":terminal printf '\\302\\247'\r", DONE)


def idle_terminal(editor):
    print_much(editor)
    editor.settle()
    editor.measure()
    editor.rest(4)


def search(word, times):
    """Types a search letter by letter, and takes it back. The matches change with every key."""
    return ["/", *(list(word) + ["\x7f"] * (len(word) - 1) + list(word[1:]) + ["\r", "n", "n", "N"] + ["/"]) * times][:-1]


SCENARIOS = {
    "start-empty": Scenario("Start without a file", start(), runs=3),
    "start-text": Scenario("Start with a text file", start(TEXT), runs=3),
    "start-again-empty": Scenario("Start without a file, for the second time", start_again(), runs=3),
    "start-again-text": Scenario("Start with a text file, for the second time", start_again(TEXT), runs=3),
    "start-rust": Scenario("Start with a Rust file", start(RUST), runs=3),
    "start-bare": Scenario("Start with a Rust file, no plugins", start(RUST, plugins=False), runs=3),
    "start-big": Scenario("Start with 60 MB of text", start(BIG_TEXT), runs=2),
    "start-move": Scenario("Start with a text file and move at once", start_and_move(TEXT), runs=3),
    "start-again-key": Scenario("Start for the second time and jump to the end at once", start_and_jump, runs=3),
    "start-big-move": Scenario("Start with 60 MB of text and move at once", start_and_move(BIG_TEXT), runs=3),
    "type-text": Scenario("Type in a text file", keys(TEXT, ["100G", "o"], TYPED * 2)),
    "type-rust": Scenario("Type in a Rust file", keys(RUST, ["100G", "o"], TYPED * 2)),
    "type-block": Scenario("Type whole blocks in a Rust file", keys(RUST, ["100G", "o"], BLOCK * 3)),
    "type-markdown": Scenario("Type in a Markdown file", keys(MARKDOWN, ["100G", "o"], TYPED * 2)),
    "wrapped": Scenario("Move and type in long wrapped lines", keys(LONG_LINES, ["1000Gzz"], [*"jkwwwwbb" * 8, "o", *TYPED])),
    "type-accents": Scenario("Type in a text file with an é in each line", keys(ACCENTS, ["100G", "o"], TYPED * 2)),
    "words-accents": Scenario("Move by words in a very long line with é, 漢 and 👋", keys(LONG_ACCENTS, ["5G"], [*"wwwwwwwweeeebbbbbb" * 2, "$", "b", "b", "0", "50w", "20b"])),
    "search-rust": Scenario("Search in a Rust file", keys(RUST, ["jgg"], search("window", 3))),
    "search-big": Scenario("Search in 2 MB of Rust", keys(BIG_RUST, ["jgg"], search("self", 3))),
    "picker": Scenario("Find a file by its name", keys(RUST, [], ["\x10", *"srceditor", *["\x7f"] * 4, *"dit", "\x0e", "\x0e", "\x10", ESCAPE])),
    "scroll-rust": Scenario("Scroll a Rust file with j", keys(RUST, ["60G"], ["j"] * 150)),
    "scroll-markdown": Scenario("Scroll Markdown with the wheel", keys(MARKDOWN, ["100G"], [WHEEL_DOWN] * 100)),
    "pages": Scenario("Half pages through 2 MB of Rust", keys(BIG_RUST, ["jgg"], ["\x04"] * 60 + ["\x15"] * 20)),
    "jump-big": Scenario("Jump around in 60 MB of text", jump),
    "snapshots": Scenario("Save the session twice with 60 MB of text", snapshots),
    "undo": Scenario("Delete, undo and redo in 2 MB of Rust", keys(BIG_RUST, ["2000G"], ["dd"] * 25 + ["u"] * 25 + ["U"] * 25)),
    "paste": Scenario("Paste 1 MB, undo and redo it", paste),
    "git-screen": Scenario("Open the Git screen and move in it", git_screen),
    "detached": Scenario("Move and scroll in a detached session", detached(["j"] * 80 + ["\x04", "\x15"] * 10)),
    "idle": Scenario("Four seconds without a key", idle, timed=False),
    "idle-detached": Scenario("The same in a detached session", detached([], rest=4), timed=False),
    "quit": Scenario("Quit", quit_editor, runs=3),
    "terminal-open": Scenario("Open a terminal with a short command", open_terminal, runs=3, terminal=True),
    "terminal-print": Scenario("Print 20 MB in a terminal", print_much, terminal=True),
    "terminal-type": Scenario("Type beside a program that prints", beside_a_printing_program(TEXT, type_letters), terminal=True),
    "terminal-scroll": Scenario("Scroll with j beside a program that prints", beside_a_printing_program(SIGNS, scroll_lines), terminal=True),
    "terminal-idle": Scenario("Four seconds without a key beside 10,000 lines of output", idle_terminal, terminal=True, timed=False),
    # Each key keeps the cursor far to the right, where red has to count nearly all of the line.
    "spare-line-end": Scenario("Move and type at the end of a very long line with é, 漢 and 👋",
        keys(LONG_ACCENTS, ["5G", "$"], [*"hhhhllllbbbbwww" * 2, "A", *"some words"], quiet=0.1), spare=True),  # with a late picture
    "spare-type-signs": Scenario("Type in a text file with many Chinese characters and emoji",
        keys(MANY_SIGNS, ["100G", "o"], TYPED, quiet=0.1), spare=True),  # the suggestions come 25 to 35 ms after a letter
    "spare-start-lua": Scenario("Start with a Lua file", start(LUA), runs=3, spare=True),
    "spare-type-lua": Scenario("Type in a Lua file", keys(LUA, ["50G", "o"], "local name = other.value "), spare=True),
    "spare-select": Scenario("Select lines and words", keys(RUST, ["300G"], ["v", *"wwwwjjjjjjjjbbbb", ESCAPE, "V", *"jjjjjjjjjjkkkk", ESCAPE]), spare=True),
    "spare-macro": Scenario("Repeat a macro", keys(RUST, ["300G", "qaA;", ESCAPE, "jq"], ["40@a", "u", "10@a", "."]), spare=True),
    "spare-replace": Scenario("Replace in the whole file", keys(RUST, ["jgg"], [":%s/window/frame/g\r", "u", ":%s/self/this/g\r", "u"]), spare=True),
    "spare-split": Scenario("Scroll in one of two windows", keys(RUST, [":vsplit\r", "60G"], ["j"] * 60 + ["\x04"] * 10), spare=True),
    # Both windows show the same file, far apart. Each needs its own colors after every letter.
    "spare-split-type": Scenario("Type in one of two windows", keys(RUST, [":vsplit\r", "100G", "o"], TYPED), spare=True),
    "spare-split-big": Scenario("Type and scroll in one of two windows with 2 MB of Rust",
        keys(BIG_RUST, [":vsplit\r", "20000G", "o"], [*TYPED[:30], ESCAPE, *["j"] * 60]), spare=True),
}
