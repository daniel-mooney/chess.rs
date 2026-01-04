//! Error types for a game of Chess

/// An that can be raised after trying to make a [`Move`]
#[derive(Debug)]
pub enum IllegalMove{
    InCheck,                    // Friendly king is in check if the move was to be made
    Pinned,                     // The piece trying to be moved is pinned
    GameOver,                   // The game is over. No more moves allowed
    InvalidCapture,             // An invalid capture. Typically when trying to capture a friendly piece
    InvalidMotion,              // An invalid piece motion e.g. trying to move a piece to a square it cannot reach
    InvalidPromotion,           // Trying to promote a piece that cannot be promoted, or a pawn not on the final rank
    MissingPiece,               // Trying to move a piece that does not exist
    InvalidCastling,            // Trying to castle when not able to e.g. through check, without rights, blocked
}

/// A Fen parsing error. See Forsyth-Edwards Notation
// TODO: Use lifetimes to pass back useful references to input error.
#[derive(Debug)]
pub enum FenError {
    InvalidPieceData,           // Usually due to piece data formatting being incorrect
    NotEnoughSquares,           // Not enough squares defined in a row
    TooManySquares,             // Too many squares defined in a row
    InvalidActivePlayer,
    InvalidPieceChar,
    InvalidCastlingRights,
    InvalidEnPassant,
    InvalidHalfmoveClock,
    InvalidFullmoveClock,
    InvalidFormat,
}

#[derive(Debug)]
pub enum BitCodingError {
    ValueOutOfRange
}