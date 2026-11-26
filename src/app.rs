// src/app.rs
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Pos2, Rect, Rounding, Sense, Stroke, Vec2};
use rfd::FileDialog;

use crate::demo::demo_project;
use crate::graph::{demo_project as load_demo, Edge, GlobalVar, Graph, Node, Project};
use crate::script::ScriptEngine;

pub struct NodeApp {
    graph: Graph,
    script_engine: ScriptEngine,
    // Interaction
    selected_node: Option<usize>,
    selected_edge: Option<usize>,
    pan: Vec2,
    zoom: f32,
    // Dragging
    dragging_node: Option<(usize, Vec2)>, // (index, offset from mouse to top-left in world)
    panning_canvas: Option<Pos2>,       // initial mouse pos
    drawing_edge: Option<(String, Pos2)>, // (from node id, current end world pos)
    // Console / logs
    logs: Vec<String>,
}

impl NodeApp {
    pub fn new() -> Self {
        let proj = load_demo();
        let mut app = Self {
            graph: Graph::from_project(proj),
            script_engine: ScriptEngine::new(),
            selected_node: None,
            selected_edge: None,
            pan: vec2(20.0, 20.0),
            zoom: 1.0,
            dragging_node: None,
            panning_canvas: None,
            drawing_edge: None,
            logs: vec!["Проект инициализирован. Нажмите ▶ Выполнить логику.".into()],
        };
        app.run_simulation();
        app
    }

    fn run_simulation(&mut self) {
        let mut new_logs = vec![format!("--- Симуляция запущена --- [{}]", chrono_time())];
        let vars = self.graph.vars.clone();
        let mut g_copy = self.graph.clone();

        for i in 0..g_copy.nodes.len() {
            let n_id = g_copy.nodes[i].id.clone();
            let n_script = g_copy.nodes[i].script.clone();
            let n_enabled = g_copy.nodes[i].enabled;

            if !n_enabled {
                continue;
            }
            if !n_script.trim().is_empty() {
                let res = self.script_engine.run_node(&mut g_copy, &n_id, &n_script, &vars);
                new_logs.extend(res);
            }
        }
        self.graph = g_copy;
        self.logs.append(&mut new_logs);
        if self.logs.len() > 300 {
            self.logs.drain(0..self.logs.len() - 300);
        }
    }

    fn world_to_screen(&self, world: Pos2) -> Pos2 {
        Pos2::new(world.x * self.zoom + self.pan.x, world.y * self.zoom + self.pan.y)
    }

    fn screen_to_world(&self, screen: Pos2) -> Pos2 {
        Pos2::new((screen.x - self.pan.x) / self.zoom, (screen.y - self.pan.y) / self.zoom)
    }
}

fn chrono_time() -> String {
    // простая заглушка времени без тяжелых зависимостей
    "00:00:00".into()
}

fn parse_color(name: &str) -> Color32 {
    match name.to_lowercase().as_str() {
        "red" => Color32::from_rgb(220, 80, 70),
        "green" => Color32::from_rgb(80, 190, 110),
        "blue" => Color32::from_rgb(80, 140, 220),
        "orange" => Color32::from_rgb(230, 150, 60),
        _ => Color32::from_rgb(140, 140, 150),
    }
}

