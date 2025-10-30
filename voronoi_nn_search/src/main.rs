use eframe::{egui, run_native};
use voronoi_nn_search::App;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(1200.0, 800.0)),
        ..Default::default()
    };

    run_native(
        "Voronoi Nearest Neighbor Search",
        options,
        Box::new(|cc| Box::new(App::new(cc))),
    )
}