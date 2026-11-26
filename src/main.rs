// src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod demo;
mod graph;
mod script;

use eframe::egui::ViewportBuilder;

fn main() -> eframe::Result {
    let viewport = ViewportBuilder::default()
        .with_title("node – graph editor")
        .with_inner_size([1400.0, 900.0])
        .with_min_inner_size([960.0, 520.0]);
    let native_options = eframe::NativeOptions { viewport, ..Default::default() };

    eframe::run_native("node", native_options, Box::new(|cc| {
        cc.egui_ctx.set_theme("dark".into());
        cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
        Ok(Box::new(app::NodeApp::new()))
    }))
}
