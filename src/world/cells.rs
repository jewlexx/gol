// use std::ops::{Index, IndexMut};

// use rand::{thread_rng, Rng};
use rayon::prelude::*;

use crate::{colour::Colour, rendering::RenderPixel, vector::Vec2};

pub const CELL_FACTOR: u32 = 8;
pub const WIDTH: u32 = crate::WIDTH / CELL_FACTOR;
pub const HEIGHT: u32 = crate::HEIGHT / CELL_FACTOR;

// TODO: Use less cells than pixels, and just calculate if a pixel is in a cell

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub enum CellState {
    Alive,
    #[default]
    Dead,
}

impl CellState {
    pub const fn alive(&self) -> bool {
        matches!(self, CellState::Alive)
    }

    pub const fn dead(&self) -> bool {
        matches!(self, CellState::Dead)
    }
}

#[derive(Debug, Copy, Clone, Default)]
pub struct Cell {
    state: CellState,
}

impl RenderPixel for Cell {
    fn render(&self, pixel: &mut [u8]) {
        self.colour().render(pixel)
    }
}

impl Cell {
    pub const ALIVE: Self = Self {
        state: CellState::Alive,
    };

    pub const DEAD: Self = Self {
        state: CellState::Dead,
    };

    pub const fn is_alive(&self) -> bool {
        matches!(self.state, CellState::Alive)
    }

    /// Returns the new cell state
    pub fn toggle(&mut self) -> CellState {
        if self.is_alive() {
            self.set_state(CellState::Dead);
            CellState::Dead
        } else {
            self.set_state(CellState::Alive);
            CellState::Alive
        }
    }

    pub fn state(&self) -> CellState {
        self.state
    }

    pub fn set_state(&mut self, state: CellState) {
        self.state = state;
    }

    pub const fn colour(&self) -> Colour {
        match self.state {
            CellState::Alive => Colour::WHITE,
            CellState::Dead => Colour::BLACK,
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Cells(pub [[Cell; HEIGHT as usize]; WIDTH as usize]);

impl Cells {
    pub const fn new() -> Self {
        Self([[Cell::DEAD; HEIGHT as usize]; WIDTH as usize])
    }

    pub fn at_pixel(&self, pixel: Vec2) -> Cell {
        let adjusted = pixel / CELL_FACTOR as usize;
        *unsafe { self.get_unchecked(adjusted) }
    }

    pub fn is_edge(&self, pixel: Vec2) -> bool {
        let floor = (pixel / CELL_FACTOR as usize) * CELL_FACTOR as usize;
        let ceiling = floor + CELL_FACTOR as usize;

        pixel.overlap(ceiling) || pixel.overlap(floor)
    }

    pub fn list_living(&self) -> Vec<(Cell, Vec2)> {
        self.0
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
            .collect::<Vec<_>>()
    }

    // TODO: Analyse the performance of this function
    pub fn enumerate(&self) -> EnumeratedCells {
        let mut sized_cells = [unsafe { std::mem::zeroed() }; WIDTH as usize * HEIGHT as usize];

        let cells = self
            .0
            .par_iter()
            .enumerate()
            .flat_map(|(x, cells)| {
                cells
                    .par_iter()
                    .enumerate()
                    .map(move |(y, cell)| (*cell, Vec2::new(x, y)))
            })
            .collect::<Vec<_>>();

        cells
            .iter()
            .enumerate()
            .for_each(|(i, cell)| sized_cells[i] = *cell);

        EnumeratedCells(sized_cells)
    }

    pub fn get(&self, index: Vec2) -> Option<&Cell> {
        self.0.get(index.x).and_then(|row| row.get(index.y))
    }

    /// # Safety
    ///
    /// Calling this method with an out-of-bounds index is *[undefined behavior]*
    /// even if the resulting reference is not used.
    ///
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    pub unsafe fn get_unchecked(&self, index: Vec2) -> &Cell {
        self.0.get_unchecked(index.x).get_unchecked(index.y)
    }

    pub fn get_mut(&mut self, index: Vec2) -> Option<&mut Cell> {
        self.0.get_mut(index.x).and_then(|row| row.get_mut(index.y))
    }

    /// # Safety
    ///
    /// Calling this method with an out-of-bounds index is *[undefined behavior]*
    /// even if the resulting reference is not used.
    ///
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    pub unsafe fn get_unchecked_mut(&mut self, index: Vec2) -> &mut Cell {
        self.0.get_unchecked_mut(index.x).get_unchecked_mut(index.y)
    }
}

// impl Index<Vec2> for Cells {
//     type Output = Cell;

//     fn index(&self, index: Vec2) -> &Self::Output {
//         &self.0[index.x][index.y]
//     }
// }

// impl IndexMut<Vec2> for Cells {
//     fn index_mut(&mut self, index: Vec2) -> &mut Self::Output {
//         &mut self.0[index.x][index.y]
//     }
// }

pub struct EnumeratedCells([(Cell, Vec2); WIDTH as usize * HEIGHT as usize]);

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_on_edge() {
        let null_cells = Cells(unsafe { std::mem::zeroed() });
        let pixel = Vec2::new(CELL_FACTOR as usize, CELL_FACTOR as usize);

        assert!(null_cells.is_edge(pixel));

        let pixel = Vec2::new(0, 0);

        assert!(null_cells.is_edge(pixel));

        let pixel = Vec2::new(CELL_FACTOR as usize / 2, CELL_FACTOR as usize / 2);

        assert!(!null_cells.is_edge(pixel));
    }
}
