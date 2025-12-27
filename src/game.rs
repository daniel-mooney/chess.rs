use crate::board::{Bitboard, Square, Piece, Color};
use strum::EnumCount;
use std::ops;


pub struct Position {
    pieces: [[Bitboard; Piece::COUNT]; Color::COUNT],      // [color][piece]
    side_to_move: Color,
    // castling: 
    // ep: Option<Square>      // en pesant
}

impl Position {
    /// Initialise the game state
    pub fn new() -> Position {
        let mut position = Self::blank();

        // Initialise White Pieces
        let white = &mut position.pieces[Color::White];

        white[Piece::Pawn] |= Bitboard::RANK_2;
        white[Piece::Rook] |= Bitboard::from(&[Square::A1, Square::H1]);
        white[Piece::Knight] |= Bitboard::from(&[Square::B1, Square::G1]);
        white[Piece::Bishop] |= Bitboard::from(&[Square::C1, Square::F1]);
        white[Piece::Queen].set(Square::D1);
        white[Piece::King].set(Square::E1);

        // Initiaise Black pieces 
        let black = &mut position.pieces[Color::Black];

        black[Piece::Pawn] |= Bitboard::RANK_7;
        black[Piece::Rook] |= Bitboard::from(&[Square::A8, Square::H8]);
        black[Piece::Knight] |= Bitboard::from(&[Square::B8, Square::G8]);
        black[Piece::Bishop] |= Bitboard::from(&[Square::C8, Square::F8]);
        black[Piece::Queen].set(Square::D8);
        black[Piece::King].set(Square::E8);

        position
    }

    /// Returns the `Bitboard` defining the location of all occupied squares
    pub fn occ(&self) -> Bitboard {
        self.white() | self.black()
    }

    /// Returns the `Bitboard` defining the location of all white pieces
    pub fn white(&self) -> Bitboard {
        self.pieces[Color::White].iter().copied().fold(Bitboard::EMPTY, |a,b| a | b)
    }

    /// Returns the `Bitboard` defining the location of all black pieces
    pub fn black(&self) -> Bitboard {
        self.pieces[Color::Black].iter().copied().fold(Bitboard::EMPTY, |a, b| a | b)
    }

    /// Creates an empty position
    fn blank() -> Position {
        Self {
            pieces: [[Bitboard::EMPTY; Piece::COUNT]; Color::COUNT],
            side_to_move: Color::White
        }
    }
}


#[cfg(test)]
mod test {
    use crate::{game::{self, Color}, test_support};

    #[test]
    #[ignore]
    fn show_new_board_state() {
        println!();

        let position = game::Position::new();
        
        for piece in position.pieces[Color::White] {
            println!("{:?}", piece);
            test_support::bitboard_pprint(piece);
        }
    }
}