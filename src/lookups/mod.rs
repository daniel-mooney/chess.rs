mod fixed;
mod sliding;

use crate::primitives::{Bitboard, Color, Piece, Square};
use fixed::{
    get_king_attack_mask, get_knight_attack_mask, get_pawn_attack_mask, get_pawn_push_mask,
};
use sliding::{get_bishop_attack, get_queen_attack, get_rook_attack};
pub use sliding::get_between_mask;

/// Initialises the attack map tables for all piece types
pub fn init_attack_maps() {
    fixed::init_fixed_attacks();
    sliding::init_sliding_attacks();
}

/// Returns the attack mask (i.e. where a piece can move) for a given `piece` of `color` on `square`
/// given the current board configuration `board_cfg`. `is_taking` is relevant for pawns to determine
/// whether to return the attack mask or push mask.
pub fn get_attack_mask(
    square: Square,
    piece: Piece,
    color: Color,
    board_cfg: Bitboard,
    is_taking: bool,
) -> Bitboard {
    match piece {
        Piece::Pawn if is_taking => get_pawn_attack_mask(square, color),
        Piece::Pawn => get_pawn_push_mask(square, color),
        Piece::Knight => get_knight_attack_mask(square),
        Piece::King => get_king_attack_mask(square),
        Piece::Bishop => get_bishop_attack(square, board_cfg),
        Piece::Rook => get_rook_attack(square, board_cfg),
        Piece::Queen => get_queen_attack(square, board_cfg),
    }
}
