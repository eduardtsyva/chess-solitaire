enum Kind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

enum Color {
    White,
    Black,
}

struct Piece {
    kind: Kind,
    color: Color,
}

impl Piece {
    fn char_display(&self) -> char {
        let mut letter = match self.kind {
            Kind::King => 'K',
            Kind::Queen => 'Q',
            Kind::Rook => 'R',
            Kind::Bishop => 'B',
            Kind::Knight => 'N',
            Kind::Pawn => 'P'
        };
        if let Color::Black = self.color {
            letter = letter.to_ascii_lowercase();
        }
        letter
    }
}

fn main() {
    let king = Piece {
        kind: Kind::King,
        color: Color::Black,
    };
    println!("{}", king.char_display());
    // println!("Chess time!");
    // print_board();
}

fn print_board() {
    let labels: [&str; 9] = [" ","a", "b", "c", "d", "e", "f", "g", "h"];
    for el in labels{
        print!("{el}");
    }
    println!();
    for i in (1..9).rev() {
        print!("{i}");
        for _j in 0..8 {
            print!(".");
        }
        print!("{i}");
        println!();
    }
    for el in labels{
        print!("{el}");
    }
    println!();
}