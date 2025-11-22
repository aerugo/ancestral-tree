use web_sys::{WebGl2RenderingContext as GL, WebGlFramebuffer, WebGlTexture, WebGlRenderbuffer};
use super::{RenderContext, Mesh, MeshBuilder, mesh::create_fullscreen_quad};
use super::shaders::*;
use crate::tree::AncestralTree;

pub struct RenderPipeline {
    // Shaders
    pub branch_shader: ShaderProgram,
    pub firefly_shader: ShaderProgram,
    pub glow_shader: ShaderProgram,
    pub composite_shader: ShaderProgram,

    // Meshes
    pub tree_mesh: Option<Mesh>,
    pub firefly_mesh: Option<Mesh>,
    pub fullscreen_quad: Mesh,

    // Mesh builder for dynamic updates
    pub mesh_builder: MeshBuilder,

    // Framebuffers for post-processing
    pub scene_fbo: WebGlFramebuffer,
    pub scene_texture: WebGlTexture,
    pub scene_depth: WebGlRenderbuffer,

    pub glow_fbo_h: WebGlFramebuffer,
    pub glow_texture_h: WebGlTexture,

    pub glow_fbo_v: WebGlFramebuffer,
    pub glow_texture_v: WebGlTexture,

    // Dimensions
    pub width: u32,
    pub height: u32,
}

impl RenderPipeline {
    pub fn new(ctx: &RenderContext) -> Result<Self, String> {
        let gl = &ctx.gl;

        // Compile shaders
        let branch_shader = ShaderProgram::new(gl, BRANCH_VERTEX_SHADER, BRANCH_FRAGMENT_SHADER)?;
        let firefly_shader = ShaderProgram::new(gl, FIREFLY_VERTEX_SHADER, FIREFLY_FRAGMENT_SHADER)?;
        let glow_shader = ShaderProgram::new(gl, GLOW_VERTEX_SHADER, GLOW_FRAGMENT_SHADER)?;
        let composite_shader = ShaderProgram::new(gl, COMPOSITE_VERTEX_SHADER, COMPOSITE_FRAGMENT_SHADER)?;

        // Create fullscreen quad
        let fullscreen_quad = create_fullscreen_quad(gl)?;

        // Create framebuffers
        let (scene_fbo, scene_texture, scene_depth) = Self::create_scene_framebuffer(gl, ctx.width, ctx.height)?;
        let (glow_fbo_h, glow_texture_h) = Self::create_glow_framebuffer(gl, ctx.width / 2, ctx.height / 2)?;
        let (glow_fbo_v, glow_texture_v) = Self::create_glow_framebuffer(gl, ctx.width / 2, ctx.height / 2)?;

        Ok(RenderPipeline {
            branch_shader,
            firefly_shader,
            glow_shader,
            composite_shader,
            tree_mesh: None,
            firefly_mesh: None,
            fullscreen_quad,
            mesh_builder: MeshBuilder::new(),
            scene_fbo,
            scene_texture,
            scene_depth,
            glow_fbo_h,
            glow_texture_h,
            glow_fbo_v,
            glow_texture_v,
            width: ctx.width,
            height: ctx.height,
        })
    }

