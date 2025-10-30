use rand::Rng;
use std::ops;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn random(bounds: &Bounds) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            x: rng.gen_range(bounds.min_x..bounds.max_x),
            y: rng.gen_range(bounds.min_y..bounds.max_y),
        }
    }

    pub fn distance_squared(&self, other: &Point) -> f32 {
        (self.x - other.x).powi(2) + (self.y - other.y).powi(2)
    }

    pub fn lerp(&self, other: &Point, t: f32) -> Point {
        Point::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }

    pub fn transform_to_rect(&self, rect: &egui::Rect) -> egui::Pos2 {
        egui::pos2(
            rect.left() + self.x * rect.width(),
            rect.top() + self.y * rect.height(),
        )
    }

    pub fn from_screen_pos(screen_pos: egui::Pos2, rect: &egui::Rect) -> Self {
        Self {
            x: (screen_pos.x - rect.left()) / rect.width(),
            y: (screen_pos.y - rect.top()) / rect.height(),
        }
    }
}

impl ops::Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl ops::Div<f32> for Point {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Bounds {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 1.0,
            max_y: 1.0,
        }
    }
}

impl Bounds {
    pub fn new(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Self {
        Self {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    pub fn contains(&self, point: &Point) -> bool {
        point.x >= self.min_x && point.x <= self.max_x &&
        point.y >= self.min_y && point.y <= self.max_y
    }
}