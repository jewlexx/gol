use fonts::postcard;
pub use fonts::Character;

pub mod characters {
    // pub const ONE: &str
}

const FONT: &[u8] = include_bytes!("../res/fonts/IBM3161.bin");

pub fn parse_font() -> Vec<Character> {
    postcard::from_bytes(FONT).unwrap()
}
