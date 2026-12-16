//! Code to do with the internal game logic

pub mod board;
pub mod card;
pub mod effects;
pub mod piece;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Vector<T> {
    pub x: T,
    pub y: T,
}
impl<T> Vector<T> {
    pub const fn new(x: T, y: T) -> Vector<T> {
        Self { x, y }
    }
}
impl<T: std::ops::Add> std::ops::Add for Vector<T> {
    type Output = Vector<T::Output>;
    fn add(self, rhs: Self) -> Self::Output {
        Vector {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl Vector<usize> {
    pub const fn as_isize(self) -> Vector<isize> {
        Vector {
            x: self.x as isize,
            y: self.y as isize,
        }
    }
}
impl Vector<isize> {
    pub const fn as_usize(self) -> Vector<usize> {
        Vector {
            x: self.x as usize,
            y: self.y as usize,
        }
    }
}
impl<T: PartialOrd> Vector<std::ops::Range<T>> {
    pub fn contains(&self, other: &Vector<T>) -> bool {
        self.x.contains(&other.x) && self.y.contains(&other.y)
    }
}
impl<T: std::fmt::Display> std::fmt::Display for Vector<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
