use super::{EndOn::*, Move, MoveSet, MoveType::*, Pieces, Team, Vector};

pub struct Knight;
impl Pieces for Knight {
    fn get_moveset(_team: Team) -> MoveSet {
        let mut move_set = MoveSet::empty();
        for x_mult in [-1, 1] {
            for y_mult in [-1, 1] {
                for pos in [Vector::new(1, 2), Vector::new(2, 1)] {
                    move_set.add(Move {
                        move_type: Relative {
                            offset: Vector::new(pos.x * x_mult, pos.y * y_mult),
                        },
                        end_on: Either,
                    });
                }
            }
        }
        move_set
    }
}
