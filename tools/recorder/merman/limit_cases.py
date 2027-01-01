"""Mermaid diagrams at the limits of merman: exactly at each limit, one above it, and with numbers no diagram needs.

Usage, from the root of the repository:
    python3 tools/recorder/merman/limit_cases.py \
        | cargo run --release --manifest-path tools/recorder/merman/Cargo.toml -- record-jsonl \
        > pkg/merman/fixtures/limits.jsonl
"""
import json

PROFILES = {"flowchart": ("Auto", "Adaptive"), "sequence": ("Auto", "Strict"), "state": ("Standard", "Adaptive")}


def case(name, family, body, width=80):
    layout, presentation = PROFILES.get(family, ("Standard", "Strict"))
    print(json.dumps({"name": name, "family": family, "body": body, "width": width, "ascii": False,
                      "layout_profile": layout, "graph_presentation": presentation}, ensure_ascii=False))


def many(prefix, count):
    return " & ".join(f"{prefix}{i}" for i in range(count))


def gantt(tasks, head=""):
    return f"gantt\ndateFormat YYYY-MM-DD\n{head}{tasks}\n"


# Edges, their length, and how deep things are inside of each other.
case("edges_5000", "flowchart", f"flowchart TD\n{many('a', 50)} --> {many('b', 100)}")
case("edges_5001", "flowchart", f"flowchart TD\n{many('a', 50)} --> {many('b', 100)}\nx --> y")
case("edges_60_by_60", "flowchart", f"flowchart TD\n{many('a', 60)} --> {many('b', 60)}")
case("edges_12_by_12", "flowchart", f"flowchart TD\n{many('a', 12)} --> {many('b', 12)}")
for dashes in (10, 11, 12, 13, 40):
    case(f"edge_with_{dashes}_dashes", "flowchart", f"flowchart LR\nA {'-' * dashes}> B")
for depth in (255, 256, 257):
    opening = "".join(f"subgraph s{i}\n" for i in range(depth))
    case(f"subgraphs_{depth}_deep", "flowchart", "flowchart TD\n" + opening + "A\n" + "end\n" * depth)
    opening = "".join(f"block:b{i}\n" for i in range(depth))
    case(f"blocks_{depth}_deep", "block", "block-beta\n" + opening + "A\n" + "end\n" * depth)

# Spaces and entries of a block diagram.
for count in (0, 1, 2, 15_998, 15_999, 16_000, 32_000, 32_001, 200_000, 200_001, 1_000_000, 99_999_999_999):
    case(f"block_space_{count}", "block", f"block-beta\nspace:{count}\na")
case("block_spaces_200000_together", "block", "block-beta\nspace:100000\nspace:100000")
case("block_spaces_200001_together", "block", "block-beta\nspace:100000\nspace:100001")
for number in ("0", "1", "3", "250000", "250001", "1000000000", "4294967296", "9007199254740993", "18446744073709551615",
               "18446744073709551616", "99999999999999999999999"):
    case(f"block_columns_{number}", "block", f"block-beta\ncolumns {number}\na b c")
    case(f"block_width_{number}", "block", f"block-beta\ncolumns 3\na:{number} b")

# One character of 4,096 bytes and one of 4,098. Each accent has two bytes.
for accents in (2047, 2048):
    case(f"character_with_{accents}_accents", "flowchart", "flowchart TD\nA[xe" + "\u0301" * accents + "]")

# One label for many edges. The text counts once for each of them.
for letters in (100, 1_000, 3_000, 6_000):
    case(f"label_of_{letters}_letters_on_1600_edges", "flowchart",
         f"flowchart TD\n{many('a', 40)} -->|{'x' * letters}| {many('b', 40)}")

# Dates and durations.
for amount in ("0d", "1d", "9000d", "10ms", "60s", "90m", "36h", "2M", "3y", "100000000d", "99999999999999999d", "999999999999999999y", "1" + "0" * 100 + "d",
               "0.5d", "1.5w", "8640000000000000ms", "8640000000000001ms"):
    case(f"gantt_lasts_{amount[:22]}", "gantt", gantt(f"A :a, 2026-01-01, {amount}"))
for date in ("0001-01-01", "0000-01-01", "9999-12-31", "10000-01-01", "275760-09-13", "9223372036854775807-01-01",
             "2026-02-29", "2024-02-29", "2026-13-01", "2026-00-10"):
    case(f"gantt_starts_{date}", "gantt", gantt(f"A :a, {date}, 1d"))
for number in ("1", "1767225600", "8640000000000000", "8640000000000001", "9223372036854775807", "9223372036854775808"):
    case(f"gantt_x_{number}", "gantt", f"gantt\ndateFormat x\nA :a, {number}, 1d\n")
    case(f"gantt_big_x_{number}", "gantt", f"gantt\ndateFormat X\nA :a, {number}, 1d\n")
DAYS = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"]
for count in range(1, 8):
    case(f"gantt_excludes_{count}_weekdays", "gantt", gantt("A :a, 2026-01-01, 5d", f"excludes {','.join(DAYS[:count])}\n"))
case("gantt_excludes_weekends_long", "gantt", gantt("A :a, 2026-01-01, 9000d\nB :b, after a, 9000d", "excludes weekends\n"))
case("gantt_excludes_all_but_one", "gantt",
     gantt("A :a, 2026-01-01, 2d", f"excludes {','.join(DAYS)}\nincludes 2026-01-20\n"))


