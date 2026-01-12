use crate::{primitives::{Bitboard, Square}};
use log::warn;
use std::sync::OnceLock;
use strum::{EnumCount, IntoEnumIterator};

// An occupancy map mask is used to create magic bitboards and differs from a rank, file or diagonal masks,
// not including the last square along a file, rank or diagonal in the occupancy mask and the square itself.
static ROOK_OCCUPANCY_MASKS: OnceLock<[Bitboard; Square::COUNT]> = OnceLock::new();
static BISHOP_OCCUPANCY_MASKS: OnceLock<[Bitboard; Square::COUNT]> = OnceLock::new();

// BETWEEN_MASKS[a][b] masks the squares from a (exclusive) to b (inclusive).
// Masks only move along valid motions i.e. diagonals, ranks and files.
static BETWEEN_MASKS: OnceLock<[[Bitboard; Square::COUNT]; Square::COUNT]> = OnceLock::new();
// ====================================== Public API ====================================== //

/// Initialises the sliding piece occupancy map masks.
pub(super) fn init_sliding_masks() {
    init_rook_occupancy_masks();
    init_bishop_occupancy_masks();
    init_between_masks();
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

/// Returns the between mask for two given squares.
/// The mask is exclusive of `from` and inclusive of `to`.
/// If `from` == `to`, then an empty mask is returned.
#[inline]
pub fn get_between_mask(from: Square, to: Square) -> Bitboard {
    let inbetween_masks = BETWEEN_MASKS
        .get()
        .expect("Between masks not initialised");
    inbetween_masks[from][to]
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

/// Initialises the BETWEEN_MASKS lookup table
fn init_between_masks() {
    if BETWEEN_MASKS.get().is_some() {
        warn!("BETWEEN_MASK map is already initialised");
        return;
    }

    let mut between_mask = [[Bitboard::EMPTY; Square::COUNT]; Square::COUNT];

    for a in Square::iter() {
        for b in Square::iter() {
            between_mask[a][b] = generate_between_mask(a, b);
        }
    }

    BETWEEN_MASKS.set(between_mask).ok();
}

/// Returns a `Bitboard` mask containing a contiguous set of squares
/// starting at `from`(exclusive) and ending at `to` (inclusive).
fn generate_between_mask(from: Square, to: Square) -> Bitboard {
    // On the same diagonal if absdiff(rank) == absdiff(file)
    let rank_diff = from.rank() as isize - to.rank() as isize;
    let file_diff = from.file() as isize - to.file() as isize;

    let mut mask = Bitboard::EMPTY;
    let to_bb = Bitboard::from(to);

    if rank_diff == 0 {
        // On the same rank
       if file_diff > 0 {
           // right
           mask = super::scan_ray_until_blocked(from, to_bb, |b| b >> 1, Bitboard::WIDTH);
       } else if file_diff < 0 {
           // left
           mask = super::scan_ray_until_blocked(from, to_bb, |b| b >> 1, Bitboard::WIDTH);
       }
    } else if file_diff == 0 {
        // On the same file
        if rank_diff > 0 {
            // up
            mask = super::scan_ray_until_blocked(from, to_bb, |b| b << 8, Bitboard::HEIGHT);
        } else if rank_diff < 0 {
            // down
            mask = super::scan_ray_until_blocked(from, to_bb, |b| b >> 8, Bitboard::HEIGHT);
        }
    } else if rank_diff.abs() == file_diff.abs() {
        // diagonal
        if rank_diff > 0 && file_diff > 0 {
            // up-right 
            mask = super::scan_ray_until_blocked(from, to_bb, |b| b << 9, 12);
        } else if rank_diff > 0 && file_diff < 0 {
            // up-left
            mask = super::scan_ray_until_blocked(from, to_bb, |b| b << 7, 12);
        } else if rank_diff < 0 && file_diff > 0 {
            // down-right
            mask = super::scan_ray_until_blocked(from, to_bb, |b| b >> 7, 12);
        } else if rank_diff < 0 && file_diff < 0 {
            // down-left
            mask = super::scan_ray_until_blocked(from, to_bb, |b| b >> 9, 12);
        }
    }
    // Case where rank_diff == file_diff == 0 intentionally left blank

    mask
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
