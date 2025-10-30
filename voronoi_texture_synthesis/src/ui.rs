use eframe::egui;
use crate::generator::{TextureApp, TextureType};
use crate::noise::DistanceMetric;

pub struct TextureUi;

impl TextureUi {
    pub fn draw_control_panel(ui: &mut egui::Ui, app: &mut TextureApp) {
        ui.heading("Voronoi Texture Synthesis");
        ui.separator();

        ui.label("Texture Type:");
        egui::ComboBox::from_id_source("texture_type")
            .selected_text(format!("{:?}", app.texture_type))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.texture_type, TextureType::VoronoiCells, "Voronoi Cells");
                ui.selectable_value(&mut app.texture_type, TextureType::WorleyNoise, "Worley Noise");
                ui.selectable_value(&mut app.texture_type, TextureType::DistanceField, "Distance Field");
                ui.selectable_value(&mut app.texture_type, TextureType::ColoredCells, "Colored Cells");
                ui.selectable_value(&mut app.texture_type, TextureType::FractalVoronoi, "Fractal Voronoi");
            });

        ui.separator();
        ui.label("Noise Parameters:");

        let mut num_points = app.generator.noise.points.len();
        ui.add(egui::Slider::new(&mut num_points, 10..=500).text("Number of Points"));
        if num_points != app.generator.noise.points.len() {
            app.set_num_points(num_points);
        }
        
        ui.label("Distance Metric:");
        let mut current_metric = app.generator.noise.metric;
        egui::ComboBox::from_id_source("distance_metric")
            .selected_text(format!("{:?}", current_metric))
            .show_ui(ui, |ui| {
                if ui.selectable_value(&mut current_metric, DistanceMetric::Euclidean, "Euclidean").clicked() {
                    app.set_distance_metric(DistanceMetric::Euclidean);
                }
                if ui.selectable_value(&mut current_metric, DistanceMetric::Manhattan, "Manhattan").clicked() {
                    app.set_distance_metric(DistanceMetric::Manhattan);
                }
                if ui.selectable_value(&mut current_metric, DistanceMetric::Chebyshev, "Chebyshev").clicked() {
                    app.set_distance_metric(DistanceMetric::Chebyshev);
                }
                if ui.selectable_value(&mut current_metric, DistanceMetric::Minkowski(2.0), "Minkowski (p=2)").clicked() {
                    app.set_distance_metric(DistanceMetric::Minkowski(2.0));
                }
                if ui.selectable_value(&mut current_metric, DistanceMetric::Minkowski(1.5), "Minkowski (p=1.5)").clicked() {
                    app.set_distance_metric(DistanceMetric::Minkowski(1.5));
                }
            });

        let mut scale = app.generator.scale;
        ui.add(egui::Slider::new(&mut scale, 0.1..=20.0).text("Scale"));
        if scale != app.generator.scale {
            app.set_scale(scale);
        }

        let mut jitter = app.generator.noise.jitter;
        ui.add(egui::Slider::new(&mut jitter, 0.0..=0.1).text("Jitter"));
        if jitter != app.generator.noise.jitter {
            app.set_jitter(jitter);
        }

        if matches!(app.texture_type, TextureType::FractalVoronoi) {
            ui.separator();
            ui.label("Fractal Parameters:");
            let mut octaves = app.generator.octaves;
            ui.add(egui::Slider::new(&mut octaves, 1..=8).text("Octaves"));
            if octaves != app.generator.octaves {
                app.set_octaves(octaves);
            }

            let mut persistence = app.generator.persistence;
            ui.add(egui::Slider::new(&mut persistence, 0.0..=1.0).text("Persistence"));
            if persistence != app.generator.persistence {
                app.set_persistence(persistence);
            }

            let mut lacunarity = app.generator.lacunarity;
            ui.add(egui::Slider::new(&mut lacunarity, 1.0..=4.0).text("Lacunarity"));
            if lacunarity != app.generator.lacunarity {
                app.set_lacunarity(lacunarity);
            }
        }

        ui.separator();
        ui.label("Texture Settings:");
        let mut width = app.texture_size.0;
        let mut height = app.texture_size.1;
        ui.add(egui::Slider::new(&mut width, 64..=1024).text("Width"));
        ui.add(egui::Slider::new(&mut height, 64..=1024).text("Height"));
        if width != app.texture_size.0 || height != app.texture_size.1 {
            app.set_texture_size(width, height);
        }

        ui.separator();
        ui.checkbox(&mut app.auto_regenerate, "Auto-regenerate");
        ui.checkbox(&mut app.show_points, "Show Voronoi Points");

        if !app.auto_regenerate {
            ui.separator();
            if ui.button("Generate Texture").clicked() {
                app.regenerate_texture();
            }
        }

        ui.separator();
        ui.label("Info:");
        if let Some(texture) = &app.current_texture {
            ui.monospace(format!("Size: {}x{}", texture.width(), texture.height()));
        }
        ui.monospace(format!("Points: {}", app.generator.noise.points.len()));
    }

    pub fn draw_texture_display(ui: &mut egui::Ui, app: &mut TextureApp) {
        if let Some(texture) = &app.current_texture {
            let egui_texture = texture.as_egui_texture();
            let texture_id = ui.ctx().load_texture(
                "voronoi_texture",
                egui_texture,
                egui::TextureOptions::default()
            );

            ui.heading("Voronoi Texture Preview");
            ui.label("Drag to pan, scroll to zoom");

            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Fixed: removed second argument
                    ui.image(&texture_id);
                });
        } else {
            ui.label("No texture generated");
        }
    }
}