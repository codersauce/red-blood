//! Exercises merman 0.13.1 ASCII rendering across all 15 enabled diagram families
//! plus edge cases, errors, and red's own test cases.

use merman::ascii::{
    AsciiGraphPresentation, AsciiLayoutProfile, AsciiOutputOutcome, AsciiRenderOptions,
    AsciiViewportPolicy, OverflowPolicy,
};
use merman::{AsciiRequest, OperationControl, RenderOutput, RenderRequest, Renderer};
use serde_json::{Value as Json, json};

struct RenderCase {
    name: String,
    family: String,
    body: String,
    width: usize,
    ascii: bool,
    layout_profile: &'static str,
    graph_presentation: &'static str,
}

pub fn record() {
    let cases = build_cases();
    for case in &cases {
        println!("{}", run_case(case));
    }
}

fn run_case(case: &RenderCase) -> Json {
    let mut options = if case.ascii {
        AsciiRenderOptions::ascii()
    } else {
        AsciiRenderOptions::unicode()
    };
    match case.layout_profile {
        "Auto" => options = options.with_layout_profile(AsciiLayoutProfile::Auto),
        "Standard" => {}
        other => panic!("unknown layout_profile: {other}"),
    }
    match case.graph_presentation {
        "Adaptive" => options = options.with_graph_presentation(AsciiGraphPresentation::Adaptive),
        "Strict" => {}
        other => panic!("unknown graph_presentation: {other}"),
    }

    let request = AsciiRequest {
        options,
        viewport: AsciiViewportPolicy::with_max_width(case.width)
            .overflow(OverflowPolicy::Fallback),
        ..AsciiRequest::default()
    };

    let result = Renderer::new().render(RenderRequest::ascii(
        &case.body,
        OperationControl::new(),
        request,
    ));

    let (ok, outcome, projection, text, error) = match result {
        Ok(RenderOutput::Ascii(Some(output))) => {
            let outcome = match output.outcome {
                AsciiOutputOutcome::Primary => "Primary",
                AsciiOutputOutcome::Fallback => "Fallback",
                other => panic!("unexpected AsciiOutputOutcome: {other:?}"),
            };
            (
                true,
                Some(outcome.to_string()),
                Some(output.projection.as_str().to_string()),
                Some(output.text),
                None,
            )
        }
        Ok(_) => (
            false,
            None,
            None,
            None,
            Some("unknown diagram type".to_string()),
        ),
        Err(err) => (false, None, None, None, Some(err.to_string())),
    };

    json!({
        "name": case.name,
        "family": case.family,
        "body": case.body,
        "width": case.width,
        "ascii": case.ascii,
        "layout_profile": case.layout_profile,
        "graph_presentation": case.graph_presentation,
        "ok": ok,
        "outcome": outcome,
        "projection": projection,
        "text": text,
        "error": error,
    })
}

fn red_profile_for(family: &str) -> (&'static str, &'static str) {
    match family {
        "flowchart" => ("Auto", "Adaptive"),
        "sequence" => ("Auto", "Strict"),
        "state" => ("Standard", "Adaptive"),
        _ => ("Standard", "Strict"),
    }
}

fn add_matrix(
    cases: &mut Vec<RenderCase>,
    family: &str,
    tag: &str,
    body: &str,
    widths: &[usize],
    ascii_modes: &[bool],
) {
    let (layout_profile, graph_presentation) = red_profile_for(family);
    for &ascii in ascii_modes {
        let mode = if ascii { "ascii" } else { "unicode" };
        for &width in widths {
            cases.push(RenderCase {
                name: format!("{family}_{tag}_{mode}_w{width}"),
                family: family.into(),
                body: body.into(),
                width,
                ascii,
                layout_profile,
                graph_presentation,
            });
        }
    }
}

