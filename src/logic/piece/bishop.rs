use super::{EndOn::*, Move, MoveSet, MoveType::*, Pieces, Team, Vector};

pub struct Bishop;
impl Pieces for Bishop {
    fn get_moveset(team: Team) -> MoveSet {
        let mut move_set = MoveSet::empty();
        for x in [-1, 1] {
            for y in [-1, 1] {
                move_set.add(Move {
                    move_type: Repeating {
                        offset: Vector::new(x, y),
                    },
                    end_on: Either,
                });
            }
        }
        move_set
    }
}
