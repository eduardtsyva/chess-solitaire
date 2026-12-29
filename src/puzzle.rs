use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct PuzzlePack {
    version: u32,
    pack_name: String,
    puzzles: Vec<Puzzle>,
}

#[derive(Debug, Deserialize)]
pub struct Puzzle {
    puzzle_id: String,
    difficulty: Difficulty,
    pieces: Vec<String>,
    board_size: BoardSize,
}

#[derive(Debug, Deserialize)]
pub struct BoardSize {
    rows: usize,
    cols: usize,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

pub fn json_loader(s: &str) -> Result<PuzzlePack, serde_json::Error> {
    serde_json::from_str::<PuzzlePack>(s)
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

        let pack: PuzzlePack = json_loader(json_pack).expect("Failed to deserialize the pack");

        assert_eq!(pack.version, 1);
        assert_eq!(pack.pack_name, "Pack");
        assert_eq!(pack.puzzles.len(), 1);
        assert_eq!(pack.puzzles[0].puzzle_id, "001");
        assert_eq!(pack.puzzles[0].difficulty, Difficulty::Easy);
        assert_eq!(pack.puzzles[0].pieces[0], "Ra1");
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
        assert!(result.is_err());
    }
}
