//! Демо-граф, показывающий работу скриптового движка при первом запуске.

use crate::graph::{Edge, GlobalVar, Graph};

const GAMEPLAY_SCRIPT: &str = r#"if has_pickaxe {
    set_active("Mining", true);
    set_edge_color("Gameplay", "Mining", "green");
    log("Pickaxe found: mining branch enabled");
} else {
    set_active("Mining", false);
    set_edge_color("Gameplay", "Mining", "red");
    log("No pickaxe: mining branch disabled");
}"#;

const UPSCALER_SCRIPT: &str = r#"if upscaling {
    set_active("TAAU", true);
    set_active("Motion Vectors", true);
    set_edge_color("Upscaler", "TAAU", "green");
    set_edge_color("Upscaler", "Motion Vectors", "green");
    log("Upscaling ON: TAAU + Motion Vectors enabled");
} else {
    set_active("TAAU", false);
    set_active("Motion Vectors", false);
    set_edge_color("Upscaler", "TAAU", "gray");
    set_edge_color("Upscaler", "Motion Vectors", "gray");
    log("Upscaling OFF: TAAU + Motion Vectors disabled");
}"#;

pub fn demo_graph() -> Graph {
    let mut graph = Graph::new();

    let gameplay = graph.add_node("Gameplay".into(), [80.0, 120.0]);
    let mining = graph.add_node("Mining".into(), [460.0, 120.0]);
    let upscaler = graph.add_node("Upscaler".into(), [80.0, 430.0]);
    let taa_u = graph.add_node("TAAU".into(), [460.0, 400.0]);
    let motion = graph.add_node("Motion Vectors".into(), [460.0, 560.0]);

    graph.nodes[gameplay].note = "Основная ветка геймплея".into();
    graph.nodes[gameplay].color = "blue".into();
    graph.nodes[gameplay].script = GAMEPLAY_SCRIPT.into();
    graph.nodes[gameplay].size = [230.0, 150.0];

    graph.nodes[mining].note = "Требуется ломик для добычи".into();
    graph.nodes[mining].color = "orange".into();

    graph.nodes[upscaler].note = "Входной пункт рендер-пайплайна".into();
    graph.nodes[upscaler].color = "green".into();
    graph.nodes[upscaler].script = UPSCALER_SCRIPT.into();
    graph.nodes[upscaler].size = [230.0, 150.0];

    graph.nodes[taa_u].note = "Темпоральный апскейлинг (TAAU)".into();
    graph.nodes[motion].note = "Векторы движения, вход для TAAU".into();

    graph.edges.push(Edge {
        from: "Gameplay".into(),
        to: "Mining".into(),
        label: "pickaxe?".into(),
        color: "gray".into(),
    });
    graph.edges.push(Edge {
        from: "Upscaler".into(),
        to: "TAAU".into(),
        label: "if true".into(),
        color: "gray".into(),
    });
    graph.edges.push(Edge {
        from: "Upscaler".into(),
        to: "Motion Vectors".into(),
        label: "if true".into(),
        color: "gray".into(),
    });
    graph.edges.push(Edge {
        from: "Motion Vectors".into(),
        to: "TAAU".into(),
        label: "input".into(),
        color: "gray".into(),
    });

    graph.vars.push(GlobalVar {
        name: "upscaling".into(),
        value: true,
    });
    graph.vars.push(GlobalVar {
        name: "has_pickaxe".into(),
        value: true,
    });

    graph.next_id = 6;
    graph
}
