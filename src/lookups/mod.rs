mod fixed;
mod sliding;

pub use fixed::{
    get_king_attack_map,
    get_knight_attack_map
};
pub use sliding::{
    get_rook_attack,
    get_bishop_attack,
    get_queen_attack
};


/// Initialises the 
pub fn init_attack_maps() {
    fixed::init_fixed_attacks();
    sliding::init_sliding_attacks();
}
