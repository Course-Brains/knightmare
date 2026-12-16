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

use super::*;
use board::Board;
use effects::PieceEffectTracker;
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
            pub fn get_character(self, team: Team) -> char {
                match self {
                    $(Self::$name => todo!()),*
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
    pub const fn team(&self) -> Team {
        self.team
    }
    pub const fn piece_type(&self) -> PieceType {
        self.piece_type
    }
    pub fn calculate_valid_moves(
        self,
        board: &Board,
        pos: Vector<usize>,
    ) -> HashSet<Vector<usize>> {
        let move_set = self.piece_type.get_moveset(self.team);
        let mut valid_moves = HashSet::new();
        for r#move in move_set.0.into_iter() {
            match r#move.move_type {
                // For relative we just check the singular position
                MoveType::Relative { offset } => {
                    let new_pos = pos.as_isize() + offset;
                    if !Board::BOUNDS.contains(&new_pos) {
                        continue;
                    }
                    let new_pos = new_pos.as_usize();
                    debug_assert_ne!(new_pos, pos);
                    let target = board.team_at_pos(new_pos);
                    if match r#move.end_on {
                        EndOn::Empty => target.is_none(),
                        EndOn::Enemy => target.is_some_and(|target| target != self.team),
                        EndOn::Either => target.is_none_or(|target| target != self.team),
                    } {
                        valid_moves.insert(new_pos);
                    }
                }
                // For repeating we go until failure
                MoveType::Repeating { offset } => {
                    let mut pos = pos;
                    while Board::BOUNDS.contains(&(pos.as_isize() + offset)) {
                        // We don't need to worry about this panicking because we just checked that
                        // it is valid
                        pos = (pos.as_isize() + offset).as_usize();
                        let target = board.team_at_pos(pos);
                        if match r#move.end_on {
                            EndOn::Empty => target.is_none(),
                            EndOn::Enemy => target.is_some_and(|target| target != self.team),
                            EndOn::Either => target.is_none_or(|target| target != self.team),
                        } {
                            valid_moves.insert(pos);
                        }
                        // If we hit something then stop
                        if target.is_some() {
                            break;
                        }
                    }
                }
            }
        }
        valid_moves
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Team {
    White,
    Black,
}
impl Team {
    pub fn swap_team(&mut self) {
        *self = match self {
            Team::White => Team::Black,
            Team::Black => Team::White,
        }
    }
}
impl std::fmt::Display for Team {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Team::White => write!(f, "white"),
            Team::Black => write!(f, "black"),
        }
    }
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
