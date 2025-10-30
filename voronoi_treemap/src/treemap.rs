use crate::hierarchy::HierarchyData;
use crate::point::Point;
use std::f32::consts::PI;

pub struct TreeMap {
    pub nodes: Vec<TreeMapNode>,
    root_id: usize,
}

#[derive(Clone)]
pub struct TreeMapNode {
    pub id: usize,
    pub name: String,
    pub size: f32,
    pub depth: usize,
    pub category: String,
    pub polygon: Vec<Point>,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
}

impl TreeMap {
    pub fn new(hierarchy: HierarchyData) -> Self {
        let mut nodes = Vec::new();
        let root_id = Self::build_tree(&hierarchy, &mut nodes, 0, None);
        
        let mut treemap = Self { nodes, root_id };
        treemap.layout();
        treemap
    }

    fn build_tree(
        hierarchy: &HierarchyData,
        nodes: &mut Vec<TreeMapNode>,
        depth: usize,
        parent: Option<usize>,
    ) -> usize {
        let node_id = nodes.len();
        
        let node = TreeMapNode {
            id: node_id,
            name: hierarchy.name.clone(),
            size: hierarchy.size,
            depth,
            category: hierarchy.category.clone(),
            polygon: Vec::new(),
            parent,
            children: Vec::new(),
        };
        
        nodes.push(node);

        // Build children recursively
        for child in &hierarchy.children {
            let child_id = Self::build_tree(child, nodes, depth + 1, Some(node_id));
            nodes[node_id].children.push(child_id);
        }

        node_id
    }

