//! Code to do with the internal game logic

mod board;
mod card;
mod effects;
mod piece;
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
