use {
    crate::{
        groups::{Orientation, Permutation},
        indexable_state::IndexableState,
        rubiks2x2x2::{Fixed2x2x2, Indexed2x2x2, NUM_MOVES, NUM_ORIENTATIONS, NUM_PERMUTATIONS},
    },
    std::sync::Arc,
};

/// Stores precomputed move transitions of a 2x2x2 Rubik's Cube.
///
/// By computing the results of each move on each state of the cube in advance, solvers can be sped
/// up immensely.
///
/// Constructing a [`MoveTable`] is a fairly expensive operation.
/// If you have already computed a [`MoveTable`], you should clone that instead of using
/// [`MoveTable::new`] to create a move table.
/// Cloning will only copy the pointers and increase reference counters and is therefore
/// significantly cheaper.
#[derive(Clone, Debug)]
pub struct MoveTable {
    orientation_table: Arc<[u16]>,
    permutation_table: Arc<[u16]>,
}

impl MoveTable {
    /// Create a new [`MoveTable`].
    ///
    /// This is an expensive operation and you should prefer [`MoveTable::clone`] if you already
    /// have a [`MoveTable`] available.
    /// See the [struct-level documentation](MoveTable) for more information.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut cube = Fixed2x2x2::IDENTITY;
        let moves = [
            Fixed2x2x2::U1,
            Fixed2x2x2::U1 * Fixed2x2x2::U1,
            Fixed2x2x2::U1 * Fixed2x2x2::U1 * Fixed2x2x2::U1,
            Fixed2x2x2::R1,
            Fixed2x2x2::R1 * Fixed2x2x2::R1,
            Fixed2x2x2::R1 * Fixed2x2x2::R1 * Fixed2x2x2::R1,
            Fixed2x2x2::F1,
            Fixed2x2x2::F1 * Fixed2x2x2::F1,
            Fixed2x2x2::F1 * Fixed2x2x2::F1 * Fixed2x2x2::F1,
        ];

        let mut orientation_table = Arc::new_uninit_slice(NUM_PERMUTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut orientation_table).expect("no other references");
        for orientation in 0..NUM_ORIENTATIONS {
            for move_idx in 0..NUM_MOVES {
                cube.orientation = Orientation::from_index(orientation);
                cube *= moves[move_idx];
                inner_table[orientation * NUM_MOVES + move_idx]
                    .write(cube.orientation.to_index() as u16);
            }
        }
        let orientation_table = unsafe { orientation_table.assume_init() };

        let mut permutation_table = Arc::new_uninit_slice(NUM_PERMUTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut permutation_table).expect("no other references");
        for permutation in 0..NUM_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                cube.permutation = Permutation::from_index(permutation);
                cube *= moves[move_idx];
                inner_table[permutation * NUM_MOVES + move_idx]
                    .write(cube.permutation.to_index() as u16);
            }
        }
        let permutation_table = unsafe { permutation_table.assume_init() };

        Self {
            orientation_table,
            permutation_table,
        }
    }

    pub(crate) fn apply_move_orientation(&self, orientation: u16, mov: usize) -> u16 {
        debug_assert!((orientation as usize) < NUM_ORIENTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.orientation_table[(orientation as usize) * NUM_MOVES + mov]
    }

    pub(crate) fn apply_move_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_PERMUTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.permutation_table[(permutation as usize) * NUM_MOVES + mov]
    }

    pub(crate) fn apply_move(&self, cube: Indexed2x2x2, mov: usize) -> Indexed2x2x2 {
        Indexed2x2x2 {
            orientation: self.apply_move_orientation(cube.orientation, mov),
            permutation: self.apply_move_permutation(cube.permutation, mov),
        }
    }
}
