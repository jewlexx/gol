#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Colour {
    r: u8,
    g: u8,
    b: u8,
    // Alpha would normally be measured as a number between 0 and 1
    // but given that we are passing this nearly directly to the pixel buffer, a u8 is easier to work with
    a: u8,
}

impl Colour {
    pub const WHITE: Colour = Colour::from_hex(0xFFFFFF);

    pub const BLACK: Colour = Colour::from_hex(0x000000);

    pub const BORDER: Colour = Colour::from_hex(0x606060);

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
        let r = ((hex >> 16) & 0xFF) as u8;
        let g = ((hex >> 8) & 0xFF) as u8;
        let b = (hex & 0xFF) as u8;

        Self::from_rgba(r, g, b, 255)
    }

    #[inline]
    pub const fn from_hex_alpha(hex: u32) -> Self {
        let r = ((hex >> 24) & 0xFF) as u8;
        let g = ((hex >> 16) & 0xFF) as u8;
        let b = ((hex >> 8) & 0xFF) as u8;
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

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! eq_hex_rgb {
        ($hex:tt, ($r:tt, $g:tt, $b:tt)) => {
            assert_eq!(Colour::from_rgb($r, $g, $b), Colour::from_hex($hex));
        };

        ($hex:tt, ($r:tt, $g:tt, $b:tt, $a:tt)) => {
            assert_eq!(Colour::from_rgba($r, $g, $b, $a), Colour::from_hex($hex));
        };
    }

    #[test]
    fn test_hex_parsing() {
        eq_hex_rgb!(0x1cd673, (28, 214, 115));
        eq_hex_rgb!(0x000000, (0, 0, 0));
        eq_hex_rgb!(0xffffff, (255, 255, 255));
    }
}
