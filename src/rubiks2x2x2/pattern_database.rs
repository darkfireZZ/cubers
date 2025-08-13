use {
    crate::rubiks2x2x2::{Indexed2x2x2, MoveTable, NUM_MOVES, NUM_ORIENTATIONS, NUM_PERMUTATIONS},
    std::{cmp, sync::Arc},
};

/// Stores pattern databases used by [`HeuristicSolver`](crate::rubiks2x2x2::HeuristicSolver).
///
/// See [the original paper by Culberson and Schaeffer](https://doi.org/10.1111/0824-7935.00065)
/// or refer to the source code for more information.
#[derive(Clone, Debug)]
pub struct PatternDatabase {
    orientation_pattern_db: Arc<[u8]>,
    permutation_pattern_db: Arc<[u8]>,
}

impl PatternDatabase {
    /// Creates a new [`PatternDatabase`].
    ///
    /// Note that this operation is somewhat costly.
    /// If you already have a [`PatternDatabase`] object available, you should clone that.
    /// Cloning is cheap, because it will only copy the pointers and increase a reference counters
    /// instead of creating a copy of the entire table.
    #[must_use]
    #[allow(clippy::missing_panics_doc, reason = "never panics")]
    pub fn new(move_table: &MoveTable) -> Self {
        // First creating a Vec avoids stack overflows.
        let mut orientation_pattern_db: Arc<[u8]> = vec![u8::MAX; NUM_PERMUTATIONS].into();
        let db_mut = Arc::get_mut(&mut orientation_pattern_db).expect("no other references");
        db_mut[Indexed2x2x2::IDENTITY.orientation as usize] = 0;
        for depth in 1.. {
            let mut changed = false;
            for pattern in 0..NUM_ORIENTATIONS {
                if db_mut[pattern] == depth - 1 {
                    for mov in 0..NUM_MOVES {
                        let orient =
                            move_table.apply_move_orientation(pattern as u16, mov) as usize;
                        if db_mut[orient] == u8::MAX {
                            db_mut[orient] = depth;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }

        // First creating a Vec avoids stack overflows.
        let mut permutation_pattern_db: Arc<[u8]> = vec![u8::MAX; NUM_PERMUTATIONS].into();
        let db_mut = Arc::get_mut(&mut permutation_pattern_db).expect("no other references");
        db_mut[Indexed2x2x2::IDENTITY.permutation as usize] = 0;
        for depth in 1.. {
            let mut changed = false;
            for pattern in 0..NUM_PERMUTATIONS {
                if db_mut[pattern] == depth - 1 {
                    for mov in 0..NUM_MOVES {
                        let perm = move_table.apply_move_permutation(pattern as u16, mov) as usize;
                        if db_mut[perm] == u8::MAX {
                            db_mut[perm] = depth;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }

        Self {
            orientation_pattern_db,
            permutation_pattern_db,
        }
    }

    pub(crate) fn num_moves(&self, cube: Indexed2x2x2) -> usize {
        cmp::max(
            self.permutation_pattern_db[cube.permutation as usize],
            self.orientation_pattern_db[cube.orientation as usize],
        ) as usize
    }
}
