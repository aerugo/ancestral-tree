use web_sys::{WebGl2RenderingContext as GL, WebGlProgram, WebGlShader, WebGlUniformLocation};
use std::collections::HashMap;

pub struct ShaderProgram {
    pub program: WebGlProgram,
    uniforms: HashMap<String, WebGlUniformLocation>,
}

impl ShaderProgram {
    pub fn new(gl: &GL, vertex_src: &str, fragment_src: &str) -> Result<Self, String> {
        let vertex_shader = Self::compile_shader(gl, GL::VERTEX_SHADER, vertex_src)?;
        let fragment_shader = Self::compile_shader(gl, GL::FRAGMENT_SHADER, fragment_src)?;

        let program = gl.create_program().ok_or("Failed to create program")?;
        gl.attach_shader(&program, &vertex_shader);
        gl.attach_shader(&program, &fragment_shader);
        gl.link_program(&program);

        if !gl.get_program_parameter(&program, GL::LINK_STATUS).as_bool().unwrap_or(false) {
            let log = gl.get_program_info_log(&program).unwrap_or_default();
            return Err(format!("Program link failed: {}", log));
        }

        // Clean up shaders
        gl.delete_shader(Some(&vertex_shader));
        gl.delete_shader(Some(&fragment_shader));

        Ok(ShaderProgram {
            program,
            uniforms: HashMap::new(),
        })
    }

    fn compile_shader(gl: &GL, shader_type: u32, source: &str) -> Result<WebGlShader, String> {
        let shader = gl.create_shader(shader_type).ok_or("Failed to create shader")?;
        gl.shader_source(&shader, source);
        gl.compile_shader(&shader);

        if !gl.get_shader_parameter(&shader, GL::COMPILE_STATUS).as_bool().unwrap_or(false) {
            let log = gl.get_shader_info_log(&shader).unwrap_or_default();
            let type_name = if shader_type == GL::VERTEX_SHADER { "vertex" } else { "fragment" };
            return Err(format!("{} shader compile failed: {}", type_name, log));
        }

        Ok(shader)
    }

    pub fn use_program(&self, gl: &GL) {
        gl.use_program(Some(&self.program));
    }

    pub fn get_uniform_location(&mut self, gl: &GL, name: &str) -> Option<&WebGlUniformLocation> {
        if !self.uniforms.contains_key(name) {
            if let Some(loc) = gl.get_uniform_location(&self.program, name) {
                self.uniforms.insert(name.to_string(), loc);
            }
        }
        self.uniforms.get(name)
    }

    pub fn set_uniform_mat4(&mut self, gl: &GL, name: &str, data: &[f32; 16]) {
        if let Some(loc) = self.get_uniform_location(gl, name) {
            gl.uniform_matrix4fv_with_f32_array(Some(loc), false, data);
        }
    }

    pub fn set_uniform_vec3(&mut self, gl: &GL, name: &str, x: f32, y: f32, z: f32) {
        if let Some(loc) = self.get_uniform_location(gl, name) {
            gl.uniform3f(Some(loc), x, y, z);
        }
    }

    pub fn set_uniform_vec4(&mut self, gl: &GL, name: &str, x: f32, y: f32, z: f32, w: f32) {
        if let Some(loc) = self.get_uniform_location(gl, name) {
            gl.uniform4f(Some(loc), x, y, z, w);
        }
    }

    pub fn set_uniform_float(&mut self, gl: &GL, name: &str, value: f32) {
        if let Some(loc) = self.get_uniform_location(gl, name) {
            gl.uniform1f(Some(loc), value);
        }
    }

    pub fn set_uniform_int(&mut self, gl: &GL, name: &str, value: i32) {
        if let Some(loc) = self.get_uniform_location(gl, name) {
            gl.uniform1i(Some(loc), value);
        }
    }

    pub fn get_attrib_location(&self, gl: &GL, name: &str) -> i32 {
        gl.get_attrib_location(&self.program, name)
    }
}

// Shader source code
pub const BRANCH_VERTEX_SHADER: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_position;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;
layout(location = 3) in float a_depth;

uniform mat4 u_projection;
uniform mat4 u_view;
uniform mat4 u_model;
uniform float u_time;

out vec3 v_position;
out vec3 v_normal;
out vec2 v_uv;
out float v_depth;
out vec3 v_world_pos;

void main() {
    vec4 world_pos = u_model * vec4(a_position, 1.0);
    v_world_pos = world_pos.xyz;

    gl_Position = u_projection * u_view * world_pos;

    v_position = a_position;
    v_normal = mat3(u_model) * a_normal;
    v_uv = a_uv;
    v_depth = a_depth;
}
"#;

pub const BRANCH_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;

in vec3 v_position;
in vec3 v_normal;
in vec2 v_uv;
in float v_depth;
in vec3 v_world_pos;

uniform vec3 u_branch_color;
uniform vec3 u_glow_color;
uniform float u_glow_intensity;
uniform float u_time;
uniform vec3 u_camera_pos;

out vec4 frag_color;

// Simplex noise for organic variation
float hash(vec3 p) {
    p = fract(p * 0.3183099 + 0.1);
    p *= 17.0;
    return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}

float noise(vec3 p) {
    vec3 i = floor(p);
    vec3 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);

    return mix(
        mix(mix(hash(i + vec3(0,0,0)), hash(i + vec3(1,0,0)), f.x),
            mix(hash(i + vec3(0,1,0)), hash(i + vec3(1,1,0)), f.x), f.y),
        mix(mix(hash(i + vec3(0,0,1)), hash(i + vec3(1,0,1)), f.x),
            mix(hash(i + vec3(0,1,1)), hash(i + vec3(1,1,1)), f.x), f.y), f.z);
}

