"""Small, valid Mermaid diagrams as people write them. The originals' own examples hardly have any of this size.

Usage, from the root of the repository:
    python3 tools/recorder/merman/ordinary_cases.py [COUNT] \
        | cargo run --release --manifest-path tools/recorder/merman/Cargo.toml -- record-jsonl \
        > pkg/merman/fixtures/ordinary.jsonl

COUNT is how many of each kind, 100 in the repository. More of them start with the same ones.
"""
import json
import random
import sys

SEED = 20261231
PROFILES = {"flowchart": ("Auto", "Adaptive"), "sequence": ("Auto", "Strict"), "state": ("Standard", "Adaptive")}

WORDS = """Start Parse Validate Save Done Load config Retry Fetch user Render page Cache Queue Worker Send mail API gateway
Database Auth Log error Client Server Check input Build Test Deploy Review Merge""".split()
LABELS = ["yes", "no", "ok", "error", "retry", "on failure", "200", "cache hit", "next"]
SHAPES = [("[", "]")] * 5 + [("(", ")"), ("{", "}"), ("([", "])"), ("((", "))"), ("[(", ")]")]


def words(rng):
    return " ".join(rng.sample(WORDS, rng.choice([1, 1, 1, 2, 2, 3])))


def edges(rng, count, extra):
    """A tree over all boxes, and a few edges more, which can go back or connect the same two again."""
    tree = [(rng.randrange(i), i) for i in range(1, count)]
    return tree + [tuple(rng.sample(range(count), 2)) for _ in range(extra)]


def label(rng, chance, text):
    return text.format(rng.choice(LABELS)) if rng.random() < chance else ""


def flowchart(rng, grouped=False):
    names = [chr(65 + i) for i in range(rng.randrange(3, 9))]
    lines = ["flowchart " + rng.choice(["TD", "TD", "LR", "LR", "BT", "RL"])]
    for name in names:
        opening, closing = rng.choice(SHAPES)
        lines.append(f"  {name}{opening}{words(rng)}{closing}")
    for a, b in edges(rng, len(names), rng.choice([0, 0, 1, 2])):
        arrow = rng.choice(["-->", "-->", "-->", "-.->", "==>", "---"])
        lines.append(f"  {names[a]} {arrow}{label(rng, 0.25, '|{}|')} {names[b]}")
    if grouped:
        members = rng.sample(names, rng.randrange(1, len(names)))
        lines += [f"  subgraph {rng.choice(WORDS)}", *(f"    {name}" for name in members), "  end"]
    return lines


def class_diagram(rng):
    names = rng.sample("Animal Dog Cat Owner House Engine Car Wheel Shape Circle".split(), rng.randrange(2, 6))
    members = ["String name", "int age", "run()", "stop() bool", "List~Item~ items"]
    lines = ["classDiagram"]
    for name in names:
        if rng.random() < 0.6:
            body = [f"    {rng.choice('+-#')}{member}" for member in rng.sample(members, rng.randrange(1, 4))]
            lines += [f"  class {name} {{", *body, "  }"]
        else:
            lines.append(f"  class {name}")
    for a, b in edges(rng, len(names), rng.choice([0, 0, 1])):
        arrow = rng.choice(["<|--", "*--", "o--", "-->", "..>", "--"])
        lines.append(f"  {names[a]} {arrow} {names[b]}{label(rng, 0.4, ' : {}')}")
    return lines


def state(rng):
    names = rng.sample("Idle Running Paused Failed Done Waiting Ready".split(), rng.randrange(2, 6))
    lines = ["stateDiagram-v2", f"  [*] --> {names[0]}"]
    for a, b in edges(rng, len(names), rng.choice([0, 1, 1])):
        lines.append(f"  {names[a]} --> {names[b]}{label(rng, 0.5, ' : {}')}")
    if rng.random() < 0.7:
        lines.append(f"  {names[-1]} --> [*]")
    return lines


def er(rng):
    names = rng.sample("CUSTOMER ORDER ITEM PRODUCT INVOICE ADDRESS".split(), rng.randrange(2, 6))
    fields = ["int id PK", "string name", "date created", "int owner_id FK"]
    lines = ["erDiagram"]
    for a, b in edges(rng, len(names), rng.choice([0, 0, 1])):
        ends = rng.choice(["||--o{", "}|..|{", "||--||", "}o--||"])
        lines.append(f"  {names[a]} {ends} {names[b]} : {rng.choice(['places', 'has', 'contains', 'uses'])}")
    for name in names:
        if rng.random() < 0.5:
            lines += [f"  {name} {{", *(f"    {field}" for field in rng.sample(fields, rng.randrange(1, 4))), "  }"]
    return lines


def sequence(rng):
    names = rng.sample("Alice Bob Server Database Browser".split(), rng.randrange(2, 5))
    lines = ["sequenceDiagram"] + [f"  participant {name}" for name in names if rng.random() < 0.4]
    for _ in range(rng.randrange(2, 8)):
        arrow = rng.choice(["->>", "-->>", "->>", "-x", "-)"])
        lines.append(f"  {rng.choice(names)}{arrow}{rng.choice(names)}: {words(rng)}")
        if rng.random() < 0.15:
            lines.append(f"  Note {rng.choice(['over', 'left of', 'right of'])} {rng.choice(names)}: {words(rng)}")
    if rng.random() < 0.3:
        kind = rng.choice(["loop", "opt", "alt"])
        lines += [f"  {kind} {words(rng)}", f"  {names[0]}->>{names[1]}: {words(rng)}"]
        if kind == "alt":
            lines += [f"  else {words(rng)}", f"  {names[1]}->>{names[0]}: no"]
        lines.append("  end")
    return lines


def git_graph(rng):
    lines, branches, current = ["gitGraph", "  commit"], ["main"], "main"
    for _ in range(rng.randrange(3, 9)):
        chance = rng.random()
        if 0.5 <= chance < 0.7 and len(branches) < 4:
            current = f"feat{len(branches)}"
            branches.append(current)
            lines += [f"  branch {current}", "  commit"]
        elif chance >= 0.7 and current != "main":
            lines += ["  checkout main", f"  merge {current}"]
            current = "main"
        else:
            name = f' id: "{rng.choice(WORDS)}{rng.randrange(99)}"' if rng.random() < 0.4 else ""
            lines.append(f"  commit{name}")
    return lines


KINDS = [("flowchart", "flowchart", flowchart), ("grouped", "flowchart", lambda rng: flowchart(rng, True)),
         ("class", "class", class_diagram), ("state", "state", state), ("er", "er", er),
         ("sequence", "sequence", sequence), ("git", "git_graph", git_graph)]

for name, family, make in KINDS:
    layout, presentation = PROFILES.get(family, ("Standard", "Strict"))
    for number in range(int(sys.argv[1]) if len(sys.argv) > 1 else 100):
        body = "\n".join(make(random.Random(f"{SEED} {name} {number}")))
        print(json.dumps({"name": f"{name}_{number}", "family": family, "body": body, "width": 100, "ascii": False,
                          "layout_profile": layout, "graph_presentation": presentation}, ensure_ascii=False))
