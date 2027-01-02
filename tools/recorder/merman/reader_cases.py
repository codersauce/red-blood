"""Everyday ways of writing a diagram: blanks at the end of lines, comments, no direction, descriptions for screen readers.

Usage, from the root of the repository:
    python3 tools/recorder/merman/reader_cases.py \
        | cargo run --release --manifest-path tools/recorder/merman/Cargo.toml -- record-jsonl \
        > pkg/merman/fixtures/readers.jsonl
"""
import json

PROFILES = {"flowchart": ("Auto", "Adaptive"), "sequence": ("Auto", "Strict"), "state": ("Standard", "Adaptive")}

# One small diagram of each kind: its first line, and the rest.
SMALL = {
    "flowchart": ("flowchart TD", "A[One] -->|x| B\nB --> C"),
    "sequence": ("sequenceDiagram", "participant A\nA->>B: x\nNote over A: y"),
    "class": ("classDiagram", "class A {\n+go()\n}\nA --> B : x"),
    "state": ("stateDiagram-v2", "[*] --> A\nA --> B : x"),
    "er": ("erDiagram", "A ||--o{ B : has\nA {\nint id\n}"),
    "gantt": ("gantt", "dateFormat YYYY-MM-DD\nsection S\nA : a, 2024-01-01, 3d\nB : after a, 2d"),
    "git_graph": ("gitGraph", "commit\nbranch b\ncommit"),
    "mindmap": ("mindmap", "  a\n    b\n    c"),
    "pie": ("pie", '"a" : 1\n"b" : 2'),
    "timeline": ("timeline", "title T\n2020 : one : two\n2021 : three"),
    "xychart": ("xychart-beta", "x-axis [a, b]\nbar [1, 2]"),
    "journey": ("journey", "title T\nsection S\nA: 3: Me"),
    "block": ("block-beta", "columns 2\na b\na --> b"),
    "c4": ("C4Context", 'Person(a, "A")\nSystem(b, "B")\nRel(a, b, "Uses")'),
    "architecture": ("architecture-beta", "service a(server)[A]\nservice b(disk)[B]\na:R --> L:b"),
}


def case(name, family, body, width=80):
    layout, presentation = PROFILES.get(family, ("Standard", "Strict"))
    print(json.dumps({"name": name, "family": family, "body": body, "width": width, "ascii": False,
                      "layout_profile": layout, "graph_presentation": presentation}, ensure_ascii=False))


def cases(name, family, head, bodies):
    for number, body in enumerate(bodies):
        case(f"{name}_{number}", family, head + body)


# Blanks at the end of lines, and comments, in every kind of diagram.
for kind, (head, rest) in SMALL.items():
    whole = f"{head}\n{rest}"
    for name, blank in (("one_blank", " "), ("blanks", "   "), ("tab", "\t"), ("wide_blank", "\u3000"), ("return", "\r")):
        case(f"{kind}_{name}_after_each_line", kind, whole.replace("\n", blank + "\n") + blank)
    case(f"{kind}_blanks_in_empty_lines", kind, whole.replace("\n", "\n  \n") + "\n  \n")
    case(f"{kind}_comment_first", kind, "%% a comment\n" + whole)
    case(f"{kind}_comments_first", kind, "%% one\n\n  %% two\n" + whole)
    case(f"{kind}_comment_after_settings", kind, "%%{init: {'theme': 'dark'}}%%\n%% a comment\n" + whole)
    case(f"{kind}_comment_after_head", kind, f"{head}\n  %% a comment\n{rest}\n%% the end")
    case(f"{kind}_comment_after_statement", kind, whole + " %% not a comment")

# Blanks at the end of every kind of statement in a flowchart.
cases("flowchart_blanks", "flowchart", "flowchart TD\n", [
    "A \nB", "A[x] \nB", "A{x}\t\nB", "A --> B \nB --> C", "A --> B ; \nB --> C", "A & B \nC", "A --> \nB", "A -- x --> B  \nC",
    "A:::big \nB", "A@{ shape: cyl } \nB", "subgraph s \nA \nend \nB", "subgraph s[One two] \ndirection LR \nA --> B \nend \nB --> C",
    "subgraph s\ndirection LR;\nA --> B\nend", "subgraph s\ndirection LR A --> B\nend", "A e1@--> B \nC", "A B", "A --> B C", "A \u00a0\nB", "A \r\nB \r\n",
    "style A fill:#f00 \nA", "click A callback \nA", "linkStyle 0 stroke:#f00 \nA --> B",
])

