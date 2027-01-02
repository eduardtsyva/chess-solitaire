use std::str::FromStr;

use chess_solitaire::{
    board::Board, enums::Color, game::Game, moves::Move, puzzle, square::Square,
};
use eframe::egui::{self, Stroke};

const STARTER_PACK_JSON: &str = include_str!("../assets/puzzles/starter.json");

const SQUARE_SIZE: f32 = 64.0;
const LIGHT_SQUARE: egui::Color32 = egui::Color32::from_rgb(234, 210, 172);
const DARK_SQUARE: egui::Color32 = egui::Color32::from_rgb(146, 111, 78);
const WHITE_PIECE: egui::Color32 = egui::Color32::from_rgb(255, 245, 220);
const DARK_PIECE: egui::Color32 = egui::Color32::from_rgb(35, 30, 25);
const SELECTION_COLOR: egui::Color32 = egui::Color32::from_rgb(194, 194, 194);
const MESSAGE_COLOR: egui::Color32 = egui::Color32::from_rgb(253, 83, 83);
const CAPTURES_COLOR: egui::Color32 = egui::Color32::from_rgb(83, 253, 86);
const HINT_FROM_COLOR: egui::Color32 = egui::Color32::from_rgb(170, 110, 230);
const HINT_TO_COLOR: egui::Color32 = egui::Color32::from_rgb(245, 155, 65);

struct ChessApp {
    game: Game,
    puzzle_pack: Option<puzzle::PuzzlePack>,
    current_puzzle: usize,
    selected: Option<Square>,
    message: String,
    hint: Option<Move>,
}

impl eframe::App for ChessApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading("Chess App with GUI");
        // ui.label(self.game.board.to_string());

        self.draw_board(ui);

        ui.horizontal(|ui| {
            if ui.button("Undo").clicked() && self.game.undo() {
                self.selected = None;
                self.message.clear();
                self.hint = None;
            }

            if ui.button("Restart").clicked() {
                self.hint = None;
                self.game.restart();
                self.selected = None;
                self.message.clear();
            }

            if ui.button("Hint").clicked() {
                self.selected = None;

                if let Some(solution) = self.game.board.solve() {
                    self.hint = solution.first().copied();
                    self.message.clear();
                } else {
                    self.hint = None;
                    self.message = "No winning line from here".to_string();
                }
            }

            if ui.button("Next Puzzle").clicked() {
                if let Some(pack) = &self.puzzle_pack {
                    let next_index = self.current_puzzle + 1;

                    if next_index < pack.puzzles.len() {
                        self.load_puzzle(next_index);
                    }
                }
            }

            let mut selected_index = self.current_puzzle;

            if let Some(pack) = &self.puzzle_pack {
                egui::ComboBox::from_label("Puzzle")
                    .selected_text(
                        pack.puzzles
                            .get(self.current_puzzle)
                            .map(|p| p.puzzle_id.as_str())
                            .unwrap_or("Select puzzle")
                    )
                    .show_ui(ui, |ui| {
                        for (index, puzzle) in pack.puzzles.iter().enumerate() {
                            ui.selectable_value(
                                &mut selected_index,
                                index,
                                &puzzle.puzzle_id,
                            );
                        }
                    });
            }

            if selected_index != self.current_puzzle {
                self.load_puzzle(selected_index);
            }
        });

        if !self.message.is_empty() {
            ui.label(
                egui::RichText::new(&self.message)
                    .color(MESSAGE_COLOR)
                    .size(18.0),
            );
        }

        if self.game.is_won() {
            ui.label(
                egui::RichText::new("You won!")
                    .color(egui::Color32::GREEN)
                    .size(24.0),
            );
        } else if self.game.is_stuck() {
            ui.label(
                egui::RichText::new("No legal captures remain!")
                    .color(egui::Color32::RED)
                    .size(24.0),
            );
        }
    }
}

impl ChessApp {
    fn square_rect(top_left: egui::Pos2, rank: usize, file: usize) -> egui::Rect {
        egui::Rect::from_min_size(
            top_left + egui::vec2(SQUARE_SIZE * file as f32, SQUARE_SIZE * (7 - rank) as f32),
            egui::vec2(SQUARE_SIZE, SQUARE_SIZE),
        )
    }

    fn pos_to_square(top_left: egui::Pos2, pos: egui::Pos2) -> Option<Square> {
        let relative = pos - top_left;
        if relative.x < 0.0
            || relative.y < 0.0
            || relative.x >= SQUARE_SIZE * 8.0
            || relative.y >= SQUARE_SIZE * 8.0
        {
            return None;
        }
        let file = (relative.x / SQUARE_SIZE) as usize;
        let rank = 7 - (relative.y / SQUARE_SIZE) as usize;
        Some(Square { rank, file })
    }

    fn draw_board(&mut self, ui: &mut egui::Ui) {
        if let Some(pack) = &self.puzzle_pack {
            if let Some(puzzle) = pack.puzzles.get(self.current_puzzle) {
                ui.heading(&puzzle.puzzle_id);

                ui.label(format!(
                    "Difficulty: {:?}",
                    puzzle.difficulty
                ));

                ui.add_space(10.0);
            }
        };

        let board_size = egui::vec2(SQUARE_SIZE * 8.0, SQUARE_SIZE * 8.0);

        let (response, painter) = ui.allocate_painter(board_size, egui::Sense::click());
        let top_left = response.rect.min;
        for row in (0..8usize).rev() {
            for col in 0..8usize {
                let rect = Self::square_rect(top_left, row, col);
                painter.rect_filled(
                    rect,
                    0.0,
                    if (row + col) % 2 == 1 {
                        LIGHT_SQUARE
                    } else {
                        DARK_SQUARE
                    },
                );
                if let Some(piece) = self.game.board.get(Square {
                    rank: row,
                    file: col,
                }) {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        piece.to_string(),
                        egui::FontId::proportional(SQUARE_SIZE),
                        if piece.color == Color::White {
                            WHITE_PIECE
                        } else {
                            DARK_PIECE
                        },
                    );
                }
            }
        }

