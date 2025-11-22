use web_sys::{WebGl2RenderingContext as GL, WebGlBuffer, WebGlVertexArrayObject};
use crate::math::{Vec3, PI, TAU};
use crate::tree::BranchData;

pub struct Mesh {
    pub vao: WebGlVertexArrayObject,
    pub vertex_buffer: WebGlBuffer,
    pub index_buffer: WebGlBuffer,
    pub vertex_count: i32,
    pub index_count: i32,
}

impl Mesh {
    pub fn draw(&self, gl: &GL) {
        gl.bind_vertex_array(Some(&self.vao));
        gl.draw_elements_with_i32(GL::TRIANGLES, self.index_count, GL::UNSIGNED_SHORT, 0);
    }

    pub fn draw_points(&self, gl: &GL, count: i32) {
        gl.bind_vertex_array(Some(&self.vao));
        gl.draw_arrays(GL::POINTS, 0, count);
    }
}

pub struct MeshBuilder {
    positions: Vec<f32>,
    normals: Vec<f32>,
    uvs: Vec<f32>,
    depths: Vec<f32>,
    indices: Vec<u16>,
}

impl MeshBuilder {
    pub fn new() -> Self {
        MeshBuilder {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            depths: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.positions.clear();
        self.normals.clear();
        self.uvs.clear();
        self.depths.clear();
        self.indices.clear();
    }

    /// Add a branch segment as a tapered cylinder
    pub fn add_branch(&mut self, branch: &BranchData, segments: u32, radial_segments: u32) {
        if branch.growth < 0.01 {
            return;
        }

        let base_index = (self.positions.len() / 3) as u16;

        // Calculate animated end based on growth
        let animated_end = branch.start + (branch.end - branch.start) * branch.growth;
        let animated_length = branch.length * branch.growth;

        // Create local coordinate system for the branch
        let up = (animated_end - branch.start).normalize();
        let right = if up.dot(&Vec3::UP).abs() > 0.99 {
            up.cross(&Vec3::RIGHT).normalize()
        } else {
            up.cross(&Vec3::UP).normalize()
        };
        let forward = up.cross(&right).normalize();

        // Generate vertices along the branch
        for seg in 0..=segments {
            let t = seg as f32 / segments as f32;
            let y = t * animated_length;

            // Position along branch
            let center = branch.start + up * y;

            // Interpolate radius (tapered)
            let radius = branch.start_thickness * (1.0 - t) + branch.end_thickness * t;
            let radius = radius * (0.5 + 0.5 * branch.growth.sqrt()); // Growth affects thickness

            // Generate ring of vertices
            for rad in 0..radial_segments {
                let angle = (rad as f32 / radial_segments as f32) * TAU;
                let (sin_a, cos_a) = angle.sin_cos();

                // Local offset from center
                let offset = right * cos_a * radius + forward * sin_a * radius;
                let pos = center + offset;

                // Normal points outward
                let normal = (right * cos_a + forward * sin_a).normalize();

                // UV coordinates
                let u = rad as f32 / radial_segments as f32;
                let v = t;

                self.positions.extend_from_slice(&pos.to_array());
                self.normals.extend_from_slice(&normal.to_array());
                self.uvs.extend_from_slice(&[u, v]);
                self.depths.push(branch.depth as f32);
            }
        }

        // Generate indices for triangles
        for seg in 0..segments {
            for rad in 0..radial_segments {
                let current = base_index + seg as u16 * radial_segments as u16 + rad as u16;
                let next_rad = base_index + seg as u16 * radial_segments as u16
                    + ((rad + 1) % radial_segments) as u16;
                let next_seg = current + radial_segments as u16;
                let next_both = next_rad + radial_segments as u16;

                // Two triangles per quad
                self.indices.extend_from_slice(&[current, next_seg, next_rad]);
                self.indices.extend_from_slice(&[next_rad, next_seg, next_both]);
            }
        }
    }

    /// Add a leaf/endpoint sphere
    pub fn add_leaf(&mut self, position: Vec3, radius: f32, depth: f32) {
        let base_index = (self.positions.len() / 3) as u16;
        let lat_segments = 6u32;
        let lon_segments = 8u32;

        // Generate sphere vertices
        for lat in 0..=lat_segments {
            let theta = (lat as f32 / lat_segments as f32) * PI;
            let sin_theta = theta.sin();
            let cos_theta = theta.cos();

            for lon in 0..=lon_segments {
                let phi = (lon as f32 / lon_segments as f32) * TAU;
                let sin_phi = phi.sin();
                let cos_phi = phi.cos();

                let x = cos_phi * sin_theta;
                let y = cos_theta;
                let z = sin_phi * sin_theta;

                let pos = position + Vec3::new(x, y, z) * radius;
                let normal = Vec3::new(x, y, z);

                let u = lon as f32 / lon_segments as f32;
                let v = lat as f32 / lat_segments as f32;

                self.positions.extend_from_slice(&pos.to_array());
                self.normals.extend_from_slice(&normal.to_array());
                self.uvs.extend_from_slice(&[u, v]);
                self.depths.push(depth);
            }
        }

        // Generate sphere indices
        for lat in 0..lat_segments {
            for lon in 0..lon_segments {
                let current = base_index + lat as u16 * (lon_segments + 1) as u16 + lon as u16;
                let next_lon = current + 1;
                let next_lat = current + (lon_segments + 1) as u16;
                let next_both = next_lat + 1;

                if lat != 0 {
                    self.indices.extend_from_slice(&[current, next_lat, next_lon]);
                }
                if lat != lat_segments - 1 {
                    self.indices.extend_from_slice(&[next_lon, next_lat, next_both]);
                }
            }
        }
    }

    /// Build the mesh from accumulated geometry
    pub fn build(&self, gl: &GL) -> Result<Mesh, String> {
        let vao = gl.create_vertex_array().ok_or("Failed to create VAO")?;
        gl.bind_vertex_array(Some(&vao));

        // Create and populate vertex buffer (interleaved data)
        let vertex_buffer = gl.create_buffer().ok_or("Failed to create vertex buffer")?;
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&vertex_buffer));

