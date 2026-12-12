use super::*;
use effects::BoardEffectTracker;
use piece::Piece;
use piece::PieceType::*;

pub struct Board {
    pieces: [[Option<Piece>; 8]; 8],
    board_effects: BoardEffectTracker,
}
impl Board {
    pub const DIMENSIONS: Vector<usize> = Vector::new(8, 8);
    pub fn new() -> Self {
        let mut out = Self {
            pieces: [[None; 8]; 8],
            board_effects: BoardEffectTracker::new(),
        };
        for (team, back_row, pawn_row) in [(piece::Team::White, 0, 1), (piece::Team::Black, 7, 6)] {
            out.pieces[back_row] = [
                Some(Piece::new(Rook, team)),
                Some(Piece::new(Knight, team)),
                Some(Piece::new(Bishop, team)),
                Some(Piece::new(Queen, team)),
                Some(Piece::new(King, team)),
                Some(Piece::new(Bishop, team)),
                Some(Piece::new(Knight, team)),
                Some(Piece::new(Rook, team)),
            ];
            out.pieces[pawn_row] = [Some(Piece::new(Pawn, team)); 8];
        }
        return out;
    }
}
