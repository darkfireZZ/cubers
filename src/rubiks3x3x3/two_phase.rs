//! Two-phase solver
//!
//! This module contains an implementation of Herbert Kociemba's two-phase solver.
//! See [`TwoPhaseSolver`] for more details.

use crate::{
    rubiks3x3x3::{self, Rubiks3x3x3},
    rubiksNxNxN::{Move, moves},
};

mod move_table;
pub use move_table::MoveTable;
mod phase_1_pattern_database;
pub use phase_1_pattern_database::Phase1PatternDatabase;
mod phase_2_pattern_database;
pub use phase_2_pattern_database::Phase2PatternDatabase;
mod two_phase_solver;
pub use two_phase_solver::TwoPhaseSolver;

// ======= SOLVER PARAMETERS ======= //
//
// The following constants influence the performance of the solver.
// Their values were chosen by performance measurement experiments.
// It is difficult to choose the "best" parameters, since changes in parameters involve tradeoffs.
//
// Feel free to experiment around with these values :)

/// We limit phase 2 searches to a certain length as a performance optimization.
///
/// This has the advantage of
///  - speeding up the phase 2 search
///  - speeding up the phase 2 pattern database initialization
const LIMIT_PHASE_2_LENGTH: usize = 13;

/// Disables the search of rotated/inverse configurations for high maximum solution lengths.
///
/// The solver searches the inverse configuration and rotated configurations to find shorter
/// solutions.
/// This generally speeds up the search a lot.
/// Except if the maximum solution length of the solver is set to a high value, in which case the
/// overhead outweighs the benefits.
///
/// For this reason, we don't want to search rotated or inverse configurations if the maximum
/// solution length is above a certain threshold.
/// [`MAX_SYM_SOLVE_SOLUTION_LENGTH`] is that threshold.
const MAX_SYM_SOLVE_SOLUTION_LENGTH: usize = 22;

// ======= CONSTANTS ======= //

const MAX_PHASE_1_LENGTH: usize = 12;
#[cfg(test)]
const MAX_PHASE_2_LENGTH: usize = 18;

const NUM_MOVES_PHASE_1: usize = 18;
const NUM_MOVES_PHASE_2: usize = 10;

const NUM_CORNER_PERMUTATIONS: usize = 40320;
const NUM_CORNER_ORIENTATIONS: usize = 2187;
const NUM_EDGE_ORIENTATIONS: usize = 2048;

const MOVES: [Move; NUM_MOVES_PHASE_1] = [
    moves::U1,
    moves::U2,
    moves::U3,
    moves::R1,
    moves::R2,
    moves::R3,
    moves::F1,
    moves::F2,
    moves::F3,
    moves::D1,
    moves::D2,
    moves::D3,
    moves::L1,
    moves::L2,
    moves::L3,
    moves::B1,
    moves::B2,
    moves::B3,
];

const MOVES_PHASE_1: [Rubiks3x3x3; NUM_MOVES_PHASE_1] = [
    rubiks3x3x3::moves::U1,
    rubiks3x3x3::moves::U2,
    rubiks3x3x3::moves::U3,
    rubiks3x3x3::moves::R1,
    rubiks3x3x3::moves::R2,
    rubiks3x3x3::moves::R3,
    rubiks3x3x3::moves::F1,
    rubiks3x3x3::moves::F2,
    rubiks3x3x3::moves::F3,
    rubiks3x3x3::moves::D1,
    rubiks3x3x3::moves::D2,
    rubiks3x3x3::moves::D3,
    rubiks3x3x3::moves::L1,
    rubiks3x3x3::moves::L2,
    rubiks3x3x3::moves::L3,
    rubiks3x3x3::moves::B1,
    rubiks3x3x3::moves::B2,
    rubiks3x3x3::moves::B3,
];

const MOVES_PHASE_2: [Rubiks3x3x3; NUM_MOVES_PHASE_2] = [
    rubiks3x3x3::moves::U1,
    rubiks3x3x3::moves::U2,
    rubiks3x3x3::moves::U3,
    rubiks3x3x3::moves::R2,
    rubiks3x3x3::moves::F2,
    rubiks3x3x3::moves::D1,
    rubiks3x3x3::moves::D2,
    rubiks3x3x3::moves::D3,
    rubiks3x3x3::moves::L2,
    rubiks3x3x3::moves::B2,
];

// ======= FUNCTIONS ======= //

fn phase_2_move_to_phase_1_move_index(phase_2_mov: usize) -> usize {
    match phase_2_mov {
        0 => 0,  // U
        1 => 1,  // U2
        2 => 2,  // U'
        3 => 4,  // R2
        4 => 7,  // F2
        5 => 9,  // D
        6 => 10, // D2
        7 => 11, // D'
        8 => 13, // L2
        9 => 16, // B2
        _ => panic!("phase 2 move index out of range"),
    }
}
