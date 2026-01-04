use crate::errors::IllegalMove;
use crate::position::Position;
use crate::primitives::{Move, Color, Piece, Square, CastlingRights};


/// Stores information needed to undo a move
pub struct UndoMove {
    mv: Move,                                   // The move that was made
    captured_piece: Option<(Piece, Square)>,    // Color inferred from side_to_move in [`Position`]
    castling_rights: CastlingRights,            // Castling rights before the move
}

/// An `Outcome` of a game of Chess
pub enum Outcome {
    Checkmate { winner: Color},
    Draw(DrawReason)
}

/// A reason why a game is drawn
pub enum DrawReason {
    Stalemate,
    FiftyMoveRule,
    ThreefoldRepetition,
    InsufficientMaterial
}

/// A `Game`
pub struct Game {
    position: Position,
    history: Vec<UndoMove>,
}

impl Game {
    /// Creates a new `Game` with a starting position and empty history
    pub fn new() -> Self {
        Game {
            position: Position::starting(),
            history: Vec::new(),
        }
    }

    pub fn position(&self) -> &Position {
        &self.position
    }

    pub fn make_move(&mut self, mv: Move) -> Result<Option<Outcome>, IllegalMove> {
        todo!() 
        // Doesn't check legality of move, just handles Undo
    }
}
