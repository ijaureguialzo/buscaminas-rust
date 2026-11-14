//! Buscaminas: clon del clásico de 1995 con reglas modernas, en Rust + egui.

use eframe::egui;

/// Ventana de la aplicación.
struct App;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            let rect = ui.available_rect_before_wrap();
            ui.painter().rect(
                rect,
                0.0,
                egui::Color32::from_rgb(0xc0, 0xc0, 0xc0),
                egui::Stroke::NONE,
                egui::StrokeKind::Middle,
            );
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([100.0, 100.0])
            .with_resizable(false),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native("Buscaminas", options, Box::new(|_cc| Ok(Box::new(App))))
}
