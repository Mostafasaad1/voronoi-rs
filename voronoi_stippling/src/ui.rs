use eframe::egui;
use crate::stipple::{StippleGenerator, StippleDistribution, DotStyle};
use crate::image_processing::ProcessedImage;

pub struct StippleUi;

impl StippleUi {
    pub fn draw_control_panel(ui: &mut egui::Ui, generator: &mut StippleGenerator, image: Option<&ProcessedImage>) {
        ui.heading("Voronoi-based Stippling");
        ui.separator();

        // Use collapsible sections for better organization and to reduce visual clutter
        egui::CollapsingHeader::new("Performance")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(&mut generator.settings.fast_mode, "🚀 Fast Mode")
                    .on_hover_text("Enables faster processing at the cost of quality");
                if generator.settings.fast_mode {
                    ui.label("⚠️ Fast mode reduces quality for better performance");
                }
            });

        ui.separator();

        egui::CollapsingHeader::new("Stipple Settings")
            .default_open(true)
            .show(ui, |ui| {
                let max_points = if generator.settings.fast_mode { 2000 } else { 10000 };
                ui.add(egui::Slider::new(&mut generator.settings.num_points, 100..=max_points)
                    .text("Number of Points")
                    .clamp_to_range(true));

                ui.horizontal(|ui| {
                    ui.label("Distribution:");
                    egui::ComboBox::from_id_source("distribution")
                        .selected_text(format!("{:?}", generator.settings.distribution))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut generator.settings.distribution, StippleDistribution::Uniform, "Uniform");
                            ui.selectable_value(&mut generator.settings.distribution, StippleDistribution::DensityBased, "Density Based");
                            if !generator.settings.fast_mode {
                                ui.selectable_value(&mut generator.settings.distribution, StippleDistribution::Adaptive, "Adaptive");
                            }
                        });
                });

                ui.horizontal(|ui| {
                    ui.label("Dot Style:");
                    egui::ComboBox::from_id_source("dot_style")
                        .selected_text(format!("{:?}", generator.settings.dot_style))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut generator.settings.dot_style, DotStyle::Circle, "Circle");
                            ui.selectable_value(&mut generator.settings.dot_style, DotStyle::Square, "Square");
                            ui.selectable_value(&mut generator.settings.dot_style, DotStyle::FixedSize, "Fixed Size");
                        });
                });

                ui.add(egui::Slider::new(&mut generator.settings.dot_size, 0.5..=10.0)
                    .text("Dot Size")
                    .clamp_to_range(true));
            });

        ui.separator();

        egui::CollapsingHeader::new("Relaxation")
            .default_open(true)
            .show(ui, |ui| {
                let max_iterations = if generator.settings.fast_mode { 30 } else { 200 };
                ui.add(egui::Slider::new(&mut generator.settings.iterations, 1..=max_iterations)
                    .text("Iterations")
                    .clamp_to_range(true));
                ui.monospace(format!("Current iteration: {}/{}", 
                    generator.settings.current_iteration, generator.settings.iterations));

                ui.checkbox(&mut generator.settings.use_color, "Use Color")
                    .on_hover_text("Applies color from the original image to stipples");
            });

        ui.separator();

        egui::CollapsingHeader::new("Actions")
            .default_open(true)
            .show(ui, |ui| {
                // Arrange buttons in a grid for better space usage
                egui::Grid::new("actions_grid")
                    .num_columns(2)
                    .spacing([10.0, 5.0])
                    .show(ui, |ui| {
                        if ui.button("🎨 Generate Stipples").clicked() {
                            if let Some(img) = image {
                                generator.generate_initial_points_fast(img);
                                generator.reset_iterations();
                            }
                        }
                        if ui.button("🔄 Relax Points").clicked() {
                            if let Some(img) = image {
                                generator.relax_points_fast(img);
                            }
                        }
                        ui.end_row();

                        if ui.button("⚡ Auto Relax").clicked() {
                            if let Some(img) = image {
                                // Do fewer iterations in auto mode
                                let target_iterations = generator.settings.current_iteration + 
                                    if generator.settings.fast_mode { 5 } else { 10 };
                                
                                while generator.settings.current_iteration < target_iterations && 
                                      !generator.is_converged() {
                                    generator.relax_points_fast(img);
                                }
                            }
                        }
                        if ui.button("🔄 Reset").clicked() {
                            generator.reset_iterations();
                            if let Some(img) = image {
                                generator.generate_initial_points_fast(img);
                            }
                        }
                    });
            });

        ui.separator();

        egui::CollapsingHeader::new("Statistics")
            .default_open(false)  // Collapse by default to save space
            .show(ui, |ui| {
                ui.monospace(format!("Points: {}", generator.points.len()));
                if let Some(img) = image {
                    ui.monospace(format!("Image: {}x{}", img.width, img.height));
                }
                ui.monospace(format!("Fast mode: {}", generator.settings.fast_mode));
            });
    }

    // Improved canvas drawing with optional grid overlay for debugging
    pub fn draw_stipple_canvas(ui: &mut egui::Ui, generator: &StippleGenerator, rect: egui::Rect, background_color: egui::Color32, show_grid: bool) {
        let painter = ui.painter();

        // Draw background
        painter.rect_filled(rect, 0.0, background_color);

        // Draw stipple points - use simpler rendering for performance
        for stipple_point in &generator.points {
            let screen_pos = stipple_point.position.transform_to_rect(&rect);
            let color = if generator.settings.use_color {
                egui::Color32::from_rgba_unmultiplied(
                    (stipple_point.color.r * 255.0) as u8,
                    (stipple_point.color.g * 255.0) as u8,
                    (stipple_point.color.b * 255.0) as u8,
                    255,
                )
            } else {
                // For grayscale, use luminance to determine darkness
                let intensity = (stipple_point.luminance * 255.0) as u8;
                egui::Color32::from_gray(intensity)
            };

            // Always use circles for performance
            painter.circle_filled(screen_pos, stipple_point.size, color);
        }

        if show_grid {
            // Optional grid for layout debugging
            let grid_spacing = 20.0;
            let stroke = egui::Stroke::new(0.5, egui::Color32::from_gray(128));
            for x in (rect.min.x as i32..=rect.max.x as i32).step_by(grid_spacing as usize) {
                painter.vline(x as f32, rect.y_range(), stroke);
            }
            for y in (rect.min.y as i32..=rect.max.y as i32).step_by(grid_spacing as usize) {
                painter.hline(rect.x_range(), y as f32, stroke);
            }
        }

        // Draw bounding box
        painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, egui::Color32::GRAY));
    }

    // Improved preview with zoom option
    pub fn draw_image_preview(ui: &mut egui::Ui, image: Option<&ProcessedImage>, rect: egui::Rect, zoom_factor: f32) {
        let painter = ui.painter();

        if let Some(img) = image {
            let egui_texture = img.to_egui_texture();
            let texture_id = ui.ctx().load_texture(
                "source_image",
                egui_texture,
                egui::TextureOptions::default()
            );

            // Apply zoom by adjusting UV rect
            let uv_min = egui::Pos2::new(0.5 - 0.5 / zoom_factor, 0.5 - 0.5 / zoom_factor);
            let uv_max = egui::Pos2::new(0.5 + 0.5 / zoom_factor, 0.5 + 0.5 / zoom_factor);
            let uv_rect = egui::Rect::from_min_max(uv_min, uv_max);

            painter.image(
                texture_id.id(),
                rect,
                uv_rect,
                egui::Color32::WHITE,
            );
        } else {
            painter.rect_filled(rect, 0.0, egui::Color32::DARK_GRAY);
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "No image loaded",
                egui::FontId::proportional(16.0),
                egui::Color32::WHITE,
            );
        }

        painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, egui::Color32::GRAY));
    }
}