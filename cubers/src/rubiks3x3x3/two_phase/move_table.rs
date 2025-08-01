use {
    crate::{
        groups::{Orientation, Permutation},
        rubiks3x3x3::{
            self, Corners, CubeSymmetry, Edges, MOVES, NUM_CORNER_ORIENTATIONS,
            NUM_CORNER_PERMUTATIONS, NUM_EDGE_ORIENTATIONS, NUM_MOVES, Rubiks3x3x3, edges,
            index_mappings::{
                self, NUM_D_EDGE_PERMUTATIONS, NUM_E_EDGE_PERMUTATIONS, NUM_U_EDGE_PERMUTATIONS,
                NUM_UD_EDGE_PERMUTATIONS,
            },
        },
    },
    std::sync::Arc,
};

// TODO: Put symmetry reduction tables in this struct and rename it.

// TODO: Move this constant elsewhere
pub(crate) const NUM_MOVES_PHASE_2: usize = 10;

// TODO: Put this somewhere_else maybe?
// FIXME: This could be optimized a lot more
pub(crate) fn phase_2_move_to_phase_1_move_index(phase_2_mov: usize) -> usize {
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

// TODO: Update documentation
/// Stores precomputed move transitions of a 3x3x3 Rubik's Cube.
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
    // TODO: Is this actually unnecessary?
    conj_sym_move_table: Arc<[u8]>,
    conj_sym_corner_orientation_table: Arc<[u16]>,
    conj_sym_ud_edge_permutation_table: Arc<[u16]>,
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
        // TODO: Replace this by a constant.
        let moves_phase_2 = [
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

        let mut corners = Corners::IDENTITY;
        let mut corner_orientation_table: Arc<[u16]> =
            Arc::from(vec![0; NUM_CORNER_ORIENTATIONS * NUM_MOVES]);
        let inner_table = Arc::get_mut(&mut corner_orientation_table).expect("no other references");
        for orientation in 0..NUM_CORNER_ORIENTATIONS {
            for move_idx in 0..NUM_MOVES {
                corners.orientation = Orientation::from_index(orientation);
                corners *= MOVES[move_idx].corners;
                inner_table[orientation * NUM_MOVES + move_idx] =
                    corners.orientation.to_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut edge_orientation_table: Arc<[u16]> =
            Arc::from(vec![0; NUM_EDGE_ORIENTATIONS * NUM_MOVES]);
        let inner_table = Arc::get_mut(&mut edge_orientation_table).expect("no other references");
        for orientation in 0..NUM_EDGE_ORIENTATIONS {
            for move_idx in 0..NUM_MOVES {
                edges.orientation = Orientation::from_index(orientation);
                edges *= MOVES[move_idx].edges;
                inner_table[orientation * NUM_MOVES + move_idx] =
                    edges.orientation.to_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut e_edge_permutation_table: Arc<[u16]> =
            Arc::from(vec![0; NUM_E_EDGE_PERMUTATIONS * NUM_MOVES]);
        let inner_table = Arc::get_mut(&mut e_edge_permutation_table).expect("no other references");
        for permutation in 0..NUM_E_EDGE_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                edges.set_e_slice_permutation_index(permutation);
                edges *= MOVES[move_idx].edges;
                inner_table[permutation * NUM_MOVES + move_idx] =
                    edges.get_e_slice_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut u_edge_permutation_table: Arc<[u16]> =
            Arc::from(vec![0; NUM_U_EDGE_PERMUTATIONS * NUM_MOVES]);
        let inner_table = Arc::get_mut(&mut u_edge_permutation_table).expect("no other references");
        for permutation in 0..NUM_U_EDGE_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                edges.set_u_edge_permutation_index(permutation);
                edges *= MOVES[move_idx].edges;
                inner_table[permutation * NUM_MOVES + move_idx] =
                    edges.get_u_edge_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut d_edge_permutation_table: Arc<[u16]> =
            Arc::from(vec![0; NUM_D_EDGE_PERMUTATIONS * NUM_MOVES]);
        let inner_table = Arc::get_mut(&mut d_edge_permutation_table).expect("no other references");
        for permutation in 0..NUM_D_EDGE_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                edges.set_d_edge_permutation_index(permutation);
                edges *= MOVES[move_idx].edges;
                inner_table[permutation * NUM_MOVES + move_idx] =
                    edges.get_d_edge_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut ud_edge_permutation_table: Arc<[u16]> =
            Arc::from(vec![0; NUM_UD_EDGE_PERMUTATIONS * NUM_MOVES]);
        let inner_table =
            Arc::get_mut(&mut ud_edge_permutation_table).expect("no other references");
        for permutation in 0..NUM_UD_EDGE_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES_PHASE_2 {
                edges.set_ud_edge_permutation_index(permutation);
                edges *= moves_phase_2[move_idx].edges;
                inner_table[permutation * NUM_MOVES_PHASE_2 + move_idx] =
                    edges.get_ud_edge_permutation_index() as u16;
            }
        }

        // TODO: restrict this to phase 2 moves?
        let mut corners = Corners::IDENTITY;
        let mut corner_permutation_table: Arc<[u16]> =
            Arc::from(vec![0; NUM_CORNER_PERMUTATIONS * NUM_MOVES]);
        let inner_table = Arc::get_mut(&mut corner_permutation_table).expect("no other references");
        for permutation in 0..NUM_CORNER_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                corners.permutation = Permutation::from_index(permutation);
                corners *= MOVES[move_idx].corners;
                inner_table[permutation * NUM_MOVES + move_idx] =
                    corners.permutation.to_index() as u16;
            }
        }

        let mut conj_sym_move_table = Arc::new([0; NUM_MOVES * CubeSymmetry::ORDER]);
        let inner_table = Arc::get_mut(&mut conj_sym_move_table).expect("no other references");
        for sym_idx in 0..CubeSymmetry::ORDER {
            let sym = CubeSymmetry::from_index(sym_idx as u8);
            let sym_cube = Rubiks3x3x3::from_symmetry(sym);
            let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse());
            for mov in 0..NUM_MOVES {
                let mov_cube = MOVES[mov];
                let conj_cube = sym_cube * mov_cube * sym_cube_inv;
                for conj_mov in 0..NUM_MOVES {
                    if MOVES[conj_mov] == conj_cube {
                        inner_table[sym_idx * NUM_MOVES + mov] = conj_mov as u8;
                    }
                }
            }
        }

        let d4h_subgroup = CubeSymmetry::d4h_subgroup();

        let mut cube = Rubiks3x3x3::IDENTITY;
        let mut conj_sym_corner_orientation_table: Arc<[u16]> = Arc::from(vec![
                0;
                NUM_CORNER_ORIENTATIONS
                    * CubeSymmetry::ORDER_D4H_SUBGROUP
            ]);
        let inner_table =
            Arc::get_mut(&mut conj_sym_corner_orientation_table).expect("no other references");
        for co_idx in 0..NUM_CORNER_ORIENTATIONS {
            cube.corners.orientation = Orientation::from_index(co_idx);
            for sym_idx in 0..CubeSymmetry::ORDER_D4H_SUBGROUP {
                let sym = d4h_subgroup[sym_idx];
                let sym_cube = Rubiks3x3x3::from_symmetry(sym);
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse());
                let conj_cube = sym_cube * cube * sym_cube_inv;
                inner_table[co_idx * CubeSymmetry::ORDER_D4H_SUBGROUP + sym_idx] =
                    conj_cube.corners.orientation.to_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut conj_sym_ud_edge_permutation_table: Arc<[u16]> = Arc::from(vec![
                0;
                NUM_UD_EDGE_PERMUTATIONS
                    * CubeSymmetry::ORDER_D4H_SUBGROUP
            ]);
        let inner_table =
            Arc::get_mut(&mut conj_sym_ud_edge_permutation_table).expect("no other references");
        for ud_edge_perm_idx in 0..NUM_UD_EDGE_PERMUTATIONS {
            edges.set_ud_edge_permutation_index(ud_edge_perm_idx);
            for sym_idx in 0..CubeSymmetry::ORDER_D4H_SUBGROUP {
                let sym = d4h_subgroup[sym_idx];
                let sym_cube = Rubiks3x3x3::from_symmetry(sym).edges;
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).edges;
                let conj_cube = sym_cube * edges * sym_cube_inv;
                inner_table[ud_edge_perm_idx * CubeSymmetry::ORDER_D4H_SUBGROUP + sym_idx] =
                    conj_cube.get_ud_edge_permutation_index() as u16;
            }
        }

        // TODO: We could get rid of this table by being smart about how we construct the
        // ud_edge_permutation_indices.
        let mut merge_ud_edge_permutation_table = vec![0; NUM_U_EDGE_PERMUTATIONS * 24];
        let mut edges = Edges::IDENTITY;
        for u_edge_perm_idx in 0..index_mappings::NUM_U_EDGE_PERMUTATIONS_PHASE_2 {
            edges.set_u_edge_permutation_index(u_edge_perm_idx);
            // TODO: Get rid of magic number 24
            let d_edge_locations = edges.get_d_edge_permutation_index() / 24;
            for d_edge_perm_idx in 0..24 {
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
                    d_edge_locations * 24 + d_edge_perm_idx
                );
                merge_ud_edge_permutation_table[u_edge_perm_idx * 24 + d_edge_perm_idx] =
                    edges.get_ud_edge_permutation_index() as u16;
            }
        }
        let merge_ud_edge_permutation_table = Arc::from(merge_ud_edge_permutation_table);

        Self {
            corner_orientation_table,
            edge_orientation_table,
            corner_permutation_table,
            e_edge_permutation_table,
            u_edge_permutation_table,
            d_edge_permutation_table,
            ud_edge_permutation_table,
            conj_sym_move_table,
            conj_sym_corner_orientation_table,
            conj_sym_ud_edge_permutation_table,
            merge_ud_edge_permutation_table,
        }
    }

    pub(crate) fn apply_move_corner_orientation(&self, orientation: u16, mov: usize) -> u16 {
        debug_assert!((orientation as usize) < NUM_CORNER_ORIENTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.corner_orientation_table[(orientation as usize) * NUM_MOVES + mov]
    }

    pub(crate) fn apply_move_edge_orientation(&self, orientation: u16, mov: usize) -> u16 {
        debug_assert!((orientation as usize) < NUM_EDGE_ORIENTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.edge_orientation_table[(orientation as usize) * NUM_MOVES + mov]
    }

    pub(crate) fn apply_move_e_edge_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_E_EDGE_PERMUTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.e_edge_permutation_table[(permutation as usize) * NUM_MOVES + mov]
    }

    pub(crate) fn apply_move_u_edge_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_U_EDGE_PERMUTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.u_edge_permutation_table[(permutation as usize) * NUM_MOVES + mov]
    }

    pub(crate) fn apply_move_d_edge_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_D_EDGE_PERMUTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.d_edge_permutation_table[(permutation as usize) * NUM_MOVES + mov]
    }

    pub(crate) fn combine_u_and_d_edge_permutation(
        &self,
        u_edge_perm: u16,
        d_edge_perm: u16,
    ) -> u16 {
        debug_assert!((u_edge_perm as usize) < index_mappings::NUM_U_EDGE_PERMUTATIONS_PHASE_2);
        debug_assert!((d_edge_perm as usize) < index_mappings::NUM_D_EDGE_PERMUTATIONS_PHASE_2);

        // TODO: Remove magic number 24
        self.merge_ud_edge_permutation_table
            [(u_edge_perm as usize) * 24 + ((d_edge_perm % 24) as usize)]
    }

    pub(crate) fn symmetry_conjugate_corner_orientation(
        &self,
        orientation: u16,
        d4h_symmetry_idx: u8,
    ) -> u16 {
        debug_assert!((orientation as usize) < NUM_CORNER_ORIENTATIONS);
        debug_assert!((d4h_symmetry_idx as usize) < CubeSymmetry::ORDER_D4H_SUBGROUP);
        self.conj_sym_corner_orientation_table[(orientation as usize)
            * CubeSymmetry::ORDER_D4H_SUBGROUP
            + (d4h_symmetry_idx as usize)]
    }

    pub(crate) fn apply_move_corner_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_CORNER_PERMUTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.corner_permutation_table[(permutation as usize) * NUM_MOVES + mov]
    }

    pub(crate) fn apply_phase_2_move_corner_permutation(
        &self,
        permutation: u16,
        phase_2_mov: usize,
    ) -> u16 {
        debug_assert!((permutation as usize) < NUM_CORNER_PERMUTATIONS);
        debug_assert!(phase_2_mov < NUM_MOVES_PHASE_2);
        let phase_1_mov = phase_2_move_to_phase_1_move_index(phase_2_mov);
        self.apply_move_corner_permutation(permutation, phase_1_mov)
    }

    pub(crate) fn apply_phase_2_move_ud_edge_permutation(
        &self,
        permutation: u16,
        phase_2_mov: usize,
    ) -> u16 {
        debug_assert!((permutation as usize) < NUM_UD_EDGE_PERMUTATIONS);
        debug_assert!(phase_2_mov < NUM_MOVES_PHASE_2);
        self.ud_edge_permutation_table[(permutation as usize) * NUM_MOVES_PHASE_2 + phase_2_mov]
    }

    pub(crate) fn symmetry_conjugate_ud_edge_permutation(
        &self,
        permutation: u16,
        d4h_symmetry_idx: u8,
    ) -> u16 {
        debug_assert!((permutation as usize) < NUM_UD_EDGE_PERMUTATIONS);
        debug_assert!((d4h_symmetry_idx as usize) < CubeSymmetry::ORDER_D4H_SUBGROUP);
        self.conj_sym_ud_edge_permutation_table[(permutation as usize)
            * CubeSymmetry::ORDER_D4H_SUBGROUP
            + (d4h_symmetry_idx as usize)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This is a very crude test, but it ensures that there are no arithmetic errors and that no
    /// debug assertions are triggered.
    #[test]
    fn init_move_table() {
        MoveTable::new();
    }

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
            assert_eq!(ud_edge_perm as u16, combined_ud_edge_perm);
            for phase_2_mov in 0..NUM_MOVES_PHASE_2 {
                let mov = phase_2_move_to_phase_1_move_index(phase_2_mov);
                let new_ud_edge_perm = move_table
                    .apply_phase_2_move_ud_edge_permutation(ud_edge_perm as u16, phase_2_mov);
                let new_u_edge_perm =
                    move_table.apply_move_u_edge_permutation(u_edge_perm, mov) as u16;
                let new_d_edge_perm =
                    move_table.apply_move_d_edge_permutation(d_edge_perm, mov) as u16;
                let new_combined_ud_edge_perm =
                    move_table.combine_u_and_d_edge_permutation(new_u_edge_perm, new_d_edge_perm);
                dbg!(edges, mov);
                assert_eq!(new_ud_edge_perm, new_combined_ud_edge_perm);
            }
        }
    }
}
