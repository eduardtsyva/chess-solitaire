use chess_solitaire::board::Board;
use chess_solitaire::game::Game;
use chess_solitaire::moves::Move;
use std::io::{self, Write};
use std::str::FromStr;

fn main() -> io::Result<()> {
    let mut game = Game::new(Board::from_str("Ra1 pa5 nb7").expect("valid puzzle"));
    loop {
        print!("{}", game.board);
        if game.is_won() {
            println!("You solved the puzzle correctly!");
            break;
        }
        if game.is_stuck() {
            println!("You came to a dead end, no further valid move is possible.");
            break;
        }
        print!("Your move: ");
        io::stdout().flush()?;
        let mut input: String = String::new();
        let bytes_read = io::stdin().read_line(&mut input)?;
        if bytes_read == 0 || input.trim() == "q" {
            break;
        }
        let mv = match Move::from_str(&input) {
            Ok(mv) => mv,
            Err(e) => {
                println!("{e}");
                break;
            }
        };
        let res = game.apply_move(mv);
        if let Err(e) = res {
            println!("{e}");
        };
    }
    Ok(())
}
