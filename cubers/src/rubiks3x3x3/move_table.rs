use {
    crate::{
        groups::{Orientation, Permutation},
        rubiks3x3x3::{
            Corners, CubeSymmetry, Edges, MOVES, NUM_CORNER_ORIENTATIONS, NUM_CORNER_PERMUTATIONS,
            NUM_EDGE_ORIENTATIONS, NUM_MOVES, Rubiks3x3x3,
            index_mappings::{
                NUM_D_EDGE_PERMUTATIONS, NUM_E_EDGE_PERMUTATIONS, NUM_U_EDGE_PERMUTATIONS,
                NUM_UD_EDGE_PERMUTATIONS,
            },
        },
    },
    std::sync::Arc,
};

const NUM_MOVES_PHASE_2: usize = 10;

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
    conj_sym_move_table: Arc<[u8]>,
    conj_sym_corner_orientation_table: Arc<[u16]>,
    conj_sym_ud_edge_permutation_table: Arc<[u16]>,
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
        let mut corner_orientation_table =
            Arc::new_uninit_slice(NUM_CORNER_ORIENTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut corner_orientation_table).expect("no other references");
        for orientation in 0..NUM_CORNER_ORIENTATIONS {
            for move_idx in 0..NUM_MOVES {
                corners.orientation = Orientation::from_index(orientation);
                corners *= MOVES[move_idx].corners;
                inner_table[orientation * NUM_MOVES + move_idx]
                    .write(corners.orientation.to_index() as u16);
            }
        }
        let corner_orientation_table = unsafe { corner_orientation_table.assume_init() };

        let mut edges = Edges::IDENTITY;
        let mut edge_orientation_table = Arc::new_uninit_slice(NUM_EDGE_ORIENTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut edge_orientation_table).expect("no other references");
        for orientation in 0..NUM_EDGE_ORIENTATIONS {
            for move_idx in 0..NUM_MOVES {
                edges.orientation = Orientation::from_index(orientation);
                edges *= MOVES[move_idx].edges;
                inner_table[orientation * NUM_MOVES + move_idx]
                    .write(edges.orientation.to_index() as u16);
            }
        }
        let edge_orientation_table = unsafe { edge_orientation_table.assume_init() };

        let mut edges = Edges::IDENTITY;
        let mut e_edge_permutation_table =
            Arc::new_uninit_slice(NUM_E_EDGE_PERMUTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut e_edge_permutation_table).expect("no other references");
        for permutation in 0..NUM_E_EDGE_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                edges.set_e_slice_permutation_index(permutation);
                edges *= MOVES[move_idx].edges;
                inner_table[permutation * NUM_MOVES + move_idx]
                    .write(edges.get_e_slice_permutation_index() as u16);
            }
        }
        let e_edge_permutation_table = unsafe { e_edge_permutation_table.assume_init() };

        let mut edges = Edges::IDENTITY;
        let mut u_edge_permutation_table =
            Arc::new_uninit_slice(NUM_U_EDGE_PERMUTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut u_edge_permutation_table).expect("no other references");
        for permutation in 0..NUM_U_EDGE_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                edges.set_u_edge_permutation_index(permutation);
                edges *= MOVES[move_idx].edges;
                inner_table[permutation * NUM_MOVES + move_idx]
                    .write(edges.get_u_edge_permutation_index() as u16);
            }
        }
        let u_edge_permutation_table = unsafe { u_edge_permutation_table.assume_init() };

        let mut edges = Edges::IDENTITY;
        let mut d_edge_permutation_table =
            Arc::new_uninit_slice(NUM_D_EDGE_PERMUTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut d_edge_permutation_table).expect("no other references");
        for permutation in 0..NUM_D_EDGE_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                edges.set_d_edge_permutation_index(permutation);
                edges *= MOVES[move_idx].edges;
                inner_table[permutation * NUM_MOVES + move_idx]
                    .write(edges.get_d_edge_permutation_index() as u16);
            }
        }
        let d_edge_permutation_table = unsafe { d_edge_permutation_table.assume_init() };

        let mut edges = Edges::IDENTITY;
        let mut ud_edge_permutation_table =
            Arc::new_uninit_slice(NUM_UD_EDGE_PERMUTATIONS * NUM_MOVES);
        let inner_table =
            Arc::get_mut(&mut ud_edge_permutation_table).expect("no other references");
        for permutation in 0..NUM_UD_EDGE_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES_PHASE_2 {
                edges.set_ud_edge_permutation_index(permutation);
                edges *= moves_phase_2[move_idx].edges;
                inner_table[permutation * NUM_MOVES_PHASE_2 + move_idx]
                    .write(edges.get_ud_edge_permutation_index() as u16);
            }
        }
        let ud_edge_permutation_table = unsafe { ud_edge_permutation_table.assume_init() };

        // TODO: restrict this to phase 2 moves?
        let mut corners = Corners::IDENTITY;
        let mut corner_permutation_table =
            Arc::new_uninit_slice(NUM_CORNER_PERMUTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut corner_permutation_table).expect("no other references");
        for permutation in 0..NUM_CORNER_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                corners.permutation = Permutation::from_index(permutation);
                corners *= MOVES[move_idx].corners;
                inner_table[permutation * NUM_MOVES + move_idx]
                    .write(corners.permutation.to_index() as u16);
            }
        }
        let corner_permutation_table = unsafe { corner_permutation_table.assume_init() };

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

        let mut corners = Corners::IDENTITY;
        let mut conj_sym_corner_orientation_table =
            Arc::new_uninit_slice(NUM_CORNER_ORIENTATIONS * CubeSymmetry::ORDER_D4H_SUBGROUP);
        let inner_table =
            Arc::get_mut(&mut conj_sym_corner_orientation_table).expect("no other references");
        for co_idx in 0..NUM_CORNER_ORIENTATIONS {
            corners.orientation = Orientation::from_index(co_idx);
            for sym_idx in 0..CubeSymmetry::ORDER_D4H_SUBGROUP {
                let sym = d4h_subgroup[sym_idx];
                let sym_cube = Rubiks3x3x3::from_symmetry(sym).corners;
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).corners;
                let conj_cube = sym_cube * corners * sym_cube_inv;
                inner_table[co_idx * CubeSymmetry::ORDER_D4H_SUBGROUP + sym_idx]
                    .write(conj_cube.orientation.to_index() as u16);
            }
        }
        let conj_sym_corner_orientation_table =
            unsafe { conj_sym_corner_orientation_table.assume_init() };

        let mut edges = Edges::IDENTITY;
        let mut conj_sym_ud_edge_permutation_table =
            Arc::new_uninit_slice(NUM_UD_EDGE_PERMUTATIONS * CubeSymmetry::ORDER_D4H_SUBGROUP);
        let inner_table =
            Arc::get_mut(&mut conj_sym_ud_edge_permutation_table).expect("no other references");
        for ud_edge_perm_idx in 0..NUM_UD_EDGE_PERMUTATIONS {
            edges.set_ud_edge_permutation_index(ud_edge_perm_idx);
            for sym_idx in 0..CubeSymmetry::ORDER_D4H_SUBGROUP {
                let sym = d4h_subgroup[sym_idx];
                let sym_cube = Rubiks3x3x3::from_symmetry(sym).edges;
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).edges;
                let conj_cube = sym_cube * edges * sym_cube_inv;
                inner_table[ud_edge_perm_idx * CubeSymmetry::ORDER_D4H_SUBGROUP + sym_idx]
                    .write(conj_cube.get_ud_edge_permutation_index() as u16);
            }
        }
        let conj_sym_ud_edge_permutation_table =
            unsafe { conj_sym_ud_edge_permutation_table.assume_init() };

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
        }
    }

    // TODO
    /*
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
    */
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
}
