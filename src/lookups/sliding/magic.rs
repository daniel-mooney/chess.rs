use log::warn;
use strum::{EnumCount, IntoEnumIterator};

use crate::board::{Bitboard, Piece, Square};
use crate::lookups::sliding::masks;
use rand::Rng;
use std::sync::OnceLock;


/// A magic number used to hash an occupancy Bitboard
#[derive(Clone, Copy)]
struct Magic {
    pub magic: u64,
    pub shift: usize
}

impl Magic {
    fn hash(self, occ: Bitboard) -> usize {
        ((occ.as_u64().wrapping_mul(self.magic)) >> (Square::COUNT - self.shift)) as usize
    }
}

/// Number of bits required to represent all possible occupancies for a given square and piece type
/// Note: Square representation is in correct i.e. A1 = 0, but the arrays are symmetric about the center of the board
/// so it works out correctly.
const ROOK_OCC_BITS: [usize; Square::COUNT] = [
    12, 11, 11, 11, 11, 11, 11, 12,
    11, 10, 10, 10, 10, 10, 10, 11,
    11, 10, 10, 10, 10, 10, 10, 11,
    11, 10, 10, 10, 10, 10, 10, 11,
    11, 10, 10, 10, 10, 10, 10, 11,
    11, 10, 10, 10, 10, 10, 10, 11,
    11, 10, 10, 10, 10, 10, 10, 11,
    12, 11, 11, 11, 11, 11, 11, 12,
];

const BISHOP_OCC_BITS: [usize; Square::COUNT] = [
    6, 5, 5, 5, 5, 5, 5, 6,
    5, 5, 5, 5, 5, 5, 5, 5,
    5, 5, 7, 7, 7, 7, 5, 5,
    5, 5, 7, 9, 9, 7, 5, 5,
    5, 5, 7, 9, 9, 7, 5, 5,
    5, 5, 7, 7, 7, 7, 5, 5,
    5, 5, 5, 5, 5, 5, 5, 5,
    6, 5, 5, 5, 5, 5, 5, 6,
];

static ROOK_MAGICS: OnceLock<[Magic; Square::COUNT]> = OnceLock::new();
static BISHOP_MAGICS: OnceLock<[Magic; Square::COUNT]> = OnceLock::new();

static ROOK_ATTACKS: OnceLock<[Box<[Bitboard]>; Square::COUNT]> = OnceLock::new();
static BISHOP_ATTACKS: OnceLock<[Box<[Bitboard]>; Square::COUNT]> = OnceLock::new();


pub(super) fn init_magic_bitboards() {
    init_rook_magics();
    init_rook_attacks();

    init_bishop_magics();
    init_bishop_attacks();
}

pub fn get_rook_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    let rook_magics = ROOK_MAGICS.get().expect("Rook magics not initialised");
    let rook_attacks = ROOK_ATTACKS.get().expect("Rook attacks not initialised");

    let occ = board_cfg & masks::get_rook_occupancy_mask(square);   // Mask to relevant occupancies

    let magic = rook_magics[square];
    let magic_idx = magic.hash(occ);

    rook_attacks[square][magic_idx]
}

pub fn get_bishop_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    let bishop_magics = BISHOP_MAGICS.get().expect("Bishop magics not initialised");
    let bishop_attacks = BISHOP_ATTACKS.get().expect("Bishop attacks not initialised");

    let occ = board_cfg & masks::get_bishop_occupancy_mask(square);   // Mask to relevant occupancies

    let magic = bishop_magics[square];
    let magic_idx = magic.hash(occ);

    bishop_attacks[square][magic_idx]
}

pub fn get_queen_attack(square: Square, board_cfg: Bitboard) -> Bitboard {
    get_rook_attack(square, board_cfg) | get_bishop_attack(square, board_cfg)
}

/// Initialises the magic number for each piece type at each square
fn init_bishop_magics() {
    if BISHOP_MAGICS.get().is_some() {
        warn!("Bishop magics are already initialised.");
        return;
    }

    
    let mut bishop_magics = [Magic{ magic: 0, shift: 0}; Square::COUNT];

    for sq in Square::iter() {
        bishop_magics[sq] = find_magic(sq, BISHOP_OCC_BITS[sq], Piece::Bishop).unwrap();
    }

    BISHOP_MAGICS.set(bishop_magics).ok();
}

fn init_rook_magics() {
    if ROOK_MAGICS.get().is_some() {
        warn!("Rook magics are already initialised.");
        return;
    }

    let mut rook_magics = [Magic{ magic: 0, shift: 0}; Square::COUNT];

    for sq in Square::iter() {
        rook_magics[sq] = find_magic(sq, ROOK_OCC_BITS[sq], Piece::Rook).unwrap();
    }

    ROOK_MAGICS.set(rook_magics).ok();
}

