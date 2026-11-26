//! Модель данных: ноды, связи, глобальные переменные и сериализация проекта.

use serde::{Deserialize, Serialize};

fn default_color() -> String {
    "gray".into()
}
fn default_true() -> bool {
    true
}

/// Визуальный блок на холсте.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    /// Уникальный идентификатор (используется в скриптах и связях).
    pub id: String,
    /// Заголовок, отображаемый в шапке ноды.
    pub title: String,
    /// Описание / заметка (многострочное, рендерится в теле ноды).
    pub note: String,
    /// Скрипт на Rhai, выполняется при «Выполнить логику».
    pub script: String,
    /// Позиция левого верхнего угла в мировых координатах.
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Цвет обводки/заливки: "gray" | "red" | "green" | "blue" | "orange".
    #[serde(default = "default_color")]
    pub color: String,
    /// Включена ли нода (скрипты могут выключать её через set_active).
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Node {
    pub fn new(id: String, title: String, x: f32, y: f32) -> Self {
        Self {
            id,
            title,
            note: String::new(),
            script: String::new(),
            x,
            y,
            w: 220.0,
            h: 130.0,
            color: "gray".into(),
            enabled: true,
        }
    }

    pub fn rect(&self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }
}

/// Стрелка от ноды `from` к ноде `to`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    /// Текстовая метка, рисуемая посередине кривой.
    #[serde(default)]
    pub label: String,
    /// Цвет: "gray" | "red" | "green" | "blue" | "orange".
    #[serde(default = "default_color")]
    pub color: String,
}

/// Глобальная булева переменная, доступная во всех скриптах.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GlobalVar {
    pub name: String,
    #[serde(default)]
    pub value: bool,
}

/// Полный проект (сериализуется в .json).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Project {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub vars: Vec<GlobalVar>,
}

/// Стартовый пример графа, показывающий работу скриптового движка.
pub fn demo_project() -> Project {
    let nodes = vec![
        Node {
            id: "root".into(),
            title: "Game Root".into(),
            note: "Входная точка пайплайна.\nСчитывает глобальные переменные и включает нужные ветки.".into(),
            script: r#"if has_pickaxe {
    set_active("Mining", true);
    set_edge_color("root", "Mining", "green");
    log("Ломик найден — ветка добычи активна");
} else {
    set_active("Mining", false);
    set_edge_color("root", "Mining", "gray");
    log("Нет ломика — добыча выключена");
}
if upscaling {
    set_active("Upscaler", true);
    set_active("TAAU", true);
    set_active("Motion Vectors", true);
    log("Апскейлинг вкл.: TAAU + Motion Vectors активны");
} else {
    set_active("Upscaler", false);
    set_active("TAAU", false);
    set_active("Motion Vectors", false);
    log("Апскейлинг выкл.: ветка рендера гаснет");
}"#
            .into(),
            x: 60.0,
            y: 80.0,
            w: 250.0,
            h: 200.0,
            color: "blue".into(),
            enabled: true,
        },
        Node {
            id: "Mining".into(),
            title: "Mining".into(),
            note: "Требуется ломик (has_pickaxe).".into(),
            script: String::new(),
            x: 420.0,
            y: 60.0,
            w: 200.0,
            h: 110.0,
            color: "orange".into(),
            enabled: true,
        },
        Node {
            id: "Upscaler".into(),
            title: "Upscaler".into(),
            note: "Включает апскейлинг (upscaling).".into(),
            script: String::new(),
            x: 420.0,
            y: 220.0,
            w: 200.0,
            h: 110.0,
            color: "green".into(),
            enabled: true,
        },
        Node {
            id: "TAAU".into(),
            title: "TAAU".into(),
            note: "Temporal upscaling.\nЗависит от Motion Vectors.".into(),
            script: String::new(),
            x: 760.0,
            y: 160.0,
            w: 200.0,
            h: 120.0,
            color: "red".into(),
            enabled: true,
        },
        Node {
            id: "Motion Vectors".into(),
            title: "Motion Vectors".into(),
            note: "Генерация векторов движения для TAAU.".into(),
            script: String::new(),
            x: 760.0,
            y: 320.0,
            w: 200.0,
            h: 110.0,
            color: "gray".into(),
            enabled: true,
        },
    ];

    let edges = vec![
        Edge {
            from: "root".into(),
            to: "Mining".into(),
            label: "has pickaxe".into(),
            color: "gray".into(),
        },
        Edge {
            from: "root".into(),
            to: "Upscaler".into(),
            label: "Color + Depth".into(),
            color: "gray".into(),
        },
        Edge {
            from: "Upscaler".into(),
            to: "TAAU".into(),
            label: "if upscaling".into(),
            color: "gray".into(),
        },
        Edge {
            from: "Motion Vectors".into(),
            to: "TAAU".into(),
            label: "mv input".into(),
            color: "gray".into(),
        },
    ];

    let vars = vec![
        GlobalVar {
            name: "upscaling".into(),
            value: true,
        },
        GlobalVar {
            name: "has_pickaxe".into(),
            value: true,
        },
    ];

    Project {
        nodes,
        edges,
        vars,
    }
}
