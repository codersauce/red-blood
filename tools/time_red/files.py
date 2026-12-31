"""The files that both editors open: a copy of red's own source as a Git repository, and some generated ones."""
import random
import subprocess
from pathlib import Path

RED = Path(__file__).resolve().parents[2] / ".rust/red-plain"
if not RED.exists():  # a worktree uses the copy of the main one
    common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], cwd=Path(__file__).parent,
                            capture_output=True, text=True, check=True).stdout.strip()
    RED = Path(common).parent / ".rust/red-plain"

RUST = "src/window.rs"  # 2,644 lines
BIG_RUST = "src/editor.rs"  # 51,558 lines, 2 MB
LUA = "plugins/git/dashboard.lua"
MARKDOWN = "guide.md"  # 6,000 lines, with tables, lists and code
TEXT = "notes.txt"  # 5,000 lines
LONG_LINES = "letters.txt"  # 2,000 paragraphs, each a single line that takes several rows
ACCENTS = "accents.txt"  # 5,000 lines with one é in each, as in most languages
MANY_SIGNS = "many-signs.txt"  # 5,000 lines with Chinese characters and an emoji after every third word
LONG_ACCENTS = "long-accents.txt"  # 20 lines of about 29,000 characters, with accents, Chinese characters and emoji
BIG_TEXT = "big.txt"  # 60 MB
SIGNS = "signs.txt"  # 3,000 lines, and each begins with another letter than its neighbours. ASCII has none of them.
LETTERS = "".join(map(chr, range(0x100, 0x130)))
END = "\u00a7"  # only the last line of SIGNS has it, and what a program prints when it's done
WORDS = ("the editor keeps every line of your text safe while you type and draws only what has changed on screen since "
         "the last key so that long files feel as quick as short ones").split()


def prepare(folder):
    """Fills an empty folder with the project. `cp -c` shares the blocks with the original, so it takes no space."""
    for name in ("src", "docs", "plugins", "tests", "crates", "README.md", "Cargo.toml"):
        subprocess.run(["/bin/cp", "-cR", str(RED / name), str(folder / name)], check=True)
    chance = random.Random(1)
    (folder / TEXT).write_text("".join(prose(chance) for _ in range(5000)))
    (folder / MARKDOWN).write_text("".join(chapter(chance, number) for number in range(200)))
    other = random.Random(2)  # so that the files above and below stay the same
    (folder / LONG_LINES).write_text("".join(paragraph(other) for _ in range(2000)))
    (folder / SIGNS).write_text("".join(f"{LETTERS[number % len(LETTERS)]} {prose(other)}" for number in range(3000)) + f"{END} the end\n")
    accents = random.Random(3)
    (folder / ACCENTS).write_text("".join(prose(accents).replace(".", " café.") for _ in range(5000)))
    (folder / LONG_ACCENTS).write_text("".join(long_line(accents) for _ in range(20)))
    (folder / MANY_SIGNS).write_text("".join(signs(accents) for _ in range(5000)))
    with (folder / BIG_TEXT).open("w") as big:
        part = "".join(prose(chance) for _ in range(20_000))
        while big.tell() < 60e6:
            big.write(part)
    (folder / ".gitignore").write_text(f"{BIG_TEXT}\n{SIGNS}\n{ACCENTS}\n{LONG_ACCENTS}\n{MANY_SIGNS}\n")
    git = ["/usr/bin/git", "-c", "user.name=Speed", "-c", "user.email=speed@example.com", "-c", "core.fsmonitor=false"]
    for command in (["init", "-q", "-b", "main"], ["add", "."], ["commit", "-q", "-m", "All files"]):
        subprocess.run([*git, *command], cwd=folder, check=True)
    for path in sorted((folder / "docs").glob("*.md"))[:30]:  # something for the Git screen to show
        path.write_text(path.read_text().replace("\n", "\nOne more line.\n", 3))


def prose(chance):
    return " ".join(chance.choices(WORDS, k=chance.randint(4, 16))).capitalize() + ".\n"


def paragraph(chance):
    return " ".join(prose(chance).strip() for _ in range(chance.randint(4, 12))) + "\n"


def signs(chance):
    words = chance.choices(WORDS, k=18)
    return " ".join(word + " 漢字 👋" * (number % 3 == 0) for number, word in enumerate(words)) + "\n"


def long_line(chance):
    """Every third word has other characters behind it."""
    words = chance.choices(WORDS, k=4000)
    return " ".join(word + " é漢字 👋" * (number % 3 == 0) for number, word in enumerate(words)) + "\n"


def chapter(chance, number):
    """30 lines."""
    row = lambda: f"| {chance.choice(WORDS)} | `{chance.choice(WORDS)}` | {chance.randint(1, 900)} |\n"
    return (f"## Chapter {number}\n\n" + "".join(prose(chance) for _ in range(5))
            + f"\nSee [the {chance.choice(WORDS)}](https://example.com/{number}) and **{chance.choice(WORDS)}**.\n\n"
            + "| Name | Code | Count |\n|---|---|---:|\n" + "".join(row() for _ in range(5))
            + "\n- [ ] " + prose(chance) + "- [x] " + prose(chance) + "\n```rust\n"
            + f"fn chapter_{number}(count: usize) -> usize {{\n    count + {number}\n}}\n```\n\n" + prose(chance) + "\n\n")
