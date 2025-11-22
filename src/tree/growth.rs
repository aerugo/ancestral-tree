use crate::math::{ease_out_cubic, smoothstep};

/// Tracks the growth animation state of a tree element
#[derive(Clone, Copy)]
pub struct GrowthState {
    /// Current growth progress (0.0 = not started, 1.0 = fully grown)
    pub progress: f32,

    /// Time delay before this element starts growing
    pub delay: f32,

    /// Whether growth has started
    pub started: bool,

    /// Whether growth is complete
    pub complete: bool,
}

impl GrowthState {
    pub fn new(delay: f32) -> Self {
        GrowthState {
            progress: 0.0,
            delay,
            started: false,
            complete: false,
        }
    }

    /// Update growth based on elapsed time
    pub fn update(&mut self, time: f32, speed: f32) {
        let adjusted_time = time - self.delay;

        if adjusted_time <= 0.0 {
            return;
        }

        self.started = true;

        // Use easing function for organic growth
        let raw_progress = (adjusted_time * speed).min(1.0);
        self.progress = ease_out_cubic(raw_progress);

        if self.progress >= 0.999 {
            self.progress = 1.0;
            self.complete = true;
        }
    }

    /// Check if element should be visible (has started growing)
    pub fn visible(&self) -> bool {
        self.started && self.progress > 0.001
    }

    /// Check if growth is complete
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// Get smooth growth factor for rendering
    pub fn smooth_factor(&self) -> f32 {
        smoothstep(0.0, 1.0, self.progress)
    }

    /// Get glow intensity based on growth (brightest during active growth)
    pub fn glow_intensity(&self) -> f32 {
        if !self.started {
            return 0.0;
        }

        if self.complete {
            return 0.3; // Steady glow when complete
        }

        // Pulse brighter during active growth
        let base = 0.3;
        let growth_boost = (1.0 - self.progress) * 0.7;
        base + growth_boost
    }
}

/// Growth pattern types for different visual effects
#[derive(Clone, Copy, PartialEq)]
pub enum GrowthPattern {
    /// Linear growth from base to tip
    Linear,
    /// Organic growth with slight randomization
    Organic,
    /// Spiral growth pattern
    Spiral,
    /// Burst growth (fast at start, slow at end)
    Burst,
}

impl GrowthPattern {
    pub fn apply(&self, base_progress: f32, seed: f32) -> f32 {
        match self {
            GrowthPattern::Linear => base_progress,
            GrowthPattern::Organic => {
                let noise = (seed * 12.9898).sin() * 0.1;
                (base_progress + noise).clamp(0.0, 1.0)
            }
            GrowthPattern::Spiral => {
                let spiral = (base_progress * std::f32::consts::TAU).sin() * 0.05;
                (base_progress + spiral).clamp(0.0, 1.0)
            }
            GrowthPattern::Burst => {
                1.0 - (1.0 - base_progress).powi(3)
            }
        }
    }
}
