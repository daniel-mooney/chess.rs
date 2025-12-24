#![allow(unused_parens)]

use crate::board;

use std::sync::OnceLock;
use strum::{EnumCount, IntoEnumIterator};
use log::warn;

static KING_ATTACKS: OnceLock<[board::Bitboard; board::Square::COUNT]> = OnceLock::new();
static KNIGHT_ATTACKS: OnceLock<[board::Bitboard; board::Square::COUNT]> = OnceLock::new();


/// Initialises the king piece attack map `Bitboard`s.
pub(super) fn init_king_attacks() {
    if KING_ATTACKS.get().is_some() {
        warn!("King attacks is already initialised.");
        return;
    }

    let mut king_attacks = [board::Bitboard::EMPTY; board::Square::COUNT];

    for sq in board::Square::iter() {
        king_attacks[sq] = generate_king_attack(sq);
    }

    KING_ATTACKS.set(king_attacks).ok();        // Already checked if OnceLock was initialised.
}

/// Initialises the knight piece attack map `Bitboard`s.
pub(super) fn init_knight_attacks() {
    if KNIGHT_ATTACKS.get().is_some() {
        warn!("Knight attacks is already initialised");
    }

    let mut knight_attacks = [board::Bitboard::EMPTY; board::Square::COUNT];

    for sq in board::Square::iter() {
        knight_attacks[sq] = generate_knight_attack(sq);
    }

    KNIGHT_ATTACKS.set(knight_attacks).ok();    // Already checked if OnceLock is initialised
}

/// Generates the attack squares for a king at a given `square`.
fn generate_king_attack(square: board::Square) -> board::Bitboard {
    let sq_bb = board::Bitboard::from(square);

    // Create masks to prevent wrap-around on board edges
    let left = sq_bb & !board::Bitboard::FILE_A;
    let right = sq_bb & !board::Bitboard::FILE_H;

    let attack_mask = (
        (sq_bb << 8) | (sq_bb >> 8) |       // North, South
        (right << 1) | (left >> 1) |        // East, West
        (right << 9) | (left << 7) |        // NE, NW
        (right >> 7) | (left >> 9)          // SE, SW
    );

    attack_mask
}

/// Generates the attack squares for a knight at a given `square`.
fn generate_knight_attack(square: board::Square) -> board::Bitboard {
    let sq_bb = board::Bitboard::from(square);

    // Create masks to prevent wrap-around on board edges
    let left = sq_bb & !board::Bitboard::FILE_A;
    let right = sq_bb & !board::Bitboard::FILE_H;

    let l_left = sq_bb & !(board::Bitboard::FILE_A | board::Bitboard::FILE_B);
    let r_right = sq_bb & !(board::Bitboard::FILE_H | board::Bitboard::FILE_G);

    let attack_mask = (
        (left << 15) | (right << 17) |      // NNW, NNE
        (l_left << 6) | (r_right << 10) |   // NWW, NEE
        (l_left >> 10) | (r_right >> 6) |   // SWW, SEE
        (left >> 17) | (right >> 15)        // SSW, SSE
    );

    attack_mask
}

/// Returns a `Bitboard` corresponding to a king's attack map on a given `square`.
/// 
/// # Panics
/// Panics if `init_king_attacks()` has not been called before this function is first called.
pub fn get_king_attack_map(square: board::Square) -> board::Bitboard {
    let attacks = KING_ATTACKS.get().expect("King attacks not initialised");
    attacks[square]
}

/// Returns a `Bitboard` corresponding to a knight's attack map on a given `square`.
/// 
/// # Panics
/// Panics if `init_knight_attacks()` has not been called before this function is first called.
pub fn get_knight_attack_map(square: board::Square) -> board::Bitboard {
    let attacks = KNIGHT_ATTACKS.get().expect("Knight attacks not initialised");
    attacks[square]
}