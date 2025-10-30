use crate::point::{Point, Color};
use crate::image_processing::ProcessedImage;
use crate::voronoi::VoronoiDiagram;
use rand::Rng;

#[derive(Clone, Debug, PartialEq)]
pub enum StippleDistribution {
    Uniform,
    DensityBased,
    Adaptive,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DotStyle {
    Circle,
    Square,
    FixedSize,
}

#[derive(Clone, Debug)]
pub struct StippleSettings {
    pub num_points: usize,
    pub distribution: StippleDistribution,
    pub dot_style: DotStyle,
    pub dot_size: f32,
    pub use_color: bool,
    pub iterations: usize,
    pub current_iteration: usize,
    pub fast_mode: bool,
}

impl Default for StippleSettings {
    fn default() -> Self {
        Self {
            num_points: 500,
            distribution: StippleDistribution::DensityBased,
            dot_style: DotStyle::FixedSize,
            dot_size: 2.0,
            use_color: false,
            iterations: 20,
            current_iteration: 0,
            fast_mode: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct StipplePoint {
    pub position: Point,
    pub size: f32,
    pub color: Color,
    pub luminance: f32,
}

pub struct StippleGenerator {
    pub settings: StippleSettings,
    pub points: Vec<StipplePoint>,
    pub voronoi: VoronoiDiagram,
}

impl Default for StippleGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl StippleGenerator {
    pub fn new() -> Self {
        Self {
            settings: StippleSettings::default(),
            points: Vec::new(),
            voronoi: VoronoiDiagram::new(Vec::new()),
        }
    }

    pub fn generate_initial_points_fast(&mut self, image: &ProcessedImage) {
        let mut rng = rand::thread_rng();
        self.points.clear();

        // Use a faster sampling method
        let num_points = if self.settings.fast_mode {
            self.settings.num_points.min(2000)
        } else {
            self.settings.num_points
        };

        match self.settings.distribution {
            StippleDistribution::Uniform => {
                self.generate_uniform_points_fast(image, num_points);
            }
            StippleDistribution::DensityBased => {
                self.generate_density_based_points_fast(image, &mut rng, num_points);
            }
            StippleDistribution::Adaptive => {
                // Fall back to density-based for performance
                self.generate_density_based_points_fast(image, &mut rng, num_points);
            }
        }

        // Extract positions for Voronoi diagram
        let positions: Vec<Point> = self.points.iter().map(|p| p.position).collect();
        self.voronoi = VoronoiDiagram::new(positions);
    }

    fn generate_uniform_points_fast(&mut self, image: &ProcessedImage, num_points: usize) {
        let mut rng = rand::thread_rng();
        for _ in 0..num_points {
            let position = Point::random(image.width as f32, image.height as f32);
            let luminance = image.sample_luminance(&position);
            let color = if self.settings.use_color {
                image.sample_color(&position)
            } else {
                Color::gray(luminance)
            };

            self.points.push(StipplePoint {
                position,
                size: self.settings.dot_size,
                color,
                luminance,
            });
        }
    }

    fn generate_density_based_points_fast(&mut self, image: &ProcessedImage, rng: &mut impl Rng, num_points: usize) {
        let mut points_generated = 0;
        
        // Pre-compute some values
        let width = image.width as f32;
        let height = image.height as f32;
        
        while points_generated < num_points {
            let position = Point::new(
                rng.gen_range(0.0..width),
                rng.gen_range(0.0..height),
            );
            let luminance = image.sample_luminance(&position);
            
            // Use a simpler probability function
            if rng.gen_range(0.0..1.0) < luminance.powf(0.7) {
                let color = if self.settings.use_color {
                    image.sample_color(&position)
                } else {
                    Color::gray(luminance)
                };

                self.points.push(StipplePoint {
                    position,
                    size: self.settings.dot_size,
                    color,
                    luminance,
                });
                points_generated += 1;
            }
        }
    }

    pub fn relax_points_fast(&mut self, image: &ProcessedImage) {
        if self.points.is_empty() {
            return;
        }

        self.settings.current_iteration += 1;
        
        // Update Voronoi diagram with current points
        let positions: Vec<Point> = self.points.iter().map(|p| p.position).collect();
        self.voronoi = VoronoiDiagram::new(positions);
        
        // Use fast relaxation
        if self.settings.fast_mode {
            self.voronoi.relax_sites_fast(&image.luminance, image.width, image.height);
        } else {
            self.voronoi.relax_sites(&image.luminance, image.width, image.height);
        }
        
        // Update points with new positions
        for (i, stipple_point) in self.points.iter_mut().enumerate() {
            if let Some(&new_position) = self.voronoi.sites.get(i) {
                stipple_point.position = new_position;
                
                // Only update luminance/color if we're not in fast mode or on final iteration
                if !self.settings.fast_mode || self.settings.current_iteration == self.settings.iterations {
                    stipple_point.luminance = image.sample_luminance(&new_position);
                    
                    if self.settings.use_color {
                        stipple_point.color = image.sample_color(&new_position);
                    } else {
                        stipple_point.color = Color::gray(stipple_point.luminance);
                    }
                }
            }
        }
    }

    pub fn is_converged(&self) -> bool {
        self.settings.current_iteration >= self.settings.iterations
    }

    pub fn reset_iterations(&mut self) {
        self.settings.current_iteration = 0;
    }

    // Backwards compatibility
    pub fn generate_initial_points(&mut self, image: &ProcessedImage) {
        self.generate_initial_points_fast(image);
    }

    pub fn relax_points(&mut self, image: &ProcessedImage) {
        self.relax_points_fast(image);
    }
}