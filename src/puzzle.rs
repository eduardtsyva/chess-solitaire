use crate::{board::Board, enums::PlacingError};
use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
struct RawPuzzlePack {
    version: u32,
    pack_name: String,
    puzzles: Vec<RawPuzzle>,
}

pub struct PuzzlePack {
    version: u32,
    pack_name: String,
    pub puzzles: Vec<Puzzle>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct RawPuzzle {
    puzzle_id: String,
    difficulty: Difficulty,
    pieces: Vec<String>,
    board_size: BoardSize,
}

pub struct Puzzle {
    pub puzzle_id: String,
    pub difficulty: Difficulty,
    pub board: Board,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct BoardSize {
    pub rows: usize,
    pub cols: usize,
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

#[derive(Debug)]
pub enum PuzzleError {
    JSONParsing(serde_json::Error),
    UnsupportedBoardSize,
    NotEnoughPieces,
    RepeatedPuzzleId,
    PiecePlacingParsing(PlacingError),
    NotSolvable,
}

impl fmt::Display for PuzzleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PuzzleError::JSONParsing(e) => write!(f, "JSON parsing error: {e}"),
            PuzzleError::UnsupportedBoardSize => write!(f, "Only supported board sizes are: 8x8"),
            PuzzleError::NotEnoughPieces => {
                write!(f, "Puzzle must contain at least 2 pieces to be eligible")
            }
            PuzzleError::RepeatedPuzzleId => {
                write!(f, "Puzzles within the same pack must all have unique ids")
            }
            PuzzleError::PiecePlacingParsing(e) => write!(f, "Piece placing error: {e}"),
            PuzzleError::NotSolvable => write!(f, "Puzzles must have a solution to be eligible"),
        }
    }
}

impl From<PlacingError> for PuzzleError {
    fn from(error: PlacingError) -> Self {
        PuzzleError::PiecePlacingParsing(error)
    }
}

impl From<serde_json::Error> for PuzzleError {
    fn from(error: serde_json::Error) -> Self {
        PuzzleError::JSONParsing(error)
    }
}

fn deserialization(s: &str) -> Result<RawPuzzlePack, PuzzleError> {
    let pack = serde_json::from_str::<RawPuzzlePack>(s)?;
    Ok(pack)
}

fn validation(raw_puzzle_pack: RawPuzzlePack) -> Result<PuzzlePack, PuzzleError> {
    let mut ids_seen: HashSet<&str> = HashSet::new();
    let mut puzzle_pack = PuzzlePack {
        version: raw_puzzle_pack.version,
        pack_name: raw_puzzle_pack.pack_name,
        puzzles: Vec::new(),
    };
    for puz in &raw_puzzle_pack.puzzles {
        if puz.board_size.rows != 8 || puz.board_size.cols != 8 {
            return Err(PuzzleError::UnsupportedBoardSize);
        }
        if puz.pieces.len() < 2 {
            return Err(PuzzleError::NotEnoughPieces);
        }
        if !ids_seen.insert(&puz.puzzle_id) {
            return Err(PuzzleError::RepeatedPuzzleId);
        }
        let pieces_str = puz.pieces.join(" ");
        let board = Board::from_str(&pieces_str)?;
        if board.solve().is_none() {
            return Err(PuzzleError::NotSolvable);
        }
        let puzzle = Puzzle {
            puzzle_id: puz.puzzle_id.clone(),
            difficulty: puz.difficulty.clone(),
            board,
        };
        puzzle_pack.puzzles.push(puzzle);
    }
    Ok(puzzle_pack)
}

