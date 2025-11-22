pub mod node;
pub mod growth;
pub mod params;

pub use node::{TreeNode, FamilyMember};
pub use growth::GrowthState;
pub use params::TreeParams;

use crate::math::{Vec3, Quat};

/// The main ancestral tree structure
pub struct AncestralTree {
    /// Root node of the tree (the founding ancestor)
    pub root: Option<TreeNode>,
    /// Growth parameters
    pub params: TreeParams,
    /// Current overall growth progress (0.0 to 1.0)
    pub growth_progress: f32,
    /// Time since tree started growing
    pub time: f32,
}

impl AncestralTree {
    pub fn new(params: TreeParams) -> Self {
        AncestralTree {
            root: None,
            params,
            growth_progress: 0.0,
            time: 0.0,
        }
    }

    /// Generate a sample family tree with the given depth
    pub fn generate_sample(&mut self, max_depth: u32) {
        self.root = Some(Self::generate_node(
            0,
            max_depth,
            Vec3::ZERO,
            Vec3::UP,
            Quat::IDENTITY,
            1.0,
            self.params.initial_length,
            &self.params,
        ));
    }

    fn generate_node(
        depth: u32,
        max_depth: u32,
        position: Vec3,
        direction: Vec3,
        orientation: Quat,
        thickness: f32,
        length: f32,
        params: &TreeParams,
    ) -> TreeNode {
        let member = FamilyMember {
            name: format!("Ancestor {}", depth),
            generation: depth,
        };

        let end_position = position + direction.scale(length);

        let mut node = TreeNode {
            member,
            position,
            end_position,
            direction,
            orientation,
            length,
            thickness,
            depth,
            growth: GrowthState::new(depth as f32 * params.growth_delay),
            left_child: None,
            right_child: None,
        };

        if depth < max_depth {
            // Create two child branches (binary tree)
            let child_length = length * params.length_decay;
            let child_thickness = thickness * params.thickness_decay;

            // Left branch - rotated by branch angle
            let left_axis = orientation.rotate_vector(&Vec3::FORWARD);
            let left_rotation = Quat::from_axis_angle(&left_axis, params.branch_angle);
            let left_direction = left_rotation.rotate_vector(&direction);
            let left_orientation = left_rotation.multiply(&orientation);

            // Add some twist for visual variety
            let twist = Quat::from_axis_angle(&direction, params.twist_angle);
            let left_orientation = twist.multiply(&left_orientation);

            node.left_child = Some(Box::new(Self::generate_node(
                depth + 1,
                max_depth,
                end_position,
                left_direction.normalize(),
                left_orientation,
                child_thickness,
                child_length,
                params,
            )));

            // Right branch - rotated by negative branch angle
            let right_rotation = Quat::from_axis_angle(&left_axis, -params.branch_angle);
            let right_direction = right_rotation.rotate_vector(&direction);
            let right_orientation = right_rotation.multiply(&orientation);

            // Opposite twist
            let twist = Quat::from_axis_angle(&direction, -params.twist_angle);
            let right_orientation = twist.multiply(&right_orientation);

            node.right_child = Some(Box::new(Self::generate_node(
                depth + 1,
                max_depth,
                end_position,
                right_direction.normalize(),
                right_orientation,
                child_thickness,
                child_length,
                params,
            )));
        }

        node
    }

    /// Update tree growth based on delta time
    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.growth_progress = (self.time * self.params.growth_speed).min(1.0);

        if let Some(ref mut root) = self.root {
            Self::update_node_growth(root, self.time, &self.params);
        }
    }

    fn update_node_growth(node: &mut TreeNode, time: f32, params: &TreeParams) {
        node.growth.update(time, params.growth_speed);

        if let Some(ref mut left) = node.left_child {
            Self::update_node_growth(left, time, params);
        }
        if let Some(ref mut right) = node.right_child {
            Self::update_node_growth(right, time, params);
        }
    }

    /// Collect all branches for rendering
    pub fn collect_branches(&self) -> Vec<BranchData> {
        let mut branches = Vec::new();
        if let Some(ref root) = self.root {
            Self::collect_node_branches(root, &mut branches);
        }
        branches
    }

    fn collect_node_branches(node: &TreeNode, branches: &mut Vec<BranchData>) {
        if node.growth.visible() {
            branches.push(BranchData {
                start: node.position,
                end: node.end_position,
                start_thickness: node.thickness,
                end_thickness: node.thickness * 0.7,
                direction: node.direction,
                orientation: node.orientation,
                growth: node.growth.progress,
                depth: node.depth,
                length: node.length,
            });
        }

        if let Some(ref left) = node.left_child {
            Self::collect_node_branches(left, branches);
        }
        if let Some(ref right) = node.right_child {
            Self::collect_node_branches(right, branches);
        }
    }

    /// Get total number of nodes
    pub fn node_count(&self) -> usize {
        match &self.root {
            Some(root) => Self::count_nodes(root),
            None => 0,
        }
    }

    fn count_nodes(node: &TreeNode) -> usize {
        let mut count = 1;
        if let Some(ref left) = node.left_child {
            count += Self::count_nodes(left);
        }
        if let Some(ref right) = node.right_child {
            count += Self::count_nodes(right);
        }
        count
    }
}

/// Data for rendering a single branch
#[derive(Clone, Copy)]
pub struct BranchData {
    pub start: Vec3,
    pub end: Vec3,
    pub start_thickness: f32,
    pub end_thickness: f32,
    pub direction: Vec3,
    pub orientation: Quat,
    pub growth: f32,
    pub depth: u32,
    pub length: f32,
}
