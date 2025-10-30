use crate::point::Point;
use crate::grid::Grid;
use crate::voronoi::VoronoiDecomposition;
use crate::pathfinding::{Pathfinder, PathfindingResult, PathfindingStep};
use std::time::{Instant, Duration};

#[derive(Clone, Debug)]
pub struct AnimationState {
    pub is_animating: bool,
    pub current_step: usize,
    pub total_steps: usize,
    pub animation_speed: f32,
    pub last_update: Instant,
    pub show_open_set: bool,
    pub show_closed_set: bool,
    pub show_current_path: bool,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self {
            is_animating: false,
            current_step: 0,
            total_steps: 0,
            animation_speed: 1.0,
            last_update: Instant::now(),
            show_open_set: true,
            show_closed_set: true,
            show_current_path: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DecompositionApp {
    pub grid: Grid,
    pub decomposition: VoronoiDecomposition,
    pub pathfinder: Pathfinder,
    pub start_point: Option<Point>,
    pub goal_point: Option<Point>,
    pub path_result: PathfindingResult,
    pub show_regions: bool,
    pub show_edges: bool,
    pub show_sites: bool,
    pub num_sites: usize,
    pub obstacle_density: f32,
    pub animation: AnimationState, // New: animation state
    pub use_animation: bool,       // New: toggle between instant and animated
}

impl Default for DecompositionApp {
    fn default() -> Self {
        let grid = Grid::new(50, 50);
        let decomposition = VoronoiDecomposition::new(grid.clone(), 20);
        
        Self {
            grid,
            decomposition,
            pathfinder: Pathfinder::default(),
            start_point: None,
            goal_point: None,
            path_result: PathfindingResult::new(),
            show_regions: true,
            show_edges: true,
            show_sites: true,
            num_sites: 20,
            obstacle_density: 0.2,
            animation: AnimationState::default(),
            use_animation: false,
        }
    }
}

impl DecompositionApp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn regenerate_obstacles(&mut self) {
        self.grid.generate_random_obstacles(self.obstacle_density);
        self.decomposition.regenerate_sites(self.num_sites);
        self.clear_path();
        self.reset_animation();
    }

    pub fn regenerate_maze(&mut self) {
        self.grid.generate_maze_obstacles();
        self.decomposition.regenerate_sites(self.num_sites);
        self.clear_path();
        self.reset_animation();
    }

    pub fn regenerate_voronoi(&mut self) {
        self.decomposition.regenerate_sites(self.num_sites);
        self.clear_path();
        self.reset_animation();
    }

    pub fn set_start_point(&mut self, point: Point) {
        if self.grid.is_traversable(&point) {
            if let Some(old_start) = self.start_point {
                self.grid.set_cell(old_start, crate::grid::CellType::Empty);
            }
            self.start_point = Some(point);
            self.grid.set_cell(point, crate::grid::CellType::Start);
            self.find_path();
        }
    }

    pub fn set_goal_point(&mut self, point: Point) {
        if self.grid.is_traversable(&point) {
            if let Some(old_goal) = self.goal_point {
                self.grid.set_cell(old_goal, crate::grid::CellType::Empty);
            }
            self.goal_point = Some(point);
            self.grid.set_cell(point, crate::grid::CellType::Goal);
            self.find_path();
        }
    }

    pub fn find_path(&mut self) {
        self.clear_path();
        self.reset_animation();

        if let (Some(start), Some(goal)) = (self.start_point, self.goal_point) {
            self.path_result = self.pathfinder.find_path(
                &self.grid,
                start,
                goal,
                Some(&self.decomposition),
            );

            if self.use_animation && !self.path_result.steps.is_empty() {
                self.start_animation();
            } else {
                // Instant solution - mark explored cells and path immediately
                for &point in &self.path_result.explored {
                    if self.grid.get_cell(&point) == Some(crate::grid::CellType::Empty) {
                        self.grid.set_cell(point, crate::grid::CellType::Explored);
                    }
                }

                for &point in &self.path_result.path {
                    if point != start && point != goal {
                        self.grid.set_cell(point, crate::grid::CellType::Path);
                    }
                }
            }
        }
    }

    pub fn start_animation(&mut self) {
        self.animation.is_animating = true;
        self.animation.current_step = 0;
        self.animation.total_steps = self.path_result.steps.len();
        self.animation.last_update = Instant::now();
    }

    pub fn reset_animation(&mut self) {
        self.animation = AnimationState::default();
    }

    pub fn update_animation(&mut self) -> bool {
        if !self.animation.is_animating || self.animation.current_step >= self.animation.total_steps {
            return false;
        }

        let now = Instant::now();
        let frame_duration = Duration::from_secs_f32(0.1 / self.animation.animation_speed);
        
        if now.duration_since(self.animation.last_update) >= frame_duration {
            self.animation.current_step += 1;
            self.animation.last_update = now;

            // Update grid visualization for current animation step
            self.clear_animation_visualization();
            
            if let Some(step) = self.path_result.steps.get(self.animation.current_step - 1) {
                // Show open set (nodes to be explored)
                if self.animation.show_open_set {
                    for &point in &step.open_set {
                        if self.grid.get_cell(&point) == Some(crate::grid::CellType::Empty) {
                            self.grid.set_cell(point, crate::grid::CellType::Explored);
                        }
                    }
                }

                // Show closed set (already explored nodes)
                if self.animation.show_closed_set {
                    for &point in &step.closed_set {
                        if self.grid.get_cell(&point) == Some(crate::grid::CellType::Empty) {
                            self.grid.set_cell(point, crate::grid::CellType::Explored);
                        }
                    }
                }

                // Show current path
                if self.animation.show_current_path {
                    let current_path = self.reconstruct_path_from_step(step);
                    for &point in &current_path {
                        if point != self.start_point.unwrap() && point != self.goal_point.unwrap() {
                            if self.grid.get_cell(&point) == Some(crate::grid::CellType::Empty) {
                                self.grid.set_cell(point, crate::grid::CellType::Path);
                            }
                        }
                    }
                }

                // Highlight current node
                if let Some(current) = self.path_result.steps.get(self.animation.current_step - 1) {
                    if current.current != self.start_point.unwrap() && current.current != self.goal_point.unwrap() {
                        self.grid.set_cell(current.current, crate::grid::CellType::Path);
                    }
                }
            }

            // If we reached the final step, mark the complete path
            if self.animation.current_step >= self.animation.total_steps {
                if let (Some(start), Some(goal)) = (self.start_point, self.goal_point) {
                    for &point in &self.path_result.path {
                        if point != start && point != goal {
                            self.grid.set_cell(point, crate::grid::CellType::Path);
                        }
                    }
                }
                return false; // Animation complete
            }

            return true; // Animation continues
        }

        false // No update needed yet
    }

    fn reconstruct_path_from_step(&self, step: &PathfindingStep) -> Vec<Point> {
        let mut path = Vec::new();
        if let Some(mut current) = step.came_from.keys().next().copied() {
            path.push(current);
            while let Some(&next) = step.came_from.get(&current) {
                path.push(next);
                current = next;
            }
            path.reverse();
        }
        path
    }

    fn clear_animation_visualization(&mut self) {
        // Clear only animation-related cells, keep start, goal, and obstacles
        for x in 0..self.grid.width() {
            for y in 0..self.grid.height() {
                let point = Point::new(x, y);
                if let Some(cell_type) = self.grid.get_cell(&point) {
                    if cell_type == crate::grid::CellType::Explored || 
                       cell_type == crate::grid::CellType::Path {
                        if point != self.start_point.unwrap_or(Point::new(-1, -1)) && 
                           point != self.goal_point.unwrap_or(Point::new(-1, -1)) {
                            self.grid.set_cell(point, crate::grid::CellType::Empty);
                        }
                    }
                }
            }
        }
    }

    pub fn clear_path(&mut self) {
        self.grid.clear_path();
        self.path_result = PathfindingResult::new();
        self.reset_animation();
    }

    pub fn randomize_points(&mut self) {
        if let Some(point) = self.grid.find_random_traversable_point() {
            self.set_start_point(point);
        }
        if let Some(point) = self.grid.find_random_traversable_point() {
            self.set_goal_point(point);
        }
    }

    pub fn toggle_animation(&mut self) {
        self.use_animation = !self.use_animation;
    }

    pub fn pause_animation(&mut self) {
        self.animation.is_animating = false;
    }

    pub fn resume_animation(&mut self) {
        if self.animation.total_steps > 0 {
            self.animation.is_animating = true;
        }
    }

    pub fn step_animation_forward(&mut self) {
        if self.animation.current_step < self.animation.total_steps {
            self.animation.current_step += 1;
            self.update_animation();
        }
    }

    pub fn step_animation_backward(&mut self) {
        if self.animation.current_step > 0 {
            self.animation.current_step -= 1;
            self.update_animation();
        }
    }
}