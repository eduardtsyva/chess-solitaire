use super::enums::Color;
use super::enums::Kind;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    pub kind: Kind,
    pub color: Color,
}

impl Piece {
    pub fn char_display(&self) -> char {
        let letter = match self.kind {
            Kind::King => 'K',
            Kind::Queen => 'Q',
            Kind::Rook => 'R',
            Kind::Bishop => 'B',
            Kind::Knight => 'N',
            Kind::Pawn => 'P',
        };
        match self.color {
            Color::White => letter.to_ascii_uppercase(),
            Color::Black => letter.to_ascii_lowercase(),
        }
    }

    pub fn from_char(c: char) -> Option<Piece> {
        if !c.is_ascii() {
            return None;
        }
        let color = if c.is_lowercase() {
            Color::Black
        } else {
            Color::White
        };
        match c.to_ascii_uppercase() {
            'K' => Some(Piece {
                kind: Kind::King,
                color,
            }),
            'Q' => Some(Piece {
                kind: Kind::Queen,
                color,
            }),
            'R' => Some(Piece {
                kind: Kind::Rook,
                color,
            }),
            'B' => Some(Piece {
                kind: Kind::Bishop,
                color,
            }),
            'N' => Some(Piece {
                kind: Kind::Knight,
                color,
            }),
            'P' => Some(Piece {
                kind: Kind::Pawn,
                color,
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_char_test() {
        let chars = ['K', 'Q', 'N', 'R', 'B', 'P'];
        let kinds = [
            Kind::King,
            Kind::Queen,
            Kind::Knight,
            Kind::Rook,
            Kind::Bishop,
            Kind::Pawn,
        ];
        for i in 0..6 {
            assert_eq!(
                Piece::from_char(chars[i]),
                Some(Piece {
                    kind: kinds[i],
                    color: Color::White
                })
            );
            assert_eq!(
                Piece::from_char(chars[i].to_ascii_lowercase()),
                Some(Piece {
                    kind: kinds[i],
                    color: Color::Black
                })
            );
        }
        assert_eq!(Piece::from_char('п'), None);
        assert_eq!(Piece::from_char('H'), None);
        assert_eq!(Piece::from_char(' '), None);
        assert_eq!(Piece::from_char('.'), None);
    }
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self.kind {
                Kind::King => '♚',
                Kind::Queen => '♛',
                Kind::Rook => '♜',
                Kind::Bishop => '♝',
                Kind::Knight => '♞',
                Kind::Pawn => '♟',
            }
        )
    }
}
