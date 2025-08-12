use {
    crate::{
        groups::{Orientation, Permutation},
        rubiks3x3x3::{
            self, Corners, Edges, edges,
            index_mappings::{
                // TODO: Don't import these constants
                self,
                FACTORIAL_4,
                NUM_D_EDGE_PERMUTATIONS,
                NUM_E_EDGE_PERMUTATIONS,
                NUM_U_EDGE_PERMUTATIONS,
                NUM_UD_EDGE_PERMUTATIONS,
            },
            two_phase,
        },
    },
    std::sync::Arc,
};

// TODO: Update documentation
/// Stores precomputed move transitions of a 3x3x3 Rubik's Cube for the two-phase solver.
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
    corner_orientation_table: Arc<[u16]>,
    edge_orientation_table: Arc<[u16]>,
    corner_permutation_table: Arc<[u16]>,
    e_edge_permutation_table: Arc<[u16]>,
    u_edge_permutation_table: Arc<[u16]>,
    d_edge_permutation_table: Arc<[u16]>,
    ud_edge_permutation_table: Arc<[u16]>,
    merge_ud_edge_permutation_table: Arc<[u16]>,
}

impl MoveTable {
    // TODO: Update documentation
    /// Create a new [`MoveTable`].
    ///
    /// This is an expensive operation and you should prefer [`MoveTable::clone`] if you already
    /// have a [`MoveTable`] available.
    /// See the [struct-level documentation](MoveTable) for more information.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut corners = Corners::IDENTITY;
        let mut corner_orientation_table =
            vec![0; two_phase::NUM_CORNER_ORIENTATIONS * two_phase::NUM_MOVES_PHASE_1];
        for orientation in 0..two_phase::NUM_CORNER_ORIENTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                corners.orientation = Orientation::from_index(orientation);
                corners *= two_phase::MOVES_PHASE_1[move_idx].corners;
                corner_orientation_table[orientation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    corners.orientation.to_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut edge_orientation_table =
            vec![0; two_phase::NUM_EDGE_ORIENTATIONS * two_phase::NUM_MOVES_PHASE_1];
        for orientation in 0..two_phase::NUM_EDGE_ORIENTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                edges.orientation = Orientation::from_index(orientation);
                edges *= two_phase::MOVES_PHASE_1[move_idx].edges;
                edge_orientation_table[orientation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    edges.orientation.to_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut e_edge_permutation_table =
            vec![0; NUM_E_EDGE_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1];
        for permutation in 0..NUM_E_EDGE_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                edges.set_e_edge_permutation_index(permutation);
                edges *= two_phase::MOVES_PHASE_1[move_idx].edges;
                e_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    edges.get_e_edge_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut u_edge_permutation_table =
            vec![0; NUM_U_EDGE_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1];
        for permutation in 0..NUM_U_EDGE_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                edges.set_u_edge_permutation_index(permutation);
                edges *= two_phase::MOVES_PHASE_1[move_idx].edges;
                u_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    edges.get_u_edge_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut d_edge_permutation_table =
            vec![0; NUM_D_EDGE_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1];
        for permutation in 0..NUM_D_EDGE_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                edges.set_d_edge_permutation_index(permutation);
                edges *= two_phase::MOVES_PHASE_1[move_idx].edges;
                d_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    edges.get_d_edge_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut ud_edge_permutation_table =
            vec![0; NUM_UD_EDGE_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1];
        for permutation in 0..NUM_UD_EDGE_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_2 {
                edges.set_ud_edge_permutation_index(permutation);
                edges *= two_phase::MOVES_PHASE_2[move_idx].edges;
                ud_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_2 + move_idx] =
                    edges.get_ud_edge_permutation_index() as u16;
            }
        }

