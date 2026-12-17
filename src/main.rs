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

struct Board {
    squares: [[Option<Piece>; 8]; 8],
}

impl Board {
    fn new() -> Self {
        Board {
            squares: [[None; 8]; 8],
        }
    }

    fn set(&mut self, rank: usize, file: usize, piece: Piece) {
        self.squares[rank][file] = Some(piece);
    }

    fn get(&self, rank: usize, file: usize) -> Option<Piece> {
        self.squares[rank][file]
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
    println!("{}", king.char_display());
    let mut board = Board::new();
    board.set(1, 1, pawn);
    board.set(2, 4, king);
    board.set(7, 7, rook);
    print_board(&board);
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
            print!("{}", match board.get(i - 1, j) {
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