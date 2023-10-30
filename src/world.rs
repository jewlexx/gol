// use rand::{thread_rng, Rng};

use crate::vector::Vec2;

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
}