pub fn json_loader(s: &str) -> Result<PuzzlePack, PuzzleError> {
    let raw_puzzle_pack = deserialization(s)?;
    validation(raw_puzzle_pack)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialization_test_successful() {
        let json_pack = r#"
        {
            "version": 1,
            "pack_name": "Pack",
            "puzzles": [
                {
                    "puzzle_id": "001",
                    "difficulty": "easy",
                    "pieces": ["Ra1", "pa5"],
                    "board_size": { "rows": 8, "cols": 8}
                }
            ]
        }
        "#;

        let pack: RawPuzzlePack =
            deserialization(json_pack).expect("Failed to deserialize the pack");

        assert_eq!(pack.version, 1);
        assert_eq!(pack.pack_name, "Pack");
        assert_eq!(pack.puzzles.len(), 1);
        assert_eq!(pack.puzzles[0].puzzle_id, "001");
        assert_eq!(pack.puzzles[0].difficulty, Difficulty::Easy);
        assert_eq!(pack.puzzles[0].pieces[0], "Ra1");
    }

    #[test]
    fn deserialization_test_successful_empty_pack() {
        let json_pack = r#"
        {
            "version": 1,
            "pack_name": "Pack",
            "puzzles": []
        }
        "#;

        let pack: PuzzlePack = json_loader(json_pack).expect("Failed to deserialize the pack");

        assert_eq!(pack.version, 1);
        assert_eq!(pack.pack_name, "Pack");
        assert_eq!(pack.puzzles.len(), 0);
    }

    #[test]
    fn deserialization_test_malformed_json() {
        let json_pack = r#"
        {
            "version": 1,
            "pack_name": "Pack",
            "puzzles": [
                {
                    "puzzle_id": "001",
                    "difficulty": "easy",
                    "pieces": ["Ra1", "pa5"],
                    "board_size": { "rows": 8, "cols": 8},
                }
            ]
        }
        "#;

        let result = json_loader(json_pack);
        assert!(matches!(result, Err(PuzzleError::JSONParsing(_))));
    }

    #[test]
    fn deserialization_test_invalid_difficulty() {
        let bad_json_pack = r#"
        {
            "version": 1,
            "pack_name": "Bad Pack",
            "puzzles": [
                {
                    "puzzle_id": "991",
                    "difficulty": "insane",
                    "pieces": ["Ra1", "pa5"],
                    "board_size": { "rows": 8, "cols": 8}
                }
            ]
        }
        "#;

        let result = json_loader(bad_json_pack);
        assert!(matches!(result, Err(PuzzleError::JSONParsing(_))));
    }

    #[test]
    fn loader_test_invalid_board_size() {
        let bad_json_pack = r#"
        {
            "version": 1,
            "pack_name": "Pack",
            "puzzles": [
                {
                    "puzzle_id": "001",
                    "difficulty": "easy",
                    "pieces": ["Ra1", "pa5"],
                    "board_size": { "rows": 9, "cols": 8}
                }
            ]
        }
        "#;

        let result = json_loader(bad_json_pack);
        assert!(matches!(result, Err(PuzzleError::UnsupportedBoardSize)));
    }

    #[test]
    fn loader_test_invalid_pieces_amount() {
        let bad_json_pack = r#"
        {
            "version": 1,
            "pack_name": "Pack",
            "puzzles": [
                {
                    "puzzle_id": "001",
                    "difficulty": "easy",
                    "pieces": ["Ra1"],
                    "board_size": { "rows": 8, "cols": 8}
                }
            ]
        }
        "#;

        let result = json_loader(bad_json_pack);
        assert!(matches!(result, Err(PuzzleError::NotEnoughPieces)))
    }

    #[test]
    fn loader_test_invalid_same_id() {
        let bad_json_pack = r#"
        {
            "version": 1,
            "pack_name": "Pack",
            "puzzles": [
                {
                    "puzzle_id": "001",
                    "difficulty": "easy",
                    "pieces": ["Ra1", "pa5"],
                    "board_size": { "rows": 8, "cols": 8}
                },
                {
                    "puzzle_id": "001",
                    "difficulty": "easy",
                    "pieces": ["Ra1", "pa5"],
                    "board_size": { "rows": 8, "cols": 8}
                }
            ]
        }
        "#;

        let result = json_loader(bad_json_pack);
        assert!(matches!(result, Err(PuzzleError::RepeatedPuzzleId)));
    }

    #[test]
    fn deserialization_test_invalid_pieces_placing() {
        let bad_json_pack = r#"
        {
            "version": 1,
            "pack_name": "Bad Pack",
            "puzzles": [
                {
                    "puzzle_id": "991",
                    "difficulty": "easy",
                    "pieces": ["Ra1", "pa1"],
                    "board_size": { "rows": 8, "cols": 8}
                }
            ]
        }
        "#;

        let result = json_loader(bad_json_pack);
        assert!(matches!(result, Err(PuzzleError::PiecePlacingParsing(_))));
    }

    #[test]
    fn deserialization_test_invalid_unsolvable() {
        let bad_json_pack = r#"
        {
            "version": 1,
            "pack_name": "Bad Pack",
            "puzzles": [
                {
                    "puzzle_id": "991",
                    "difficulty": "easy",
                    "pieces": ["Ra1", "pb5"],
                    "board_size": { "rows": 8, "cols": 8}
                }
            ]
        }
        "#;

        let result = json_loader(bad_json_pack);
        assert!(matches!(result, Err(PuzzleError::NotSolvable)));
    }

    #[test]
    fn starter_pack_loads() {
        let json = include_str!("../assets/puzzles/starter.json");

        let pack = json_loader(json).unwrap();

        assert_eq!(pack.version, 1);
        assert_eq!(pack.pack_name, "Starter Pack");
        assert_eq!(pack.puzzles.len(), 5);
    }
}
