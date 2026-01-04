use std::str::FromStr;

use crate::primitives::{Bitboard, Color, Piece, Square, Move, CastlingRights};
use crate::{errors, lookups};
use strum::{EnumCount, IntoEnumIterator};

pub struct Position {
    pieces: [[Bitboard; Piece::COUNT]; Color::COUNT],       // [color][piece]
    side_to_move: Color,
    castling_rights: CastlingRights,
    en_passant: Option<Square>,
    halfmove_clock: u8,                                     // Draw if this reaches 100
    n_fullmoves: u16,
    square_map: [Option<(Color, Piece)>; Square::COUNT]     // Helper mapping for getting piece type
}

impl Position {
    /// Initialise the game state
    pub fn starting() -> Position {
        let mut position = Self::blank();

        // Initialise White Pieces
        let white = &mut position.pieces[Color::White];

        white[Piece::Pawn] = Bitboard::RANK_2;
        white[Piece::Rook] = Bitboard::from(&[Square::A1, Square::H1]);
        white[Piece::Knight] = Bitboard::from(&[Square::B1, Square::G1]);
        white[Piece::Bishop] = Bitboard::from(&[Square::C1, Square::F1]);
        white[Piece::Queen].set(Square::D1);
        white[Piece::King].set(Square::E1);

        // Initiaise Black pieces
        let black = &mut position.pieces[Color::Black];

        black[Piece::Pawn] = Bitboard::RANK_7;
        black[Piece::Rook] = Bitboard::from(&[Square::A8, Square::H8]);
        black[Piece::Knight] = Bitboard::from(&[Square::B8, Square::G8]);
        black[Piece::Bishop] = Bitboard::from(&[Square::C8, Square::F8]);
        black[Piece::Queen].set(Square::D8);
        black[Piece::King].set(Square::E8);

        // Cannot be called before Bitboard initalisation
        position.fill_square_map();

        position
    }

    /// Creates an new position with empty piece `Bitboard`s.
    pub fn blank() -> Position {
        Self {
            pieces: [[Bitboard::EMPTY; Piece::COUNT]; Color::COUNT],
            side_to_move: Color::White,
            castling_rights: CastlingRights::new(),
            en_passant: None,
            halfmove_clock: 0,
            n_fullmoves: 1,
            square_map: [None; Square::COUNT]
        }
    }

    /// Sets all squares in the square map using the pieces bitboards
    /// 
    /// # Safety 
    /// All piece bitboards must be filled out before this function is called otherwise
    /// the resulting square map will be incorrect.
    /// 
    /// # Performance
    /// This method can be expensive if called repeatibly. It should only be used on
    /// initialisation
    fn fill_square_map(&mut self) {
        self.square_map = [None; Square::COUNT];

        for color in Color::iter() {
            for piece in Piece::iter() {
                let bitboard = self.get_piece_bitboard(color, piece);
                for square in Square::iter() {
                    debug_assert!(
                        !(bitboard.is_set(square) && self.square_map[square].is_some()),
                        "Two pieces cannot occupy the same square at the same time."
                    );

                    if bitboard.is_set(square) {
                        self.square_map[square] = Some((color, piece));
                    }
                }
            }
        }
    }

    /// Creates a `Position` from Forsyth-Edwards Notation (FEN).
    pub fn from_fen(fen: &str) -> Result<Position, errors::FenError> {
        let mut fen_it = fen.split_whitespace();

        let board_data = fen_it.next().ok_or(errors::FenError::InvalidFormat)?;
        let active_color = fen_it.next().ok_or(errors::FenError::InvalidFormat)?;

        let castling_rights = fen_it.next().ok_or(errors::FenError::InvalidFormat)?;
        let en_passant = fen_it.next().ok_or(errors::FenError::InvalidFormat)?;
        let halfmove_clock = fen_it.next().ok_or(errors::FenError::InvalidFormat)?;
        let fullmove_clock = fen_it.next().ok_or(errors::FenError::InvalidFormat)?;

        if fen_it.next().is_some() {
            return Err(errors::FenError::InvalidFormat);
        }

        let mut position = Position::blank();

        Self::fen_parse_board_data(board_data, &mut position).expect("Invalid fen board data");
        position.side_to_move = Self::fen_parse_active_color(active_color).expect("Invalid active color string");
        position.en_passant = Self::fen_parse_en_passant(en_passant).expect("Invalid En Passant string");
        position.castling_rights = Self::fen_parse_castling_rights(castling_rights).expect("Invalid castling rights string");
        position.halfmove_clock = Self::fen_parse_halfmove_clock(halfmove_clock).expect("Invalid halfmove clock string");
        position.n_fullmoves = Self::fen_parse_parse_fullmove_clock(fullmove_clock).expect("Invalid fullmove clock string");       

        Ok(position)
    }

