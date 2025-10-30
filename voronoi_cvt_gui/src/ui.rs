use eframe::egui;
use crate::point::Point;
use crate::voronoi::{VoronoiCalculator, compute_convex_hull};

#[derive(Default)]
pub struct ControlPanelState {
    pub reset_requested: bool,
    pub step_requested: bool,
    pub add_site_requested: bool,
    pub remove_site_requested: bool,
}

pub struct Renderer {
    pub show_voronoi: bool,
    pub show_points: bool,
    pub show_centroids: bool,
}

impl Default for Renderer {
    fn default() -> Self {
        Self {
            show_voronoi: true,
            show_points: true,
            show_centroids: true,
        }
    }
}

impl Renderer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn draw_voronoi_diagram(
        &self,
        ui: &mut egui::Ui,
        rect: &egui::Rect,
        points: &[Point],
        sites: &[Point],
        calculator: &mut VoronoiCalculator,
    ) {
        let painter = ui.painter();

        // Compute regions once and reuse
        let regions = calculator.compute_regions(points, sites);

        // Draw Voronoi regions
        if self.show_voronoi {
            for (site_index, region_points) in &regions {
                if region_points.len() < 3 {
                    continue;
                }
                
                let max_points = 50.min(region_points.len());
                let step = if region_points.len() > max_points {
                    region_points.len() / max_points
                } else {
                    1
                };
                
                let sampled_points: Vec<egui::Pos2> = region_points
                    .iter()
                    .step_by(step)
                    .take(max_points)
                    .map(|p| p.transform_to_rect(rect))
                    .collect();
                
                if sampled_points.len() >= 3 {
                    let hull_points = compute_convex_hull(&sampled_points);
                    if hull_points.len() >= 3 {
                        let color = egui::Color32::from_rgb(
                            ((site_index * 47) % 200 + 55) as u8,
                            ((site_index * 79) % 200 + 55) as u8,
                            ((site_index * 113) % 200 + 55) as u8,
                        ).gamma_multiply(0.3);
                        
                        painter.add(egui::Shape::convex_polygon(
                            hull_points,
                            color,
                            egui::Stroke::new(1.0, color.gamma_multiply(0.6)),
                        ));
                    }
                }
            }
        }

        // Draw points
        if self.show_points {
            let points_to_draw = 200.min(points.len());
            let step = if points.len() > points_to_draw {
                points.len() / points_to_draw
            } else {
                1
            };
            
            for point in points.iter().step_by(step).take(points_to_draw) {
                let pos = point.transform_to_rect(rect);
                painter.circle_filled(pos, 1.0, egui::Color32::DARK_GRAY);
            }
        }

        // Draw sites and centroids
        let centroids = VoronoiCalculator::compute_centroids(&regions, sites);
        
        for (i, site) in sites.iter().enumerate() {
            let site_pos = site.transform_to_rect(rect);
            let centroid_pos = centroids[i].transform_to_rect(rect);
            
            // Draw connection line
            if self.show_centroids {
                painter.line_segment(
                    [site_pos, centroid_pos],
                    egui::Stroke::new(1.5, egui::Color32::GREEN.gamma_multiply(0.7)),
                );
            }

            // Draw site
            painter.circle_filled(site_pos, 4.0, egui::Color32::RED);
            painter.circle_stroke(site_pos, 5.0, egui::Stroke::new(1.0, egui::Color32::WHITE));

            // Draw centroid
            if self.show_centroids {
                painter.circle_filled(centroid_pos, 3.0, egui::Color32::BLUE);
                painter.circle_stroke(centroid_pos, 4.0, egui::Stroke::new(1.0, egui::Color32::WHITE));
            }
        }

        self.draw_info_overlay(painter, rect, points.len(), sites.len());
    }

    fn draw_info_overlay(
        &self,
        painter: &egui::Painter,
        rect: &egui::Rect,
        point_count: usize,
        site_count: usize,
    ) {
        let info_text = format!("Sites: {} | Points: {}", site_count, point_count);
        
        painter.rect_filled(
            egui::Rect::from_min_size(rect.left_top(), egui::vec2(rect.width(), 25.0)),
            0.0,
            egui::Color32::from_black_alpha(180),
        );
        
        painter.text(
            rect.left_top() + egui::vec2(10.0, 15.0),
            egui::Align2::LEFT_TOP,
            info_text,
            egui::FontId::monospace(14.0),
            egui::Color32::WHITE,
        );
    }

    pub fn draw_control_panel(
        &mut self,
        ui: &mut egui::Ui,
        animation: &mut crate::animation::AnimationState,
        point_count: &mut usize,
        site_count: usize,
    ) -> ControlPanelState {
        let mut state = ControlPanelState::default();

        ui.heading("Voronoi CVT");
        ui.separator();
        
        ui.label("Simulation Control:");
        ui.horizontal(|ui| {
            if ui.button("Reset").clicked() {
                state.reset_requested = true;
            }
            if ui.button("Step").clicked() {
                state.step_requested = true;
            }
        });
        
        ui.horizontal(|ui| {
            let button_text = if animation.is_animating { "Pause" } else { "Animate" };
            if ui.button(button_text).clicked() {
                animation.toggle_animation();
            }
        });
        
        ui.add(egui::Slider::new(&mut animation.speed, 0.1..=3.0).text("Speed"));
        ui.separator();
        
        ui.label("Display Options:");
        ui.checkbox(&mut self.show_voronoi, "Show Regions");
        ui.checkbox(&mut self.show_points, "Show Points");
        ui.checkbox(&mut self.show_centroids, "Show Centroids");
        ui.checkbox(&mut animation.use_smooth_animation, "Smooth Animation");
        ui.separator();
        
        ui.label("Performance:");
        ui.add(egui::Slider::new(point_count, 100..=2000).text("Point Count"));
        ui.horizontal(|ui| {
            if ui.button("Fewer Sites").clicked() {
                state.remove_site_requested = true;
            }
            if ui.button("More Sites").clicked() {
                state.add_site_requested = true;
            }
        });
        ui.separator();
        
        ui.label("Statistics:");
        ui.monospace(format!("Sites: {}", site_count));
        ui.monospace(format!("Points: {}", point_count));
        ui.monospace(format!("FPS: {:.0}", animation.fps));
        if animation.use_smooth_animation && animation.progress < 1.0 {
            ui.monospace(format!("Progress: {:.0}%", animation.progress * 100.0));
        }

        state
    }
}