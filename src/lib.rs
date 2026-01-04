pub mod engine;
pub mod position;
pub mod primitives;
pub mod movegen;
pub mod errors;
pub mod game;

mod lookups;

#[cfg(test)]
mod test_support;


pub fn init() {
    lookups::init_attack_maps();
}