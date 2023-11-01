use std::convert::Infallible;

use crate::world::cells::Cells;

type Measurement = usize;

// TODO: Figure out how to bound vec2 by resolution, for indices of a pixel matrix

#[derive(Debug, Copy, Clone)]
pub enum Index {
    Pixel(Vec2),
    Cell(Vec2),
}

// #[derive(Debug, Copy, Clone)]
// pub struct Line {
//     slope: LazyDiv<LazySub<usize>>,
//     y_intercept: Vec2,
//     a: Vec2,
//     b: Vec2,
// }

// impl Line {
//     pub fn new(a: Vec2, b: Vec2) -> Self {
//         let slope = LazyDiv(LazySub(b.y, a.y), LazySub(b.x, b.y));

//         let bottom_left = Vec2::new(a.x, b.y);
//         let a_leg = a.y.abs_diff(b.y);
//         let b_leg = a.x.abs_diff(b.x);

//         Self { slope, a, b }
//     }

//     pub fn check_point(&self, point: Vec2) -> bool {
//         let slope = self.slope.calc::<f64>();

//         // let y = slope * (point.x as f64) - ;

//         todo!()
//     }
// }

#[derive(Debug, Copy, Clone)]
pub struct LazyDiv<T>(T, T);

impl<T> LazyDiv<T> {
    pub const fn new(left: T, right: T) -> Self {
        Self(left, right)
    }

    pub fn calc<O>(&self) -> <O as std::ops::Div>::Output
    where
        O: TryFrom<T> + std::ops::Div<O>,
        <O as TryFrom<T>>::Error: std::fmt::Debug,
        T: Copy,
    {
        let left = O::try_from(self.0).unwrap();
        let right = O::try_from(self.1).unwrap();

        left / right
    }
}

#[derive(Debug, Copy, Clone)]
pub struct LazySub<T>(T, T);

impl<T> LazySub<T> {
    pub const fn new(left: T, right: T) -> Self {
        Self(left, right)
    }

    pub fn calc<O>(&self) -> <O as std::ops::Sub>::Output
    where
        O: TryFrom<T> + std::ops::Sub<O>,
        <O as TryFrom<T>>::Error: std::fmt::Debug,
        T: Copy,
    {
        let left = O::try_from(self.0).unwrap();
        let right = O::try_from(self.1).unwrap();

        left - right
    }
}

impl TryFrom<LazySub<usize>> for f64 {
    type Error = Infallible;

