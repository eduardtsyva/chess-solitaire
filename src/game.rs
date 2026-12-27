use crate::enums::MoveError;

use super::board::Board;
use super::moves::Move;
use super::square::Square;

pub struct Game {
    pub board: Board,
    history: Vec<Board>,
}

impl Game {
    pub fn new(board: Board) -> Self {
        Game {
            board,
            history: Vec::new(),
        }
    }

    pub fn apply_move(&mut self, mv: Move) -> Result<(), MoveError> {
        let previous_board = self.board.clone();
        self.board.apply_move(mv)?;
        self.history.push(previous_board);
        Ok(())
    }

    pub fn all_captures(&self) -> Vec<Move> {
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
                let mv: Move = Move {
                    from: *from,
                    to: *to,
                };
                if self.board.is_legal_capture(mv) {
                    legal_captures.push(mv);
                }
            }
        }
        legal_captures
    }

    pub fn is_won(&self) -> bool {
        self.board.piece_count() == 1
    }

    pub fn is_stuck(&self) -> bool {
        self.board.piece_count() > 1 && self.all_captures().is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.board.piece_count() == 0
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous_board) = self.history.pop() else {
            return false;
        };
        self.board = previous_board;
        true
    }

    pub fn restart(&mut self) {
        if !self.history.is_empty() {
            self.board = self.history[0].clone();
            self.history.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enums::Color;
    use crate::enums::Kind;
    use crate::piece::Piece;
    use std::str::FromStr;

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
    fn all_captures_test() {
        let board = king_and_pawns_setup();
        let game = Game::new(board);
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
        let king = Piece {
            kind: Kind::King,
            color: Color::Black,
        };
        board.set(Square { rank: 3, file: 2 }, king);
        let game = Game::new(board);
        assert_eq!(game.is_won(), true);
        assert_eq!(game.is_stuck(), false);
        assert_eq!(game.is_empty(), false);
    }

    #[test]
    fn stuck_condition() {
        let mut board = Board::new();
        let king = Piece {
            kind: Kind::King,
            color: Color::Black,
        };
        board.set(Square { rank: 3, file: 2 }, king);
        board.set(Square { rank: 5, file: 5 }, king);
        let game = Game::new(board);
        assert_eq!(game.is_won(), false);
        assert_eq!(game.is_stuck(), true);
        assert_eq!(game.is_empty(), false);
    }

    #[test]
    fn empty_board() {
        let board = Board::new();
        let game = Game::new(board);
        assert_eq!(game.is_empty(), true);
        assert_eq!(game.is_won(), false);
        assert_eq!(game.is_stuck(), false);
    }

    #[test]
    fn load_board_empty_board() {
        let board = Board::from_str("").unwrap();
        let game = Game::new(board);
        assert_eq!(game.is_empty(), true);
    }

    #[test]
    fn undo_empty_history() {
        let board = Board::new();
        let mut game = Game::new(board);

        assert!(!game.undo());
    }

    #[test]
    fn undo_successful_move() {
        let board = Board::from_str("Ra1 pa5 nb7").unwrap();
        let mut game = Game::new(board);
        let original = game.board.clone();
        game.apply_move(Move {
            from: Square::from_str("a1").unwrap(),
            to: Square::from_str("a5").unwrap(),
        })
        .unwrap();

        assert!(game.undo());
        assert_eq!(game.board, original);
    }

    #[test]
    fn undo_multiple_successful_moves() {
        let board = Board::from_str("Ra1 pa5 nb7").unwrap();
        let mut game = Game::new(board);
        let original = game.board.clone();
        game.apply_move(Move {
            from: Square::from_str("a1").unwrap(),
            to: Square::from_str("a5").unwrap(),
        })
        .unwrap();
        game.apply_move(Move {
            from: Square::from_str("b7").unwrap(),
            to: Square::from_str("a5").unwrap(),
        })
        .unwrap();

        assert!(game.undo());
        assert!(game.undo());
        assert_eq!(game.board, original);
    }

    #[test]
    fn undo_rejected_move() {
        let mut game = Game::new(Board::new());
        game.apply_move(Move {
            from: Square::from_str("a1").unwrap(),
            to: Square::from_str("b2").unwrap(),
        })
        .unwrap();
        assert!(!game.undo());
    }

    #[test]
    fn restart_test_empty_board() {
        let mut game = Game::new(Board::new());
        game.restart();
    }

    #[test]
    fn restart_after_valid_moves() {
        let mut game = Game::new(Board::from_str("Ra1 pa5 nb7").unwrap());
        let original = game.board.clone();
        game.apply_move(Move {
            from: Square::from_str("a1").unwrap(),
            to: Square::from_str("a5").unwrap(),
        })
        .unwrap();
        game.apply_move(Move {
            from: Square::from_str("b7").unwrap(),
            to: Square::from_str("a5").unwrap(),
        })
        .unwrap();

        game.restart();

        assert_eq!(original, game.board);
    }
}
