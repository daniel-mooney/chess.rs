use std::str::FromStr;

use crate::lookups::{get_attack_mask, get_between_mask};
use crate::primitives::{
    Bitboard, CastlingDirection, CastlingRights, Color, Move, Piece, PromotionPiece, Square,
};
use crate::{errors, lookups};
use strum::{EnumCount, IntoEnumIterator};

#[derive(Clone, Copy)]
pub struct Position {
    pieces: [[Bitboard; Piece::COUNT]; Color::COUNT], // [color][piece]
    side_to_move: Color,
    castling_rights: CastlingRights,
    en_passant: Option<Square>,
    halfmove_clock: u8, // Draw if this reaches 100
    n_fullmoves: u16,
    square_map: [Option<(Color, Piece)>; Square::COUNT], // Helper mapping for getting piece type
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
            square_map: [None; Square::COUNT],
        }
    }

    pub fn side_to_move(&self) -> Color {
        self.side_to_move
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
        position.side_to_move =
            Self::fen_parse_active_color(active_color).expect("Invalid active color string");
        position.en_passant =
            Self::fen_parse_en_passant(en_passant).expect("Invalid En Passant string");
        position.castling_rights = Self::fen_parse_castling_rights(castling_rights)
            .expect("Invalid castling rights string");
        position.halfmove_clock =
            Self::fen_parse_halfmove_clock(halfmove_clock).expect("Invalid halfmove clock string");
        position.n_fullmoves = Self::fen_parse_parse_fullmove_clock(fullmove_clock)
            .expect("Invalid fullmove clock string");

        Ok(position)
    }

    fn fen_parse_board_data(board_data: &str, pos: &mut Position) -> Result<(), errors::FenError> {
        let mut rank_counter = 0;

        for (i, rank) in board_data.split('/').enumerate() {
            // Underflows if two many ranks i.e. more than 8.
            let r_idx = 7usize
                .checked_sub(i)
                .ok_or(errors::FenError::TooManySquares)?;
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
            _ => return Err(errors::FenError::InvalidActivePlayer),
        };

        Ok(color)
    }

    fn fen_parse_castling_rights(rights_str: &str) -> Result<CastlingRights, errors::FenError> {
        let mut rights = CastlingRights::blank();
        let mut it = rights_str.chars();

        for (i, ch) in it.by_ref().take(4).enumerate() {
            match ch {
                'K' => rights.set(Color::White, CastlingDirection::KingSide),
                'Q' => rights.set(Color::White, CastlingDirection::QueenSide),
                'k' => rights.set(Color::Black, CastlingDirection::KingSide),
                'q' => rights.set(Color::Black, CastlingDirection::QueenSide),
                '-' if i == 0 => break, // No castling rights
                _ => return Err(errors::FenError::InvalidCastlingRights),
            };
        }

        if it.next().is_some() {
            return Err(errors::FenError::InvalidCastlingRights);
        }

        Ok(rights)
    }

    fn fen_parse_en_passant(ch: &str) -> Result<Option<Square>, errors::FenError> {
        let ep_square = match ch.to_ascii_uppercase().as_str() {
            "-" => None,
            x => Some(Square::from_str(x).map_err(|_| errors::FenError::InvalidEnPassant)?),
        };

        Ok(ep_square)
    }

    fn fen_parse_halfmove_clock(clock: &str) -> Result<u8, errors::FenError> {
        let clock = clock
            .parse()
            .map_err(|_| errors::FenError::InvalidHalfmoveClock)?;

        // Game is an automatic draw when half clock == 100
        if clock <= 100 {
            Ok(clock)
        } else {
            Err(errors::FenError::InvalidHalfmoveClock)
        }
    }

    fn fen_parse_parse_fullmove_clock(clock: &str) -> Result<u16, errors::FenError> {
        let clock = clock
            .parse()
            .map_err(|_| errors::FenError::InvalidFullmoveClock)?;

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

    /// Applies a move to the position after validating its legality.
    pub fn apply_move(&mut self, mv: Move) -> Result<UndoMove, errors::IllegalMove> {
        let move_info = self.validate_move(mv)?;
        let mv_undo = self.apply_move_unchecked(move_info);

        if self.is_checked(move_info.mover_color) {
            self.unapply_move(mv_undo); // Revert state
            return Err(errors::IllegalMove::Pinned);
        }

        Ok(mv_undo)
    }

    /// Applies a validated move to the position without legality checks.
    ///
    /// # Safety
    /// The provided `MoveInfo` must be validated using `validate_move` before calling this
    /// function to ensure the move is legal.
    fn apply_move_unchecked(&mut self, move_info: MoveInfo) -> UndoMove {
        let from = move_info.from;
        let to = move_info.to;
        let mv_color = move_info.mover_color;

        let undo_move = UndoMove {
            from: move_info.from,
            to: move_info.to,
            mover_color: move_info.mover_color,
            mover_piece: move_info.mover_piece,
            captured_piece: move_info.captured.map(|(c, p)| {
                let sq = if move_info.en_passant {
                    Self::get_en_passant_capture_square(from, to)
                } else {
                    to
                };
                (c, p, sq)
            }),
            promotion: move_info.promotion,
            castling: move_info.castling,
            castling_rights: self.castling_rights, // Castling rights before the move
            en_passant: self.en_passant,
        };

        // Move piece(s)
        if let Some(castling_dir) = move_info.castling {
            match castling_dir {
                CastlingDirection::KingSide if mv_color == Color::White => {
                    self.move_piece(from, to).ok(); // Move king
                    self.move_piece(Square::H1, Square::F1).ok(); // move rook
                }
                CastlingDirection::QueenSide if mv_color == Color::White => {
                    self.move_piece(from, to).ok(); // Move king
                    self.move_piece(Square::A1, Square::D1).ok(); // move rook
                }
                CastlingDirection::KingSide if mv_color == Color::Black => {
                    self.move_piece(from, to).ok(); // Move king
                    self.move_piece(Square::H8, Square::F8).ok(); // move rook
                }
                CastlingDirection::QueenSide if mv_color == Color::Black => {
                    self.move_piece(from, to).ok(); // Move king
                    self.move_piece(Square::A8, Square::D8).ok(); // move rook
                }
                _ => unreachable!(),
            }
        } else {
            self.move_piece(from, to).ok();

            // Track en passant
            if move_info.mover_piece == Piece::Pawn && to.rank().abs_diff(from.rank()) == 2 {
                self.en_passant = Some(Self::get_en_passant_square(from, to));
            } else {
                self.en_passant = None;
            }

            // Handle castling permissions
            if move_info.mover_piece == Piece::King {
                self.castling_rights.clear_color(move_info.mover_color);
            } else if move_info.mover_piece == Piece::Rook {
                match move_info.from {
                    Square::A1 | Square::A8 => self
                        .castling_rights
                        .clear(move_info.mover_color, CastlingDirection::QueenSide),
                    Square::H1 | Square::H8 => self
                        .castling_rights
                        .clear(move_info.mover_color, CastlingDirection::KingSide),
                    _ => {}
                }
            }
        }

        // Replace promoted pawn with promoted piece
        if let Some(promo) = move_info.promotion {
            self.remove_piece_at(to);
            self.place_piece_at(to, mv_color, Piece::from(promo));
        }

        // Remove en passant captured pawn
        if move_info.en_passant {
            let capture_square = Self::get_en_passant_capture_square(from, to);
            self.remove_piece_at(capture_square);
        }

        self.side_to_move = self.side_to_move.opposite();

        // Update halfmove and fullmove clocks
        if move_info.mover_piece == Piece::Pawn || move_info.captured.is_some() {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock = self.halfmove_clock.saturating_add(1);
        }

        // Next side to move
        if self.side_to_move == Color::White {
            self.n_fullmoves = self.n_fullmoves.saturating_add(1);
        }

        undo_move
    }

    /// Validates the legality of a move.
    ///
    /// # Implementation
    /// This function does not check for pins. Pins must be checked separately.
    fn validate_move(&self, mv: Move) -> Result<MoveInfo, errors::IllegalMove> {
        // Is castling?, En passant for takes as well
        let (from, to, promo) = mv.unpack();
        let (mover_color, mover_piece) =
            self.square_map[from].ok_or(errors::IllegalMove::MissingPiece)?;

        let to_occupancy = self.square_map[to];

        // Impossible for `to` square and en_passant square to be equal. Only pawns can take en passant
        let is_enpassant = self.en_passant.is_some_and(|x| x == to) && mover_piece == Piece::Pawn;
        let is_capture = to_occupancy.is_some() || is_enpassant;

        // If capturing, check if not trying to capture a friendly piece
        if to_occupancy.is_some_and(|(c, _)| c == mover_color) {
            return Err(errors::IllegalMove::InvalidCapture);
        }

        // Check if trying to castle
        let castling_dir = if mover_piece == Piece::King {
            match mover_color {
                Color::White if to == Square::C1 => Some(CastlingDirection::QueenSide),
                Color::White if to == Square::G1 => Some(CastlingDirection::KingSide),
                Color::Black if to == Square::C8 => Some(CastlingDirection::QueenSide),
                Color::Black if to == Square::G8 => Some(CastlingDirection::KingSide),
                _ => None,
            }
        } else {
            None
        };

        // Check for valid castling, if not castling, check regular motion
        if let Some(castling_dir) = castling_dir {
            // Check castling permissions. Assume permissions are lost when a king or rook moves
            if !self.castling_rights.has(mover_color, castling_dir) {
                return Err(errors::IllegalMove::InvalidCastling);
            }

            // Check if clear path between rook and king. If the rook moved, caught in the castling rights check
            let rook_square = match castling_dir {
                CastlingDirection::KingSide if mover_color == Color::White => Square::H1,
                CastlingDirection::QueenSide if mover_color == Color::White => Square::A1,
                CastlingDirection::KingSide if mover_color == Color::Black => Square::H8,
                CastlingDirection::QueenSide if mover_color == Color::Black => Square::A8,
                _ => unreachable!(),
            };

            // Mask includes the first blocking piece e.g. the king's square when there is a clear path
            let rook_path = get_attack_mask(
                rook_square,
                Piece::Rook,
                mover_color,
                self.occupied(),
                false,
            );

            let king_bb = self.get_piece_bitboard(mover_color, Piece::King);
            let clear_castle_path = !(rook_path & king_bb).is_empty();

            // Check if blocked by check
            let king_rank = match mover_color {
                Color::White => Bitboard::RANK_1,
                Color::Black => Bitboard::RANK_8,
            };

            // Covers King being in check. Rook path does not include the rook's position
            let opp_attack_mask = self.opponent_attack_map(mover_color);
            let blocked_by_check = !(king_rank & rook_path & opp_attack_mask).is_empty();

            if !clear_castle_path || blocked_by_check {
                return Err(errors::IllegalMove::InvalidCastling);
            }
            // --- Valid castling
        } else {
            // Check if `to` square defines a valid move for the piece type and board
            let attack_mask =
                get_attack_mask(from, mover_piece, mover_color, self.occupied(), is_capture);

            if !attack_mask.is_set(to) {
                return Err(errors::IllegalMove::InvalidMotion);
            }
        }

        // Pawns must promote on the final rank. Only pawns can promote
        let is_pawn_promo_sq = mover_piece == Piece::Pawn && matches!(to.rank(), 0 | 7);
        if promo.is_some() != is_pawn_promo_sq {
            return Err(errors::IllegalMove::InvalidPromotion);
        }

        // Get the captured piece
        let captured = if is_enpassant {
            let capture_square = Self::get_en_passant_capture_square(from, to);
            self.square_map[capture_square]
        } else {
            to_occupancy
        };

        let move_info = MoveInfo {
            from: from,
            to: to,
            mover_color: mover_color,
            mover_piece: mover_piece,
            captured: captured,
            promotion: promo,
            castling: castling_dir,
            en_passant: is_enpassant,
        };

        Ok(move_info)
    }

    fn get_en_passant_square(from: Square, to: Square) -> Square {
        let rank = if from.rank() < to.rank() {
            to.rank() - 1
        } else {
            to.rank() + 1
        };

        unsafe { Square::from_file_and_rank_unchecked(to.file(), rank) }
    }

    /// Returns the square of the pawn captured by en passant. `from` and `to`
    /// defines the motion of the capturing piece.
    fn get_en_passant_capture_square(from: Square, to: Square) -> Square {
        unsafe { Square::from_file_and_rank_unchecked(to.file(), from.rank()) }
    }

    pub fn unapply_move(&mut self, undo: UndoMove) {
        // Some conditations are mutual exclusive e.g. castling and promotion. Could refactor??

        // TODO: Need to verify that the undo is valid i.e. linked to the current move

        // Undo promotion
        if let Some(_) = undo.promotion {
            self.remove_piece_at(undo.to);
            // Piece::Pawn would be valid instead of mover_piece, but keep things general
            self.place_piece_at(undo.to, undo.mover_color, undo.mover_piece);
        }

        // Undo motion
        if let Some(castling_dir) = undo.castling {
            match castling_dir {
                CastlingDirection::KingSide if undo.mover_color == Color::White => {
                    self.move_piece(undo.to, undo.from).ok(); // Move king
                    self.move_piece(Square::F1, Square::H1).ok(); // move rook
                }
                CastlingDirection::QueenSide if undo.mover_color == Color::White => {
                    self.move_piece(undo.to, undo.from).ok(); // Move king
                    self.move_piece(Square::D1, Square::A1).ok(); // move rook
                }
                CastlingDirection::KingSide if undo.mover_color == Color::Black => {
                    self.move_piece(undo.to, undo.from).ok(); // Move king
                    self.move_piece(Square::F8, Square::H8).ok(); // move rook
                }
                CastlingDirection::QueenSide if undo.mover_color == Color::Black => {
                    self.move_piece(undo.to, undo.from).ok(); // Move king
                    self.move_piece(Square::D8, Square::A8).ok(); // move rook
                }
                _ => unreachable!(),
            }
        } else {
            self.move_piece(undo.to, undo.from).ok();
        }

        // Undo capture
        if let Some((cap_color, cap_piece, cap_square)) = undo.captured_piece {
            self.place_piece_at(cap_square, cap_color, cap_piece);
        }

        self.side_to_move = undo.mover_color;

        self.halfmove_clock = self.halfmove_clock.saturating_sub(1); // Approximation, saturates at zero
        if undo.mover_color == Color::Black {
            self.n_fullmoves = self.n_fullmoves.saturating_sub(1);
        }

        self.castling_rights = undo.castling_rights;
        self.en_passant = undo.en_passant;
    }

    /// Returns `true` if the king with `color` is under check.
    pub fn is_checked(&self, color: Color) -> bool {
        self.opponent_attack_map(color) & self.get_piece_bitboard(color, Piece::King)
            != Bitboard::EMPTY
    } 

    /// Returns `true` if the king with `color` is in checkmate
    pub fn is_checkmate(&self, color: Color) -> bool {
        // 1. Check if the king has any valid moves, if not, look at blocking/taking. Taking one
        //    of the attacking pieces shuld be in the set of valid moves, if possible.
        // 2. If two pieces attacking, only option is to move the king
        // 3. If only one attack piece and no valid moves, must block/take with another piece.
        if !self.is_checked(color) {
            // println!("[is_checkmate == false]: not in check");
            return false;
        }

        let king_sq = self.pieces[color][Piece::King].as_square().unwrap();
        let king_moves = get_attack_mask(
            king_sq, 
            Piece::King, 
            color, 
            self.occupied(), 
            false,               // Taking is irrelevant for king movement
        );
        
        let king_can_move = !(king_moves
            & !self.opponent_attack_map(color) 
            & !self.get_color_bitboard(color))
            .is_empty();

        if king_can_move {
            // println!("[is_checkmate == false]: king can move");
            return false;
        }

        let checkers = self.get_checkers(color);

        // Only option is to move if more than one checker. Last if covers movement
        if checkers.len() > 1 {
            // println!("[is_checkmate == true]: more than one checker");
            return true;    
        }

        // TODO: if only one checker and no valid king moves
        // must block or take with another piece.
        !self.can_block_check(color, checkers[0].1)        // can assume checkers.len() == 1
    }

    /// Returns `true` if the check given by the attacker on `attack_sq`
    /// can be blocked by a friendly piece. This includes taking the
    /// attacking piece.
    fn can_block_check(&self, king_color: Color, attacker_sq: Square) -> bool {
        let (att_color, _) = self.square_map[attacker_sq].expect("Attacker square must contain a piece"); 
        debug_assert!(att_color != king_color, "Can only check an opposing color's king");

        // TOOO:
        // 1. Only check the between squares i.e. between attacker and king
        // 2. The Knight's check cannot be blocked, only taken
        // 3. The friendly piece blocking the check cannot be pinned itself

        let king_sq = self.pieces[king_color][Piece::King].as_square().expect("Missing king");

        let checking_mask = get_between_mask(attacker_sq, king_sq);

        for sq in Square::iter() {
            let defending_piece = match self.square_map[sq] {
                Some((c, p)) if c == king_color => p,
                _ => continue
            };
            
            // is_taking == true for capturing using pawn (doesn't effect other pieces).
            // Blocking covered next.
            let defender_capture_mask = get_attack_mask(
                sq,
                defending_piece,
                king_color,
                self.occupied(), 
                true
            );

            let defense_mask = defender_capture_mask & self.pin_map(sq, king_color);

            // Can take
            if defense_mask.is_set(attacker_sq) {
                return true;
            }

          let defender_capture_mask = get_attack_mask(
                sq,
                defending_piece,
                king_color,
                self.occupied(), 
                false
            );

            let defense_mask = defender_capture_mask & self.pin_map(sq, king_color);

            // Can block
            if !(checking_mask & defense_mask).is_empty() {
                return true;
            }
        }

        false
    }

    /// Returns a `Bitboard` of `color`'s opponent's attack map
    fn opponent_attack_map(&self, color: Color) -> Bitboard {
        let mut opp_attack_map = Bitboard::EMPTY;
        let board_cfg = self.occupied();

        for (sq_info, sq) in self.square_map.iter().copied().zip(Square::iter()) {
            let Some((opp_color, opp_piece)) = sq_info else {
                continue;
            };

            if opp_color == color.opposite() {
                opp_attack_map |= lookups::get_attack_mask(
                    sq, opp_piece, opp_color, board_cfg, true, // Only care about if taking scenario when in check
                );
            }
        }

        opp_attack_map
    }

    /// Returns an vector of opponent pieces which are checking the
    /// `color` king.
    fn get_checkers(&self, king_color: Color) -> Vec<(Piece, Square)> {
        // TODO: this could be more efficient
        let mut checkers: Vec<(Piece, Square)> = Vec::new();
        let king_bb = self.pieces[king_color][Piece::King];

        for sq in Square::iter() {
            let (color, piece) = match self.square_map[sq] {
                Some((color, piece)) if color != king_color => {
                    (color, piece)
                },
                _ => continue
            };

            let attack_map = get_attack_mask(
                sq,
                piece,
                color,
                self.occupied(),
                true
            );
            
            // King bb and attack map overlap
            let is_checking = !(attack_map & king_bb).is_empty();

            if is_checking {
                checkers.push((piece, sq));
            }
        }
        checkers
    }

    /// Returns the pin movement restriction Bitboard mask.
    /// This is not the same as a motion mask for a given piece
    fn pin_map(&self, sq: Square, color: Color) -> Bitboard {
        let mut position_rm = self.clone();
        position_rm.remove_piece_at(sq);

        let checkers = position_rm.get_checkers(color);

        if checkers.is_empty() {
            return Bitboard::FULL;
        } else if checkers.len() > 1 || matches!(checkers[0].0, Piece::Pawn | Piece::Knight) {
            return Bitboard::EMPTY;
        }         

        // Can only move along attack corridor.
        let king_sq = self.pieces[color][Piece::King].as_square().expect("Missing king");
        get_between_mask(checkers[0].1, king_sq)
    } 

    // The `remove_piece_at`, `place_piece_at` and `move_piece` functions are used to maintain
    // the invariant between pieces and square_map local to each other

    /// Removes a piece from a given `square`.
    /// Returns the removed piece and its color, or None if no piece was removed.
    fn remove_piece_at(&mut self, square: Square) -> Option<(Color, Piece)> {
        let to_remove = self.square_map[square];

        // Remove from bitboard if a piece was present
        if let Some((color, piece)) = to_remove {
            self.pieces[color][piece].clear(square);
        }

        self.square_map[square] = None;

        debug_assert!(
            self.consistent_piece_repr(),
            "Inconsistent square representaion"
        );

        to_remove
    }

    /// Places a piece at the provided `square`.
    ///
    /// # Implementation
    /// This method cannot overwrite another `Piece` i.e. `square` must already be empty
    fn place_piece_at(&mut self, square: Square, color: Color, piece: Piece) {
        debug_assert!(
            !self.square_map[square].is_some(),
            "Trying to place a piece at an occupied square"
        );

        self.square_map[square] = Some((color, piece));
        self.pieces[color][piece].set(square);

        debug_assert!(
            self.consistent_piece_repr(),
            "Inconsistent square representaion"
        );
    }

    /// Moves a piece from `from` to `to`.
    /// Returns the piece which exists at `to` before the move, or `None` if no piece existed there
    fn move_piece(
        &mut self,
        from: Square,
        to: Square,
    ) -> Result<Option<(Color, Piece)>, errors::IllegalMove> {
        let (mv_color, mv_piece) = self
            .remove_piece_at(from)
            .ok_or(errors::IllegalMove::MissingPiece)?;
        let removed = self.remove_piece_at(to);
        self.place_piece_at(to, mv_color, mv_piece);

        Ok(removed)
    }
    
    /// Convenience function for displaying a position in a text terminal
    pub fn as_string(&self) -> String {
        const RESET: &str = "\x1b[0m";
        const RANK: &str = "\x1b[35m"; // magenta
        const FILE: &str = "\x1b[36m"; // cyan

        let mut result = String::new();

        for rank in (0..8).rev() {
            // rank label
            result.push_str(RANK);
            result.push((b'1' + rank as u8) as char);
            result.push_str(RESET);
            result.push(' ');

            for file in 0..8 {
                let square = Square::try_from(rank * 8 + file).unwrap();
                match self.square_map[square] {
                    Some((Color::White, piece)) => result.push(match piece {
                        Piece::Pawn => 'P',
                        Piece::Knight => 'N',
                        Piece::Bishop => 'B',
                        Piece::Rook => 'R',
                        Piece::Queen => 'Q',
                        Piece::King => 'K',
                    }),
                    Some((Color::Black, piece)) => result.push(match piece {
                        Piece::Pawn => 'p',
                        Piece::Knight => 'n',
                        Piece::Bishop => 'b',
                        Piece::Rook => 'r',
                        Piece::Queen => 'q',
                        Piece::King => 'k',
                    }),
                    None => result.push('.'),
                }
                result.push(' ');
            }
            result.push('\n');
        }

        // file labels
        result.push_str("  ");
        for file in 0..8 {
            result.push_str(FILE);
            result.push((b'a' + file as u8) as char);
            result.push_str(RESET);
            result.push(' ');
        }
        result.push('\n');

        result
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

    /// Checks if square_map and the piece Bitboards are consistent
    #[cfg(debug_assertions)]
    fn consistent_piece_repr(&self) -> bool {
        for square in Square::iter() {
            let expected = self.square_map[square];

            for color in Color::iter() {
                for piece in Piece::iter() {
                    let actual = self.pieces[color][piece].is_set(square);
                    let should_be_set = expected == Some((color, piece));

                    if actual != should_be_set {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// Information about a move that is given directly and implied
#[derive(Clone, Copy, Debug)]
struct MoveInfo {
    from: Square,
    to: Square,
    mover_color: Color,
    mover_piece: Piece,
    captured: Option<(Color, Piece)>,
    promotion: Option<PromotionPiece>,
    castling: Option<CastlingDirection>,
    en_passant: bool,
    // is_double_pawn_push: bool,
}

/// Stores information needed to undo a move
#[derive(Clone, Copy, Debug)]
pub struct UndoMove {
    from: Square,
    to: Square,
    mover_color: Color,
    mover_piece: Piece,
    captured_piece: Option<(Color, Piece, Square)>, // Color inferred from side_to_move in [`Position`]
    promotion: Option<PromotionPiece>,
    castling: Option<CastlingDirection>,
    castling_rights: CastlingRights, // Castling rights before the move
    en_passant: Option<Square>,      // Last en passant square
}

#[cfg(test)]
mod test {
    use crate::{
        position::{self, Color, Position},
        test_support,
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
