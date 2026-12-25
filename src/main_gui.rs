use eframe::egui;
use chess_solitaire::{board::Board, game::Game, square};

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
        let board_size = egui::vec2(512.0, 512.0);

        let (response, painter) = ui.allocate_painter(board_size, egui::Sense::click());
        let top_left = response.rect.min;
        for row in (0..8).rev() {
            for col in 0..8 {
                let square = egui::Rect::from_min_size(
                    top_left + egui::vec2((64 * col) as f32, (64 * (7 - row)) as f32),
                    egui::vec2(64.0, 64.0)
                );
                painter.rect_filled(square,
                    0.0,
                    if (row + col) % 2 == 0 {
                        egui::Color32::WHITE
                    } else {
                        egui::Color32::BLACK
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
                game: Game::new(Board::new()),
            }))
        })
    )
}