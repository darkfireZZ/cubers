use {
    crate::{
        groups::{Orientation, Permutation},
        rubiks3x3x3::{
            Corners, Edges,
            index_mappings::{
                // TODO: Don't import these constants
                NUM_D_EDGE_PERMUTATIONS,
                NUM_E_EDGE_PERMUTATIONS,
                NUM_U_EDGE_PERMUTATIONS,
                NUM_UD_EDGE_PERMUTATIONS,
            },
            two_phase,
        },
        utils::serialization,
    },
    std::{
        io::{self, Read, Write},
        sync::Arc,
    },
};

// The phase 2 pattern database is public for benchmarking purposes.
#[doc(hidden)]
/// Stores precomputed move transitions of a 3x3x3 Rubik's Cube for the two-phase solver.
///
/// By computing the results of each move on each state of the cube in advance, solvers can be sped
/// up immensely.
#[derive(Clone, Debug)]
pub struct MoveTable {
    corner_orientation_table: Arc<[u16]>,
    edge_orientation_table: Arc<[u16]>,
    e_edge_permutation_table: Arc<[u16]>,
    u_edge_permutation_table: Arc<[u16]>,
    d_edge_permutation_table: Arc<[u16]>,
    ud_edge_permutation_table: Arc<[u16]>,
    corner_permutation_table: Arc<[u16]>,
}

impl MoveTable {
    const CORNER_ORIENTATION_LEN: usize =
        two_phase::NUM_CORNER_ORIENTATIONS * two_phase::NUM_MOVES_PHASE_1;
    const EDGE_ORIENTATION_LEN: usize =
        two_phase::NUM_EDGE_ORIENTATIONS * two_phase::NUM_MOVES_PHASE_1;
    const E_EDGE_PERMUTATION_LEN: usize = NUM_E_EDGE_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1;
    const U_EDGE_PERMUTATION_LEN: usize = NUM_U_EDGE_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1;
    const D_EDGE_PERMUTATION_LEN: usize = NUM_D_EDGE_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1;
    const UD_EDGE_PERMUTATION_LEN: usize = NUM_UD_EDGE_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_2;
    const CORNER_PERMUTATION_LEN: usize =
        two_phase::NUM_CORNER_PERMUTATIONS * two_phase::NUM_MOVES_PHASE_1;

