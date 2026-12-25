use std::str::FromStr;
use super::enums::MoveError;
use super::square::Square;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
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