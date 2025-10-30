use crate::point::{Point, Color};
use rand::Rng;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CellType {
    Empty,
    Obstacle,
    Start,
    Goal,
    Path,
    Explored,
}

impl CellType {
    pub fn color(&self) -> Color {
        match self {
            CellType::Empty => Color::gray(0.9),
            CellType::Obstacle => Color::gray(0.2),
            CellType::Start => Color::new(0.0, 0.8, 0.0), // Green
            CellType::Goal => Color::new(0.8, 0.0, 0.0), // Red
            CellType::Path => Color::new(0.0, 0.0, 0.8), // Blue
            CellType::Explored => Color::new(1.0, 1.0, 0.5), // Light yellow
        }
    }
}

#[derive(Clone, Debug)]
pub struct Grid {
    width: i32,
    height: i32,
    cells: HashMap<Point, CellType>,
    obstacles: HashSet<Point>,
}

impl Grid {
    pub fn new(width: i32, height: i32) -> Self {
        let mut cells = HashMap::new();
        for x in 0..width {
            for y in 0..height {
                cells.insert(Point::new(x, y), CellType::Empty);
            }
        }

        Self {
            width,
            height,
            cells,
            obstacles: HashSet::new(),
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn get_cell(&self, point: &Point) -> Option<CellType> {
        self.cells.get(point).copied()
    }

    pub fn set_cell(&mut self, point: Point, cell_type: CellType) {
        if self.is_in_bounds(&point) {
            self.cells.insert(point, cell_type);
            match cell_type {
                CellType::Obstacle => {
                    self.obstacles.insert(point);
                }
                _ => {
                    self.obstacles.remove(&point);
                }
            }
        }
    }

    pub fn is_in_bounds(&self, point: &Point) -> bool {
        point.x >= 0 && point.x < self.width && point.y >= 0 && point.y < self.height
    }

    pub fn is_traversable(&self, point: &Point) -> bool {
        self.is_in_bounds(point) && !self.obstacles.contains(point)
    }

    pub fn clear_path(&mut self) {
        for cell in self.cells.values_mut() {
            if *cell == CellType::Path || *cell == CellType::Explored {
                *cell = CellType::Empty;
            }
        }
    }

    pub fn generate_random_obstacles(&mut self, density: f32) {
        let mut rng = rand::thread_rng();
        self.obstacles.clear();

        for x in 0..self.width {
            for y in 0..self.height {
                if rng.gen::<f32>() < density {
                    let point = Point::new(x, y);
                    self.set_cell(point, CellType::Obstacle);
                }
            }
        }
    }

    pub fn generate_maze_obstacles(&mut self) {
        self.obstacles.clear();
        let mut rng = rand::thread_rng();

        // Create border
        for x in 0..self.width {
            self.set_cell(Point::new(x, 0), CellType::Obstacle);
            self.set_cell(Point::new(x, self.height - 1), CellType::Obstacle);
        }
        for y in 0..self.height {
            self.set_cell(Point::new(0, y), CellType::Obstacle);
            self.set_cell(Point::new(self.width - 1, y), CellType::Obstacle);
        }

        // Create some internal walls
        for _ in 0..(self.width * self.height / 50) {
            let start = Point::new(
                rng.gen_range(2..self.width - 2),
                rng.gen_range(2..self.height - 2),
            );
            let length = rng.gen_range(3..10);
            let horizontal = rng.gen_bool(0.5);

            for i in 0..length {
                let point = if horizontal {
                    Point::new(start.x + i, start.y)
                } else {
                    Point::new(start.x, start.y + i)
                };
                if self.is_in_bounds(&point) {
                    self.set_cell(point, CellType::Obstacle);
                }
            }
        }
    }

    pub fn get_traversable_neighbors(&self, point: &Point, allow_diagonal: bool) -> Vec<Point> {
        let neighbors = if allow_diagonal {
            point.neighbors_diagonal()
        } else {
            point.neighbors()
        };

        neighbors
            .into_iter()
            .filter(|p| self.is_traversable(p))
            .collect()
    }

    pub fn find_random_traversable_point(&self) -> Option<Point> {
        let mut rng = rand::thread_rng();
        let mut attempts = 0;
        
        while attempts < 1000 {
            let point = Point::new(
                rng.gen_range(0..self.width),
                rng.gen_range(0..self.height),
            );
            if self.is_traversable(&point) {
                return Some(point);
            }
            attempts += 1;
        }
        None
    }
}