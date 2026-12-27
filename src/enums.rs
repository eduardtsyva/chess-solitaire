use std::fmt::{self};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoveError::IllegalMove => write!(f, "Not a valid move for this piece"),
            MoveError::NotACapture => write!(f, "Destination is empty"),
            MoveError::StartOffBoard => write!(f, "Start is off the board"),
            MoveError::NoPiece => write!(f, "No piece is present at the starting square"),
            MoveError::EndOffBoard => write!(f, "Destination is off the board"),
        }
    }
}

impl fmt::Display for PlacingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlacingError::BadPieceLetter => write!(
                f,
                "Not a valid piece letter, only acceptable letters are K, Q, N, B, R, P and lowercase versions of those."
            ),
            PlacingError::BadSquare => write!(f, "Not a valid square to place a piece at."),
            PlacingError::SharedSquare => write!(
                f,
                "Two pieces can not occupy the same square in the same time."
            ),
            PlacingError::BadFormat => write!(
                f,
                "Not a valid format for placing a piece, valid format should look like: \"Qe3 ra5\"."
            ),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum SquareError {
    WrongFormat,
    OffBoard,
    BadFile,
    BadRank,
}

impl fmt::Display for SquareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SquareError::BadFile => {
                write!(f, "File is not correct, must be a-h upper or lowercase")
            }
            SquareError::BadRank => write!(f, "Rank is not correct, must be 1-8"),
            SquareError::OffBoard => write!(f, "The square is off the board"),
            SquareError::WrongFormat => write!(f, "Not a correct format for the square"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum PlacingError {
    BadPieceLetter,
    BadSquare,
    SharedSquare,
    BadFormat,
}

#[derive(Debug, PartialEq)]
pub enum MoveError {
    NotACapture,
    IllegalMove,
    StartOffBoard,
    NoPiece,
    EndOffBoard,
}

#[derive(Debug, PartialEq)]
pub enum ParsingMoveError {
    BadSquare(SquareError),
    WrongFormat,
}

impl fmt::Display for ParsingMoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParsingMoveError::BadSquare(e) => write!(f, "{e}"),
            ParsingMoveError::WrongFormat => {
                write!(f, "Not a valid format, should be similar to: a1 b2")
            }
        }
    }
}
