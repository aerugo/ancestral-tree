use web_sys::{WebGl2RenderingContext as GL, WebGlBuffer, WebGlVertexArrayObject};
use crate::math::Vec3;

/// A single firefly particle
#[derive(Clone, Copy)]
pub struct Firefly {
    /// Current position
    pub position: Vec3,

    /// Movement velocity
    pub velocity: Vec3,

    /// Phase offset for animation
    pub phase: f32,

    /// Size of the firefly
    pub size: f32,

    /// Base position to orbit around
    pub anchor: Vec3,

    /// Orbit radius
    pub orbit_radius: f32,
}

/// System managing all fireflies
pub struct FireflySystem {
    pub fireflies: Vec<Firefly>,
    pub vao: Option<WebGlVertexArrayObject>,
    pub buffer: Option<WebGlBuffer>,
    pub color: [f32; 3],
    pub count: usize,
}

impl FireflySystem {
    pub fn new(count: usize) -> Self {
        FireflySystem {
            fireflies: Vec::with_capacity(count),
            vao: None,
            buffer: None,
            color: [1.0, 0.95, 0.6], // Warm yellow-white
            count,
        }
    }

    /// Generate fireflies around a tree
    pub fn generate(&mut self, tree_height: f32, tree_radius: f32) {
        self.fireflies.clear();

        let mut seed = 12345u32;
        let random = |s: &mut u32| -> f32 {
            *s = s.wrapping_mul(1103515245).wrapping_add(12345);
            *s as f32 / u32::MAX as f32
        };

        for _ in 0..self.count {
            // Random position around the tree
            let angle = random(&mut seed) * std::f32::consts::TAU;
            let height = random(&mut seed) * tree_height * 1.2;
            let radius = (random(&mut seed) * 0.5 + 0.5) * tree_radius * 2.0;

            let anchor = Vec3::new(
                angle.cos() * radius,
                height,
                angle.sin() * radius,
            );

            let firefly = Firefly {
                position: anchor,
                velocity: Vec3::new(
                    (random(&mut seed) - 0.5) * 0.1,
                    (random(&mut seed) - 0.5) * 0.05,
                    (random(&mut seed) - 0.5) * 0.1,
                ),
                phase: random(&mut seed) * std::f32::consts::TAU,
                size: random(&mut seed) * 15.0 + 10.0,
                anchor,
                orbit_radius: random(&mut seed) * 0.5 + 0.2,
            };

            self.fireflies.push(firefly);
        }
    }

    /// Update firefly positions
    pub fn update(&mut self, _dt: f32, time: f32) {
        for firefly in &mut self.fireflies {
            // Gentle floating motion
            let offset = Vec3::new(
                (time * 0.5 + firefly.phase).sin() * firefly.orbit_radius,
                (time * 0.3 + firefly.phase * 1.5).sin() * firefly.orbit_radius * 0.5,
                (time * 0.4 + firefly.phase * 0.7).cos() * firefly.orbit_radius,
            );

            firefly.position = firefly.anchor + offset;
        }
    }

    /// Initialize GPU buffers
    pub fn init_buffers(&mut self, gl: &GL) -> Result<(), String> {
        let vao = gl.create_vertex_array().ok_or("Failed to create VAO")?;
        gl.bind_vertex_array(Some(&vao));

        let buffer = gl.create_buffer().ok_or("Failed to create buffer")?;
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&buffer));

        self.vao = Some(vao);
        self.buffer = Some(buffer);

        self.upload_data(gl);

        // Position (location 0)
        gl.vertex_attrib_pointer_with_i32(0, 3, GL::FLOAT, false, 32, 0);
        gl.enable_vertex_attrib_array(0);

        // Velocity (location 1)
        gl.vertex_attrib_pointer_with_i32(1, 3, GL::FLOAT, false, 32, 12);
        gl.enable_vertex_attrib_array(1);

        // Phase (location 2)
        gl.vertex_attrib_pointer_with_i32(2, 1, GL::FLOAT, false, 32, 24);
        gl.enable_vertex_attrib_array(2);

        // Size (location 3)
        gl.vertex_attrib_pointer_with_i32(3, 1, GL::FLOAT, false, 32, 28);
        gl.enable_vertex_attrib_array(3);

        gl.bind_vertex_array(None);

        Ok(())
    }

    /// Upload firefly data to GPU
    pub fn upload_data(&self, gl: &GL) {
        if let Some(ref buffer) = self.buffer {
            // Pack data: position(3) + velocity(3) + phase(1) + size(1) = 8 floats per firefly
            let mut data = Vec::with_capacity(self.fireflies.len() * 8);

            for firefly in &self.fireflies {
                data.push(firefly.position.x);
                data.push(firefly.position.y);
                data.push(firefly.position.z);
                data.push(firefly.velocity.x);
                data.push(firefly.velocity.y);
                data.push(firefly.velocity.z);
                data.push(firefly.phase);
                data.push(firefly.size);
            }

            gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer));

            unsafe {
                let array = js_sys::Float32Array::view(&data);
                gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &array, GL::DYNAMIC_DRAW);
            }
        }
    }

    /// Draw fireflies
    pub fn draw(&self, gl: &GL) {
        if let Some(ref vao) = self.vao {
            gl.bind_vertex_array(Some(vao));
            gl.draw_arrays(GL::POINTS, 0, self.fireflies.len() as i32);
        }
    }
}
