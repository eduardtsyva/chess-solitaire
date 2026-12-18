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

struct Board {
    squares: [[Option<Piece>; 8]; 8],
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

    fn apply_move(&mut self, mv: Move) -> Result<(), &str>{
        let Some(piece) = self.get(mv.from) else {
            return Err("From square is empty");
        };
        self.clear(mv.from);
        self.set(mv.to, piece);
        Ok(())
    }

    fn is_legal_move(&self, mv: Move) -> bool {
        if mv.to.rank > 7 || mv.to.file > 7 {
            return false;
        }
        if mv.from.rank > 7 || mv.from.file > 7 {
            return false;
        }
        let Some(piece) = self.get(mv.from) else {
            return false;
        };
        match piece.kind {
            Kind::Knight => {
                let rank_diff = mv.from.rank.abs_diff(mv.to.rank);
                let file_diff = mv.from.file.abs_diff(mv.to.file);
                match (rank_diff, file_diff) {
                    (2, 1) => true,
                    (1, 2) => true,
                    _ => false,
                }
            },
            _ => false,
        }
    }
}

fn main() {
    let king = Piece {
        kind: Kind::King,
        color: Color::Black,
    };
    let pawn = Piece {
        kind: Kind::Pawn,
        color: Color::White,
    };
    let rook = Piece {
        kind: Kind::Rook,
        color: Color::White,
    };
    let knight = Piece {
        kind: Kind::Knight,
        color: Color::White,
    };
    let mut board = Board::new();
    // board.set(Square{rank: 0, file: 0}, pawn);
    // board.set(Square{rank: 2, file: 4}, king);
    // board.set(Square{rank: 7, file: 7}, rook);
    board.set(Square{rank: 0, file: 0}, knight);
    print_board(&board);
    // let mv = Move { from: Square { rank: 0, file: 0 }, to: Square { rank: 2, file: 2 } };
    // let res = board.apply_move(mv);
    // if let Err(e) = res {println!("{e}");};
    print_board(&board);
    let mv = Move { from: Square { rank: 0, file: 0 }, to: Square { rank: 1, file: 2 } };
    println!("{}", board.is_legal_move(mv));
    let mv = Move { from: Square { rank: 0, file: 0 }, to: Square { rank: 2, file: 1 } };
    println!("{}", board.is_legal_move(mv));
    let mv = Move { from: Square { rank: 0, file: 0 }, to: Square { rank: 2, file: 2 } };
    println!("{}", board.is_legal_move(mv));
    let mv = Move { from: Square { rank: 0, file: 0 }, to: Square { rank: 7, file: 7 } };
    println!("{}", board.is_legal_move(mv));
    let res = board.apply_move(mv);
    if let Err(e) = res {println!("{e}");};
    let mv = Move { from: Square { rank: 8, file: 7 }, to: Square { rank: 8, file: 9 } };
    println!("{}", board.is_legal_move(mv));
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