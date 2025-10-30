use egui::{Color32, Pos2, Stroke, Painter};
use crate::point::Point;
use crate::spatial_hash::SpatialHash;

pub struct NNSearch {
    sites: Vec<Point>,
    spatial_hash: SpatialHash,
}

impl NNSearch {
    pub fn new(sites: &[Point]) -> Self {
        // Use a grid size that gives roughly sqrt(n) buckets
        let grid_size = (1.0 / (sites.len() as f32).sqrt()).max(0.05).min(0.2);
        let spatial_hash = SpatialHash::new(sites, grid_size);
        
        Self {
            sites: sites.to_vec(),
            spatial_hash,
        }
    }

    pub fn brute_force_nearest(&self, query: &Point) -> usize {
        let mut nearest = 0;
        let mut min_dist = f32::MAX;

        for (i, site) in self.sites.iter().enumerate() {
            let dist = query.distance_squared(site);
            if dist < min_dist {
                min_dist = dist;
                nearest = i;
            }
        }

        nearest
    }

    pub fn spatial_hash_nearest(&self, query: &Point) -> usize {
        let nearby_indices = self.spatial_hash.get_nearby_points(query);
        
        if nearby_indices.is_empty() {
            return self.brute_force_nearest(query);
        }

        let mut nearest = nearby_indices[0];
        let mut min_dist = query.distance_squared(&self.sites[nearest]);

        for &idx in &nearby_indices[1..] {
            let dist = query.distance_squared(&self.sites[idx]);
            if dist < min_dist {
                min_dist = dist;
                nearest = idx;
            }
        }

        nearest
    }

    pub fn draw_grid(&self, painter: &Painter, to_screen: &dyn Fn(&Point) -> Pos2) {
        let grid_size = self.spatial_hash.grid_size;
        
        // Draw grid lines
        let mut x = 0.0;
        while x <= 1.0 {
            let start = to_screen(&Point::new(x, 0.0));
            let end = to_screen(&Point::new(x, 1.0));
            painter.line_segment([start, end], Stroke::new(1.0, Color32::from_rgba_unmultiplied(100, 100, 255, 50)));
            x += grid_size;
        }
        
        let mut y = 0.0;
        while y <= 1.0 {
            let start = to_screen(&Point::new(0.0, y));
            let end = to_screen(&Point::new(1.0, y));
            painter.line_segment([start, end], Stroke::new(1.0, Color32::from_rgba_unmultiplied(100, 100, 255, 50)));
            y += grid_size;
        }
    }
}