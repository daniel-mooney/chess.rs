use std::{ops, u64};
use strum::EnumCount;
use strum_macros::{Display, EnumCount, EnumIter, EnumString};

use crate::errors;

/// A chess piece on that can be on a board.
#[derive(Clone, Copy, PartialEq, Eq, EnumCount, EnumIter, Debug)]
pub enum Piece {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

/// A piece that a pawn can promote to when it ahs reached the final rank
#[derive(Clone, Copy, Debug)]
pub enum PromotionPiece {
    Knight,
    Bishop,
    Rook,
    Queen,
}

impl From<PromotionPiece> for Piece {
    /// Converts a `PromotionPiece` to its corresponding `Piece`
    fn from(value: PromotionPiece) -> Self {
        match value {
            PromotionPiece::Knight => Piece::Knight,
            PromotionPiece::Bishop => Piece::Bishop,
            PromotionPiece::Rook => Piece::Rook,
            PromotionPiece::Queen => Piece::Queen,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, EnumCount, EnumIter, Debug)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

impl<const N: usize> ops::Index<Color> for [[Bitboard; N]; Color::COUNT] {
    type Output = [Bitboard; N];

    fn index(&self, index: Color) -> &Self::Output {
        match index {
            Color::White => &self[0],
            Color::Black => &self[1],
        }
    }
}

impl<const N: usize> ops::IndexMut<Color> for [[Bitboard; N]; Color::COUNT] {
    fn index_mut(&mut self, index: Color) -> &mut Self::Output {
        match index {
            Color::White => &mut self[0],
            Color::Black => &mut self[1],
        }
    }
}

impl ops::Index<Piece> for [Bitboard; Piece::COUNT] {
    type Output = Bitboard;

    fn index(&self, index: Piece) -> &Self::Output {
        match index {
            Piece::Pawn => &self[0],
            Piece::Knight => &self[1],
            Piece::Bishop => &self[2],
            Piece::Rook => &self[3],
            Piece::Queen => &self[4],
            Piece::King => &self[5],
        }
    }
}

impl ops::IndexMut<Piece> for [Bitboard; Piece::COUNT] {
    fn index_mut(&mut self, index: Piece) -> &mut Self::Output {
        match index {
            Piece::Pawn => &mut self[0],
            Piece::Knight => &mut self[1],
            Piece::Bishop => &mut self[2],
            Piece::Rook => &mut self[3],
            Piece::Queen => &mut self[4],
            Piece::King => &mut self[5],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumIter, EnumString, Display, EnumCount)]
#[repr(u8)]
#[rustfmt::skip]
pub enum Square {
    A1 = 0, B1, C1, D1, E1, F1, G1, H1,
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8,
}

impl Square {
    /// Get the file (0-7) of the square
    ///
    /// # Examples
    /// ```
    /// # use engine::board::Square;
    /// let sq = Square::C4;
    /// assert_eq!(sq.file(), 2);
    /// ```
    #[inline]
    pub const fn file(self) -> usize {
        (self as usize) & 0b000111 // Same as modulo by 2^3 = 8
    }

    /// Get the rank (0-7) of the square
    ///
    /// # Examples
    /// ```
    /// # use engine::board::Square;
    /// let sq = Square::C4;
    /// assert_eq!(sq.rank(), 3);
    /// ```
    #[inline]
    pub const fn rank(self) -> usize {
        (self as usize) >> 3 // Same as floor dividing by 2^3
    }

    /// Get the index (0-63) of the square
    ///
    /// # Examples
    /// ```
    /// # use engine::board::Square;
    /// let sq = Square::A2;
    /// assert_eq!(sq.index(), 8);
    /// ```
    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    pub unsafe fn from_file_and_rank_unchecked(file: usize, rank: usize) -> Square {
        unsafe { Self::from_index_unchecked((rank * 8 + file) as u8) }
    }

    /// Creates a `Square` from its corresponding index (0-63).
    /// Indexing starts at `A1` (idx = 0), moving row-wise, ending at `H8` (idx = 63).
    ///
    /// # Safety
    /// Caller MUST guarantee `0 <= index < 64`
    ///
    /// # Examples
    /// ```
    /// # use engine::board::Square;
    /// let sq = unsafe{ Square::from_index_unchecked(1) };
    /// assert_eq!(sq, Square::B1);
    /// ```
    #[inline]
    pub const unsafe fn from_index_unchecked(idx: u8) -> Self {
        unsafe { std::mem::transmute(idx) }
    }

    /// Reflects a square about a horizontal axis splitting the board in two.
    ///
    /// # Examples
    /// ```
    /// # use engine::board::Square;
    /// let sq = Square::C2;
    /// assert_eq!(sq.flip(), Square::C7);
    /// ```
    pub fn flip(self) -> Self {
        let reflected_index = self.index() ^ 0b111000; // Flip rank bits

        // Safe since reflected_index is guaranteed to be in 0..63
        unsafe { Square::from_index_unchecked(reflected_index as u8) }
    }
}

impl TryFrom<u8> for Square {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if value < Square::COUNT as u8 {
            Ok(unsafe { Square::from_index_unchecked(value) })
        } else {
            Err(format!(
                "Square index out of bounds (must be 0-{})",
                Square::COUNT - 1
            ))
        }
    }
}

impl From<Square> for u8 {
    fn from(value: Square) -> Self {
        value as u8
    }
}

/// A `Bitboard` is a binary representation of a chess board.
/// Each bit represents a single square.
/// A bit is set to 1 if it is occupied and 0 if not.
/// 0 and 1 can be also used to represent other things in a `Bitboard`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bitboard(u64);

impl ops::BitAnd for Bitboard {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 & rhs.0)
    }
}

impl ops::BitAndAssign for Bitboard {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl ops::BitOr for Bitboard {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 | rhs.0)
    }
}

