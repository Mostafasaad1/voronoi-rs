use crate::texture::{TextureGenerator, Texture};
use crate::noise::DistanceMetric;

#[derive(Clone, Debug, PartialEq)]
pub enum TextureType {
    VoronoiCells,
    WorleyNoise,
    DistanceField,
    ColoredCells,
    FractalVoronoi,
}

pub struct TextureApp {
    pub generator: TextureGenerator,
    pub current_texture: Option<Texture>,
    pub texture_type: TextureType,
    pub texture_size: (usize, usize),
    pub auto_regenerate: bool,
    pub show_points: bool,
}

impl Default for TextureApp {
    fn default() -> Self {
        let mut app = Self {
            generator: TextureGenerator::default(),
            current_texture: None,
            texture_type: TextureType::VoronoiCells,
            texture_size: (512, 512),
            auto_regenerate: true,
            show_points: false,
        };
        
        app.regenerate_texture();
        app
    }
}

impl TextureApp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn regenerate_texture(&mut self) {
        let (width, height) = self.texture_size;
        
        self.current_texture = Some(match self.texture_type {
            TextureType::VoronoiCells => self.generator.generate_voronoi_cells(width, height),
            TextureType::WorleyNoise => self.generator.generate_worley_noise(width, height),
            TextureType::DistanceField => self.generator.generate_distance_field(width, height),
            TextureType::ColoredCells => self.generator.generate_colored_cells(width, height),
            TextureType::FractalVoronoi => self.generator.generate_fractal_voronoi(width, height),
        });
    }

    pub fn set_texture_type(&mut self, texture_type: TextureType) {
        if self.texture_type != texture_type {
            self.texture_type = texture_type;
            if self.auto_regenerate {
                self.regenerate_texture();
            }
        }
    }

    pub fn set_num_points(&mut self, num_points: usize) {
        self.generator.noise.regenerate_points(num_points);
        if self.auto_regenerate {
            self.regenerate_texture();
        }
    }

    pub fn set_distance_metric(&mut self, metric: DistanceMetric) {
        self.generator.noise.metric = metric;
        if self.auto_regenerate {
            self.regenerate_texture();
        }
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.generator.scale = scale.max(0.1);
        if self.auto_regenerate {
            self.regenerate_texture();
        }
    }

    pub fn set_jitter(&mut self, jitter: f32) {
        self.generator.noise.set_jitter(jitter);
        if self.auto_regenerate {
            self.regenerate_texture();
        }
    }

    pub fn set_octaves(&mut self, octaves: usize) {
        self.generator.octaves = octaves.max(1);
        if self.auto_regenerate {
            self.regenerate_texture();
        }
    }

    pub fn set_persistence(&mut self, persistence: f32) {
        self.generator.persistence = persistence.clamp(0.0, 1.0);
        if self.auto_regenerate {
            self.regenerate_texture();
        }
    }

    pub fn set_lacunarity(&mut self, lacunarity: f32) {
        self.generator.lacunarity = lacunarity.max(1.0);
        if self.auto_regenerate {
            self.regenerate_texture();
        }
    }

    pub fn set_texture_size(&mut self, width: usize, height: usize) {
        self.texture_size = (width.max(1), height.max(1));
        if self.auto_regenerate {
            self.regenerate_texture();
        }
    }
}