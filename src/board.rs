use super::enums::Color;
use super::enums::Kind;
use super::enums::MoveError;
use super::enums::PlacingError;
use super::moves::Move;
use super::piece::Piece;
use super::square::Square;
use std::collections::HashSet;
use std::fmt::{self};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Copy, Eq, Hash)]
pub struct Board {
    squares: [[Option<Piece>; 8]; 8],
}

impl Board {
    pub fn new() -> Self {
        Board {
            squares: [[None; 8]; 8],
        }
    }

    pub fn set(&mut self, square: Square, piece: Piece) {
        self.squares[square.rank][square.file] = Some(piece);
    }

    pub fn get(&self, square: Square) -> Option<Piece> {
        self.squares[square.rank][square.file]
    }

    fn clear(&mut self, square: Square) {
        self.squares[square.rank][square.file] = None;
    }

    pub fn all_captures(&self) -> Vec<Move> {
        let mut legal_captures: Vec<Move> = Vec::new();
        let mut pieces_locations: Vec<Square> = Vec::new();
        for i in 0..8 {
            for j in 0..8 {
                if self.get(Square { rank: i, file: j }).is_some() {
                    pieces_locations.push(Square { rank: i, file: j });
                }
            }
        }
        for from in &pieces_locations {
            for to in &pieces_locations {
                let mv: Move = Move {
                    from: *from,
                    to: *to,
                };
                if self.is_legal_capture(mv) {
                    legal_captures.push(mv);
                }
            }
        }
        legal_captures
    }

    fn solve_recursive(&mut self, unsolvable: &mut HashSet<Board>) -> Option<Vec<Move>> {
        let original_board = *self;
        if unsolvable.contains(self) {
            return None;
        }
        let captures = self.all_captures();
        if self.piece_count() == 1 {
            return Some(Vec::new());
        }
        if captures.is_empty() {
            unsolvable.insert(*self);
            return None;
        }

        for mv in captures {
            self.apply_move(mv)
                .expect("captures come from all_captures");
            let result = self.solve_recursive(unsolvable);
            if let Some(mut res) = result {
                let mut sequence = Vec::new();
                sequence.push(mv);
                sequence.append(&mut res);
                *self = original_board;
                return Some(sequence);
            }
            *self = original_board;
        }
        unsolvable.insert(*self);
        None
    }

    pub fn solve(&self) -> Option<Vec<Move>> {
        let mut unsolvable = HashSet::new();
        let mut copy = *self;
        copy.solve_recursive(&mut unsolvable)
    }

