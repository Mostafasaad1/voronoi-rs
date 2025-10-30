use egui::{Align2, Color32, Pos2, Stroke, Ui, Rect}; 
use crate::treemap::{TreeMap, TreeMapNode};
use crate::hierarchy::HierarchyData;

pub struct App {
    treemap: TreeMap,
    selected_node: Option<usize>,
    show_labels: bool,
    max_depth: usize,
    animation_time: f64,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let hierarchy = HierarchyData::create_sample_data();
        let treemap = TreeMap::new(hierarchy);
        
        Self {
            treemap,
            selected_node: None,
            show_labels: true,
            max_depth: 3,
            animation_time: 0.0,
        }
    }

    fn create_sample_data(&mut self) {
        let hierarchy = HierarchyData::create_sample_data();
        self.treemap = TreeMap::new(hierarchy);
        self.selected_node = None;
    }

    fn create_large_dataset(&mut self) {
        let hierarchy = HierarchyData::create_large_dataset();
        self.treemap = TreeMap::new(hierarchy);
        self.selected_node = None;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.animation_time = ctx.input(|i| i.time);
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        style.visuals.widgets.inactive.rounding = egui::Rounding::same(8.0);
        style.visuals.widgets.hovered.rounding = egui::Rounding::same(8.0);
        style.visuals.widgets.active.rounding = egui::Rounding::same(8.0);
        ctx.set_style(style);

        // 1. Show the main Central Panel (Visualization) first, taking up the full space
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("Visualization")
                        .size(18.0)
                        .strong()
                        .color(Color32::from_rgb(31, 41, 55))
                );
            });
            ui.add_space(10.0);

            let available = ui.available_size();

            // --- Calculate visualization size considering the floating panel ---
            const FLOATING_PANEL_WIDTH: f32 = 280.0;
            const FLOATING_PANEL_HEIGHT_OFFSET: f32 = 40.0; // Space from top for the panel
            const FLOATING_PANEL_SIDE_PADDING: f32 = 20.0; // Padding used for panel position

            let available_rect = ctx.available_rect();
            let panel_pos = Pos2::new(
                available_rect.min.x + FLOATING_PANEL_SIDE_PADDING, // Same as in Area
                available_rect.min.y + FLOATING_PANEL_HEIGHT_OFFSET // Same as in Area
            );

            // Define the area occupied by the floating panel
            let floating_panel_rect = Rect::from_min_size(panel_pos, egui::vec2(FLOATING_PANEL_WIDTH, available.y - FLOATING_PANEL_HEIGHT_OFFSET));

            // Calculate the remaining space for the visualization frame
            // For this example, let's assume the panel is on the left.
            // The visualization frame should not extend into the panel's space.
            let effective_available_width = if available_rect.min.x + FLOATING_PANEL_WIDTH + FLOATING_PANEL_SIDE_PADDING < available_rect.max.x {
                // If the panel fits on the left without exceeding the window width
                available.x - FLOATING_PANEL_WIDTH - (FLOATING_PANEL_SIDE_PADDING * 2.0) // Subtract panel width and its own padding
            } else {
                // If the panel is too wide, the visualization gets the original available space
                available.x
            };

            // Calculate viz_size based on the *effective* available width
            let viz_size = egui::vec2(
                (effective_available_width - 40.0).max(400.0), // Use effective width
                (available.y - 20.0).max(400.0)
            );
            // --- End of size calculation ---

            // Center the visualization frame horizontally within the *effective* available space
            let total_effective_width = viz_size.x + 40.0; // viz_size + margins
            let horizontal_padding = if total_effective_width < effective_available_width {
                (effective_available_width - total_effective_width) / 2.0
            } else {
                // If viz_size is larger than effective space, padding might be negative or zero
                (available.x - total_effective_width) / 2.0 // Fallback to original available width for centering calc
            };

            ui.horizontal(|ui| {
                ui.add_space(horizontal_padding.max(0.0)); // Ensure padding is not negative
                egui::Frame::none()
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(229, 231, 235)))
                    .rounding(12.0)
                    .inner_margin(16.0)
                    .show(ui, |ui| {
                        self.draw_treemap(ui, viz_size);
                    });
            });
        });

        // 2. Create the floating side panel using Area
        // Define the desired width for the floating panel
        const FLOATING_PANEL_WIDTH: f32 = 280.0;
        const FLOATING_PANEL_HEIGHT_OFFSET: f32 = 40.0; // Consistent offset
        const FLOATING_PANEL_SIDE_PADDING: f32 = 20.0; // Consistent padding

        // Calculate a position, e.g., top-left corner with some padding
        let available_rect = ctx.available_rect(); // Gets the full window area
        let panel_pos = Pos2::new(
            available_rect.min.x + FLOATING_PANEL_SIDE_PADDING, // 20px padding from the left edge
            available_rect.min.y + FLOATING_PANEL_HEIGHT_OFFSET  // 20px padding from the top edge
        );

        egui::Area::new("floating_control_panel") // Unique ID for the area
            .order(egui::Order::Middle) // Ensures it floats above content but below modals/popups
            .fixed_pos(panel_pos)       // Set the fixed position
            .show(ctx, |ui| {
                // Constrain the area's size explicitly
                ui.set_max_width(FLOATING_PANEL_WIDTH);
                // Optional: You can also set a max height if needed
                // ui.set_max_height(available_rect.height() - FLOATING_PANEL_HEIGHT_OFFSET); // Example

                // Add a frame to give the floating panel a background and border
                egui::Frame::window(&ctx.style())
                    .fill(Color32::from_rgba_premultiplied(255, 255, 255, 240)) // Slightly see-through white
                    .stroke(Stroke::new(1.0, Color32::from_rgb(200, 200, 200))) // Border
                    .rounding(8.0) // Rounded corners
                    .inner_margin(egui::Margin::symmetric(8.0, 8.0)) // Inner padding
                    .show(ui, |ui| {
                        // Now put the original side panel content here
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.add_space(10.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("🎯 Voronoi Treemap")
                                        .size(20.0)
                                        .strong()
                                        .color(Color32::from_rgb(59, 130, 246))
                                );
                                ui.label(
                                    egui::RichText::new("Interactive Visualization")
                                        .size(11.0)
                                        .color(Color32::from_rgb(107, 114, 128))
                                );
                            });
                            ui.add_space(16.0);
                            ui.separator();
                            ui.add_space(12.0);
                            egui::Frame::none()
                                .fill(Color32::from_rgb(249, 250, 251))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(229, 231, 235)))
                                .rounding(10.0)
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    Self::render_card_frame(ui, "📊 Data Sources");
                                    if ui.add_sized(
                                        [ui.available_width(), 36.0],
                                        egui::Button::new("📊 Sample Data")
                                            .fill(Color32::from_rgb(59, 130, 246))
                                    ).clicked() {
                                        self.create_sample_data();
                                    }
                                    ui.add_space(6.0);
                                    if ui.add_sized(
                                        [ui.available_width(), 36.0],
                                        egui::Button::new("📁 Large Dataset")
                                            .fill(Color32::from_rgb(34, 197, 94))
                                    ).clicked() {
                                        self.create_large_dataset();
                                    }
                                });
                            ui.add_space(12.0);
                            egui::Frame::none()
                                .fill(Color32::from_rgb(249, 250, 251))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(229, 231, 235)))
                                .rounding(10.0)
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    Self::render_card_frame(ui, "🎨 Display Settings");
                                    ui.checkbox(&mut self.show_labels, "🏷️ Show Labels");
                                    ui.add_space(8.0);
                                    ui.label("🔢 Max Depth");
                                    ui.add(egui::Slider::new(&mut self.max_depth, 1..=5)
                                        .show_value(true));
                                });
                            ui.add_space(12.0);
                            egui::Frame::none()
                                .fill(Color32::from_rgb(249, 250, 251))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(229, 231, 235)))
                                .rounding(10.0)
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    Self::render_card_frame(ui, "💡 Selected Node");
                                    if let Some(node_id) = self.selected_node {
                                        if let Some(node) = self.treemap.get_node(node_id) {
                                            self.render_info_row(ui, "📛", "Name", &node.name);
                                            self.render_info_row(ui, "📏", "Size", &format!("{:.1}", node.size));
                                            self.render_info_row(ui, "📊", "Level", &node.depth.to_string());
                                            self.render_info_row(ui, "📂", "Children", &node.children.len().to_string());
                                            self.render_info_row(ui, "🏷️", "Category", &node.category);
                                        }
                                    } else {
                                        ui.vertical_centered(|ui| {
                                            ui.add_space(8.0);
                                            ui.label(
                                                egui::RichText::new("👆 Click on any cell")
                                                    .color(Color32::from_rgb(107, 114, 128))
                                            );
                                            ui.label(
                                                egui::RichText::new("to see information")
                                                    .size(11.0)
                                                    .color(Color32::from_rgb(156, 163, 175))
                                            );
                                            ui.add_space(8.0);
                                        });
                                    }
                                });
                            ui.add_space(12.0);
                            egui::Frame::none()
                                .fill(Color32::from_rgb(249, 250, 251))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(229, 231, 235)))
                                .rounding(10.0)
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    Self::render_card_frame(ui, "ℹ️ How It Works");
                                    Self::render_help_item(ui, "•", "Each cell size represents data value");
                                    Self::render_help_item(ui, "•", "Larger cells = bigger values");
                                    Self::render_help_item(ui, "•", "Nested cells show hierarchy");
                                    Self::render_help_item(ui, "•", "Colors indicate categories");
                                    Self::render_help_item(ui, "•", "Click to select and inspect");
                                });
                            ui.add_space(20.0);
                        });
                    });
            });
    }
}


