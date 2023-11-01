pub trait RenderPixel {
    /// Draw to a single pixel
    fn render(&self, pixel: &mut [u8]);
}

pub trait Render {
    /// Draw to the whole pixel buffer
    fn draw(&self, frame: &mut [u8]);
}