    fn fen_parse_board_data(board_data: &str, pos: &mut Position) -> Result<(), errors::FenError> {
        let mut rank_counter = 0;

        for (i, rank) in board_data.split('/').enumerate() {
            // Underflows if two many ranks i.e. more than 8.
            let r_idx = 7usize.checked_sub(i).ok_or(errors::FenError::TooManySquares)?;
            let mut f_idx = 0;

            for ch in rank.chars() {
                match ch {
                    '0'..='8' => {
                        let blank_count = (ch as u8) - b'0';
                        f_idx += blank_count;
                    }
                    _ => {
                        let (color, piece) = Self::fen_parse_piece(ch)?;
                        let sq = Square::try_from((r_idx as u8) * 8 + f_idx)
                            .map_err(|_| errors::FenError::InvalidPieceChar)?;

                        pos.pieces[color][piece] |= Bitboard::from(sq);
                        f_idx += 1;
                    }
                }
                
                if f_idx > 8 {
                    // Too many squares in a single rank
                    return Err(errors::FenError::TooManySquares);
                }
            }

            if f_idx != 8 {
                // Less than 8 squares in the rank
                return Err(errors::FenError::NotEnoughSquares);
            }

            rank_counter += 1;
        }

        if rank_counter != 8 {
            // Less than 8 ranks
            return Err(errors::FenError::NotEnoughSquares);
        }
        
        Ok(())
    }

    fn fen_parse_piece(ch: char) -> Result<(Color, Piece), errors::FenError> {
        let color = if ch.is_uppercase() {
            Color::White
        } else {
            Color::Black
        };

        let piece = match ch.to_ascii_lowercase() {
            'p' => Piece::Pawn,
            'n' => Piece::Knight,
            'b' => Piece::Bishop,
            'r' => Piece::Rook,
            'q' => Piece::Queen,
            'k' => Piece::King,
            _ => return Err(errors::FenError::InvalidPieceChar),
        };

        Ok((color, piece))
    }

    fn fen_parse_active_color(ch: &str) -> Result<Color, errors::FenError> {
        let color = match ch {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(errors::FenError::InvalidActivePlayer)
        };

        Ok(color)
    }

    fn fen_parse_castling_rights(rights_str: &str) -> Result<CastlingRights, errors::FenError> {
        let mut rights = CastlingRights::blank();
        let mut it = rights_str.chars();

        for (i, ch) in it.by_ref().take(4).enumerate() {
            let to_set = match ch {
                'K' => CastlingRights::WK,
                'Q' => CastlingRights::WQ,
                'k' => CastlingRights::BK,
                'q' => CastlingRights::BQ,
                '-' if i == 0 => break,   // No castling rights
                _ => return Err(errors::FenError::InvalidCastlingRights)
            };

            rights.set(to_set);
        }

        if it.next().is_some() {
            return Err(errors::FenError::InvalidCastlingRights);
        }

        Ok(rights)
    }

    fn fen_parse_en_passant(ch: &str) -> Result<Option<Square>, errors::FenError> {
        let ep_square = match ch.to_ascii_uppercase().as_str() {
            "-" => None,
            x => Some(Square::from_str(x).map_err(|_| errors::FenError::InvalidEnPassant)?)
        };

        Ok(ep_square)
    }

    fn fen_parse_halfmove_clock(clock: &str) -> Result<u8, errors::FenError> {
        let clock = clock.parse().map_err(|_| errors::FenError::InvalidHalfmoveClock)?;

        // Game is an automatic draw when half clock == 100
        if clock <= 100 {
            Ok(clock)
        } else {
            Err(errors::FenError::InvalidHalfmoveClock)
        }
    }

