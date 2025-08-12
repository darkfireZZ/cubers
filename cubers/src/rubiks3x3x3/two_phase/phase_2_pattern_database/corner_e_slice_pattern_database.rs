use {
    crate::rubiks3x3x3::{
        self, index_mappings,
        two_phase::{self, MoveTable},
    },
    std::sync::Arc,
};

const UNINITIALIZED: u32 = u32::MAX;
const SOLVED_INDEX: usize = 0;

#[derive(Clone, Debug)]
pub struct CornerSlicePatternDatabase {
    table: Arc<[u32]>,
}

impl CornerSlicePatternDatabase {
    const COUNT: usize =
        rubiks3x3x3::NUM_CORNER_PERMUTATIONS * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;

    pub fn new(move_table: &MoveTable) -> Self {
        let mut table = vec![UNINITIALIZED; Self::COUNT];
        table[SOLVED_INDEX] = 0;
        let mut done = 1;
        let mut depth = 1;
        // TODO: Figure out max depth and replace done with max depth.
        while done != Self::COUNT {
            let mut index = 0;
            for corner_permutation in 0..rubiks3x3x3::NUM_CORNER_PERMUTATIONS {
                for e_edge_permutation in 0..index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2 {
                    if table[index] == depth - 1 {
                        for phase_2_mov in 0..two_phase::NUM_MOVES_PHASE_2 {
                            let mov = two_phase::phase_2_move_to_phase_1_move_index(phase_2_mov);
                            let new_corner_permutation = move_table
                                .apply_phase_2_move_corner_permutation(
                                    corner_permutation,
                                    phase_2_mov,
                                );
                            let new_e_edge_permutation =
                                move_table.apply_move_e_edge_permutation(e_edge_permutation, mov);
                            let new_index = new_corner_permutation
                                * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2
                                + new_e_edge_permutation;
                            if table[new_index] == UNINITIALIZED {
                                table[new_index] = depth;
                                done += 1;
                            }
                        }
                    }
                    index += 1;
                }
            }
            depth += 1;
        }
        Self {
            table: Arc::from(table),
        }
    }

    pub fn distance(&self, corner_permutation: usize, e_edge_permutation: usize) -> usize {
        debug_assert!(corner_permutation < rubiks3x3x3::NUM_CORNER_PERMUTATIONS);
        debug_assert!(e_edge_permutation < index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2);
        self.table[corner_permutation * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2
            + e_edge_permutation] as usize
    }
}
