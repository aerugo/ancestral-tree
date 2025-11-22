use wasm_bindgen::JsCast;
use web_sys::{WebGl2RenderingContext as GL, HtmlCanvasElement};

pub struct RenderContext {
    pub gl: GL,
    pub canvas: HtmlCanvasElement,
    pub width: u32,
    pub height: u32,
}

impl RenderContext {
    pub fn new(canvas_id: &str) -> Result<Self, String> {
        let window = web_sys::window().ok_or("No window found")?;
        let document = window.document().ok_or("No document found")?;

        let canvas = document
            .get_element_by_id(canvas_id)
            .ok_or(format!("Canvas '{}' not found", canvas_id))?
            .dyn_into::<HtmlCanvasElement>()
            .map_err(|_| "Element is not a canvas")?;

        let gl = canvas
            .get_context("webgl2")
            .map_err(|_| "Failed to get WebGL2 context")?
            .ok_or("WebGL2 not supported")?
            .dyn_into::<GL>()
            .map_err(|_| "Failed to cast to WebGL2 context")?;

        let width = canvas.width();
        let height = canvas.height();

        // Enable depth testing
        gl.enable(GL::DEPTH_TEST);
        gl.depth_func(GL::LEQUAL);

        // Enable blending for transparency
        gl.enable(GL::BLEND);
        gl.blend_func(GL::SRC_ALPHA, GL::ONE_MINUS_SRC_ALPHA);

        // Enable back-face culling
        gl.enable(GL::CULL_FACE);
        gl.cull_face(GL::BACK);

        Ok(RenderContext {
            gl,
            canvas,
            width,
            height,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.canvas.set_width(width);
        self.canvas.set_height(height);
        self.width = width;
        self.height = height;
        self.gl.viewport(0, 0, width as i32, height as i32);
    }

    pub fn clear(&self, r: f32, g: f32, b: f32, a: f32) {
        self.gl.clear_color(r, g, b, a);
        self.gl.clear(GL::COLOR_BUFFER_BIT | GL::DEPTH_BUFFER_BIT);
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }
}
