#![allow(unused_parens)]

use crate::primitives::{Bitboard, Color, Square};

use log::warn;
use std::sync::OnceLock;
use strum::{EnumCount, IntoEnumIterator};

static KING_ATTACKS: OnceLock<[Bitboard; Square::COUNT]> = OnceLock::new();
static KNIGHT_ATTACKS: OnceLock<[Bitboard; Square::COUNT]> = OnceLock::new();

// ===================================== Public API ====================================== //

pub fn init_fixed_attacks() {
    // init_pawn_attacks();
    init_king_attacks();
    init_knight_attacks();
}

/// Returns a `Bitboard` corresponding to a pawn's attack map on a given `square` and `color`.
/// # Panics
/// Panics if `init_pawn_attacks()` has not been called before this function is first called.
#[inline]
pub fn get_pawn_attack_mask(square: Square, color: Color) -> Bitboard {
    generate_pawn_attack(square, color) // Quicker to calculate bitboard than have a lookup
}

/// Returns a `Bitboard` corresponding to a pawn's push mask on a given `square` and `color`.
#[inline]
pub fn get_pawn_push_mask(square: Square, color: Color) -> Bitboard {
    generate_pawn_push(square, color) // Quicker to calculate bitboard than have a lookup
}

/// Returns a `Bitboard` corresponding to a knight's attack map on a given `square`.
///
/// # Panics
/// Panics if `init_knight_attacks()` has not been called before this function is first called.
#[inline]
pub fn get_knight_attack_mask(square: Square) -> Bitboard {
    let attacks = KNIGHT_ATTACKS
        .get()
        .expect("Knight attacks not initialised");
    attacks[square]
}

/// Returns a `Bitboard` corresponding to a king's attack map on a given `square`.
///
/// # Panics
/// Panics if `init_king_attacks()` has not been called before this function is first called.
#[inline]
pub fn get_king_attack_mask(square: Square) -> Bitboard {
    let attacks = KING_ATTACKS.get().expect("King attacks not initialised");
    attacks[square]
}

// ==================================== Private Helpers ====================================== //

// fn init_pawn_attacks() {
//     if PAWN_ATTACKS.get().is_some() {
//         warn!("Pawn attacks is already initialised.");
//         return;
//     }

//     let mut pawn_attacks = [[Bitboard::EMPTY; Square::COUNT]; Color::COUNT];

//     for color in Color::iter() {
//         for sq in Square::iter() {
//             pawn_attacks[color][sq] = generate_pawn_attack(sq, color);
//         }
//     }

//     PAWN_ATTACKS.set(pawn_attacks).ok();        // Already checked if OnceLock was initialised.
// }

fn generate_pawn_attack(square: Square, color: Color) -> Bitboard {
    let sq_bb = Bitboard::from(square);
    let on_a = sq_bb & !Bitboard::FILE_A;
    let on_h = sq_bb & !Bitboard::FILE_H;

    match color {
        Color::White => on_a << 7 | on_h << 9,
        Color::Black => on_a >> 9 | on_h >> 7,
    }
}

#[inline]
fn generate_pawn_push(square: Square, color: Color) -> Bitboard {
    let mask = Bitboard::from(square);
    let double_push = if matches!(square.rank(), 1 | 6) {
        Bitboard::from(square)
    } else {
        Bitboard::EMPTY
    };
    match color {
        Color::White => mask << 8 | double_push << 16,
        Color::Black => mask >> 8 | double_push >> 16,
    }
}

/// Initialises the king piece attack map `Bitboard`s.
fn init_king_attacks() {
    if KING_ATTACKS.get().is_some() {
        warn!("King attacks is already initialised.");
        return;
    }

    let mut king_attacks = [Bitboard::EMPTY; Square::COUNT];

    for sq in Square::iter() {
        king_attacks[sq] = generate_king_attack(sq);
    }

    KING_ATTACKS.set(king_attacks).ok(); // Already checked if OnceLock was initialised.
}

/// Generates the attack squares for a king at a given `square`.
fn generate_king_attack(square: Square) -> Bitboard {
    let sq_bb = Bitboard::from(square);

    // Create masks to prevent wrap-around on board edges
    let left = sq_bb & !Bitboard::FILE_A;
    let right = sq_bb & !Bitboard::FILE_H;

    let attack_mask = (
        (sq_bb << 8) | (sq_bb >> 8) |       // North, South
        (right << 1) | (left >> 1) |        // East, West
        (right << 9) | (left << 7) |        // NE, NW
        (right >> 7) | (left >> 9)
        // SE, SW
    );

    attack_mask
}

/// Initialises the knight piece attack map `Bitboard`s.
fn init_knight_attacks() {
    if KNIGHT_ATTACKS.get().is_some() {
        warn!("Knight attacks is already initialised");
    }

    let mut knight_attacks = [Bitboard::EMPTY; Square::COUNT];

    for sq in Square::iter() {
        knight_attacks[sq] = generate_knight_attack(sq);
    }

    KNIGHT_ATTACKS.set(knight_attacks).ok(); // Already checked if OnceLock is initialised
}

/// Generates the attack squares for a knight at a given `square`.
fn generate_knight_attack(square: Square) -> Bitboard {
    let sq_bb = Bitboard::from(square);

    // Create masks to prevent wrap-around on board edges
    let left = sq_bb & !Bitboard::FILE_A;
    let right = sq_bb & !Bitboard::FILE_H;

    let l_left = sq_bb & !(Bitboard::FILE_A | Bitboard::FILE_B);
    let r_right = sq_bb & !(Bitboard::FILE_H | Bitboard::FILE_G);

    let attack_mask = (
        (left << 15) | (right << 17) |      // NNW, NNE
        (l_left << 6) | (r_right << 10) |   // NWW, NEE
        (l_left >> 10) | (r_right >> 6) |   // SWW, SEE
        (left >> 17) | (right >> 15)
        // SSW, SSE
    );

    attack_mask
}

#[cfg(test)]
mod test {
    use crate::{lookups::fixed, primitives, test_support};

    #[test]
    #[ignore]
    fn show_pawn_attack_map() {
        println!();
        let attack_map =
            fixed::get_pawn_attack_mask(primitives::Square::E4, primitives::Color::White);
        test_support::bitboard_pprint(attack_map);

        println!();
        let attack_map =
            fixed::get_pawn_attack_mask(primitives::Square::E4, primitives::Color::Black);
        test_support::bitboard_pprint(attack_map);
    }

    #[test]
    #[ignore]
    fn show_pawn_push_map() {
        println!();
        let push_map = fixed::get_pawn_push_mask(primitives::Square::E4, primitives::Color::White);
        test_support::bitboard_pprint(push_map);
        println!();
        let push_map = fixed::get_pawn_push_mask(primitives::Square::E4, primitives::Color::Black);
        test_support::bitboard_pprint(push_map);
    }

    #[test]
    #[ignore]
    fn show_knight_attack_map() {
        fixed::init_knight_attacks();

        let attack_map = fixed::get_knight_attack_mask(primitives::Square::H4);

        println!();
        test_support::bitboard_pprint(attack_map);
    }

    #[test]
    #[ignore]
    fn show_king_attack_map() {
        fixed::init_king_attacks();

        let attack_map = fixed::get_king_attack_mask(primitives::Square::D5);

        println!();
        test_support::bitboard_pprint(attack_map);
    }
}
