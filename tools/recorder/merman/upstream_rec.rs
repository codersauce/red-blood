//! Records arbitrary Mermaid JSONL test cases against merman 0.13.1
//! and benchmarks merman 0.13.1 across all 15 enabled diagram families.

use merman::ascii::{
    AsciiGraphPresentation, AsciiLayoutProfile, AsciiOutputOutcome, AsciiRenderOptions,
    AsciiViewportPolicy, OverflowPolicy,
};
use merman::{AsciiRequest, OperationControl, RenderOutput, RenderRequest, Renderer};
use serde_json::{Value as Json, json};
use std::io::{self, BufRead};
use std::time::Instant;

pub fn record_jsonl() {
    let stdin = io::stdin();
    let renderer = Renderer::new();
    for line in stdin.lock().lines() {
        let line = line.expect("read stdin line");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let spec: Json = serde_json::from_str(trimmed).expect("parse input jsonl");
        let name = spec["name"].as_str().expect("name").to_string();
        let family = spec["family"].as_str().expect("family").to_string();
        let body = spec["body"].as_str().expect("body").to_string();
        let width = spec["width"].as_u64().expect("width") as usize;
        let ascii = spec["ascii"].as_bool().expect("ascii");
        let layout_profile = spec["layout_profile"]
            .as_str()
            .expect("layout_profile")
            .to_string();
        let graph_presentation = spec["graph_presentation"]
            .as_str()
            .expect("graph_presentation")
            .to_string();

        let mut options = if ascii {
            AsciiRenderOptions::ascii()
        } else {
            AsciiRenderOptions::unicode()
        };
        match layout_profile.as_str() {
            "Auto" => options = options.with_layout_profile(AsciiLayoutProfile::Auto),
            "Compact" => options = options.with_layout_profile(AsciiLayoutProfile::Compact),
            "Standard" => {}
            other => panic!("unknown layout_profile: {other}"),
        }
        match graph_presentation.as_str() {
            "Adaptive" => {
                options = options.with_graph_presentation(AsciiGraphPresentation::Adaptive)
            }
            "Strict" => {}
            other => panic!("unknown graph_presentation: {other}"),
        }

        let request = AsciiRequest {
            options,
            viewport: AsciiViewportPolicy::with_max_width(width)
                .overflow(OverflowPolicy::Fallback),
            ..AsciiRequest::default()
        };

        let result = renderer.render(RenderRequest::ascii(
            &body,
            OperationControl::new(),
            request,
        ));

        let (ok, outcome, projection, text, error) = match result {
            Ok(RenderOutput::Ascii(Some(output))) => {
                let outcome = match output.outcome {
                    AsciiOutputOutcome::Primary => "Primary",
                    AsciiOutputOutcome::WideAllowed => "WideAllowed",
                    AsciiOutputOutcome::Fallback => "Fallback",
                    AsciiOutputOutcome::Empty => "Empty",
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

        let out = json!({
            "name": name,
            "family": family,
            "body": body,
            "width": width,
            "ascii": ascii,
            "layout_profile": layout_profile,
            "graph_presentation": graph_presentation,
            "ok": ok,
            "outcome": outcome,
            "projection": projection,
            "text": text,
            "error": error,
        });
        println!("{out}");
    }
}

pub fn bench() {
    let iters: usize = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let cases = bench_cases();
    let renderer = Renderer::new();
    let mut total_avg_ms = 0.0_f64;

    println!("Rust merman 0.13.1 release benchmark ({iters} iterations per family):");
    for (family, body, lp, gp) in &cases {
        let mut options = AsciiRenderOptions::unicode();
        if *lp == "Auto" {
            options = options.with_layout_profile(AsciiLayoutProfile::Auto);
        }
        if *gp == "Adaptive" {
            options = options.with_graph_presentation(AsciiGraphPresentation::Adaptive);
        }
        let request = AsciiRequest {
            options,
            viewport: AsciiViewportPolicy::with_max_width(80).overflow(OverflowPolicy::Fallback),
            ..AsciiRequest::default()
        };

        // Warmup
        for _ in 0..5 {
            let _ = renderer
                .render(RenderRequest::ascii(
                    body,
                    OperationControl::new(),
                    request.clone(),
                ))
                .expect("warmup render ok");
        }

        let start = Instant::now();
        let mut bytes = 0usize;
        for _ in 0..iters {
            let out = renderer
                .render(RenderRequest::ascii(
                    body,
                    OperationControl::new(),
                    request.clone(),
                ))
                .expect("bench render ok");
            if let RenderOutput::Ascii(Some(a)) = out {
                bytes = bytes.wrapping_add(a.text.len());
            }
        }
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        let avg_ms = elapsed_ms / (iters as f64);
        total_avg_ms += avg_ms;
        println!(
            "  {family:15} avg={avg_ms:8.4} ms  total={elapsed_ms:8.2} ms  (sink={bytes})"
        );
    }
    println!("  {:15} sum={total_avg_ms:8.4} ms", "ALL_15_FAMILIES");
}

fn bench_cases() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        (
            "flowchart",
            "flowchart TD\n  subgraph Auth\n    A[Login] --> B{Valid?}\n  end\n  B -->|Yes| C((Home))\n  B -->|No| D[Error]\n  D -.-> A\n  C --> E[Dashboard]\n  E --> F[Settings]\n",
            "Auto",
            "Adaptive",
        ),
        (
            "sequence",
            "sequenceDiagram\n  autonumber\n  participant A as Alice\n  participant B as Bob\n  participant C as Carol\n  A->>+B: Request\n  Note right of B: Processing\n  alt Success\n    B->>C: Forward\n    C-->>B: Ack\n    B-->>-A: 200 OK\n  else Failure\n    B--xA: 500 Err\n  end\n",
            "Auto",
            "Strict",
        ),
        (
            "class",
            "classDiagram\n  class Shape {\n    <<interface>>\n    +draw()\n    #double area\n  }\n  class Circle {\n    -double radius\n    +draw()\n  }\n  class Rect {\n    -double w\n    -double h\n    +draw()\n  }\n  Shape <|.. Circle\n  Shape <|.. Rect\n  Canvas \"1\" *-- \"*\" Shape : contains\n",
            "Standard",
            "Strict",
        ),
        (
            "state",
            "stateDiagram-v2\n  [*] --> Idle\n  state Active {\n    [*] --> Running\n    Running --> Paused : pause\n    Paused --> Running : resume\n  }\n  Idle --> Active : start\n  Active --> [*] : stop\n",
            "Standard",
            "Adaptive",
        ),
        (
            "er",
            "erDiagram\n  USER {\n    int id PK\n    string email UK\n  }\n  POST {\n    int id PK\n    int author_id FK\n    string title\n  }\n  TAG {\n    int id PK\n    string name\n  }\n  USER ||--o{ POST : writes\n  POST }o--o{ TAG : has\n",
            "Standard",
            "Strict",
        ),
        (
            "gantt",
            "gantt\n  title Release Plan\n  dateFormat YYYY-MM-DD\n  excludes weekends\n  todayMarker off\n  section Build\n  Compile :done, b1, 2026-01-01, 3d\n  Test :active, crit, b2, after b1, 4d\n  section Ship\n  Release :milestone, m1, after b2, 0d\n  Monitor :b3, after m1, 2d\n",
            "Standard",
            "Strict",
        ),
        (
            "git_graph",
            "gitGraph\n  commit id:\"init\"\n  branch feat\n  commit id:\"f1\"\n  commit id:\"f2\"\n  checkout main\n  commit id:\"m1\" type:HIGHLIGHT\n  cherry-pick id:\"f1\"\n  merge feat id:\"merge\" tag:\"v1.0\"\n",
            "Standard",
            "Strict",
        ),
        (
            "mindmap",
            "mindmap\n  root((Mermaid))\n    Origins\n      Long history\n      Popularisation\n    Research\n      On effectiveness\n      On Automatic creation\n    Tools\n      Pen and paper\n      Mermaid\n",
            "Standard",
            "Strict",
        ),
        (
            "pie",
            "pie showData\n  title Budget Allocation\n  \"Engineering\" : 45.5\n  \"Design\" : 20\n  \"Operations\" : 22.5\n  \"Marketing\" : 12\n",
            "Standard",
            "Strict",
        ),
        (
            "timeline",
            "timeline\n  title History of Tools\n  section Early\n    2020 : Prototype\n         : Alpha\n    2021 : Beta\n  section Modern\n    2024 : Release 1.0\n    2026 : Release 2.0\n",
            "Standard",
            "Strict",
        ),
        (
            "xychart",
            "xychart-beta\n  title \"Monthly Revenue\"\n  x-axis [q1, q2, q3, q4, q5, q6]\n  y-axis \"USD\" -20 --> 100\n  bar [25, 50, 75, 90, 60, -10]\n  line [20, 45, 70, 95, 65, 5]\n",
            "Standard",
            "Strict",
        ),
        (
            "journey",
            "journey\n  title My Working Day\n  section Morning\n    Make tea: 5: Me\n    Go upstairs: 3: Me\n    Standup: 4: Me, Team\n  section Afternoon\n    Code review: 5: Me, Peer\n    Deploy: 2: Ops, Me\n",
            "Standard",
            "Strict",
        ),
        (
            "block",
            "block-beta\n  columns 3\n  A[\"Frontend\"]:2 space\n  B[\"API\"]:1 C[\"Cache\"]:1 D[\"DB\"]:1\n  A --> B\n  B --> C\n  B --> D\n",
            "Standard",
            "Strict",
        ),
        (
            "c4",
            "C4Container\n  title Banking Platform\n  Person(user, \"Customer\")\n  System_Boundary(zone, \"Services\") {\n    Container(web, \"Web\", \"TS\", \"UI\")\n    Container(api, \"API\", \"Rust\", \"Serves requests\")\n    ContainerDb(db, \"DB\", \"Postgres\", \"Data\")\n  }\n  Rel(user, web, \"Uses\", \"HTTPS\")\n  Rel(web, api, \"Calls\", \"JSON\")\n  Rel(api, db, \"Queries\", \"SQL\")\n",
            "Standard",
            "Strict",
        ),
        (
            "architecture",
            "architecture-beta\n  group cloud(cloud)[Cloud]\n  service edge(internet)[Edge]\n  service api(server)[API] in cloud\n  service db(database)[Database] in cloud\n  edge:R --> L:api\n  api:R --> L:db\n",
            "Standard",
            "Strict",
        ),
    ]
}