# The direction in the first line, or none.
for number, head in enumerate([
    "flowchart", "graph", "flowchart ", "graph  ", "flowchart-elk", "flowchart TD", "flowchart  LR ", "graph TD;", "graph LR; ", "graph;",
    "graph >", "graph <", "graph ^", "graph v", "graph v;", "flowchart BR", "flowchart XY", "flowchart TDX", "flowchart td", "flowchart LR %% x",
]):
    case(f"flowchart_direction_{number}", "flowchart", f"{head}\nA --> B")
cases("flowchart_first_line", "flowchart", "", [
    "graph TD; A --> B", "graph TD;A --> B;B --> C", "flowchart TD A --> B", "flowchart A --> B", "flowchart; A --> B", "graph\nsubgraph s\nA --> B\nend\nB --> C",
    "flowchart\n\nTD\nA --> B", "flowchart\nLR --> B", "flowchart", "flowchart LR", "graph\n%% x\nA --> B", "flowchart\ndirection LR\nA --> B",
])

# A state belongs to the last frame that names it.
cases("state_in_frame", "state", "stateDiagram-v2\n", [
    "A --> B\nstate F {\nB --> C\n}", "A --> B\nstate F {\nB\n}", "A --> B\nstate F {\nB : text\n}", "A --> B\nstate F {\nstate \"Text\" as B\n}",
    "state F {\nB --> C\n}\nA --> B", "A --> B\nstate F {\nB --> C\n}\nB --> D", "state F {\nA --> B\n}\nstate G {\nB --> C\n}",
    "state F {\nA --> B\n}\nstate G {\nB --> C\n}\nstate F {\nB --> D\n}", "A --> C\nstate F {\nstate G {\nB --> C\n}\n}",
    "state F {\nA --> C\nstate G {\nB --> C\n}\n}", "state F {\nstate G {\nB --> C\n}\nA --> C\n}", "F --> B\nstate F {\nB --> C\n}",
    "A --> F\nF --> B\nstate F {\nC --> D\n}", "[*] --> A\nstate F {\n[*] --> A\nA --> [*]\n}", "state F {\nstate G {\nA\n}\n}\nstate G {\nstate F {\nB\n}\n}",
    "state F {\nF --> A\n}", "state F {\nG --> A\n}\nstate G {\nF --> B\n}", "state G {\nA\n}\nstate F {\nG --> B\n}", "B --> C\nstate F {\nA --> B\n--\nC --> D\n}",
    "state c <<choice>>\nA --> c\nstate F {\nc --> B\n}", "state F {\nA --> c\nstate c <<fork>>\nc --> B\n}\nc --> D", "A --> B\nnote right of B : n\nstate F {\nB --> C\n}",
    "A --> B\nstate F {\nB --> C\nnote right of B : n\n}", "direction LR\nA --> B\nstate F {\ndirection TB\nB --> C\n}", "B:::big --> A\nstate F {\nB --> C\n}\nclassDef big fill:#f00",
    "[*] --> Idle\nIdle --> Active : go\nIdle --> Failed\nstate Active {\n[*] --> Running\nRunning --> Failed : error\n}\nActive --> [*]",
])

# Titles and descriptions for screen readers.
DESCRIBED = [
    "accTitle: Short", "accTitle : Short", "accTitle:Short", "accDescr: One line", "accDescr : One line", "accDescr { One line }", "accDescr{One line}",
    "accDescr {\nTwo\n  lines\n}", "accDescr\n{\nTwo\nlines\n}", "accDescr:\nx", "accTitle:", "accDescr {\nnever ends", "accTitle: Short\naccDescr: One line",
    "accTitle: a; b", "accDescr { a } b", "accTitle Short", "  accTitle: Short  \n  accDescr {\n  a --> b\n  }",
]
for kind, (head, rest) in SMALL.items():
    for number, text in enumerate(DESCRIBED):
        case(f"{kind}_described_{number}", kind, f"{head}\n{text}\n{rest}")
    case(f"{kind}_described_at_the_end", kind, f"{head}\n{rest}\naccTitle: Short\naccDescr {{\nTwo\nlines\n}}")