impl ops::BitOrAssign for Bitboard {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl ops::BitXor for Bitboard {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 ^ rhs.0)
    }
}

impl ops::BitXorAssign for Bitboard {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }
}

impl ops::Not for Bitboard {
    type Output = Self;

    fn not(self) -> Self::Output {
        Bitboard(!self.0)
    }
}

impl ops::Shl<usize> for Bitboard {
    type Output = Self;

    fn shl(self, rhs: usize) -> Self::Output {
        debug_assert!(
            rhs < Square::COUNT,
            "Shifting a bitboard by more than {}",
            Square::COUNT - 1
        );
        Bitboard(self.0 << rhs)
    }
}

impl ops::Shr<usize> for Bitboard {
    type Output = Self;

    fn shr(self, rhs: usize) -> Self::Output {
        debug_assert!(
            rhs < Square::COUNT,
            "Shifting a bitboard by more than {}",
            Square::COUNT - 1
        );
        Bitboard(self.0 >> rhs)
    }
}

impl From<Square> for Bitboard {
    #[inline]
    fn from(square: Square) -> Self {
        Bitboard(1u64 << (square as u8))
    }
}

impl<const N: usize> From<&[Square; N]> for Bitboard {
    fn from(value: &[Square; N]) -> Self {
        let mut bitboard = Bitboard::EMPTY;

        for &sq in value {
            bitboard.set(sq);
        }

        bitboard
    }
}

/// Allows indexing into an array of `Bitboard`s using `Square` Enum variants
/// if the number of elements in the array equals the number of squares.
/// This is useful for indexing into attack map tables.
impl<T> ops::Index<Square> for [T; Square::COUNT] {
    type Output = T;

    fn index(&self, square: Square) -> &Self::Output {
        &self[square as usize]
    }
}

impl<T> ops::IndexMut<Square> for [T; Square::COUNT] {
    fn index_mut(&mut self, square: Square) -> &mut Self::Output {
        &mut self[square as usize]
    }
}

impl Bitboard {
    pub const EMPTY: Bitboard = Bitboard(0);
    pub const FULL: Bitboard = Bitboard(u64::MAX);
    pub const HEIGHT: usize = 8;
    pub const WIDTH: usize = 8;