impl eframe::App for NodeApp {
    fn ui(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // --- 1. Верхняя панель управления ---
        egui::TopBottomPanel::top("top_bar").frame(egui::Frame::new().fill(Color32::from_rgb(28, 28, 32)).inner_margin(Margin::same(8))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("📄 Новый").clicked() {
                    self.graph = Graph::default();
                    self.selected_node = None;
                    self.selected_edge = None;
                    self.logs.clear();
                }
                if ui.button("📂 Открыть...").clicked() {
                    if let Some(path) = FileDialog::new().add_filter("JSON Project", &["json"]).pick_file() {
                        if let Ok(content) = std::fs::read_to_string(path) {
                            if let Ok(proj) = serde_json::from_str::<Project>(&content) {
                                self.graph = Graph::from_project(proj);
                                self.selected_node = None;
                                self.selected_edge = None;
                                self.run_simulation();
                            }
                        }
                    }
                }
                if ui.button("💾 Сохранить").clicked() {
                    if let Some(path) = FileDialog::new().add_filter("JSON Project", &["json"]).set_file_name("project.json").save_file() {
                        let proj = self.graph.to_project();
                        if let Ok(json) = serde_json::to_string_pretty(&proj) {
                            let _ = std::fs::write(path, json);
                        }
                    }
                }

                ui.separator();

                if ui.add(egui::Button::new("▶  Выполнить логику").fill(Color32::from_rgb(46, 130, 70))).clicked() {
                    self.run_simulation();
                }

                ui.separator();
                ui.label("Глобальные переменные:");

                let mut rerun = false;
                for var in &mut self.graph.vars {
                    if ui.checkbox(&mut var.value, &var.name).changed() {
                        rerun = true;
                    }
                }
                if rerun {
                    self.run_simulation();
                }
            });
        });

        // --- 2. Правая панель инспектора ---
        egui::SidePanel::right("inspector").default_width(320.0).frame(egui::Frame::new().fill(Color32::from_rgb(24, 24, 28)).inner_margin(Margin::same(12))).show(ctx, |ui| {
            ui.heading("Инспектор");
            ui.separator();

            if let Some(idx) = self.selected_node {
                if idx < self.graph.nodes.len() {
                    let node = &mut self.graph.nodes[idx];
                    ui.horizontal(|ui| {
                        ui.label("Имя ноды:");
                        ui.strong(&node.id);
                    });

                    ui.checkbox(&mut node.enabled, "Включена (enabled)");

                    ui.horizontal(|ui| {
                        ui.label("Цвет:");
                        for col in &["gray", "red", "green", "blue", "orange"] {
                            let active = node.color == *col;
                            if ui.selectable_label(active, *col).clicked() {
                                node.color = (*col).to_string();
                            }
                        }
                    });

                    ui.label("Описание / заметка:");
                    ui.add(egui::TextEdit::multiline(&mut node.note).desired_rows(3).desired_width(f32::INFINITY));

                    ui.label("Скрипт (Rhai):");
                    ui.add(egui::TextEdit::multiline(&mut node.script).font(FontId::monospace(13.0)).desired_rows(10).desired_width(f32::INFINITY).code_editor());

                    ui.add_space(10.0);
                    if ui.button("🗑 Удалить ноду").clicked() {
                        self.graph.remove_node(idx);
                        self.selected_node = None;
                        break;
                    }
                } else {
                    self.selected_node = None;
                }
            } else if let Some(e_idx) = self.selected_edge {
                if e_idx < self.graph.edges.len() {
                    let edge = &mut self.graph.edges[e_idx];
                    ui.label(format!("Связь: {} → {}", edge.from, edge.to));
                    ui.horizontal(|ui| {
                        ui.label("Цвет:");
                        for col in &["gray", "red", "green", "blue", "orange"] {
                            let active = edge.color == *col;
                            if ui.selectable_label(active, *col).clicked() {
                                edge.color = (*col).to_string();
                            }
                        }
                    });
                    ui.label("Метка:");
                    ui.text_edit_singleline(&mut edge.label);

                    if ui.button("🗑 Удалить связь").clicked() {
                        self.graph.edges.remove(e_idx);
                        self.selected_edge = None;
                    }
                } else {
                    self.selected_edge = None;
                }
            } else {
                ui.label("Выберите ноду или связь на холсте для редактирования.");
            }
        });

        // --- 3. Нижняя консоль логов ---
        egui::TopBottomPanel::bottom("console").exact_height(140.0).frame(egui::Frame::new().fill(Color32::from_rgb(14, 14, 16)).inner_margin(Margin::same(8))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong("Консоль симуляции");
                if ui.small_button("Очистить").clicked() {
                    self.logs.clear();
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in &self.logs {
                    let color = if line.contains("error") || line.contains("warning") {
                        CONSOLE_ERR
                    } else if line.contains("set_active") || line.contains("включен") {
                        CONSOLE_OK
                    } else {
                        CONSOLE_TEXT
                    };
                    ui.label(egui::RichText::new(line).font(FontId::monospace(12.0)).color(color));
                }
            });
        });

        // --- 4. Центральный холст (Infinite Canvas) ---
        egui::CentralPanel::default().show(ctx, |ui| {
            let (rect, response) = ui.allocate_rect(ui.available_rect_before_wrap(), Sense::click_and_drag());
            let painter = ui.painter();

            // Обработка зума колесиком
            let scroll_y = ctx.input(|i| i.smooth_scroll_delta.y);
            if response.hovered() && scroll_y.abs() > 0.0 {
                let zoom_factor = 1.0 + scroll_y * 0.0015;
                let old_zoom = self.zoom;
                self.zoom = (self.zoom * zoom_factor).clamp(0.2, 3.0);
                if let Some(mouse_pos) = response.hover_pos() {
                    let world_mouse = self.screen_to_world(mouse_pos);
                    self.pan = mouse_pos - world_mouse.to_vec2() * self.zoom;
                }
            }

            // Панорамирование зажатием ПКМ или СКМ
            if response.dragged_by(egui::PointerButton::Secondary) || response.dragged_by(egui::PointerButton::Middle) {
                self.pan += response.drag_delta();
            }

            // Рисуем сетку (точки)
            let step = 32.0 * self.zoom;
            if step > 10.0 {
                let x_start = self.pan.x % step;
                let y_start = self.pan.y % step;
                let mut x = x_start;
                while x < rect.max.x {
                    let mut y = y_start;
                    while y < rect.max.y {
                        painter.circle_filled(Pos2::new(x, y), 1.2, GRID_DOT);
                        y += step;
                    }
                    x += step;
                }
            }

            // Рисуем связи (стрелки)
            for (e_idx, edge) in self.graph.edges.iter().enumerate() {
                if let (Some(n1), Some(n2)) = (
                    self.graph.nodes.iter().find(|n| n.id == edge.from),
                    self.graph.nodes.iter().find(|n| n.id == edge.to),
                ) {
                    let p1 = self.world_to_screen(Pos2::new(n1.x + n1.w / 2.0, n1.y + n1.h / 2.0));
                    let p2 = self.world_to_screen(Pos2::new(n2.x + n2.w / 2.0, n2.y + n2.h / 2.0));
                    let col = parse_color(&edge.color);
                    let stroke = if !n1.enabled { Stroke::new(1.5, Color32::from_gray(90)) } else { Stroke::new(2.5, col) };

                    // Плавная кривая Безье
                    let cp1 = p1 + Vec2::new((p2.x - p1.x) * 0.5, 0.0);
                    let cp2 = p2 - Vec2::new((p2.x - p1.x) * 0.5, 0.0);

                    let mut prev = p1;
                    for t in 1..=20 {
                        let tf = t as f32 / 20.0;
                        let pt = cubic_bezier(p1, cp1, cp2, p2, tf);
                        painter.line_segment([prev, pt], stroke);
                        prev = pt;
                    }

                    // Метка посередине
                    if !edge.label.is_empty() {
                        let mid = cubic_bezier(p1, cp1, cp2, p2, 0.5);
                        painter.text(mid, egui::Align2::CENTER_CENTER, &edge.label, FontId::proportional(11.0), TEXT_DIM);
                    }
                }
            }

            // Рисуем ноды
            for (idx, node) in self.graph.nodes.iter_mut().enumerate() {
                let screen_pos = self.world_to_screen(Pos2::new(node.x, node.y));
                let screen_w = node.w * self.zoom;
                let screen_h = node.h * self.zoom;
                let node_rect = Rect::from_min_size(screen_pos, Vec2::new(screen_w, screen_h));

                let base_color = parse_color(&node.color);
                let alpha = if node.enabled { 255 } else { 100 };
                let fill = Color32::from_rgba_premultiplied(35, 35, 40, alpha);
                let stroke_col = Color32::from_rgba_premultiplied(base_color.r(), base_color.g(), base_color.b(), alpha);
                let stroke_width = if self.selected_node == Some(idx) { 2.5 } else { 1.5 };

                painter.rect(node_rect, CornerRadius::same(8), fill, Stroke::new(stroke_width, stroke_col));

                // Шапка ноды
                let header_rect = Rect::from_min_size(screen_pos, Vec2::new(screen_w, 26.0 * self.zoom));
                painter.text(
                    header_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &node.title,
                    FontId::proportional(13.5 * self.zoom.clamp(0.7, 1.3)),
                    if node.enabled { TEXT_LIGHT } else { TEXT_DIM },
                );

                // Тело ноды (заметка)
                if !node.note.is_empty() {
                    let note_rect = Rect::from_min_max(
                        screen_pos + Vec2::new(8.0, 32.0 * self.zoom),
                        screen_pos + Vec2::new(screen_w - 8.0, screen_h - 8.0),
                    );
                    painter.text(
                        note_rect.min,
                        egui::Align2::LEFT_TOP,
                        &node.note,
                        FontId::proportional(11.0 * self.zoom.clamp(0.7, 1.3)),
                        TEXT_NOTE,
                    );
                }

                // Взаимодействие с нодой (ЛКМ перетаскивание)
                let node_resp = ui.interact(node_rect, ui.id().with(idx), Sense::click_and_drag());
                if node_resp.clicked() {
                    self.selected_node = Some(idx);
                    self.selected_edge = None;
                }
                if node_resp.dragged() && node_resp.button() == egui::PointerButton::Primary {
                    let world_mouse = self.screen_to_world(ui.input(|i| i.pointer.interact_pos()).unwrap_or(screen_pos));
                    node.x = world_mouse.x - node.w / 2.0;
                    node.y = world_mouse.y - node.h / 2.0;
                }
            }

            // Двойной клик на пустом месте холста -> создать ноду
            if response.double_clicked() && self.selected_node.is_none() {
                if let Some(pos) = response.hover_pos() {
                    let world = self.screen_to_world(pos);
                    let title = self.graph.take_next_title();
                    self.graph.add_node(title, [world.x - 110.0, world.y - 60.0]);
                }
            }

            // Клавиша Delete для удаления выбранной ноды
            if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
                if let Some(idx) = self.selected_node {
                    self.graph.remove_node(idx);
                    self.selected_node = None;
                } else if let Some(e_idx) = self.selected_edge {
                    self.graph.edges.remove(e_idx);
                    self.selected_edge = None;
                }
            }
        });
    }
}

fn cubic_bezier(p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, t: f32) -> Pos2 {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;

    let mut p = p0.to_vec2() * uuu;
    p += p1.to_vec2() * (3.0 * uu * t);
    p += p2.to_vec2() * (3.0 * u * tt);
    p += p3.to_vec2() * ttt;
    Pos2::new(p.x, p.y)
}
fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
