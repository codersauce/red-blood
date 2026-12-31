//! Exercises dugong 0.13.1 across diverse graphs and writes JSONL layout fixtures.

use dugong::graphlib::{Graph, GraphOptions};
use dugong::{
    EdgeLabel, GraphLabel, LabelPos, NodeLabel, RankDir, WorkControl, WorkError, layout,
    layout_controlled,
};
use serde_json::{Value as Json, json};

struct CaseNode {
    id: String,
    width: f64,
    height: f64,
    parent: Option<String>,
}

struct CaseEdge {
    v: String,
    w: String,
    name: Option<String>,
    width: f64,
    height: f64,
    labelpos: LabelPos,
    labeloffset: f64,
    minlen: usize,
    weight: f64,
}

struct Case {
    name: String,
    directed: bool,
    multigraph: bool,
    compound: bool,
    graph: GraphLabel,
    nodes: Vec<CaseNode>,
    edges: Vec<CaseEdge>,
    work_limit: Option<usize>,
}

impl Case {
    fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            directed: true,
            multigraph: false,
            compound: false,
            graph: GraphLabel::default(),
            nodes: Vec::new(),
            edges: Vec::new(),
            work_limit: None,
        }
    }

    fn node(mut self, id: &str, width: f64, height: f64) -> Self {
        self.nodes.push(CaseNode {
            id: id.into(),
            width,
            height,
            parent: None,
        });
        self
    }

    fn child(mut self, id: &str, width: f64, height: f64, parent: &str) -> Self {
        self.compound = true;
        self.nodes.push(CaseNode {
            id: id.into(),
            width,
            height,
            parent: Some(parent.into()),
        });
        self
    }

    fn edge(mut self, v: &str, w: &str) -> Self {
        self.edges.push(CaseEdge {
            v: v.into(),
            w: w.into(),
            name: None,
            width: 0.0,
            height: 0.0,
            labelpos: LabelPos::C,
            labeloffset: 0.0,
            minlen: 1,
            weight: 1.0,
        });
        self
    }

    fn edge_full(
        mut self,
        v: &str,
        w: &str,
        name: Option<&str>,
        width: f64,
        height: f64,
        labelpos: LabelPos,
        labeloffset: f64,
        minlen: usize,
        weight: f64,
    ) -> Self {
        if name.is_some() {
            self.multigraph = true;
        }
        self.edges.push(CaseEdge {
            v: v.into(),
            w: w.into(),
            name: name.map(Into::into),
            width,
            height,
            labelpos,
            labeloffset,
            minlen,
            weight,
        });
        self
    }
}

struct BudgetWork {
    remaining: usize,
}

impl WorkControl for BudgetWork {
    fn charge(&mut self, units: usize) -> Result<(), WorkError> {
        let Some(next) = self.remaining.checked_sub(units) else {
            return Err(WorkError::Interrupted);
        };
        self.remaining = next;
        Ok(())
    }
}

pub fn record() {
    let cases = build_cases();
    for case in &cases {
        println!("{}", run_case(case));
    }
}

fn rankdir_str(dir: RankDir) -> &'static str {
    match dir {
        RankDir::TB => "TB",
        RankDir::BT => "BT",
        RankDir::LR => "LR",
        RankDir::RL => "RL",
    }
}

fn labelpos_str(pos: LabelPos) -> &'static str {
    match pos {
        LabelPos::C => "C",
        LabelPos::L => "L",
        LabelPos::R => "R",
    }
}

