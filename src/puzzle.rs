use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
struct PuzzlePack {
    version: u32,
    pack_name: String,
    puzzles: Vec<Puzzle>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Puzzle {
    puzzle_id: String,
    difficulty: Difficulty,
    pieces: Vec<String>,
    board_size: BoardSize,
}

#[derive(Debug, Deserialize, Serialize)]
struct BoardSize {
    rows: usize,
    cols: usize,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Difficulty {
    Easy,
    Medium,
    Hard,
}