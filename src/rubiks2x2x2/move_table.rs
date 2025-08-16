use {
    crate::{
        groups::{Orientation, Permutation},
        // TODO: Don't import constants
        rubiks2x2x2::{self, NUM_MOVES, NUM_ORIENTATIONS, NUM_PERMUTATIONS, Rubiks2x2x2},
    },
    std::sync::Arc,
};

/// Stores precomputed move transitions of a 2x2x2 Rubik's Cube.
///
/// By computing the results of each move on each state of the cube in advance, solvers can be sped
/// up immensely.
#[derive(Clone, Debug)]
pub struct MoveTable {
    orientation_table: Arc<[u16]>,
    permutation_table: Arc<[u16]>,
}

impl MoveTable {
    /// Create a new [`MoveTable`].
    #[allow(clippy::missing_panics_doc, reason = "never panics")]
    #[allow(clippy::new_without_default)]
    #[must_use]
    pub fn new() -> Self {
        let moves = [
            Rubiks2x2x2::U1,
            Rubiks2x2x2::U2,
            Rubiks2x2x2::U3,
            Rubiks2x2x2::R1,
            Rubiks2x2x2::R2,
            Rubiks2x2x2::R3,
            Rubiks2x2x2::F1,
            Rubiks2x2x2::F2,
            Rubiks2x2x2::F3,
        ];

        let mut cube = Rubiks2x2x2::IDENTITY;

        let mut orientation_table = vec![0; NUM_ORIENTATIONS * NUM_MOVES];
        for orientation in 0..NUM_ORIENTATIONS {
            for move_idx in 0..NUM_MOVES {
                cube.orientation = orientation_from_index(orientation as u16);
                cube *= moves[move_idx];
                orientation_table[orientation * NUM_MOVES + move_idx] = orientation_to_index(&cube);
            }
        }

        let mut permutation_table = vec![0; NUM_PERMUTATIONS * NUM_MOVES];
        for permutation in 0..NUM_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                cube.permutation = permutation_from_index(permutation as u16);
                cube *= moves[move_idx];
                permutation_table[permutation * NUM_MOVES + move_idx] = permutation_to_index(&cube);
            }
        }

        Self {
            orientation_table: Arc::from(orientation_table),
            permutation_table: Arc::from(permutation_table),
        }
    }

    pub fn apply_move_orientation(&self, orientation: u16, mov: usize) -> u16 {
        debug_assert!((orientation as usize) < NUM_ORIENTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.orientation_table[(orientation as usize) * NUM_MOVES + mov]
    }

    pub fn apply_move_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_PERMUTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.permutation_table[(permutation as usize) * NUM_MOVES + mov]
    }
}

// TODO: These functions should not live in this module

pub fn orientation_to_index(cube: &Rubiks2x2x2) -> u16 {
    debug_assert!(cube.is_fixed());
    let mut array = [0; 7];
    array.copy_from_slice(&cube.orientation.as_array()[0..7]);
    Orientation::<7, 3>::from_array_unchecked(array).to_index() as u16
}

pub fn permutation_to_index(cube: &Rubiks2x2x2) -> u16 {
    debug_assert!(cube.is_fixed());
    let mut array = [0; 7];
    array.copy_from_slice(&cube.permutation.as_array()[0..7]);
    Permutation::from_array_unchecked(array).to_index() as u16
}

pub fn orientation_from_index(orientation: u16) -> Orientation<8, 3> {
    let orientation = Orientation::<7, 3>::from_index(orientation as usize);
    let mut array = [0; 8];
    array[0..7].copy_from_slice(orientation.as_array());
    Orientation::from_array_unchecked(array)
}

pub fn permutation_from_index(permutation: u16) -> Permutation<8> {
    let permutation = Permutation::<7>::from_index(permutation as usize);
    let mut array = [0; 8];
    array[0..7].copy_from_slice(permutation.as_array());
    array[7] = rubiks2x2x2::DLB;
    Permutation::from_array_unchecked(array)
}
