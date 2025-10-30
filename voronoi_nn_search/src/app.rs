use egui::{Color32, Pos2, Stroke};
use crate::voronoi::VoronoiDiagram;
use crate::point::Point;
use crate::nn_search::NNSearch;

pub struct App {
    voronoi: VoronoiDiagram,
    nn_search: NNSearch,
    sites: Vec<Point>,
    query_point: Option<Point>,
    nearest_site: Option<usize>,
    performance_stats: PerformanceStats,
    config: Config,
}

pub struct PerformanceStats {
    pub brute_force_time: f64,
    pub voronoi_time: f64,
    pub spatial_hash_time: f64,
    pub queries_per_second: f64,
}

pub struct Config {
    pub num_sites: usize,
    pub show_voronoi: bool,
    pub show_spatial_hash: bool,
    pub search_method: SearchMethod,
    pub auto_query: bool,
    pub query_speed: f32,
}

#[derive(PartialEq, Clone)]
pub enum SearchMethod {
    BruteForce,
    Voronoi,
    SpatialHash,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let num_sites = 1000;
        let sites = Self::generate_random_sites(num_sites);
        let voronoi = VoronoiDiagram::new(sites.clone());
        let nn_search = NNSearch::new(&sites);
        
        Self {
            voronoi,
            nn_search,
            sites,
            query_point: None,
            nearest_site: None,
            performance_stats: PerformanceStats {
                brute_force_time: 0.0,
                voronoi_time: 0.0,
                spatial_hash_time: 0.0,
                queries_per_second: 0.0,
            },
            config: Config {
                num_sites,
                show_voronoi: true,
                show_spatial_hash: false,
                search_method: SearchMethod::Voronoi,
                auto_query: false,
                query_speed: 1.0,
            },
        }
    }

    fn generate_random_sites(n: usize) -> Vec<Point> {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        (0..n).map(|_| Point::new(rng.gen_range(0.1..0.9), rng.gen_range(0.1..0.9))).collect()
    }

    fn update_sites(&mut self) {
        self.sites = Self::generate_random_sites(self.config.num_sites);
        self.voronoi = VoronoiDiagram::new(self.sites.clone());
        self.nn_search = NNSearch::new(&self.sites);
        self.query_point = None;
        self.nearest_site = None;
    }

    fn handle_query(&mut self, query_point: Point) {
        self.query_point = Some(query_point);
        
        let start = std::time::Instant::now();
        
        self.nearest_site = match self.config.search_method {
            SearchMethod::BruteForce => {
                Some(self.nn_search.brute_force_nearest(&query_point))
            }
            SearchMethod::Voronoi => {
                Some(self.voronoi.find_nearest_site(&query_point))
            }
            SearchMethod::SpatialHash => {
                Some(self.nn_search.spatial_hash_nearest(&query_point))
            }
        };

        let duration = start.elapsed().as_secs_f64();
        
        // Update performance stats
        match self.config.search_method {
            SearchMethod::BruteForce => self.performance_stats.brute_force_time = duration,
            SearchMethod::Voronoi => self.performance_stats.voronoi_time = duration,
            SearchMethod::SpatialHash => self.performance_stats.spatial_hash_time = duration,
        }
        
        self.performance_stats.queries_per_second = 1.0 / duration;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle auto-query
        if self.config.auto_query {
            ctx.request_repaint();
            let query_point = Point::new(
                (ctx.input(|i| i.time) * self.config.query_speed as f64).sin().abs() as f32 * 0.8 + 0.1,
                (ctx.input(|i| i.time) * self.config.query_speed as f64 * 1.3).cos().abs() as f32 * 0.8 + 0.1,
            );
            self.handle_query(query_point);
        }

        // Handle manual query
        if let Some(pointer_pos) = ctx.pointer_latest_pos() {
            if ctx.input(|i| i.pointer.primary_pressed()) {
                let rect = ctx.screen_rect();
                let query_point = Point::new(
                    (pointer_pos.x - rect.left()) / rect.width(),
                    (pointer_pos.y - rect.top()) / rect.height(),
                );
                self.handle_query(query_point);
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // Control panel
            egui::SidePanel::left("controls").show_inside(ui, |ui| {
                ui.heading("Nearest Neighbor Search");
                ui.separator();

                ui.heading("Configuration");
                if ui.add(egui::Slider::new(&mut self.config.num_sites, 10..=5000).text("Sites")).changed() {
                    self.update_sites();
                }

                ui.separator();
                ui.heading("Search Method");
                ui.radio_value(&mut self.config.search_method, SearchMethod::BruteForce, "Brute Force");
                ui.radio_value(&mut self.config.search_method, SearchMethod::Voronoi, "Voronoi");
                ui.radio_value(&mut self.config.search_method, SearchMethod::SpatialHash, "Spatial Hash");

                ui.separator();
                ui.heading("Visualization");
                ui.checkbox(&mut self.config.show_voronoi, "Show Voronoi Diagram");
                ui.checkbox(&mut self.config.show_spatial_hash, "Show Spatial Hash Grid");
                ui.checkbox(&mut self.config.auto_query, "Auto Query");
                if self.config.auto_query {
                    ui.add(egui::Slider::new(&mut self.config.query_speed, 0.1..=5.0).text("Query Speed"));
                }

                ui.separator();
                ui.heading("Performance");
                ui.label(format!("Query Time: {:.6} ms", 
                    match self.config.search_method {
                        SearchMethod::BruteForce => self.performance_stats.brute_force_time,
                        SearchMethod::Voronoi => self.performance_stats.voronoi_time,
                        SearchMethod::SpatialHash => self.performance_stats.spatial_hash_time,
                    } * 1000.0
                ));
                ui.label(format!("QPS: {:.0}", self.performance_stats.queries_per_second));
                
                ui.separator();
                ui.label("Click and drag to query manually");
            });

            // Main visualization area
            egui::CentralPanel::default().show_inside(ui, |ui| {
                self.draw_visualization(ui);
            });
        });
    }
}

impl App {
    fn draw_visualization(&self, ui: &mut egui::Ui) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::drag());

        // Convert to screen coordinates
        let to_screen = |point: &Point| {
            let rect = response.rect;
            Pos2::new(
                rect.left() + point.x * rect.width(),
                rect.top() + point.y * rect.height(),
            )
        };

        // Draw spatial hash grid if enabled
        if self.config.show_spatial_hash {
            self.nn_search.draw_grid(&painter, &to_screen);
        }

        // Draw Voronoi diagram if enabled
        if self.config.show_voronoi {
            self.voronoi.draw(&painter, &to_screen);
        }

        // Draw sites
        for (i, site) in self.sites.iter().enumerate() {
            let color = if Some(i) == self.nearest_site {
                Color32::RED
            } else {
                Color32::GRAY
            };
            let screen_pos = to_screen(site);
            painter.circle_filled(screen_pos, 2.0, color);
        }

        // Draw query point and connection to nearest site
        if let (Some(query_point), Some(nearest_idx)) = (self.query_point, self.nearest_site) {
            let query_screen = to_screen(&query_point);
            let nearest_screen = to_screen(&self.sites[nearest_idx]);
            
            // Draw connection line
            painter.line_segment(
                [query_screen, nearest_screen],
                Stroke::new(1.0, Color32::RED),
            );
            
            // Draw query point
            painter.circle_filled(query_screen, 4.0, Color32::GREEN);
        }
    }
}