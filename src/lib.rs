use wasm_bindgen::prelude::*;
use web_sys::WebGl2RenderingContext as GL;

pub mod math;
pub mod tree;
pub mod render;
pub mod effects;

use math::{Mat4, PI};
use tree::{AncestralTree, TreeParams};
use render::{RenderContext, RenderPipeline, Camera, camera::CameraInput};
use effects::{FireflySystem, glow::{GlowEffect, EtherealStyle}};

// Console logging macro
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format!($($t)*)))
}

/// The main engine state
#[wasm_bindgen]
pub struct AncestralTreeEngine {
    context: RenderContext,
    pipeline: RenderPipeline,
    tree: AncestralTree,
    camera: Camera,
    camera_input: CameraInput,
    fireflies: FireflySystem,
    glow_effect: GlowEffect,
    style: EtherealStyle,
    time: f32,
    last_time: f32,
    is_running: bool,
}

#[wasm_bindgen]
impl AncestralTreeEngine {
    /// Create a new engine instance
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<AncestralTreeEngine, JsValue> {
        // Set up panic hook for better error messages
        #[cfg(feature = "console_error_panic_hook")]
        console_error_panic_hook::set_once();

        console_log!("Initializing Ancestral Tree Engine...");

        let context = RenderContext::new(canvas_id)
            .map_err(|e| JsValue::from_str(&e))?;

        let pipeline = RenderPipeline::new(&context)
            .map_err(|e| JsValue::from_str(&e))?;

        let params = TreeParams::ethereal();
        let mut tree = AncestralTree::new(params.clone());
        tree.generate_sample(params.max_depth);

        let camera = Camera::new(context.aspect_ratio());

        let mut fireflies = FireflySystem::new(100);
        fireflies.generate(6.0, 3.0);
        fireflies.init_buffers(&context.gl)
            .map_err(|e| JsValue::from_str(&e))?;

        console_log!("Engine initialized successfully!");
        console_log!("Tree nodes: {}", tree.node_count());

        Ok(AncestralTreeEngine {
            context,
            pipeline,
            tree,
            camera,
            camera_input: CameraInput::new(),
            fireflies,
            glow_effect: GlowEffect::new(),
            style: EtherealStyle::default(),
            time: 0.0,
            last_time: 0.0,
            is_running: true,
        })
    }

    /// Resize the canvas
    pub fn resize(&mut self, width: u32, height: u32) {
        self.context.resize(width, height);
        self.camera.set_aspect(self.context.aspect_ratio());
        let _ = self.pipeline.resize(&self.context.gl, width, height);
    }

    /// Main update and render loop
    pub fn update(&mut self, timestamp: f32) {
        if !self.is_running {
            return;
        }

        // Calculate delta time (timestamp is in milliseconds)
        let time_seconds = timestamp / 1000.0;
        let dt = if self.last_time == 0.0 {
            0.016 // Assume 60fps for first frame
        } else {
            (time_seconds - self.last_time).min(0.1) // Cap delta time
        };
        self.last_time = time_seconds;
        self.time += dt;

        // Update tree growth
        self.tree.update(dt);

        // Update camera
        self.camera.update(dt);

        // Update fireflies
        self.fireflies.update(dt, self.time);
        self.fireflies.upload_data(&self.context.gl);

        // Rebuild tree mesh
        if let Err(e) = self.pipeline.update_tree_mesh(&self.context.gl, &self.tree) {
            console_log!("Failed to update tree mesh: {}", e);
        }

        // Render
        self.render();
    }

