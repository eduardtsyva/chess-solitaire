use std::io::{self, Write};
use std::str::FromStr;
use chess_solitaire::game::Game;
use chess_solitaire::board::Board;
use chess_solitaire::moves::Move;

fn main() -> io::Result<()> {
    let mut game = Game {board: Board::from_str("Ra1 pa5 nb7").expect("valid puzzle")};
    loop {
        print!("{}", &game.board);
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
        io::stdin().read_line(&mut input)?;
        let Ok(mv) = Move::from_str(&input) else {
            println!("Not a valid move format. Move should look like: a4 b3. Starting square and destination square");
            continue;
        };
        let res = game.board.apply_move(mv);
        if let Err(e) = res {println!("{e}");};
    }
    Ok(())
}