    /// Create a new [`MoveTable`].
    #[expect(clippy::new_without_default)]
    #[must_use]
    pub fn new() -> Self {
        let mut corners = Corners::IDENTITY;
        let mut corner_orientation_table = vec![0; Self::CORNER_ORIENTATION_LEN];
        for orientation in 0..two_phase::NUM_CORNER_ORIENTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                corners.orientation = Orientation::from_index(orientation);
                corners *= two_phase::MOVES_PHASE_1[move_idx].corners;
                corner_orientation_table[orientation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    corners.orientation.to_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut edge_orientation_table = vec![0; Self::EDGE_ORIENTATION_LEN];
        for orientation in 0..two_phase::NUM_EDGE_ORIENTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                edges.orientation = Orientation::from_index(orientation);
                edges *= two_phase::MOVES_PHASE_1[move_idx].edges;
                edge_orientation_table[orientation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    edges.orientation.to_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut e_edge_permutation_table = vec![0; Self::E_EDGE_PERMUTATION_LEN];
        for permutation in 0..NUM_E_EDGE_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                edges.set_e_edge_permutation_index(permutation);
                edges *= two_phase::MOVES_PHASE_1[move_idx].edges;
                e_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    edges.get_e_edge_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut u_edge_permutation_table = vec![0; Self::U_EDGE_PERMUTATION_LEN];
        for permutation in 0..NUM_U_EDGE_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                edges.set_u_edge_permutation_index(permutation);
                edges *= two_phase::MOVES_PHASE_1[move_idx].edges;
                u_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    edges.get_u_edge_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut d_edge_permutation_table = vec![0; Self::D_EDGE_PERMUTATION_LEN];
        for permutation in 0..NUM_D_EDGE_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                edges.set_d_edge_permutation_index(permutation);
                edges *= two_phase::MOVES_PHASE_1[move_idx].edges;
                d_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    edges.get_d_edge_permutation_index() as u16;
            }
        }

        let mut edges = Edges::IDENTITY;
        let mut ud_edge_permutation_table = vec![0; Self::UD_EDGE_PERMUTATION_LEN];
        for permutation in 0..NUM_UD_EDGE_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_2 {
                edges.set_ud_edge_permutation_index(permutation);
                edges *= two_phase::MOVES_PHASE_2[move_idx].edges;
                ud_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_2 + move_idx] =
                    edges.get_ud_edge_permutation_index() as u16;
            }
        }

        let mut corners = Corners::IDENTITY;
        let mut corner_permutation_table = vec![0; Self::CORNER_PERMUTATION_LEN];
        for permutation in 0..two_phase::NUM_CORNER_PERMUTATIONS {
            for move_idx in 0..two_phase::NUM_MOVES_PHASE_1 {
                corners.permutation = Permutation::from_index(permutation);
                corners *= two_phase::MOVES_PHASE_1[move_idx].corners;
                corner_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + move_idx] =
                    corners.permutation.to_index() as u16;
            }
        }

        Self {
            corner_orientation_table: Arc::from(corner_orientation_table),
            edge_orientation_table: Arc::from(edge_orientation_table),
            e_edge_permutation_table: Arc::from(e_edge_permutation_table),
            u_edge_permutation_table: Arc::from(u_edge_permutation_table),
            d_edge_permutation_table: Arc::from(d_edge_permutation_table),
            ud_edge_permutation_table: Arc::from(ud_edge_permutation_table),
            corner_permutation_table: Arc::from(corner_permutation_table),
        }
    }

    pub(crate) fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            corner_orientation_table: Arc::from(serialization::deserialize_table(
                Self::CORNER_ORIENTATION_LEN,
                reader,
            )?),
            edge_orientation_table: Arc::from(serialization::deserialize_table(
                Self::EDGE_ORIENTATION_LEN,
                reader,
            )?),
            e_edge_permutation_table: Arc::from(serialization::deserialize_table(
                Self::E_EDGE_PERMUTATION_LEN,
                reader,
            )?),
            u_edge_permutation_table: Arc::from(serialization::deserialize_table(
                Self::U_EDGE_PERMUTATION_LEN,
                reader,
            )?),
            d_edge_permutation_table: Arc::from(serialization::deserialize_table(
                Self::D_EDGE_PERMUTATION_LEN,
                reader,
            )?),
            ud_edge_permutation_table: Arc::from(serialization::deserialize_table(
                Self::UD_EDGE_PERMUTATION_LEN,
                reader,
            )?),
            corner_permutation_table: Arc::from(serialization::deserialize_table(
                Self::CORNER_PERMUTATION_LEN,
                reader,
            )?),
        })
    }

    pub(crate) fn serialize<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        serialization::serialize_table(&self.corner_orientation_table, writer)?;
        serialization::serialize_table(&self.edge_orientation_table, writer)?;
        serialization::serialize_table(&self.e_edge_permutation_table, writer)?;
        serialization::serialize_table(&self.u_edge_permutation_table, writer)?;
        serialization::serialize_table(&self.d_edge_permutation_table, writer)?;
        serialization::serialize_table(&self.ud_edge_permutation_table, writer)?;
        serialization::serialize_table(&self.corner_permutation_table, writer)?;
        Ok(())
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

    pub(crate) fn apply_move_u_edge_permutation(&self, permutation: usize, mov: usize) -> usize {
        debug_assert!(permutation < NUM_U_EDGE_PERMUTATIONS);
        debug_assert!(mov < two_phase::NUM_MOVES_PHASE_1);
        self.u_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + mov] as usize
    }

    pub(crate) fn apply_move_d_edge_permutation(&self, permutation: usize, mov: usize) -> usize {
        debug_assert!(permutation < NUM_D_EDGE_PERMUTATIONS);
        debug_assert!(mov < two_phase::NUM_MOVES_PHASE_1);
        self.d_edge_permutation_table[permutation * two_phase::NUM_MOVES_PHASE_1 + mov] as usize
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
