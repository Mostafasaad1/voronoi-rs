use std::collections::HashMap;
use crate::point::Point;

#[derive(Clone, Debug)]
pub struct VoronoiDiagram {
    pub sites: Vec<Point>,
    pub regions: HashMap<usize, Vec<Point>>,
}

impl VoronoiDiagram {
    pub fn new(sites: Vec<Point>) -> Self {
        Self {
            sites,
            regions: HashMap::new(),
        }
    }

    pub fn compute_regions(&mut self, width: u32, height: u32) {
        self.regions.clear();

        // Initialize regions
        for i in 0..self.sites.len() {
            self.regions.insert(i, Vec::new());
        }

        // For each pixel, find the closest site
        for y in 0..height {
            for x in 0..width {
                let point = Point::new(x as f32, y as f32);
                let closest_site = self.find_closest_site(&point);
                
                if let Some(site_index) = closest_site {
                    self.regions.entry(site_index).and_modify(|region| {
                        region.push(point);
                    });
                }
            }
        }
    }

    fn find_closest_site(&self, point: &Point) -> Option<usize> {
        self.sites
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                point.distance_squared(a)
                    .partial_cmp(&point.distance_squared(b))
                    .unwrap()
            })
            .map(|(index, _)| index)
    }

    pub fn compute_centroids(&self, density: &[f32], width: u32) -> Vec<Point> {
        self.sites
            .iter()
            .enumerate()
            .map(|(i, _)| self.compute_centroid_for_region(i, density, width))
            .collect()
    }

    fn compute_centroid_for_region(&self, site_index: usize, density: &[f32], width: u32) -> Point {
        if let Some(region_points) = self.regions.get(&site_index) {
            if region_points.is_empty() {
                return self.sites[site_index];
            }

            let mut weighted_sum = Point::new(0.0, 0.0);
            let mut total_weight = 0.0;

            for point in region_points {
                let x = point.x as u32;
                let y = point.y as u32;
                let density_index = (y * width + x) as usize;
                let weight = if density_index < density.len() {
                    density[density_index]
                } else {
                    0.0
                };

                weighted_sum.x += point.x * weight;
                weighted_sum.y += point.y * weight;
                total_weight += weight;
            }

            if total_weight > 0.0 {
                Point::new(weighted_sum.x / total_weight, weighted_sum.y / total_weight)
            } else {
                self.sites[site_index]
            }
        } else {
            self.sites[site_index]
        }
    }

    pub fn relax_sites(&mut self, density: &[f32], width: u32, height: u32) {
        self.compute_regions(width, height);
        let centroids = self.compute_centroids(density, width);
        
        // Move sites toward centroids
        for (i, site) in self.sites.iter_mut().enumerate() {
            let centroid = centroids[i];
            *site = site.lerp(&centroid, 0.5);
            
            // Keep within bounds
            site.x = site.x.clamp(0.0, width as f32 - 1.0);
            site.y = site.y.clamp(0.0, height as f32 - 1.0);
        }
    }

    // FAST VERSIONS
    pub fn compute_regions_fast(&mut self, width: u32, height: u32) {
        self.regions.clear();

        // Initialize regions
        for i in 0..self.sites.len() {
            self.regions.insert(i, Vec::new());
        }

        // Use a grid-based acceleration structure
        let grid_size = 20; // Adjust based on performance needs
        let cell_width = (width / grid_size).max(1);
        let cell_height = (height / grid_size).max(1);
        
        let mut grid: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); grid_size as usize]; grid_size as usize];
        
        // Assign sites to grid cells
        for (i, site) in self.sites.iter().enumerate() {
            let grid_x = (site.x / cell_width as f32) as usize;
            let grid_y = (site.y / cell_height as f32) as usize;
            if grid_x < grid_size as usize && grid_y < grid_size as usize {
                grid[grid_y][grid_x].push(i);
            }
        }

        // For each pixel, find the closest site using grid acceleration
        for y in 0..height {
            for x in 0..width {
                let point = Point::new(x as f32, y as f32);
                
                let grid_x = (x / cell_width) as usize;
                let grid_y = (y / cell_height) as usize;
                
                let mut closest_site = None;
                let mut min_distance_sq = f32::INFINITY;
                
                // Check the cell and neighboring cells
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let check_x = grid_x as i32 + dx;
                        let check_y = grid_y as i32 + dy;
                        
                        if check_x >= 0 && check_x < grid_size as i32 && 
                           check_y >= 0 && check_y < grid_size as i32 {
                            
                            for &site_index in &grid[check_y as usize][check_x as usize] {
                                let site = &self.sites[site_index];
                                let distance_sq = point.distance_squared(site);
                                
                                if distance_sq < min_distance_sq {
                                    min_distance_sq = distance_sq;
                                    closest_site = Some(site_index);
                                }
                            }
                        }
                    }
                }
                
                if let Some(site_index) = closest_site {
                    self.regions.get_mut(&site_index).unwrap().push(point);
                }
            }
        }
    }

    pub fn compute_centroids_fast(&self, density: &[f32], width: u32) -> Vec<Point> {
        self.sites
            .iter()
            .enumerate()
            .map(|(i, _)| self.compute_centroid_for_region_fast(i, density, width))
            .collect()
    }

    fn compute_centroid_for_region_fast(&self, site_index: usize, density: &[f32], width: u32) -> Point {
        if let Some(region_points) = self.regions.get(&site_index) {
            if region_points.is_empty() {
                return self.sites[site_index];
            }

            let mut weighted_sum = Point::new(0.0, 0.0);
            let mut total_weight = 0.0;

            // Process points in chunks for better cache performance
            let chunk_size = 1000;
            for chunk in region_points.chunks(chunk_size) {
                for point in chunk {
                    let x = point.x as u32;
                    let y = point.y as u32;
                    let density_index = (y * width + x) as usize;
                    let weight = if density_index < density.len() {
                        density[density_index]
                    } else {
                        0.0
                    };

                    weighted_sum.x += point.x * weight;
                    weighted_sum.y += point.y * weight;
                    total_weight += weight;
                }
            }

            if total_weight > 0.0 {
                Point::new(weighted_sum.x / total_weight, weighted_sum.y / total_weight)
            } else {
                self.sites[site_index]
            }
        } else {
            self.sites[site_index]
        }
    }

    pub fn relax_sites_fast(&mut self, density: &[f32], width: u32, height: u32) {
        self.compute_regions_fast(width, height);
        let centroids = self.compute_centroids_fast(density, width);
        
        // Move sites toward centroids with adaptive step size
        for (i, site) in self.sites.iter_mut().enumerate() {
            let centroid = centroids[i];
            let distance = site.distance(&centroid);
            
            // Adaptive step size - larger steps when far away
            let step_size = if distance > 10.0 { 0.8 } else { 0.5 };
            *site = site.lerp(&centroid, step_size);
            
            // Keep within bounds
            site.x = site.x.clamp(0.0, width as f32 - 1.0);
            site.y = site.y.clamp(0.0, height as f32 - 1.0);
        }
    }
}