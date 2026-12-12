use super::{EndOn::*, Move, MoveSet, MoveType::*, Pieces, Team, Vector};

pub struct Queen;
impl Pieces for Queen {
    fn get_moveset(_team: Team) -> MoveSet {
        let mut move_set = MoveSet::empty();
        for x in [-1, 0, 1] {
            for y in [-1, 0, 1] {
                if x == 0 && y == 0 {
                    continue;
                }
                move_set.add(Move {
                    move_type: Repeating {
                        offset: Vector { x, y },
                    },
                    end_on: Either,
                });
            }
        }
        move_set
    }
}
