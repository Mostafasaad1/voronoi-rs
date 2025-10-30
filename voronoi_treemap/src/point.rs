#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn distance_squared(&self, other: &Point) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    pub fn distance(&self, other: &Point) -> f32 {
        self.distance_squared(other).sqrt()
    }

    pub fn normalize(&self) -> Point {
        let length = (self.x * self.x + self.y * self.y).sqrt();
        if length > 0.0 {
            Point::new(self.x / length, self.y / length)
        } else {
            Point::new(0.0, 0.0)
        }
    }
}