//! Основное приложение: холст, панели, инспектор, консоль.

use crate::demo::demo_graph;
use crate::graph::{GlobalVar, Graph, Node};
use crate::script::ScriptEngine;

use egui::text::LayoutJob;
use egui::{
    pos2, vec2, Color32, CornerRadius, FontId, Id, Margin, Pos2, Rect, Sense, Stroke, StrokeKind,
};

// ---------------------------------------------------------------------------
// Палитра тёмной темы
// ---------------------------------------------------------------------------

const CANVAS_BG: Color32 = Color32::from_rgb(20, 20, 20); // #141414
const GRID_DOT: Color32 = Color32::from_rgb(46, 46, 50);
const PANEL_BG: Color32 = Color32::from_rgb(26, 26, 30);
const CONSOLE_BG: Color32 = Color32::from_rgb(14, 14, 16);
const NODE_FILL: Color32 = Color32::from_rgb(30, 30, 34);
const TEXT_LIGHT: Color32 = Color32::from_rgb(228, 228, 234);
const TEXT_DIM: Color32 = Color32::from_rgb(148, 148, 158);
const TEXT_NOTE: Color32 = Color32::from_rgb(174, 174, 184);
const POPUP_BG: Color32 = Color32::from_rgb(32, 32, 38);
const POPUP_BORDER: Color32 = Color32::from_rgb(74, 74, 86);
const CONSOLE_TEXT: Color32 = Color32::from_rgb(166, 166, 176);
const CONSOLE_OK: Color32 = Color32::from_rgb(116, 198, 128);
const CONSOLE_ERR: Color32 = Color32::from_rgb(232, 108, 98);
const WHITE: Color32 = Color32::from_rgb(238, 238, 244);

const MIN_ZOOM: f32 = 0.2;
const MAX_ZOOM: f32 = 3.5;

/// Доступные цвета нод и связей.
pub const COLOR_NAMES: [&str; 5] = ["gray", "red", "green", "blue", "orange"];

/// Цвет по имени.
pub fn color_from_name(name: &str) -> Color32 {
    match name {
        "red" => Color32::from_rgb(225, 90, 80),
        "green" => Color32::from_rgb(95, 205, 125),
        "blue" => Color32::from_rgb(95, 150, 235),
        "orange" => Color32::from_rgb(235, 160, 65),
        _ => Color32::from_rgb(150, 150, 158),
    }
}

