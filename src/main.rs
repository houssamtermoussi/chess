#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod engine;
mod game;
mod notation;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 780.0])
            .with_min_inner_size([880.0, 640.0])
            .with_title("Échecs"),
        ..Default::default()
    };

    eframe::run_native(
        "Échecs",
        options,
        Box::new(|cc| {
            app::setup_fonts(&cc.egui_ctx);
            app::setup_style(&cc.egui_ctx);
            Ok(Box::new(app::ChessApp::new()))
        }),
    )
}
