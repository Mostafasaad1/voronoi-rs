mod point;
mod grid;
mod voronoi;
mod pathfinding;
mod decomposition;
mod ui;

use eframe::egui;
use decomposition::DecompositionApp;
use ui::PathfindingUi;

impl eframe::App for DecompositionApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update animation if active
        if self.animation.is_animating {
            if self.update_animation() {
                ctx.request_repaint();
            }
        }

        egui::SidePanel::left("control_panel")
            .min_width(300.0)
            .show(ctx, |ui| {
                PathfindingUi::draw_control_panel(ui, self);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Voronoi Decomposition for Pathfinding");
            ui.label("Click to place obstacles, Shift+Click for start, Ctrl+Click for goal");
            
            if self.use_animation && self.animation.total_steps > 0 {
                ui.label("🎬 Animation Active - Watch the algorithm explore step by step!");
            }
            
            let available_size = ui.available_size();
            let (rect, _) = ui.allocate_exact_size(available_size, egui::Sense::click());
            
            PathfindingUi::draw_grid(ui, self, rect);
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    println!("Starting Voronoi Pathfinding Decomposition...");

    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(1200.0, 800.0)),
        resizable: true,
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "Voronoi Decomposition for Pathfinding",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Box::<DecompositionApp>::default()
        }),
    )
}