        // Interleave vertex data: pos(3) + normal(3) + uv(2) + depth(1) = 9 floats per vertex
        let vertex_count = self.positions.len() / 3;
        let mut interleaved = Vec::with_capacity(vertex_count * 9);

        for i in 0..vertex_count {
            interleaved.push(self.positions[i * 3]);
            interleaved.push(self.positions[i * 3 + 1]);
            interleaved.push(self.positions[i * 3 + 2]);
            interleaved.push(self.normals[i * 3]);
            interleaved.push(self.normals[i * 3 + 1]);
            interleaved.push(self.normals[i * 3 + 2]);
            interleaved.push(self.uvs[i * 2]);
            interleaved.push(self.uvs[i * 2 + 1]);
            interleaved.push(self.depths[i]);
        }

        unsafe {
            let array = js_sys::Float32Array::view(&interleaved);
            gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &array, GL::DYNAMIC_DRAW);
        }

        let stride = 9 * 4; // 9 floats * 4 bytes

        // Position attribute (location 0)
        gl.vertex_attrib_pointer_with_i32(0, 3, GL::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(0);

        // Normal attribute (location 1)
        gl.vertex_attrib_pointer_with_i32(1, 3, GL::FLOAT, false, stride, 3 * 4);
        gl.enable_vertex_attrib_array(1);

        // UV attribute (location 2)
        gl.vertex_attrib_pointer_with_i32(2, 2, GL::FLOAT, false, stride, 6 * 4);
        gl.enable_vertex_attrib_array(2);

        // Depth attribute (location 3)
        gl.vertex_attrib_pointer_with_i32(3, 1, GL::FLOAT, false, stride, 8 * 4);
        gl.enable_vertex_attrib_array(3);

        // Create and populate index buffer
        let index_buffer = gl.create_buffer().ok_or("Failed to create index buffer")?;
        gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, Some(&index_buffer));

        unsafe {
            let array = js_sys::Uint16Array::view(&self.indices);
            gl.buffer_data_with_array_buffer_view(GL::ELEMENT_ARRAY_BUFFER, &array, GL::DYNAMIC_DRAW);
        }

        gl.bind_vertex_array(None);

        Ok(Mesh {
            vao,
            vertex_buffer,
            index_buffer,
            vertex_count: vertex_count as i32,
            index_count: self.indices.len() as i32,
        })
    }
}

/// Create a full-screen quad for post-processing
pub fn create_fullscreen_quad(gl: &GL) -> Result<Mesh, String> {
    let vao = gl.create_vertex_array().ok_or("Failed to create VAO")?;
    gl.bind_vertex_array(Some(&vao));

    let vertices: [f32; 16] = [
        // Position (2) + UV (2)
        -1.0, -1.0, 0.0, 0.0,
        1.0, -1.0, 1.0, 0.0,
        1.0, 1.0, 1.0, 1.0,
        -1.0, 1.0, 0.0, 1.0,
    ];

    let indices: [u16; 6] = [0, 1, 2, 0, 2, 3];

    let vertex_buffer = gl.create_buffer().ok_or("Failed to create buffer")?;
    gl.bind_buffer(GL::ARRAY_BUFFER, Some(&vertex_buffer));

    unsafe {
        let array = js_sys::Float32Array::view(&vertices);
        gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &array, GL::STATIC_DRAW);
    }

    // Position
    gl.vertex_attrib_pointer_with_i32(0, 2, GL::FLOAT, false, 16, 0);
    gl.enable_vertex_attrib_array(0);

    // UV
    gl.vertex_attrib_pointer_with_i32(1, 2, GL::FLOAT, false, 16, 8);
    gl.enable_vertex_attrib_array(1);

    let index_buffer = gl.create_buffer().ok_or("Failed to create index buffer")?;
    gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, Some(&index_buffer));

    unsafe {
        let array = js_sys::Uint16Array::view(&indices);
        gl.buffer_data_with_array_buffer_view(GL::ELEMENT_ARRAY_BUFFER, &array, GL::STATIC_DRAW);
    }

    gl.bind_vertex_array(None);

    Ok(Mesh {
        vao,
        vertex_buffer,
        index_buffer,
        vertex_count: 4,
        index_count: 6,
    })
}
