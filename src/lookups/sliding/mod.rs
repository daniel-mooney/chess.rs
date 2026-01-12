mod magic;
mod masks;

use crate::primitives::{Bitboard, Square};
pub use masks::get_between_mask;

/// Initialises all sliding piece attack maps
pub fn init_sliding_attacks() {
    masks::init_sliding_masks();
    magic::init_magic_bitboards();
}

/// Gets the attack map for a rook at `square` given the current board configuration `board_cfg`
pub fn get_rook_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    let occ = board_cfg & masks::get_rook_occupancy_mask(square);
    magic::get_rook_attack(square, occ)
}

/// Gets the attack map for a bishop at `square` given the current board configuration `board_cfg`
pub fn get_bishop_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    let occ = board_cfg & masks::get_bishop_occupancy_mask(square);
    magic::get_bishop_attack(square, occ)
}

/// Gets the attack map for a queen at `square` given the current board configuration `board_cfg`
pub fn get_queen_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    get_bishop_attack(square, board_cfg) | get_rook_attack(square, board_cfg)
}

/// Scans a ray from `start_square` in a direction given by `step` until it is
/// blocked by a piece on `board`. Returns a ray mask which doesnot include `start_square`.
fn scan_ray_until_blocked(
    start_square: Square,
    board: Bitboard,
    step: impl Fn(Bitboard) -> Bitboard,
    max_steps: usize,
) -> Bitboard {
    let mut out = Bitboard::EMPTY;
    let mut bb = Bitboard::from(start_square);

    for _ in 0..max_steps {
        bb = step(bb);
        if bb.is_empty() {
            break;
        }

        out |= bb;

        // Break if blocked by a piece on the board
        if !(board & bb).is_empty() {
            break;
        }
    }

    out
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{position::Position, test_support};

    #[test]
    fn basic_rook_attack_map_1() {
        masks::init_sliding_masks();
        init_sliding_attacks();

        let position = Position::blank();

        let attack_mask_a1 = get_rook_attack(Square::A1, position.occupied());
        let mut expect_a1 = Bitboard::FILE_A | Bitboard::RANK_1;
        expect_a1.clear(Square::A1);
        assert_eq!(attack_mask_a1, expect_a1);

        let attack_mask_d4 = get_rook_attack(Square::D4, position.occupied());
        let mut expect_d4 = Bitboard::FILE_D | Bitboard::RANK_4;
        expect_d4.clear(Square::D4);
        assert_eq!(attack_mask_d4, expect_d4);

        let attack_mask_h8 = get_rook_attack(Square::H8, position.occupied());
        let mut expect_h8 = Bitboard::FILE_H | Bitboard::RANK_8;
        expect_h8.clear(Square::H8);
        assert_eq!(attack_mask_h8, expect_h8);

        let attack_mask_e8 = get_rook_attack(Square::E8, position.occupied());
        let mut expect_e8 = Bitboard::FILE_E | Bitboard::RANK_8;
        expect_e8.clear(Square::E8);
        assert_eq!(attack_mask_e8, expect_e8);
    }

    #[test]
    #[ignore]
    fn basic_rook_attack_map_2() {
        println!();
        masks::init_sliding_masks();
        init_sliding_attacks();

        #[rustfmt::skip]
        let fen = "r1b1k3/8/7q/3Q4/1P6/P1P5/1B2PP2/4K2R w - - 0 1";

        let position = Position::from_fen(fen).expect("Invalid FEN string");
        let attack_mask_h1 = get_rook_attack(Square::H1, position.occupied());
        let attack_mask_e4 = get_rook_attack(Square::E4, position.occupied());
        let attack_mask_d8 = get_rook_attack(Square::D8, position.occupied());

        test_support::bitboard_pprint(position.occupied());
        println!("H1 Rook Attack Mask:");
        test_support::bitboard_pprint(attack_mask_h1);
        println!();
        println!("E4 Rook Attack Mask:");
        test_support::bitboard_pprint(attack_mask_e4);
        println!();
        println!("D8 Rook Attack Mask:");
        test_support::bitboard_pprint(attack_mask_d8);
    }
}