    fn render(&mut self) {
        let gl = &self.context.gl;

        // === Pass 1: Render scene to framebuffer ===
        gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&self.pipeline.scene_fbo));
        gl.viewport(0, 0, self.context.width as i32, self.context.height as i32);
        self.context.clear(
            self.style.background[0],
            self.style.background[1],
            self.style.background[2],
            self.style.background[3],
        );

        let view_matrix = self.camera.view_matrix();
        let projection_matrix = self.camera.projection_matrix();
        let model_matrix = Mat4::identity();

        // Draw tree branches
        if let Some(ref mesh) = self.pipeline.tree_mesh {
            self.pipeline.branch_shader.use_program(gl);
            self.pipeline.branch_shader.set_uniform_mat4(gl, "u_projection", projection_matrix.as_slice());
            self.pipeline.branch_shader.set_uniform_mat4(gl, "u_view", view_matrix.as_slice());
            self.pipeline.branch_shader.set_uniform_mat4(gl, "u_model", model_matrix.as_slice());
            self.pipeline.branch_shader.set_uniform_float(gl, "u_time", self.time);
            self.pipeline.branch_shader.set_uniform_vec3(
                gl, "u_branch_color",
                self.tree.params.branch_color[0],
                self.tree.params.branch_color[1],
                self.tree.params.branch_color[2],
            );
            self.pipeline.branch_shader.set_uniform_vec3(
                gl, "u_glow_color",
                self.tree.params.glow_color[0],
                self.tree.params.glow_color[1],
                self.tree.params.glow_color[2],
            );
            self.pipeline.branch_shader.set_uniform_float(gl, "u_glow_intensity", self.tree.params.glow_intensity);
            self.pipeline.branch_shader.set_uniform_vec3(
                gl, "u_camera_pos",
                self.camera.position.x,
                self.camera.position.y,
                self.camera.position.z,
            );

            mesh.draw(gl);
        }

        // Draw fireflies
        gl.disable(GL::DEPTH_TEST);
        gl.blend_func(GL::SRC_ALPHA, GL::ONE); // Additive blending for glow

        self.pipeline.firefly_shader.use_program(gl);
        self.pipeline.firefly_shader.set_uniform_mat4(gl, "u_projection", projection_matrix.as_slice());
        self.pipeline.firefly_shader.set_uniform_mat4(gl, "u_view", view_matrix.as_slice());
        self.pipeline.firefly_shader.set_uniform_float(gl, "u_time", self.time);
        self.pipeline.firefly_shader.set_uniform_vec3(
            gl, "u_firefly_color",
            self.fireflies.color[0],
            self.fireflies.color[1],
            self.fireflies.color[2],
        );

        self.fireflies.draw(gl);

        gl.enable(GL::DEPTH_TEST);
        gl.blend_func(GL::SRC_ALPHA, GL::ONE_MINUS_SRC_ALPHA);

        // === Pass 2: Apply glow effect ===
        let scene_texture = self.pipeline.scene_texture.clone();
        self.glow_effect.apply(gl, &mut self.pipeline, &scene_texture);

        // === Pass 3: Composite to screen ===
        gl.bind_framebuffer(GL::FRAMEBUFFER, None);
        gl.viewport(0, 0, self.context.width as i32, self.context.height as i32);
        gl.clear(GL::COLOR_BUFFER_BIT);

        gl.disable(GL::DEPTH_TEST);

        self.pipeline.composite_shader.use_program(gl);
        self.pipeline.composite_shader.set_uniform_int(gl, "u_scene", 0);
        self.pipeline.composite_shader.set_uniform_int(gl, "u_glow", 1);
        self.pipeline.composite_shader.set_uniform_float(gl, "u_glow_strength", self.glow_effect.intensity);
        self.pipeline.composite_shader.set_uniform_float(gl, "u_time", self.time);

        gl.active_texture(GL::TEXTURE0);
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.pipeline.scene_texture));

        gl.active_texture(GL::TEXTURE1);
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.pipeline.glow_texture_v));

        self.pipeline.fullscreen_quad.draw(gl);

        gl.enable(GL::DEPTH_TEST);
    }

    // === Input handlers ===

    pub fn on_mouse_down(&mut self, x: f32, y: f32) {
        self.camera_input.on_mouse_down(x, y);
    }

    pub fn on_mouse_up(&mut self) {
        self.camera_input.on_mouse_up();
    }

    pub fn on_mouse_move(&mut self, x: f32, y: f32, shift_held: bool) {
        self.camera_input.on_mouse_move(x, y, &mut self.camera, shift_held);
    }

    pub fn on_wheel(&mut self, delta: f32) {
        self.camera_input.on_wheel(delta, &mut self.camera);
    }

    // === Parameter setters ===

    /// Set maximum tree depth
    pub fn set_max_depth(&mut self, depth: u32) {
        let depth = depth.clamp(1, 10);
        self.tree.params.max_depth = depth;
        self.tree.generate_sample(depth);
        self.tree.time = 0.0;
    }

    /// Set branch angle in degrees
    pub fn set_branch_angle(&mut self, degrees: f32) {
        self.tree.params.branch_angle = degrees.clamp(10.0, 90.0) * PI / 180.0;
        self.regenerate_tree();
    }

    /// Set length decay factor
    pub fn set_length_decay(&mut self, decay: f32) {
        self.tree.params.length_decay = decay.clamp(0.3, 0.95);
        self.regenerate_tree();
    }

    /// Set thickness decay factor
    pub fn set_thickness_decay(&mut self, decay: f32) {
        self.tree.params.thickness_decay = decay.clamp(0.3, 0.95);
        self.regenerate_tree();
    }

    /// Set growth speed
    pub fn set_growth_speed(&mut self, speed: f32) {
        self.tree.params.growth_speed = speed.clamp(0.05, 2.0);
    }

    /// Set glow color (RGB 0-255)
    pub fn set_glow_color(&mut self, r: f32, g: f32, b: f32) {
        self.tree.params.glow_color = [r / 255.0, g / 255.0, b / 255.0];
    }

    /// Set glow intensity
    pub fn set_glow_intensity(&mut self, intensity: f32) {
        self.tree.params.glow_intensity = intensity.clamp(0.0, 3.0);
        self.glow_effect.intensity = intensity.clamp(0.0, 3.0);
    }

    /// Set firefly count
    pub fn set_firefly_count(&mut self, count: u32) {
        let count = count.clamp(0, 500) as usize;
        self.fireflies = FireflySystem::new(count);
        self.fireflies.generate(6.0, 3.0);
        let _ = self.fireflies.init_buffers(&self.context.gl);
    }

    /// Set firefly color (RGB 0-255)
    pub fn set_firefly_color(&mut self, r: f32, g: f32, b: f32) {
        self.fireflies.color = [r / 255.0, g / 255.0, b / 255.0];
    }

    /// Enable/disable auto-rotation
    pub fn set_auto_rotate(&mut self, enabled: bool) {
        self.camera.auto_rotate = enabled;
    }

    /// Set auto-rotation speed
    pub fn set_auto_rotate_speed(&mut self, speed: f32) {
        self.camera.auto_rotate_speed = speed.clamp(0.0, 1.0);
    }

    /// Reset tree to initial state
    pub fn reset_growth(&mut self) {
        self.tree.time = 0.0;
        self.tree.growth_progress = 0.0;
        self.regenerate_tree();
    }

    /// Use preset: Ethereal
    pub fn preset_ethereal(&mut self) {
        self.tree.params = TreeParams::ethereal();
        self.style = EtherealStyle::default();
        self.regenerate_tree();
    }

    /// Use preset: Elegant
    pub fn preset_elegant(&mut self) {
        self.tree.params = TreeParams::elegant();
        self.style = EtherealStyle::mystical();
        self.regenerate_tree();
    }

    /// Use preset: Dense
    pub fn preset_dense(&mut self) {
        self.tree.params = TreeParams::dense();
        self.style = EtherealStyle::forest();
        self.regenerate_tree();
    }

    fn regenerate_tree(&mut self) {
        let depth = self.tree.params.max_depth;
        self.tree.generate_sample(depth);
        self.tree.time = 0.0;
    }

    /// Get current growth progress (0-1)
    pub fn get_growth_progress(&self) -> f32 {
        self.tree.growth_progress
    }

    /// Get node count
    pub fn get_node_count(&self) -> usize {
        self.tree.node_count()
    }

    /// Pause/resume the simulation
    pub fn set_running(&mut self, running: bool) {
        self.is_running = running;
    }
}

/// Initialize panic hook for better error messages
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}
