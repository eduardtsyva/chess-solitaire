use std::fmt::{self};
use std::io::{self, Write};
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum MoveError {
    NotACapture,
    IllegalMove,
    StartOffBoard,
    NoPiece,
    EndOffBoard,
    BadSquare,
    WrongFormat,
}

#[derive(Debug, PartialEq)]
enum PlacingError {
    BadPieceLetter,
    BadSquare,
    SharedSquare,
    BadFormat,
}

#[derive(Debug, PartialEq)]
enum SquareError {
    WrongFormat,
    OffBoard,
    BadFile,
    BadRank,
}

impl fmt::Display for PlacingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlacingError::BadPieceLetter => write!(f, "Not a valid piece letter, only acceptable letters are K, Q, N, B, R, P and lowercase versions of those."),
            PlacingError::BadSquare => write!(f, "Not a valid square to place a piece at."),
            PlacingError::SharedSquare => write!(f, "Two pieces can not occupy the same square in the same time."),
            PlacingError::BadFormat => write!(f, "Not a valid format for placing a piece, valid format should look like: \"Qe3 ra5\"."),
        }
    }
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoveError::IllegalMove => write!(f, "Not a valid move for this piece"),
            MoveError::NotACapture => write!(f, "Destination is empty"),
            MoveError::StartOffBoard => write!(f, "Start is off the board"),
            MoveError::NoPiece => write!(f, "No piece is present at the starting square"),
            MoveError::EndOffBoard => write!(f, "Destination is off the board"),
            MoveError::BadSquare => write!(f, "Not a valid square"),
            MoveError::WrongFormat => write!(f, "Not a valid format, should be similar to: a1 b2"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    White,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Piece {
    kind: Kind,
    color: Color,
}

impl Piece {
    fn char_display(&self) -> char {
        let letter = match self.kind {
            Kind::King => 'K',
            Kind::Queen => 'Q',
            Kind::Rook => 'R',
            Kind::Bishop => 'B',
            Kind::Knight => 'N',
            Kind::Pawn => 'P'
        };
        match self.color {
            Color::White => letter.to_ascii_uppercase(),
            Color::Black => letter.to_ascii_lowercase(),
        }
    }

    fn from_char(c: char) -> Option<Piece> {
        if !c.is_ascii() {
            return None;
        }
        let color= if c.is_lowercase() { Color::Black } else { Color::White };
        match c.to_ascii_uppercase() {
            'K' => Some(Piece {kind: Kind::King, color}),
            'Q' => Some(Piece {kind: Kind::Queen, color}),
            'R' => Some(Piece {kind: Kind::Rook, color}),
            'B' => Some(Piece { kind: Kind::Bishop, color }),
            'N' => Some(Piece { kind: Kind::Knight, color }),
            'P' => Some(Piece { kind: Kind::Pawn, color }),
            _ => None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Square {
    rank: usize,
    file: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Move {
    from: Square,
    to: Square,
}

#[derive(Debug)]
struct Board {
    squares: [[Option<Piece>; 8]; 8],
}

struct Game {
    board: Board,
}

impl Game {
    fn all_captures(&self) -> Vec<Move> {
        let mut legal_captures: Vec<Move> = Vec::new();
        let mut pieces_locations: Vec<Square> = Vec::new();
        for i in 0..8 {
            for j in 0..8 {
                if self.board.get(Square { rank: i, file: j }).is_some() {
                    pieces_locations.push(Square { rank: i, file: j });
                }
            }
        }
        for from in &pieces_locations {
            for to in &pieces_locations {
                let mv: Move = Move { from: *from, to: *to };
                if self.board.is_legal_capture(mv) {
                    legal_captures.push(mv);
                }
            }
        }
        legal_captures
    }

    fn is_won(&self) -> bool {
        self.board.piece_count() == 1
    }

    fn is_stuck(&self) -> bool {
        self.board.piece_count() > 1 && self.all_captures().is_empty()
    }

    fn is_empty(&self) -> bool {
        self.board.piece_count() == 0
    }
}

impl Board {
    fn new() -> Self {
        Board {
            squares: [[None; 8]; 8],
        }
    }

    fn set(&mut self, square: Square, piece: Piece) {
        self.squares[square.rank][square.file] = Some(piece);
    }

    fn get(&self, square: Square) -> Option<Piece> {
        self.squares[square.rank][square.file]
    }

    fn clear(&mut self, square: Square) {
        self.squares[square.rank][square.file] = None;
    }

    fn piece_count(&self) -> usize {
        let mut cnt = 0;
        for i in 0..8 {
            for j in 0..8 {
                if self.get(Square { rank: i, file: j }).is_some() {
                    cnt += 1;
                }
            }
        }
        cnt
    }

    fn apply_move(&mut self, mv: Move) -> Result<(), MoveError>{
        if mv.from.rank > 7 || mv.from.file > 7 {
            return Err(MoveError::StartOffBoard);
        }
        if mv.to.rank > 7 || mv.to.file > 7 {
            return Err(MoveError::EndOffBoard);
        }
        let piece = self.get(mv.from).ok_or(MoveError::NoPiece)?;
        if !self.is_legal_geometry(mv) {
            return Err(MoveError::IllegalMove);
        }
        if self.get(mv.to).is_none() {
            return Err(MoveError::NotACapture);
        }
        self.clear(mv.from);
        self.set(mv.to, piece);
        Ok(())
    }

    fn is_path_clear(&self, mv: Move) -> bool {
        let rank_step: i32 = (mv.to.rank as i32 - mv.from.rank as i32).signum();
        let file_step: i32 = (mv.to.file as i32 - mv.from.file as i32).signum();
        let diff: i32 = std::cmp::max(mv.from.rank.abs_diff(mv.to.rank), mv.from.file.abs_diff(mv.to.file)) as i32;
        for i in 1..diff {
            if self.get(Square { rank: (mv.from.rank as i32 + i * rank_step) as usize, file: (mv.from.file as i32 + i * file_step) as usize }).is_some() {
                return false;
            }
        }
        true
    }

    fn is_legal_rook_move(&self, mv: Move) -> bool {
        if mv.to.rank != mv.from.rank && mv.to.file != mv.from.file {
            return false;
        }
        self.is_path_clear(mv)
    }

    fn is_legal_bishop_move(&self, mv: Move, rank_diff: usize, file_diff: usize) -> bool {
        rank_diff == file_diff && self.is_path_clear(mv)
    }

    fn is_legal_geometry(&self, mv: Move) -> bool {
        if mv.to.rank > 7 || mv.to.file > 7 {
            return false;
        }
        if mv.from.rank > 7 || mv.from.file > 7 {
            return false;
        }
        if mv.from.rank == mv.to.rank && mv.from.file == mv.to.file {
            return false;
        }
        let Some(piece) = self.get(mv.from) else {
            return false;
        };
        let rank_diff = mv.from.rank.abs_diff(mv.to.rank);
        let file_diff = mv.from.file.abs_diff(mv.to.file);
        match piece.kind {
            Kind::Knight => {
                match (rank_diff, file_diff) {
                    (2, 1) => true,
                    (1, 2) => true,
                    _ => false,
                }
            },
            Kind::Rook => self.is_legal_rook_move(mv),
            Kind::Bishop => self.is_legal_bishop_move(mv, rank_diff, file_diff),
            Kind::Queen => self.is_legal_bishop_move(mv, rank_diff, file_diff) || self.is_legal_rook_move(mv),
            Kind::King => rank_diff <= 1 && file_diff <= 1,
            Kind::Pawn => {
                let direction = match piece.color {
                    Color::White => 1,
                    Color::Black => -1,
                };
                mv.to.rank as i32 - mv.from.rank as i32 == direction && file_diff == 1
            },
        }
    }

    fn is_legal_capture(&self, mv: Move) -> bool {
        self.is_legal_geometry(mv) && self.get(mv.to).is_some()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let labels: [&str; 9] = [" ","a", "b", "c", "d", "e", "f", "g", "h"];
        for el in labels{
            write!(f, "{el}")?;
        }
        writeln!(f)?;
        for i in (1..9).rev() {
            write!(f, "{i}")?;
            for j in 0..8 {
                write!(f, "{}", match self.get(Square{rank: i - 1, file: j}) {
                    Some(piece) => piece.char_display(),
                    None => '.',
                })?;
            }
            write!(f, "{i}")?;
            writeln!(f)?;
        }
        for el in labels{
            write!(f, "{el}")?;
        }
        writeln!(f)?;
        Ok(())
    }
}

impl FromStr for Board {
    type Err = PlacingError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut board = Board::new();
        let parts = text.split_whitespace();
        for position in parts {
            if position.len() != 3 {
                return Err(PlacingError::BadFormat);
            }
            let mut chars = position.chars();
            let piece = Piece::from_char(chars.next().unwrap()).ok_or(PlacingError::BadPieceLetter)?;
            let square = Square::from_str(chars.as_str()).ok().ok_or(PlacingError::BadSquare)?;
            if board.get(square).is_some() {
                return Err(PlacingError::SharedSquare);
            }
            board.set(square, piece);
        }
        Ok(board)
    }
}

impl FromStr for Square {
    type Err = SquareError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.len() != 2 {
            return Err(SquareError::WrongFormat);
        }
        let mut chars = text.chars();
        let file = chars.next().ok_or(SquareError::WrongFormat)?;
        if !file.is_ascii_lowercase() && !file.is_ascii_uppercase() {
            return Err(SquareError::BadFile);
        }
        let letters = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h',];
        let file = letters.iter().position(|&file_char| file_char == file.to_ascii_lowercase()).ok_or(SquareError::OffBoard)?;
        let rank = chars.next().ok_or(SquareError::WrongFormat)?;
        let rank = rank.to_digit(10).ok_or(SquareError::BadRank)?;
        if rank > 8 || rank == 0 {
            return Err(SquareError::OffBoard);
        }

        Ok(Square{rank: rank as usize - 1, file: file})
    }
}

impl FromStr for Move {
    type Err = MoveError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let squares: Vec<&str> = text.split_whitespace().collect();
        if squares.len() != 2 {
            return Err(MoveError::WrongFormat);
        }
        let sq1 = Square::from_str(squares[0]).ok().ok_or(MoveError::BadSquare)?;
        let sq2 = Square::from_str(squares[1]).ok().ok_or(MoveError::BadSquare)?;
        Ok(Move {from: sq1, to: sq2})
    }
}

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

fn print_board(board: &Board) {
    let labels: [&str; 9] = [" ","a", "b", "c", "d", "e", "f", "g", "h"];
    for el in labels{
        print!("{el}");
    }
    println!();
    for i in (1..9).rev() {
        print!("{i}");
        for j in 0..8 {
            print!("{}", match board.get(Square{rank: i - 1, file: j}) {
                Some(piece) => piece.char_display(),
                None => '.',
            });
        }
        print!("{i}");
        println!();
    }
    for el in labels{
        print!("{el}");
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Board {
        let mut board = Board::new();
        let knight = Piece {
            kind: Kind::Knight,
            color: Color::White,
        };
        let rook = Piece {
            kind: Kind::Rook,
            color: Color::White,
        };
        board.set(Square { rank: 0, file: 0 }, knight);
        board.set(Square { rank: 7, file: 7 }, knight);
        board.set(Square { rank: 2, file: 2 }, rook);
        board.set(Square { rank: 2, file: 6 }, rook);
        board.set(Square { rank: 5, file: 2 }, rook);
        board
    }

    fn bishop_setup() -> Board {
        let bishop = Piece {
            kind: Kind::Bishop,
            color: Color::White,
        };
        let mut board = Board::new();
        board.set(Square { rank: 3, file: 3 }, bishop);
        board.set(Square { rank: 5, file: 5 }, bishop);
        board.set(Square { rank: 1, file: 1 }, bishop);
        board.set(Square { rank: 1, file: 5 }, bishop);
        board.set(Square { rank: 5, file: 1 }, bishop);
        board
    }

    fn queen_setup() -> Board {
        let queen = Piece {
            kind: Kind::Queen,
            color: Color::White,
        };
        let mut board = Board::new();
        board.set(Square { rank: 3, file: 3 }, queen);
        board.set(Square { rank: 5, file: 5 }, queen);
        board.set(Square { rank: 1, file: 1 }, queen);
        board.set(Square { rank: 1, file: 5 }, queen);
        board.set(Square { rank: 5, file: 1 }, queen);
        board.set(Square { rank: 3, file: 5 }, queen);
        board.set(Square { rank: 3, file: 1 }, queen);
        board.set(Square { rank: 5, file: 3 }, queen);
        board.set(Square { rank: 1, file: 3 }, queen);
        board
    }

    fn king_and_pawns_setup() -> Board {
        let king = Piece {
            kind: Kind::King,
            color: Color::White,
        };
        let pawn_w = Piece {
            kind: Kind::Pawn,
            color: Color::White,
        };
        let pawn_b = Piece {
            kind: Kind::Pawn,
            color: Color::Black,
        };
        let mut board = Board::new();
        board.set(Square { rank: 2, file: 0 }, king);
        board.set(Square { rank: 3, file: 3 }, pawn_w);
        board.set(Square { rank: 4, file: 4 }, pawn_b);
        board
    }

    fn mv(rank_from: usize, file_from: usize, rank_to: usize, file_to: usize) -> Move {
        Move { from: Square { rank: rank_from, file: file_from }, to: Square { rank: rank_to, file: file_to } }
    }

    #[test]
    fn legal_knight_move_0_0_1_2() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(0, 0, 1, 2)), true);
    }

    #[test]
    fn legal_knight_move_0_0_2_1() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(0, 0, 2, 1)), true);
    }

    #[test]
    fn illegal_knight_move_0_0_2_2() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(0, 0, 2, 2)), false);
    }

    #[test]
    fn illegal_knight_move_0_0_1_1() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(0, 0, 1, 1)), false);
    }

    #[test]
    fn illegal_knight_move_out_of_board() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(7, 7, 8, 9)), false);
    }

    #[test]
    fn legal_knight_move_7_7_6_5() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(7, 7, 6, 5)), true);
    }

    #[test]
    fn legal_knight_move_7_7_5_6() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(7, 7, 5, 6)), true);
    }

    #[test]
    fn legal_rook_move_right() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 2, 2, 3)), true);
    }

    #[test]
    fn legal_rook_move_up() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 2, 3, 2)), true);
    }

    #[test]
    fn illegal_rook_move_2_2_3_3() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 2, 3, 3)), false);
    }

    #[test]
    fn illegal_rook_move_self_move() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 2, 2, 2)), false);
    }

    #[test]
    fn illegal_rook_move_blocked_right() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 2, 2, 7)), false);
    }

    #[test]
    fn illegal_rook_move_blocked_up() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 2, 7, 2)), false);
    }

    #[test]
    fn illegal_rook_move_blocked_down() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(5, 2, 0, 2)), false);
    }

    #[test]
    fn illegal_rook_move_blocked_left() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 6, 2, 0)), false);
    }

    #[test]
    fn legal_rook_move_left() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 2, 2, 0)), true);
    }

    #[test]
    fn legal_rook_move_down() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(2, 2, 0, 2)), true);
    }

    #[test]
    fn legal_rook_move_down_with_capture() {
        let board = setup();
        assert_eq!(board.is_legal_geometry(mv(5, 2, 2, 2)), true);
    }

    #[test]
    fn legal_bishop_move_up_left() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 2)), true);
    }

    #[test]
    fn legal_bishop_move_up_right() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 4)), true);
    }

    #[test]
    fn legal_bishop_move_down_left() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 2, 2)), true);
    }

    #[test]
    fn legal_bishop_move_down_right() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 2, 4)), true);
    }

    #[test]
    fn legal_bishop_move_up_left_with_capture() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 5, 1)), true);
    }

    #[test]
    fn legal_bishop_move_up_right_with_capture() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 5, 5)), true);
    }

    #[test]
    fn legal_bishop_move_down_left_with_capture() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 1, 1)), true);
    }

    #[test]
    fn legal_bishop_move_down_right_with_capture() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 1, 5)), true);
    }

    #[test]
    fn illegal_bishop_move_up_left_blocked() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 6, 0)), false);
    }

    #[test]
    fn illegal_bishop_move_up_right_blocked() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 6, 6)), false);
    }

    #[test]
    fn illegal_bishop_move_down_left_blocked() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 0, 0)), false);
    }

    #[test]
    fn illegal_bishop_move_down_right_blocked() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 0, 6)), false);
    }

    #[test]
    fn illegal_bishop_self_move() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 3, 3)), false);
    }

    #[test]
    fn illegal_bishop_rook_move() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 5, 3)), false);
    }

    #[test]
    fn illegal_bishop_knight_move() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 5, 4)), false);
    }

    #[test]
    fn illegal_bishop_out_of_board_move() {
        let board = bishop_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 9, 9)), false);
    }

    #[test]
    fn legal_queen_move_up() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 3)), true);
    }

    #[test]
    fn legal_queen_move_down() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 2, 3)), true);
    }

    #[test]
    fn legal_queen_move_right() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 3, 4)), true);
    }

    #[test]
    fn legal_queen_move_left() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 3, 2)), true);
    }

    #[test]
    fn legal_queen_move_up_left() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 2)), true);
    }

    #[test]
    fn legal_queen_move_up_right() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 4)), true);
    }

    #[test]
    fn legal_queen_move_down_left() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 2, 2)), true);
    }

    #[test]
    fn legal_queen_move_down_right() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 2, 4)), true);
    }

    #[test]
    fn legal_queen_move_up_capture() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 5, 3)), true);
    }

    #[test]
    fn legal_queen_move_down_capture() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 1, 3)), true);
    }

    #[test]
    fn legal_queen_move_right_capture() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 3, 5)), true);
    }

    #[test]
    fn legal_queen_move_left_capture() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 3, 1)), true);
    }

    #[test]
    fn legal_queen_move_up_left_capture() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 5, 1)), true);
    }

    #[test]
    fn legal_queen_move_up_right_capture() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 5, 5)), true);
    }

    #[test]
    fn legal_queen_move_down_left_capture() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 1, 1)), true);
    }

    #[test]
    fn legal_queen_move_down_right_capture() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 1, 5)), true);
    }

    #[test]
    fn illegal_queen_move_up_blocked() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 6, 3)), false);
    }

    #[test]
    fn illegal_queen_move_down_blocked() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 0, 3)), false);
    }

    #[test]
    fn illegal_queen_move_left_blocked() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 3, 0)), false);
    }

    #[test]
    fn illegal_queen_move_right_blocked() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 3, 6)), false);
    }

    #[test]
    fn illegal_queen_move_up_left_blocked() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 6, 0)), false);
    }

    #[test]
    fn illegal_queen_move_up_right_blocked() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 6, 6)), false);
    }

    #[test]
    fn illegal_queen_move_down_left_blocked() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 0, 0)), false);
    }

    #[test]
    fn illegal_queen_move_down_right_blocked() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 0, 6)), false);
    }

    #[test]
    fn illegal_queen_knight_move() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 5)), false);
    }

    #[test]
    fn illegal_queen_self_move() {
        let board = queen_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 3, 3)), false);
    }

    #[test]
    fn legal_king_move_diagonal() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(2, 0, 1, 1)), true);
    }

    #[test]
    fn legal_king_move_horizontal() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(2, 0, 2, 1)), true);
    }

    #[test]
    fn legal_king_move_vertical() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(2, 0, 3, 0)), true);
    }

    #[test]
    fn illegal_king_move_horizontal() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(2, 0, 2, 2)), false);
    }

    #[test]
    fn illegal_king_move_vertical() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(2, 0, 4, 0)), false);
    }

    #[test]
    fn illegal_king_move_diagonal() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(2, 0, 4, 4)), false);
    }

    #[test]
    fn illegal_king_self_move() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(2, 0, 2, 0)), false);
    }

    #[test]
    fn legal_pawn_move_white_forward_right() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 4)), true);
    }
    
    #[test]
    fn legal_pawn_move_white_forward_left() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 2)), true);
    }

    #[test]
    fn legal_pawn_move_black_forward_right() { // From the pawns point of view
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(4, 4, 3, 3)), true);
    }

    #[test]
    fn legal_pawn_move_black_forward_left() { // From the pawns point of view
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(4, 4, 3, 5)), true);
    }

    #[test]
    fn illegal_pawn_move_white_forward() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 3)), false);
    }

    #[test]
    fn illegal_pawn_move_black_forward() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(4, 4, 3, 4)), false);
    }

    #[test]
    fn illegal_pawn_move_white_backward_move() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 2, 4)), false);
    }

    #[test]
    fn illegal_pawn_move_black_backward_move() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(4, 4, 5, 3)), false);
    }

    #[test]
    fn illegal_pawn_move_white_2_left() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(3, 3, 4, 1)), false);
    }

    #[test]
    fn legal_capture_legal_geometry() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_capture(mv(4, 4, 3, 3)), true);
    }

    #[test]
    fn capture_rejected_when_geometry_wrong() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_capture(mv(4, 4, 2, 0)), false);
    }

    #[test]
    fn capture_rejected_when_destination_empty() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_capture(mv(4, 4, 3, 5)), false);
    }

    #[test]
    fn illegal_capture_illegal_geometry() {
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_capture(mv(4, 4, 5, 3)), false);
    }

    #[test]
    fn apply_move_rejected_when_geometry_wrong() {
        let mut board = king_and_pawns_setup();
        assert_eq!(board.piece_count(), 3);
        assert_eq!(board.apply_move(mv(4, 4, 5, 3)), Err(MoveError::IllegalMove));
        assert_eq!(board.piece_count(), 3);
        let Some(_piece) = board.get(Square { rank: 4, file: 4 }) else {panic!("Piece moved despite rejection")};
    }

    #[test]
    fn apply_move_rejected_when_no_capture() {
        let mut board = king_and_pawns_setup();
        assert_eq!(board.piece_count(), 3);
        assert_eq!(board.apply_move(mv(4, 4, 3, 5)), Err(MoveError::NotACapture));
        assert_eq!(board.piece_count(), 3);
        let Some(_piece) = board.get(Square { rank: 4, file: 4 }) else {panic!("Piece moved despite rejection")};
    }

    #[test]
    fn apply_move_legal() {
        let mut board = king_and_pawns_setup();
        assert_eq!(board.piece_count(), 3);
        assert_eq!(board.apply_move(mv(4, 4, 3, 3)), Ok(()));
        assert_eq!(board.piece_count(), 2);
        assert_eq!(board.get(Square { rank: 4, file: 4 }).is_some(), false);
        assert_eq!(board.get(Square { rank: 3, file: 3 }).unwrap().color, Color::Black);
    }

    #[test]
    fn apply_move_empty_starting_square() {
        let mut board = Board::new();
        assert_eq!(board.apply_move(mv(2, 3, 4, 4)), Err(MoveError::NoPiece));
    }

    #[test]
    fn apply_move_off_board_start() {
        let mut board = Board::new();
        assert_eq!(board.apply_move(mv(9, 10, 3, 3)), Err(MoveError::StartOffBoard));
    }

    #[test]
    fn apply_move_off_board_destination() {
        let mut board = king_and_pawns_setup();
        assert_eq!(board.apply_move(mv(3, 3, 9, 7)), Err(MoveError::EndOffBoard));
    }

    #[test]
    fn all_captures_test() {
        let board = king_and_pawns_setup();
        let game = Game {board};
        assert_eq!(game.all_captures().len(), 2);
        assert_eq!(game.all_captures().contains(&mv(3, 3, 4, 4)), true);
        assert_eq!(game.all_captures().contains(&mv(4, 4, 3, 3)), true);
        assert_eq!(game.is_won(), false);
        assert_eq!(game.is_stuck(), false);
        assert_eq!(game.is_empty(), false);
    }

    #[test]
    fn win_condition() {
        let mut board = Board::new();
        let king = Piece {kind: Kind::King, color: Color::Black};
        board.set(Square { rank: 3, file: 2 }, king);
        let game = Game {board};
        assert_eq!(game.is_won(), true);
        assert_eq!(game.is_stuck(), false);
        assert_eq!(game.is_empty(), false);
    }

    #[test]
    fn stuck_condition() {
        let mut board = Board::new();
        let king = Piece {kind: Kind::King, color: Color::Black};
        board.set(Square { rank: 3, file: 2 }, king);
        board.set(Square { rank: 5, file: 5 }, king);
        let game = Game {board};
        assert_eq!(game.is_won(), false);
        assert_eq!(game.is_stuck(), true);
        assert_eq!(game.is_empty(), false);
    }

    #[test]
    fn empty_board() {
        let board = Board::new();
        let game = Game {board};
        assert_eq!(game.is_empty(), true);
        assert_eq!(game.is_won(), false);
        assert_eq!(game.is_stuck(), false);
    }

    #[test]
    fn square_parsing_test() {
        assert_eq!(Square::from_str("a4"), Ok(Square { rank: 3, file: 0 }));
        assert_eq!(Square::from_str("a1"), Ok(Square { rank: 0, file: 0 }));
        assert_eq!(Square::from_str("d3"), Ok(Square { rank: 2, file: 3 }));
        assert_eq!(Square::from_str("D3"), Ok(Square { rank: 2, file: 3 }));
        assert_eq!(Square::from_str("z4"), Err(SquareError::OffBoard));
        assert_eq!(Square::from_str("24"), Err(SquareError::BadFile));
        assert_eq!(Square::from_str("2a"), Err(SquareError::BadFile));
        assert_eq!(Square::from_str("a9"), Err(SquareError::OffBoard));
        assert_eq!(Square::from_str("a12"), Err(SquareError::WrongFormat));
        assert_eq!(Square::from_str(""), Err(SquareError::WrongFormat));
        assert_eq!(Square::from_str("a0"), Err(SquareError::OffBoard));
    }

    #[test]
    fn move_parsing_test() {
        assert_eq!(Move::from_str("a4 b3"), Ok(mv(3, 0, 2, 1)));
        assert_eq!(Move::from_str("a4 b3    "), Ok(mv(3, 0, 2, 1)));
        assert_eq!(Move::from_str("     a4   b3     "), Ok(mv(3, 0, 2, 1)));
        assert_eq!(Move::from_str("a6 b3"), Ok(mv(5, 0, 2, 1)));
        assert_eq!(Move::from_str(""), Err(MoveError::WrongFormat));
        assert_eq!(Move::from_str("a4"), Err(MoveError::WrongFormat));
        assert_eq!(Move::from_str("a 4 b 3"), Err(MoveError::WrongFormat));
        assert_eq!(Move::from_str("a4b3"), Err(MoveError::WrongFormat));
    }

    #[test]
    fn from_char_test() {
        let chars = ['K', 'Q', 'N', 'R', 'B', 'P'];
        let kinds = [Kind::King, Kind::Queen, Kind::Knight, Kind::Rook, Kind::Bishop, Kind::Pawn];
        for i in 0..6 {
            assert_eq!(Piece::from_char(chars[i]), Some(Piece { kind: kinds[i], color: Color::White }));
            assert_eq!(Piece::from_char(chars[i].to_ascii_lowercase()), Some(Piece { kind: kinds[i], color: Color::Black }));
        }
        assert_eq!(Piece::from_char('п'), None);
        assert_eq!(Piece::from_char('H'), None);
        assert_eq!(Piece::from_char(' '), None);
        assert_eq!(Piece::from_char('.'), None);
    }

    #[test]
    fn load_board_valid_input() {
        let board = Board::from_str("ra7 Qd3").unwrap();
        assert_eq!(board.get(Square { rank: 6, file: 0 }), Some(Piece {kind: Kind::Rook, color: Color::Black}));
        assert_eq!(board.get(Square { rank: 2, file: 3 }), Some(Piece {kind: Kind::Queen, color: Color::White}));
        assert_eq!(board.piece_count(), 2);
    }

    #[test]
    fn load_board_valid_input_with_whitespace() {
        let board = Board::from_str("   ra7       Qd3    ").unwrap();
        assert_eq!(board.get(Square { rank: 6, file: 0 }), Some(Piece {kind: Kind::Rook, color: Color::Black}));
        assert_eq!(board.get(Square { rank: 2, file: 3 }), Some(Piece {kind: Kind::Queen, color: Color::White}));
        assert_eq!(board.piece_count(), 2);
    }

    #[test]
    fn load_board_invalid_input() {
        assert_eq!(Board::from_str("xa7").unwrap_err(), PlacingError::BadPieceLetter);
        assert_eq!(Board::from_str("ri9").unwrap_err(), PlacingError::BadSquare);
        assert_eq!(Board::from_str("r").unwrap_err(), PlacingError::BadFormat);
        assert_eq!(Board::from_str("ra7 Qa7").unwrap_err(), PlacingError::SharedSquare);
    }

    #[test]
    fn load_board_empty_board() {
        let board = Board::from_str("").unwrap();
        let game = Game {board};
        assert_eq!(game.is_empty(), true);
    }
}