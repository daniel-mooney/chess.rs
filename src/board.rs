use std::{ops, cmp};
use strum_macros::{Display, EnumCount, EnumIter, EnumString};
use strum::EnumCount;

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumIter, EnumString, Display, EnumCount)]
#[repr(u8)]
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
    #[inline]
    pub const fn file(self) -> u8 {
        (self as u8) & 7        // Same as modulo by 2^3, since 7 = 0b111
    }

    #[inline]
    pub const fn rank(self) -> u8 {
        (self as u8) >> 3       // Same as floor dividing by 2^3
    }

    #[inline]
    pub const fn index(self) -> u8 {
        self as u8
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
    pub unsafe fn from_index_unchecked(idx: u8) -> Self {
        unsafe { std::mem::transmute(idx) }
    }
}

impl TryFrom<u8> for Square {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if value < Square::COUNT as u8 {
            Ok(unsafe {
                Square::from_index_unchecked(value)
            })
        } else {
            Err(format!("Square index out of bounds (must be 0-{})", Square::COUNT - 1))
        }
    }
}


/// A Bitboard is a binary representation of a chess board.
/// Each bit represents a single square. 
/// A bit is set to 1 if it is occupied and 0 if not. 0 and 1 can be used to represent other things.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bitboard(pub u64);

impl ops::BitAnd for Bitboard {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 & rhs.0)
    }
}

impl ops::BitOr for Bitboard{
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 | rhs.0)
    }
}

impl ops::BitXor for Bitboard {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 ^ rhs.0)
    }
}

impl ops::Not for Bitboard {
    type Output = Self;
    fn not(self) -> Self::Output {
        Bitboard(!self.0)
    }
}

impl ops::Shl<u8> for Bitboard {
    type Output = Self;
    fn shl(self, rhs: u8) -> Self::Output {
        Bitboard(self.0 << rhs)
    }    
}

impl ops::Shr<u8> for Bitboard {
    type Output = Self;
    fn shr(self, rhs: u8) -> Self::Output {
        Bitboard(self.0 >> rhs)
    }    
}

// Allow bitwise with u64 for convience
impl ops::BitAnd<u64> for Bitboard {
    type Output = Bitboard;

    fn bitand(self, rhs: u64) -> Self::Output {
        Bitboard(self.0 & rhs)
    }
}

impl ops::BitOr<u64> for Bitboard {
    type Output = Bitboard;

    fn bitor(self, rhs: u64) -> Self::Output {
        Bitboard(self.0 | rhs)
    }
}

impl ops::BitXor<u64> for Bitboard {
    type Output = Bitboard;

    fn bitxor(self, rhs: u64) -> Self::Output {
        Bitboard(self.0 ^ rhs)
    }
}

impl cmp::PartialEq<u64> for Bitboard {
    fn eq(&self, other: &u64) -> bool {
        self.0 == *other
    }
}

impl ops::Index<Square> for Bitboard {
    type Output = bool;

    fn index(&self, index: Square) -> &Self::Output {
        let bit_is_set = self.0 & (1u64 << index as u8) != 0;
        if bit_is_set {
            &true
        } else {
            &false
        }
    }
}

impl From<Square> for Bitboard {
    #[inline]
    fn from(square: Square) -> Self {
        Bitboard(1u64 << (square as u8))
    }
}

impl Bitboard {
    pub const EMPTY: Bitboard = Bitboard(0);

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

    /// Checks if a bitboard contains a given square/piece at the square.
    #[inline]
    pub fn contains(&self, square: Square) -> bool {
        self[square]
    }

    /// Moves a piece from `from` to `to`.
    #[inline]
    pub fn move_piece(&mut self, from: Square, to: Square) {
        debug_assert!(
            self[from],
            "Logic Error: Tried to move from empty square {:?}.\nCurrent board: {:?}",
            from,
            self
        );

        self.0 &= !(1u64 << (from as u8));      // Clear the 'from' square
        self.0 |= 1u64 << (to as u8);           // Set the 'to' square
    }

    #[inline]
    pub fn add_piece(&mut self, square: Square) {
        debug_assert!(
            !self[square],
            "Logic Error: Tried to add to occupied square {:?}.\nCurrent board: {:?}",
            square,
            self
        );

        self.0 |= 1u64 << (square as u8);
    }

    #[inline]
    pub fn remove_piece(&mut self, square: Square) {
        debug_assert!(
            self[square],
            "Logic Error: Tried to remove from empty square {:?}.\nCurrent board: {:?}",
            square,
            self
        );

        self.0 &= !(1u64 << (square as u8));
    }
}