/// Полупрозрачный вариант цвета.
fn fade(c: Color32, alpha: f32) -> Color32 {
    if alpha >= 1.0 {
        return c;
    }
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Подсветка строк консоли.
fn console_color(line: &str) -> Color32 {
    if line.starts_with("===") {
        CONSOLE_OK
    } else if line.contains("ОШИБКА") || line.contains("ERROR") || line.contains("Не удалось") {
        CONSOLE_ERR
    } else if line.contains("пропущен") || line.contains("выключена") {
        TEXT_DIM
    } else {
        CONSOLE_TEXT
    }
}

fn clean_var_name(raw: &str) -> String {
    raw.trim()
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect()
}

// ---------------------------------------------------------------------------
// Состояние взаимодействия
// ---------------------------------------------------------------------------

enum Drag {
    None,
    Pan {
        start: Pos2,
        cam: (f32, f32),
        moved: bool,
    },
    Move {
        idx: usize,
        offset: (f32, f32),
        moved: bool,
    },
    Resize {
        idx: usize,
    },
    Wire {
        from: usize,
        side: u8,
        cur: [f32; 2],
    },
}

pub struct NodeApp {
    graph: Graph,
    engine: ScriptEngine,
    console: Vec<String>,

    // Камера: screen = world * zoom + cam
    cam_x: f32,
    cam_y: f32,
    zoom: f32,

    selected_node: Option<usize>,
    selected_edge: Option<usize>,

    drag: Drag,
    hover_node: Option<usize>,

    new_var_name: String,
    popup_id: Id,
    popup_rect: Option<Rect>,
    needs_repaint: bool,
}

// ---------------------------------------------------------------------------
// Конструктор и служебные методы
// ---------------------------------------------------------------------------

impl NodeApp {
    pub fn new() -> Self {
        let mut app = Self {
            graph: demo_graph(),
            engine: ScriptEngine::new(),
            console: Vec::new(),
            cam_x: 70.0,
            cam_y: 40.0,
            zoom: 1.0,
            selected_node: None,
            selected_edge: None,
            drag: Drag::None,
            hover_node: None,
            new_var_name: String::new(),
            popup_id: Id::unique("edge_popup"),
            popup_rect: None,
            needs_repaint: false,
        };
        app.log("Демо-проект загружен: 5 нод, 4 связи, 2 глобальные переменные.");
        app.log("ЛКМ — выделить/двигать · ПКМ или СКМ — панорама · колесо — зум · двойной клик — нода · Del — удалить.");
        app.run_simulation();
        app
    }

    fn log(&mut self, line: impl Into<String>) {
        self.console.push(line.into());
        self.trim_console();
        self.needs_repaint = true;
    }

    fn trim_console(&mut self) {
        if self.console.len() > 600 {
            let extra = self.console.len() - 600;
            self.console.drain(0..extra);
        }
    }

    fn vars_snapshot(&self) -> Vec<(String, bool)> {
        self.graph
            .vars
            .iter()
            .map(|v| (v.name.clone(), v.value))
            .collect()
    }

    fn to_screen(&self, x: f32, y: f32) -> Pos2 {
        pos2(x * self.zoom + self.cam_x, y * self.zoom + self.cam_y)
    }

    fn to_world(&self, x: f32, y: f32) -> [f32; 2] {
        [(x - self.cam_x) / self.zoom, (y - self.cam_y) / self.zoom]
    }

    fn zoom_at(&mut self, p: Pos2, factor: f32) {
        let new_zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        if (new_zoom - self.zoom).abs() < 1e-6 {
            return;
        }
        let w = self.to_world(p.x, p.y);
        self.zoom = new_zoom;
        self.cam_x = p.x - w[0] * new_zoom;
        self.cam_y = p.y - w[1] * new_zoom;
    }

    fn reset_view(&mut self) {
        self.cam_x = 70.0;
        self.cam_y = 40.0;
        self.zoom = 1.0;
    }

    // --- Выполнение скриптов -------------------------------------------------

    fn run_simulation(&mut self) {
        let total = self.graph.nodes.len();
        self.log(format!("=== Выполнение логики: {total} нод ==="));
        for i in 0..total {
            let name = self.graph.nodes[i].id.clone();
            let enabled = self.graph.nodes[i].enabled;
            let script = self.graph.nodes[i].script.clone();
            if !enabled {
                if !script.trim().is_empty() {
                    self.log(format!("[{name}] нода выключена — скрипт пропущен"));
                }
                continue;
            }
            if script.trim().is_empty() {
                continue;
            }
            let vars = self.graph.vars.clone();
            let logs = self.engine.run(&mut self.graph, &name, &script, &vars);
            for line in logs {
                self.log(line);
            }
        }
    }

    fn run_node(&mut self, idx: usize) {
        if idx >= self.graph.nodes.len() {
            return;
        }
        let name = self.graph.nodes[idx].id.clone();
        let script = self.graph.nodes[idx].script.clone();
        if script.trim().is_empty() {
            self.log(format!("[{name}] скрипт пуст"));
            return;
        }
        if !self.graph.nodes[idx].enabled {
            self.log(format!("[{name}] нода выключена — скрипт не выполняется"));
            return;
        }
        let vars = self.graph.vars.clone();
        let logs = self.engine.run(&mut self.graph, &name, &script, &vars);
        for line in logs {
            self.log(line);
        }
    }

    // --- Файлы ---------------------------------------------------------------

    fn new_canvas(&mut self) {
        self.graph = Graph::new();
        self.selected_node = None;
        self.selected_edge = None;
        self.drag = Drag::None;
        self.hover_node = None;
        self.reset_view();
        self.log("Создан новый пустой холст.");
    }

    fn save_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Сохранить проект")
            .set_file_name("canvas.json")
            .add_filter("JSON проект", &["json"])
            .save_file()
        else {
            return;
        };
        let json = match serde_json::to_string_pretty(&self.graph.to_project()) {
            Ok(json) => json,
            Err(err) => {
                self.log(format!("Ошибка сериализации: {err}"));
                return;
            }
        };
        match std::fs::write(&path, json) {
            Ok(()) => self.log(format!("Проект сохранён: {}", path.display())),
            Err(err) => self.log(format!("Не удалось сохранить: {err}")),
        }
    }

    fn open_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Открыть проект")
            .add_filter("JSON проект", &["json"])
            .pick_file()
        else {
            return;
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                self.log(format!("Не удалось прочитать файл: {err}"));
                return;
            }
        };
        match serde_json::from_str::<crate::graph::Project>(&text) {
            Ok(project) => {
                self.graph = Graph::from_project(project);
                self.selected_node = None;
                self.selected_edge = None;
                self.drag = Drag::None;
                self.hover_node = None;
                self.log(format!("Проект открыт: {}", path.display()));
                self.run_simulation();
            }
            Err(err) => self.log(format!("Это не файл проекта: {err}")),
        }
    }

    /// Удалить ноду и подправить индексы выделения/перетаскивания.
    fn delete_node(&mut self, idx: usize) {
        if idx >= self.graph.nodes.len() {
            return;
        }
        let name = self.graph.nodes[idx].id.clone();
        self.graph.remove_node(idx);
        self.selected_node = None;
        self.selected_edge = None;

        match &mut self.drag {
            Drag::Move { idx: d, .. } | Drag::Resize { idx: d } => {
                if *d == idx {
                    self.drag = Drag::None;
                } else if *d > idx {
                    *d -= 1;
                }
            }
            Drag::Wire { from, .. } => {
                if *from == idx {
                    self.drag = Drag::None;
                } else if *from > idx {
                    *from -= 1;
                }
            }
            _ => {}
        }

        self.log(format!("Нода «{name}» удалена."));
    }

    // --- Хит-тесты -----------------------------------------------------------

    fn node_at(&self, w: [f32; 2]) -> Option<usize> {
        self.graph.nodes.iter().rposition(|n| {
            w[0] >= n.pos[0]
                && w[0] <= n.pos[0] + n.size[0]
                && w[1] >= n.pos[1]
                && w[1] <= n.pos[1] + n.size[1]
        })
    }

    fn edge_at(&self, p: Option<Pos2>) -> Option<usize> {
        let p = p?;
        for (i, edge) in self.graph.edges.iter().enumerate() {
            let (Some(fi), Some(ti)) = (
                self.graph.node_index(&edge.from),
                self.graph.node_index(&edge.to),
            ) else {
                continue;
            };
            let (a, b) = edge_ends(&self.graph.nodes[fi], &self.graph.nodes[ti]);
            let (c1, c2) = controls(a, b);
            let mut best = f32::INFINITY;
            for k in 0..=28 {
                let t = k as f32 / 28.0;
                let pt = cubic(a, c1, c2, b, t);
                let sp = self.to_screen(pt[0], pt[1]);
                best = best.min((sp - p).length());
            }
            if best <= 8.0 {
                return Some(i);
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------
// Геометрия
// ---------------------------------------------------------------------------

/// Точки привязки: [верх, право, низ, лево].
fn ports_of(n: &Node) -> [[f32; 2]; 4] {
    [
        [n.pos[0] + n.size[0] * 0.5, n.pos[1]],
        [n.pos[0] + n.size[0], n.pos[1] + n.size[1] * 0.5],
        [n.pos[0] + n.size[0] * 0.5, n.pos[1] + n.size[1]],
        [n.pos[0], n.pos[1] + n.size[1] * 0.5],
    ]
}

fn node_center(n: &Node) -> [f32; 2] {
    [
        n.pos[0] + n.size[0] * 0.5,
        n.pos[1] + n.size[1] * 0.5,
    ]
}

/// Концы связи: ближайшие друг к другу порты.
fn edge_ends(from: &Node, to: &Node) -> ([f32; 2], [f32; 2]) {
    let a = node_center(from);
    let b = node_center(to);
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let pa = ports_of(from);
    let pb = ports_of(to);
    if dx.abs() >= dy.abs() {
        if dx >= 0.0 {
            (pa[1], pb[3])
        } else {
            (pa[3], pb[1])
        }
    } else if dy >= 0.0 {
        (pa[2], pb[0])
    } else {
        (pa[0], pb[2])
    }
}

/// Контрольные точки кубической кривой Безье.
fn controls(a: [f32; 2], b: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let k = ((dx * dx + dy * dy).sqrt() * 0.45).max(48.0);
    if dx.abs() >= dy.abs() {
        (
            [a[0] + dx.signum() * k, a[1]],
            [b[0] - dx.signum() * k, b[1]],
        )
    } else {
        (
            [a[0], a[1] + dy.signum() * k],
            [b[0], b[1] - dy.signum() * k],
        )
    }
}

fn cubic(a: [f32; 2], c1: [f32; 2], c2: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    let u = 1.0 - t;
    let u3 = u * u * u;
    let t3 = t * t * t;
    let k1 = 3.0 * u * u * t;
    let k2 = 3.0 * u * t * t;
    [
        u3 * a[0] + k1 * c1[0] + k2 * c2[0] + t3 * b[0],
        u3 * a[1] + k1 * c1[1] + k2 * c2[1] + t3 * b[1],
    ]
}

fn cubic_screen(a: Pos2, c1: Pos2, c2: Pos2, b: Pos2, t: f32) -> Pos2 {
    let u = 1.0 - t;
    let u3 = u * u * u;
    let t3 = t * t * t;
    let k1 = 3.0 * u * u * t;
    let k2 = 3.0 * u * t * t;
    pos2(
        u3 * a.x + k1 * c1.x + k2 * c2.x + t3 * b.x,
        u3 * a.y + k1 * c1.y + k2 * c2.y + t3 * b.y,
    )
}

// ---------------------------------------------------------------------------
// eframe::App
// ---------------------------------------------------------------------------

impl eframe::App for NodeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let vars_before = self.vars_snapshot();

        egui::Panel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(PANEL_BG)
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| self.top_bar(ui));

        egui::Panel::bottom("console")
            .frame(
                egui::Frame::new()
                    .fill(CONSOLE_BG)
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .exact_size(150.0)
            .show(ui, |ui| self.console_panel(ui));

        if self.selected_node.is_some() {
            egui::Panel::right("inspector")
                .frame(
                    egui::Frame::new()
                        .fill(PANEL_BG)
                        .inner_margin(Margin::same(12)),
                )
                .exact_size(320.0)
                .resizable(false)
                .show(ui, |ui| self.inspector(ui));
        }

        egui::CentralPanel::no_frame().show(ui, |ui| self.canvas(ui));

        // Автоматический пересчёт при изменении глобальных переменных.
        if vars_before != self.vars_snapshot() {
            self.run_simulation();
        }

        // Даём egui один дополнительный кадр, чтобы консоль/холст
        // показали результаты изменений, сделанных после их отрисовки.
        if self.needs_repaint {
            self.needs_repaint = false;
            ui.ctx().request_repaint();
        }
    }
}

// ---------------------------------------------------------------------------
// Панели
// ---------------------------------------------------------------------------

impl NodeApp {
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("NODE").strong().size(16.0).color(WHITE));
            ui.separator();

            if ui.button("Новый").clicked() {
                self.new_canvas();
            }
            if ui.button("Открыть").clicked() {
                self.open_file();
            }
            if ui.button("Сохранить").clicked() {
                self.save_file();
            }
            ui.separator();

            let run = egui::Button::new(
                egui::RichText::new("\u{25b6}  Выполнить логику")
                    .strong()
                    .size(13.5),
            )
            .min_size(vec2(180.0, 24.0));
            if ui.add(run).clicked() {
                self.run_simulation();
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Сброс вида").clicked() {
                    self.reset_view();
                }
                ui.label(
                    egui::RichText::new(format!("Зум {:.0}%", self.zoom * 100.0)).color(TEXT_DIM),
                );
            });
        });

        ui.add_space(3.0);

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Переменные:").color(TEXT_DIM).size(12.0));
            self.globals_row(ui);
        });
    }

    fn globals_row(&mut self, ui: &mut egui::Ui) {
        let mut remove: Option<usize> = None;
        for (i, var) in self.graph.vars.iter_mut().enumerate() {
            ui.checkbox(&mut var.value, var.name.as_str());
            if ui
                .small_button("\u{00d7}")
                .on_hover_text("Удалить переменную")
                .clicked()
            {
                remove = Some(i);
            }
            ui.add_space(6.0);
        }
        if let Some(i) = remove {
            self.graph.vars.remove(i);
        }

        ui.separator();

        ui.add(
            egui::TextEdit::singleline(&mut self.new_var_name)
                .desired_width(130.0)
                .hint_text("имя переменной"),
        );
        let can_add = !self.new_var_name.trim().is_empty();
        if ui
            .add_enabled(can_add, egui::Button::new("+ переменная"))
            .clicked()
        {
            let cleaned = clean_var_name(&self.new_var_name);
            if !cleaned.is_empty() && !self.graph.vars.iter().any(|v| v.name == cleaned) {
                self.graph.vars.push(GlobalVar {
                    name: cleaned,
                    value: true,
                });
            }
            self.new_var_name.clear();
        }
    }

    fn console_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("КОНСОЛЬ")
                    .strong()
                    .size(11.0)
                    .color(TEXT_DIM),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Очистить").clicked() {
                    self.console.clear();
                }
            });
        });

        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for line in &self.console {
                    ui.label(
                        egui::RichText::new(line.as_str())
                            .monospace()
                            .size(12.0)
                            .color(console_color(line)),
                    );
                }
            });
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        let Some(idx) = self.selected_node else {
            return;
        };
        if idx >= self.graph.nodes.len() {
            self.selected_node = None;
            return;
        }

        let mut run_clicked = false;
        let mut delete_clicked = false;
        let mut deselect = false;

        {
            let node = &mut self.graph.nodes[idx];

            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new(node.id.clone()).strong().size(16.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("\u{2715}").on_hover_text("Снять выделение").clicked() {
                        deselect = true;
                    }
                });
            });

            ui.add_space(2.0);
            ui.checkbox(&mut node.enabled, "Включена");

            ui.add_space(6.0);
            ui.label(egui::RichText::new("Цвет рамки:").color(TEXT_DIM).size(12.0));
            ui.horizontal(|ui| {
                for name in COLOR_NAMES {
                    let selected = node.color == name;
                    let button = egui::Button::new(
                        egui::RichText::new("\u{25cf}")
                            .size(16.0)
                            .color(color_from_name(name)),
                    )
                    .min_size(vec2(26.0, 22.0))
                    .selected(selected);
                    if ui.add(button).on_hover_text(name).clicked() {
                        node.color = name.to_string();
                    }
                }
            });

            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Описание / заметка:")
                    .color(TEXT_DIM)
                    .size(12.0),
            );
            ui.add(
                egui::TextEdit::multiline(&mut node.note)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY)
                    .hint_text("Короткое описание ноды"),
            );

            ui.add_space(6.0);
            ui.label(egui::RichText::new("Скрипт (Rhai):").color(TEXT_DIM).size(12.0));
            ui.add(
                egui::TextEdit::multiline(&mut node.script)
                    .code_editor()
                    .desired_rows(14)
                    .desired_width(f32::INFINITY)
                    .hint_text("if upscaling { set_active(\"TAAU\", true); }"),
            );

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("API: set_active, set_edge_color, log + глобальные переменные")
                    .color(TEXT_DIM)
                    .size(10.5),
            );

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui
                    .button(egui::RichText::new("\u{25b6}  Запустить ноду").strong())
                    .clicked()
                {
                    run_clicked = true;
                }
                if ui.button("Удалить").clicked() {
                    delete_clicked = true;
                }
            });
        }

        if deselect {
            self.selected_node = None;
            return;
        }
        if run_clicked {
            self.run_node(idx);
        }
        if delete_clicked {
            self.delete_node(idx);
        }
    }
}

