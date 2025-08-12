//! Two-phase solver
//!
//! This module contains an implementation of Herbert Kociemba's two-phase solver.
//! See [`Solver`] for more information

use crate::{
    alg::Move,
    rubiks3x3x3::{self, Rubiks3x3x3},
};

// TODO: Rename slice to e_edge_permutation

mod move_table;
pub use move_table::MoveTable;
mod phase_1_pattern_database;
pub use phase_1_pattern_database::Phase1PatternDatabase;
mod phase_2_pattern_database;
pub use phase_2_pattern_database::Phase2PatternDatabase;
mod solver;
pub use solver::Solver;

const MAX_PHASE_1_LENGTH: usize = 12;
#[cfg(test)]
const MAX_PHASE_2_LENGTH: usize = 18;
/// We limit phase 2 searches to a certain length as a performance optimization.
///
/// The value of this constant was determined by benchmarking and choosing a length with sensible
/// performance tradeoffs.
const LIMIT_PHASE_2_LENGTH: usize = 13;
const MAX_SOLUTION_LENGTH: usize = MAX_PHASE_1_LENGTH + LIMIT_PHASE_2_LENGTH;

const NUM_MOVES_PHASE_2: usize = 10;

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

// TODO: This constant should probably be defined somewhere else
const MOVES: [Move; rubiks3x3x3::NUM_MOVES] = [
    Move::U1,
    Move::U2,
    Move::U3,
    Move::R1,
    Move::R2,
    Move::R3,
    Move::F1,
    Move::F2,
    Move::F3,
    Move::D1,
    Move::D2,
    Move::D3,
    Move::L1,
    Move::L2,
    Move::L3,
    Move::B1,
    Move::B2,
    Move::B3,
];

const MOVES_PHASE_2: [Rubiks3x3x3; NUM_MOVES_PHASE_2] = [
    Rubiks3x3x3::U1,
    Rubiks3x3x3::U2,
    Rubiks3x3x3::U3,
    Rubiks3x3x3::R2,
    Rubiks3x3x3::F2,
    Rubiks3x3x3::D1,
    Rubiks3x3x3::D2,
    Rubiks3x3x3::D3,
    Rubiks3x3x3::L2,
    Rubiks3x3x3::B2,
];
