use rand::Rng;
use crate::point::Point;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DistanceMetric {
    Euclidean,
    Manhattan,
    Chebyshev,
    Minkowski(f32),
}

impl DistanceMetric {
    pub fn distance(&self, a: &Point, b: &Point) -> f32 {
        match self {
            Self::Euclidean => a.distance(b),
            Self::Manhattan => (a.x - b.x).abs() + (a.y - b.y).abs(),
            Self::Chebyshev => (a.x - b.x).abs().max((a.y - b.y).abs()),
            Self::Minkowski(p) => {
                let dx = (a.x - b.x).abs().powf(*p);
                let dy = (a.y - b.y).abs().powf(*p);
                (dx + dy).powf(1.0 / p)
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct VoronoiNoise {
    pub points: Vec<Point>,  // Made public
    pub metric: DistanceMetric,  // Made public
    pub jitter: f32,  // Made public
}

impl VoronoiNoise {
    pub fn new(num_points: usize, metric: DistanceMetric, jitter: f32) -> Self {
        let mut rng = rand::thread_rng();
        let points = (0..num_points)
            .map(|_| Point::new(
                rng.gen_range(0.0..1.0),
                rng.gen_range(0.0..1.0),
            ))
            .collect();

        Self {
            points,
            metric,
            jitter,
        }
    }

    pub fn sample(&self, x: f32, y: f32) -> f32 {
        let sample_point = Point::new(x, y);
        let mut min_distance = f32::INFINITY;

        for point in &self.points {
            let distance = self.metric.distance(&sample_point, point);
            if distance < min_distance {
                min_distance = distance;
            }
        }

        min_distance
    }

    pub fn sample_with_jitter(&self, x: f32, y: f32) -> f32 {
        let mut rng = rand::thread_rng();
        let jittered_x = x + rng.gen_range(-self.jitter..self.jitter);
        let jittered_y = y + rng.gen_range(-self.jitter..self.jitter);
        self.sample(jittered_x, jittered_y)
    }

    pub fn sample_f1_f2(&self, x: f32, y: f32) -> (f32, f32) {
        let sample_point = Point::new(x, y);
        let mut distances: Vec<f32> = self.points
            .iter()
            .map(|p| self.metric.distance(&sample_point, p))
            .collect();

        distances.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let f1 = distances[0]; // Distance to closest point
        let f2 = if distances.len() > 1 { distances[1] } else { f1 }; // Distance to second closest
        
        (f1, f2)
    }

    pub fn worley_noise(&self, x: f32, y: f32) -> f32 {
        let (f1, f2) = self.sample_f1_f2(x, y);
        f2 - f1 // Cell boundaries
    }

    pub fn set_jitter(&mut self, jitter: f32) {
        self.jitter = jitter.clamp(0.0, 0.1);
    }

    pub fn regenerate_points(&mut self, num_points: usize) {
        let mut rng = rand::thread_rng();
        self.points = (0..num_points)
            .map(|_| Point::new(
                rng.gen_range(0.0..1.0),
                rng.gen_range(0.0..1.0),
            ))
            .collect();
    }
}