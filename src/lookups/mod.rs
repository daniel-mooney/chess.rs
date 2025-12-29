mod fixed;
mod sliding;

pub use fixed::{
    get_king_attack_mask, get_knight_attack_mask, get_pawn_attack_mask, get_pawn_push_mask,
};
pub use sliding::{get_bishop_attack, get_queen_attack, get_rook_attack};

/// Initialises the attack map tables for all piece types
pub fn init_attack_maps() {
    fixed::init_fixed_attacks();
    sliding::init_sliding_attacks();
}