    fn layout(&mut self) {
        if self.nodes.is_empty() {
            return;
        }

        // Start with root node covering entire area
        let root_polygon = self.create_rectangle(0.05, 0.05, 0.9, 0.9);
        self.nodes[self.root_id].polygon = root_polygon;
        self.layout_children(self.root_id);
    }

// Replace the layout_children function in treemap.rs
// This version ensures circles stay within parent bounds

fn layout_children(&mut self, parent_id: usize) {
    let children_ids = self.nodes[parent_id].children.clone();
    if children_ids.is_empty() {
        return;
    }

    let parent_polygon = self.nodes[parent_id].polygon.clone();
    if parent_polygon.is_empty() {
        return;
    }

    let total_size: f32 = children_ids.iter()
        .map(|&id| self.nodes[id].size)
        .sum();

    if total_size <= 0.0 {
        return;
    }

    let parent_bounds = self.polygon_bounds(&parent_polygon);
    let center = Point::new(
        (parent_bounds.0 + parent_bounds.1) / 2.0,
        (parent_bounds.2 + parent_bounds.3) / 2.0,
    );

    let mut sorted_children: Vec<(usize, f32)> = children_ids.iter()
        .map(|&id| (id, self.nodes[id].size))
        .collect();
    sorted_children.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    // Calculate safe dimensions - add more padding
    let parent_width = parent_bounds.1 - parent_bounds.0;
    let parent_height = parent_bounds.3 - parent_bounds.2;
    let parent_min_dimension = parent_width.min(parent_height);
    
    // Use more conservative sizing to prevent overflow
    let base_radius = parent_min_dimension * 0.35; // Reduced from 0.4
    let total_area: f32 = sorted_children.iter().map(|(_, size)| size).sum();
    
    let mut circles: Vec<(usize, f32)> = sorted_children.iter()
        .map(|&(id, size)| {
            let area_proportion = size / total_area;
            // More conservative minimum and maximum sizes
            let radius = (base_radius * area_proportion.sqrt())
                .max(parent_min_dimension * 0.06)  // Minimum size
                .min(parent_min_dimension * 0.25); // Maximum size (reduced from 0.3)
            (id, radius)
        })
        .collect();

    // Scale circles to fit better - more conservative fill ratio
    let total_circle_area: f32 = circles.iter().map(|(_, r)| PI * r * r).sum();
    let parent_area = parent_width * parent_height;
    let target_fill_ratio = 0.5; // Reduced from 0.6 for safer fit
    
    if total_circle_area < parent_area * target_fill_ratio {
        let scale_up = (parent_area * target_fill_ratio / total_circle_area).sqrt().min(1.5);
        for (_, radius) in &mut circles {
            *radius *= scale_up;
            *radius = radius.min(parent_min_dimension * 0.25);
        }
    }

    // Pack circles with better boundary checking
    let mut placed_circles: Vec<(Point, f32)> = Vec::new();
    let mut child_polygons: Vec<(usize, Vec<Point>)> = Vec::new();
    
    // Create a safe boundary (inset from parent edges)
    let safe_margin = parent_min_dimension * 0.05;
    let safe_bounds = (
        parent_bounds.0 + safe_margin,
        parent_bounds.1 - safe_margin,
        parent_bounds.2 + safe_margin,
        parent_bounds.3 - safe_margin,
    );
    
    for i in 0..circles.len() {
        let (child_id, radius) = circles[i];
        let position = if placed_circles.is_empty() {
            center
        } else {
            self.advanced_circle_packing(&parent_polygon, &placed_circles, radius, &center, &safe_bounds)
        };

        // Ensure circle stays within safe bounds
        let clamped_position = Point::new(
            position.x.clamp(safe_bounds.0 + radius, safe_bounds.1 - radius),
            position.y.clamp(safe_bounds.2 + radius, safe_bounds.3 - radius),
        );

        let segments = self.calculate_optimal_segments(radius, parent_min_dimension);
        let polygon = self.create_circle_polygon(&clamped_position, radius, segments);
        child_polygons.push((child_id, polygon.clone()));
        placed_circles.push((clamped_position, radius));
    }

    // Refine layout
    if placed_circles.len() > 1 {
        let refined_circles = self.refine_layout_with_bounds(&parent_polygon, placed_circles, &safe_bounds);
        
        for i in 0..child_polygons.len() {
            if i < refined_circles.len() {
                let (pos, radius) = refined_circles[i];
                let (child_id, _) = child_polygons[i];
                let segments = self.calculate_optimal_segments(radius, parent_min_dimension);
                let polygon = self.create_circle_polygon(&pos, radius, segments);
                child_polygons[i] = (child_id, polygon);
            }
        }
    }

    // Update child polygons
    for (child_id, polygon) in child_polygons {
        self.nodes[child_id].polygon = polygon;
        self.layout_children(child_id);
    }
}

// Add this new function to treemap.rs
fn refine_layout_with_bounds(
    &self,
    parent_polygon: &[Point],
    mut circles: Vec<(Point, f32)>,
    safe_bounds: &(f32, f32, f32, f32),
) -> Vec<(Point, f32)> {
    for _ in 0..10 {
        let mut moved = false;
        let mut new_circles = circles.clone();
        
        for i in 0..circles.len() {
            let (pos, radius) = circles[i];
            let mut new_pos = pos;
            let mut force = Point::new(0.0, 0.0);

            // Repulsion from other circles
            for j in 0..circles.len() {
                if i == j { continue; }
                
                let (other_pos, other_radius) = circles[j];
                let distance = pos.distance(&other_pos);
                let min_distance = radius + other_radius;
                
                if distance < min_distance {
                    let overlap = min_distance - distance;
                    let direction = Point::new(
                        pos.x - other_pos.x,
                        pos.y - other_pos.y,
                    );
                    let direction_normalized = direction.normalize();
                    
                    force.x += direction_normalized.x * overlap * 0.4;
                    force.y += direction_normalized.y * overlap * 0.4;
                }
            }

            // Apply force with strict boundary constraints
            if force.x != 0.0 || force.y != 0.0 {
                new_pos.x = (pos.x + force.x).clamp(safe_bounds.0 + radius, safe_bounds.1 - radius);
                new_pos.y = (pos.y + force.y).clamp(safe_bounds.2 + radius, safe_bounds.3 - radius);
                
                if self.point_in_polygon(&new_pos, parent_polygon) {
                    new_circles[i] = (new_pos, radius);
                    moved = true;
                }
            }
        }

        if moved {
            circles = new_circles;
        } else {
            break;
        }
    }

    circles
}
    fn advanced_circle_packing(
        &self,
        parent_polygon: &[Point],
        existing_circles: &[(Point, f32)],
        target_radius: f32,
        center: &Point,
        parent_bounds: &(f32, f32, f32, f32),
    ) -> Point {
        // Strategy 1: Try to place circle between two existing circles
        if existing_circles.len() >= 2 {
            for i in 0..existing_circles.len() {
                for j in i + 1..existing_circles.len() {
                    let (pos1, r1) = existing_circles[i];
                    let (pos2, r2) = existing_circles[j];
                    
                    // Calculate position that touches both circles
                    if let Some(candidate) = self.calculate_tangent_position(pos1, r1, pos2, r2, target_radius) {
                        if self.is_valid_position(candidate, target_radius, parent_polygon, existing_circles) {
                            return candidate;
                        }
                    }
                }
            }
        }

        // Strategy 2: Place circle tangent to one existing circle and parent boundary
        if !existing_circles.is_empty() {
            for &(existing_pos, existing_radius) in existing_circles {
                // Try 12 positions around the existing circle
                for k in 0..12 {
                    let angle = 2.0 * PI * k as f32 / 12.0;
                    let distance = existing_radius + target_radius;
                    let candidate = Point::new(
                        existing_pos.x + distance * angle.cos(),
                        existing_pos.y + distance * angle.sin(),
                    );

                    if self.is_valid_position(candidate, target_radius, parent_polygon, existing_circles) {
                        return candidate;
                    }
                }
            }
        }

        // Strategy 3: Spiral search from center
        self.spiral_search(target_radius, parent_polygon, existing_circles, center, parent_bounds)
    }

