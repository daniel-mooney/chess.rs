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
    fixed::init_king_attacks();
    fixed::init_knight_attacks();

    sliding::init_rook_attacks();
    sliding::init_bishop_attacks();
}


#[cfg(test)]
mod test {
    use crate::{board, lookups::fixed, test_support};

    #[test]
    #[ignore]
    fn show_knight_attack_map() {
        fixed::init_knight_attacks();

        let attack_map = fixed::get_knight_attack_map(board::Square::H4);

        println!();
        test_support::bitboard_pprint(attack_map);
    }

    #[test]
    #[ignore]
    fn show_king_attack_map() {
        fixed::init_king_attacks();

        let attack_map = fixed::get_king_attack_map(board::Square::D5);

        println!();
        test_support::bitboard_pprint(attack_map);
    }
}