    pub fn piece_count(&self) -> usize {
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

    pub fn apply_move(&mut self, mv: Move) -> Result<(), MoveError> {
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
        let diff: i32 = std::cmp::max(
            mv.from.rank.abs_diff(mv.to.rank),
            mv.from.file.abs_diff(mv.to.file),
        ) as i32;
        for i in 1..diff {
            if self
                .get(Square {
                    rank: (mv.from.rank as i32 + i * rank_step) as usize,
                    file: (mv.from.file as i32 + i * file_step) as usize,
                })
                .is_some()
            {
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
            Kind::Knight => matches!((rank_diff, file_diff), (2, 1) | (1, 2)),
            Kind::Rook => self.is_legal_rook_move(mv),
            Kind::Bishop => self.is_legal_bishop_move(mv, rank_diff, file_diff),
            Kind::Queen => {
                self.is_legal_bishop_move(mv, rank_diff, file_diff) || self.is_legal_rook_move(mv)
            }
            Kind::King => rank_diff <= 1 && file_diff <= 1,
            Kind::Pawn => {
                let direction = match piece.color {
                    Color::White => 1,
                    Color::Black => -1,
                };
                mv.to.rank as i32 - mv.from.rank as i32 == direction && file_diff == 1
            }
        }
    }

    pub fn is_legal_capture(&self, mv: Move) -> bool {
        self.is_legal_geometry(mv) && self.get(mv.to).is_some()
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let labels: [&str; 9] = [" ", "a", "b", "c", "d", "e", "f", "g", "h"];
        for el in labels {
            write!(f, "{el}")?;
        }
        writeln!(f)?;
        for i in (1..9).rev() {
            write!(f, "{i}")?;
            for j in 0..8 {
                write!(
                    f,
                    "{}",
                    match self.get(Square {
                        rank: i - 1,
                        file: j
                    }) {
                        Some(piece) => piece.char_display(),
                        None => '.',
                    }
                )?;
            }
            write!(f, "{i}")?;
            writeln!(f)?;
        }
        for el in labels {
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
            let piece =
                Piece::from_char(chars.next().unwrap()).ok_or(PlacingError::BadPieceLetter)?;
            let square = Square::from_str(chars.as_str())
                .ok()
                .ok_or(PlacingError::BadSquare)?;
            if board.get(square).is_some() {
                return Err(PlacingError::SharedSquare);
            }
            board.set(square, piece);
        }
        Ok(board)
    }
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
        Move {
            from: Square {
                rank: rank_from,
                file: file_from,
            },
            to: Square {
                rank: rank_to,
                file: file_to,
            },
        }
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
    fn legal_pawn_move_black_forward_right() {
        // From the pawns point of view
        let board = king_and_pawns_setup();
        assert_eq!(board.is_legal_geometry(mv(4, 4, 3, 3)), true);
    }

    #[test]
    fn legal_pawn_move_black_forward_left() {
        // From the pawns point of view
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
        assert_eq!(
            board.apply_move(mv(4, 4, 5, 3)),
            Err(MoveError::IllegalMove)
        );
        assert_eq!(board.piece_count(), 3);
        let Some(_piece) = board.get(Square { rank: 4, file: 4 }) else {
            panic!("Piece moved despite rejection")
        };
    }

    #[test]
    fn apply_move_rejected_when_no_capture() {
        let mut board = king_and_pawns_setup();
        assert_eq!(board.piece_count(), 3);
        assert_eq!(
            board.apply_move(mv(4, 4, 3, 5)),
            Err(MoveError::NotACapture)
        );
        assert_eq!(board.piece_count(), 3);
        let Some(_piece) = board.get(Square { rank: 4, file: 4 }) else {
            panic!("Piece moved despite rejection")
        };
    }

    #[test]
    fn apply_move_legal() {
        let mut board = king_and_pawns_setup();
        assert_eq!(board.piece_count(), 3);
        assert_eq!(board.apply_move(mv(4, 4, 3, 3)), Ok(()));
        assert_eq!(board.piece_count(), 2);
        assert_eq!(board.get(Square { rank: 4, file: 4 }).is_some(), false);
        assert_eq!(
            board.get(Square { rank: 3, file: 3 }).unwrap().color,
            Color::Black
        );
    }

    #[test]
    fn apply_move_empty_starting_square() {
        let mut board = Board::new();
        assert_eq!(board.apply_move(mv(2, 3, 4, 4)), Err(MoveError::NoPiece));
    }

    #[test]
    fn apply_move_off_board_start() {
        let mut board = Board::new();
        assert_eq!(
            board.apply_move(mv(9, 10, 3, 3)),
            Err(MoveError::StartOffBoard)
        );
    }

    #[test]
    fn apply_move_off_board_destination() {
        let mut board = king_and_pawns_setup();
        assert_eq!(
            board.apply_move(mv(3, 3, 9, 7)),
            Err(MoveError::EndOffBoard)
        );
    }

    #[test]
    fn load_board_valid_input() {
        let board = Board::from_str("ra7 Qd3").unwrap();
        assert_eq!(
            board.get(Square { rank: 6, file: 0 }),
            Some(Piece {
                kind: Kind::Rook,
                color: Color::Black
            })
        );
        assert_eq!(
            board.get(Square { rank: 2, file: 3 }),
            Some(Piece {
                kind: Kind::Queen,
                color: Color::White
            })
        );
        assert_eq!(board.piece_count(), 2);
    }

    #[test]
    fn load_board_valid_input_with_whitespace() {
        let board = Board::from_str("   ra7       Qd3    ").unwrap();
        assert_eq!(
            board.get(Square { rank: 6, file: 0 }),
            Some(Piece {
                kind: Kind::Rook,
                color: Color::Black
            })
        );
        assert_eq!(
            board.get(Square { rank: 2, file: 3 }),
            Some(Piece {
                kind: Kind::Queen,
                color: Color::White
            })
        );
        assert_eq!(board.piece_count(), 2);
    }

    #[test]
    fn load_board_invalid_input() {
        assert_eq!(
            Board::from_str("xa7").unwrap_err(),
            PlacingError::BadPieceLetter
        );
        assert_eq!(Board::from_str("ri9").unwrap_err(), PlacingError::BadSquare);
        assert_eq!(Board::from_str("r").unwrap_err(), PlacingError::BadFormat);
        assert_eq!(
            Board::from_str("ra7 Qa7").unwrap_err(),
            PlacingError::SharedSquare
        );
    }

    #[test]
    fn solve_test_successful() {
        let mut board = Board::from_str("Ra1 pa5 nb7").unwrap();
        let result = board.solve().unwrap();
        assert_eq!(result.len(), 2);
        for mv in result {
            board.apply_move(mv).unwrap();
        }
        assert!(board.piece_count() == 1);
    }

    #[test]
    fn solve_test_successful_1_piece() {
        let board = Board::from_str("Ra1").unwrap();
        let result = board.solve().unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn solve_test_no_solution() {
        let board = Board::from_str("Ra1 pa5 kh8").unwrap();
        assert_eq!(board.solve(), None);
    }

    #[test]
    fn solve_not_changing_board() {
        let board = Board::from_str("Ra1 pa5 nb7").unwrap();
        let original = board.clone();
        let _ = board.solve();

        assert_eq!(original, board);
    }

    #[test]
    fn solve_empty_board() {
        let board = Board::new();
        assert_eq!(board.solve(), None);
    }

    #[test]
    fn solve_backtracking_test() {
        let mut board = Board::from_str("Ra1 ra3 bc3").unwrap();
        let solution = board.solve().unwrap();
        assert_eq!(solution.len(), 2);
        for mv in solution {
            let _ = board.apply_move(mv);
        }
        assert!(board.piece_count() == 1);
    }
}
