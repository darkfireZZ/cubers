use {
    crate::{
        groups::{CubeSymmetry, Permutation},
        rubiks3x3x3::{
            self, Rubiks3x3x3, index_mappings,
            two_phase::{
                self, CornerPermutationSymmetryReductionTable, MoveTable,
                corner_permutation_symmetry_reduction_table, move_table,
            },
        },
        utils,
    },
    std::sync::Arc,
};

type UintPacked = u32;

const ENTRIES_PER_INT: UintPacked = UintPacked::BITS / 2;
const UNINITIALIZED: UintPacked = 0b11;

#[derive(Clone, Debug)]
pub struct Phase2PatternDatabase {
    move_table: MoveTable,
    symmetry_reduction_table: CornerPermutationSymmetryReductionTable,
    table: Arc<[UintPacked]>,
}

// TODO: Optimize performance
// TODO: Cleanup. Make this code more readable
// FIXME: Abstract the bit array away into a new type?

impl Phase2PatternDatabase {
    const COUNT: usize =
        corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES
            * index_mappings::NUM_UD_EDGE_PERMUTATIONS;

    /// Create a new [`Phase2PatternDatabase`] instance.
    ///
    /// This is a very expensive operation.
    /// If you have another instance of [`Phase2PatternDatabase`] available, you should use that
    /// instead or create a clone of it (which is cheap).
    pub fn new(
        move_table: &MoveTable,
        symmetry_reduction_table: &CornerPermutationSymmetryReductionTable,
    ) -> Self {
        let d4h_symmetries = CubeSymmetry::d4h_subgroup();

        // FIXME: Move this to CornerPermutationSymmetryReductionTable? Or elsewhere?
        let mut cube = Rubiks3x3x3::IDENTITY;
        let mut corner_permutation_symmetries: Vec<u16> =
            vec![0; corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES];
        for symmetry_class in
            0..corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES
        {
            let representant =
                symmetry_reduction_table.representant(symmetry_class as u16) as usize;

            cube.corners.permutation = Permutation::from_index(representant);

            for (sym_idx, sym) in d4h_symmetries.iter().enumerate() {
                let sym_cube = Rubiks3x3x3::from_symmetry(*sym);
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse());
                let conj_cube = sym_cube * cube * sym_cube_inv;

                let new_corner_permutation = conj_cube.corners.permutation.to_index();

                if new_corner_permutation == representant {
                    corner_permutation_symmetries[symmetry_class] |= 1 << sym_idx;
                }
            }
        }

        let mut table = vec![UintPacked::MAX; Self::COUNT.div_ceil(ENTRIES_PER_INT as usize)];

