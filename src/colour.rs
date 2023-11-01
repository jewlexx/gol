pub struct Colour {
    r: u8,
    g: u8,
    b: u8,
    // Alpha would normally be measured as a number between 0 and 1
    // but given that we are passing this nearly directly to the pixel buffer, a u8 is easier to work with
    a: u8,
}

impl Colour {
    pub const WHITE: Colour = Colour::from_hex(0xFFFFFFFF);

    pub const BLACK: Colour = Colour::from_hex(0x000000FF);

    #[inline]
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self::from_rgba(r, g, b, 255)
    }

    #[inline]
    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    #[inline]
    pub const fn from_hex(hex: u32) -> Self {
        let r = ((hex << 24) & 0xFF) as u8;
        let g = ((hex << 16) & 0xFF) as u8;
        let b = ((hex << 8) & 0xFF) as u8;
        let a = (hex & 0xFF) as u8;

        Self::from_rgba(r, g, b, a)
    }

    #[inline]
    pub fn to_slice(&self) -> [u8; 4] {
        [self.r, self.b, self.g, self.a]
    }
}

impl crate::rendering::RenderPixel for Colour {
    fn render(&self, pixel: &mut [u8]) {
        pixel.copy_from_slice(&self.to_slice());
    }
}