    fn calculate_tangent_position(
        &self,
        pos1: Point,
        r1: f32,
        pos2: Point,
        r2: f32,
        target_radius: f32,
    ) -> Option<Point> {
        let d = pos1.distance(&pos2);
        if d > r1 + r2 + target_radius * 2.0 || d < (r1 - r2).abs() {
            return None;
        }

        // Calculate the two possible tangent positions
        let a = r1 + target_radius;
        let b = r2 + target_radius;
        let c = d;

        let cos_angle = (a * a + c * c - b * b) / (2.0 * a * c);
        if cos_angle.abs() > 1.0 {
            return None;
        }

        let angle = cos_angle.acos();
        let base_angle = (pos2.y - pos1.y).atan2(pos2.x - pos1.x);

        // Try both possible positions
        for &sign in &[1.0, -1.0] {
            let candidate = Point::new(
                pos1.x + a * (base_angle + sign * angle).cos(),
                pos1.y + a * (base_angle + sign * angle).sin(),
            );

            // Check if this position is reasonable
            if candidate.x.is_finite() && candidate.y.is_finite() {
                return Some(candidate);
            }
        }

        None
    }

    fn is_valid_position(
        &self,
        position: Point,
        radius: f32,
        parent_polygon: &[Point],
        existing_circles: &[(Point, f32)],
    ) -> bool {
        // Check if inside parent
        if !self.point_in_polygon(&position, parent_polygon) {
            return false;
        }

        // Check overlap with existing circles
        for &(existing_pos, existing_radius) in existing_circles {
            let distance = position.distance(&existing_pos);
            if distance < radius + existing_radius - 0.001 { // Small tolerance
                return false;
            }
        }

        true
    }

    fn spiral_search(
        &self,
        target_radius: f32,
        parent_polygon: &[Point],
        existing_circles: &[(Point, f32)],
        center: &Point,
        parent_bounds: &(f32, f32, f32, f32),
    ) -> Point {
        let mut best_position = *center;
        let mut best_score = f32::NEG_INFINITY;

        // Spiral search parameters
        let max_radius = (parent_bounds.1 - parent_bounds.0).min(parent_bounds.3 - parent_bounds.2) * 0.4;
        let spiral_steps = 100;
        let angular_steps = 8;

        for step in 1..=spiral_steps {
            let radius = max_radius * (step as f32 / spiral_steps as f32);
            
            for angle_step in 0..angular_steps {
                let angle = 2.0 * PI * angle_step as f32 / angular_steps as f32;
                let candidate = Point::new(
                    center.x + radius * angle.cos(),
                    center.y + radius * angle.sin(),
                );

                if self.is_valid_position(candidate, target_radius, parent_polygon, existing_circles) {
                    // Score based on distance from center and separation from other circles
                    let center_distance = candidate.distance(center);
                    let mut min_separation = f32::INFINITY;
                    
                    for &(existing_pos, existing_radius) in existing_circles {
                        let separation = candidate.distance(&existing_pos) - (target_radius + existing_radius);
                        min_separation = min_separation.min(separation);
                    }

                    let score = min_separation - center_distance * 0.1;
                    if score > best_score {
                        best_score = score;
                        best_position = candidate;
                    }
                }
            }

            // If we found a candidate, use it
            if best_score > f32::NEG_INFINITY {
                return best_position;
            }
        }

        // Fallback: return center if no position found
        *center
    }