    fn try_from(value: LazySub<usize>) -> Result<Self, Self::Error> {
        let left: f64 = value.0 as f64;
        let right: f64 = value.1 as f64;

        Ok(left - right)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Vec2 {
    pub x: Measurement,
    pub y: Measurement,
}

impl Vec2 {
    pub const fn new(x: Measurement, y: Measurement) -> Self {
        Self { x, y }
    }

    pub const fn overlap(&self, rhs: Self) -> bool {
        self.x == rhs.x || self.y == rhs.y
    }

    /// Apply, possibly negative, offsets
    pub fn apply(&self, x: isize, y: isize) -> Option<Self> {
        let x = (self.x as isize).checked_add(x)?;
        let y = (self.y as isize).checked_add(y)?;

        if x < 0 || y < 0 {
            None
        } else {
            Some(Self {
                x: x as usize,
                y: y as usize,
            })
        }
    }

    /// This returns a dynamic array
    /// given that those at the edge of the screen will not have neighbours on that edge
    pub fn neighbours(&self) -> Vec<Self> {
        {
            #[rustfmt::skip]
            let offsets = [
                (-1,  1), ( 0,  1), ( 1,  1),
                (-1,  0),/* -Self */( 1,  0),
                (-1, -1), ( 0, -1), ( 1, -1)
            ];

            offsets
        }
        .into_iter()
        .filter_map(|(x, y)| self.apply(x, y))
        .collect()
    }

    pub fn count_neighbours(&self, cells: &Cells) -> NeighbourCounts {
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

pub struct NeighbourCounts {
    pub alive: usize,
    pub dead: Vec<Vec2>,
}

mod vecimpl {
    use std::ops::{
        Add, AddAssign, Div, DivAssign, Mul, MulAssign, Rem, RemAssign, Sub, SubAssign,
    };

    use super::{Measurement, Vec2};

    impl Div<Vec2> for Vec2 {
        type Output = Self;
        #[inline]
        fn div(self, rhs: Self) -> Self {
            Self {
                x: self.x.div(rhs.x),
                y: self.y.div(rhs.y),
            }
        }
    }

    impl DivAssign<Vec2> for Vec2 {
        #[inline]
        fn div_assign(&mut self, rhs: Self) {
            self.x.div_assign(rhs.x);
            self.y.div_assign(rhs.y);
        }
    }

    impl Div<Measurement> for Vec2 {
        type Output = Self;
        #[inline]
        fn div(self, rhs: Measurement) -> Self {
            Self {
                x: self.x.div(rhs),
                y: self.y.div(rhs),
            }
        }
    }

    impl DivAssign<Measurement> for Vec2 {
        #[inline]
        fn div_assign(&mut self, rhs: Measurement) {
            self.x.div_assign(rhs);
            self.y.div_assign(rhs);
        }
    }

    impl Div<Vec2> for Measurement {
        type Output = Vec2;
        #[inline]
        fn div(self, rhs: Vec2) -> Vec2 {
            Vec2 {
                x: self.div(rhs.x),
                y: self.div(rhs.y),
            }
        }
    }

    impl Mul<Vec2> for Vec2 {
        type Output = Self;
        #[inline]
        fn mul(self, rhs: Self) -> Self {
            Self {
                x: self.x.mul(rhs.x),
                y: self.y.mul(rhs.y),
            }
        }
    }

    impl MulAssign<Vec2> for Vec2 {
        #[inline]
        fn mul_assign(&mut self, rhs: Self) {
            self.x.mul_assign(rhs.x);
            self.y.mul_assign(rhs.y);
        }
    }

    impl Mul<Measurement> for Vec2 {
        type Output = Self;
        #[inline]
        fn mul(self, rhs: Measurement) -> Self {
            Self {
                x: self.x.mul(rhs),
                y: self.y.mul(rhs),
            }
        }
    }

    impl MulAssign<Measurement> for Vec2 {
        #[inline]
        fn mul_assign(&mut self, rhs: Measurement) {
            self.x.mul_assign(rhs);
            self.y.mul_assign(rhs);
        }
    }

    impl Mul<Vec2> for Measurement {
        type Output = Vec2;
        #[inline]
        fn mul(self, rhs: Vec2) -> Vec2 {
            Vec2 {
                x: self.mul(rhs.x),
                y: self.mul(rhs.y),
            }
        }
    }

    impl Add<Vec2> for Vec2 {
        type Output = Self;
        #[inline]
        fn add(self, rhs: Self) -> Self {
            Self {
                x: self.x.add(rhs.x),
                y: self.y.add(rhs.y),
            }
        }
    }

    impl AddAssign<Vec2> for Vec2 {
        #[inline]
        fn add_assign(&mut self, rhs: Self) {
            self.x.add_assign(rhs.x);
            self.y.add_assign(rhs.y);
        }
    }

    impl Add<Measurement> for Vec2 {
        type Output = Self;
        #[inline]
        fn add(self, rhs: Measurement) -> Self {
            Self {
                x: self.x.add(rhs),
                y: self.y.add(rhs),
            }
        }
    }

    impl AddAssign<Measurement> for Vec2 {
        #[inline]
        fn add_assign(&mut self, rhs: Measurement) {
            self.x.add_assign(rhs);
            self.y.add_assign(rhs);
        }
    }

    impl Add<Vec2> for Measurement {
        type Output = Vec2;
        #[inline]
        fn add(self, rhs: Vec2) -> Vec2 {
            Vec2 {
                x: self.add(rhs.x),
                y: self.add(rhs.y),
            }
        }
    }

    impl Sub<Vec2> for Vec2 {
        type Output = Self;
        #[inline]
        fn sub(self, rhs: Self) -> Self {
            Self {
                x: self.x.sub(rhs.x),
                y: self.y.sub(rhs.y),
            }
        }
    }

    impl SubAssign<Vec2> for Vec2 {
        #[inline]
        fn sub_assign(&mut self, rhs: Vec2) {
            self.x.sub_assign(rhs.x);
            self.y.sub_assign(rhs.y);
        }
    }

    impl Sub<Measurement> for Vec2 {
        type Output = Self;
        #[inline]
        fn sub(self, rhs: Measurement) -> Self {
            Self {
                x: self.x.sub(rhs),
                y: self.y.sub(rhs),
            }
        }
    }

    impl SubAssign<Measurement> for Vec2 {
        #[inline]
        fn sub_assign(&mut self, rhs: Measurement) {
            self.x.sub_assign(rhs);
            self.y.sub_assign(rhs);
        }
    }

    impl Sub<Vec2> for Measurement {
        type Output = Vec2;
        #[inline]
        fn sub(self, rhs: Vec2) -> Vec2 {
            Vec2 {
                x: self.sub(rhs.x),
                y: self.sub(rhs.y),
            }
        }
    }

    impl Rem<Vec2> for Vec2 {
        type Output = Self;
        #[inline]
        fn rem(self, rhs: Self) -> Self {
            Self {
                x: self.x.rem(rhs.x),
                y: self.y.rem(rhs.y),
            }
        }
    }

    impl RemAssign<Vec2> for Vec2 {
        #[inline]
        fn rem_assign(&mut self, rhs: Self) {
            self.x.rem_assign(rhs.x);
            self.y.rem_assign(rhs.y);
        }
    }

    impl Rem<Measurement> for Vec2 {
        type Output = Self;
        #[inline]
        fn rem(self, rhs: Measurement) -> Self {
            Self {
                x: self.x.rem(rhs),
                y: self.y.rem(rhs),
            }
        }
    }

    impl RemAssign<Measurement> for Vec2 {
        #[inline]
        fn rem_assign(&mut self, rhs: Measurement) {
            self.x.rem_assign(rhs);
            self.y.rem_assign(rhs);
        }
    }

    impl Rem<Vec2> for Measurement {
        type Output = Vec2;
        #[inline]
        fn rem(self, rhs: Vec2) -> Vec2 {
            Vec2 {
                x: self.rem(rhs.x),
                y: self.rem(rhs.y),
            }
        }
    }
}
