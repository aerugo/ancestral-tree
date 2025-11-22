use web_sys::WebGl2RenderingContext as GL;
use crate::render::RenderPipeline;

/// Bloom/glow post-processing effect
pub struct GlowEffect {
    pub intensity: f32,
    pub blur_passes: u32,
}

impl GlowEffect {
    pub fn new() -> Self {
        GlowEffect {
            intensity: 1.5,
            blur_passes: 2,
        }
    }

    /// Apply glow effect using ping-pong blur
    pub fn apply(
        &self,
        gl: &GL,
        pipeline: &mut RenderPipeline,
        source_texture: &web_sys::WebGlTexture,
    ) {
        // Horizontal blur pass
        gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&pipeline.glow_fbo_h));
        gl.viewport(0, 0, (pipeline.width / 2) as i32, (pipeline.height / 2) as i32);
        gl.clear(GL::COLOR_BUFFER_BIT);

        pipeline.glow_shader.use_program(gl);
        pipeline.glow_shader.set_uniform_vec3(gl, "u_direction", 1.0, 0.0, 0.0);
        pipeline.glow_shader.set_uniform_float(gl, "u_resolution", (pipeline.width / 2) as f32);
        pipeline.glow_shader.set_uniform_int(gl, "u_texture", 0);

        gl.active_texture(GL::TEXTURE0);
        gl.bind_texture(GL::TEXTURE_2D, Some(source_texture));

        gl.disable(GL::DEPTH_TEST);
        pipeline.fullscreen_quad.draw(gl);

        // Vertical blur pass
        gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&pipeline.glow_fbo_v));
        gl.clear(GL::COLOR_BUFFER_BIT);

        pipeline.glow_shader.set_uniform_vec3(gl, "u_direction", 0.0, 1.0, 0.0);
        pipeline.glow_shader.set_uniform_float(gl, "u_resolution", (pipeline.height / 2) as f32);

        gl.bind_texture(GL::TEXTURE_2D, Some(&pipeline.glow_texture_h));
        pipeline.fullscreen_quad.draw(gl);

        // Additional blur passes for more glow
        for _ in 1..self.blur_passes {
            // Horizontal
            gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&pipeline.glow_fbo_h));
            pipeline.glow_shader.set_uniform_vec3(gl, "u_direction", 1.0, 0.0, 0.0);
            gl.bind_texture(GL::TEXTURE_2D, Some(&pipeline.glow_texture_v));
            pipeline.fullscreen_quad.draw(gl);

            // Vertical
            gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&pipeline.glow_fbo_v));
            pipeline.glow_shader.set_uniform_vec3(gl, "u_direction", 0.0, 1.0, 0.0);
            gl.bind_texture(GL::TEXTURE_2D, Some(&pipeline.glow_texture_h));
            pipeline.fullscreen_quad.draw(gl);
        }

        gl.enable(GL::DEPTH_TEST);
    }
}

/// Render settings for the ethereal visual style
pub struct EtherealStyle {
    /// Background color (dark with subtle blue)
    pub background: [f32; 4],

    /// Ambient fog color
    pub fog_color: [f32; 3],

    /// Fog density
    pub fog_density: f32,

    /// Overall scene brightness
    pub exposure: f32,

    /// Color saturation (0-2)
    pub saturation: f32,

    /// Vignette strength
    pub vignette: f32,
}

impl Default for EtherealStyle {
    fn default() -> Self {
        EtherealStyle {
            background: [0.02, 0.02, 0.05, 1.0], // Very dark blue-black
            fog_color: [0.05, 0.08, 0.12],
            fog_density: 0.02,
            exposure: 1.0,
            saturation: 1.1,
            vignette: 0.4,
        }
    }
}

impl EtherealStyle {
    /// Create a more mystical variant
    pub fn mystical() -> Self {
        EtherealStyle {
            background: [0.01, 0.02, 0.04, 1.0],
            fog_color: [0.03, 0.05, 0.1],
            fog_density: 0.03,
            exposure: 1.2,
            saturation: 1.2,
            vignette: 0.5,
        }
    }

    /// Create a warmer forest variant
    pub fn forest() -> Self {
        EtherealStyle {
            background: [0.02, 0.03, 0.02, 1.0],
            fog_color: [0.04, 0.06, 0.03],
            fog_density: 0.025,
            exposure: 0.9,
            saturation: 1.0,
            vignette: 0.35,
        }
    }
}