    fn refine_layout(
        &self,
        parent_polygon: &[Point],
        mut circles: Vec<(Point, f32)>,
    ) -> Vec<(Point, f32)> {
        // Simple physics-based refinement
        for _ in 0..10 { // 10 refinement iterations
            let mut moved = false;
            let mut new_circles = circles.clone();
            
            for i in 0..circles.len() {
                let (pos, radius) = circles[i];
                let mut new_pos = pos;
                let mut force = Point::new(0.0, 0.0);

                // Repulsion from other circles
                for j in 0..circles.len() {
                    if i == j { continue; }
                    
                    let (other_pos, other_radius) = circles[j];
                    let distance = pos.distance(&other_pos);
                    let min_distance = radius + other_radius;
                    
                    if distance < min_distance {
                        let overlap = min_distance - distance;
                        let direction = Point::new(
                            pos.x - other_pos.x,
                            pos.y - other_pos.y,
                        );
                        let direction_normalized = direction.normalize();
                        
                        force.x += direction_normalized.x * overlap * 0.5;
                        force.y += direction_normalized.y * overlap * 0.5;
                    }
                }

                // Apply force with constraints
                if force.x != 0.0 || force.y != 0.0 {
                    new_pos.x += force.x;
                    new_pos.y += force.y;
                    
                    // Ensure we stay within parent
                    if self.point_in_polygon(&new_pos, parent_polygon) {
                        new_circles[i] = (new_pos, radius);
                        moved = true;
                    }
                }
            }

            if moved {
                circles = new_circles;
            } else {
                break;
            }
        }

        circles
    }

    fn create_rectangle(&self, x: f32, y: f32, width: f32, height: f32) -> Vec<Point> {
        vec![
            Point::new(x, y),
            Point::new(x + width, y),
            Point::new(x + width, y + height),
            Point::new(x, y + height),
        ]
    }

    fn create_circle_polygon(&self, center: &Point, radius: f32, segments: usize) -> Vec<Point> {
        let mut polygon = Vec::new();
        
        // Use adaptive sampling for better circle quality
        let adjusted_segments = if segments > 64 { 64 } else { segments.max(8) };
        
        for i in 0..adjusted_segments {
            let angle = 2.0 * PI * i as f32 / adjusted_segments as f32;
            let point = Point::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            );
            polygon.push(point);
        }
        
        // Close the polygon by ensuring the first and last points are connected
        polygon
    }

    fn calculate_optimal_segments(&self, radius: f32, parent_dimension: f32) -> usize {
        // Use more segments for larger circles, fewer for smaller ones
        let relative_size = radius / parent_dimension;
        
        if relative_size > 0.3 {
            48 // High quality for large circles
        } else if relative_size > 0.15 {
            32 // Medium quality for medium circles
        } else if relative_size > 0.08 {
            24 // Standard quality for smaller circles
        } else {
            16 // Lower quality for very small circles
        }
    }

    fn polygon_bounds(&self, polygon: &[Point]) -> (f32, f32, f32, f32) {
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;

        for point in polygon {
            min_x = min_x.min(point.x);
            max_x = max_x.max(point.x);
            min_y = min_y.min(point.y);
            max_y = max_y.max(point.y);
        }

        (min_x, max_x, min_y, max_y)
    }

    fn point_in_polygon(&self, point: &Point, polygon: &[Point]) -> bool {
        if polygon.len() < 3 {
            return false;
        }

        let mut inside = false;
        let mut j = polygon.len() - 1;

        for i in 0..polygon.len() {
            let xi = polygon[i].x;
            let yi = polygon[i].y;
            let xj = polygon[j].x;
            let yj = polygon[j].y;
            
            let intersect = ((yi > point.y) != (yj > point.y)) 
                && (point.x < (xj - xi) * (point.y - yi) / (yj - yi).max(0.0001) + xi);
            
            if intersect {
                inside = !inside;
            }
            j = i;
        }

        inside
    }

    pub fn find_node_at_point(&self, point: &Point) -> Option<usize> {
        // Check from deepest nodes first (so smaller cells on top get priority)
        let mut nodes_by_depth: Vec<&TreeMapNode> = self.nodes.iter().collect();
        nodes_by_depth.sort_by(|a, b| b.depth.cmp(&a.depth));
        
        for node in nodes_by_depth {
            if self.point_in_polygon(point, &node.polygon) {
                return Some(node.id);
            }
        }
        None
    }

    pub fn get_node(&self, id: usize) -> Option<&TreeMapNode> {
        self.nodes.get(id)
    }

    pub fn get_visible_nodes(&self, max_depth: usize) -> Vec<&TreeMapNode> {
        self.nodes.iter()
            .filter(|node| node.depth <= max_depth)
            .collect()
    }
}