use eframe::{egui, run_native};
use voronoi_treemap::App;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(1400.0, 900.0)), // Larger default window
        min_window_size: Some(egui::vec2(1000.0, 700.0)),     // Set minimum size
        resizable: true,                                       // Allow resizing
        ..Default::default()
    };

    run_native(
        "🎯 Enhanced Voronoi Treemap",
        options,
        Box::new(|cc| {
            // Configure visual style for better appearance
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            
            Box::new(App::new(cc))
        }),
    )
}