// ---------------------------------------------------------------------------
// Холст
// ---------------------------------------------------------------------------

impl NodeApp {
    fn canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let view = ui.max_rect();
        let response = ui.allocate_rect(view, Sense::click_and_drag());
        let painter = ui.painter();

        painter.rect_filled(view, CornerRadius::ZERO, CANVAS_BG);

        // Указатель и хит-тесты.
        let pointer = ctx.input(|i| i.pointer.latest_pos());
        let over_canvas = pointer.map_or(false, |p| view.contains(p));
        let floating = ctx.is_pointer_over_egui();
        let over_popup = pointer.map_or(false, |p| self.popup_rect.map_or(false, |r| r.contains(p)));
        let interactive = over_canvas && !floating && !over_popup;
        let world = pointer.map(|p| self.to_world(p.x, p.y));
        self.hover_node = if over_canvas {
            world.and_then(|w| self.node_at(w))
        } else {
            None
        };

        // --- Зум колесом / pinch, относительно курсора
        if interactive {
            let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
            let pinch = ctx.input(|i| i.zoom_delta());
            let ctrl = ctx.input(|i| i.modifiers.ctrl);
            let mut factor = pinch;
            if !ctrl && scroll.abs() > 0.01 {
                factor *= (scroll * 0.0018).exp();
            }
            if (factor - 1.0).abs() > 1e-4 {
                if let Some(p) = pointer {
                    self.zoom_at(p, factor);
                }
            }
        }