cases("c4_titles", "c4", "", [
    'C4Context\ntitle One\naccTitle: Two\nPerson(a, "A")', 'C4Context\naccTitle: Two\ntitle One\nPerson(a, "A")', 'C4Context\naccDescr: Three\nPerson(a, "A")',
    '---\ntitle: Head\n---\nC4Context\ntitle One\nPerson(a, "A")', '---\ntitle: Head\n---\nC4Context\naccTitle: Two\nPerson(a, "A")',
    '---\ntitle: Head\n---\nC4Context\nPerson(a, "A")',
])

# A text on a line of an architecture diagram.
cases("architecture_line", "architecture", "architecture-beta\nservice a(server)[A]\nservice b(disk)[B]\n", [
    "a:R -[reads]- L:b", "a:R -[reads]-> L:b", "a:R <-[reads]- L:b", "a:R <-[reads]-> L:b", "a:B -[reads and writes]- T:b", "a:R -[reads]- T:b",
    'a:R -["reads"]- L:b', "a:R -[größe]- L:b", "a:R -[]- L:b", "a:R -[ ]- L:b", "a:R -[reads] L:b", "a:R -[reads- L:b", "a:R -[a]-[b]- L:b", "a:R -[reads]-- L:b",
    "a:R --[reads]-- L:b", "a:R-[reads]-L:b", "a:R  -[reads]-  L:b", "a:R -[ reads ]-> L:b", "a:R -[x-y_z 1]- L:b", "a:R -[a.b]- L:b", "a:R -[a]b]- L:b",
    "a:R - L:b", "a:R -> L:b", "a:R <- L:b", "a:R -- L:b\na:B -[x]- B:b",
])
cases("architecture_groups", "architecture", "architecture-beta\ngroup g(cloud)[G]\nservice a(server)[A] in g\nservice b(disk)[B]\n", [
    "a{group}:R -[reads]-> L:b", "a{group}:R --> L:b", "a:R -[reads]- L:b",
])

# A text that doesn't fit on its line stands below the drawing, and can take several lines there.
LONG = "reads and writes all of the orders, and sends a message for each of them"
for width in (100, 60, 40):
    case(f"architecture_long_text_{width}", "architecture",
         f"architecture-beta\nservice a(server)[A]\nservice b(disk)[B]\na:R -[{LONG}]-> L:b", width)
    case(f"c4_long_text_{width}", "c4", f'C4Context\nPerson(a, "A")\nSystem(b, "B")\nSystem(c, "C")\nRel(a, b, "{LONG}", "HTTPS")\nRel(b, c, "{LONG}")', width)
cases("xychart_semicolon", "xychart", "xychart-beta\n", [
    "accDescr: a; b\nx-axis [a, b]\nbar [1, 2]", "accTitle : a; bar [3, 4]\nbar [1, 2]", "  accTitle: a; b;\nbar [1, 2]; line [2, 1]",
    "title One; accTitle: a; b\nbar [1, 2]", "ACCTITLE: a; b\nbar [1, 2]",
])