/// Initialises the attack maps indexed by a magic number
fn init_rook_attacks() {
    if ROOK_ATTACKS.get().is_some() {
        warn!("Rook attacks is already initialised.");
        return;
    }

    let rook_magics = ROOK_MAGICS.get().expect("Rook magics not initialised");

    let rook_attacks: [Box<[Bitboard]>; Square::COUNT] =
        std::array::from_fn(|i| {
            let sq = Square::try_from(i as u8).unwrap();
            generate_attack_table(
                sq,
                rook_magics[sq], 
                masks::get_rook_occupancy_mask,
                rook_attack_mask
            )
        });

    ROOK_ATTACKS.set(rook_attacks).ok();
}

fn init_bishop_attacks() {
    if BISHOP_ATTACKS.get().is_some() {
        warn!("Bishop attacks is already initialised.");
        return;
    }

    let bishop_magics = BISHOP_MAGICS.get().expect("Bishop magics not initialised");

    let bishop_attacks: [Box<[Bitboard]>; Square::COUNT] =
        std::array::from_fn(|i| {
            let sq = Square::try_from(i as u8).unwrap();
            generate_attack_table(
                sq,
                bishop_magics[sq],
                masks::get_bishop_occupancy_mask,
                bishop_attack_mask
            )
        });
    
    BISHOP_ATTACKS.set(bishop_attacks).ok();
}

/// Generates a table containing attack maps for all possible occupation configurations
/// for a piece located at `square` with an associated `magic`. `occ_mask_fn`produces a
/// `Bitboard` mask for all squares which can be occupied and `attack_mask_fn` produces
/// an attack mask for the piece at square given a board configuration.
fn generate_attack_table(
    square: Square,
    magic: Magic,
    occ_mask_fn: impl Fn(Square) -> Bitboard,
    attack_mask_fn: impl Fn(Square, Bitboard) -> Bitboard
) -> Box<[Bitboard]> {
    let occ_mask = occ_mask_fn(square);
    let n = occ_mask.as_u64().count_ones();    // Number of occupiable squares

    debug_assert_eq!(magic.shift as u32, n);

    let mut attack_maps = vec![Bitboard::EMPTY; 1usize << n].into_boxed_slice();

    for i in 0..attack_maps.len() {
        let occ_cfg = index_to_bitboard(i as u32, n, occ_mask);
        let attack_map = attack_mask_fn(square, occ_cfg);

        let magic_idx = magic.hash(occ_cfg);
        attack_maps[magic_idx] = attack_map;
    }

    attack_maps
}

/// Scans a ray from `start_square` in a direction given by `step` until it is
/// blocked by a piece on `board`. Returns a ray mask which doesnot include `start_square`.
fn scan_ray_until_blocked(
    start_square: Square,
    board: Bitboard,
    step: impl Fn(Bitboard) -> Bitboard,
    max_steps: usize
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

/// Returns an attack mask for the provided `board` configuration with a rook at `square` 
fn rook_attack_mask(square: Square, board: Bitboard) -> Bitboard {
    // Union of rays in all rook directions
    scan_ray_until_blocked(square, board, |b| b << 8, Bitboard::HEIGHT)         // Up
        | scan_ray_until_blocked(square, board, |b| b >> 8, Bitboard::HEIGHT)   // Down
        | scan_ray_until_blocked(square, board, |b| (b & !Bitboard::FILE_A) >> 1, Bitboard::WIDTH)    // Left
        | scan_ray_until_blocked(square, board, |b| (b & !Bitboard::FILE_H) << 1, Bitboard::WIDTH)    // Right
}

/// Returns an attack mask for the provided `board` configuration with a bishop at `square`
fn bishop_attack_mask(square: Square, board: Bitboard) -> Bitboard {
    // Union of rays in all bishop directions
    scan_ray_until_blocked(square, board, |b| (b & !Bitboard::FILE_H) << 9, 12)      // Up-Right
        | scan_ray_until_blocked(square, board, |b| (b & !Bitboard::FILE_A) << 7, 12)   // Up-Left
        | scan_ray_until_blocked(square, board, |b| (b & !Bitboard::FILE_H) >> 7, 12)   // Down-Right
        | scan_ray_until_blocked(square, board, |b| (b & !Bitboard::FILE_A) >> 9, 12)   // Down-Left

}

/// Converts an `index` which represents a occupation of an `occ` mask
/// consisting of `bits` possible occupying locations.
fn index_to_bitboard(index: u32, bits: u32, occ: Bitboard) -> Bitboard {
    let mut result = 0u64;
    let mut bb_u64 = occ.as_u64();

    for i in 0..bits {
        let bit_idx = bb_u64.trailing_zeros();
        bb_u64 &= bb_u64 - 1;       // Remove least-significant one

        // Set bitboard square if index encodes it as occupied
        if index & (1u32 << i) != 0 {
            result |= 1u64 << bit_idx;  
        }
    }

    Bitboard::new(result)
}

/// Generates a random u64 with statistically few bits set.
fn random_few_bits() -> u64 {
    let mut rng = rand::rng();
    rng.random::<u64>() & rng.random::<u64>() & rng.random::<u64>()
}

fn find_magic(square: Square, hash_bits: usize, piece: Piece) -> Option<Magic> {
    if hash_bits > 12 {
        panic!("hash_bits amount can not be greater than 12.")
    }

    let occ_mask = match piece {
        Piece::Bishop => masks::get_bishop_occupancy_mask(square),
        Piece::Rook => masks::get_rook_occupancy_mask(square),
        _ => unreachable!(
            "Invalid piece for magic bitboard generation. \
            Only bishops and rooks are supported."
        )
    };

    let attack_mask_fn = match piece {
        Piece::Bishop => bishop_attack_mask,
        Piece::Rook => rook_attack_mask,
        _ => unreachable!()
    };

    let n = occ_mask.as_u64().count_ones();     // Number of occupiable squares

    // Generate attack maps
    let mut attack_maps = [Bitboard::EMPTY; 4096];       // hardcoded 2^12 = 4096
    let mut idx_maps = [Bitboard::EMPTY; 4096];     // Index to occupancy maps

    for i in 0..(1usize << n) {
        idx_maps[i] = index_to_bitboard(i as u32, n, occ_mask);
        attack_maps[i] = attack_mask_fn(square, idx_maps[i]);
    }
    
    // Find magic number
    const MAX_TRIES: usize = 100_000_000;
    let mut used: [Option<Bitboard>; 4096];        // used bitboard indices

    'search_loop: for _ in 0..MAX_TRIES {
        // let magic = random_few_bits();
        let magic = Magic {
            magic: random_few_bits(),
            shift: hash_bits
        };

        // Don't want too few bits set in top 8 bits. (Heuristic)
        let top_bits = (magic.magic.wrapping_mul(occ_mask.as_u64())) & (0xFFu64 << 56);
        if top_bits.count_ones() < 6 {
            continue;
        }

        used = [None; 4096];     // reset used

        // Check if two unique attack maps map to the same index
        for i in 0..((1u64 << n) as usize) {
            let magic_idx = magic.hash(idx_maps[i]);

            match used[magic_idx] {
                None => used[magic_idx] = Some(attack_maps[i]),
                Some(x) if x == attack_maps[i] => {},
                _ => continue 'search_loop,
            }
        }
        
        // The magic does not have any colliding mappings if this line is reached
        return Some(magic);
    }

    warn!("***Magic search failed***");
    return None;
}