    fn fen_parse_parse_fullmove_clock(clock: &str) -> Result<u16, errors::FenError> {
        let clock = clock.parse().map_err(|_| errors::FenError::InvalidFullmoveClock)?;

        if clock != 0 {
            Ok(clock)
        } else {
            Err(errors::FenError::InvalidFullmoveClock)
        }
    }

    /// Returns the `Bitboard` defining the location of all occupied squares
    pub fn occupied(&self) -> Bitboard {
        self.white() | self.black()
    }

    /// Returns the `Bitboard` defining the location of all pieces of the given color
    pub fn get_color_bitboard(&self, color: Color) -> Bitboard {
        self.pieces[color]
            .iter()
            .copied()
            .fold(Bitboard::EMPTY, |a, b| a | b)
    }

    /// Returns the `Bitboard` defining the location of all white pieces
    pub fn white(&self) -> Bitboard {
        self.get_color_bitboard(Color::White)
    }

    /// Returns the `Bitboard` defining the location of all black pieces
    pub fn black(&self) -> Bitboard {
        self.get_color_bitboard(Color::Black)
    }

    /// Returns a `Bitboard` specifying the locations of `color`'s `piece` type.
    pub fn get_piece_bitboard(&self, color: Color, piece: Piece) -> Bitboard {
        self.pieces[color][piece]
    }

    /// Returns the `Piece` and its `Color` at the provided `Square`. Is `None` if
    /// no `Piece` is there.
    pub fn at_square(&self, square: Square) -> Option<(Color, Piece)> {
        self.square_map[square]
    }

    pub fn make_move(&mut self, mv: Move) -> Result<(), errors::IllegalMove> {
        // Check legality of the move i.e. using lookup tables, is the piece there, etc
        // Manages all entries in the position struct
        let (from, to, promo) = mv.unpack();
        let (mv_color, mv_piece) = self.square_map[from].ok_or(errors::IllegalMove::MissingPiece)?;

        // Check if to square valid for piece type and board configuration
        let bb_to = Bitboard::from(to);

        // If taking a piece, check if there is friendly fire

        // Check pins i.e. is king undercheck if move is made



        todo!()
    }

    /// Returns `True` if the king with provided `color` is under check
    pub fn is_checked(&self, color: Color) -> bool {
        // Form attack map of opponent
        let mut opp_attack_map = Bitboard::EMPTY;
        let board_cfg = self.occupied();

        for (sq_info, sq) in self.square_map.iter().copied().zip(Square::iter()) {
            let Some((color, piece)) = sq_info else { continue };

            opp_attack_map |= lookups::get_attack_mask(
                sq,
                piece,
                color,
                board_cfg,
                true        // Only care about if taking scenario when in check
            );
        }

        // Is the king within the opponent attack mask?
        opp_attack_map & self.get_piece_bitboard(color, Piece::King) != Bitboard::EMPTY
    }

    #[deprecated]
    pub fn set_square(&mut self, color: Color, square: Square, piece: Piece) {
        self.pieces[color][piece].set(square);
    }

    #[deprecated]
    pub fn clear_square(&mut self, square: Square) {
        // Not very efficient but works for now.
        for color in self.pieces.iter_mut() {
            for piece in color.iter_mut() {
                piece.clear(square);
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{
        position::{self, Color, Position}, test_support
    };

    #[test]
    #[ignore]
    fn show_new_board_state() {
        println!();

        let position = position::Position::starting();

        for piece in position.pieces[Color::White] {
            println!("{:?}", piece);
            test_support::bitboard_pprint(piece);
        }
    }

    #[test]
    #[ignore]
    fn show_from_fen() {
        println!();
        let fen = "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq e3 1 2";

        let position = Position::from_fen(fen).expect("Invalid Fen board");

        println!("Side to move: {:?}", position.side_to_move);
        println!("Castling Rights: {:?}", position.castling_rights);
        println!("En Passant: {:?}", position.en_passant);
        println!("Halfmove Clock: {}", position.halfmove_clock);
        println!("Fullmove Clock: {}", position.n_fullmoves);

        test_support::bitboard_pprint(position.occupied());
    }
}