def dates(count):
    """This many days in a row, from 2026-01-02 on."""
    import datetime
    first = datetime.date(2026, 1, 2)
    return ",".join(str(first + datetime.timedelta(days=i)) for i in range(count))


for count in (1, 10, 365, 366, 367):
    case(f"gantt_{count}_excluded_days_in_a_row", "gantt", gantt("A :a, 2026-01-01, 3d", f"excludes {dates(count)}\n"))
# Any `includes` turns the fast way over whole weeks off, so every day is a step.
for days in (714_287, 714_288):
    case(f"gantt_{days}_day_steps", "gantt",
         gantt(f"A :a, 2026-01-01, {days}d", "excludes weekends\nincludes 2026-01-03\n"))

# Numbers of the other kinds.
for number in ("0", "5", "1e3", "-1", "1e30", "99999999999999999999999999", "nan", "0.05"):
    case(f"journey_score_{number}", "journey", f"journey\nsection S\nT: {number}: A\nU: 3: A, B\n")
    case(f"pie_value_{number}", "pie", f'pie\n"a" : {number}\n"b" : 2\n')
    case(f"xychart_value_{number}", "xychart", f"xychart-beta\nx-axis [a, b]\nbar [{number}, 2]\n")
for number in ("0", "1", "1000", "1.25", ".5", "99999999999999999999999", "18446744073709551615", "18446744073709551616", "-1"):
    case(f"sequence_autonumber_{number}", "sequence", f"sequenceDiagram\nautonumber {number}\nA->>B: x\nB->>A: y\n")

# Letters with more than one byte, wherever a parser looks at single bytes.
for tag, a, b in (("umlauts", "Größe", "Übermaß"), ("chinese", "节点", "开始"), ("emoji", "👩‍💻", "🏳️‍🌈"),
                  ("combined", "e\u0301a\u0308", "n\u0303"), ("arabic", "مرحبا", "بداية")):
    case(f"{tag}_flowchart", "flowchart", f"flowchart TD\n{a}[{b}] -->|{a}| {b}({a})")
    case(f"{tag}_sequence", "sequence", f"sequenceDiagram\nparticipant {a} as {b}\n{a}->>{b}: {a} {b}\nNote over {a}: {b}\n")
    case(f"{tag}_class", "class", f"classDiagram\nA --> B : {a}\nclass A {{\n  +{b} {a}\n}}\n")
    case(f"{tag}_state", "state", f"stateDiagram-v2\n[*] --> A : {a}\nA : {b}\nnote right of A : {a}\n")
    case(f"{tag}_er", "er", f"erDiagram\nA ||--o{{ B : \"{a}\"\nA {{\n  string x \"{b}\"\n}}\n")
    case(f"{tag}_gantt", "gantt", gantt(f"section {a}\n{b} :a, 2026-01-01, 3d"))
    case(f"{tag}_gantt_date", "gantt", gantt(f"A :a, 20{a}-01-01, 3d"))
    case(f"{tag}_journey", "journey", f"journey\ntitle {a}\nsection {b}\n{a}: 3: {b}\n")
    case(f"{tag}_timeline", "timeline", f"timeline\ntitle {a}\n{b} : {a} : {b}\n")
    case(f"{tag}_mindmap", "mindmap", f"mindmap\n  root(({a}))\n    {b}\n")
    case(f"{tag}_pie", "pie", f'pie title {a}\n"{b}" : 3\n')
    case(f"{tag}_xychart", "xychart", f'xychart-beta\ntitle "{a}"\nx-axis ["{b}", c]\nbar [1, 2]\n')
    case(f"{tag}_git", "gitgraph", f'gitGraph\ncommit id: "{a}"\nbranch b\ncommit tag: "{b}"\n')
    case(f"{tag}_block", "block", f'block-beta\na["{a}"] b["{b}"]\na --> b\n')
    case(f"{tag}_c4", "c4", f'C4Context\nPerson(a, "{a}", "{b}")\nSystem(b, "{b}")\nRel(a, b, "{a}")\n')
    case(f"{tag}_architecture", "architecture", f"architecture-beta\nservice a(server)[{a}]\nservice b(disk)[{b}]\na:R -- L:b\n")

# How numbers are written: averages in the middle between two digits, exponents, many decimals.
for scores in ((4, 4, 4, 5), (1, 2), (3, 3, 3, 4), (1.35,), (0.25,), (2.45, 2.45), (-0.04,), ("-0",)):
    case("average_of_" + "_".join(map(str, scores)), "journey",
         "journey\n section S\n" + "".join(f"  t{i}: {score}: A\n" for i, score in enumerate(scores)))
for value in ("1e12", "999999999999", "1500000000000", "0.000001", "0.0000002", "0.35", "33.333", "1e21", "123456789012"):
    case(f"xychart_up_to_{value}", "xychart", f"xychart-beta\nx-axis [a, b, c]\nbar [0, {value}, {value}]\n")
    case(f"xychart_range_to_{value}", "xychart", f"xychart-beta\nx-axis 0 --> {value}\nline [1, 2, 3]\n")
    case(f"pie_value_{value}", "pie", f'pie showData\n"a" : {value}\n"b" : {value}\n')

# The longest chain of boxes that merman's work limit still lets through, and one box more.
for direction, boxes in (("LR", 505), ("LR", 506), ("TD", 735), ("TD", 736)):
    case(f"chain_{direction}_{boxes}_boxes", "flowchart", f"graph {direction}\n" + "-->".join(f"a{i}" for i in range(boxes)))
