use eframe::egui;
use chess_solitaire::{board::Board, game::Game};

// #[derive(Default)]
struct ChessApp {
    game: Game,
}

impl eframe::App for ChessApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading("Chess App with GUI");
        ui.label(format!("{}", self.game.board));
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