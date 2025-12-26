mod magic;
mod masks;

use crate::board::{Bitboard, Square};

pub fn init_sliding_attacks() {
    masks::init_sliding_occupancy_masks();
    magic::init_magic_bitboards();
}

pub fn get_rook_attack(board_state: Bitboard, square: Square) -> Bitboard {
    todo!()
}

pub fn get_bishop_attack(board_state: Bitboard, square: Square) -> Bitboard {
    todo!()
}
 
pub fn get_queen_attack(board_state: Bitboard, square: Square) -> Bitboard {
    todo!()
}