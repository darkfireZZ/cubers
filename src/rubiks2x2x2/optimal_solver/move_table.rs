use {
    crate::{
        groups::{Orientation, Permutation},
        rubiks2x2x2::{
            self, Rubiks2x2x2,
            optimal_solver::{NUM_MOVES, NUM_ORIENTATIONS, NUM_PERMUTATIONS},
        },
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
            rubiks2x2x2::moves::U1,
            rubiks2x2x2::moves::U2,
            rubiks2x2x2::moves::U3,
            rubiks2x2x2::moves::R1,
            rubiks2x2x2::moves::R2,
            rubiks2x2x2::moves::R3,
            rubiks2x2x2::moves::F1,
            rubiks2x2x2::moves::F2,
            rubiks2x2x2::moves::F3,
        ];

        let mut cube = Rubiks2x2x2::IDENTITY;

        let mut orientation_table = vec![0; NUM_ORIENTATIONS * NUM_MOVES];
        for orientation in 0..NUM_ORIENTATIONS {
            for move_idx in 0..NUM_MOVES {
                cube.orientation = orientation_from_index(orientation);
                cube *= moves[move_idx];
                orientation_table[orientation * NUM_MOVES + move_idx] =
                    orientation_to_index(&cube) as u16;
            }
        }

        let mut permutation_table = vec![0; NUM_PERMUTATIONS * NUM_MOVES];
        for permutation in 0..NUM_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                cube.permutation = permutation_from_index(permutation);
                cube *= moves[move_idx];
                permutation_table[permutation * NUM_MOVES + move_idx] =
                    permutation_to_index(&cube) as u16;
            }
        }

        Self {
            orientation_table: Arc::from(orientation_table),
            permutation_table: Arc::from(permutation_table),
        }
    }

    pub fn apply_move_orientation(&self, orientation: usize, mov: usize) -> usize {
        debug_assert!(orientation < NUM_ORIENTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.orientation_table[orientation * NUM_MOVES + mov] as usize
    }

    pub fn apply_move_permutation(&self, permutation: usize, mov: usize) -> usize {
        debug_assert!(permutation < NUM_PERMUTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.permutation_table[permutation * NUM_MOVES + mov] as usize
    }
}

// TODO: These functions should not live in this module

pub fn orientation_to_index(cube: &Rubiks2x2x2) -> usize {
    debug_assert!(cube.is_fixed());
    let mut array = [0; 7];
    array.copy_from_slice(&cube.orientation.as_array()[0..7]);
    Orientation::<7, 3>::from_array_unchecked(array).to_index()
}

pub fn permutation_to_index(cube: &Rubiks2x2x2) -> usize {
    debug_assert!(cube.is_fixed());
    let mut array = [0; 7];
    array.copy_from_slice(&cube.permutation.as_array()[0..7]);
    Permutation::from_array_unchecked(array).to_index()
}

pub fn orientation_from_index(orientation: usize) -> Orientation<8, 3> {
    let orientation = Orientation::<7, 3>::from_index(orientation);
    let mut array = [0; 8];
    array[0..7].copy_from_slice(orientation.as_array());
    Orientation::from_array_unchecked(array)
}

pub fn permutation_from_index(permutation: usize) -> Permutation<8> {
    let permutation = Permutation::<7>::from_index(permutation);
    let mut array = [0; 8];
    array[0..7].copy_from_slice(permutation.as_array());
    array[7] = rubiks2x2x2::DLB;
    Permutation::from_array_unchecked(array)
}