fn build_cases() -> Vec<RenderCase> {
    let mut cases = Vec::new();
    let full_widths = &[80, 40, 20, 12, 4];
    let core_widths = &[80, 40, 20, 12];
    let both_modes = &[false, true];

    // 1. flowchart (multiple shapes, directions, subgraphs, cycles, edge labels, Standard vs Auto)
    add_matrix(
        &mut cases,
        "flowchart",
        "red_smoke",
        "flowchart TD\nA[Start]-->B[End]",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "flowchart",
        "red_wide_lr",
        "%% flow\nflowchart LR\n  A[AlphaStart] --> B[BetaMiddle] --> C[GammaEnd]\n",
        &[80, 40, 20, 12],
        both_modes,
    );
    add_matrix(
        &mut cases,
        "flowchart",
        "red_wide_td_turned",
        "%% flow\nflowchart TD\n  A[AlphaStart] --> B[BetaMiddle] --> C[GammaEnd]\n",
        &[80, 20, 12],
        both_modes,
    );
    add_matrix(
        &mut cases,
        "flowchart",
        "red_md_test",
        "flowchart LR\n    A[AlphaStart] --> B[BetaMiddle] --> C[GammaEnd]\n",
        &[80, 20, 12],
        both_modes,
    );
    add_matrix(
        &mut cases,
        "flowchart",
        "subgraph_diamond",
        "flowchart TD\n  subgraph Auth\n    A[Login] --> B{Valid?}\n  end\n  B -->|Yes| C((Home))\n  B -->|No| D[Error]\n  D -.-> A\n",
        core_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "flowchart",
        "shapes_and_edges",
        "graph BT\n  A([Start]) ==> B[(DB)]\n  B --- C{{Check}}\n  C <--> D[/Output/]\n",
        &[80, 40, 20],
        both_modes,
    );
    // Also test explicit Standard/Strict profile on flowchart
    cases.push(RenderCase {
        name: "flowchart_standard_strict_unicode_w80".into(),
        family: "flowchart".into(),
        body: "flowchart LR\nA[Alpha] --> B[Beta]".into(),
        width: 80,
        ascii: false,
        layout_profile: "Standard",
        graph_presentation: "Strict",
    });
    cases.push(RenderCase {
        name: "flowchart_standard_strict_ascii_w80".into(),
        family: "flowchart".into(),
        body: "flowchart LR\nA --> B".into(),
        width: 80,
        ascii: true,
        layout_profile: "Standard",
        graph_presentation: "Strict",
    });

    // 2. sequence
    add_matrix(
        &mut cases,
        "sequence",
        "red_smoke",
        "sequenceDiagram\nAlice->>Bob: Hello",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "sequence",
        "blocks_notes_activation",
        "sequenceDiagram\n  participant A as Alice\n  participant B as Bob\n  participant C as Carol\n  A->>+B: Request\n  Note right of B: Processing\n  alt Success\n    B->>C: Forward\n    C-->>B: Ack\n    B-->>-A: 200 OK\n  else Failure\n    B--xA: 500 Err\n  end\n",
        core_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "sequence",
        "loop_and_self",
        "sequenceDiagram\n  autonumber\n  Client->>Server: Connect\n  loop Heartbeat\n    Server->>Server: Check\n    Server-->>Client: Ping\n  end\n",
        &[80, 40, 20],
        both_modes,
    );

    // 3. class
    add_matrix(
        &mut cases,
        "class",
        "red_smoke",
        "classDiagram\nAnimal <|-- Duck\nAnimal : +int age",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "class",
        "methods_relations",
        "classDiagram\n  class Shape {\n    <<interface>>\n    +draw()\n    #double area\n  }\n  class Circle {\n    -double radius\n    +draw()\n  }\n  Shape <|.. Circle\n  Canvas \"1\" *-- \"*\" Shape : contains\n",
        core_widths,
        both_modes,
    );

    // 4. state
    add_matrix(
        &mut cases,
        "state",
        "red_smoke",
        "stateDiagram-v2\n[*] --> Still",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "state",
        "composite_and_choice",
        "stateDiagram-v2\n  [*] --> Idle\n  state Active {\n    [*] --> Running\n    Running --> Paused : pause\n    Paused --> Running : resume\n  }\n  Idle --> Active : start\n  Active --> [*] : stop\n",
        core_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "state",
        "v1_direction_lr",
        "stateDiagram\n  direction LR\n  [*] --> Ready\n  Ready --> Done : finish\n  Done --> [*]\n",
        &[80, 40, 20],
        both_modes,
    );

    // 5. er
    add_matrix(
        &mut cases,
        "er",
        "red_smoke",
        "erDiagram\nCUSTOMER ||--o{ ORDER : places",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "er",
        "attributes_multi",
        "erDiagram\n  USER {\n    int id PK\n    string email UK\n  }\n  POST {\n    int id PK\n    int author_id FK\n    string title\n  }\n  USER ||--o{ POST : writes\n  POST }o--o{ TAG : has\n",
        core_widths,
        both_modes,
    );

    // 6. gantt
    add_matrix(
        &mut cases,
        "gantt",
        "red_smoke",
        "gantt\ndateFormat YYYY-MM-DD\nCode :a1, 2026-01-01, 10d",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "gantt",
        "sections_milestones",
        "gantt\n  title Release Plan\n  dateFormat YYYY-MM-DD\n  todayMarker off\n  section Build\n  Compile :done, b1, 2026-01-01, 3d\n  Test :active, crit, b2, after b1, 2d\n  section Ship\n  Release :milestone, m1, after b2, 0d\n",
        core_widths,
        both_modes,
    );

    // 7. git_graph
    add_matrix(
        &mut cases,
        "git_graph",
        "red_smoke",
        "gitGraph\ncommit\nbranch dev\ncommit",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "git_graph",
        "merge_tag_cherrypick",
        "gitGraph\n  commit id:\"init\"\n  branch feat\n  commit id:\"f1\"\n  checkout main\n  commit id:\"m1\" type:HIGHLIGHT\n  merge feat id:\"merge\" tag:\"v1.0\"\n",
        core_widths,
        both_modes,
    );

    // 8. mindmap
    add_matrix(
        &mut cases,
        "mindmap",
        "red_smoke",
        "mindmap\n  root\n    Editor",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "mindmap",
        "deep_tree",
        "mindmap\n  root((Mermaid))\n    Origins\n      Long history\n      Popularisation\n    Research\n      On effectiveness\n      On Automatic creation\n    Tools\n      Pen and paper\n      Mermaid\n",
        core_widths,
        both_modes,
    );

    // 9. pie
    add_matrix(
        &mut cases,
        "pie",
        "red_smoke",
        "pie\n\"Dogs\" : 40\n\"Cats\" : 60",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "pie",
        "showdata_title",
        "pie showData\n  title Budget Allocation\n  \"Engineering\" : 45.5\n  \"Design\" : 20\n  \"Operations\" : 34.5\n",
        core_widths,
        both_modes,
    );

    // 10. timeline
    add_matrix(
        &mut cases,
        "timeline",
        "red_smoke",
        "timeline\n2024 : First",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "timeline",
        "sections_periods",
        "timeline\n  title History of Tools\n  section Early\n    2020 : Prototype\n         : Alpha\n    2021 : Beta\n  section Modern\n    2024 : Release 1.0\n",
        core_widths,
        both_modes,
    );

    // 11. xychart
    add_matrix(
        &mut cases,
        "xychart",
        "red_smoke",
        "xychart-beta\nx-axis [jan, feb]\nbar [30, 60]",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "xychart",
        "bar_and_line",
        "xychart-beta\n  title \"Monthly Revenue\"\n  x-axis [q1, q2, q3, q4]\n  y-axis \"USD\" 0 --> 100\n  bar [25, 50, 75, 90]\n  line [20, 45, 70, 95]\n",
        core_widths,
        both_modes,
    );

    // 12. journey
    add_matrix(
        &mut cases,
        "journey",
        "red_smoke",
        "journey\nsection Work\nReview: 5: Me",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "journey",
        "multi_section_actors",
        "journey\n  title My Working Day\n  section Morning\n    Make tea: 5: Me\n    Go upstairs: 3: Me\n    Standup: 4: Me, Team\n  section Afternoon\n    Code review: 5: Me, Peer\n    Deploy: 2: Ops\n",
        core_widths,
        both_modes,
    );

    // 13. block
    add_matrix(
        &mut cases,
        "block",
        "red_smoke",
        "block-beta\ncolumns 2\nLeft Right",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "block",
        "spans_and_edges",
        "block-beta\n  columns 3\n  A[\"Frontend\"]:2 space\n  B[\"API\"]:1 C[\"Cache\"]:1 D[\"DB\"]:1\n  A --> B\n  B --> C\n  B --> D\n",
        core_widths,
        both_modes,
    );

    // 14. c4
    add_matrix(
        &mut cases,
        "c4",
        "red_smoke",
        "C4Context\nPerson(u, \"Writer\")",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "c4",
        "boundary_and_rel",
        "C4Dynamic\n  Person(user, \"Customer\")\n  Boundary(zone, \"Services\") {\n    Container(api, \"API\", \"Rust\", \"Serves requests\")\n  }\n  Rel_Back(api, user, \"Replies\", \"HTTPS\")\n",
        core_widths,
        both_modes,
    );

    // 15. architecture
    add_matrix(
        &mut cases,
        "architecture",
        "red_smoke",
        "architecture-beta\nservice db(database)[Store]",
        full_widths,
        both_modes,
    );
    add_matrix(
        &mut cases,
        "architecture",
        "group_and_edges",
        "architecture-beta\n  group cloud(cloud)[Cloud]\n  service api(server)[API] in cloud\n  service db(database)[Database] in cloud\n  api:R --> L:db\n",
        core_widths,
        both_modes,
    );

    // 16. CJK, Emoji, ZWJ labels (from red/src/mermaid.rs)
    add_matrix(
        &mut cases,
        "flowchart",
        "cjk_emoji_red",
        "flowchart TD\nA[開始 🚀] --> B[👩‍💻 Code]",
        &[80, 40, 20, 12],
        both_modes,
    );
    add_matrix(
        &mut cases,
        "sequence",
        "cjk_emoji_seq",
        "sequenceDiagram\n  Alice->>Bob: こんにちは 👋\n  Bob-->>Alice: 世界 🌍\n",
        &[80, 40, 20],
        both_modes,
    );

    // 17. Control characters, HTML entities, bidi overrides (from red/src/mermaid.rs)
    for (idx, (family, body)) in [
        (
            "flowchart",
            "flowchart TD\nA[\"a\x1b[31mred\x07\"] --> B[\"\u{202e}bidi \u{9b}2J\"]",
        ),
        (
            "flowchart",
            "flowchart TD\nA[\"#27;[31mred #7;\"] --> B[\"&#27;[2J x\"]",
        ),
        ("sequence", "sequenceDiagram\nA->>B: \x1b]52;c;eA==\x07"),
        ("pie", "pie\n\"\x1b[2J\" : 1"),
        ("error", "\x1b[31mnonsense"),
    ]
    .into_iter()
    .enumerate()
    {
        add_matrix(
            &mut cases,
            family,
            &format!("control_char_{idx}"),
            body,
            &[80, 12],
            &[false],
        );
    }

    // 18. Unsupported kinds, parse errors, empty inputs, and tangled resource-limit graph
    for (tag, body) in [
        ("unsupported_kanban", "kanban\nTodo\n  task[Write]"),
        ("unsupported_sankey", "sankey-beta\nA,B,10"),
        ("unsupported_packet", "packet-beta\n0-7: \"Header\""),
        ("parse_error_garbage", "not a diagram"),
        ("parse_error_empty", ""),
        ("parse_error_whitespace", "   \n\t\n"),
        ("parse_error_broken_flow", "flowchart TD\nA -->"),
    ] {
        cases.push(RenderCase {
            name: format!("error_{tag}_unicode_w80"),
            family: "error".into(),
            body: body.into(),
            width: 80,
            ascii: false,
            layout_profile: "Standard",
            graph_presentation: "Strict",
        });
    }

    // Tangled complete 11-node directed graph (from red/src/mermaid.rs)
    let mut tangled = "flowchart TD\n".to_string();
    for from in 0..11 {
        for to in 0..11 {
            if from != to {
                tangled.push_str(&format!("n{from}-->n{to};"));
            }
        }
        tangled.push('\n');
    }
    cases.push(RenderCase {
        name: "error_tangled_k11_unicode_w100".into(),
        family: "flowchart".into(),
        body: tangled,
        width: 100,
        ascii: false,
        layout_profile: "Auto",
        graph_presentation: "Adaptive",
    });

    // Cached/budget test bodies from red/src/mermaid.rs & markdown_mermaid.rs
    add_matrix(
        &mut cases,
        "flowchart",
        "red_cached",
        "flowchart TD\nCached-->Twice",
        &[40, 41],
        &[false],
    );
    add_matrix(
        &mut cases,
        "flowchart",
        "red_budget",
        "flowchart TD\nBudget-->Spent",
        &[40, 41],
        &[false],
    );
    add_matrix(
        &mut cases,
        "flowchart",
        "red_motion",
        "flowchart TD\n    A[Start] --> B[End]\n",
        &[72, 40],
        both_modes,
    );

    cases
}