        // --- Нажатия кнопок
        if interactive {
            if let Some(p) = pointer {
                if ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) {
                    self.on_primary_press(p, world.unwrap_or([0.0, 0.0]));
                }
                let pan_pressed = ctx
                    .input(|i| i.pointer.button_pressed(egui::PointerButton::Middle))
                    || ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary));
                if pan_pressed {
                    self.drag = Drag::Pan {
                        start: p,
                        cam: (self.cam_x, self.cam_y),
                        moved: false,
                    };
                }
            }
        }

        // --- Перетаскивание
        if let Some(p) = pointer {
            let w = self.to_world(p.x, p.y);
            match &mut self.drag {
                Drag::Pan { start, cam, moved } => {
                    let delta = p - *start;
                    if !*moved && delta.length() > 6.0 {
                        *moved = true;
                    }
                    if *moved {
                        self.cam_x = cam.0 + delta.x;
                        self.cam_y = cam.1 + delta.y;
                    }
                }
                Drag::Move { idx, offset, moved } => {
                    if let Some(node) = self.graph.nodes.get_mut(*idx) {
                        node.pos = [w[0] - offset.0, w[1] - offset.1];
                        *moved = true;
                    }
                }
                Drag::Resize { idx } => {
                    if let Some(node) = self.graph.nodes.get_mut(*idx) {
                        node.size = [
                            (w[0] - node.pos[0]).max(150.0),
                            (w[1] - node.pos[1]).max(90.0),
                        ];
                    }
                }
                Drag::Wire { cur, .. } => {
                    *cur = w;
                }
                Drag::None => {}
            }
        }

        // --- Отпускание кнопок
        if let Some(p) = pointer {
            if ctx.input(|i| i.pointer.button_released(egui::PointerButton::Primary)) {
                if let Drag::Wire { from, side, .. } = std::mem::replace(&mut self.drag, Drag::None)
                {
                    self.finish_wire(p, from, side, over_canvas);
                }
            }
            let pan_released = ctx
                .input(|i| i.pointer.button_released(egui::PointerButton::Secondary))
                || ctx.input(|i| i.pointer.button_released(egui::PointerButton::Middle));
            if pan_released && matches!(self.drag, Drag::Pan { .. }) {
                self.drag = Drag::None;
            }
        }

        // --- Двойной клик: выделить ноду или создать новую
        if response.double_clicked() {
            if let Some(hi) = self.hover_node {
                self.selected_node = Some(hi);
                self.selected_edge = None;
            } else if let Some(p) = pointer {
                if over_canvas && self.edge_at(Some(p)).is_none() {
                    let w = self.to_world(p.x, p.y);
                    let title = self.graph.take_next_title();
                    let idx = self
                        .graph
                        .add_node(title, [w[0] - 110.0, w[1] - 60.0]);
                    self.selected_node = Some(idx);
                    self.selected_edge = None;
                }
            }
        }

        // --- Контекстное меню (ПКМ)
        response.context_menu(|ui| {
            self.context_menu(ui, pointer);
        });

        // --- Клавиатура
        let ctrl = ctx.input(|i| i.modifiers.ctrl);
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.save_file();
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::O)) {
            self.open_file();
        }
        if !ctx.text_edit_focused() {
            if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
                if let Some(ei) = self.selected_edge.take() {
                    if ei < self.graph.edges.len() {
                        self.graph.edges.remove(ei);
                        self.log("Связь удалена.");
                    }
                }
                if let Some(ni) = self.selected_node {
                    self.delete_node(ni);
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.selected_node = None;
                self.selected_edge = None;
                self.drag = Drag::None;
            }
        }

        // --- Отрисовка
        self.draw_grid(painter, view);
        self.draw_edges(painter);
        if let Drag::Wire { from, side, cur } = &self.drag {
            self.draw_wire(painter, *from, *side, *cur, self.hover_node);
        }
        self.draw_nodes(painter, view);

        self.edge_popup(&ctx, view);
    }

    /// ЛКМ: ручка ресайза → порт → тело ноды → связь → панорама.
    fn on_primary_press(&mut self, p: Pos2, w: [f32; 2]) {
        if let Some(hi) = self.hover_node {
            let node = &self.graph.nodes[hi];

            let br = self.to_screen(node.pos[0] + node.size[0], node.pos[1] + node.size[1]);
            let handle = Rect::from_min_max(br - vec2(16.0, 16.0), br);
            if handle.contains(p) {
                self.drag = Drag::Resize { idx: hi };
                self.selected_node = Some(hi);
                self.selected_edge = None;
                return;
            }

            let ports = ports_of(node);
            for (side, port) in ports.iter().enumerate() {
                let sp = self.to_screen(port[0], port[1]);
                if (sp - p).length() <= 10.0 {
                    self.drag = Drag::Wire {
                        from: hi,
                        side: side as u8,
                        cur: w,
                    };
                    self.selected_node = Some(hi);
                    self.selected_edge = None;
                    return;
                }
            }
        }

        if let Some(hi) = self.node_at(w) {
            let node = &self.graph.nodes[hi];
            self.drag = Drag::Move {
                idx: hi,
                offset: (w[0] - node.pos[0], w[1] - node.pos[1]),
                moved: false,
            };
            self.selected_node = Some(hi);
            self.selected_edge = None;
            return;
        }

        if let Some(ei) = self.edge_at(Some(p)) {
            self.selected_edge = Some(ei);
            self.selected_node = None;
            self.drag = Drag::None;
            return;
        }

        self.selected_node = None;
        self.selected_edge = None;
        self.drag = Drag::Pan {
            start: p,
            cam: (self.cam_x, self.cam_y),
            moved: false,
        };
    }

    /// Отпустили связь: на ноде — соединяем, на пустом месте — создаём ноду.
    fn finish_wire(&mut self, p: Pos2, from: usize, _side: u8, over_canvas: bool) {
        if !over_canvas || from >= self.graph.nodes.len() {
            return;
        }
        let w = self.to_world(p.x, p.y);
        let from_id = self.graph.nodes[from].id.clone();

        match self.node_at(w) {
            // Отпустили на самой ноде-источнике — отменяем.
            Some(ti) if ti == from => {}
            Some(ti) => {
                let to_id = self.graph.nodes[ti].id.clone();
                if self.graph.add_edge(&from_id, &to_id).is_some() {
                    self.log(format!("Связь: {from_id} \u{2192} {to_id}"));
                } else {
                    self.log("Такая связь уже существует.");
                }
            }
            None => {
                let title = self.graph.take_next_title();
                let ni = self
                    .graph
                    .add_node(title, [w[0] - 110.0, w[1] - 60.0]);
                let to_id = self.graph.nodes[ni].id.clone();
                self.graph.add_edge(&from_id, &to_id);
                self.selected_node = Some(ni);
                self.selected_edge = None;
                self.log(format!(
                    "Создана нода «{to_id}» и связь {from_id} \u{2192} {to_id}."
                ));
            }
        }
    }

    fn context_menu(&mut self, ui: &mut egui::Ui, pointer: Option<Pos2>) {
        let w = pointer
            .map(|p| self.to_world(p.x, p.y))
            .unwrap_or([0.0, 0.0]);
        let hovered = self.node_at(w);

        if ui.button("Создать ноду здесь").clicked() {
            let title = self.graph.take_next_title();
            let idx = self
                .graph
                .add_node(title, [w[0] - 110.0, w[1] - 60.0]);
            self.selected_node = Some(idx);
            self.selected_edge = None;
            ui.close();
        }

        if let Some(hi) = hovered {
            ui.separator();
            let enabled = self.graph.nodes[hi].enabled;
            if ui
                .button(if enabled {
                    "Выключить ноду"
                } else {
                    "Включить ноду"
                })
                .clicked()
            {
                self.graph.nodes[hi].enabled = !enabled;
                ui.close();
            }

            if ui.button("Создать связанную ноду").clicked() {
                let (pos, from_id) = {
                    let node = &self.graph.nodes[hi];
                    (
                        [
                            node.pos[0] + node.size[0] + 90.0,
                            node.pos[1],
                        ],
                        node.id.clone(),
                    )
                };
                let title = self.graph.take_next_title();
                let ni = self.graph.add_node(title, pos);
                let to_id = self.graph.nodes[ni].id.clone();
                self.graph.add_edge(&from_id, &to_id);
                self.selected_node = Some(ni);
                self.selected_edge = None;
                ui.close();
            }

            if ui.button("Удалить ноду").clicked() {
                self.delete_node(hi);
                ui.close();
            }
        }

        ui.separator();
        if ui.button("Сбросить вид").clicked() {
            self.reset_view();
            ui.close();
        }
    }

    // -----------------------------------------------------------------------
    // Отрисовка
    // -----------------------------------------------------------------------

    fn draw_grid(&self, painter: &egui::Painter, view: Rect) {
        let z = self.zoom;
        let tl = self.to_world(view.min.x, view.min.y);
        let br = self.to_world(view.max.x, view.max.y);

        let mut step = 32.0_f32;
        while step * z < 18.0 {
            step *= 2.0;
        }

        let x0 = (tl[0] / step).floor() * step;
        let y0 = (tl[1] / step).floor() * step;
        let nx = ((br[0] - x0) / step).floor() as i32 + 1;
        let ny = ((br[1] - y0) / step).floor() as i32 + 1;
        if nx <= 0 || ny <= 0 || nx > 400 || ny > 400 {
            return;
        }

        for i in 0..nx {
            for j in 0..ny {
                let p = self.to_screen(x0 + i as f32 * step, y0 + j as f32 * step);
                painter.circle_filled(p, 1.3, GRID_DOT);
            }
        }
    }

    fn draw_edges(&self, painter: &egui::Painter) {
        for (i, edge) in self.graph.edges.iter().enumerate() {
            let (Some(fi), Some(ti)) = (
                self.graph.node_index(&edge.from),
                self.graph.node_index(&edge.to),
            ) else {
                continue;
            };
            let from = &self.graph.nodes[fi];
            let to = &self.graph.nodes[ti];

            let (a, b) = edge_ends(from, to);
            let (c1, c2) = controls(a, b);
            let sa = self.to_screen(a[0], a[1]);
            let sb = self.to_screen(b[0], b[1]);
            let sc1 = self.to_screen(c1[0], c1[1]);
            let sc2 = self.to_screen(c2[0], c2[1]);

            let active = from.enabled;
            let selected = self.selected_edge == Some(i);
            let base = if active {
                color_from_name(&edge.color)
            } else {
                Color32::from_rgb(104, 104, 112)
            };
            let color = if active { base } else { fade(base, 0.55) };
            let width = if selected {
                2.6
            } else if active {
                1.6
            } else {
                1.3
            };
            let stroke = Stroke::new(width, color);

            let segments = 32;
            for k in 0..segments {
                if !active && (k / 2) % 2 == 1 {
                    continue;
                }
                let p0 = cubic_screen(sa, sc1, sc2, sb, k as f32 / segments as f32);
                let p1 = cubic_screen(sa, sc1, sc2, sb, (k + 1) as f32 / segments as f32);
                painter.line_segment([p0, p1], stroke);
            }

            // Стрелка
            let tip = sb;
            let before = cubic_screen(sa, sc1, sc2, sb, 0.94);
            let dir = tip - before;
            if dir.length() > 0.01 {
                let d = dir.normalized();
                let n = vec2(-d.y, d.x);
                let size = if selected { 12.0 } else { 10.0 };
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        tip,
                        tip - d * size + n * size * 0.42,
                        tip - d * size - n * size * 0.42,
                    ],
                    color,
                    Stroke::NONE,
                ));
            }

            // Метка посередине
            if !edge.label.is_empty() {
                let mid = cubic_screen(sa, sc1, sc2, sb, 0.5);
                let text_color = if active { TEXT_LIGHT } else { TEXT_DIM };
                let mut job = LayoutJob::default();
                job.append(
                    &edge.label,
                    0.0,
                    egui::TextFormat::simple(FontId::monospace(12.0), text_color),
                );
                job.wrap.max_width = 220.0;
                job.wrap.max_rows = 1;
                let galley = painter.layout_job(job);
                let size = galley.rect.size();
                let bg = Rect::from_center_size(mid, size + vec2(12.0, 6.0));
                painter.rect_filled(bg, CornerRadius::same(4), CANVAS_BG);
                painter.rect_stroke(
                    bg,
                    CornerRadius::same(4),
                    Stroke::new(1.0, POPUP_BORDER),
                    StrokeKind::Inside,
                );
                painter.galley(bg.min + vec2(6.0, 3.0), galley, text_color);
            }
        }
    }

    fn draw_wire(
        &self,
        painter: &egui::Painter,
        from: usize,
        side: u8,
        cur: [f32; 2],
        hover: Option<usize>,
    ) {
        let Some(node) = self.graph.nodes.get(from) else {
            return;
        };
        let start = ports_of(node)[(side as usize).min(3)];
        let a = self.to_screen(start[0], start[1]);
        let b = self.to_screen(cur[0], cur[1]);
        let color = fade(Color32::from_rgb(212, 212, 218), 0.9);

        painter.line_segment([a, b], Stroke::new(1.8, color));

        let dir = b - a;
        if dir.length() > 0.01 {
            let d = dir.normalized();
            let n = vec2(-d.y, d.x);
            painter.add(egui::Shape::convex_polygon(
                vec![b, b - d * 10.0 + n * 4.5, b - d * 10.0 - n * 4.5],
                color,
                Stroke::NONE,
            ));
        }

        if let Some(hi) = hover.filter(|&i| i != from) {
            let target = &self.graph.nodes[hi];
            let tl = self.to_screen(target.pos[0], target.pos[1]);
            let rect = Rect::from_min_size(
                tl,
                vec2(target.size[0] * self.zoom, target.size[1] * self.zoom),
            );
            painter.rect_stroke(
                rect,
                CornerRadius::same(9),
                Stroke::new(2.0, color),
                StrokeKind::Inside,
            );
        } else {
            let rect = Rect::from_center_size(
                b,
                vec2(220.0 * self.zoom, 120.0 * self.zoom),
            );
            painter.rect_stroke(
                rect,
                CornerRadius::same(9),
                Stroke::new(1.0, fade(color, 0.5)),
                StrokeKind::Inside,
            );
        }
    }

    fn draw_nodes(&self, painter: &egui::Painter, view: Rect) {
        let z = self.zoom;
        let fs = z.clamp(0.55, 1.7);

        for (i, node) in self.graph.nodes.iter().enumerate() {
            let tl = self.to_screen(node.pos[0], node.pos[1]);
            let rect = Rect::from_min_size(tl, vec2(node.size[0] * z, node.size[1] * z));
            if !rect.intersects(view) {
                continue;
            }

            let selected = self.selected_node == Some(i);
            let hovered = self.hover_node == Some(i);
            let accent = color_from_name(&node.color);
            let alpha = if node.enabled { 1.0 } else { 0.42 };

            let fill = NODE_FILL.lerp_to_gamma(accent, 0.16);
            let border = if selected {
                2.2
            } else if hovered {
                1.6
            } else {
                1.0
            };
            painter.rect(
                rect,
                CornerRadius::same(9),
                fade(fill, alpha),
                Stroke::new(border, fade(accent, alpha)),
                StrokeKind::Inside,
            );

            let pad = 11.0 * fs;

            // Заголовок
            let mut job = LayoutJob::default();
            job.append(
                &node.id,
                0.0,
                egui::TextFormat::simple(
                    FontId::proportional(14.5 * fs),
                    fade(TEXT_LIGHT, alpha),
                ),
            );
            job.wrap.max_width = (rect.width() - 2.0 * pad).max(12.0);
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
            job.first_row_min_height = 15.0 * fs;
            let title = painter.layout_job(job);
            let title_height = title.rect.height();
            painter.galley(
                rect.min + vec2(pad, pad * 0.55),
                title,
                fade(TEXT_LIGHT, alpha),
            );

            // Разделитель
            let sep_y = rect.min.y + pad * 0.55 + title_height + 5.0 * z;
            painter.line_segment(
                [
                    pos2(rect.min.x + 6.0, sep_y),
                    pos2(rect.max.x - 6.0, sep_y),
                ],
                Stroke::new(1.0, fade(Color32::from_rgb(62, 62, 70), alpha)),
            );

            // Индикатор наличия скрипта
            if !node.script.trim().is_empty() {
                painter.circle_filled(
                    rect.max - vec2(pad * 0.8, pad * 0.9),
                    3.2 * fs,
                    fade(accent, alpha),
                );
            }

            // Заметка
            if !node.note.trim().is_empty() {
                let body = Rect::from_min_max(
                    pos2(rect.min.x + pad, sep_y + 6.0 * z),
                    pos2(rect.max.x - pad, rect.max.y - pad * 0.6),
                );
                if body.width() > 24.0 && body.height() > 14.0 {
                    let mut job = LayoutJob::default();
                    job.append(
                        node.note.trim(),
                        0.0,
                        egui::TextFormat::simple(
                            FontId::proportional(12.5 * fs),
                            fade(TEXT_NOTE, alpha),
                        ),
                    );
                    job.wrap.max_width = body.width();
                    job.wrap.max_rows = 12;
                    job.first_row_min_height = 13.0 * fs;
                    let galley = painter.layout_job(job);
                    painter
                        .with_clip_rect(body)
                        .galley(body.min, galley, fade(TEXT_NOTE, alpha));
                }
            }

            // Ручка ресайза
            if selected || hovered {
                let corner = rect.max - vec2(3.0, 3.0);
                let col = fade(TEXT_LIGHT, 0.75);
                painter.line_segment(
                    [corner - vec2(12.0, 2.0), corner - vec2(2.0, 12.0)],
                    Stroke::new(1.2, col),
                );
                painter.line_segment(
                    [corner - vec2(8.0, 2.0), corner - vec2(2.0, 8.0)],
                    Stroke::new(1.2, col),
                );
            }

            // Порты привязки
            let wiring_from = matches!(&self.drag, Drag::Wire { from, .. } if *from == i);
            if hovered || wiring_from {
                for port in ports_of(node) {
                    let sp = self.to_screen(port[0], port[1]);
                    painter.circle_filled(sp, 6.0, CANVAS_BG);
                    painter.circle_stroke(sp, 6.0, Stroke::new(1.6, fade(accent, 0.95)));
                }
            }
        }
    }

    /// Плавающий редактор выбранной связи: цвет и метка.
    fn edge_popup(&mut self, ctx: &egui::Context, view: Rect) {
        self.popup_rect = None;
        let Some(ei) = self.selected_edge else {
            return;
        };
        if ei >= self.graph.edges.len() {
            self.selected_edge = None;
            return;
        }

        let from = self.graph.edges[ei].from.clone();
        let to = self.graph.edges[ei].to.clone();
        let (Some(fi), Some(ti)) = (
            self.graph.node_index(&from),
            self.graph.node_index(&to),
        ) else {
            return;
        };

        let (a, b) = edge_ends(&self.graph.nodes[fi], &self.graph.nodes[ti]);
        let (c1, c2) = controls(a, b);
        let mid = cubic(a, c1, c2, b, 0.5);
        let mut pos = self.to_screen(mid[0], mid[1]) + vec2(18.0, 18.0);
        pos.x = pos.x.clamp(view.min.x + 8.0, (view.max.x - 300.0).max(view.min.x + 8.0));
        pos.y = pos.y.clamp(view.min.y + 8.0, (view.max.y - 150.0).max(view.min.y + 8.0));

        let current_color = self.graph.edges[ei].color.clone();
        let mut label = self.graph.edges[ei].label.clone();
        let mut chosen: Option<String> = None;
        let mut close = false;
        let mut delete = false;
        let popup_id = self.popup_id;

        let area = egui::Area::new(popup_id)
            .fixed_pos(pos)
            .order(egui::Order::Middle)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(POPUP_BG)
                    .corner_radius(CornerRadius::same(8))
                    .stroke(Stroke::new(1.0, POPUP_BORDER))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_min_width(270.0);

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{from}  \u{2192}  {to}"))
                                    .strong()
                                    .size(12.5),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("\u{2715}").clicked() {
                                        close = true;
                                    }
                                },
                            );
                        });

                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Цвет")
                                    .color(TEXT_DIM)
                                    .size(11.5),
                            );
                            let mut active = current_color.clone();
                            for name in COLOR_NAMES {
                                let selected = active == name;
                                let button = egui::Button::new(
                                    egui::RichText::new("\u{25cf}")
                                        .size(15.0)
                                        .color(color_from_name(name)),
                                )
                                .min_size(vec2(24.0, 20.0))
                                .selected(selected);
                                if ui.add(button).on_hover_text(name).clicked() {
                                    active = name.to_string();
                                }
                            }
                            if active != current_color {
                                chosen = Some(active);
                            }
                        });

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Метка")
                                    .color(TEXT_DIM)
                                    .size(11.5),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut label)
                                    .desired_width(160.0)
                                    .hint_text("например: if false"),
                            );
                            if ui.small_button("Удалить").clicked() {
                                delete = true;
                            }
                        });
                    });
            });

        self.popup_rect = Some(area.response.rect);

        if close {
            self.selected_edge = None;
        }
        if delete {
            self.graph.edges.remove(ei);
            self.selected_edge = None;
            self.log("Связь удалена.");
            return;
        }
        if let Some(color) = chosen {
            if let Some(edge) = self.graph.edges.get_mut(ei) {
                edge.color = color;
            }
        }
        if let Some(edge) = self.graph.edges.get_mut(ei) {
            if edge.label != label {
                edge.label = label;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Мелкие хелперы
// ---------------------------------------------------------------------------

impl Default for NodeApp {
    fn default() -> Self {
        Self::new()
    }
}
