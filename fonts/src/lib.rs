pub use postcard;
pub use serde;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Character {
    pub c: char,
    pub bits: Vec<bool>,
    pub width: usize,
    pub height: usize,
}