    fn create_scene_framebuffer(gl: &GL, width: u32, height: u32)
        -> Result<(WebGlFramebuffer, WebGlTexture, WebGlRenderbuffer), String>
    {
        let fbo = gl.create_framebuffer().ok_or("Failed to create framebuffer")?;
        gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&fbo));

        // Color texture
        let texture = gl.create_texture().ok_or("Failed to create texture")?;
        gl.bind_texture(GL::TEXTURE_2D, Some(&texture));
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            GL::TEXTURE_2D, 0, GL::RGBA16F as i32,
            width as i32, height as i32, 0,
            GL::RGBA, GL::HALF_FLOAT, None
        ).map_err(|_| "Failed to create texture")?;
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MIN_FILTER, GL::LINEAR as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MAG_FILTER, GL::LINEAR as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_S, GL::CLAMP_TO_EDGE as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_T, GL::CLAMP_TO_EDGE as i32);
        gl.framebuffer_texture_2d(GL::FRAMEBUFFER, GL::COLOR_ATTACHMENT0, GL::TEXTURE_2D, Some(&texture), 0);

        // Depth renderbuffer
        let depth = gl.create_renderbuffer().ok_or("Failed to create renderbuffer")?;
        gl.bind_renderbuffer(GL::RENDERBUFFER, Some(&depth));
        gl.renderbuffer_storage(GL::RENDERBUFFER, GL::DEPTH_COMPONENT24, width as i32, height as i32);
        gl.framebuffer_renderbuffer(GL::FRAMEBUFFER, GL::DEPTH_ATTACHMENT, GL::RENDERBUFFER, Some(&depth));

        gl.bind_framebuffer(GL::FRAMEBUFFER, None);

        Ok((fbo, texture, depth))
    }

    fn create_glow_framebuffer(gl: &GL, width: u32, height: u32)
        -> Result<(WebGlFramebuffer, WebGlTexture), String>
    {
        let fbo = gl.create_framebuffer().ok_or("Failed to create framebuffer")?;
        gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&fbo));

        let texture = gl.create_texture().ok_or("Failed to create texture")?;
        gl.bind_texture(GL::TEXTURE_2D, Some(&texture));
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            GL::TEXTURE_2D, 0, GL::RGBA16F as i32,
            width as i32, height as i32, 0,
            GL::RGBA, GL::HALF_FLOAT, None
        ).map_err(|_| "Failed to create texture")?;
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MIN_FILTER, GL::LINEAR as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MAG_FILTER, GL::LINEAR as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_S, GL::CLAMP_TO_EDGE as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_T, GL::CLAMP_TO_EDGE as i32);
        gl.framebuffer_texture_2d(GL::FRAMEBUFFER, GL::COLOR_ATTACHMENT0, GL::TEXTURE_2D, Some(&texture), 0);

        gl.bind_framebuffer(GL::FRAMEBUFFER, None);

        Ok((fbo, texture))
    }

    pub fn resize(&mut self, gl: &GL, width: u32, height: u32) -> Result<(), String> {
        self.width = width;
        self.height = height;

        // Recreate framebuffers with new size
        let (scene_fbo, scene_texture, scene_depth) = Self::create_scene_framebuffer(gl, width, height)?;
        self.scene_fbo = scene_fbo;
        self.scene_texture = scene_texture;
        self.scene_depth = scene_depth;

        let (glow_fbo_h, glow_texture_h) = Self::create_glow_framebuffer(gl, width / 2, height / 2)?;
        let (glow_fbo_v, glow_texture_v) = Self::create_glow_framebuffer(gl, width / 2, height / 2)?;
        self.glow_fbo_h = glow_fbo_h;
        self.glow_texture_h = glow_texture_h;
        self.glow_fbo_v = glow_fbo_v;
        self.glow_texture_v = glow_texture_v;

        Ok(())
    }

    /// Update tree mesh from tree data
    pub fn update_tree_mesh(&mut self, gl: &GL, tree: &AncestralTree) -> Result<(), String> {
        self.mesh_builder.clear();

        let branches = tree.collect_branches();
        let params = &tree.params;

        for branch in &branches {
            self.mesh_builder.add_branch(
                branch,
                params.segments_per_branch,
                params.radial_segments
            );

            // Add leaf sphere at branch tips (no children)
            if branch.depth == params.max_depth && branch.growth > 0.5 {
                let end_pos = branch.start + (branch.end - branch.start) * branch.growth;
                let leaf_size = branch.end_thickness * 1.5 * branch.growth;
                self.mesh_builder.add_leaf(end_pos, leaf_size, branch.depth as f32);
            }
        }

        self.tree_mesh = Some(self.mesh_builder.build(gl)?);
        Ok(())
    }
}
