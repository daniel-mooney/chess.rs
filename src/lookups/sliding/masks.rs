use crate::primitives::{Bitboard, Square};
use log::warn;
use std::sync::OnceLock;
use strum::{EnumCount, IntoEnumIterator};

// An occupancy map mask is used to create magic bitboards and differs from a rank, file or diagonal masks,
// not including the last square along a file, rank or diagonal in the occupancy mask and the square itself.
static ROOK_OCCUPANCY_MASKS: OnceLock<[Bitboard; Square::COUNT]> = OnceLock::new();
static BISHOP_OCCUPANCY_MASKS: OnceLock<[Bitboard; Square::COUNT]> = OnceLock::new();

// ====================================== Public API ====================================== //

/// Initialises the sliding piece occupancy map masks.
pub(super) fn init_sliding_occupancy_masks() {
    init_rook_occupancy_masks();
    init_bishop_occupancy_masks();
}

/// Returns the rook occupancy mask for a given square.
#[inline]
pub(super) fn get_rook_occupancy_mask(square: Square) -> Bitboard {
    let occupancy_masks = ROOK_OCCUPANCY_MASKS
        .get()
        .expect("Rook occupancy masks not initialised");
    occupancy_masks[square]
}

/// Returns the bishop occupancy mask for a given square.
#[inline]
pub(super) fn get_bishop_occupancy_mask(square: Square) -> Bitboard {
    let occupancy_masks = BISHOP_OCCUPANCY_MASKS
        .get()
        .expect("Bishop occupancy masks not initialised");
    occupancy_masks[square]
}

// ====================================== Private Helpers ====================================== //

/// Initialises the rook occupancy map masks.
/// A rook occupancy map mask for a given square combines a file and rank mask in addition to not
/// including the end points.
fn init_rook_occupancy_masks() {
    if ROOK_OCCUPANCY_MASKS.get().is_some() {
        warn!("Rook occupancy map is already initialised");
        return;
    }

    let mut rook_occupancy_masks = [Bitboard::EMPTY; Square::COUNT];

    for sq in Square::iter() {
        rook_occupancy_masks[sq] = generate_rook_occupancy_map(sq);
    }

    ROOK_OCCUPANCY_MASKS.set(rook_occupancy_masks).ok();
}

/// Generates the rook occupancy map for a given square.
fn generate_rook_occupancy_map(square: Square) -> Bitboard {
    let rank_mask = Bitboard::get_rank_mask(square);
    let file_mask = Bitboard::get_file_mask(square);

    let mut occupancy_mask = rank_mask | file_mask;
    occupancy_mask.clear(square);

    // Remove ends of masks. Account for case where square is on a board edge.
    if !Bitboard::FILE_A.is_set(square) {
        occupancy_mask &= !Bitboard::FILE_A;
    }

    if !Bitboard::FILE_H.is_set(square) {
        occupancy_mask &= !Bitboard::FILE_H;
    }

    if !Bitboard::RANK_1.is_set(square) {
        occupancy_mask &= !Bitboard::RANK_1;
    }

    if !Bitboard::RANK_8.is_set(square) {
        occupancy_mask &= !Bitboard::RANK_8;
    }

    occupancy_mask
}

/// Initialise the bishop occupancy map masks.
/// A bishop occupancy map is the diagonal mask for a provided square, but with the end points removed.
fn init_bishop_occupancy_masks() {
    if BISHOP_OCCUPANCY_MASKS.get().is_some() {
        warn!("Bishop occupancy map is already initialised");
        return;
    }

    let mut bishop_occupancy_masks = [Bitboard::EMPTY; Square::COUNT];

    for sq in Square::iter() {
        bishop_occupancy_masks[sq] = generate_bishop_occupancy_map(sq);
    }

    BISHOP_OCCUPANCY_MASKS.set(bishop_occupancy_masks).ok();
}

/// Generates the bishop occupancy map for a given square.
fn generate_bishop_occupancy_map(square: Square) -> Bitboard {
    let mut occupancy_mask = Bitboard::get_diagonal_mask(square);
    occupancy_mask.clear(square);

    // Remove ends
    occupancy_mask &= !Bitboard::FILE_A;
    occupancy_mask &= !Bitboard::FILE_H;
    occupancy_mask &= !Bitboard::RANK_1;
    occupancy_mask &= !Bitboard::RANK_8;

    occupancy_mask
}

#[cfg(test)]
mod test {
    use crate::lookups::sliding::masks as sliding_masks;
    use crate::{primitives, test_support};

    #[test]
    #[ignore]
    fn show_rook_occupancy_mask() {
        println!();
        sliding_masks::init_rook_occupancy_masks();

        let square = primitives::Square::A4;
        let occupancy_mask = sliding_masks::get_rook_occupancy_mask(square);

        test_support::bitboard_pprint(occupancy_mask);
    }

    #[test]
    #[ignore]
    fn show_bishop_occupancy_mask() {
        println!();
        sliding_masks::init_bishop_occupancy_masks();

        let square = primitives::Square::H8;
        let occupancy_mask = sliding_masks::get_bishop_occupancy_mask(square);

        test_support::bitboard_pprint(occupancy_mask);
    }
}
