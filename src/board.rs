use super::piece::Piece;
use super::square::Square;
use super::moves::Move;
use super::enums::MoveError;
use super::enums::Kind;
use super::enums::Color;
use super::enums::PlacingError;
use std::fmt::{self};
use std::str::FromStr;

#[derive(Debug)]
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