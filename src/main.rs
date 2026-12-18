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

    fn is_legal_rook_move(&self, mv: Move) -> bool {
        if mv.to.rank != mv.from.rank && mv.to.file != mv.from.file {
            return false;
        }
        if mv.to.rank == mv.from.rank && mv.to.file == mv.from.file {
            return false;
        }
        if mv.to.rank == mv.from.rank {
            let start = std::cmp::min(mv.from.file, mv.to.file);
            let finish = std::cmp::max(mv.from.file, mv.to.file);
            for i in start + 1..finish {
                let None = self.get(Square { rank: mv.to.rank, file: i }) else {
                    return false;
                };
            }
        }
        if mv.to.file == mv.from.file {
            let start = std::cmp::min(mv.from.rank, mv.to.rank);
            let finish = std::cmp::max(mv.from.rank, mv.to.rank);
            for i in start + 1..finish {
                let None = self.get(Square { rank: i, file: mv.from.file }) else {
                    return false;
                };
            }
        }
        true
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
            Kind::Rook => self.is_legal_rook_move(mv),
            _ => false,
        }
    }
}

fn main() {
    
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

    #[test]
    fn legal_knight_move_0_0_1_2() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 0, file: 0 },
            to: Square { rank: 1, file: 2 },
        };
        assert_eq!(board.is_legal_move(mv), true);
    }

    #[test]
    fn legal_knight_move_0_0_2_1() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 0, file: 0 },
            to: Square { rank: 2, file: 1 },
        };
        assert_eq!(board.is_legal_move(mv), true);
    }

    #[test]
    fn illegal_knight_move_0_0_2_2() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 0, file: 0 },
            to: Square { rank: 2, file: 2 },
        };
        assert_eq!(board.is_legal_move(mv), false);
    }

    #[test]
    fn illegal_knight_move_0_0_1_1() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 0, file: 0 },
            to: Square { rank: 1, file: 1 },
        };
        assert_eq!(board.is_legal_move(mv), false);
    }

    #[test]
    fn illegal_knight_move_7_7_8_9() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 7, file: 7 },
            to: Square { rank: 8, file: 9 },
        };
        assert_eq!(board.is_legal_move(mv), false);
    }

    #[test]
    fn legal_knight_move_7_7_6_5() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 7, file: 7 },
            to: Square { rank: 6, file: 5 },
        };
        assert_eq!(board.is_legal_move(mv), true);
    }

    #[test]
    fn legal_knight_move_7_7_5_6() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 7, file: 7 },
            to: Square { rank: 5, file: 6 },
        };
        assert_eq!(board.is_legal_move(mv), true);
    }

    #[test]
    fn legal_rook_move_2_2_2_3() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 2, file: 2 },
            to: Square { rank: 2, file: 3 },
        };
        assert_eq!(board.is_legal_move(mv), true);
    }

    #[test]
    fn legal_rook_move_2_2_3_2() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 2, file: 2 },
            to: Square { rank: 3, file: 2 },
        };
        assert_eq!(board.is_legal_move(mv), true);
    }

    #[test]
    fn illegal_rook_move_2_2_3_3() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 2, file: 2 },
            to: Square { rank: 3, file: 3 },
        };
        assert_eq!(board.is_legal_move(mv), false);
    }

    #[test]
    fn illegal_rook_move_2_2_2_2() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 2, file: 2 },
            to: Square { rank: 2, file: 2 },
        };
        assert_eq!(board.is_legal_move(mv), false);
    }

    #[test]
    fn illegal_rook_move_2_2_2_7() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 2, file: 2 },
            to: Square { rank: 2, file: 7 },
        };
        assert_eq!(board.is_legal_move(mv), false);
    }

    #[test]
    fn illegal_rook_move_2_2_7_2() {
        let board = setup();
        let mv = Move {
            from: Square { rank: 2, file: 2 },
            to: Square { rank: 7, file: 2 },
        };
        assert_eq!(board.is_legal_move(mv), false);
    }
}