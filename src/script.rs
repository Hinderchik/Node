// src/script.rs
use rhai::{Engine, Scope};
use std::sync::Mutex;
use crate::graph::{GlobalVar, Graph};

enum Action {
    SetActive(String, bool),
    SetEdgeColor(String, String, String),
    Log(String),
}

static ACTIONS: Mutex<Vec<Action>> = Mutex::new(Vec::new());

pub fn api_set_active(name: String, active: bool) {
    if let Ok(mut q) = ACTIONS.lock() { q.push(Action::SetActive(name, active)); }
}

pub fn api_set_edge_color(from: String, to: String, color: String) {
    if let Ok(mut q) = ACTIONS.lock() { q.push(Action::SetEdgeColor(from, to, color)); }
}

pub fn api_log(msg: String) {
    if let Ok(mut q) = ACTIONS.lock() { q.push(Action::Log(msg)); }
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

    pub fn run_node(&self, graph: &mut Graph, node_id: &str, script: &str, vars: &[GlobalVar]) -> Vec<String> {
        let guard = ACTIONS.lock().unwrap_or_else(|e| e.into_inner());
        guard.clear();
        let mut scope = Scope::new();
        for v in vars { scope.push(v.name.clone(), v.value); }
        let res = self.engine.eval_with_scope(&mut scope, script);
        let actions = std::mem::take(&mut *guard);
        drop(guard);

        let mut logs = Vec::new();
        for act in actions {
            match act {
                Action::SetActive(name, val) => {
                    if let Some(n) = graph.nodes.iter_mut().find(|n| n.id == name) {
                        n.enabled = val;
                    }
                    logs.push(format!("[{node_id}] set_active(\"{name}\", {val})"));
                }
                Action::SetEdgeColor(from, to, col) => {
                    let col_norm = match col.to_lowercase().as_str() {
                        "red" => "red", "green" => "green", "blue" => "blue", "orange" => "orange", _ => "gray"
                    }.to_string();
                    if let Some(e) = graph.edges.iter_mut().find(|e| e.from == from && e.to == to) {
                        e.color = col_norm.clone();
                    }
                    logs.push(format!("[{node_id}] set_edge_color(\"{from}\", \"{to}\", \"{col_norm}\")"));
                }
                Action::Log(txt) => logs.push(format!("[{node_id}] {txt}")),
            }
        }
        if let Err(e) = res {
            logs.push(format!("[{node_id}] script error: {e}"));
        }
        logs
    }
}
