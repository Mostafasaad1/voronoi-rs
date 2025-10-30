mod point;
mod voronoi;
mod animation;
mod ui;
mod app;

use eframe::egui;
use app::VoronoiApp;
use ui::ControlPanelState;

impl eframe::App for VoronoiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update(ctx);

        let mut control_panel_state = ControlPanelState::default();

        egui::SidePanel::left("control_panel").show(ctx, |ui| {
            control_panel_state = self.renderer.draw_control_panel(
                ui,
                &mut self.animation,
                &mut self.point_count,
                self.sites.len(),
            );
        });

        // Handle control panel actions
        self.handle_control_panel_actions(control_panel_state);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Centroidal Voronoi Tessellation");
            ui.label("Sites (red) move toward centroids (blue) of their Voronoi regions");
            
            let available_size = ui.available_size();
            let (rect, response) = ui.allocate_exact_size(available_size, egui::Sense::drag());
            
            self.handle_mouse_interaction(&response, &rect);
            self.renderer.draw_voronoi_diagram(
                ui,
                &rect,
                &self.points,
                &self.sites,
                &mut self.calculator,
            );
        });

        // Regenerate points if count changed
        if self.points.len() != self.point_count {
            self.generate_points();
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    println!("Starting Voronoi CVT application on WSL2...");
    println!("Using modular architecture with smooth animations");

    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(1200.0, 800.0)),
        resizable: true,
        vsync: true,
        ..Default::default()
    };
    
    eframe::run_native(
        "Voronoi Centroidal Voronoi Tessellation",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Box::<VoronoiApp>::default()
        }),
    )
}