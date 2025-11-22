use crate::math::PI;

/// Parameters controlling tree growth and appearance
#[derive(Clone)]
pub struct TreeParams {
    /// Maximum depth of the tree (number of generations)
    pub max_depth: u32,

    /// Initial length of the trunk
    pub initial_length: f32,

    /// Initial thickness of the trunk
    pub initial_thickness: f32,

    /// Angle between parent branch and child branches (radians)
    pub branch_angle: f32,

    /// Rotation twist around parent axis for variety
    pub twist_angle: f32,

    /// Factor by which length decreases each generation (0.0-1.0)
    pub length_decay: f32,

    /// Factor by which thickness decreases each generation (0.0-1.0)
    pub thickness_decay: f32,

    /// Speed of growth animation
    pub growth_speed: f32,

    /// Delay between generations starting to grow
    pub growth_delay: f32,

    /// Number of segments per branch (for smooth curves)
    pub segments_per_branch: u32,

    /// Number of radial segments (for cylindrical mesh)
    pub radial_segments: u32,

    // Visual parameters
    /// Base color of branches (RGB normalized)
    pub branch_color: [f32; 3],

    /// Glow color for bioluminescence (RGB normalized)
    pub glow_color: [f32; 3],

    /// Intensity of bioluminescent glow
    pub glow_intensity: f32,

    /// Whether to show leaves/endpoints
    pub show_leaves: bool,
}

impl Default for TreeParams {
    fn default() -> Self {
        TreeParams {
            max_depth: 5,
            initial_length: 2.0,
            initial_thickness: 0.15,
            branch_angle: PI / 5.0,          // 36 degrees
            twist_angle: PI / 6.0,            // 30 degrees
            length_decay: 0.75,
            thickness_decay: 0.7,
            growth_speed: 0.3,
            growth_delay: 0.8,
            segments_per_branch: 8,
            radial_segments: 8,
            branch_color: [0.15, 0.08, 0.05], // Dark brown
            glow_color: [0.2, 0.8, 0.6],      // Cyan-green bioluminescence
            glow_intensity: 1.0,
            show_leaves: true,
        }
    }
}

impl TreeParams {
    /// Create parameters for a thin, elegant tree
    pub fn elegant() -> Self {
        TreeParams {
            max_depth: 6,
            initial_length: 2.5,
            initial_thickness: 0.08,
            branch_angle: PI / 6.0,
            twist_angle: PI / 4.0,
            length_decay: 0.8,
            thickness_decay: 0.65,
            growth_speed: 0.25,
            growth_delay: 0.6,
            glow_color: [0.4, 0.7, 1.0], // Blue glow
            ..Default::default()
        }
    }

    /// Create parameters for a dense, bushy tree
    pub fn dense() -> Self {
        TreeParams {
            max_depth: 4,
            initial_length: 1.5,
            initial_thickness: 0.2,
            branch_angle: PI / 4.0,
            twist_angle: PI / 3.0,
            length_decay: 0.65,
            thickness_decay: 0.75,
            growth_speed: 0.4,
            growth_delay: 0.5,
            glow_color: [0.8, 0.4, 1.0], // Purple glow
            ..Default::default()
        }
    }

    /// Create parameters for a mystical, ethereal tree
    pub fn ethereal() -> Self {
        TreeParams {
            max_depth: 7,
            initial_length: 3.0,
            initial_thickness: 0.1,
            branch_angle: PI / 5.5,
            twist_angle: PI / 5.0,
            length_decay: 0.72,
            thickness_decay: 0.68,
            growth_speed: 0.2,
            growth_delay: 0.7,
            glow_color: [0.3, 1.0, 0.8],  // Bright teal
            glow_intensity: 1.5,
            ..Default::default()
        }
    }

    /// Validate and clamp parameters to reasonable ranges
    pub fn validate(&mut self) {
        self.max_depth = self.max_depth.clamp(1, 10);
        self.initial_length = self.initial_length.clamp(0.1, 10.0);
        self.initial_thickness = self.initial_thickness.clamp(0.01, 1.0);
        self.branch_angle = self.branch_angle.clamp(0.1, PI / 2.0);
        self.twist_angle = self.twist_angle.clamp(0.0, PI);
        self.length_decay = self.length_decay.clamp(0.3, 0.95);
        self.thickness_decay = self.thickness_decay.clamp(0.3, 0.95);
        self.growth_speed = self.growth_speed.clamp(0.05, 2.0);
        self.growth_delay = self.growth_delay.clamp(0.1, 3.0);
        self.segments_per_branch = self.segments_per_branch.clamp(3, 32);
        self.radial_segments = self.radial_segments.clamp(4, 32);
        self.glow_intensity = self.glow_intensity.clamp(0.0, 3.0);
    }
}
