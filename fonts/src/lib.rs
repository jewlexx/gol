use ab_glyph::{point, Font, FontRef, Glyph};

pub use postcard;
pub use serde;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Character {
    pub c: char,
    pub bits: Vec<bool>,
    pub width: usize,
    pub height: usize,
}

pub struct JoystixMonospace {
    font: FontRef<'static>,
}

impl JoystixMonospace {
    pub fn new() -> Self {
        let font = FontRef::try_from_slice(include_bytes!("../../res/fonts/joystix monospace.otf"))
            .expect("valid font");

        Self { font }
    }

    pub fn draw(&self, glyph: char, offset: Option<vector::Vec2>) {
        // Get a glyph for 'q' with a scale & position.
        let q_glyph: Glyph = self
            .font
            .glyph_id('q')
            .with_scale_and_position(24.0, point(100.0, 0.0));

        // Draw it.
        if let Some(q) = self.font.outline_glyph(q_glyph) {
            q.draw(|x, y, c| { /* draw pixel `(x, y)` with coverage: `c` */ });
        }
    }
}
