use egui::{Color32, Pos2, Stroke, Painter};
use crate::point::Point;

pub struct VoronoiDiagram {
    cells: Vec<VoronoiCell>,
}

struct VoronoiCell {
    site: Point,
    polygon: Vec<Point>,
}

impl VoronoiDiagram {
    pub fn new(sites: Vec<Point>) -> Self {
        // For simplicity, using a grid-based approximation
        // In a real implementation, you'd use Fortune's algorithm
        let cells = Self::compute_grid_voronoi(&sites, 50);
        Self { cells }
    }

    fn compute_grid_voronoi(sites: &[Point], resolution: usize) -> Vec<VoronoiCell> {
        let mut cells = Vec::new();
        
        for site in sites {
            let mut polygon = Vec::new();
            
            // Simple grid-based Voronoi approximation
            for i in 0..=resolution {
                let x = i as f32 / resolution as f32;
                for j in 0..=resolution {
                    let y = j as f32 / resolution as f32;
                    let point = Point::new(x, y);
                    
                    // Find closest site to this grid point
                    let mut closest_site = 0;
                    let mut min_dist = f32::MAX;
                    
                    for (k, other_site) in sites.iter().enumerate() {
                        let dist = point.distance_squared(other_site);
                        if dist < min_dist {
                            min_dist = dist;
                            closest_site = k;
                        }
                    }
                    
                    if closest_site == sites.iter().position(|s| s.x == site.x && s.y == site.y).unwrap() {
                        polygon.push(point);
                    }
                }
            }
            
            cells.push(VoronoiCell {
                site: *site,
                polygon,
            });
        }
        
        cells
    }

    pub fn find_nearest_site(&self, query: &Point) -> usize {
        // Use Voronoi property: query point belongs to cell of nearest site
        let mut nearest = 0;
        let mut min_dist = f32::MAX;

        for (i, cell) in self.cells.iter().enumerate() {
            // Check if query point is in this cell's polygon (approximate)
            if !cell.polygon.is_empty() && self.point_in_polygon(query, &cell.polygon) {
                return i;
            }
            
            // Fallback to distance check
            let dist = query.distance_squared(&cell.site);
            if dist < min_dist {
                min_dist = dist;
                nearest = i;
            }
        }

        nearest
    }

    fn point_in_polygon(&self, point: &Point, polygon: &[Point]) -> bool {
        // Safety check for empty polygons
        if polygon.len() < 3 {
            return false;
        }

        // Ray casting algorithm
        let mut inside = false;
        let mut j = polygon.len() - 1;

        for i in 0..polygon.len() {
            let xi = polygon[i].x;
            let yi = polygon[i].y;
            let xj = polygon[j].x;
            let yj = polygon[j].y;
            
            let intersect = ((yi > point.y) != (yj > point.y)) 
                && (point.x < (xj - xi) * (point.y - yi) / (yj - yi) + xi);
            
            if intersect {
                inside = !inside;
            }
            j = i;
        }

        inside
    }

    pub fn draw(&self, painter: &Painter, to_screen: &dyn Fn(&Point) -> Pos2) {
        for cell in &self.cells {
            if cell.polygon.len() >= 3 {
                let points: Vec<Pos2> = cell.polygon.iter().map(to_screen).collect();
                
                // Draw filled polygon using path API
                let mut path = Vec::new();
                for point in &points {
                    path.push(*point);
                }
                
                // Close the path
                if let Some(&first) = points.first() {
                    path.push(first);
                }
                
                painter.add(egui::Shape::closed_line(
                    path,
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 150, 150, 100)),
                ));
            }
        }
    }
}