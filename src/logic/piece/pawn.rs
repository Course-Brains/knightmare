pub struct Pawn;
use super::{EndOn::*, Move, MoveSet, MoveType::*, Pieces, Team, Vector};

// TODO: promotion, en passant
static WHITE_MOVES: &[Move] = &[
    // forward
    Move {
        move_type: Relative {
            offset: Vector::new(0, 1),
        },
        end_on: Empty,
    },
    // Capturing
    Move {
        move_type: Relative {
            offset: Vector::new(1, 1),
        },
        end_on: Enemy,
    },
    Move {
        move_type: Relative {
            offset: Vector::new(-1, 1),
        },
        end_on: Enemy,
    },
];
static BLACK_MOVES: &[Move] = &[
    // forward
    Move {
        move_type: Relative {
            offset: Vector::new(0, -1),
        },
        end_on: Empty,
    },
    // Capturing
    Move {
        move_type: Relative {
            offset: Vector::new(1, -1),
        },
        end_on: Enemy,
    },
    Move {
        move_type: Relative {
            offset: Vector::new(-1, -1),
        },
        end_on: Enemy,
    },
];
impl Pieces for Pawn {
    fn get_moveset(team: Team) -> MoveSet {
        MoveSet::from_array(match team {
            Team::White => WHITE_MOVES,
            Team::Black => BLACK_MOVES,
        })
    }
}
