use {
    crate::{
        groups::{CubeSymmetry, Orientation},
        rubiks3x3x3::{
            self, Edges, Rubiks3x3x3, index_mappings,
            two_phase::{
                self, FlipsliceSymmetryReductionTable, MoveTable,
                flipslice_symmetry_reduction_table,
            },
        },
        utils,
    },
    std::sync::Arc,
};

type UintPacked = u32;

const ENTRIES_PER_INT: usize = (UintPacked::BITS / 2) as usize;
const UNINITIALIZED: usize = 0b11;

/// From this depth on, search backwards instead of forwards.
/// This constant is empirically chosen as the value that minimizes initialization time.
const BACKWARDS_INIT_DEPTH: usize = 10;

#[derive(Clone, Debug)]
pub struct Phase1PatternDatabase {
    move_table: MoveTable,
    symmetry_reduction_table: FlipsliceSymmetryReductionTable,
    table: Arc<[UintPacked]>,
}

// TODO: Optimize performance
// TODO: Cleanup. Make this code more readable

impl Phase1PatternDatabase {
    const COUNT: usize = flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
        * rubiks3x3x3::NUM_CORNER_ORIENTATIONS;

    /// Create a new [`Phase1PatternDatabase`] instance.
    ///
    /// This is a very expensive operation.
    /// If you have another instance of [`Phase1PatternDatabase`] available, you should use that
    /// instead or create a clone of it (which is cheap).
    pub fn new(
        move_table: &MoveTable,
        symmetry_reduction_table: &FlipsliceSymmetryReductionTable,
    ) -> Self {
        let d4h_symmetries = CubeSymmetry::d4h_subgroup();

        // FIXME: Move this to FlipsliceSymmetryReductionTable? Or elsewhere?
        let mut edges = Edges::IDENTITY;
        let mut flipslice_symmetries: Vec<u16> =
            vec![0; flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES];
        for symmetry_class in 0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
        {
            let representant = symmetry_reduction_table.representant(symmetry_class);

            let slice_idx = representant / rubiks3x3x3::NUM_EDGE_ORIENTATIONS;
            edges.set_e_slice_permutation_index(
                slice_idx * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
            );
            let flip_idx = representant % rubiks3x3x3::NUM_EDGE_ORIENTATIONS;
            edges.orientation = Orientation::from_index(flip_idx);

            for (sym_idx, sym) in d4h_symmetries.iter().enumerate() {
                let sym_cube = Rubiks3x3x3::from_symmetry(*sym).edges;
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).edges;
                let conj_cube = sym_cube * edges * sym_cube_inv;

                let new_slice_idx = conj_cube.get_e_slice_permutation_index()
                    / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
                let new_flip_idx = conj_cube.orientation.to_index();
                if (new_slice_idx == slice_idx) && (new_flip_idx == flip_idx) {
                    flipslice_symmetries[symmetry_class] |= 1 << sym_idx;
                }
            }
        }

        let mut table = vec![UintPacked::MAX; Self::COUNT.div_ceil(ENTRIES_PER_INT)];

