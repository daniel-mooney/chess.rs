use crate::board;


pub fn bitboard_pprint(b: board::Bitboard) {
    // print out individual bits in 8 x 8 board.
    for i in (0..8).rev() {
        let value = if (b & (1u64 << (i * 8))) != 0u64 { 1 } else { 0 };
        print!("{}", value);

        for k in 1..8 {
            let value = if (b & (1u64 << (i * 8 + k))) != 0u64 { 1 } else { 0 };
            print!(" {}", value);
        }

        println!();
    }
}