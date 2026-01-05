pub mod engine;
pub mod position;
pub mod primitives;
pub mod movegen;
pub mod errors;
pub mod game;

mod lookups;

#[cfg(any(test, debug_assertions))]
mod test_support;

pub use game::Game;
pub use position::Position;


pub fn init() {
    lookups::init_attack_maps();
}