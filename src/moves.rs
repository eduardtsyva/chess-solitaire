use super::square::Square;
use crate::enums::ParsingMoveError;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
}

impl FromStr for Move {
    type Err = ParsingMoveError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let squares: Vec<&str> = text.split_whitespace().collect();
        if squares.len() != 2 {
            return Err(ParsingMoveError::WrongFormat);
        }
        let sq1 = Square::from_str(squares[0]).map_err(ParsingMoveError::BadSquare)?;
        let sq2 = Square::from_str(squares[1]).map_err(ParsingMoveError::BadSquare)?;
        Ok(Move { from: sq1, to: sq2 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn move_parsing_test() {
        assert_eq!(Move::from_str("a4 b3"), Ok(mv(3, 0, 2, 1)));
        assert_eq!(Move::from_str("a4 b3    "), Ok(mv(3, 0, 2, 1)));
        assert_eq!(Move::from_str("     a4   b3     "), Ok(mv(3, 0, 2, 1)));
        assert_eq!(Move::from_str("a6 b3"), Ok(mv(5, 0, 2, 1)));
        assert_eq!(Move::from_str(""), Err(ParsingMoveError::WrongFormat));
        assert_eq!(Move::from_str("a4"), Err(ParsingMoveError::WrongFormat));
        assert_eq!(
            Move::from_str("a 4 b 3"),
            Err(ParsingMoveError::WrongFormat)
        );
        assert_eq!(Move::from_str("a4b3"), Err(ParsingMoveError::WrongFormat));
    }
}
