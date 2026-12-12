// ADDING A NEW PIECE //
pieces!(
    pawn = Pawn,
    rook = Rook,
    knight = Knight,
    bishop = Bishop,
    queen = Queen,
    king = King
);
// DONE ADDING //

use super::Vector;
use super::effects::PieceEffectTracker;
use std::collections::HashSet;

macro_rules! pieces {
    ($($module:ident = $name:ident),*) => {
        $(
            mod $module;
        )*
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
        pub enum PieceType {
            $($name,)*
        }
        impl PieceType {
            pub fn get_moveset(self, team: Team) -> MoveSet {
                match self {
                    $(Self::$name => $module::$name::get_moveset(team)),*
                }
            }
        }
    }
}
use pieces;

trait Pieces {
    fn get_moveset(team: Team) -> MoveSet;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Piece {
    piece_type: PieceType,
    team: Team,
    effects: PieceEffectTracker,
}
impl Piece {
    pub const fn new(piece_type: PieceType, team: Team) -> Self {
        Self {
            piece_type,
            team,
            effects: PieceEffectTracker::new(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Team {
    White,
    Black,
}
pub struct MoveSet(HashSet<Move>);
impl MoveSet {
    pub fn from_array(array: &'static [Move]) -> MoveSet {
        let mut set = MoveSet(HashSet::with_capacity(array.len()));
        for r#move in array.iter() {
            set.0.insert(*r#move);
        }
        set
    }
    /// Create an empty move set
    pub fn empty() -> Self {
        Self(HashSet::new())
    }
    pub fn add(&mut self, r#move: Move) {
        self.0.insert(r#move);
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Move {
    pub move_type: MoveType,
    pub end_on: EndOn,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum MoveType {
    /// A fixed relative end position
    Relative {
        offset: Vector<isize>,
    },
    Repeating {
        offset: Vector<isize>,
    },
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum EndOn {
    Empty,
    Enemy,
    Either,
}
