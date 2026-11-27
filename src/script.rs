//! Скриптовый движок: Rhai + API функций, влияющих на граф.

use rhai::{Engine, Scope, Dynamic};
use std::sync::Mutex;

use crate::graph::{GlobalVar, Graph};

enum Action {
    SetActive(String, bool),
    SetEdgeColor(String, String, String),
    Log(String),
}

static ACTIONS: Mutex<Vec<Action>> = Mutex::new(Vec::new());

pub fn api_set_active(name: String, active: bool) {
    if let Ok(mut queue) = ACTIONS.lock() { queue.push(Action::SetActive(name, active)); }
}

pub fn api_set_edge_color(from: String, to: String, color: String) {
    if let Ok(mut queue) = ACTIONS.lock() { queue.push(Action::SetEdgeColor(from, to, color)); }
}

pub fn api_log(msg: String) {
    if let Ok(mut queue) = ACTIONS.lock() { queue.push(Action::Log(msg)); }
}

pub struct ScriptEngine { engine: Engine }

impl ScriptEngine {
    pub fn new() -> Self {
        let mut engine = Engine::new();
        engine.register_fn("set_active", api_set_active);
        engine.register_fn("set_edge_color", api_set_edge_color);
        engine.register_fn("log", api_log);
        Self { engine }
    }

    pub fn run(
        &self,
        graph: &mut Graph,
        node_id: &str,
        script: &str,
        vars: &[GlobalVar],
    ) -> Vec<String> {
        // Очередь чистим ДО запуска: во время eval функции API сами
        // захватывают этот же мьютекс, поэтому держать его нельзя.
        if let Ok(mut queue) = ACTIONS.lock() {
            queue.clear();
        }

        let mut scope = Scope::new();
        for var in vars {
            scope.push(var.name.clone(), var.value);
        }
        let result = self.engine.eval_with_scope::<Dynamic>(&mut scope, script);

        let actions = match ACTIONS.lock() {
            Ok(mut queue) => std::mem::take(&mut *queue),
            Err(poisoned) => std::mem::take(&mut *poisoned.into_inner()),
        };

        let mut logs: Vec<String> = Vec::new();
        for action in actions {
            match action {
                Action::SetActive(name, enabled) => {
                    if let Some(idx) = graph.node_index(&name) { graph.nodes[idx].enabled = enabled; }
                    logs.push(format!("[{node_id}] set_active(\"{name}\", {enabled})"));
                }
                Action::SetEdgeColor(from, to, color) => {
                    let col = normalize_color(&color);
                    if let Some(idx) = graph.edge_index(&from, &to) { graph.edges[idx].color = col.clone(); }
                    logs.push(format!("[{node_id}] set_edge_color(\"{from}\", \"{to}\", \"{col}\")"));
                }
                Action::Log(message) => { logs.push(format!("[{node_id}] {message}")); }
            }
        }
        if let Err(e) = result {
            logs.push(format!("[{node_id}] SCRIPT ERROR: {e}"));
        }
        logs
    }
}

fn normalize_color(name: &str) -> String {
    let lower = name.to_lowercase();
    match lower.as_str() {
        "red" | "красный" | "красным" => "red".to_string(),
        "green" | "зеленый" | "зелёный" | "зеленым" | "зелёным" => "green".to_string(),
        "blue" | "синий" | "синим" => "blue".to_string(),
        "orange" | "оранжевый" | "оранжевым" => "orange".to_string(),
        _ => "gray".to_string(),
    }
}