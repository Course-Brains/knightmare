use super::{EndOn::*, Move, MoveSet, MoveType::*, Pieces, Team, Vector};

pub struct Rook;
impl Pieces for Rook {
    fn get_moveset(_team: Team) -> MoveSet {
        MoveSet::from_array(MOVES)
    }
}
// TODO: castleing
static MOVES: &[Move] = &[
    Move {
        move_type: Repeating {
            offset: Vector::new(0, 1),
        },
        end_on: Either,
    },
    Move {
        move_type: Repeating {
            offset: Vector::new(0, -1),
        },
        end_on: Either,
    },
    Move {
        move_type: Repeating {
            offset: Vector::new(1, 0),
        },
        end_on: Either,
    },
    Move {
        move_type: Repeating {
            offset: Vector::new(-1, 0),
        },
        end_on: Either,
    },
];
