// Basic font conversion from bdf format, to a binary format

use std::fs::File;

fn main() {
    let mut characters = vec![];

    let font = bdf::open("font.bdf").unwrap();

    let mut chars = ('a'..='z').collect::<Vec<_>>();
    chars.extend('0'..='9');

    for c in chars {
        let glyph = font.glyphs().get(&c).expect("glyph at codepoint");

        let mut bits = vec![];

        let width = glyph.width() as usize;
        let height = glyph.height() as usize;

        for y in 0..glyph.height() {
            for x in 0..glyph.width() {
                bits.push(glyph.get(x, y))
            }
        }

        let character = fonts::Character {
            c,
            bits,
            width,
            height,
        };

        characters.push(character);
    }

    let file = File::create("font.bin").unwrap();
    postcard::to_io(&characters, file).unwrap();
    println!("Converted characters!");
}