    // FILE Masks
    pub const FILE_A: Bitboard = Bitboard(0x0101010101010101);
    pub const FILE_B: Bitboard = Bitboard(0x0202020202020202);
    pub const FILE_C: Bitboard = Bitboard(0x0404040404040404);
    pub const FILE_D: Bitboard = Bitboard(0x0808080808080808);
    pub const FILE_E: Bitboard = Bitboard(0x1010101010101010);
    pub const FILE_F: Bitboard = Bitboard(0x2020202020202020);
    pub const FILE_G: Bitboard = Bitboard(0x4040404040404040);
    pub const FILE_H: Bitboard = Bitboard(0x8080808080808080);
    // RANK Masks
    pub const RANK_1: Bitboard = Bitboard(0x00000000000000FF);
    pub const RANK_2: Bitboard = Bitboard(0x000000000000FF00);
    pub const RANK_3: Bitboard = Bitboard(0x0000000000FF0000);
    pub const RANK_4: Bitboard = Bitboard(0x00000000FF000000);
    pub const RANK_5: Bitboard = Bitboard(0x000000FF00000000);
    pub const RANK_6: Bitboard = Bitboard(0x0000FF0000000000);
    pub const RANK_7: Bitboard = Bitboard(0x00FF000000000000);
    pub const RANK_8: Bitboard = Bitboard(0xFF00000000000000);

    pub const DIAGONALS_MASK: [Bitboard; Square::COUNT] = Bitboard::init_diagonal_masks();

    pub fn new(value: u64) -> Self {
        Bitboard(value)
    }

    pub const fn as_u64(self) -> u64 {
        self.0
    }

    pub fn as_square(&self) -> Option<Square> {
        debug_assert!(
            self.0.count_ones() == 1, 
            "Only Bitboards representing a single piece can be converted to a square"
        );

        let idx = self.0.trailing_zeros();
        Square::try_from(idx as u8).ok()
    }

    /// Initialise the DIAGONALS_MASK array
    pub const fn init_diagonal_masks() -> [Bitboard; Square::COUNT] {
        let mut diagonal_masks = [Bitboard::EMPTY; Square::COUNT];

        let mut i = 0;
        while i < Square::COUNT {
            let sq = unsafe { Square::from_index_unchecked(i as u8) };
            diagonal_masks[i] = Self::generate_diagonal_masks(sq);

            i += 1;
        }

        diagonal_masks
    }

    /// Generates a mask for both diagonals going through a given `square`
    const fn generate_diagonal_masks(square: Square) -> Bitboard {
        // Cannot use actual Bitboard to iteratively build mask since bitwise operations are const fn.
        let mut mask = 0u64;

        // cmp::min does not work in this const context. Need to define custom min that does work.
        const fn min(a: usize, b: usize) -> usize {
            if a < b { a } else { b }
        }

        // Fill out bottom left to top right diagonal.
        let mut i_file = square.file().saturating_sub(square.rank());
        let mut i_rank = square.rank().saturating_sub(square.file());

        while (i_file < Self::HEIGHT) && (i_rank < Self::WIDTH) {
            let square_index = i_rank * 8 + i_file;
            let sq_bb = 1u64 << square_index;
            mask |= sq_bb;

            i_file += 1;
            i_rank += 1;
        }

        // Fill out top left to bottom right diagonal
        i_file = min(square.file() + square.rank(), Self::HEIGHT - 1);
        i_rank = square.file() + square.rank() - i_file;

        while i_rank < Self::WIDTH {
            let square_index = i_rank * 8 + i_file;
            let sq_bb = 1u64 << square_index;
            mask |= sq_bb;

            // i_file is unsigned. Cannot check i_file >= 0 in loop condition.
            if i_file == 0 {
                break;
            }

            i_file -= 1;
            i_rank += 1;
        }

        Bitboard(mask)
    }

    /// Get the file mask for the given file index (0-7)
    pub fn get_file_mask(square: Square) -> Bitboard {
        static FILES: [Bitboard; 8] = [
            Bitboard::FILE_A,
            Bitboard::FILE_B,
            Bitboard::FILE_C,
            Bitboard::FILE_D,
            Bitboard::FILE_E,
            Bitboard::FILE_F,
            Bitboard::FILE_G,
            Bitboard::FILE_H,
        ];

        FILES[square.file()]
    }

    /// Get the rank mask for the given rank index (0-7)
    pub fn get_rank_mask(square: Square) -> Bitboard {
        static RANKS: [Bitboard; 8] = [
            Bitboard::RANK_1,
            Bitboard::RANK_2,
            Bitboard::RANK_3,
            Bitboard::RANK_4,
            Bitboard::RANK_5,
            Bitboard::RANK_6,
            Bitboard::RANK_7,
            Bitboard::RANK_8,
        ];

        RANKS[square.rank()]
    }

