#![allow(dead_code)]
use crate::primitives::{Bitboard, Square};

pub fn bitboard_pprint(b: Bitboard) {
    const GREEN: &str = "\x1b[32m";
    const CYAN: &str = "\x1b[36m";
    const RESET: &str = "\x1b[0m";

    for i in (0..8).rev() {
        // rank label (green)
        print!("{}{}{} ", GREEN, i + 1, RESET);

        let sq = unsafe { Square::from_index_unchecked(i * 8) };
        let value = if b.is_set(sq) { 1 } else { 0 };
        print!("{}", value);

        for k in 1..8 {
            let sq = unsafe { Square::from_index_unchecked(i * 8 + k) };
            let value = if b.is_set(sq) { 1 } else { 0 };
            print!(" {}", value);
        }

        println!();
    }

    // file labels (cyan)
    print!("  ");
    for file in b'a'..=b'h' {
        print!("{}{}{} ", CYAN, file as char, RESET);
    }
    println!();
}
