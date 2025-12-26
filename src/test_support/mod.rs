use crate::board;


pub fn bitboard_pprint(b: board::Bitboard) {
    // print out individual bits in 8 x 8 board.
    for i in (0..8).rev() {
        let sq = unsafe{ board::Square::from_index_unchecked(i * 8) };
        let value = if b.is_set(sq)  { 1 } else { 0 };
        
        print!("{}", value);

        for k in 1..8 {
            let sq = unsafe { board::Square::from_index_unchecked(i * 8 + k) };

            let value = if b.is_set(sq) { 1 } else { 0 };
            print!(" {}", value);
        }

        println!();
    }
}