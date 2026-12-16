mod logic;
fn main() {
    let mut board = logic::board::Board::new();
    use logic::piece::Team;
    let mut team = Team::White;
    loop {
        board.print_board();
        println!("{team}'s move");
        println!("Do what? (ask, move, quit)");
        let mut action = String::new();
        std::io::stdin().read_line(&mut action).unwrap();
        let action = action.trim();
        let mut args = action.split(' ');
        let choice = args.next().unwrap();
        match choice {
            "ask" => {
                let piece_x = args.next().unwrap().parse().unwrap();
                let piece_y = args.next().unwrap().parse().unwrap();
                match board.get_valid_moves_at_pos(logic::Vector::new(piece_x, piece_y), team) {
                    Some(moves) => println!("{moves:?}"),
                    None => println!("No valid moves"),
                }
            }
            "move" => {
                let piece_x = args.next().unwrap().parse().unwrap();
                let piece_y = args.next().unwrap().parse().unwrap();
                let target_x = args.next().unwrap().parse().unwrap();
                let target_y = args.next().unwrap().parse().unwrap();
                if let Some(moves) =
                    board.get_valid_moves_at_pos(logic::Vector::new(piece_x, piece_y), team)
                {
                    if moves.contains(&logic::Vector::new(target_x, target_y)) {
                        board.move_piece(
                            logic::Vector::new(piece_x, piece_y),
                            logic::Vector::new(target_x, target_y),
                        );
                        team.swap_team();
                    } else {
                        println!("Illegal move");
                    }
                } else {
                    println!("No piece at that position");
                }
            }
            "quit" => break,
            _ => {}
        }
    }
}