void main() {
    vec3 normal = normalize(v_normal);
    vec3 view_dir = normalize(u_camera_pos - v_world_pos);

    // Base branch color with depth variation
    float depth_factor = exp(-v_depth * 0.15);
    vec3 base_color = u_branch_color * (0.5 + 0.5 * depth_factor);

    // Basic lighting
    vec3 light_dir = normalize(vec3(0.5, 1.0, 0.3));
    float ndotl = max(dot(normal, light_dir), 0.0);
    float ambient = 0.3;
    float diffuse = ndotl * 0.5;

    // Rim lighting for ethereal effect
    float rim = 1.0 - max(dot(view_dir, normal), 0.0);
    rim = pow(rim, 3.0);

    // Bioluminescent glow
    float glow_noise = noise(v_world_pos * 2.0 + u_time * 0.3);
    float pulse = 0.5 + 0.5 * sin(u_time * 2.0 + v_depth * 0.5);
    float glow_factor = (0.3 + 0.2 * glow_noise + 0.1 * pulse) * u_glow_intensity;

    // Vein-like glow patterns along the branch
    float vein = sin(v_uv.y * 20.0 + u_time) * 0.5 + 0.5;
    vein *= sin(v_uv.x * 3.14159) * 0.5 + 0.5;
    glow_factor += vein * 0.3 * depth_factor;

    // Combine colors
    vec3 lit_color = base_color * (ambient + diffuse);
    vec3 glow = u_glow_color * glow_factor;
    vec3 rim_color = u_glow_color * rim * 0.5;

    vec3 final_color = lit_color + glow + rim_color;

    // Subtle alpha for depth
    float alpha = 0.85 + 0.15 * depth_factor;

    frag_color = vec4(final_color, alpha);
}
"#;

pub const FIREFLY_VERTEX_SHADER: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_position;
layout(location = 1) in vec3 a_velocity;
layout(location = 2) in float a_phase;
layout(location = 3) in float a_size;

uniform mat4 u_projection;
uniform mat4 u_view;
uniform float u_time;

out float v_intensity;
out float v_size;

void main() {
    // Animate position with subtle movement
    vec3 pos = a_position;
    pos.x += sin(u_time * 0.5 + a_phase) * 0.3;
    pos.y += sin(u_time * 0.3 + a_phase * 1.5) * 0.2;
    pos.z += cos(u_time * 0.4 + a_phase * 0.7) * 0.3;

    vec4 view_pos = u_view * vec4(pos, 1.0);
    gl_Position = u_projection * view_pos;

    // Pulsing intensity
    v_intensity = 0.5 + 0.5 * sin(u_time * 3.0 + a_phase * 6.28318);
    v_intensity *= v_intensity; // Square for sharper pulse

    // Size attenuation with distance
    float dist = length(view_pos.xyz);
    v_size = a_size * (100.0 / dist);
    gl_PointSize = v_size;
}
"#;

pub const FIREFLY_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;

in float v_intensity;
in float v_size;

uniform vec3 u_firefly_color;

out vec4 frag_color;

void main() {
    // Circular point with soft falloff
    vec2 coord = gl_PointCoord - vec2(0.5);
    float dist = length(coord);

    if (dist > 0.5) {
        discard;
    }

    // Soft glow falloff
    float alpha = 1.0 - smoothstep(0.0, 0.5, dist);
    alpha *= alpha;
    alpha *= v_intensity;

    // Core is brighter
    float core = 1.0 - smoothstep(0.0, 0.15, dist);
    vec3 color = u_firefly_color + vec3(core * 0.5);

    frag_color = vec4(color, alpha * 0.8);
}
"#;

pub const GLOW_VERTEX_SHADER: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec2 a_position;
layout(location = 1) in vec2 a_uv;

out vec2 v_uv;

void main() {
    gl_Position = vec4(a_position, 0.0, 1.0);
    v_uv = a_uv;
}
"#;

pub const GLOW_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;

uniform sampler2D u_texture;
uniform vec2 u_direction;
uniform float u_resolution;

out vec4 frag_color;

void main() {
    vec4 color = vec4(0.0);
    float total = 0.0;

    // 9-tap Gaussian blur
    float weights[9];
    weights[0] = 0.0162162162;
    weights[1] = 0.0540540541;
    weights[2] = 0.1216216216;
    weights[3] = 0.1945945946;
    weights[4] = 0.2270270270;
    weights[5] = 0.1945945946;
    weights[6] = 0.1216216216;
    weights[7] = 0.0540540541;
    weights[8] = 0.0162162162;

    for (int i = -4; i <= 4; i++) {
        vec2 offset = u_direction * float(i) / u_resolution;
        color += texture(u_texture, v_uv + offset) * weights[i + 4];
    }

    frag_color = color;
}
"#;

pub const COMPOSITE_VERTEX_SHADER: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec2 a_position;
layout(location = 1) in vec2 a_uv;

out vec2 v_uv;

void main() {
    gl_Position = vec4(a_position, 0.0, 1.0);
    v_uv = a_uv;
}
"#;

pub const COMPOSITE_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;

uniform sampler2D u_scene;
uniform sampler2D u_glow;
uniform float u_glow_strength;
uniform float u_time;

out vec4 frag_color;

void main() {
    vec4 scene = texture(u_scene, v_uv);
    vec4 glow = texture(u_glow, v_uv);

    // Add glow
    vec3 color = scene.rgb + glow.rgb * u_glow_strength;

    // Subtle vignette
    vec2 uv = v_uv * 2.0 - 1.0;
    float vignette = 1.0 - dot(uv, uv) * 0.3;
    color *= vignette;

    // Color grading for ethereal look
    color = pow(color, vec3(0.95));

    frag_color = vec4(color, 1.0);
}
"#;
