pub use vector::*;

use crate::world::cells::Cells;

#[derive(Debug, Clone)]
pub struct NeighbourCounts {
    pub alive: usize,
    pub dead: Vec<Vec2>,
}

pub trait Neighbours {
    fn count_neighbours(&self, cells: &Cells) -> NeighbourCounts;
}

impl Neighbours for Vec2 {
    fn count_neighbours(&self, cells: &Cells) -> NeighbourCounts {
        let mut counts = NeighbourCounts {
            alive: 0,
            dead: Vec::with_capacity(9),
        };

        for neighbour in self.neighbours() {
            let neighbour_cell = cells.get(neighbour);

            if let Some(cell) = neighbour_cell {
                if cell.is_alive() {
                    counts.alive += 1;
                } else {
                    counts.dead.push(neighbour);
                }
            }
        }

        counts
    }
}
