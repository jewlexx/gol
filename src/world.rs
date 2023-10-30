// use rand::{thread_rng, Rng};

use crate::{vector::Vec2, window::WIDTH};

pub mod cells;

use cells::{Cell, Cells};
use rayon::prelude::IntoParallelRefIterator;

#[derive(Debug, Copy, Clone)]
pub struct World {
    cells: Cells,
}

impl World {
    pub const fn new() -> Self {
        Self {
            cells: Cells::new(),
        }
    }

    pub fn toggle(&mut self, cell: Vec2) {
        self.cells[cell].toggle()
    }

    // TODO: Implement some randomness, or a better way to set the alive ones
    pub fn some_alive(&mut self) {
        for x in 0..5 {
            for y in 0..5 {
                self.toggle(Vec2::new(x, y))
            }
        }
    }

    pub fn tick(&mut self) {
        println!("Ticking");
        let living = self
            .cells
            .0
            .iter()
            .enumerate()
            .flat_map(|(x, row)| {
                row.iter().enumerate().filter_map(move |(y, cell)| {
                    if cell.is_alive() {
                        Some((*cell, Vec2::new(x, y)))
                    } else {
                        None
                    }
                })
            })
            .collect::<Vec<_>>();

        std::hint::black_box(living);

        // [0].par_iter()
        // let alive = self.cells.par_iter().filter(|cell| cell)
        println!("Ticked");
    }

    pub fn draw(&self, frame: &mut [u8]) {
        for (i, pixel) in frame.chunks_exact_mut(4).enumerate() {
            let x = i % WIDTH as usize;
            let y = i / WIDTH as usize;
            let cell_index = Vec2::new(x, y);
            let cell = self.cells[cell_index];

            let rgba = if cell.is_alive() {
                [0xff, 0xff, 0xff, 0xff]
            } else {
                [0x00, 0x00, 0x00, 0xff]
            };

            pixel.copy_from_slice(&rgba);
        }
    }
}
