use crate::point::Point;
use crate::grid::Grid;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct VoronoiDecomposition {
    pub sites: Vec<Point>,
    pub regions: HashMap<Point, HashSet<Point>>, // Site -> Points in region
    pub edges: HashSet<(Point, Point)>, // Connections between adjacent regions
    pub grid: Grid,
}

impl VoronoiDecomposition {
    pub fn new(grid: Grid, num_sites: usize) -> Self {
        let mut decomposition = Self {
            sites: Vec::new(),
            regions: HashMap::new(),
            edges: HashSet::new(),
            grid,
        };
        
        decomposition.generate_sites(num_sites);
        decomposition.compute_regions();
        decomposition.compute_edges();
        
        decomposition
    }

    fn generate_sites(&mut self, num_sites: usize) {
        self.sites.clear();
        
        for _ in 0..num_sites {
            if let Some(point) = self.grid.find_random_traversable_point() {
                self.sites.push(point);
            }
        }
    }

    fn compute_regions(&mut self) {
        self.regions.clear();

        // Initialize regions
        for &site in &self.sites {
            self.regions.insert(site, HashSet::new());
        }

        // Assign each traversable point to the closest site
        for x in 0..self.grid.width() {
            for y in 0..self.grid.height() {
                let point = Point::new(x, y);
                if self.grid.is_traversable(&point) {
                    if let Some(closest_site) = self.find_closest_site(&point) {
                        self.regions.entry(closest_site).and_modify(|region| {
                            region.insert(point);
                        });
                    }
                }
            }
        }
    }

    fn find_closest_site(&self, point: &Point) -> Option<Point> {
        self.sites
            .iter()
            .filter(|site| self.grid.is_traversable(site))
            .min_by_key(|site| point.distance_squared(site))
            .copied()
    }

    fn compute_edges(&mut self) {
        self.edges.clear();

        // For each pair of sites, check if their regions are adjacent
        for i in 0..self.sites.len() {
            for j in i + 1..self.sites.len() {
                let site_a = self.sites[i];
                let site_b = self.sites[j];

                if self.are_regions_adjacent(site_a, site_b) {
                    self.edges.insert((site_a, site_b));
                }
            }
        }
    }

    fn are_regions_adjacent(&self, site_a: Point, site_b: Point) -> bool {
        if let Some(region_a) = self.regions.get(&site_a) {
            if let Some(region_b) = self.regions.get(&site_b) {
                for &point in region_a {
                    for neighbor in point.neighbors() {
                        if region_b.contains(&neighbor) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    pub fn get_region_for_point(&self, point: &Point) -> Option<Point> {
        self.sites
            .iter()
            .find(|site| {
                self.regions
                    .get(site)
                    .map_or(false, |region| region.contains(point))
            })
            .copied()
    }

    pub fn regenerate_sites(&mut self, num_sites: usize) {
        self.generate_sites(num_sites);
        self.compute_regions();
        self.compute_edges();
    }

    pub fn get_adjacent_sites(&self, site: Point) -> Vec<Point> {
        self.edges
            .iter()
            .filter_map(|&(a, b)| {
                if a == site {
                    Some(b)
                } else if b == site {
                    Some(a)
                } else {
                    None
                }
            })
            .collect()
    }
}