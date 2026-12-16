use super::*;
use effects::BoardEffectTracker;
use piece::Piece;
use piece::PieceType::*;
use piece::Team;

pub struct Board {
    pieces: [[Option<Piece>; 8]; 8],
    board_effects: BoardEffectTracker,
}
impl Board {
    pub const DIMENSIONS: Vector<usize> = Vector::new(8, 8);
    pub const BOUNDS: Vector<std::ops::Range<isize>> = Vector::new(0..8, 0..8);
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
    pub fn team_at_pos(&self, pos: Vector<usize>) -> Option<Team> {
        self.pieces[pos.y][pos.x].map(|piece| piece.team())
    }
    pub fn get_valid_moves_at_pos(
        &self,
        pos: Vector<usize>,
        team: Team,
    ) -> Option<std::collections::HashSet<Vector<usize>>> {
        if self.pieces[pos.y][pos.x].is_some_and(|piece| piece.team() == team) {
            self.pieces[pos.y][pos.x].map(|piece| piece.calculate_valid_moves(self, pos))
        } else {
            None
        }
    }
    pub fn move_piece(&mut self, piece: Vector<usize>, target: Vector<usize>) {
        self.pieces[target.y][target.x] = self.pieces[piece.y][piece.x].take();
    }
    pub fn print_board(&self) {
        let black = "\x1b[30;47m";
        let white = "\x1b[37;40m";
        println!("  0 1 2 3 4 5 6 7");
        for row in 0..8 {
            print!("{row} ");
            for col in 0..8 {
                match self.pieces[row][col] {
                    Some(piece) => {
                        match piece.team() {
                            Team::White => print!("{white}"),
                            Team::Black => print!("{black}"),
                        }
                        print!(
                            "{}\x1b[0m ",
                            match piece.piece_type() {
                                Pawn => 'P',
                                Rook => 'R',
                                Knight => 'N',
                                Bishop => 'B',
                                Queen => 'Q',
                                King => 'K',
                            }
                        );
                    }
                    None => print!("  "),
                }
            }
            println!();
        }
    }
}