        Self::set_distance_mod_3(&mut table, 0, 0);
        for depth in 1..BACKWARDS_INIT_DEPTH {
            let prev_depth_mod_3 = (depth + 2) % 3;

            let mut idx: usize = 0;
            for flipslice_class in
                0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
            {
                let mut corner_orientation = 0;
                while corner_orientation < rubiks3x3x3::NUM_CORNER_ORIENTATIONS {
                    if (idx % ENTRIES_PER_INT == 0)
                        && (corner_orientation + ENTRIES_PER_INT
                            < rubiks3x3x3::NUM_CORNER_ORIENTATIONS)
                        && (table[idx / ENTRIES_PER_INT] == UintPacked::MAX)
                    {
                        corner_orientation += ENTRIES_PER_INT;
                        idx += ENTRIES_PER_INT;
                        continue;
                    }

                    if Self::get_distance_mod_3(&table, idx) == prev_depth_mod_3 {
                        let flipslice_representant =
                            symmetry_reduction_table.representant(flipslice_class);
                        let slice_idx = flipslice_representant / rubiks3x3x3::NUM_EDGE_ORIENTATIONS;
                        let flip_idx = flipslice_representant % rubiks3x3x3::NUM_EDGE_ORIENTATIONS;
                        for mov in 0..rubiks3x3x3::NUM_MOVES {
                            let new_flipslice_idx = {
                                let new_flip_idx =
                                    move_table.apply_move_edge_orientation(flip_idx, mov);
                                let new_slice_idx = move_table.apply_move_e_edge_permutation(
                                    slice_idx * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
                                    mov,
                                )
                                    / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
                                new_slice_idx * rubiks3x3x3::NUM_EDGE_ORIENTATIONS + new_flip_idx
                            };
                            let new_flipslice_class =
                                symmetry_reduction_table.symmetry_class(new_flipslice_idx);
                            let new_corner_orientation = {
                                let sym =
                                    symmetry_reduction_table.d4h_symmetry_index(new_flipslice_idx);
                                let co = move_table
                                    .apply_move_corner_orientation(corner_orientation, mov);
                                move_table.symmetry_conjugate_corner_orientation(co, sym)
                            };
                            let new_idx = new_flipslice_class
                                * rubiks3x3x3::NUM_CORNER_ORIENTATIONS
                                + new_corner_orientation;
                            if Self::get_distance_mod_3(&table, new_idx) == UNINITIALIZED {
                                Self::set_distance_mod_3(&mut table, new_idx, depth % 3);
                                let mut symmetries: u16 = flipslice_symmetries[new_flipslice_class];
                                if symmetries != 1 {
                                    for d4h_sym_idx in 1..CubeSymmetry::ORDER_D4H_SUBGROUP as u8 {
                                        symmetries >>= 1;
                                        if symmetries & 1 == 1 {
                                            let sym_corner_orientation = move_table
                                                .symmetry_conjugate_corner_orientation(
                                                    new_corner_orientation,
                                                    d4h_sym_idx,
                                                );
                                            let sym_idx = new_flipslice_class
                                                * rubiks3x3x3::NUM_CORNER_ORIENTATIONS
                                                + sym_corner_orientation;
                                            if Self::get_distance_mod_3(&table, sym_idx)
                                                == UNINITIALIZED
                                            {
                                                Self::set_distance_mod_3(
                                                    &mut table,
                                                    sym_idx,
                                                    depth % 3,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    idx += 1;
                    corner_orientation += 1;
                }
            }
        }

        // When there are few entries left uninitialized, search backwards is much faster.
        // This cuts the initialization time more than in half.
        for depth in BACKWARDS_INIT_DEPTH..=(two_phase::MAX_PHASE_1_LENGTH - 1) {
            let prev_depth_mod_3 = (depth + 2) % 3;

            let mut idx: usize = 0;
            for flipslice_class in
                0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
            {
                for corner_orientation in 0..rubiks3x3x3::NUM_CORNER_ORIENTATIONS {
                    if Self::get_distance_mod_3(&table, idx) == UNINITIALIZED {
                        let flipslice_representant =
                            symmetry_reduction_table.representant(flipslice_class);
                        let slice_idx = flipslice_representant / rubiks3x3x3::NUM_EDGE_ORIENTATIONS;
                        let flip_idx = flipslice_representant % rubiks3x3x3::NUM_EDGE_ORIENTATIONS;
                        let mut init = false;
                        for mov in 0..rubiks3x3x3::NUM_MOVES {
                            let new_flipslice_idx = {
                                let new_flip_idx =
                                    move_table.apply_move_edge_orientation(flip_idx, mov);
                                let new_slice_idx = move_table.apply_move_e_edge_permutation(
                                    slice_idx * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
                                    mov,
                                )
                                    / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
                                new_slice_idx * rubiks3x3x3::NUM_EDGE_ORIENTATIONS + new_flip_idx
                            };
                            let new_flipslice_class =
                                symmetry_reduction_table.symmetry_class(new_flipslice_idx);
                            let new_corner_orientation = {
                                let sym =
                                    symmetry_reduction_table.d4h_symmetry_index(new_flipslice_idx);
                                let co = move_table
                                    .apply_move_corner_orientation(corner_orientation, mov);
                                move_table.symmetry_conjugate_corner_orientation(co, sym)
                            };
                            let new_idx = new_flipslice_class
                                * rubiks3x3x3::NUM_CORNER_ORIENTATIONS
                                + new_corner_orientation;
                            if Self::get_distance_mod_3(&table, new_idx) == prev_depth_mod_3 {
                                Self::set_distance_mod_3(&mut table, idx, depth % 3);
                                init = true;
                                break;
                            }
                        }

                        // If we are 1 below maximum depth, the only entries remaining
                        // uninitialized are the ones at maximum depth, so we can just set them
                        // all directly.
                        // Doing this in the same pass means that the relevant portion of the table
                        // is still in cache.
                        if (depth == two_phase::MAX_PHASE_1_LENGTH - 1) && !init {
                            Self::set_distance_mod_3(
                                &mut table,
                                idx,
                                two_phase::MAX_PHASE_1_LENGTH % 3,
                            );
                        }
                    }
                    idx += 1;
                }
            }
        }

        Self {
            move_table: move_table.clone(),
            symmetry_reduction_table: symmetry_reduction_table.clone(),
            table: Arc::from(table),
        }
    }

    #[allow(clippy::unnecessary_cast)]
    fn get_distance_mod_3(table: &[UintPacked], idx: usize) -> usize {
        debug_assert!(idx < Self::COUNT);
        ((table[idx / ENTRIES_PER_INT] >> ((idx % ENTRIES_PER_INT) * 2)) & 0b11) as usize
    }

    #[allow(clippy::unnecessary_cast)]
    fn set_distance_mod_3(table: &mut [UintPacked], idx: usize, value: usize) {
        debug_assert!(idx < Self::COUNT);
        debug_assert!(value < 3);
        let shift = (idx % ENTRIES_PER_INT) * 2;
        let base = idx / ENTRIES_PER_INT;
        table[base] &= (!(0b11 << shift) as UintPacked) & UintPacked::MAX;
        table[base] |= (value << shift) as UintPacked;
    }

    // TODO: Pass these arguments as usize?
    pub(crate) fn distance(
        &self,
        corner_orientation: u16,
        edge_orientation: u16,
        slice: u16,
    ) -> usize {
        let mut corner_orientation = corner_orientation as usize;
        let mut edge_orientation = edge_orientation as usize;
        let mut slice = slice as usize;

        debug_assert!(corner_orientation < rubiks3x3x3::NUM_CORNER_ORIENTATIONS);
        debug_assert!(edge_orientation < rubiks3x3x3::NUM_EDGE_ORIENTATIONS);
        debug_assert!(slice < index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_1);

        // TODO: All of this should be a function
        let flipslice = slice * rubiks3x3x3::NUM_EDGE_ORIENTATIONS + edge_orientation;
        let flipslice_class = self.symmetry_reduction_table.symmetry_class(flipslice);
        let sym = self.symmetry_reduction_table.d4h_symmetry_index(flipslice);
        let conj_corner_orientation = self
            .move_table
            .symmetry_conjugate_corner_orientation(corner_orientation, sym);
        let idx = flipslice_class * rubiks3x3x3::NUM_CORNER_ORIENTATIONS + conj_corner_orientation;

        let mut depth = 0;
        let mut distance_mod_3 = Self::get_distance_mod_3(&self.table, idx);
        while (corner_orientation != 0) || (edge_orientation != 0) || (slice != 0) {
            for mov in 0..rubiks3x3x3::NUM_MOVES {
                let new_corner_orientation = self
                    .move_table
                    .apply_move_corner_orientation(corner_orientation, mov);
                let new_edge_orientation = self
                    .move_table
                    .apply_move_edge_orientation(edge_orientation, mov);
                let new_slice = self.move_table.apply_move_e_edge_permutation(
                    slice * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
                    mov,
                ) / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;

                let new_flipslice =
                    new_slice * rubiks3x3x3::NUM_EDGE_ORIENTATIONS + new_edge_orientation;
                let new_flipslice_class =
                    self.symmetry_reduction_table.symmetry_class(new_flipslice);
                let new_sym = self
                    .symmetry_reduction_table
                    .d4h_symmetry_index(new_flipslice);
                let new_conj_corner_orientation = self
                    .move_table
                    .symmetry_conjugate_corner_orientation(new_corner_orientation, new_sym);
                let new_idx = new_flipslice_class * rubiks3x3x3::NUM_CORNER_ORIENTATIONS
                    + new_conj_corner_orientation;

                let new_distance_mod_3 = Self::get_distance_mod_3(&self.table, new_idx);
                if (new_distance_mod_3 + 1) % 3 == distance_mod_3 {
                    depth += 1;
                    corner_orientation = new_corner_orientation;
                    edge_orientation = new_edge_orientation;
                    slice = new_slice;
                    distance_mod_3 = new_distance_mod_3;
                    break;
                }
            }
        }

        depth
    }

    // TODO: Pass these arguments as usize?
    pub(crate) fn update_distance(
        &self,
        old_distance: usize,
        corner_orientation: u16,
        edge_orientation: u16,
        slice: u16,
    ) -> usize {
        let corner_orientation = corner_orientation as usize;
        let edge_orientation = edge_orientation as usize;
        let slice = slice as usize;

        debug_assert!(corner_orientation < rubiks3x3x3::NUM_CORNER_ORIENTATIONS);
        debug_assert!(edge_orientation < rubiks3x3x3::NUM_EDGE_ORIENTATIONS);
        debug_assert!(slice < index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_1);

        // TODO: All of this should be a function
        let flipslice = slice * rubiks3x3x3::NUM_EDGE_ORIENTATIONS + edge_orientation;
        let flipslice_class = self.symmetry_reduction_table.symmetry_class(flipslice);
        let sym = self.symmetry_reduction_table.d4h_symmetry_index(flipslice);
        let conj_corner_orientation = self
            .move_table
            .symmetry_conjugate_corner_orientation(corner_orientation, sym);
        let idx = flipslice_class * rubiks3x3x3::NUM_CORNER_ORIENTATIONS + conj_corner_orientation;

        let new_distance_mod_3 = Self::get_distance_mod_3(&self.table, idx);
        utils::update_distance_from_mod_3(old_distance, new_distance_mod_3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore = "slow"]
    #[test]
    fn distance() {
        let move_table = MoveTable::new();
        let symmetry_reduction_table = FlipsliceSymmetryReductionTable::new();
        let pattern_db = Phase1PatternDatabase::new(&move_table, &symmetry_reduction_table);

        // Solved state is at distance 0
        assert_eq!(pattern_db.distance(0, 0, 0), 0);

        // FIXME: Add more tests
    }

    /// This is a very crude test, but it ensures that there are no arithmetic errors and that no
    /// debug assertions are triggered.
    #[ignore = "slow"]
    #[test]
    fn init_pattern_database() {
        let move_table = MoveTable::new();
        let symmetry_reduction_table = FlipsliceSymmetryReductionTable::new();
        Phase1PatternDatabase::new(&move_table, &symmetry_reduction_table);
    }
}