impl App {
    fn render_card_frame(ui: &mut Ui, title: &str) {
        ui.label(
            egui::RichText::new(title)
                .size(13.0)
                .strong()
                .color(Color32::from_rgb(31, 41, 55))
        );
        ui.add_space(8.0);
    }

    fn render_info_row(&self, ui: &mut Ui, icon: &str, label: &str, value: &str) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(icon).size(12.0));
            ui.label(
                egui::RichText::new(format!("{}:", label))
                    .size(12.0)
                    .color(Color32::from_rgb(107, 114, 128))
            );
            ui.label(
                egui::RichText::new(value)
                    .size(12.0)
                    .strong()
                    .color(Color32::from_rgb(31, 41, 55))
            );
        });
    }

    fn render_help_item(ui: &mut Ui, bullet: &str, text: &str) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(bullet)
                    .color(Color32::from_rgb(59, 130, 246))
            );
            ui.label(
                egui::RichText::new(text)
                    .size(11.0)
                    .color(Color32::from_rgb(75, 85, 99))
            );
        });
    }

    fn draw_treemap(&mut self, ui: &mut Ui, size: egui::Vec2) {
        let (response, painter) = ui.allocate_painter(size, egui::Sense::click());
        let rect = response.rect;

        painter.rect_filled(
            rect,
            8.0,
            Color32::from_rgb(250, 251, 252)
        );

        let to_screen = |point: &crate::point::Point| -> Pos2 {
            Pos2::new(
                (rect.left() + point.x * rect.width()).clamp(rect.left(), rect.right()),
                (rect.top() + point.y * rect.height()).clamp(rect.top(), rect.bottom()),
            )
        };

        if response.clicked() {
            if let Some(pointer_pos) = response.interact_pointer_pos() {
                let click_point = crate::point::Point::new(
                    ((pointer_pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0),
                    ((pointer_pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0),
                );
                self.selected_node = self.treemap.find_node_at_point(&click_point);
            }
        }

        let mut visible_nodes: Vec<_> = self.treemap.get_visible_nodes(self.max_depth).clone();
        visible_nodes.sort_by(|a, b| a.depth.cmp(&b.depth));

        for node in &visible_nodes {
            let color = self.get_enhanced_color_for_node(node);
            let points: Vec<Pos2> = node.polygon.iter()
                .map(to_screen)
                .filter(|p| rect.contains(*p))
                .collect();

            if points.len() >= 3 {
                let clipped_points = self.clip_polygon_to_rect(&points, rect);
                
                if clipped_points.len() >= 3 {
                    self.draw_enhanced_cell(&painter, &clipped_points, color, node);

                    if self.show_labels {
                        self.draw_enhanced_label(&painter, &clipped_points, node);
                    }
                }
            }
        }
    }

    fn clip_polygon_to_rect(&self, points: &[Pos2], rect: Rect) -> Vec<Pos2> {
        points.iter().map(|p| {
            Pos2::new(
                p.x.clamp(rect.left(), rect.right()),
                p.y.clamp(rect.top(), rect.bottom())
            )
        }).collect()
    }

    fn get_enhanced_color_for_node(&self, node: &TreeMapNode) -> Color32 {
        let base_color = match node.category.as_str() {
            "Technology" => Color32::from_rgb(59, 130, 246),
            "Science" => Color32::from_rgb(34, 197, 94),
            "Arts" => Color32::from_rgb(249, 115, 22),
            "Business" => Color32::from_rgb(147, 51, 234),
            "Education" => Color32::from_rgb(245, 158, 11),
            "Media" => Color32::from_rgb(239, 68, 68),
            "System" => Color32::from_rgb(20, 184, 166),
            "Root" => Color32::from_rgb(107, 114, 128),
            "Engineering" => Color32::from_rgb(79, 70, 229),
            "Product" => Color32::from_rgb(236, 72, 153),
            "Sales" => Color32::from_rgb(34, 197, 94),
            "Marketing" => Color32::from_rgb(251, 146, 60),
            "Operations" => Color32::from_rgb(139, 69, 19),
            "HR" => Color32::from_rgb(167, 139, 250),
            "Healthcare" => Color32::from_rgb(236, 72, 153),
            _ => {
                let hue = ((node.id * 137) % 360) as f32;
                let saturation = 70.0 + (node.id % 20) as f32;
                let lightness = 50.0 + (node.depth as f32 * 5.0);
                self.hsl_to_rgb(hue, saturation, lightness)
            }
        };

        let depth_factor = (node.depth as f32) * 0.15;
        let adjusted_color = self.adjust_color_for_depth(base_color, depth_factor, node.depth);
        
        if node.depth > 1 {
            let alpha = (220.0 - (node.depth as f32 * 25.0)).clamp(140.0, 220.0);
            Color32::from_rgba_premultiplied(
                adjusted_color.r(),
                adjusted_color.g(),
                adjusted_color.b(),
                alpha as u8
            )
        } else {
            adjusted_color
        }
    }

    fn draw_enhanced_cell(&self, painter: &egui::Painter, points: &[Pos2], color: Color32, node: &TreeMapNode) {
        if points.len() < 3 {
            return;
        }

        if node.depth <= 2 {
            let shadow_offset = egui::vec2(1.5, 1.5);
            let shadow_points: Vec<Pos2> = points.iter()
                .map(|p| *p + shadow_offset)
                .collect();
            
            let shadow_color = Color32::from_black_alpha(30);
            painter.add(egui::Shape::convex_polygon(
                shadow_points,
                shadow_color,
                Stroke::NONE,
            ));
        }

        let stroke_width = if Some(node.id) == self.selected_node {
            2.5
        } else if node.depth == 0 {
            2.0
        } else {
            1.0
        };
        
        let stroke_color = if Some(node.id) == self.selected_node {
            Color32::from_rgb(59, 130, 246)
        } else {
            Color32::from_rgba_premultiplied(255, 255, 255, 180)
        };

        painter.add(egui::Shape::convex_polygon(
            points.to_vec(),
            color,
            Stroke::new(stroke_width, stroke_color),
        ));

        if Some(node.id) == self.selected_node {
            let inner_points: Vec<Pos2> = points.iter()
                .map(|p| {
                    let center = self.calculate_centroid(points);
                    let dir_x = p.x - center.x;
                    let dir_y = p.y - center.y;
                    Pos2::new(center.x + dir_x * 0.95, center.y + dir_y * 0.95)
                })
                .collect();
            
            let highlight_color = Color32::from_rgba_premultiplied(59, 130, 246, 40);
            painter.add(egui::Shape::convex_polygon(
                inner_points,
                highlight_color,
                Stroke::NONE,
            ));
        }
    }

    fn calculate_centroid(&self, points: &[Pos2]) -> Pos2 {
        let mut x = 0.0;
        let mut y = 0.0;
        for point in points {
            x += point.x;
            y += point.y;
        }
        let count = points.len() as f32;
        Pos2::new(x / count, y / count)
    }

    fn hsl_to_rgb(&self, h: f32, s: f32, l: f32) -> Color32 {
        let h = h / 360.0;
        let s = s / 100.0;
        let l = l / 100.0;

        if s == 0.0 {
            let gray = (l * 255.0) as u8;
            return Color32::from_rgb(gray, gray, gray);
        }

        let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        
        let r = Self::hue_to_rgb(p, q, h + 1.0/3.0);
        let g = Self::hue_to_rgb(p, q, h);
        let b = Self::hue_to_rgb(p, q, h - 1.0/3.0);
        
        Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
    }
        
    fn hue_to_rgb(p: f32, q: f32, mut t: f32) -> f32 {
        if t < 0.0 { t += 1.0; }
        if t > 1.0 { t -= 1.0; }
        if t < 1.0/6.0 { return p + (q - p) * 6.0 * t; }
        if t < 1.0/2.0 { return q; }
        if t < 2.0/3.0 { return p + (q - p) * (2.0/3.0 - t) * 6.0; }
        p
    }

    fn adjust_color_for_depth(&self, color: Color32, depth_factor: f32, depth: usize) -> Color32 {
        if depth == 0 {
            self.desaturate_color(color, 0.15)
        } else if depth == 1 {
            color
        } else {
            let darker = self.darken_color(color, depth_factor * 0.6);
            self.saturate_color(darker, depth_factor * 0.3)
        }
    }

    fn darken_color(&self, color: Color32, factor: f32) -> Color32 {
        let r = (color.r() as f32 * (1.0 - factor)).max(0.0) as u8;
        let g = (color.g() as f32 * (1.0 - factor)).max(0.0) as u8;
        let b = (color.b() as f32 * (1.0 - factor)).max(0.0) as u8;
        Color32::from_rgb(r, g, b)
    }

    fn saturate_color(&self, color: Color32, factor: f32) -> Color32 {
        let avg = (color.r() as f32 + color.g() as f32 + color.b() as f32) / 3.0;
        let r = (color.r() as f32 + (color.r() as f32 - avg) * factor).clamp(0.0, 255.0) as u8;
        let g = (color.g() as f32 + (color.g() as f32 - avg) * factor).clamp(0.0, 255.0) as u8;
        let b = (color.b() as f32 + (color.b() as f32 - avg) * factor).clamp(0.0, 255.0) as u8;
        Color32::from_rgb(r, g, b)
    }

    fn desaturate_color(&self, color: Color32, factor: f32) -> Color32 {
        let avg = (color.r() as f32 + color.g() as f32 + color.b() as f32) / 3.0;
        let r = (color.r() as f32 + (avg - color.r() as f32) * factor).clamp(0.0, 255.0) as u8;
        let g = (color.g() as f32 + (avg - color.g() as f32) * factor).clamp(0.0, 255.0) as u8;
        let b = (color.b() as f32 + (avg - color.b() as f32) * factor).clamp(0.0, 255.0) as u8;
        Color32::from_rgb(r, g, b)
    }

    fn draw_enhanced_label(&self, painter: &egui::Painter, points: &[Pos2], node: &TreeMapNode) {
        if points.len() < 3 {
            return;
        }

        let cell_metrics = self.calculate_cell_metrics(points);
        let min_size_for_label = if node.depth == 0 { 70.0 } else if node.depth == 1 { 55.0 } else { 45.0 };
        
        if cell_metrics.size < min_size_for_label {
            return;
        }

        let font_size = self.calculate_font_size(cell_metrics.size, node.depth);
        let text = self.format_label_text(node, cell_metrics.size);
        let text_color = if node.depth <= 1 {
            Color32::WHITE
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        
        self.draw_text_with_shadow(painter, &cell_metrics, &text, font_size, text_color);
    }

    fn calculate_cell_metrics(&self, points: &[Pos2]) -> CellMetrics {
        let centroid = self.calculate_centroid(points);
        let bounds = points.iter().fold(
            (points[0].x, points[0].x, points[0].y, points[0].y),
            |(min_x, max_x, min_y, max_y), p| {
                (min_x.min(p.x), max_x.max(p.x), min_y.min(p.y), max_y.max(p.y))
            }
        );
        
        let cell_width = bounds.1 - bounds.0;
        let cell_height = bounds.3 - bounds.2;
        let cell_size = cell_width.min(cell_height);
        
        CellMetrics {
            centroid,
            width: cell_width,
            height: cell_height,
            size: cell_size,
            #[allow(dead_code)]
            bounds,
        }
    }

    fn calculate_font_size(&self, cell_size: f32, depth: usize) -> f32 {
        let base_size = (cell_size * 0.12).max(9.0);
        let max_size = match depth {
            0 => 18.0,
            1 => 14.0,
            2 => 12.0,
            _ => 10.0,
        };
        base_size.min(max_size)
    }

    fn format_label_text(&self, node: &TreeMapNode, cell_size: f32) -> String {
        if cell_size > 90.0 && node.size > 0.1 {
            format!("{}\n{:.1}", node.name, node.size)
        } else if cell_size > 60.0 {
            node.name.clone()
        } else if node.name.len() <= 8 {
            node.name.clone()
        } else {
            format!("{}…", &node.name[..node.name.len().min(6)])
        }
    }

    fn draw_text_with_shadow(&self, painter: &egui::Painter, metrics: &CellMetrics, text: &str, font_size: f32, text_color: Color32) {
        let max_text_width = metrics.width - 16.0;
        let max_text_height = metrics.height - 16.0;
        
        if max_text_width <= 0.0 || max_text_height <= 0.0 {
            return;
        }
        
        let galley = painter.layout(
            text.to_string(),
            egui::FontId::proportional(font_size),
            text_color,
            max_text_width,
        );

        if galley.size().x > max_text_width || galley.size().y > max_text_height {
            return;
        }

        let text_pos = metrics.centroid - egui::vec2(galley.size().x / 2.0, galley.size().y / 2.0);
        
        let shadow_pos = text_pos + egui::vec2(0.5, 0.5);
        let shadow_galley = painter.layout(
            text.to_string(),
            egui::FontId::proportional(font_size),
            Color32::from_black_alpha(100),
            max_text_width,
        );
        painter.galley(shadow_pos, shadow_galley);
        
        painter.galley(text_pos, galley);
    }
}

struct CellMetrics {
    centroid: Pos2,
    width: f32,
    height: f32,
    size: f32,
    #[allow(dead_code)]
    bounds: (f32, f32, f32, f32),
}