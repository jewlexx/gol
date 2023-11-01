pub trait RenderPixel {
    fn render(&self, pixel: &mut [u8]);
}
