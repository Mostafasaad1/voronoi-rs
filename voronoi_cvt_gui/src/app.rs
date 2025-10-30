use crate::point::{Point, Bounds};
use crate::voronoi::VoronoiCalculator;
use crate::animation::AnimationState;
use crate::ui::{Renderer, ControlPanelState};

pub struct VoronoiApp {
    pub points: Vec<Point>,
    pub sites: Vec<Point>,
    pub target_sites: Vec<Point>,
    pub bounds: Bounds,
    pub point_count: usize,
    pub iterations: usize,
    pub max_iterations: usize,
    
    // Modules
    pub calculator: VoronoiCalculator,
    pub animation: AnimationState,
    pub renderer: Renderer,
}

impl Default for VoronoiApp {
    fn default() -> Self {
        let bounds = Bounds::default();
        let num_sites = 15;
        
        let sites: Vec<Point> = (0..num_sites)
            .map(|_| Point::random(&bounds))
            .collect();
        
        let mut app = Self {
            points: Vec::new(),
            sites: sites.clone(),
            target_sites: sites,
            bounds,
            point_count: 400,
            iterations: 0,
            max_iterations: 200,
            calculator: VoronoiCalculator::new(),
            animation: AnimationState::new(),
            renderer: Renderer::new(),
        };
        
        app.generate_points();
        app
    }
}

impl VoronoiApp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn generate_points(&mut self) {
        self.points = (0..self.point_count)
            .map(|_| Point::random(&self.bounds))
            .collect();
        self.calculator.mark_cache_dirty();
    }

    pub fn reset(&mut self) {
        self.sites = (0..self.sites.len())
            .map(|_| Point::random(&self.bounds))
            .collect();
        self.target_sites = self.sites.clone();
        self.iterations = 0;
        self.animation.reset_animation();
        self.calculator.mark_cache_dirty();
    }

    pub fn add_site(&mut self) {
        let new_site = Point::random(&self.bounds);
        self.sites.push(new_site);
        self.target_sites.push(new_site);
        self.calculator.mark_cache_dirty();
    }

    pub fn remove_site(&mut self) {
        if self.sites.len() > 2 {
            self.sites.pop();
            self.target_sites.pop();
            self.calculator.mark_cache_dirty();
        }
    }

    pub fn lloyd_relaxation(&mut self) {
        let regions = self.calculator.compute_regions(&self.points, &self.sites);
        let centroids = VoronoiCalculator::compute_centroids(&regions, &self.sites);
        
        self.target_sites = centroids;
        
        if !self.animation.use_smooth_animation {
            // Immediate movement
            for (i, site) in self.sites.iter_mut().enumerate() {
                *site = self.target_sites[i];
            }
            self.calculator.mark_cache_dirty();
        }
        
        self.iterations += 1;
        self.animation.reset_animation();
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        self.animation.update_fps_counter();

        // Handle smooth animation
        if self.animation.use_smooth_animation && self.animation.is_animating {
            let needs_repaint = self.animation.update_smooth_animation(&mut self.sites, &self.target_sites);
            if needs_repaint {
                self.calculator.mark_cache_dirty();
                ctx.request_repaint();
            }
        }

        // Handle animation progression
        if self.animation.is_animating && !self.animation.use_smooth_animation && self.iterations < self.max_iterations {
            let steps = (self.animation.speed * 2.0) as usize;
            for _ in 0..steps {
                self.lloyd_relaxation();
            }
            ctx.request_repaint();
        } else if self.animation.is_animating && self.animation.use_smooth_animation && self.animation.progress >= 1.0 && self.iterations < self.max_iterations {
            self.animation.reset_animation();
            self.lloyd_relaxation();
        }
    }

    pub fn handle_mouse_interaction(&mut self, response: &egui::Response, rect: &egui::Rect) {
        if response.dragged() {
            if let Some(mouse_pos) = response.hover_pos() {
                let normalized_point = Point::from_screen_pos(mouse_pos, rect);
                self.points.push(normalized_point);
                self.point_count = self.points.len();
                self.calculator.mark_cache_dirty();
            }
        }
    }

    pub fn handle_control_panel_actions(&mut self, state: ControlPanelState) {
        if state.reset_requested {
            self.reset();
        }
        if state.step_requested {
            self.lloyd_relaxation();
        }
        if state.add_site_requested {
            self.add_site();
        }
        if state.remove_site_requested {
            self.remove_site();
        }
    }
}