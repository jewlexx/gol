use std::ops::{Index, IndexMut};

// use rand::{thread_rng, Rng};
use rayon::prelude::*;

use crate::{colour::Colour, rendering::RenderPixel, vector::Vec2};

pub const WIDTH: u32 = crate::WIDTH / 4;
pub const HEIGHT: u32 = crate::HEIGHT / 4;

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

    pub fn toggle(&mut self) {
        if self.is_alive() {
            self.set_state(CellState::Dead);
        } else {
            self.set_state(CellState::Alive);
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
        let adjusted = pixel / 4;
        self[adjusted]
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
}

impl Index<Vec2> for Cells {
    type Output = Cell;

    fn index(&self, index: Vec2) -> &Self::Output {
        &self.0[index.x][index.y]
    }
}

impl IndexMut<Vec2> for Cells {
    fn index_mut(&mut self, index: Vec2) -> &mut Self::Output {
        &mut self.0[index.x][index.y]
    }
}

pub struct EnumeratedCells([(Cell, Vec2); WIDTH as usize * HEIGHT as usize]);
