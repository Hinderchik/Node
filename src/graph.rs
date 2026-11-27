//! Модель данных: узлы графа, связи, глобальные переменные, проект (сериализация).

use serde::{Deserialize, Serialize};

fn default_color() -> String {
    "gray".into()
}

fn default_true() -> bool {
    true
}

/// Узел на холсте.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    /// Уникальное имя узла; именно его используют скрипты (set_active и т.п.).
    pub id: String,
    /// Заметка / описание, отображается в теле узла.
    pub note: String,
    /// Скрипт на Rhai, выполняется при «Выполнить логику».
    pub script: String,
    /// Мировые координаты левого верхнего угла.
    pub pos: [f32; 2],
    /// Размер в мировых координатах.
    pub size: [f32; 2],
    /// Цвет обводки/заливки: "gray" | "red" | "green" | "blue" | "orange".
    #[serde(default = "default_color")]
    pub color: String,
    /// Включён ли узел (скрипты могут выключать его через set_active).
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// Связь (стрелка) между двумя узлами.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Edge {
    /// Имя узла-источника.
    pub from: String,
    /// Имя узла-приёмника.
    pub to: String,
    /// Текстовая метка, рисующаяся посередине кривой.
    #[serde(default)]
    pub label: String,
    /// Цвет связи: "gray" | "red" | "green" | "blue" | "orange".
    #[serde(default = "default_color")]
    pub color: String,
}

/// Глобальная булева переменная, доступная из всех скриптов.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GlobalVar {
    pub name: String,
    #[serde(default = "default_true")]
    pub value: bool,
}

/// Полный проект — то, что сохраняется в .json.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Project {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub vars: Vec<GlobalVar>,
    #[serde(default)]
    pub next_id: u32,
}

/// Живое состояние графа в приложении.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub vars: Vec<GlobalVar>,
    pub next_id: u32,
}

impl Graph {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    pub fn from_project(mut p: Project) -> Self {
        let fallback = p.nodes.iter().fold(1u32, |max, n| {
            n.id.trim_start_matches("Node ")
                .parse::<u32>()
                .map(|num| num + 1)
                .unwrap_or(max)
                .max(max)
        });
        let next_id = if p.next_id > 1 {
            p.next_id
        } else {
            fallback
        };
        Self {
            nodes: std::mem::take(&mut p.nodes),
            edges: std::mem::take(&mut p.edges),
            vars: std::mem::take(&mut p.vars),
            next_id,
        }
    }

    pub fn to_project(&self) -> Project {
        Project {
            nodes: self.nodes.clone(),
            edges: self.edges.clone(),
            vars: self.vars.clone(),
            next_id: self.next_id,
        }
    }

    /// Следующее свободное имя узла.
    pub fn take_next_title(&mut self) -> String {
        loop {
            let title = format!("Node {}", self.next_id);
            self.next_id += 1;
            if !self.nodes.iter().any(|n| n.id == title) {
                return title;
            }
        }
    }

    /// Создать узел; возвращает его индекс.
    pub fn add_node(&mut self, title: String, pos: [f32; 2]) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(Node {
            id: title,
            note: String::new(),
            script: String::new(),
            pos,
            size: [220.0, 120.0],
            color: "gray".into(),
            enabled: true,
        });
        idx
    }

    /// Создать связь; `None`, если такая уже есть или `from == to`.
    pub fn add_edge(&mut self, from: &str, to: &str) -> Option<usize> {
        if from == to {
            return None;
        }
        if self.edges.iter().any(|e| e.from == from && e.to == to) {
            return None;
        }
        let idx = self.edges.len();
        self.edges.push(Edge {
            from: from.to_string(),
            to: to.to_string(),
            label: String::new(),
            color: "gray".into(),
        });
        Some(idx)
    }

    /// Удалить узел и все его связи.
    pub fn remove_node(&mut self, idx: usize) {
        if idx >= self.nodes.len() {
            return;
        }
        let id = self.nodes[idx].id.clone();
        self.nodes.remove(idx);
        self.edges.retain(|e| e.from != id && e.to != id);
    }

    pub fn node_index(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    pub fn edge_index(&self, from: &str, to: &str) -> Option<usize> {
        self.edges.iter().position(|e| e.from == from && e.to == to)
    }
}
