mod magic;
mod masks;

use crate::board::{Bitboard, Square};

pub fn init_sliding_attacks() {
    masks::init_sliding_occupancy_masks();
    magic::init_magic_bitboards();
}

pub fn get_rook_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    magic::get_rook_attack(square, board_cfg)
}

pub fn get_bishop_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    magic::get_bishop_attack(square, board_cfg)
}

pub fn get_queen_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    magic::get_queen_attack(square, board_cfg)
}