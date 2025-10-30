mod point;
mod noise;
mod texture;
mod generator;
mod ui;

use eframe::egui;
use generator::TextureApp;
use ui::TextureUi;

impl eframe::App for TextureApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("control_panel")
            .min_width(300.0)
            .show(ctx, |ui| {
                TextureUi::draw_control_panel(ui, self);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            TextureUi::draw_texture_display(ui, self);
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    println!("Starting Voronoi Texture Synthesis...");

    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(1200.0, 800.0)),
        resizable: true,
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "Voronoi Texture Synthesis & Noise",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Box::<TextureApp>::default()
        }),
    )
}