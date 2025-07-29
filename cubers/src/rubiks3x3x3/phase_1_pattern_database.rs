use {
    crate::{
        groups::{CubeSymmetry, Orientation},
        rubiks3x3x3::{
            self, Edges, MoveTable, Rubiks3x3x3,
            flipslice_symmetry_reduction_table::{self, FlipsliceSymmetryReductionTable},
            index_mappings,
        },
    },
    std::sync::Arc,
};

type UintPacked = u32;

const ENTRIES_PER_INT: UintPacked = UintPacked::BITS / 2;
const UNINITIALIZED: UintPacked = 0b11;

#[derive(Clone, Debug)]
pub struct Phase1PatternDatabase {
    table: Arc<[UintPacked]>,
}

// TODO: Benchmark initialization
// TODO: Optimize performance
// TODO: Cleanup. Make this code more readable

impl Phase1PatternDatabase {
    const COUNT: usize = flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
        * rubiks3x3x3::NUM_CORNER_ORIENTATIONS;

    pub fn new(
        move_table: &MoveTable,
        flipslice_symmetry_reduction_table: &FlipsliceSymmetryReductionTable,
    ) -> Self {
        let d4h_symmetries = CubeSymmetry::d4h_subgroup();

        // FIXME: Move this to FlipsliceSymmetryReductionTable? Or elsewhere?
        let mut edges = Edges::IDENTITY;
        let mut flipslice_symmetries: Vec<u16> =
            vec![0; flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES];
        for symmetry_class in 0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
        {
            let representant =
                flipslice_symmetry_reduction_table.representant(symmetry_class as u16) as usize;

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

        let mut table = vec![UintPacked::MAX; Self::COUNT.div_ceil(ENTRIES_PER_INT as usize)];

        // TODO: Replace done with a fixed depth?
        let mut done = 1;
        let mut depth = 0;
        Self::set_distance_mod_3(&mut table, 0, 0);
        while done != Self::COUNT {
            let depth_mod_3 = depth % 3;

            let mut idx = 0;
            for flipslice_class in
                0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES as u16
            {
                for corner_orientation in 0..rubiks3x3x3::NUM_CORNER_ORIENTATIONS as u16 {
                    // TODO: Kociemba optimization here:

                    if Self::get_distance_mod_3(&table, idx) == depth_mod_3 {
                        let flipslice_representant =
                            flipslice_symmetry_reduction_table.representant(flipslice_class);
                        let slice_idx = (flipslice_representant
                            / rubiks3x3x3::NUM_EDGE_ORIENTATIONS as u32)
                            as u16;
                        let flip_idx = (flipslice_representant
                            % rubiks3x3x3::NUM_EDGE_ORIENTATIONS as u32)
                            as u16;
                        for mov in 0..rubiks3x3x3::NUM_MOVES {
                            let new_flipslice_idx = {
                                let new_flip_idx =
                                    move_table.apply_move_edge_orientation(flip_idx, mov) as u32;
                                let new_slice_idx = (move_table.apply_move_e_edge_permutation(
                                    slice_idx
                                        * (index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2 as u16),
                                    mov,
                                ) as u32)
                                    / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2 as u32;
                                new_slice_idx * (rubiks3x3x3::NUM_EDGE_ORIENTATIONS as u32)
                                    + new_flip_idx
                            };
                            let new_flipslice_class = flipslice_symmetry_reduction_table
                                .symmetry_class(new_flipslice_idx)
                                as usize;
                            let new_corner_orientation = {
                                let sym = flipslice_symmetry_reduction_table
                                    .d4h_symmetry_index(new_flipslice_idx);
                                let co = move_table
                                    .apply_move_corner_orientation(corner_orientation, mov);
                                move_table.symmetry_conjugate_corner_orientation(co, sym)
                            };
                            let new_idx =
                                (new_flipslice_class * rubiks3x3x3::NUM_CORNER_ORIENTATIONS) as u32
                                    + new_corner_orientation as u32;
                            if Self::get_distance_mod_3(&table, new_idx) == UNINITIALIZED {
                                Self::set_distance_mod_3(&mut table, new_idx, (depth + 1) % 3);
                                done += 1;
                                let mut symmetries: u16 = flipslice_symmetries[new_flipslice_class];
                                // TODO: Does performance improve if we check for symmetries != 1
                                // before executing the loop?
                                for d4h_sym_idx in 1..CubeSymmetry::ORDER_D4H_SUBGROUP as u8 {
                                    symmetries >>= 1;
                                    if symmetries & 1 == 1 {
                                        let sym_corner_orientation = move_table
                                            .symmetry_conjugate_corner_orientation(
                                                new_corner_orientation,
                                                d4h_sym_idx,
                                            );
                                        let sym_idx = (new_flipslice_class
                                            * rubiks3x3x3::NUM_CORNER_ORIENTATIONS)
                                            as u32
                                            + sym_corner_orientation as u32;
                                        if Self::get_distance_mod_3(&table, sym_idx)
                                            == UNINITIALIZED
                                        {
                                            Self::set_distance_mod_3(
                                                &mut table,
                                                sym_idx,
                                                (depth + 1) % 3,
                                            );
                                            done += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    idx += 1;
                }
            }
            depth += 1;
        }

        Self {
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
        let symmetry_reduction_table = FlipsliceSymmetryReductionTable::new();
        Phase1PatternDatabase::new(&move_table, &symmetry_reduction_table);
    }
}
