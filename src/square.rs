use super::enums::SquareError;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Square {
    pub rank: usize,
    pub file: usize,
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
        let letters = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];
        let file = letters
            .iter()
            .position(|&file_char| file_char == file.to_ascii_lowercase())
            .ok_or(SquareError::OffBoard)?;
        let rank = chars.next().ok_or(SquareError::WrongFormat)?;
        let rank = rank.to_digit(10).ok_or(SquareError::BadRank)?;
        if rank > 8 || rank == 0 {
            return Err(SquareError::OffBoard);
        }

        Ok(Square {
            rank: rank as usize - 1,
            file,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
