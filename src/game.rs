use crate::errors::IllegalMove;
use crate::position::{Position, UndoMove};
use crate::primitives::{Color, Move};

/// An `Outcome` of a game of Chess
pub enum Outcome {
    Checkmate { winner: Color },
    Draw(DrawReason),
}

/// A reason why a game is drawn
pub enum DrawReason {
    Stalemate,
    FiftyMoveRule,
    ThreefoldRepetition,
    InsufficientMaterial,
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
        // Doesn't check legality of move, just handles Undo
        let undo = self.position.apply_move(mv)?;
        self.history.push(undo);
        Ok(None) // TODO: Check for game outcome
    }

    pub fn undo_move(&mut self) -> Option<()> {
        let undo = self.history.pop()?;
        self.position.unapply_move(undo);
        Some(())
    }

    /// Returns true if the provided `color` is checkmated
    fn is_checkmate(&self, color: Color) -> bool {
        todo!()
    }

    fn is_draw(&self) -> Option<DrawReason> {
        todo!()
    }
}
