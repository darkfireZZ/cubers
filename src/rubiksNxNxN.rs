//! Functionality that applies to general N×N×N cubes.

mod alg;
pub use alg::Alg;

mod moves;
pub use moves::{Move, ParseMoveError};
