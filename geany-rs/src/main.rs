#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use geany_rs::GeanyApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title(format!("Geany-Rs v{} - Rust IDE", geany_rs::VERSION)),
        ..Default::default()
    };
    eframe::run_native("Geany-Rs", options, Box::new(|cc| Ok(Box::new(GeanyApp::new(cc)))))
}
