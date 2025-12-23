mod fixed;
mod sliding;

use std::ops;
use crate::board::{self, Bitboard};

/// Allows indexing into an array of `Bitboard`s using `Square` Enum variants
/// if the number of elements in the array equals the number of squares.
/// This is useful for indexing into attack map tables.
impl ops::Index<board::Square> for [board::Bitboard; board::Square::COUNT] {
    type Output = Bitboard;

    fn index(&self, square: board::Square) -> &Self::Output {
        &self[square as usize]
    }
}

impl ops::IndexMut<board::Square> for [board::Bitboard; board::Square::COUNT] {
    fn index_mut(&mut self, square: board::Square) -> &mut Self::Output {
        &mut self[square as usize]
    }
}