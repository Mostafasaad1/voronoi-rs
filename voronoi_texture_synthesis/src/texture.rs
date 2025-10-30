use rand::Rng;  // Added import
use crate::point::{Point, Color};
use crate::noise::{VoronoiNoise, DistanceMetric};

#[derive(Clone, Debug)]
pub struct Texture {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

impl Texture {
    pub fn new(width: usize, height: usize) -> Self {
        let data = vec![0; width * height * 4]; // RGBA
        Self { width, height, data }
    }

    pub fn from_fn<F>(width: usize, height: usize, mut f: F) -> Self 
    where 
        F: FnMut(usize, usize) -> Color,
    {
        let mut data = Vec::with_capacity(width * height * 4);
        
        for y in 0..height {
            for x in 0..width {
                let color = f(x, y);
                let rgba = color.to_rgba();
                data.extend_from_slice(&rgba);
            }
        }

        Self { width, height, data }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn as_egui_texture(&self) -> egui::ColorImage {
        egui::ColorImage::from_rgba_unmultiplied(
            [self.width, self.height],
            &self.data,
        )
    }
}

#[derive(Clone, Debug)]
pub struct TextureGenerator {
    pub noise: VoronoiNoise,
    pub scale: f32,
    pub octaves: usize,
    pub persistence: f32,
    pub lacunarity: f32,
}

impl Default for TextureGenerator {
    fn default() -> Self {
        Self {
            noise: VoronoiNoise::new(50, DistanceMetric::Euclidean, 0.01),
            scale: 4.0,
            octaves: 1,
            persistence: 0.5,
            lacunarity: 2.0,
        }
    }
}

impl TextureGenerator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn generate_voronoi_cells(&self, width: usize, height: usize) -> Texture {
        Texture::from_fn(width, height, |x, y| {
            let nx = x as f32 / width as f32 * self.scale;
            let ny = y as f32 / height as f32 * self.scale;
            
            let value = self.noise.sample(nx, ny);
            let intensity = (value * 10.0).sin().abs(); // Create cell-like pattern
            
            Color::gray(intensity)
        })
    }

    pub fn generate_worley_noise(&self, width: usize, height: usize) -> Texture {
        Texture::from_fn(width, height, |x, y| {
            let nx = x as f32 / width as f32 * self.scale;
            let ny = y as f32 / height as f32 * self.scale;
            
            let value = self.noise.worley_noise(nx, ny);
            let intensity = (value * 5.0).tanh().abs(); // Smooth boundaries
            
            Color::gray(intensity)
        })
    }

    pub fn generate_distance_field(&self, width: usize, height: usize) -> Texture {
        Texture::from_fn(width, height, |x, y| {
            let nx = x as f32 / width as f32 * self.scale;
            let ny = y as f32 / height as f32 * self.scale;
            
            let value = self.noise.sample(nx, ny);
            let intensity = value * 2.0; // Direct distance field
            
            Color::gray(intensity.clamp(0.0, 1.0))
        })
    }

    pub fn generate_colored_cells(&self, width: usize, height: usize) -> Texture {
        let mut rng = rand::thread_rng();
        let colors: Vec<Color> = (0..self.noise.points.len())
            .map(|_| Color::new(
                rng.gen_range(0.2..0.8),
                rng.gen_range(0.2..0.8),
                rng.gen_range(0.2..0.8),
            ))
            .collect();

        Texture::from_fn(width, height, |x, y| {
            let nx = x as f32 / width as f32 * self.scale;
            let ny = y as f32 / height as f32 * self.scale;
            
            let sample_point = Point::new(nx, ny);
            let mut min_distance = f32::INFINITY;
            let mut closest_color = Color::gray(0.0);

            for (i, point) in self.noise.points.iter().enumerate() {
                let distance = self.noise.metric.distance(&sample_point, point);
                if distance < min_distance {
                    min_distance = distance;
                    closest_color = colors[i];
                }
            }

            closest_color
        })
    }

    pub fn generate_fractal_voronoi(&self, width: usize, height: usize) -> Texture {
        Texture::from_fn(width, height, |x, y| {
            let mut value = 0.0;
            let mut amplitude = 1.0;
            let mut frequency = 1.0;
            let mut max_value = 0.0;

            for _ in 0..self.octaves {
                let nx = x as f32 / width as f32 * self.scale * frequency;
                let ny = y as f32 / height as f32 * self.scale * frequency;
                
                let sample_value = self.noise.sample(nx, ny);
                value += sample_value * amplitude;
                
                max_value += amplitude;
                amplitude *= self.persistence;
                frequency *= self.lacunarity;
            }

            value /= max_value;
            Color::gray(value.clamp(0.0, 1.0))
        })
    }
}