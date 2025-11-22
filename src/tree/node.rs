use crate::math::{Vec3, Quat};
use super::GrowthState;

/// Represents a family member in the ancestral tree
#[derive(Clone)]
pub struct FamilyMember {
    pub name: String,
    pub generation: u32,
}

/// A node in the binary family tree
pub struct TreeNode {
    /// The family member at this node
    pub member: FamilyMember,

    /// World position of branch start
    pub position: Vec3,

    /// World position of branch end
    pub end_position: Vec3,

    /// Direction the branch grows
    pub direction: Vec3,

    /// Orientation quaternion for the branch
    pub orientation: Quat,

    /// Length of this branch segment
    pub length: f32,

    /// Thickness/radius of the branch
    pub thickness: f32,

    /// Depth in the tree (0 = root/trunk)
    pub depth: u32,

    /// Growth animation state
    pub growth: GrowthState,

    /// Left child branch (first descendant line)
    pub left_child: Option<Box<TreeNode>>,

    /// Right child branch (second descendant line)
    pub right_child: Option<Box<TreeNode>>,
}

impl TreeNode {
    /// Check if this node should be visible based on growth
    pub fn is_visible(&self) -> bool {
        self.growth.visible()
    }

    /// Get the current animated length based on growth
    pub fn animated_length(&self) -> f32 {
        self.length * self.growth.progress
    }

    /// Get the current animated end position
    pub fn animated_end_position(&self) -> Vec3 {
        self.position + self.direction.scale(self.animated_length())
    }

    /// Get the current animated thickness
    pub fn animated_thickness(&self) -> f32 {
        self.thickness * self.growth.progress.sqrt() // Sqrt for more organic feel
    }

    /// Check if branch is fully grown
    pub fn is_fully_grown(&self) -> bool {
        self.growth.is_complete()
    }

    /// Get generation info for rendering effects
    pub fn generation_factor(&self) -> f32 {
        1.0 / (1.0 + self.depth as f32 * 0.3)
    }
}