    /// Get the mask for both diagonals going through `square`
    #[inline]
    pub fn get_diagonal_mask(square: Square) -> Bitboard {
        Self::DIAGONALS_MASK[square]
    }

    /// Check if the bit at `square` is set in a Bitboard
    #[inline]
    pub fn is_set(&self, square: Square) -> bool {
        (self.0 >> (square as u8)) & 1 != 0
    }

    /// Set the bit at `square` in a Bitboard
    #[inline]
    pub fn set(&mut self, square: Square) {
        debug_assert!(
            !self.is_set(square),
            "Logic Error: Tried to set an already set square {:?}.\nCurrent board: {:?}",
            square,
            self
        );

        self.0 |= 1u64 << (square as u8);
    }

    /// Clear the bit at `square` in a Bitboard
    #[inline]
    pub fn clear(&mut self, square: Square) {
        // debug_assert!(
        //     self.is_set(square),
        //     "Logic Error: Tried to clear an already cleared square {:?}.\nCurrent board: {:?}",
        //     square,
        //     self
        // );

        self.0 &= !(1u64 << (square as u8));
    }

    /// Moves a bit from `from` to `to` in a Bitboard
    #[inline]
    pub fn move_bit(&mut self, from: Square, to: Square) {
        self.clear(from);
        self.set(to);
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// A `Move` in chess
///
/// Bit layout (from MSB to LSB):
/// 1 bits: Unused
/// 6 bits: From square (0-63)
/// 6 bits: To square (0-63)
/// 3 bits: Promotion piece (0 = none, 1 = Knight, 2 = Bishop, 3 = Rook, 4 = Queen)
pub struct Move(u16);

// TODO: Can make masking and shifting more efficient. Currently two operations: masking + shifting.
impl Move {
    // Masks get the right amount of bits. Shifts, put the bits in
    // the write place in the encoding.
    // Must apply shift to mask in order to pick out values.
    const FROM_MASK: u16 = 0b00111111;
    const FROM_SHIFT: usize = 9;

    const TO_MASK: u16 = 0b00111111;
    const TO_SHIFT: usize = 3;

    const PROMO_MASK: u16 = 0b00000111;
    const PROMO_SHIFT: usize = 0;

    /// Creates a new `Move`.
    ///
    /// **Note:** The `Move`'s color is implied from the internal state of [`Game`].
    ///
    /// # Errors
    /// Error handling for invalid moves is done when the `Move` is passed to the [`Game`] type.
    /// Not when it is created.
    pub fn new(from: Square, to: Square, promotion: Option<PromotionPiece>) -> Self {
        let from: u16 = u8::from(from) as u16 & Self::FROM_MASK;
        let to: u16 = u8::from(to) as u16 & Self::TO_MASK;
        let promo_bits: u16 = Self::promo_to_bits(promotion) & Self::PROMO_MASK;

        Self(from << Self::FROM_SHIFT | to << Self::TO_SHIFT | promo_bits << Self::PROMO_SHIFT)
    }

    pub fn from(&self) -> Square {
        let from_bits = ((self.0 >> Self::FROM_SHIFT) & Self::FROM_MASK) as u8;
        Square::try_from(from_bits).unwrap()
    }

    pub fn to(&self) -> Square {
        let to_bits = ((self.0 >> Self::TO_SHIFT) & Self::TO_MASK) as u8;
        Square::try_from(to_bits).unwrap()
    }

    pub fn promotion(&self) -> Result<Option<PromotionPiece>, errors::BitCodingError> {
        let promo_bits = ((self.0 >> Self::PROMO_SHIFT) & Self::PROMO_MASK) as u8;
        Self::bits_to_promo(promo_bits)
    }

    /// Unpacks the `Move` into its components.
    pub fn unpack(&self) -> (Square, Square, Option<PromotionPiece>) {
        (self.from(), self.to(), self.promotion().unwrap())
    }

    /// Converts a `PromotionPiece` into a binary representation.
    ///
    /// **Note:** Returns a `u16` although the encoding can fit into 3 bits.
    fn promo_to_bits(promotion: Option<PromotionPiece>) -> u16 {
        match promotion {
            Some(PromotionPiece::Knight) => 1,
            Some(PromotionPiece::Bishop) => 2,
            Some(PromotionPiece::Rook) => 3,
            Some(PromotionPiece::Queen) => 4,
            _ => 0,
        }
    }

    /// Converts a 3-bit binary representation.
    fn bits_to_promo(promo_bits: u8) -> Result<Option<PromotionPiece>, errors::BitCodingError> {
        match promo_bits {
            0 => Ok(None),
            1 => Ok(Some(PromotionPiece::Knight)),
            2 => Ok(Some(PromotionPiece::Bishop)),
            3 => Ok(Some(PromotionPiece::Rook)),
            4 => Ok(Some(PromotionPiece::Queen)),
            _ => Err(errors::BitCodingError::ValueOutOfRange),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastlingDirection {
    KingSide,
    QueenSide,
}

/// Stores the castling rights
///
/// Bit order: (0) Wk, (1) Wq, (2) Bk, (3) Bq
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct CastlingRights(u8);

impl CastlingRights {
    pub const NONE: Self = Self(0);
    pub const ALL: Self = Self(0b00001111);
    pub const WK: Self = Self(1 << 0); // White kingside
    pub const WQ: Self = Self(1 << 1); // White queenside
    pub const BK: Self = Self(1 << 2); // Black kingside
    pub const BQ: Self = Self(1 << 3); // Black queenside

    #[inline]
    pub fn new() -> Self {
        Self::ALL
    }

    #[inline]
    pub fn blank() -> Self {
        Self::NONE
    }

    #[inline]
    pub fn has(self, color: Color, side: CastlingDirection) -> bool {
        let flag = match (color, side) {
            (Color::White, CastlingDirection::KingSide) => Self::WK,
            (Color::White, CastlingDirection::QueenSide) => Self::WQ,
            (Color::Black, CastlingDirection::KingSide) => Self::BK,
            (Color::Black, CastlingDirection::QueenSide) => Self::BQ,
        };

        (self.0 & flag.0) != 0
    }

    #[inline]
    pub fn set(&mut self, color: Color, side: CastlingDirection) {
        let flag = match (color, side) {
            (Color::White, CastlingDirection::KingSide) => Self::WK,
            (Color::White, CastlingDirection::QueenSide) => Self::WQ,
            (Color::Black, CastlingDirection::KingSide) => Self::BK,
            (Color::Black, CastlingDirection::QueenSide) => Self::BQ,
        };

        self.0 |= flag.0;
    }

    #[inline]
    pub fn clear(&mut self, color: Color, side: CastlingDirection) {
        let flag = match (color, side) {
            (Color::White, CastlingDirection::KingSide) => Self::WK,
            (Color::White, CastlingDirection::QueenSide) => Self::WQ,
            (Color::Black, CastlingDirection::KingSide) => Self::BK,
            (Color::Black, CastlingDirection::QueenSide) => Self::BQ,
        };

        self.0 &= !flag.0;
    }

    #[inline]
    pub fn clear_all(&mut self) {
        self.0 = 0;
    }

    #[inline]
    pub fn clear_color(&mut self, color: Color) {
        match color {
            Color::White => self.0 &= 0b11111100,
            Color::Black => self.0 &= 0b11110011,
        }
    }

    #[inline]
    pub fn to_u8(self) -> u8 {
        self.0
    }
}

#[cfg(test)]
mod test {
    use crate::{primitives, test_support};

    #[test]
    #[ignore]
    fn show_diagonal_mask() {
        println!();
        let square = primitives::Square::C8;
        let mask = primitives::Bitboard::get_diagonal_mask(square);

        println!("Testing square: {:?} ({})", square, square.index());
        test_support::bitboard_pprint(mask);
    }

    #[test]
    fn test_get_file_mask() {
        let square = primitives::Square::B2;
        let file_mask = primitives::Bitboard::get_file_mask(square);

        assert_eq!(file_mask, primitives::Bitboard::FILE_B);
    }

    #[test]
    fn test_get_rank_mask() {
        let square = primitives::Square::H6;
        let rank_mask = primitives::Bitboard::get_rank_mask(square);

        assert_eq!(rank_mask, primitives::Bitboard::RANK_6);
    }
}
