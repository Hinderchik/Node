//! Точка входа: запуск eframe-приложения, тёмная тема, системные шрифты.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod demo;
mod graph;
mod script;

/// Подключаем системные шрифты Windows, чтобы кириллица и моноширинный
/// текст отображались гарантированно (а не зависели от встроенных шрифтов).
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        (
            "C:/Windows/Fonts/segoeui.ttf",
            egui::FontFamily::Proportional,
            "segoeui",
        ),
        (
            "C:/Windows/Fonts/consola.ttf",
            egui::FontFamily::Monospace,
            "consola",
        ),
    ];

    for (path, family, name) in candidates {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        ctx.add_font(egui::FontInsert {
            name: name.to_owned(),
            data: egui::FontData::from_owned(bytes),
            families: vec![egui::InsertFontFamily {
                family,
                priority: egui::FontPriority::Highest,
            }],
        });
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_title("Node — визуальный редактор графов")
        .with_inner_size(egui::vec2(1500.0, 900.0))
        .with_min_inner_size(egui::vec2(980.0, 620.0));

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Node",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(app::NodeApp::new()))
        }),
    )
}
