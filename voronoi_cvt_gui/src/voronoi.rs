use std::collections::HashMap;
use crate::point::Point;

pub struct VoronoiCalculator {
    region_cache: HashMap<usize, Vec<Point>>,
    needs_cache_update: bool,
}

impl Default for VoronoiCalculator {
    fn default() -> Self {
        Self {
            region_cache: HashMap::new(),
            needs_cache_update: true,
        }
    }
}

impl VoronoiCalculator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn compute_regions(
        &mut self,
        points: &[Point],
        sites: &[Point],
    ) -> HashMap<usize, Vec<Point>> {
        if self.needs_cache_update {
            self.region_cache.clear();
            
            let chunk_size = 100;
            for chunk in points.chunks(chunk_size) {
                for point in chunk {
                    let mut closest_site = 0;
                    let mut min_distance = f32::INFINITY;
                    
                    for (i, site) in sites.iter().enumerate() {
                        let distance = point.distance_squared(site);
                        if distance < min_distance {
                            min_distance = distance;
                            closest_site = i;
                        }
                    }
                    
                    self.region_cache
                        .entry(closest_site)
                        .or_insert_with(Vec::new)
                        .push(*point);
                }
            }
            self.needs_cache_update = false;
        }
        
        self.region_cache.clone()
    }

    pub fn compute_centroids(regions: &HashMap<usize, Vec<Point>>, sites: &[Point]) -> Vec<Point> {
        sites.iter().enumerate().map(|(i, &site)| {
            if let Some(region_points) = regions.get(&i) {
                if !region_points.is_empty() {
                    let sum = region_points.iter().fold(Point::new(0.0, 0.0), |acc, p| acc + *p);
                    sum / region_points.len() as f32
                } else {
                    site
                }
            } else {
                site
            }
        }).collect()
    }

    pub fn mark_cache_dirty(&mut self) {
        self.needs_cache_update = true;
    }

    pub fn is_cache_dirty(&self) -> bool {
        self.needs_cache_update
    }
}

pub fn compute_convex_hull(points: &[egui::Pos2]) -> Vec<egui::Pos2> {
    if points.len() < 3 {
        return points.to_vec();
    }

    let mut points: Vec<egui::Pos2> = points.to_vec();
    points.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap().then(a.y.partial_cmp(&b.y).unwrap()));

    let mut hull = Vec::new();

    // Build lower hull
    for point in &points {
        while hull.len() >= 2 {
            let a = hull[hull.len() - 2];
            let b = hull[hull.len() - 1];
            if cross(&a, &b, point) <= 0.0 { break; }
            hull.pop();
        }
        hull.push(*point);
    }

    // Build upper hull
    let t = hull.len() + 1;
    for point in points.iter().rev().skip(1) {
        while hull.len() >= t {
            let a = hull[hull.len() - 2];
            let b = hull[hull.len() - 1];
            if cross(&a, &b, point) <= 0.0 { break; }
            hull.pop();
        }
        hull.push(*point);
    }

    hull.pop();
    hull
}

fn cross(a: &egui::Pos2, b: &egui::Pos2, c: &egui::Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}