        Self::set_distance_mod_3(&mut table, 0, 0);
        for depth in 1..=two_phase::LIMIT_PHASE_2_LENGTH as u32 {
            let prev_depth_mod_3 = (depth + 2) % 3;

            dbg!(depth);

            let mut idx = 0;
            for corner_permutation_class in
                0..corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES as u16
            {
                let mut ud_edge_permutation = 0;
                while ud_edge_permutation < (index_mappings::NUM_UD_EDGE_PERMUTATIONS as u16) {
                    if (idx % ENTRIES_PER_INT == 0)
                        && (ud_edge_permutation + (ENTRIES_PER_INT as u16)
                            < (index_mappings::NUM_UD_EDGE_PERMUTATIONS as u16))
                        && (table[(idx / ENTRIES_PER_INT) as usize] == UintPacked::MAX)
                    {
                        ud_edge_permutation += ENTRIES_PER_INT as u16;
                        idx += ENTRIES_PER_INT as u32;
                        continue;
                    }

                    if Self::get_distance_mod_3(&table, idx) == prev_depth_mod_3 {
                        let corner_permutation_representant =
                            symmetry_reduction_table.representant(corner_permutation_class);
                        for mov in 0..move_table::NUM_MOVES_PHASE_2 {
                            let new_corner_permutation = move_table.apply_phase_2_move_corner_permutation(corner_permutation_representant, mov);
                            let new_corner_permutation_class = symmetry_reduction_table
                                .symmetry_class(new_corner_permutation)
                                as usize;
                            let new_ud_edge_permutation = {
                                let sym = symmetry_reduction_table
                                    .d4h_symmetry_index(new_corner_permutation);
                                let perm = move_table
                                    .apply_phase_2_move_ud_edge_permutation(ud_edge_permutation, mov);
                                move_table.symmetry_conjugate_ud_edge_permutation(perm, sym)
                            };
                            let new_idx =
                                (new_corner_permutation_class * index_mappings::NUM_UD_EDGE_PERMUTATIONS) as u32
                                    + new_ud_edge_permutation as u32;
                            if Self::get_distance_mod_3(&table, new_idx) == UNINITIALIZED {
                                Self::set_distance_mod_3(&mut table, new_idx, depth % 3);
                                let mut symmetries: u16 = corner_permutation_symmetries[new_corner_permutation_class];
                                if symmetries != 1 {
                                    for d4h_sym_idx in 1..CubeSymmetry::ORDER_D4H_SUBGROUP as u8 {
                                        symmetries >>= 1;
                                        if symmetries & 1 == 1 {
                                            let sym_ud_edge_permutation = move_table
                                                .symmetry_conjugate_ud_edge_permutation(
                                                    new_ud_edge_permutation,
                                                    d4h_sym_idx,
                                                );
                                            let sym_idx = (new_corner_permutation_class
                                                * index_mappings::NUM_UD_EDGE_PERMUTATIONS)
                                                as u32
                                                + sym_ud_edge_permutation as u32;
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
                    ud_edge_permutation += 1;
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
    fn get_distance_mod_3(table: &[UintPacked], idx: u32) -> UintPacked {
        debug_assert!(idx < Self::COUNT as u32);
        (table[(idx / (ENTRIES_PER_INT as u32)) as usize] >> ((idx % ENTRIES_PER_INT) * 2)) & 0b11
    }

    #[allow(clippy::unnecessary_cast)]
    fn set_distance_mod_3(table: &mut [UintPacked], idx: u32, value: UintPacked) {
        debug_assert!(idx < Self::COUNT as u32);
        debug_assert!(value < 3);
        let shift = (idx % (ENTRIES_PER_INT as u32)) * 2;
        let base = (idx / (ENTRIES_PER_INT as u32)) as usize;
        table[base] &= !(0b11 << shift) & UintPacked::MAX;
        table[base] |= value << shift;
    }

    pub(crate) fn distance(
        &self,
        mut corner_permutation: u16,
        mut ud_edge_permutation: u16,
    ) -> usize {
        debug_assert!(corner_permutation < rubiks3x3x3::NUM_CORNER_PERMUTATIONS as u16);
        debug_assert!(ud_edge_permutation < index_mappings::NUM_UD_EDGE_PERMUTATIONS as u16);

        // TODO: All of this should be a function
        let corner_permutation_class = self
            .symmetry_reduction_table
            .symmetry_class(corner_permutation);
        let sym = self
            .symmetry_reduction_table
            .d4h_symmetry_index(corner_permutation);
        let conj_ud_edge_permutation = self
            .move_table
            .symmetry_conjugate_ud_edge_permutation(ud_edge_permutation, sym);
        let idx = (corner_permutation_class as u32)
            * (index_mappings::NUM_UD_EDGE_PERMUTATIONS as u32)
            + (conj_ud_edge_permutation as u32);

        let mut distance_mod_3 = Self::get_distance_mod_3(&self.table, idx);

        // TODO: Replace 0b11 with a constant
        if distance_mod_3 == 0b11 {
            return two_phase::LIMIT_PHASE_2_LENGTH + 1;
        }

        let mut depth = 0;
        while (corner_permutation != 0) || (ud_edge_permutation != 0) {
            for mov in 0..move_table::NUM_MOVES_PHASE_2 {
                let new_corner_permutation = self
                    .move_table
                    .apply_phase_2_move_corner_permutation(corner_permutation, mov);
                let new_ud_edge_permutation = self
                    .move_table
                    .apply_phase_2_move_ud_edge_permutation(ud_edge_permutation, mov);

                let new_corner_permutation_class = self
                    .symmetry_reduction_table
                    .symmetry_class(new_corner_permutation);
                let new_sym = self
                    .symmetry_reduction_table
                    .d4h_symmetry_index(new_corner_permutation);
                let new_conj_ud_edge_permutation = self
                    .move_table
                    .symmetry_conjugate_ud_edge_permutation(new_ud_edge_permutation, new_sym);
                let new_idx = (new_corner_permutation_class as u32)
                    * (index_mappings::NUM_UD_EDGE_PERMUTATIONS as u32)
                    + (new_conj_ud_edge_permutation as u32);

                let new_distance_mod_3 = Self::get_distance_mod_3(&self.table, new_idx);
                // TODO: Replace 0b11 with a constant
                if (new_distance_mod_3 != 0b11) && ((new_distance_mod_3 + 1) % 3 == distance_mod_3)
                {
                    depth += 1;
                    corner_permutation = new_corner_permutation;
                    ud_edge_permutation = new_ud_edge_permutation;
                    distance_mod_3 = new_distance_mod_3;
                    break;
                }
            }
        }

        depth
    }

    pub(crate) fn update_distance(
        &self,
        old_distance: usize,
        corner_permutation: u16,
        ud_edge_permutation: u16,
    ) -> usize {
        debug_assert!(corner_permutation < rubiks3x3x3::NUM_CORNER_PERMUTATIONS as u16);
        debug_assert!(ud_edge_permutation < index_mappings::NUM_UD_EDGE_PERMUTATIONS as u16);

        // TODO: All of this should be a function
        let corner_orientation_class = self
            .symmetry_reduction_table
            .symmetry_class(corner_permutation);
        let sym = self
            .symmetry_reduction_table
            .d4h_symmetry_index(corner_permutation);
        let conj_ud_edge_permutation = self
            .move_table
            .symmetry_conjugate_ud_edge_permutation(ud_edge_permutation, sym);
        let idx = (corner_orientation_class as u32)
            * (index_mappings::NUM_UD_EDGE_PERMUTATIONS as u32)
            + (conj_ud_edge_permutation as u32);

        let new_distance_mod_3 = Self::get_distance_mod_3(&self.table, idx);
        // TODO: Replace 0b11 with a constant
        if new_distance_mod_3 == 0b11 {
            two_phase::LIMIT_PHASE_2_LENGTH + 1
        } else {
            utils::update_distance_from_mod_3(old_distance, new_distance_mod_3 as usize)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This is a very crude test, but it ensures that there are no arithmetic errors and that no
    /// debug assertions are triggered.
    #[ignore = "slow"]
    #[test]
    fn init_pattern_database() {
        let move_table = MoveTable::new();
        let symmetry_reduction_table = CornerPermutationSymmetryReductionTable::new();
        Phase2PatternDatabase::new(&move_table, &symmetry_reduction_table);
    }
}
