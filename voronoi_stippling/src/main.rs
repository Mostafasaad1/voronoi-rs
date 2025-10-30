mod point;
mod image_processing;
mod voronoi;
mod stipple;
mod ui;

use eframe::egui;
use std::path::PathBuf;
use image_processing::ProcessedImage;
use stipple::StippleGenerator;
use ui::StippleUi;

#[derive(Default)]
struct StippleApp {
    generator: StippleGenerator,
    source_image: Option<ProcessedImage>,
    processed_image: Option<ProcessedImage>,
    show_source_image: bool,
    background_color: egui::Color32,
    image_path: Option<PathBuf>,
    file_dialog_open: bool,
}

impl StippleApp {
    fn new() -> Self {
        Self {
            background_color: egui::Color32::WHITE,
            ..Default::default()
        }
    }

    fn load_image_from_bytes(&mut self, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        let img = image::load_from_memory(bytes)?;
        
        let processed = match img.color() {
            image::ColorType::L8 | image::ColorType::La8 => {
                let gray_image = img.to_luma8();
                ProcessedImage::from_grayscale(&gray_image)
            }
            _ => {
                let rgba_image = img.to_rgba8();
                ProcessedImage::from_image(&rgba_image)
            }
        };

        self.source_image = Some(processed.clone());
        self.processed_image = Some(processed);

        Ok(())
    }

    fn apply_image_processing(&mut self) {
        if let Some(source) = &self.source_image {
            let processed = source.clone();
            self.processed_image = Some(processed);
        }
    }

    fn open_file_dialog(&mut self) {
        self.file_dialog_open = true;
    }

    fn handle_file_dialog(&mut self, ctx: &egui::Context) {
        if self.file_dialog_open {
            let mut should_load_sample = false;
            let mut should_close = false;
            
            egui::Window::new("Load Image")
                .open(&mut self.file_dialog_open)
                .show(ctx, |ui| {
                    ui.label("File dialog not available in this environment.");
                    ui.label("Please load images programmatically or use a different platform.");
                    ui.separator();
                    
                    if ui.button("Load Sample Image").clicked() {
                        should_load_sample = true;
                        should_close = true;
                    }
                    
                    if ui.button("Close").clicked() {
                        should_close = true;
                    }
                });
            
            if should_close {
                self.file_dialog_open = false;
            }
            
            if should_load_sample {
                self.load_sample_image();
            }
        }
    }

    fn load_sample_image(&mut self) {
        // Create a simple sample image programmatically
        let width = 400;
        let height = 300;
        let mut image_buffer = image::RgbaImage::new(width, height);
        
        for (x, y, pixel) in image_buffer.enumerate_pixels_mut() {
            // Create a gradient pattern with some circles
            let r = (x as f32 / width as f32 * 255.0) as u8;
            let g = (y as f32 / height as f32 * 255.0) as u8;
            let b: u8 = 128;
            
            // Add some circular patterns
            let center_x = width as f32 / 2.0;
            let center_y = height as f32 / 2.0;
            let distance = ((x as f32 - center_x).powi(2) + (y as f32 - center_y).powi(2)).sqrt();
            let circle_intensity = ((distance / 100.0).sin().abs() * 255.0) as u8;
            
            // Use saturating_add to avoid overflow
            *pixel = image::Rgba([
                r.saturating_add(circle_intensity),
                g.saturating_add(circle_intensity),
                b.saturating_add(circle_intensity),
                255,
            ]);
        }
        
        let processed = ProcessedImage::from_image(&image_buffer);
        self.source_image = Some(processed.clone());
        self.processed_image = Some(processed);
    }
}

impl eframe::App for StippleApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_file_dialog(ctx);

        egui::TopBottomPanel::top("menu_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Voronoi-based Stippling");

                if ui.button("Load Image").clicked() {
                    self.open_file_dialog();
                }

                if ui.button("Load Sample").clicked() {
                    self.load_sample_image();
                }

                ui.checkbox(&mut self.show_source_image, "Show Source Image");
                
                ui.label("Background:");
                egui::widgets::color_picker::color_edit_button_srgba(
                    ui,
                    &mut self.background_color,
                    egui::color_picker::Alpha::Opaque,
                );
            });
        });

        egui::SidePanel::left("control_panel")
            .min_width(300.0)
            .show(ctx, |ui| {
                StippleUi::draw_control_panel(ui, &mut self.generator, self.processed_image.as_ref());
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.processed_image.is_none() {
                ui.vertical_centered(|ui| {
                    ui.heading("Welcome to Voronoi Stippling!");
                    ui.label("Load an image to get started.");
                    ui.separator();
                    
                    if ui.button("📷 Load Sample Image").clicked() {
                        self.load_sample_image();
                    }
                    
                    ui.separator();
                    ui.label("Features:");
                    ui.label("• Convert images to stipple art");
                    ui.label("• Multiple distribution algorithms");
                    ui.label("• Voronoi-based point relaxation");
                    ui.label("• Real-time parameter controls");
                });
            } else if self.show_source_image {
                // Split view: source image and stipple result
                ui.columns(2, |columns| {
                    columns[0].vertical(|ui| {
                        ui.heading("Source Image");
                        let available_size = ui.available_size();
                        let (rect, _) = ui.allocate_exact_size(available_size, egui::Sense::hover());
                        // StippleUi::draw_image_preview(ui, self.source_image.as_ref(), rect);
                        StippleUi::draw_image_preview(ui, self.source_image.as_ref(), rect, 1.0);
                    });

                    columns[1].vertical(|ui| {
                        ui.heading("Stipple Result");
                        let available_size = ui.available_size();
                        let (rect, _) = ui.allocate_exact_size(available_size, egui::Sense::hover());
                        // StippleUi::draw_stipple_canvas(ui, &self.generator, rect, self.background_color);
                        StippleUi::draw_stipple_canvas(ui, &self.generator, rect, self.background_color, false);
                    });
                });
            } else {
                // Full view: only stipple result
                ui.heading("Stipple Artwork");
                let available_size = ui.available_size();
                let (rect, _) = ui.allocate_exact_size(available_size, egui::Sense::hover());
                // StippleUi::draw_stipple_canvas(ui, &self.generator, rect, self.background_color);
                StippleUi::draw_stipple_canvas(ui, &self.generator, rect, self.background_color, false);
            }
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    println!("Starting Voronoi-based Stippling Application...");

    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(1200.0, 800.0)),
        resizable: true,
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "Voronoi-based Stippling",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Box::<StippleApp>::new(StippleApp::new())
        }),
    )
}