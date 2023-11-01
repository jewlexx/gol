// use rand::{thread_rng, Rng};

use std::collections::HashSet;

use crate::{
    colour::Colour,
    rendering::{Render, RenderPixel},
    vector::{Vec2, Neighbours},
    WIDTH,
};

pub mod cells;

use cells::Cells;

use self::cells::CellState;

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

    pub fn toggle(&mut self, cell: Vec2) -> CellState {
        unsafe { self.cells.get_unchecked_mut(cell) }.toggle()
    }

    pub fn cells(&self) -> &Cells {
        &self.cells
    }

    pub fn cells_mut(&mut self) -> &mut Cells {
        &mut self.cells
    }

    // TODO: Implement some randomness, or a better way to set the alive ones
    pub fn some_alive(&mut self) {
        for x in 0..5 {
            for y in 0..5 {
                self.toggle(Vec2::new(x, y));
            }
        }
    }

    pub fn tick(&mut self) {
        let living = self.cells.list_living();

        // TODO: Replace hash set with a faster hashing algorithm
        // A hash set is used here to prevent iterating over every single dead cell
        let mut dead_neighbours = HashSet::<Vec2>::new();

        let mut updates = living
            .into_iter()
            .map(|(_, position)| {
                let neighbour_counts = position.count_neighbours(&self.cells);

                dead_neighbours.extend(neighbour_counts.dead);

                let new_state = match neighbour_counts.alive {
                    2 | 3 => CellState::Alive,
                    _ => CellState::Dead,
                };

                (position, new_state)
            })
            .collect::<Vec<_>>();

        updates.extend(dead_neighbours.into_iter().filter_map(|position| {
            let neighbour_counts = position.count_neighbours(&self.cells);

            if neighbour_counts.alive == 3 {
                Some((position, CellState::Alive))
            } else {
                None
            }
        }));

        for (position, new_state) in updates.into_iter() {
            // SAFETY: This is theoretically already checked above
            unsafe { self.cells.get_unchecked_mut(position) }.set_state(new_state);
        }
    }
}

impl Render for World {
    fn draw(&self, frame: &mut [u8]) {
        for (i, pixel) in frame.chunks_exact_mut(4).enumerate() {
            let x = i % WIDTH as usize;
            let y = i / WIDTH as usize;
            let pixel_index = Vec2::new(x, y);

            if self.cells.is_edge(pixel_index) {
                Colour::BORDER.render(pixel)
            } else {
                self.cells.at_pixel(pixel_index).render(pixel);
            }
        }
    }
}
