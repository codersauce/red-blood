"""Options that merman's own examples use fewer than five times or not at all, and names with unusual letters.

Usage, from the root of the repository:
    python3 tools/recorder/merman/option_cases.py \
        | cargo run --release --manifest-path tools/recorder/merman/Cargo.toml -- record-jsonl \
        > pkg/merman/fixtures/options.jsonl
"""
import json

PROFILES = {"flowchart": ("Auto", "Adaptive"), "sequence": ("Auto", "Strict"), "state": ("Standard", "Adaptive")}

CASES = {
    ("flowchart", "flowchart TD\n"): {
        "direction": ["subgraph s\n direction LR\n A --> B\nend", "subgraph s\n direction BT\n A --> B\nend\nB --> C",
                      "subgraph s[Title]\n direction RL\n A\n B\nend"],
        "invisible_link": ["A ~~~ B", "A --> B\nA ~~~ C", "A ~~~ B ~~~ C"],
        "shape_data": ["A@{ shape: diamond }", 'A@{ shape: rounded, label: "Text" } --> B', "A --> B@{ shape: cyl }"],
        "line_break": ["A[one<br>two]", "A[one<br/>two] --> B", "A -->|one<br>two| B", "subgraph s[one<br>two]\nA\nend"],
        "ignored_statement": ["A --> B\nlinkStyle 0 stroke:#f00", 'A\nclick A "https://example.com"', "A\nclick A callback",
                              "A:::big\nclassDef big fill:#f00", "A\nclassDef big fill:#f00\nclass A big",
                              "accTitle: Title\naccDescr: Text\nA", "accDescr {\nseveral\nlines\n}\nA"],
        "name": ["é --> B", "A --> ü[x]", "名前 --> B", "👩\u200d💻 --> B", "A:::größe --> B", "A:::👩 --> B", "A-B --> C", "A.b --> C",
                 "A/b --> C", "1a --> B", "end1 --> B", "default --> B", "A;B;style A fill:#f00;C"],
        "style": ["style A fill:#f00", "style A", "style", "style 👩 fill:#f00", "A\nstyle B fill:#f00", "classDef big",
                  "classDef 👩 fill:#f00", "class A big", "class A", "class A,B big\nA --> B"],
    },
    ("flowchart", "flowchart LR\n"): {
        "arrow_on_its_own_line": ["A -->\nB", "A\n--> B", "A --> B\n--> C", "A -->\n\nB --> C", "A -->|x|\nB", "A &\nB", "A -->;B"],
    },
    ("flowchart", ""): {"title": ["---\ntitle: Title\n---\nflowchart TD\nA", "---\ntitle: Title\n---\nflowchart LR\nA --> B"]},
    ("sequence", "sequenceDiagram\n"): {
        "par_over": ["par_over Text\nA->>B: x\nend", "par_over Text\nA->>B: x\nA->>C: y\nend\nB->>A: z"],
        "title": ["title Title\nA->>B: x", "title: Title\nA->>B: x"],
    },
    ("state", "stateDiagram-v2\n"): {
        "choice": ["state c <<choice>>\nA --> c\nc --> B : yes\nc --> C : no", "state c <<choice>>\n[*] --> c\nc --> A"],
        "fork": ["state f <<fork>>\n[*] --> f\nf --> A\nf --> B", "state f <<fork>>\nA --> f\nf --> B"],
        "join": ["state j <<join>>\nA --> j\nB --> j\nj --> [*]", "state j <<join>>\nA --> j\nj --> B"],
        "history": ["state S {\n A\n [H] --> A\n}", "A --> [H]"],
    },
    ("class", "classDiagram\n"): {
        "lollipop": ["bar ()-- foo", "foo --() bar", "class A {\n+go()\n}\nbar ()-- A"],
        "label": ['class A["Text"]', 'class A["Text"] {\n+go()\n}', 'class A["Text"]\nA --> B', "class `A b`", "A <|-- `B c`"],
        "statement": ["what is this", "class 👩", 'class A\nclick A call f(\n"x"\n)', 'class A\nclick A href "x"', "class A~T~",
                      "class A\nB", "class A\nB C", 'note"x"', "é"],
    },
    ("er", "erDiagram\n"): {
        "words": ["A one or many to only one B : has", "A zero or one optionally to many(0) B : has", "A only one to zero or more B : has",
                  "A many(1) optionally to 1 B : has", "A u--o{ B : has"],
        "refused": ["A : x", "A ||--o{ B", "A ||--o{ B : has uses", "A B ||", "A {\n int\n}", "A {\n int id", "A }o B : has", 'A ||--|| B : "x'],
        "read": ["tokens ||--o{ oneshot : many", "A direction LR", "A[Name] {\n int id PK, FK \"text\"\n}", "A accTitle: x\nB",
                 "A:::big ||--|| B:::big : has\nclassDef big fill:#f00", "A {\n List~int, str~ x\n}", "style A fill:#f00;\nA", "1 ||--|| 2.5 : has"],
    },
    ("gantt", "gantt\ndateFormat YYYY-MM-DD\n"): {
        "weekday": ["weekday monday\ntickInterval 1week\nA : 2024-01-01, 20d", "weekday friday\nA : 2024-01-01, 20d"],
        "inclusive_end": ["inclusiveEndDates\nA : 2024-01-01, 2024-01-03", "inclusiveEndDates\nA : a, 2024-01-01, 2024-01-03\nB : after a, 2d"],
        "top_axis": ["topAxis\nA : 2024-01-01, 3d", "topAxis\ntitle Title\nsection S\nA : 2024-01-01, 3d"],
    },
    ("git_graph", "gitGraph\n"): {
        "square": ["commit type: SQUARE", 'commit id: "a" type: SQUARE tag: "v1"'],
        "parent": ['commit id: "a"\nbranch b\ncommit id: "c"\ncheckout main\nmerge b id: "m"\nbranch d\ncherry-pick id: "m" parent: "c"',
                   'commit id: "a"\nbranch b\ncommit id: "c"\ncheckout main\nmerge b id: "m"\nbranch d\ncherry-pick id: "m"'],
    },
    ("mindmap", "mindmap\n"): {"class": [" a\n  b\n  :::big", " a\n  b:::big", " a\n :::big two\n  c"]},
    ("timeline", "timeline\n"): {"line_break": ["2020 : one<br>two", "title a<br>b\n2020<br>21 : one"]},
    ("timeline", ""): {"direction": ["timeline TD\n2020 : one", "timeline LR\n2020 : one : two"]},
    ("block", "block-beta\n"): {"style": ["A\nstyle A fill:#f00", "A B\nclassDef big fill:#f00\nclass A big", 'A["x"]\nstyle A fill:#f00\nA --> B']},
    ("architecture", "architecture-beta\n"): {
        "align": ["service a(server)[A]\nservice b(disk)[B]\na:R -- L:b\nalign row a b", "service a(server)[A]\nservice b(disk)[B]\nalign column a b",
                  "service a(server)[A]\nalign row a"],
    },
    ("c4", "C4Context\n"): {
        "both_ways": ['Person(a, "A")\nSystem(b, "B")\nBiRel(a, b, "Uses")', 'Person(a, "A")\nSystem(b, "B")\nBiRel(a, b, "Uses", "HTTP")'],
        "external": ['Person_Ext(a, "A")\nSystem_Ext(b, "B")\nRel(a, b, "Uses")', 'SystemDb_Ext(a, "A", "Text")\nSystemQueue_Ext(b, "B")'],
    },
    ("c4", "C4Container\n"): {
        "container": ['Container(a, "A", "Go", "Text")\nContainerDb(b, "B", "SQL")\nRel(a, b, "Reads")',
                      'Container_Ext(a, "A", "Go")\nContainer_Boundary(c, "C") {\nContainerQueue(b, "B", "MQ")\n}'],
    },
    # Kinds that the first cases left out. They stand at the end, so the older ones keep their place.
    ("state", "stateDiagram-v2\n "): {
        "descriptions": ["s1 : one\n s1 : two\n s1 --> s2", "s1 : one\n s1 : two\n s1 : three", 'state "T" as s1\n s1 : one\n s1 : two',
                         "s1 : one<br>x\n s1 : two", "s1 : one\n s1 --> s2 : go\n s1 : two\n note right of s1 : n",
                         "direction LR\n s1 : one\n s1 : a much longer second\n s1 --> s2 : x\n s2 : q\n s2 : w",
                         "direction RL\n s1 : one\n s1 : a much longer second\n s1 --> s2 : x\n s2 : q\n s2 : w",
                         "direction BT\n s1 : one\n s1 : a much longer second\n s1 --> s2 : x\n s2 : q\n s2 : w"],
    },
    ("flowchart", "flowchart BT\n"): {
        "routing_up": ["A --> B\nA -.-> B", "A --> B\nB --> C\nC --> A\nA --> C", "subgraph s[one<br>two]\nsubgraph t[three<br>four]\nA\nend\nend\nA --> B",
                    "A ==> B\nA -.-> C\nB -.-> D\nC ==> D", "A[/x/] --> B[\\y\\]\nB --x C\nC o--o A"],
    },
    ("flowchart", "flowchart RL\n"): {
        "routing_left": ["A --> B\nB --> C\nC --> A", "A -->|yes| B\nA -->|no| C\nB & C --> D", "A[/x/] --> B[\\y\\]\nB --x C\nC o--o A", "A --> A\nA --> B"],
    },
    ("class", "classDiagram\n "): {
        "nested": ['namespace P["Long Layer"] {\nnamespace F {\nclass D\nclass Q\n}\nnamespace C {\nclass R\n}\n}\nP.F.D --> P.C.R : calls\nP.F.Q --> P.C.R : calls'],
    },
    # Each date format needs dates that fit it, also under excludes and includes.
    ("gantt", "gantt\n"): {
        "date_format": [
            "dateFormat YYYY年MM月DD日\nexcludes 2024年03月06日\nA : 2024年03月05日, 3d",
            "dateFormat MMM Do YYYY\nA : a1, Mar 5th 2024, 3d\nB : 2d",
            "dateFormat YYYY-MM-DD hh:mm A\nA : 2024-03-05 02:30 PM, 3h",
            "dateFormat [Tag] D.M.YYYY\nA : Tag 5.3.2024, Tag 9.3.2024",
            "dateFormat DD.MM.YYYY\nexcludes weekends, 06.03.2024\nincludes 09.03.2024\nA : 05.03.2024, 5d",
            "dateFormat DD.MM.YYYY\nexcludes 2024-03-06\nA : 05.03.2024, 3d",
            "dateFormat DMMYYYY\nA : 5032024, 3d",
            "dateFormat YYYY-MM-DD HH:mm Z\nA : 2024-03-05 16:30 +02:00, 3h",
            "dateFormat MM-DD\nA : 03-05, 3d",
        ],
        "other_date": [
            "dateFormat DD.MM.YYYY\nA : 2024-03-05, 3d",
            "dateFormat DD.MM.YYYY\nA : 05.03.2024, 2024-03-08",
            "dateFormat DD.MM.YYYY\nA : 03-05-24-14:30, 3h",
            "dateFormat DD.MM.YYYY\nA : 2024-02-30, 3d",
            "dateFormat YYYY-MM-DD\nA : größe, 2024-03-05, 3d\nB : after größe, 2d",
        ],
    },
}

for (family, head), options in CASES.items():
    layout, presentation = PROFILES.get(family, ("Standard", "Strict"))
    for option, bodies in options.items():
        for number, body in enumerate(bodies):
            print(json.dumps({"name": f"{family}_{option}_{number}", "family": family,
                              "body": head + body, "width": 80, "ascii": False, "layout_profile": layout,
                              "graph_presentation": presentation}, ensure_ascii=False))