        if let Some(selected) = self.selected {
            let rect = Self::square_rect(top_left, selected.rank, selected.file);
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(SQUARE_SIZE / 14.0, SELECTION_COLOR),
                egui::StrokeKind::Inside,
            );

            let possible_captures = self.game.all_captures();
            for mv in possible_captures {
                if mv.from == selected {
                    let rect = Self::square_rect(top_left, mv.to.rank, mv.to.file);
                    painter.rect_stroke(
                        rect,
                        0.0,
                        Stroke::new(SQUARE_SIZE / 30.0, CAPTURES_COLOR),
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }

        self.show_hint(&painter, top_left);

        if response.clicked()
            && !self.game.is_won()
            && !self.game.is_stuck()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(sq) = Self::pos_to_square(top_left, pos)
        {
            self.handle_click(sq);
        }
    }

    fn show_hint(&self, painter: &egui::Painter, top_left: egui::Pos2) {
        if let Some(hint) = self.hint {
            let from = Self::square_rect(top_left, hint.from.rank, hint.from.file);
            let to = Self::square_rect(top_left, hint.to.rank, hint.to.file);

            painter.rect_stroke(
                from,
                0.0,
                Stroke::new(SQUARE_SIZE / 12.0, HINT_FROM_COLOR),
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                to,
                0.0,
                Stroke::new(SQUARE_SIZE / 12.0, HINT_TO_COLOR),
                egui::StrokeKind::Inside,
            );
        }
    }

    fn handle_click(&mut self, sq: Square) {
        self.hint = None;
        match self.selected {
            None => {
                if self.game.board.get(sq).is_some() {
                    self.selected = Some(sq);
                }
            }
            Some(from) => {
                if sq == from {
                    self.selected = None;
                    self.message.clear();
                } else {
                    match self.game.apply_move(Move { from, to: sq }) {
                        Ok(_) => {
                            self.selected = None;
                            self.message.clear();
                        }

                        Err(e) => {
                            self.message = e.to_string();
                        }
                    }
                }
            }
        }
    }

    fn load_puzzle(&mut self, index: usize) {
        let Some(pack) = &self.puzzle_pack else {
            return;
        };
        let Some(puzzle) = pack.puzzles.get(index) else {
            return;
        };
        self.game = Game::new(puzzle.board.clone());
        self.current_puzzle = index;
        self.selected = None;
        self.hint = None;
        self.message.clear();
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Chess App",
        options,
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();

            fonts.font_data.insert(
                "chess_font".to_owned(),
                egui::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")).into(),
            );

            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "chess_font".to_owned());

            cc.egui_ctx.set_fonts(fonts);

            let (puzzle_pack, message) = match puzzle::json_loader(STARTER_PACK_JSON) {
                Ok(pack) => (Some(pack), String::new()),
                Err(err) => (None, format!("Failed to load puzzles: {err}")),
            };

            let mut app = ChessApp {
                game: Game::new(Board::from_str("Ra1 pa5 nb7").expect("Invalid starting board")),
                puzzle_pack: puzzle_pack,
                current_puzzle: 0,
                selected: None,
                message: message,
                hint: None,
            };

            app.load_puzzle(0);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pos_to_square_test() {
        let top_left = egui::Pos2::new(100.0, 100.0);

        for rank in 0..8 {
            for file in 0..8 {
                let original = Square { rank, file };
                let rect = ChessApp::square_rect(top_left, rank, file);
                let result = ChessApp::pos_to_square(top_left, rect.center());

                assert_eq!(result, Some(original));
            }
        }
    }

    #[test]
    fn pos_to_square_off_board_test() {
        let top_left = egui::Pos2::new(100.0, 100.0);

        assert_eq!(
            ChessApp::pos_to_square(
                top_left,
                top_left + egui::Vec2::new(SQUARE_SIZE * 9.0, SQUARE_SIZE * 9.0)
            ),
            None
        );
        assert_eq!(
            ChessApp::pos_to_square(
                top_left,
                top_left + egui::Vec2::new(SQUARE_SIZE * 9.0, SQUARE_SIZE * 3.0)
            ),
            None
        );
        assert_eq!(
            ChessApp::pos_to_square(
                top_left,
                top_left + egui::Vec2::new(SQUARE_SIZE * 3.0, SQUARE_SIZE * 9.0)
            ),
            None
        );
        assert_eq!(
            ChessApp::pos_to_square(
                top_left,
                top_left + egui::Vec2::new(SQUARE_SIZE * 0.0, SQUARE_SIZE * 0.0 - 1.0)
            ),
            None
        );
        assert_eq!(
            ChessApp::pos_to_square(
                top_left,
                top_left + egui::Vec2::new(SQUARE_SIZE * 0.0 - 1.0, SQUARE_SIZE * 0.0)
            ),
            None
        );
        assert_eq!(
            ChessApp::pos_to_square(
                top_left,
                top_left + egui::Vec2::new(SQUARE_SIZE * 8.0, SQUARE_SIZE * 8.0)
            ),
            None
        );
    }
}