fn run_case(case: &Case) -> Json {
    let mut g = Graph::new(GraphOptions {
        directed: case.directed,
        multigraph: case.multigraph,
        compound: case.compound,
    });
    g.set_graph(case.graph.clone());
    g.set_default_edge_label(EdgeLabel::default);

    for n in &case.nodes {
        g.set_node(
            &n.id,
            NodeLabel {
                width: n.width,
                height: n.height,
                ..Default::default()
            },
        );
    }
    for n in &case.nodes {
        if let Some(parent) = &n.parent {
            g.set_parent(&n.id, parent);
        }
    }
    for e in &case.edges {
        let label = EdgeLabel {
            width: e.width,
            height: e.height,
            labelpos: e.labelpos,
            labeloffset: e.labeloffset,
            minlen: e.minlen,
            weight: e.weight,
            ..Default::default()
        };
        if let Some(name) = &e.name {
            g.set_edge_named(&e.v, &e.w, Some(name), Some(label));
        } else {
            g.set_edge_with_label(&e.v, &e.w, label);
        }
    }

    let result = match case.work_limit {
        Some(limit) => {
            let mut work = BudgetWork { remaining: limit };
            layout_controlled(&mut g, &mut work)
        }
        None => layout(&mut g),
    };

    let input_nodes: Vec<Json> = case
        .nodes
        .iter()
        .map(|n| {
            json!({
                "id": n.id,
                "width": n.width,
                "height": n.height,
                "parent": n.parent,
            })
        })
        .collect();
    let input_edges: Vec<Json> = case
        .edges
        .iter()
        .map(|e| {
            json!({
                "v": e.v,
                "w": e.w,
                "name": e.name,
                "width": e.width,
                "height": e.height,
                "labelpos": labelpos_str(e.labelpos),
                "labeloffset": e.labeloffset,
                "minlen": e.minlen,
                "weight": e.weight,
            })
        })
        .collect();

    let (ok, error, width, height, out_nodes, out_edges) = match result {
        Ok(()) => {
            let mut nodes: Vec<Json> = g
                .nodes()
                .into_iter()
                .map(|id| {
                    let lbl = g.node(&id).unwrap();
                    json!({
                        "id": id,
                        "width": lbl.width,
                        "height": lbl.height,
                        "x": lbl.x,
                        "y": lbl.y,
                        "rank": lbl.rank,
                        "order": lbl.order,
                    })
                })
                .collect();
            nodes.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));

            let mut edge_keys: Vec<_> = g.edges().cloned().collect();
            edge_keys.sort_by(|a, b| (&a.v, &a.w, &a.name).cmp(&(&b.v, &b.w, &b.name)));
            let edges: Vec<Json> = edge_keys
                .into_iter()
                .map(|key| {
                    let lbl = g.edge(&key.v, &key.w, key.name.as_deref()).unwrap();
                    let points: Vec<Json> = lbl
                        .points
                        .iter()
                        .map(|p| json!({"x": p.x, "y": p.y}))
                        .collect();
                    json!({
                        "v": key.v,
                        "w": key.w,
                        "name": key.name,
                        "x": lbl.x,
                        "y": lbl.y,
                        "points": points,
                    })
                })
                .collect();
            (
                true,
                None,
                Some(g.graph().width),
                Some(g.graph().height),
                nodes,
                edges,
            )
        }
        Err(err) => (false, Some(err.to_string()), None, None, Vec::new(), Vec::new()),
    };

    json!({
        "name": case.name,
        "directed": case.directed,
        "multigraph": case.multigraph,
        "compound": case.compound,
        "graph": {
            "rankdir": rankdir_str(case.graph.rankdir),
            "nodesep": case.graph.nodesep,
            "ranksep": case.graph.ranksep,
            "edgesep": case.graph.edgesep,
            "marginx": case.graph.marginx,
            "marginy": case.graph.marginy,
            "align": case.graph.align,
            "ranker": case.graph.ranker,
            "acyclicer": case.graph.acyclicer,
        },
        "nodes": input_nodes,
        "edges": input_edges,
        "work_limit": case.work_limit,
        "ok": ok,
        "error": error,
        "width": width,
        "height": height,
        "out_nodes": out_nodes,
        "out_edges": out_edges,
    })
}