#[cfg(test)]
mod test {
    use super::*;
    use crate::{game::Position, test_support};

    #[test]
    fn basic_rook_attack_map_1() {
        masks::init_sliding_occupancy_masks();
        init_magic_bitboards();

        let position = Position::blank();

        let attack_mask_a1 = get_rook_attack(Square::A1, position.occ());
        let mut expect_a1 = Bitboard::FILE_A | Bitboard::RANK_1;
        expect_a1.clear(Square::A1);
        assert_eq!(attack_mask_a1, expect_a1);

        let attack_mask_d4 = get_rook_attack(Square::D4, position.occ());
        let mut expect_d4 = Bitboard::FILE_D | Bitboard::RANK_4;
        expect_d4.clear(Square::D4);
        assert_eq!(attack_mask_d4, expect_d4);

        let attack_mask_h8 = get_rook_attack(Square::H8, position.occ());
        let mut expect_h8 = Bitboard::FILE_H | Bitboard::RANK_8;
        expect_h8 .clear(Square::H8);
        assert_eq!(attack_mask_h8, expect_h8);

        let attack_mask_e8 = get_rook_attack(Square::E8, position.occ());
        let mut expect_e8 = Bitboard::FILE_E | Bitboard::RANK_8;
        expect_e8.clear(Square::E8);
        assert_eq!(attack_mask_e8, expect_e8);


    }

    #[test]
    #[ignore]
    fn basic_rook_attack_map_2() {
        println!();
        masks::init_sliding_occupancy_masks();
        init_magic_bitboards();

        let board = [
            'r', '_', 'b', '_', 'k', '_', '_', '_',
            '_', '_', '_', '_', '_', '_', '_', '_',
            '_', '_', '_', '_', '_', '_', '_', 'q',
            '_', '_', '_', 'Q', '_', '_', '_', '_',
            '_', 'P', '_', '_', '_', '_', '_', '_',
            'P', '_', 'P', '_', '_', '_', '_', '_',
            '_', 'B', '_', '_', 'P', 'P', '_', '_',
            '_', '_', '_', '_', 'K', '_', '_', 'R',
        ];

        let position = test_support::position_from_chars(board);
        let attack_mask_h1 = get_rook_attack(Square::H1, position.occ());
        let attack_mask_e4 = get_rook_attack(Square::E4, position.occ());
        let attack_mask_d8 = get_rook_attack(Square::D8, position.occ());

        test_support::bitboard_pprint(position.occ());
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