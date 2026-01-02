use crate::errors::IllegalMove;
use crate::position::Position;
use crate::primitives::{Move, Color};
use crate::errors;

pub struct UndoRecord {
    mv: Move,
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
    history: Vec<UndoRecord>,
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
    }
}