fn build_cases() -> Vec<Case> {
    let mut cases = Vec::new();

    // 1. Trivial / edge cases
    cases.push(Case::new("empty_graph"));
    cases.push(Case::new("single_node").node("a", 50.0, 100.0));
    cases.push(Case::new("single_node_zero").node("a", 0.0, 0.0));
    {
        let mut c = Case::new("single_node_margins").node("a", 60.0, 30.0);
        c.graph.marginx = 15.0;
        c.graph.marginy = 25.0;
        cases.push(c);
    }

    // 2. Chains in all 4 directions
    for dir in [RankDir::TB, RankDir::BT, RankDir::LR, RankDir::RL] {
        let mut c = Case::new(format!("chain3_{}", rankdir_str(dir)))
            .node("a", 50.0, 30.0)
            .node("b", 80.0, 40.0)
            .node("c", 60.0, 20.0)
            .edge("a", "b")
            .edge("b", "c");
        c.graph.rankdir = dir;
        cases.push(c);
    }

    // 3. Diamonds with all rankers and alignments
    for ranker in [None, Some("network-simplex"), Some("tight-tree"), Some("longest-path")] {
        let rname = ranker.unwrap_or("default");
        let mut c = Case::new(format!("diamond_ranker_{rname}"))
            .node("a", 40.0, 20.0)
            .node("b", 60.0, 30.0)
            .node("c", 50.0, 25.0)
            .node("d", 70.0, 35.0)
            .edge("a", "b")
            .edge("a", "c")
            .edge("b", "d")
            .edge("c", "d");
        c.graph.ranker = ranker.map(Into::into);
        cases.push(c);
    }

    for align in ["UL", "UR", "DL", "DR"] {
        let mut c = Case::new(format!("unbalanced_align_{align}"))
            .node("a", 40.0, 20.0)
            .node("b", 40.0, 20.0)
            .node("c", 80.0, 20.0)
            .node("d", 40.0, 20.0)
            .node("e", 40.0, 20.0)
            .edge("a", "b")
            .edge("a", "c")
            .edge("b", "d")
            .edge("c", "d")
            .edge("c", "e");
        c.graph.align = Some(align.into());
        cases.push(c);
    }

    // 4. Long edges (multi-rank spans) and ranker differences
    for ranker in ["network-simplex", "tight-tree", "longest-path"] {
        let mut c = Case::new(format!("long_span_{ranker}"))
            .node("a", 40.0, 20.0)
            .node("b", 40.0, 20.0)
            .node("c", 40.0, 20.0)
            .node("d", 40.0, 20.0)
            .node("e", 40.0, 20.0)
            .node("f", 40.0, 20.0)
            .node("g", 40.0, 20.0)
            .node("h", 40.0, 20.0)
            .edge("a", "b")
            .edge("b", "c")
            .edge("c", "d")
            .edge("d", "h")
            .edge("a", "e")
            .edge("e", "g")
            .edge("g", "h")
            .edge("a", "f")
            .edge("f", "g");
        c.graph.ranker = Some(ranker.into());
        cases.push(c);
    }

    // 5. Cycles / feedback edges (dfs and greedy acyclicer)
    for acyc in [None, Some("dfs"), Some("greedy")] {
        let aname = acyc.unwrap_or("default");
        let mut c2 = Case::new(format!("cycle2_{aname}"))
            .node("a", 40.0, 20.0)
            .node("b", 40.0, 20.0)
            .edge("a", "b")
            .edge("b", "a");
        c2.graph.acyclicer = acyc.map(Into::into);
        cases.push(c2);

        let mut c3 = Case::new(format!("cycle3_weighted_{aname}"))
            .node("a", 40.0, 20.0)
            .node("b", 40.0, 20.0)
            .node("c", 40.0, 20.0)
            .node("d", 40.0, 20.0)
            .edge_full("a", "b", None, 0.0, 0.0, LabelPos::C, 0.0, 1, 5.0)
            .edge_full("b", "c", None, 0.0, 0.0, LabelPos::C, 0.0, 1, 3.0)
            .edge_full("c", "a", None, 0.0, 0.0, LabelPos::C, 0.0, 1, 1.0)
            .edge_full("b", "d", None, 0.0, 0.0, LabelPos::C, 0.0, 1, 2.0)
            .edge_full("d", "a", None, 0.0, 0.0, LabelPos::C, 0.0, 1, 0.5);
        c3.graph.acyclicer = acyc.map(Into::into);
        cases.push(c3);
    }

    // Zero/fractional weight greedy cycle
    for (tag, w) in [("zero", 0.0), ("frac", 0.25)] {
        let mut c = Case::new(format!("greedy_cycle_{tag}"))
            .node("a", 10.0, 10.0)
            .node("b", 10.0, 10.0)
            .edge_full("a", "b", None, 0.0, 0.0, LabelPos::C, 0.0, 1, w)
            .edge_full("b", "a", None, 0.0, 0.0, LabelPos::C, 0.0, 1, w);
        c.graph.acyclicer = Some("greedy".into());
        c.graph.ranker = Some("longest-path".into());
        cases.push(c);
    }

    // 6. Self-edges (single, multiple, labeled, all directions)
    for dir in [RankDir::TB, RankDir::BT, RankDir::LR, RankDir::RL] {
        let mut c = Case::new(format!("self_edge_{}", rankdir_str(dir)))
            .node("a", 60.0, 30.0)
            .node("b", 60.0, 30.0)
            .edge("a", "b")
            .edge_full("a", "a", Some("s1"), 20.0, 12.0, LabelPos::C, 5.0, 1, 1.0)
            .edge_full("b", "b", Some("s2"), 0.0, 0.0, LabelPos::C, 0.0, 1, 1.0);
        c.graph.rankdir = dir;
        cases.push(c);
    }
    cases.push(
        Case::new("multi_self_edges_on_same_node")
            .node("a", 50.0, 40.0)
            .edge_full("a", "a", Some("e1"), 10.0, 10.0, LabelPos::L, 4.0, 1, 1.0)
            .edge_full("a", "a", Some("e2"), 20.0, 15.0, LabelPos::R, 6.0, 1, 1.0)
            .edge_full("a", "a", Some("e3"), 0.0, 0.0, LabelPos::C, 0.0, 1, 1.0),
    );

    // 7. Multi-edges and edge labels (L, C, R, labeloffset, minlen)
    for pos in [LabelPos::L, LabelPos::C, LabelPos::R] {
        for dir in [RankDir::TB, RankDir::LR] {
            let mut c = Case::new(format!("edge_label_{}_{}", labelpos_str(pos), rankdir_str(dir)))
                .node("a", 50.0, 30.0)
                .node("b", 50.0, 30.0)
                .edge_full("a", "b", None, 40.0, 16.0, pos, 10.0, 1, 1.0);
            c.graph.rankdir = dir;
            cases.push(c);
        }
    }
    cases.push(
        Case::new("multiedges_parallel_labeled")
            .node("a", 50.0, 30.0)
            .node("b", 60.0, 30.0)
            .node("c", 50.0, 30.0)
            .edge_full("a", "b", Some("first"), 30.0, 12.0, LabelPos::L, 5.0, 1, 2.0)
            .edge_full("a", "b", Some("second"), 40.0, 14.0, LabelPos::R, 5.0, 1, 1.0)
            .edge_full("a", "b", Some("third"), 20.0, 10.0, LabelPos::C, 0.0, 2, 1.0)
            .edge_full("b", "a", Some("back"), 25.0, 10.0, LabelPos::C, 4.0, 1, 1.0)
            .edge("b", "c"),
    );

    // 8. Custom spacing and margins
    {
        let mut c = Case::new("custom_spacing_margins")
            .node("a", 40.0, 20.0)
            .node("b", 50.0, 30.0)
            .node("c", 60.0, 25.0)
            .node("d", 30.0, 40.0)
            .edge("a", "b")
            .edge("a", "c")
            .edge("b", "d")
            .edge("c", "d");
        c.graph.nodesep = 80.0;
        c.graph.ranksep = 120.0;
        c.graph.edgesep = 35.0;
        c.graph.marginx = 20.0;
        c.graph.marginy = 30.0;
        cases.push(c);
    }

    // 9. Compound graphs / nested subgraphs
    for dir in [RankDir::TB, RankDir::BT, RankDir::LR, RankDir::RL] {
        let mut c = Case::new(format!("compound_basic_{}", rankdir_str(dir)))
            .node("sg1", 0.0, 0.0)
            .node("sg2", 0.0, 0.0)
            .child("a", 50.0, 25.0, "sg1")
            .child("b", 50.0, 25.0, "sg1")
            .child("c", 60.0, 30.0, "sg2")
            .child("d", 40.0, 20.0, "sg2")
            .node("ext", 45.0, 25.0)
            .edge("a", "b")
            .edge("b", "c")
            .edge("c", "d")
            .edge("ext", "a")
            .edge("d", "ext");
        c.graph.rankdir = dir;
        cases.push(c);
    }

    // Deeply nested 3-level compound graph
    cases.push(
        Case::new("compound_nested_3_levels")
            .node("outer", 0.0, 0.0)
            .child("mid1", 0.0, 0.0, "outer")
            .child("mid2", 0.0, 0.0, "outer")
            .child("inner", 0.0, 0.0, "mid1")
            .child("a", 40.0, 20.0, "inner")
            .child("b", 50.0, 25.0, "inner")
            .child("c", 45.0, 20.0, "mid1")
            .child("d", 60.0, 30.0, "mid2")
            .child("e", 40.0, 20.0, "mid2")
            .node("outside", 50.0, 20.0)
            .edge("a", "b")
            .edge("b", "c")
            .edge("c", "d")
            .edge("d", "e")
            .edge("a", "e")
            .edge("outside", "a")
            .edge_full("e", "outside", None, 30.0, 12.0, LabelPos::C, 5.0, 1, 1.0),
    );

    // Empty subgraph + compound with self-edges and edge to/from cluster
    cases.push(
        Case::new("compound_empty_and_self")
            .node("empty_sg", 0.0, 0.0)
            .node("sg", 0.0, 0.0)
            .child("a", 40.0, 20.0, "sg")
            .child("b", 40.0, 20.0, "sg")
            .edge("a", "b")
            .edge("a", "a")
            .edge("b", "empty_sg"),
    );

    // Compound graph with multiple rankers
    for ranker in ["network-simplex", "tight-tree", "longest-path"] {
        let mut c = Case::new(format!("compound_ranker_{ranker}"))
            .node("g1", 0.0, 0.0)
            .node("g2", 0.0, 0.0)
            .child("n1", 40.0, 20.0, "g1")
            .child("n2", 50.0, 20.0, "g1")
            .child("n3", 45.0, 25.0, "g2")
            .child("n4", 35.0, 20.0, "g2")
            .edge("n1", "n2")
            .edge("n1", "n3")
            .edge("n2", "n4")
            .edge("n3", "n4");
        c.graph.ranker = Some(ranker.into());
        cases.push(c);
    }

    // 10. Disconnected components
    cases.push(
        Case::new("disconnected_components")
            .node("a1", 40.0, 20.0)
            .node("a2", 40.0, 20.0)
            .node("a3", 40.0, 20.0)
            .node("b1", 60.0, 30.0)
            .node("b2", 60.0, 30.0)
            .node("iso1", 30.0, 30.0)
            .node("iso2", 50.0, 15.0)
            .edge("a1", "a2")
            .edge("a2", "a3")
            .edge("b1", "b2"),
    );

    // 11. JS array-index numeric node IDs (ordering parity)
    cases.push(
        Case::new("numeric_node_ids")
            .node("10", 40.0, 20.0)
            .node("2", 40.0, 20.0)
            .node("0", 40.0, 20.0)
            .node("1", 40.0, 20.0)
            .node("a", 40.0, 20.0)
            .node("01", 40.0, 20.0)
            .edge("0", "2")
            .edge("0", "10")
            .edge("1", "a")
            .edge("2", "01")
            .edge("10", "01"),
    );

    // 12. Minlen = 0 cases (valid and degenerate)
    {
        let mut c = Case::new("minlen_zero_longest_path")
            .node("a", 40.0, 20.0)
            .node("b", 40.0, 20.0)
            .edge_full("a", "b", None, 0.0, 0.0, LabelPos::C, 0.0, 0, 1.0);
        c.graph.ranker = Some("longest-path".into());
        cases.push(c);
    }
    {
        let c = Case::new("minlen_zero_with_other_path")
            .node("a", 40.0, 20.0)
            .node("b", 40.0, 20.0)
            .node("c", 40.0, 20.0)
            .edge_full("a", "b", None, 0.0, 0.0, LabelPos::C, 0.0, 0, 1.0)
            .edge("a", "c")
            .edge("c", "b");
        cases.push(c);
    }

    // 13. Crossing-heavy bipartite / layered graph (exercises barycenter, conflicts, cross_count, bk)
    {
        let mut c = Case::new("crossing_bipartite_4x4");
        for i in 0..4 {
            c = c.node(&format!("t{i}"), 40.0 + (i as f64) * 5.0, 20.0);
            c = c.node(&format!("b{i}"), 45.0, 25.0);
        }
        for (u, v) in [
            ("t0", "b3"),
            ("t0", "b1"),
            ("t1", "b2"),
            ("t1", "b0"),
            ("t2", "b3"),
            ("t2", "b0"),
            ("t3", "b1"),
            ("t3", "b2"),
        ] {
            c = c.edge(u, v);
        }
        cases.push(c);
    }

    // 14. Work-limit errors
    for limit in [0usize, 1, 10, 50, 200] {
        let mut c = Case::new(format!("work_limit_{limit}"))
            .node("sg", 0.0, 0.0)
            .child("a", 40.0, 20.0, "sg")
            .child("b", 40.0, 20.0, "sg")
            .child("c", 40.0, 20.0, "sg")
            .node("d", 40.0, 20.0)
            .edge_full("a", "b", Some("e1"), 12.0, 8.0, LabelPos::C, 0.0, 1, 1.0)
            .edge("b", "c")
            .edge("c", "d")
            .edge("d", "a");
        c.work_limit = Some(limit);
        cases.push(c);
    }

    // 15. Deterministic pseudo-random graphs covering DAGs, cycles, multigraphs, and compounds
    let mut rng = 0x5eed_cafe_1234_5678u64;
    let mut next_u64 = || {
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        rng
    };

    for idx in 0..32 {
        let n_nodes = 4 + ((next_u64() >> 33) as usize % 9); // 4..12 nodes
        let is_compound = idx % 3 == 0;
        let is_multi = idx % 4 == 1;
        let allow_cycles = idx % 2 == 1;
        let mut c = Case::new(format!("random_{idx:02}"));
        c.multigraph = is_multi;
        c.compound = is_compound;
        c.graph.rankdir = [RankDir::TB, RankDir::BT, RankDir::LR, RankDir::RL][idx % 4];
        c.graph.ranker = [
            None,
            Some("network-simplex"),
            Some("tight-tree"),
            Some("longest-path"),
        ][(idx / 4) % 4]
        .map(Into::into);
        c.graph.acyclicer = if idx % 5 == 0 {
            Some("greedy".into())
        } else {
            None
        };
        c.graph.align = [None, Some("UL"), Some("UR"), Some("DL"), Some("DR")][idx % 5]
            .map(Into::into);

        let n_groups = if is_compound { 2 } else { 0 };
        for g_idx in 0..n_groups {
            c.nodes.push(CaseNode {
                id: format!("g{g_idx}"),
                width: 0.0,
                height: 0.0,
                parent: None,
            });
        }
        for i in 0..n_nodes {
            let w = 20.0 + (((next_u64() >> 33) % 7) as f64) * 10.0;
            let h = 15.0 + (((next_u64() >> 33) % 5) as f64) * 5.0;
            let parent = if is_compound && (next_u64() >> 33) % 3 != 0 {
                Some(format!("g{}", (next_u64() >> 33) as usize % n_groups))
            } else {
                None
            };
            c.nodes.push(CaseNode {
                id: format!("n{i}"),
                width: w,
                height: h,
                parent,
            });
        }

        let n_edges = n_nodes + ((next_u64() >> 33) as usize % (n_nodes + 3));
        let mut seen = std::collections::BTreeSet::new();
        for e_idx in 0..n_edges {
            let mut u = (next_u64() >> 33) as usize % n_nodes;
            let mut v = (next_u64() >> 33) as usize % n_nodes;
            if !allow_cycles && u > v {
                std::mem::swap(&mut u, &mut v);
            }
            if !allow_cycles && u == v {
                v = (u + 1) % n_nodes;
                if u > v {
                    std::mem::swap(&mut u, &mut v);
                }
            }
            if !is_multi && !seen.insert((u, v)) {
                continue;
            }
            let has_label = (next_u64() >> 33) % 4 == 0;
            let (lw, lh) = if has_label { (24.0, 12.0) } else { (0.0, 0.0) };
            let pos = [LabelPos::C, LabelPos::L, LabelPos::R][(next_u64() >> 33) as usize % 3];
            let minlen = 1 + ((next_u64() >> 33) as usize % 2);
            let weight = 1.0 + ((next_u64() >> 33) % 3) as f64;
            let name = if is_multi {
                Some(format!("e{e_idx}"))
            } else {
                None
            };
            c.edges.push(CaseEdge {
                v: format!("n{u}"),
                w: format!("n{v}"),
                name,
                width: lw,
                height: lh,
                labelpos: pos,
                labeloffset: if has_label { 4.0 } else { 0.0 },
                minlen,
                weight,
            });
        }

        cases.push(c);
    }

    cases
}
