use crate::math::{Vec3, Mat4, PI};

pub struct Camera {
    /// Camera position in world space
    pub position: Vec3,

    /// Point the camera is looking at
    pub target: Vec3,

    /// Up vector
    pub up: Vec3,

    /// Field of view in radians
    pub fov: f32,

    /// Aspect ratio (width / height)
    pub aspect: f32,

    /// Near clipping plane
    pub near: f32,

    /// Far clipping plane
    pub far: f32,

    // Orbit camera controls
    /// Distance from target
    pub distance: f32,

    /// Horizontal angle (yaw) in radians
    pub azimuth: f32,

    /// Vertical angle (pitch) in radians
    pub elevation: f32,

    /// Minimum elevation angle
    pub min_elevation: f32,

    /// Maximum elevation angle
    pub max_elevation: f32,

    /// Minimum distance
    pub min_distance: f32,

    /// Maximum distance
    pub max_distance: f32,

    // Animation
    pub auto_rotate: bool,
    pub auto_rotate_speed: f32,
}

impl Camera {
    pub fn new(aspect: f32) -> Self {
        let mut camera = Camera {
            position: Vec3::new(0.0, 3.0, 8.0),
            target: Vec3::new(0.0, 2.0, 0.0),
            up: Vec3::UP,
            fov: PI / 4.0, // 45 degrees
            aspect,
            near: 0.1,
            far: 100.0,
            distance: 10.0,
            azimuth: 0.0,
            elevation: 0.3,
            min_elevation: -PI / 2.0 + 0.1,
            max_elevation: PI / 2.0 - 0.1,
            min_distance: 2.0,
            max_distance: 30.0,
            auto_rotate: true,
            auto_rotate_speed: 0.1,
        };
        camera.update_position();
        camera
    }

    /// Update camera position based on orbit parameters
    pub fn update_position(&mut self) {
        let cos_elev = self.elevation.cos();
        let sin_elev = self.elevation.sin();
        let cos_azim = self.azimuth.cos();
        let sin_azim = self.azimuth.sin();

        self.position = Vec3::new(
            self.target.x + self.distance * cos_elev * sin_azim,
            self.target.y + self.distance * sin_elev,
            self.target.z + self.distance * cos_elev * cos_azim,
        );
    }

    /// Rotate camera around target
    pub fn orbit(&mut self, delta_azimuth: f32, delta_elevation: f32) {
        self.azimuth += delta_azimuth;
        self.elevation = (self.elevation + delta_elevation)
            .clamp(self.min_elevation, self.max_elevation);
        self.update_position();
    }

    /// Zoom camera in/out
    pub fn zoom(&mut self, delta: f32) {
        self.distance = (self.distance - delta)
            .clamp(self.min_distance, self.max_distance);
        self.update_position();
    }

    /// Pan camera target
    pub fn pan(&mut self, delta_x: f32, delta_y: f32) {
        let forward = (self.target - self.position).normalize();
        let right = forward.cross(&self.up).normalize();
        let up = right.cross(&forward);

        self.target = self.target + right * delta_x + up * delta_y;
        self.update_position();
    }

    /// Update auto-rotation
    pub fn update(&mut self, dt: f32) {
        if self.auto_rotate {
            self.azimuth += self.auto_rotate_speed * dt;
            self.update_position();
        }
    }

    /// Get view matrix
    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at(&self.position, &self.target, &self.up)
    }

    /// Get projection matrix
    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective(self.fov, self.aspect, self.near, self.far)
    }

    /// Set aspect ratio (call on resize)
    pub fn set_aspect(&mut self, aspect: f32) {
        self.aspect = aspect;
    }
}

/// Input state for camera controls
pub struct CameraInput {
    pub is_dragging: bool,
    pub last_x: f32,
    pub last_y: f32,
    pub rotate_sensitivity: f32,
    pub zoom_sensitivity: f32,
    pub pan_sensitivity: f32,
}

impl CameraInput {
    pub fn new() -> Self {
        CameraInput {
            is_dragging: false,
            last_x: 0.0,
            last_y: 0.0,
            rotate_sensitivity: 0.005,
            zoom_sensitivity: 0.5,
            pan_sensitivity: 0.01,
        }
    }

    pub fn on_mouse_down(&mut self, x: f32, y: f32) {
        self.is_dragging = true;
        self.last_x = x;
        self.last_y = y;
    }

    pub fn on_mouse_up(&mut self) {
        self.is_dragging = false;
    }

    pub fn on_mouse_move(&mut self, x: f32, y: f32, camera: &mut Camera, shift_held: bool) {
        if !self.is_dragging {
            return;
        }

        let dx = x - self.last_x;
        let dy = y - self.last_y;

        if shift_held {
            // Pan
            camera.pan(-dx * self.pan_sensitivity, dy * self.pan_sensitivity);
        } else {
            // Rotate
            camera.orbit(-dx * self.rotate_sensitivity, -dy * self.rotate_sensitivity);
            camera.auto_rotate = false;
        }

        self.last_x = x;
        self.last_y = y;
    }

    pub fn on_wheel(&mut self, delta: f32, camera: &mut Camera) {
        camera.zoom(delta * self.zoom_sensitivity);
    }
}
