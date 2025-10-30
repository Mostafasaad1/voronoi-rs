use crate::point::Point;
use std::collections::HashMap;

pub struct SpatialHash {
    pub grid_size: f32,  // Made public
    buckets: HashMap<(i32, i32), Vec<usize>>,
}

impl SpatialHash {
    pub fn new(sites: &[Point], grid_size: f32) -> Self {
        let mut buckets = HashMap::new();
        
        for (i, site) in sites.iter().enumerate() {
            let key = Self::get_key(site, grid_size);  // Changed to static method
            buckets.entry(key).or_insert_with(Vec::new).push(i);
        }
        
        Self { grid_size, buckets }
    }

    fn get_key(point: &Point, grid_size: f32) -> (i32, i32) {  // Added grid_size parameter
        (
            (point.x / grid_size).floor() as i32,
            (point.y / grid_size).floor() as i32,
        )
    }

    pub fn get_nearby_points(&self, point: &Point) -> Vec<usize> {
        let key = Self::get_key(point, self.grid_size);
        let mut result = Vec::new();
        
        // Check 3x3 grid around the point
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(indices) = self.buckets.get(&(key.0 + dx, key.1 + dy)) {
                    result.extend(indices);
                }
            }
        }
        
        result
    }
}