# A state that is named before it is declared as a fork or a choice.
cases("state_declared_late", "state", "stateDiagram-v2\n", [
    "A --> c\nstate c <<fork>>\nc --> B", "state c <<fork>>\nA --> c\nc --> B", "A --> c\nstate c <<choice>>\nc --> B", "state c <<choice>>\nA --> c\nc --> B",
    "A --> c\nc --> B\nstate c <<join>>", "state F {\nA --> c\nstate c <<fork>>\nc --> B\n}", "state F {\nA --> c\n}\nstate c <<fork>>", "c : text\nstate c <<fork>>\nA --> c",
    "state c\nstate c <<choice>>\nA --> c", "state c <<fork>>\nstate c <<choice>>\nA --> c",
])
# `state c` alone draws nothing.
cases("state_alone", "state", "stateDiagram-v2\n", [
    "state c", "state c\nA --> B", "state B\nstate A\nA --> B", "A --> B\nstate c\nB --> c", "state c:::x\nA --> B", "state F {\nstate c\nA --> c\n}",
    "state F {\nA\n}\nstate F\nF --> B", "state c %% x\nA --> B", "state c;\nA --> B", 'state "Long" as c\nA --> B', "state c\nc : text\nA --> c",
])
# States that are called like the regions and notes for which the port makes up a name.
TWICE = "state G {\nc --> z\n}\nstate G {\nd --> w\n}"
cases("state_made_up_name", "state", "stateDiagram-v2\n", [
    f"state F__div_1 {{\nstate F {{\na --> x\n--\nb --> y\n{TWICE}\n}}\n}}", f"state F__div_2 {{\nstate F {{\na --> x\n--\nb --> y\n{TWICE}\n}}\n}}",
    f"state F {{\nstate F__div_1 {{\na --> x\n}}\n--\n{TWICE}\n}}", "state F {\na --> F__div_2\n--\nb --> F__div_1\n}",
    f"state a----note-0 {{\na --> b\nnote right of a: Text\n{TWICE}\n}}", f"state a----parent {{\na --> b\nnote right of a: Text\n{TWICE}\n}}",
])
# Each frame has one start and one end, however often they are named.
cases("state_one_end", "state", "stateDiagram-v2\n", [
    "[*] --> Active\nActive --> Done\nActive --> Failed\nDone --> [*]\nFailed --> [*]", "[*] --> A\n[*] --> B", "[*] --> A\n[*] --> B\nA --> [*]\nB --> [*]",
    "[*] --> [*]", "[*] --> A : one\n[*] --> A : two", "state F {\n[*] --> a\n[*] --> b\na --> [*]\nb --> [*]\n}\nF --> [*]\n[*] --> F",
    "state F {\n[*] --> a\na --> [*]\n--\n[*] --> b\nb --> [*]\n}", "state F {\n[*] --> a\n}\nstate G {\n[*] --> b\n}\na --> [*]\nb --> [*]", "[*] --> A\nroot_start --> B",
    "direction LR\n[*] --> A\nA --> [*]\nB --> [*]", "[*]\n[*] --> A", "state F {\n[*] --> a\n}\nstate F {\n[*] --> b\n}",
])
# Several notes beside a state, and notes beside a state that's named later.
cases("state_notes", "state", "stateDiagram-v2\n", [
    "A --> B\nnote right of A: One\nnote right of A: Two", "A --> B\nnote left of A: One\nnote right of A: Two", "note right of A: One\nA --> B",
    "note right of A: One\nnote right of B: Two\nA --> B", "A --> B\nnote right of A\nOne\nTwo\nend note\nnote right of B: Three", "state F {\na --> b\nnote right of a: One\nnote right of a: Two\n}",
    "state F {\nnote right of a: One\na --> b\n}", "A --> B\nnote left of B: One\nnote left of B: Two\nnote left of B: Three", "state F {\na --> b\n}\nnote right of F: One",
])
# Frames with nothing in them, and texts on all kinds of states.
cases("state_empty_frame", "state", "stateDiagram-v2\n", [
    "state A {\n}\nA --> B", "state A {\nA --> B\n}", "state A {\nA --> A\n}", 'state "Long name" as A {\n}\nA --> B', "state A {\n}\nnote right of A: One", "state A {\nstate B {\n}\n}",
    "state A {\n%% nothing\n}", "state A {\ndirection LR\n}\nA --> B",
])
cases("state_texts", "state", "stateDiagram-v2\n", [
    "state c <<choice>>\nA --> c\nc : text", "state c <<fork>>\nc : text\nA --> c", "A : A\nA : two\nA --> B", "A : one\nA : two\nA : three\nA --> B", 'state "One" as A\nA : two\nA --> B',
    'A : one\nstate "Two" as A\nA --> B', "state F {\na --> b\n}\nF : text", "F : text\nstate F {\na --> b\n}", "F : one\nF : two\nstate F {\na --> b\n}", "state F {\na --> b\n}\nF : one\nF : two",
    "state A {\n}\nA : text", "A :\nA --> B", "A : \nA : text\nA --> B",
])
# A class that is named several times, with a type or a label that comes late.
cases("class_named_again", "class", "classDiagram\n", [
    "class A\nclass A~T~", "class A~T~\nclass A", "A --> B\nclass A~T~", 'class A["One"]\nclass A["Two"]', 'class A["One"]\nclass A', 'A --> B\nclass A["One"]', 'class A~T~["One"]', 'class A~T~\nclass A["One"]',
    'class A["A"]\nclass A["B"]', "class A~T~\nclass A~U~", 'class A["One"]\nclass A["A"]', "A~T~ --> B\nA : id", "A : id\nA~T~ --> B", 'class A["One"] {\n  id\n}\nclass A["Two"] {\n  name\n}', "class A~List~T~~\nclass A",
])
cases("git_merge", "git_graph", "gitGraph\n", [
    "commit\nmerge main", "commit\nbranch b\nmerge main", "commit\nbranch b\ncommit\nmerge b", "commit\nbranch b\nmerge b", "commit\nbranch b\ncheckout main\nmerge b", "branch b\nmerge main", "branch b\ncommit\nmerge main",
    "commit\nbranch b\nbranch c\nmerge b", "merge main", "commit\nmerge x", 'commit id: "a"\nbranch b\ncommit\ncheckout main\nmerge b id: "a"', "commit\nbranch b\ncommit\ncheckout main\nmerge b\nmerge b",
])
# Types of types, and types in names, labels and members.
cases("class_types", "class", "classDiagram\n", [
    "class A {\n  +List~List~int~~ rows\n  -Map~String, List~Int~~ table\n}", "A : +find(Map~K, V~ m) List~T~", "A : +get~T~(id) T", "A : ~List~int~ rows", "class A~Map~K,V~~", 'class A~T[]~["Rows"]', "class A~T[]~",
    "A : List~T rows", "A : a~b~c~d", "class A~List~T~~ {\n  id\n}", "A~List~T~~ --> B", "A : Box~List~String~[]~ boxes", "A : f(a~, b~)", "class A~T~:::red", "class A~T~ {\n}", "A : +Option~&str~ name",
])
cases("block_flag", "block", "block-beta\n", [
    'a>"Text"]', 'columns 3\na>"Text"]:2 b', 'a>"One"] b\na --> b', 'a>"One"]-->b', "a>One]", 'a["x"] b>"]>"] c', 'block\na>"One"]\nend', 'a b\na-->b>"Two"]',
])
# Lines of a block diagram: boxes with a shape on both sides of an arrow, all arrows, widths, and lines that go on below.
cases("block_line", "block", "block-beta\n", [
    'a["One"] --> b["Two"]', 'a("One") -- "text" --> b{"Two"}', "a b --> c", "a --> b --> c", "a --> b c", "a-->b", "a --> b:2", "a:2 --> b", "a:2 b:1\na --> b", "a o--o b", "a x--x b", "a <--> b", "a --- b", "a === b",
    "a ==> b", "a -.-> b", "a -.- b", "a -..-> b", "a ----> b", "a ~~~ b", 'a == "text" ==> b', 'a -. "text" .-> b', 'a -- "x" --- b', "a -->|text| b", "a -- text --> b", "a --> b\na --> b", "a\n--> b", 'a\n["One"]', "a:2\nb",
    'a["One"]\na["Two"]', 'a["One"]\na', 'a\na("One")', "a[One]", 'a["One', 'a["One"', 'a[/"One"/] b[\\"Two"\\] c[/"Three"\\] d[\\"Four"/]', 'a[/"One"] b(("Two")) c((("Three")))', 'a["`**One**`"]',
    "größe --> b", "a.b --> c_d", "a, b", "a=b", "end", "a end", "ended", "a\nend\nb", 'a["One"]b["Two"]', "a;b", "a --> b %% text", "a %% text\nb",
])
cases("block_parts", "block", "block-beta\n", [
    "block\na\nend", "block:g\na b\nend", "block:g:2\na b\nend\nc", 'block:g["Title"]\na\nend', "block:g\na\nend\nblock:g\nb\nend", "block:g\na", "block:g a b end c", "block\ncolumns 1\na b\nend\nc", "block:g\nblock:h\na\nend\nend\ng --> a",
    "columns 2\na b c", "columns auto\na b", "columns\na", "columns x", "columns 2 a b c", "columns 1\ncolumns 2\na b c", "a columns 2 b c", "space a", "space:2 a", "a space b", "a space:3 b\na --> b", "space:x", "spaceship", "a\nspace\nb", "space:0 a",
    'a<["Text"]>(right) b', 'a<["Text"]>(up, down)', 'a<["Text"]>(wrong)', 'a<["Text"]>()', 'a<["Text"]>(x)\nb --> a', "a\nclassDef red fill:#f00\nclass a red", "a\nclass a,b red", "a\nclass b red\nb", "a\nstyle a fill:#f00", "a\nstyle b fill:#f00",
    "a\nclassDef re-d fill:#f00", "a\nclass", "a\nstyle", "title One\na", "a:", "a:x", ": a", "a:1.5", "a -->", "--> a", "a --> end",
])
# A frame of a flowchart that's opened again, and frames that want to be inside of each other.
cases("flowchart_again", "flowchart", "flowchart TD\n", [
    "subgraph A\na\nend\nsubgraph A\nb\nend", "subgraph A [One]\na\nend\nsubgraph A [Two]\nb\nend", "subgraph A\na\nend\nsubgraph B\nsubgraph A\nb\nend\nend", "subgraph A\na\nend\nsubgraph B\na\nend", "subgraph A\na\nend\nsubgraph A\nend",
    "subgraph A\nend\nsubgraph A\na\nend", "subgraph A\ndirection LR\na --> b\nend\nsubgraph A\ndirection TB\nc --> d\nend", "subgraph A\nB\nend\nsubgraph B\nA\nend", "subgraph A\nsubgraph B\na\nend\nend\nsubgraph B\nA\nend", "subgraph A\nsubgraph B\na\nend\nend\nsubgraph B\nsubgraph A\nb\nend\nend",
    "subgraph A\nA\nend", "subgraph A\nsubgraph A\na\nend\nend", "subgraph A\na\nend\nsubgraph A\nb\nend\nA --> c", "subgraph A\na\nend\nsubgraph A\na\nend", "subgraph A\na\nend\nsubgraph B\nb\nend\nsubgraph A\nb\nend", "subgraph One Two\na\nend\nsubgraph One Two\nb\nend",
    "subgraph A\na\nend\nsubgraph B\nb\nend\nsubgraph C\nA\nB\nend\nsubgraph A\nC\nend", "subgraph A\na\nend\nsubgraph A\nb\nend\nsubgraph A\nc\nend", "subgraph\na\nend\nsubgraph\nb\nend",
])
# A class whose type is empty or blank.
cases("class_no_type", "class", "classDiagram\n", ['class A~~["Label"]', "class A~~", 'class A~ ~["Label"]', 'class A~~["Label"] {\n+run()\n}', 'class `A b`~~["Label"]', "A~~ --> B", 'class A~["Label"]'])
# Class names of several words, and what stands behind the direction of a state diagram.
cases("class_words", "class", "classDiagram\n", [
    "class A B", "class Big Cat {\n+run()\n}", "class A B\nA --> C", 'class A B["Label"]', "class A B~T~", "class A B:::red", "A B --> C", "A --> B C : text", "A --> B\nclass A red", "A --> B\nlinkStyle 0 stroke:#f00",
    "A B : +run()", "namespace One Two {\nclass A\n}", "class A\tB", "class Größe Zwei", "A --> B\nclassDef red fill:#f00", "<<interface>> A B",
])
cases("state_direction", "state", "stateDiagram-v2\n", ["direction LR;\na --> b", "direction lr\na --> b", "direction LR %% text\na --> b", "direction LRx\na --> b", "state F {\ndirection LR;\na --> b\n}", "direction  RL\na --> b", "Direction LR\na --> b"])
# As many actors as the editor's 8,192 bytes allow, the last name first. The text form lists them by name.
letters = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
names = [a + b for a in letters for b in letters][:900][::-1]
cases("sequence_many_actors", "sequence", "sequenceDiagram\n", ["\n".join(";".join(f"actor {name}" for name in names[at:at + 8]) for at in range(0, len(names), 8))])
