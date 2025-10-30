use eframe::egui;
use crate::decomposition::DecompositionApp;
use crate::pathfinding::PathfindingAlgorithm;

pub struct PathfindingUi;

impl PathfindingUi {
    pub fn draw_control_panel(ui: &mut egui::Ui, app: &mut DecompositionApp) {
        ui.heading("Voronoi Pathfinding");
        ui.separator();

        ui.label("Environment:");
        ui.horizontal(|ui| {
            if ui.button("Random Obstacles").clicked() {
                app.regenerate_obstacles();
            }
            if ui.button("Maze").clicked() {
                app.regenerate_maze();
            }
            if ui.button("Clear All").clicked() {
                *app = DecompositionApp::new();
            }
        });

        ui.add(egui::Slider::new(&mut app.obstacle_density, 0.0..=0.5).text("Obstacle Density"));
        
        ui.separator();
        ui.label("Voronoi Decomposition:");
        ui.horizontal(|ui| {
            if ui.button("Regenerate Voronoi").clicked() {
                app.regenerate_voronoi();
            }
        });
        
        let mut num_sites = app.num_sites;
        ui.add(egui::Slider::new(&mut num_sites, 5..=100).text("Number of Sites"));
        if num_sites != app.num_sites {
            app.num_sites = num_sites;
            app.regenerate_voronoi();
        }

        ui.separator();
        ui.label("Pathfinding:");
        ui.horizontal(|ui| {
            if ui.button("Random Start/Goal").clicked() {
                app.randomize_points();
            }
            if ui.button("Find Path").clicked() {
                app.find_path();
            }
            if ui.button("Clear Path").clicked() {
                app.clear_path();
            }
        });

        ui.label("Algorithm:");
        egui::ComboBox::from_id_source("algorithm")
            .selected_text(format!("{:?}", app.pathfinder.algorithm))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.pathfinder.algorithm, PathfindingAlgorithm::AStar, "A*");
                ui.selectable_value(&mut app.pathfinder.algorithm, PathfindingAlgorithm::Dijkstra, "Dijkstra");
                ui.selectable_value(&mut app.pathfinder.algorithm, PathfindingAlgorithm::VoronoiAStar, "Voronoi A*");
                ui.selectable_value(&mut app.pathfinder.algorithm, PathfindingAlgorithm::VoronoiDijkstra, "Voronoi Dijkstra");
            });

        ui.checkbox(&mut app.pathfinder.allow_diagonal, "Allow Diagonal Movement");
        
        ui.separator();
        ui.label("Animation:");
        ui.checkbox(&mut app.use_animation, "Enable Animation");
        
        if app.use_animation {
            ui.add(egui::Slider::new(&mut app.animation.animation_speed, 0.1..=5.0).text("Animation Speed"));
            
            ui.horizontal(|ui| {
                if ui.button("⏸️ Pause").clicked() {
                    app.pause_animation();
                }
                if ui.button("▶️ Resume").clicked() {
                    app.resume_animation();
                }
                if ui.button("⏭️ Step Fwd").clicked() {
                    app.step_animation_forward();
                }
                if ui.button("⏮️ Step Back").clicked() {
                    app.step_animation_backward();
                }
            });

            ui.checkbox(&mut app.animation.show_open_set, "Show Open Set");
            ui.checkbox(&mut app.animation.show_closed_set, "Show Closed Set");
            ui.checkbox(&mut app.animation.show_current_path, "Show Current Path");

            if app.animation.total_steps > 0 {
                ui.add(egui::Slider::new(&mut app.animation.current_step, 0..=app.animation.total_steps).text("Animation Step"));
                ui.monospace(format!("Step: {}/{}", app.animation.current_step, app.animation.total_steps));
            }
        }
        
        ui.separator();
        ui.label("Display Options:");
        ui.checkbox(&mut app.show_regions, "Show Voronoi Regions");
        ui.checkbox(&mut app.show_edges, "Show Voronoi Edges");
        ui.checkbox(&mut app.show_sites, "Show Voronoi Sites");

        ui.separator();
        ui.label("Statistics:");
        if app.path_result.success {
            ui.monospace(format!("Path length: {:.2}", app.path_result.cost));
            ui.monospace(format!("Cells explored: {}", app.path_result.explored.len()));
            if app.use_animation {
                ui.monospace(format!("Steps taken: {}", app.animation.total_steps));
            }
        } else if app.start_point.is_some() && app.goal_point.is_some() {
            ui.monospace("No path found!");
        }
        ui.monospace(format!("Voronoi sites: {}", app.decomposition.sites.len()));
    }

    pub fn draw_grid(ui: &mut egui::Ui, app: &mut DecompositionApp, rect: egui::Rect) {
        let painter = ui.painter();
        let cell_size = (rect.width() / app.grid.width() as f32).min(rect.height() / app.grid.height() as f32);
        
        // Draw grid cells
        for x in 0..app.grid.width() {
            for y in 0..app.grid.height() {
                let point = crate::point::Point::new(x, y);
                if let Some(cell_type) = app.grid.get_cell(&point) {
                    let color = cell_type.color();
                    let screen_pos = egui::pos2(
                        rect.left() + x as f32 * cell_size,
                        rect.top() + y as f32 * cell_size,
                    );
                    
                    painter.rect_filled(
                        egui::Rect::from_min_size(screen_pos, egui::vec2(cell_size, cell_size)),
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(
                            color.to_rgba()[0],
                            color.to_rgba()[1],
                            color.to_rgba()[2],
                            color.to_rgba()[3],
                        ),
                    );

                    // Draw cell border
                    painter.rect_stroke(
                        egui::Rect::from_min_size(screen_pos, egui::vec2(cell_size, cell_size)),
                        0.0,
                        egui::Stroke::new(0.5, egui::Color32::GRAY),
                    );
                }
            }
        }

        // Draw Voronoi regions (transparent overlay)
        if app.show_regions {
            for (site, region) in &app.decomposition.regions {
                let region_color = Self::site_color(site);
                for &point in region {
                    let screen_pos = egui::pos2(
                        rect.left() + point.x as f32 * cell_size,
                        rect.top() + point.y as f32 * cell_size,
                    );
                    
                    painter.rect_filled(
                        egui::Rect::from_min_size(screen_pos, egui::vec2(cell_size, cell_size)),
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(
                            region_color.to_rgba()[0],
                            region_color.to_rgba()[1],
                            region_color.to_rgba()[2],
                            50, // Semi-transparent
                        ),
                    );
                }
            }
        }

        // Draw Voronoi edges
        if app.show_edges {
            for &(site_a, site_b) in &app.decomposition.edges {
                let pos_a = egui::pos2(
                    rect.left() + site_a.x as f32 * cell_size + cell_size / 2.0,
                    rect.top() + site_a.y as f32 * cell_size + cell_size / 2.0,
                );
                let pos_b = egui::pos2(
                    rect.left() + site_b.x as f32 * cell_size + cell_size / 2.0,
                    rect.top() + site_b.y as f32 * cell_size + cell_size / 2.0,
                );
                
                painter.line_segment(
                    [pos_a, pos_b],
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 255, 0)),
                );
            }
        }

        // Draw Voronoi sites
        if app.show_sites {
            for &site in &app.decomposition.sites {
                let screen_pos = egui::pos2(
                    rect.left() + site.x as f32 * cell_size + cell_size / 2.0,
                    rect.top() + site.y as f32 * cell_size + cell_size / 2.0,
                );
                
                painter.circle_filled(
                    screen_pos,
                    cell_size / 3.0,
                    egui::Color32::from_rgb(255, 0, 255),
                );
                painter.circle_stroke(
                    screen_pos,
                    cell_size / 3.0,
                    egui::Stroke::new(1.0, egui::Color32::WHITE),
                );
            }
        }

        // Handle mouse interaction
        let response = ui.interact(rect, ui.id(), egui::Sense::click());
        if response.clicked() {
            if let Some(mouse_pos) = response.hover_pos() {
                let grid_x = ((mouse_pos.x - rect.left()) / cell_size) as i32;
                let grid_y = ((mouse_pos.y - rect.top()) / cell_size) as i32;
                let point = crate::point::Point::new(grid_x, grid_y);
                
                if app.grid.is_in_bounds(&point) {
                    let shift_pressed = ui.ctx().input(|i| i.modifiers.shift);
                    let ctrl_pressed = ui.ctx().input(|i| i.modifiers.ctrl);
                    
                    if shift_pressed {
                        app.set_start_point(point);
                    } else if ctrl_pressed {
                        app.set_goal_point(point);
                    } else if app.grid.is_traversable(&point) {
                        app.grid.set_cell(point, crate::grid::CellType::Obstacle);
                        app.regenerate_voronoi();
                    } else {
                        app.grid.set_cell(point, crate::grid::CellType::Empty);
                        app.regenerate_voronoi();
                    }
                }
            }
        }
    }

    fn site_color(site: &crate::point::Point) -> crate::point::Color {
        let hash = (site.x * 31 + site.y * 17) as f32;
        let r = (hash.sin() * 0.5 + 0.5).abs();
        let g = ((hash * 2.0).sin() * 0.5 + 0.5).abs();
        let b = ((hash * 3.0).sin() * 0.5 + 0.5).abs();
        crate::point::Color::new(r, g, b)
    }
}