        let mut corners = Corners::IDENTITY;
        let mut corner_permutation_table =
            vec![0; two_phase::NUM_CORNER_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1];
        for permutation in 0..two_phase::NUM_CORNER_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                corners.permutation = Permutation::from_index(permutation);
                corners *= two_phase::MOVES_PHASE_1[move_idx].corners;
                corner_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    corners.permutation.to_index() as u16;
            }
        }

        // TODO: We could get rid of this table by being smart about how we construct the
        // ud_edge_permutation_indices.
        let mut merge_ud_edge_permutation_table = vec![0; NUM_U_EDGE_PERMUTATIONS * FACTORIAL_4];
        let mut edges = Edges::IDENTITY;
        for u_edge_perm_idx in 0..index_mappings::NUM_U_EDGE_PERMUTATIONS_PHASE_2 {
            edges.set_u_edge_permutation_index(u_edge_perm_idx);
            let d_edge_locations = edges.get_d_edge_permutation_index() / FACTORIAL_4;
            for d_edge_perm_idx in 0..FACTORIAL_4 {
                let d_edge_perm = Permutation::<4>::from_index(d_edge_perm_idx);
                let mut combined_perm = *edges.permutation.as_array();
                let mut d_idx = 0;
                for i in 0..rubiks3x3x3::NUM_EDGES {
                    if (combined_perm[i] >= edges::DR) && (combined_perm[i] <= edges::DB) {
                        combined_perm[i] = edges::D_EDGES[d_edge_perm.as_array()[d_idx]];
                        if d_idx == 3 {
                            break;
                        }
                        d_idx += 1;
                    }
                }
                edges.permutation = Permutation::from_array(combined_perm);
                debug_assert_eq!(edges.get_u_edge_permutation_index(), u_edge_perm_idx);
                debug_assert_eq!(
                    edges.get_d_edge_permutation_index(),
                    d_edge_locations * FACTORIAL_4 + d_edge_perm_idx
                );
                merge_ud_edge_permutation_table[u_edge_perm_idx * FACTORIAL_4 + d_edge_perm_idx] =
                    edges.get_ud_edge_permutation_index() as u16;
            }
        }

        Self {
            corner_orientation_table: Arc::from(corner_orientation_table),
            edge_orientation_table: Arc::from(edge_orientation_table),
            corner_permutation_table: Arc::from(corner_permutation_table),
            e_edge_permutation_table: Arc::from(e_edge_permutation_table),
            u_edge_permutation_table: Arc::from(u_edge_permutation_table),
            d_edge_permutation_table: Arc::from(d_edge_permutation_table),
            ud_edge_permutation_table: Arc::from(ud_edge_permutation_table),
            merge_ud_edge_permutation_table: Arc::from(merge_ud_edge_permutation_table),
        }
    }

    pub(crate) fn apply_move_corner_orientation(&self, orientation: usize, mov: usize) -> usize {
        debug_assert!(orientation < two_phase::NUM_CORNER_ORIENTATIONS);
        debug_assert!(mov < two_phase::NUM_MOVES_PHASE_1);
        self.corner_orientation_table[orientation * two_phase::NUM_MOVES_PHASE_1 + mov] as usize
    }

    pub(crate) fn apply_move_edge_orientation(&self, orientation: usize, mov: usize) -> usize {
        debug_assert!(orientation < two_phase::NUM_EDGE_ORIENTATIONS);
        debug_assert!(mov < two_phase::NUM_MOVES_PHASE_1);
        self.edge_orientation_table[orientation * two_phase::NUM_MOVES_PHASE_1 + mov] as usize
    }

    pub(crate) fn apply_move_e_edge_permutation(&self, permutation: usize, mov: usize) -> usize {
        debug_assert!(permutation < NUM_E_EDGE_PERMUTATIONS);
        debug_assert!(mov < two_phase::NUM_MOVES_PHASE_1);
        self.e_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + mov] as usize
    }

    pub(crate) fn apply_move_u_edge_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_U_EDGE_PERMUTATIONS);
        debug_assert!(mov < two_phase::NUM_MOVES_PHASE_1);
        self.u_edge_permutation_table[(permutation as usize) * two_phase::NUM_MOVES_PHASE_1 + mov]
    }

    pub(crate) fn apply_move_d_edge_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_D_EDGE_PERMUTATIONS);
        debug_assert!(mov < two_phase::NUM_MOVES_PHASE_1);
        self.d_edge_permutation_table[(permutation as usize) * two_phase::NUM_MOVES_PHASE_1 + mov]
    }

    pub(crate) fn combine_u_and_d_edge_permutation(
        &self,
        u_edge_perm: u16,
        d_edge_perm: u16,
    ) -> usize {
        debug_assert!((u_edge_perm as usize) < index_mappings::NUM_U_EDGE_PERMUTATIONS_PHASE_2);
        debug_assert!((d_edge_perm as usize) < index_mappings::NUM_D_EDGE_PERMUTATIONS_PHASE_2);

        self.merge_ud_edge_permutation_table
            [(u_edge_perm as usize) * FACTORIAL_4 + ((d_edge_perm as usize) % FACTORIAL_4)]
            as usize
    }

    pub(crate) fn apply_move_corner_permutation(&self, permutation: usize, mov: usize) -> usize {
        debug_assert!(permutation < two_phase::NUM_CORNER_PERMUTATIONS);
        debug_assert!(mov < two_phase::NUM_MOVES_PHASE_1);
        self.corner_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + mov] as usize
    }

    pub(crate) fn apply_phase_2_move_corner_permutation(
        &self,
        permutation: usize,
        phase_2_mov: usize,
    ) -> usize {
        debug_assert!(permutation < two_phase::NUM_CORNER_PERMUTATIONS);
        debug_assert!(phase_2_mov < two_phase::NUM_MOVES_PHASE_2);
        let phase_1_mov = two_phase::phase_2_move_to_phase_1_move_index(phase_2_mov);
        self.apply_move_corner_permutation(permutation, phase_1_mov)
    }

    pub(crate) fn apply_phase_2_move_ud_edge_permutation(
        &self,
        permutation: usize,
        phase_2_mov: usize,
    ) -> usize {
        debug_assert!(permutation < NUM_UD_EDGE_PERMUTATIONS);
        debug_assert!(phase_2_mov < two_phase::NUM_MOVES_PHASE_2);
        self.ud_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_2 + phase_2_mov]
            as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u_and_d_edge_permutation_consistent_with_combined_table() {
        let move_table = MoveTable::new();
        let mut edges = Edges::IDENTITY;
        for ud_edge_perm in 0..index_mappings::NUM_UD_EDGE_PERMUTATIONS {
            edges.set_ud_edge_permutation_index(ud_edge_perm);
            let u_edge_perm = edges.get_u_edge_permutation_index() as u16;
            let d_edge_perm = edges.get_d_edge_permutation_index() as u16;
            let combined_ud_edge_perm =
                move_table.combine_u_and_d_edge_permutation(u_edge_perm, d_edge_perm);
            assert_eq!(ud_edge_perm, combined_ud_edge_perm);
            for phase_2_mov in 0..two_phase::NUM_MOVES_PHASE_2 {
                let mov = two_phase::phase_2_move_to_phase_1_move_index(phase_2_mov);
                let new_ud_edge_perm =
                    move_table.apply_phase_2_move_ud_edge_permutation(ud_edge_perm, phase_2_mov);
                let new_u_edge_perm =
                    move_table.apply_move_u_edge_permutation(u_edge_perm, mov) as u16;
                let new_d_edge_perm =
                    move_table.apply_move_d_edge_permutation(d_edge_perm, mov) as u16;
                let new_combined_ud_edge_perm =
                    move_table.combine_u_and_d_edge_permutation(new_u_edge_perm, new_d_edge_perm);
                assert_eq!(new_ud_edge_perm, new_combined_ud_edge_perm);
            }
        }
    }
}
