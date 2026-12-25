use std::str::FromStr;

use eframe::egui;
use chess_solitaire::{board::Board, game::Game};

const SQUARE_SIZE: f32 = 64.0;
const LIGHT_SQUARE: egui::Color32 = egui::Color32::from_rgb(234, 210, 172);
const DARK_SQUARE: egui::Color32 = egui::Color32::from_rgb(146, 111, 78);

// #[derive(Default)]
struct ChessApp {
    game: Game,
}

impl eframe::App for ChessApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading("Chess App with GUI");
        // ui.label(self.game.board.to_string());

        self.draw_board(ui);
    }
}

impl ChessApp {
    fn draw_board(&self, ui: &mut egui::Ui) {
        let board_size = egui::vec2(SQUARE_SIZE * 8.0, SQUARE_SIZE * 8.0);

        let (response, painter) = ui.allocate_painter(board_size, egui::Sense::click());
        let top_left = response.rect.min;
        for row in 0..8usize {
            for col in 0..8usize {
                let rect = egui::Rect::from_min_size(
                    top_left + egui::vec2(SQUARE_SIZE * col as f32, SQUARE_SIZE * row as f32),
                    egui::vec2(SQUARE_SIZE, SQUARE_SIZE)
                );
                painter.rect_filled(rect,
                    0.0,
                    if (row + col) % 2 == 1 {
                        LIGHT_SQUARE
                    } else {
                        DARK_SQUARE
                    }
                );
            }
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Chess App",
        options,
        Box::new(|_cc| {
            Ok(Box::new(ChessApp {
                game: Game::new(Board::from_str("Ra1 pa5 nb7").expect("Invalid starting board")),
            }))
        })
    )
}