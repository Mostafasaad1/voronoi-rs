use crate::point::Point;
use crate::voronoi::VoronoiDecomposition;
use crate::grid::Grid;
use std::collections::{HashMap, HashSet, BinaryHeap, VecDeque};
use std::cmp::Ordering;

#[derive(Clone, Debug)]
pub struct PathfindingResult {
    pub path: Vec<Point>,
    pub explored: HashSet<Point>,
    pub steps: Vec<PathfindingStep>, // New: store individual steps for animation
    pub success: bool,
    pub cost: f32,
}

impl PathfindingResult {
    pub fn new() -> Self {
        Self {
            path: Vec::new(),
            explored: HashSet::new(),
            steps: Vec::new(),
            success: false,
            cost: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PathfindingStep {
    pub current: Point,
    pub open_set: Vec<Point>,
    pub closed_set: HashSet<Point>,
    pub came_from: HashMap<Point, Point>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PathfindingAlgorithm {
    AStar,
    Dijkstra,
    VoronoiAStar,
    VoronoiDijkstra,
}

#[derive(Clone, Debug)]
pub struct Pathfinder {
    pub algorithm: PathfindingAlgorithm,
    pub allow_diagonal: bool,
    pub animation_speed: f32, // New: controls animation speed
}

impl Default for Pathfinder {
    fn default() -> Self {
        Self {
            algorithm: PathfindingAlgorithm::AStar,
            allow_diagonal: true,
            animation_speed: 1.0,
        }
    }
}

impl Pathfinder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn find_path(
        &self,
        grid: &Grid,
        start: Point,
        goal: Point,
        decomposition: Option<&VoronoiDecomposition>,
    ) -> PathfindingResult {
        match self.algorithm {
            PathfindingAlgorithm::AStar => self.a_star(grid, start, goal),
            PathfindingAlgorithm::Dijkstra => self.dijkstra(grid, start, goal),
            PathfindingAlgorithm::VoronoiAStar => {
                if let Some(decomp) = decomposition {
                    self.voronoi_a_star(grid, start, goal, decomp)
                } else {
                    self.a_star(grid, start, goal)
                }
            }
            PathfindingAlgorithm::VoronoiDijkstra => {
                if let Some(decomp) = decomposition {
                    self.voronoi_dijkstra(grid, start, goal, decomp)
                } else {
                    self.dijkstra(grid, start, goal)
                }
            }
        }
    }

    fn a_star(&self, grid: &Grid, start: Point, goal: Point) -> PathfindingResult {
        let mut result = PathfindingResult::new();
        let mut open_set = BinaryHeap::new();
        let mut open_set_points = HashSet::new();
        let mut came_from = HashMap::new();
        let mut g_score = HashMap::new();
        let mut f_score = HashMap::new();

        g_score.insert(start, 0.0);
        f_score.insert(start, start.distance(&goal));

        open_set.push(State {
            cost: f_score[&start],
            position: start,
        });
        open_set_points.insert(start);

        while let Some(State { cost: _, position }) = open_set.pop() {
            open_set_points.remove(&position);
            result.explored.insert(position);

            // Record step for animation
            result.steps.push(PathfindingStep {
                current: position,
                open_set: open_set_points.iter().cloned().collect(),
                closed_set: result.explored.clone(),
                came_from: came_from.clone(),
            });

            if position == goal {
                result.success = true;
                result.path = self.reconstruct_path(came_from, position);
                result.cost = g_score[&goal];
                return result;
            }

            for neighbor in grid.get_traversable_neighbors(&position, self.allow_diagonal) {
                let tentative_g_score = g_score[&position] + position.distance(&neighbor);

                if tentative_g_score < *g_score.get(&neighbor).unwrap_or(&f32::INFINITY) {
                    came_from.insert(neighbor, position);
                    g_score.insert(neighbor, tentative_g_score);
                    f_score.insert(neighbor, tentative_g_score + neighbor.distance(&goal));

                    if !open_set_points.contains(&neighbor) {
                        open_set.push(State {
                            cost: f_score[&neighbor],
                            position: neighbor,
                        });
                        open_set_points.insert(neighbor);
                    }
                }
            }
        }

        result
    }

    fn dijkstra(&self, grid: &Grid, start: Point, goal: Point) -> PathfindingResult {
        let mut result = PathfindingResult::new();
        let mut distances = HashMap::new();
        let mut previous = HashMap::new();
        let mut to_visit = BinaryHeap::new();
        let mut visited_set = HashSet::new();

        distances.insert(start, 0.0);
        to_visit.push(State {
            cost: 0.0,
            position: start,
        });

        while let Some(State { cost, position }) = to_visit.pop() {
            if visited_set.contains(&position) {
                continue;
            }

            visited_set.insert(position);
            result.explored.insert(position);

            // Record step for animation
            result.steps.push(PathfindingStep {
                current: position,
                open_set: to_visit.iter().map(|s| s.position).collect(),
                closed_set: visited_set.clone(),
                came_from: previous.clone(),
            });

            if position == goal {
                result.success = true;
                result.path = self.reconstruct_path(previous, position);
                result.cost = cost;
                return result;
            }

            for neighbor in grid.get_traversable_neighbors(&position, self.allow_diagonal) {
                if visited_set.contains(&neighbor) {
                    continue;
                }

                let next_cost = cost + position.distance(&neighbor);
                
                if next_cost < *distances.get(&neighbor).unwrap_or(&f32::INFINITY) {
                    distances.insert(neighbor, next_cost);
                    previous.insert(neighbor, position);
                    to_visit.push(State {
                        cost: next_cost,
                        position: neighbor,
                    });
                }
            }
        }

        result
    }

    fn voronoi_a_star(
        &self,
        grid: &Grid,
        start: Point,
        goal: Point,
        decomposition: &VoronoiDecomposition,
    ) -> PathfindingResult {
        let start_site = decomposition
            .get_region_for_point(&start)
            .unwrap_or(start);
        let goal_site = decomposition.get_region_for_point(&goal).unwrap_or(goal);

        if start_site == goal_site {
            return self.a_star(grid, start, goal);
        }

        let graph_path = self.a_star_on_voronoi(decomposition, start_site, goal_site);
        
        if graph_path.is_empty() {
            return PathfindingResult::new();
        }

        let mut full_path = Vec::new();
        let mut result = PathfindingResult::new();
        
        let start_to_first = self.a_star(grid, start, graph_path[0]);
        full_path.extend(&start_to_first.path);
        result.explored.extend(start_to_first.explored);
        result.steps.extend(start_to_first.steps);

        for window in graph_path.windows(2) {
            let segment = self.a_star(grid, window[0], window[1]);
            if !segment.path.is_empty() {
                full_path.extend(&segment.path[1..]);
            }
            result.explored.extend(segment.explored);
            result.steps.extend(segment.steps);
        }

        if let Some(&last_site) = graph_path.last() {
            let last_to_goal = self.a_star(grid, last_site, goal);
            if !last_to_goal.path.is_empty() {
                full_path.extend(&last_to_goal.path[1..]);
            }
            result.explored.extend(last_to_goal.explored);
            result.steps.extend(last_to_goal.steps);
        }

        result.path = full_path;
        result.success = true;
        result.cost = self.calculate_path_cost(&result.path);
        result
    }

    fn voronoi_dijkstra(
        &self,
        grid: &Grid,
        start: Point,
        goal: Point,
        decomposition: &VoronoiDecomposition,
    ) -> PathfindingResult {
        let start_site = decomposition
            .get_region_for_point(&start)
            .unwrap_or(start);
        let goal_site = decomposition.get_region_for_point(&goal).unwrap_or(goal);

        if start_site == goal_site {
            return self.dijkstra(grid, start, goal);
        }

        let graph_path = self.dijkstra_on_voronoi(decomposition, start_site, goal_site);
        
        if graph_path.is_empty() {
            return PathfindingResult::new();
        }

        let mut full_path = Vec::new();
        let mut result = PathfindingResult::new();

        let start_to_first = self.dijkstra(grid, start, graph_path[0]);
        full_path.extend(&start_to_first.path);
        result.explored.extend(start_to_first.explored);
        result.steps.extend(start_to_first.steps);

        for window in graph_path.windows(2) {
            let segment = self.dijkstra(grid, window[0], window[1]);
            if !segment.path.is_empty() {
                full_path.extend(&segment.path[1..]);
            }
            result.explored.extend(segment.explored);
            result.steps.extend(segment.steps);
        }

        if let Some(&last_site) = graph_path.last() {
            let last_to_goal = self.dijkstra(grid, last_site, goal);
            if !last_to_goal.path.is_empty() {
                full_path.extend(&last_to_goal.path[1..]);
            }
            result.explored.extend(last_to_goal.explored);
            result.steps.extend(last_to_goal.steps);
        }

        result.path = full_path;
        result.success = true;
        result.cost = self.calculate_path_cost(&result.path);
        result
    }

    fn a_star_on_voronoi(
        &self,
        decomposition: &VoronoiDecomposition,
        start: Point,
        goal: Point,
    ) -> Vec<Point> {
        let mut open_set = BinaryHeap::new();
        let mut came_from = HashMap::new();
        let mut g_score = HashMap::new();
        let mut f_score = HashMap::new();

        g_score.insert(start, 0.0);
        f_score.insert(start, start.distance(&goal));

        open_set.push(State {
            cost: f_score[&start],
            position: start,
        });

        while let Some(State { cost: _, position }) = open_set.pop() {
            if position == goal {
                return self.reconstruct_path(came_from, position);
            }

            for &neighbor in &decomposition.get_adjacent_sites(position) {
                let tentative_g_score = g_score[&position] + position.distance(&neighbor);

                if tentative_g_score < *g_score.get(&neighbor).unwrap_or(&f32::INFINITY) {
                    came_from.insert(neighbor, position);
                    g_score.insert(neighbor, tentative_g_score);
                    f_score.insert(neighbor, tentative_g_score + neighbor.distance(&goal));

                    open_set.push(State {
                        cost: f_score[&neighbor],
                        position: neighbor,
                    });
                }
            }
        }

        Vec::new()
    }

    fn dijkstra_on_voronoi(
        &self,
        decomposition: &VoronoiDecomposition,
        start: Point,
        goal: Point,
    ) -> Vec<Point> {
        let mut distances = HashMap::new();
        let mut previous = HashMap::new();
        let mut to_visit = BinaryHeap::new();

        distances.insert(start, 0.0);
        to_visit.push(State {
            cost: 0.0,
            position: start,
        });

        while let Some(State { cost, position }) = to_visit.pop() {
            if position == goal {
                return self.reconstruct_path(previous, position);
            }

            if cost > *distances.get(&position).unwrap_or(&f32::INFINITY) {
                continue;
            }

            for &neighbor in &decomposition.get_adjacent_sites(position) {
                let next_cost = cost + position.distance(&neighbor);
                
                if next_cost < *distances.get(&neighbor).unwrap_or(&f32::INFINITY) {
                    distances.insert(neighbor, next_cost);
                    previous.insert(neighbor, position);
                    to_visit.push(State {
                        cost: next_cost,
                        position: neighbor,
                    });
                }
            }
        }

        Vec::new()
    }

    fn reconstruct_path(&self, came_from: HashMap<Point, Point>, mut current: Point) -> Vec<Point> {
        let mut path = vec![current];
        while let Some(&next) = came_from.get(&current) {
            path.push(next);
            current = next;
        }
        path.reverse();
        path
    }

    fn calculate_path_cost(&self, path: &[Point]) -> f32 {
        path.windows(2)
            .map(|window| window[0].distance(&window[1]))
            .sum()
    }
}

#[derive(Copy, Clone, PartialEq)]
struct State {
    cost: f32,
    position: Point,
}

impl Eq for State {}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
    }
}