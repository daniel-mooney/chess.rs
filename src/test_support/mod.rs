use strum::{EnumCount, IntoEnumIterator};

use crate::primitives::{Bitboard, Color, Piece, Square};
use crate::position::Position;

pub fn bitboard_pprint(b: Bitboard) {
    const GREEN: &str = "\x1b[32m";
    const CYAN: &str = "\x1b[36m";
    const RESET: &str = "\x1b[0m";

    for i in (0..8).rev() {
        // rank label (green)
        print!("{}{}{} ", GREEN, i + 1, RESET);

        let sq = unsafe { Square::from_index_unchecked(i * 8) };
        let value = if b.is_set(sq) { 1 } else { 0 };
        print!("{}", value);

        for k in 1..8 {
            let sq = unsafe { Square::from_index_unchecked(i * 8 + k) };
            let value = if b.is_set(sq) { 1 } else { 0 };
            print!(" {}", value);
        }

        println!();
    }

    // file labels (cyan)
    print!("  ");
    for file in b'a'..=b'h' {
        print!("{}{}{} ", CYAN, file as char, RESET);
    }
    println!();
}

#[deprecated]
pub fn position_from_chars(ch_board: [char; Square::COUNT]) -> Position {
    // Reshape the input array such that A1=0, B1=1, ..., H8=63
    let mut reshaped = [ch_board[0]; Square::COUNT];
    reshaped[0..8].copy_from_slice(&ch_board[56..64]);
    reshaped[8..16].copy_from_slice(&ch_board[48..56]);
    reshaped[16..24].copy_from_slice(&ch_board[40..48]);
    reshaped[24..32].copy_from_slice(&ch_board[32..40]);
    reshaped[32..40].copy_from_slice(&ch_board[24..32]);
    reshaped[40..48].copy_from_slice(&ch_board[16..24]);
    reshaped[48..56].copy_from_slice(&ch_board[8..16]);
    reshaped[56..64].copy_from_slice(&ch_board[0..8]);

    let mut pos = Position::blank();

    for (ch, sq) in reshaped.iter().zip(Square::iter()) {
        match ch {
            // White
            'P' => pos.set_square(Color::White, sq, Piece::Pawn),
            'N' => pos.set_square(Color::White, sq, Piece::Knight),
            'B' => pos.set_square(Color::White, sq, Piece::Bishop),
            'R' => pos.set_square(Color::White, sq, Piece::Rook),
            'Q' => pos.set_square(Color::White, sq, Piece::Queen),
            'K' => pos.set_square(Color::White, sq, Piece::King),
            // Black
            'p' => pos.set_square(Color::Black, sq, Piece::Pawn),
            'n' => pos.set_square(Color::Black, sq, Piece::Knight),
            'b' => pos.set_square(Color::Black, sq, Piece::Bishop),
            'r' => pos.set_square(Color::Black, sq, Piece::Rook),
            'q' => pos.set_square(Color::Black, sq, Piece::Queen),
            'k' => pos.set_square(Color::Black, sq, Piece::King),
            '_' => pos.clear_square(sq),
            _ => panic!("Invalid character in board representation"),
        }
    }

    pos
}
