use image::{GrayImage, RgbaImage};
use crate::point::{Point, Color};

pub struct ProcessedImage {
    pub width: u32,
    pub height: u32,
    pub luminance: Vec<f32>, // 0.0 (black) to 1.0 (white)
    pub color_data: Vec<Color>,
}

impl ProcessedImage {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            luminance: vec![0.0; size],
            color_data: vec![Color::black(); size],
        }
    }

    pub fn from_image(image: &RgbaImage) -> Self {
        let (width, height) = image.dimensions();
        let mut processed = Self::new(width, height);

        for (x, y, pixel) in image.enumerate_pixels() {
            let index = (y * width + x) as usize;
            let [r, g, b, _a] = pixel.0;
            
            // Convert to luminance (perceived brightness)
            let luminance = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
            
            processed.luminance[index] = luminance;
            processed.color_data[index] = Color::new(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
            );
        }

        processed
    }

    pub fn from_grayscale(image: &GrayImage) -> Self {
        let (width, height) = image.dimensions();
        let mut processed = Self::new(width, height);

        for (x, y, pixel) in image.enumerate_pixels() {
            let index = (y * width + x) as usize;
            let luminance = pixel.0[0] as f32 / 255.0;
            
            processed.luminance[index] = luminance;
            processed.color_data[index] = Color::gray(luminance);
        }

        processed
    }

    pub fn get_luminance(&self, x: u32, y: u32) -> f32 {
        let index = (y * self.width + x) as usize;
        if index < self.luminance.len() {
            self.luminance[index]
        } else {
            0.0
        }
    }

    pub fn get_color(&self, x: u32, y: u32) -> Color {
        let index = (y * self.width + x) as usize;
        if index < self.color_data.len() {
            self.color_data[index]
        } else {
            Color::black()
        }
    }

    pub fn sample_luminance(&self, point: &Point) -> f32 {
        let x = (point.x as u32).clamp(0, self.width - 1);
        let y = (point.y as u32).clamp(0, self.height - 1);
        self.get_luminance(x, y)
    }

    pub fn sample_color(&self, point: &Point) -> Color {
        let x = (point.x as u32).clamp(0, self.width - 1);
        let y = (point.y as u32).clamp(0, self.height - 1);
        self.get_color(x, y)
    }

    pub fn apply_gaussian_blur(&self, radius: f32) -> Self {
        let kernel_size = (radius * 2.0).ceil() as i32;
        let mut result = Self::new(self.width, self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                let mut total_weight = 0.0;
                let mut weighted_sum = 0.0;
                let mut color_sum = Color::new(0.0, 0.0, 0.0);

                for ky in -kernel_size..=kernel_size {
                    for kx in -kernel_size..=kernel_size {
                        let sample_x = (x as i32 + kx).clamp(0, self.width as i32 - 1) as u32;
                        let sample_y = (y as i32 + ky).clamp(0, self.height as i32 - 1) as u32;
                        
                        let distance = ((kx * kx + ky * ky) as f32).sqrt();
                        let weight = (-distance * distance / (2.0 * radius * radius)).exp();
                        
                        let index = (sample_y * self.width + sample_x) as usize;
                        weighted_sum += self.luminance[index] * weight;
                        color_sum = color_sum + self.color_data[index] * weight;
                        total_weight += weight;
                    }
                }

                let index = (y * self.width + x) as usize;
                result.luminance[index] = weighted_sum / total_weight;
                result.color_data[index] = color_sum / total_weight;
            }
        }

        result
    }

    pub fn invert_luminance(&self) -> Self {
        let mut result = self.clone();
        for luminance in &mut result.luminance {
            *luminance = 1.0 - *luminance;
        }
        result
    }

    pub fn adjust_contrast(&self, factor: f32) -> Self {
        let mut result = self.clone();
        for luminance in &mut result.luminance {
            *luminance = ((*luminance - 0.5) * factor + 0.5).clamp(0.0, 1.0);
        }
        result
    }

    pub fn to_egui_texture(&self) -> egui::ColorImage {
        let mut pixels = Vec::with_capacity((self.width * self.height * 4) as usize);
        
        for color in &self.color_data {
            let rgba = color.to_rgba();
            pixels.extend_from_slice(&rgba);
        }

        egui::ColorImage::from_rgba_unmultiplied(
            [self.width as usize, self.height as usize],
            &pixels,
        )
    }
}

impl Clone for ProcessedImage {
    fn clone(&self) -> Self {
        Self {
            width: self.width,
            height: self.height,
            luminance: self.luminance.clone(),
            color_data: self.color_data.clone(),
        }
    }
}