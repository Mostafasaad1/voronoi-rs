use crate::point::Point;
use std::time::Instant;

pub struct AnimationState {
    pub is_animating: bool,
    pub speed: f32,
    pub progress: f32,
    pub use_smooth_animation: bool,
    last_frame_time: Instant,
    frame_count: u32,
    pub fps: f32,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self {
            is_animating: false,
            speed: 1.0,
            progress: 0.0,
            use_smooth_animation: true,
            last_frame_time: Instant::now(),
            frame_count: 0,
            fps: 0.0,
        }
    }
}

impl AnimationState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_fps_counter(&mut self) {
        self.frame_count += 1;
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_frame_time).as_secs_f32();
        
        if elapsed >= 0.5 {
            self.fps = self.frame_count as f32 / elapsed;
            self.frame_count = 0;
            self.last_frame_time = now;
        }
    }

    pub fn update_smooth_animation(&mut self, current: &mut Vec<Point>, target: &[Point]) -> bool {
        if !self.use_smooth_animation || self.progress >= 1.0 {
            return false;
        }

        let animation_speed = 0.1 * self.speed;
        self.progress += animation_speed;
        
        if self.progress >= 1.0 {
            self.progress = 1.0;
            // Animation complete, snap to final positions
            for (i, site) in current.iter_mut().enumerate() {
                *site = target[i];
            }
            true
        } else {
            // Interpolate between current and target positions
            for (i, site) in current.iter_mut().enumerate() {
                *site = site.lerp(&target[i], self.progress);
            }
            true
        }
    }

    pub fn reset_animation(&mut self) {
        self.progress = 0.0;
    }

    pub fn toggle_animation(&mut self) {
        self.is_animating = !self.is_animating;
        if self.is_animating && self.use_smooth_animation {
            self.reset_animation();
        }
    }

    pub fn should_repaint(&self) -> bool {
        self.is_animating && self.use_smooth_animation && self.progress < 1.0
    }
}