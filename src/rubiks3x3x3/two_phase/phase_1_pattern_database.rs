use {
    crate::{
        groups::{CubeSymmetry, Orientation},
        rubiks3x3x3::{
            Edges, Rubiks3x3x3, index_mappings,
            two_phase::{self, MoveTable},
        },
        utils::serialization,
    },
    std::{
        array,
        io::{self, Read, Write},
        sync::Arc,
    },
};

mod conjugate_corner_orientation_table;
use conjugate_corner_orientation_table::ConjugateCornerOrientationTable;

mod flipslice_symmetry_reduction_table;
use flipslice_symmetry_reduction_table::{FlipsliceSymmetryReductionTable, SymmetryReduction};

// TODO: Play around with this some more
/// The integer type that the table entries are packed into.
///
/// This may be any unsigned integer.
/// On the machine tested, u16, u32 and u64 seem to perform similarly well.
type UintPacked = u32;

const ENTRIES_PER_INT: usize = (UintPacked::BITS / 4) as usize;
const UNINITIALIZED: usize = 0b1111;

/// The phase 1 index of the solved/identity configuration of the Rubik's Cube.
const SOLVED_INDEX: usize = 0;

/// From this depth on, search backwards instead of forwards.
/// This constant is empirically chosen as the value that minimizes initialization time.
const BACKWARDS_INIT_DEPTH: usize = 10;

// The phase 1 pattern database is public for benchmarking purposes.
#[doc(hidden)]
/// Pattern database for phase 1 of the two-phase solver.
#[derive(Clone, Debug)]
pub struct Phase1PatternDatabase {
    symmetry_reduction_table: FlipsliceSymmetryReductionTable,
    conj_co_table: ConjugateCornerOrientationTable,
    table: Arc<[UintPacked]>,
}

fn flipslice_symmetry_bitarrays(
    symmetry_reduction_table: &FlipsliceSymmetryReductionTable,
) -> Vec<u16> {
    let d4h_symmetries = CubeSymmetry::d4h_subgroup();
    let mut edges = Edges::IDENTITY;
    let mut flipslice_symmetries: Vec<u16> =
        vec![0; flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES];
    for symmetry_class in 0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES {
        let representant = symmetry_reduction_table.representant(symmetry_class);

        let e_edge_permutation = representant / two_phase::NUM_EDGE_ORIENTATIONS;
        edges.set_e_edge_permutation_index(
            e_edge_permutation * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
        );
        let edge_orientation = representant % two_phase::NUM_EDGE_ORIENTATIONS;
        edges.orientation = Orientation::from_index(edge_orientation);

        for (sym_idx, sym) in d4h_symmetries.iter().enumerate() {
            let sym_cube = Rubiks3x3x3::from_symmetry(*sym).edges;
            let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).edges;
            let conj_cube = sym_cube * edges * sym_cube_inv;

            let new_e_edge_permutation = conj_cube.get_e_edge_permutation_index()
                / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
            let new_edge_orientation = conj_cube.orientation.to_index();
            if (new_e_edge_permutation == e_edge_permutation)
                && (new_edge_orientation == edge_orientation)
            {
                flipslice_symmetries[symmetry_class] |= 1 << sym_idx;
            }
        }
    }
    flipslice_symmetries
}

fn get_reductions(
    symmetry_reduction_table: &FlipsliceSymmetryReductionTable,
    move_table: &MoveTable,
    flipslice_class: usize,
) -> [SymmetryReduction; two_phase::NUM_MOVES_PHASE_1] {
    let representant = symmetry_reduction_table.representant(flipslice_class);
    let e_edge_permutation = representant / two_phase::NUM_EDGE_ORIENTATIONS;
    let edge_orientation = representant % two_phase::NUM_EDGE_ORIENTATIONS;

    array::from_fn(|mov| {
        let new_edge_orientation = move_table.apply_move_edge_orientation(edge_orientation, mov);
        let new_e_edge_permutation = move_table.apply_move_e_edge_permutation(
            e_edge_permutation * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
            mov,
        ) / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
        let new_flipslice_idx =
            new_e_edge_permutation * two_phase::NUM_EDGE_ORIENTATIONS + new_edge_orientation;
        symmetry_reduction_table.reduce(new_flipslice_idx)
    })
}

impl Phase1PatternDatabase {
    const COUNT: usize = flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
        * two_phase::NUM_CORNER_ORIENTATIONS;

    const LEN: usize = Self::COUNT.div_ceil(ENTRIES_PER_INT);

    /// Create a new [`Phase1PatternDatabase`] instance.
    ///
    /// This is a very expensive operation.
    /// If you have another instance of [`Phase1PatternDatabase`] available, you should use that
    /// instead or create a clone of it (which is cheap).
    #[must_use]
    pub fn new(move_table: &MoveTable) -> Self {
        // Creating the phase 1 pattern database is a very expensive operation.
        // This function uses many small tricks and optimizations thereby reducing that cost
        // drastically.

        // Initialize auxiliary tables
        let symmetry_reduction_table = FlipsliceSymmetryReductionTable::new();
        let flipslice_symmetries_bitarrays =
            flipslice_symmetry_bitarrays(&symmetry_reduction_table);
        let conj_co_table = ConjugateCornerOrientationTable::new();

        let mut table = vec![UintPacked::MAX; Self::LEN];

        Self::set_distance(&mut table, SOLVED_INDEX, 0);

        // There is only a single distance 1 position. We can hardcode it and avoid the depth 1
        // search.
        Self::set_distance(&mut table, 46_623_258, 1);

        // Breadth-first search to initialize all entries up to BACKWARDS_INIT_DEPTH.
        for depth in 2..BACKWARDS_INIT_DEPTH {
            let mut idx: usize = 0;
            for flipslice_class in
                0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
            {
                let reductions =
                    get_reductions(&symmetry_reduction_table, move_table, flipslice_class);
                let mut corner_orientation = 0;
                while corner_orientation < two_phase::NUM_CORNER_ORIENTATIONS {
                    // When many entries are still uninitialized, we can skip past multiple entries
                    // at once and achieve a drastic speedup.
                    if (idx % ENTRIES_PER_INT == 0)
                        && (corner_orientation + ENTRIES_PER_INT
                            < two_phase::NUM_CORNER_ORIENTATIONS)
                        && (table[idx / ENTRIES_PER_INT] == UintPacked::MAX)
                    {
                        corner_orientation += ENTRIES_PER_INT;
                        idx += ENTRIES_PER_INT;
                        continue;
                    }

                    if Self::get_distance(&table, idx) == depth - 1 {
                        // TODO: Use symmetries to skip past uninteresting moves?
                        for mov in 0..two_phase::NUM_MOVES_PHASE_1 {
                            let new_flipslice_class = reductions[mov].class();
                            let new_corner_orientation = {
                                let co = move_table
                                    .apply_move_corner_orientation(corner_orientation, mov);
                                conj_co_table.conjugate(co, reductions[mov].d4h_symmetry_index())
                            };
                            let new_idx = new_flipslice_class * two_phase::NUM_CORNER_ORIENTATIONS
                                + new_corner_orientation;
                            if Self::get_distance(&table, new_idx) == UNINITIALIZED {
                                Self::set_distance(&mut table, new_idx, depth);
                                let mut symmetries =
                                    flipslice_symmetries_bitarrays[new_flipslice_class];
                                // For symmetric configurations, multiple moves act on the
                                // flipslice_class in the same way.
                                // However, the moves typically don't act on corner orientations in
                                // the same way.
                                // Therefore, we need to initialize all the corner orientations
                                // that are not invariant under the symmetries of the current
                                // flipslice_class.

                                // Every configuration of the cube has the identity symmetry.
                                symmetries >>= 1;
                                let mut d4h_sym_idx = 1;
                                while symmetries != 0 {
                                    if symmetries & 1 == 1 {
                                        let sym_corner_orientation = conj_co_table
                                            .conjugate(new_corner_orientation, d4h_sym_idx);
                                        let sym_idx = new_flipslice_class
                                            * two_phase::NUM_CORNER_ORIENTATIONS
                                            + sym_corner_orientation;
                                        if Self::get_distance(&table, sym_idx) == UNINITIALIZED {
                                            Self::set_distance(&mut table, sym_idx, depth);
                                        }
                                    }
                                    symmetries >>= 1;
                                    d4h_sym_idx += 1;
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
        for depth in BACKWARDS_INIT_DEPTH..two_phase::MAX_PHASE_1_LENGTH {
            let mut idx: usize = 0;
            for flipslice_class in
                0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
            {
                let reductions =
                    get_reductions(&symmetry_reduction_table, move_table, flipslice_class);
                for corner_orientation in 0..two_phase::NUM_CORNER_ORIENTATIONS {
                    if Self::get_distance(&table, idx) == UNINITIALIZED {
                        let mut init = false;
                        for mov in 0..two_phase::NUM_MOVES_PHASE_1 {
                            let new_corner_orientation = {
                                let co = move_table
                                    .apply_move_corner_orientation(corner_orientation, mov);
                                conj_co_table.conjugate(co, reductions[mov].d4h_symmetry_index())
                            };
                            let new_idx = reductions[mov].class()
                                * two_phase::NUM_CORNER_ORIENTATIONS
                                + new_corner_orientation;
                            if Self::get_distance(&table, new_idx) == depth - 1 {
                                Self::set_distance(&mut table, idx, depth);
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
                            Self::set_distance(&mut table, idx, two_phase::MAX_PHASE_1_LENGTH);
                        }
                    }
                    idx += 1;
                }
            }
        }

        Self {
            symmetry_reduction_table,
            conj_co_table,
            table: Arc::from(table),
        }
    }

    pub(crate) fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            symmetry_reduction_table: FlipsliceSymmetryReductionTable::deserialize(reader)?,
            conj_co_table: ConjugateCornerOrientationTable::deserialize(reader)?,
            table: Arc::from(serialization::deserialize_table(Self::LEN, reader)?),
        })
    }

    pub(crate) fn serialize<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        self.symmetry_reduction_table.serialize(writer)?;
        self.conj_co_table.serialize(writer)?;
        serialization::serialize_table(&self.table, writer)?;
        Ok(())
    }

    #[allow(clippy::allow_attributes, clippy::unnecessary_cast)]
    fn get_distance(table: &[UintPacked], idx: usize) -> usize {
        debug_assert!(idx < Self::COUNT);
        ((table[idx / ENTRIES_PER_INT] >> ((idx % ENTRIES_PER_INT) * 4)) & 0b1111) as usize
    }

    #[allow(clippy::allow_attributes, clippy::unnecessary_cast)]
    fn set_distance(table: &mut [UintPacked], idx: usize, value: usize) {
        debug_assert!(idx < Self::COUNT);
        debug_assert!(value <= two_phase::MAX_PHASE_1_LENGTH);
        let shift = (idx % ENTRIES_PER_INT) * 4;
        let base = idx / ENTRIES_PER_INT;
        table[base] &= !((0b1111 as UintPacked) << shift) & UintPacked::MAX;
        table[base] |= (value as UintPacked) << shift;
    }

    fn coords_to_index(
        &self,
        corner_orientation: usize,
        edge_orientation: usize,
        e_edge_permutation: usize,
    ) -> usize {
        debug_assert!(corner_orientation < two_phase::NUM_CORNER_ORIENTATIONS);
        debug_assert!(edge_orientation < two_phase::NUM_EDGE_ORIENTATIONS);
        debug_assert!(e_edge_permutation < index_mappings::NUM_E_EDGE_PERMUTATIONS);

        let flipslice = (e_edge_permutation / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2)
            * two_phase::NUM_EDGE_ORIENTATIONS
            + edge_orientation;
        let sym_reduction = self.symmetry_reduction_table.reduce(flipslice);
        let conj_corner_orientation = self
            .conj_co_table
            .conjugate(corner_orientation, sym_reduction.d4h_symmetry_index());
        sym_reduction.class() * two_phase::NUM_CORNER_ORIENTATIONS + conj_corner_orientation
    }

    pub(crate) fn distance(
        &self,
        corner_orientation: usize,
        edge_orientation: usize,
        e_edge_permutation: usize,
    ) -> usize {
        let index = self.coords_to_index(corner_orientation, edge_orientation, e_edge_permutation);
        Self::get_distance(&self.table, index)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use {super::*, std::sync::LazyLock};

    /// Initialization of the pattern database takes a long time.
    /// We use a single global instance for testing.
    pub static INSTANCE: LazyLock<Phase1PatternDatabase> =
        LazyLock::new(|| Phase1PatternDatabase::new(&MoveTable::new()));

    #[test]
    fn index_0_is_solved() {
        let solved = Rubiks3x3x3::IDENTITY;
        let corner_orientation = solved.corners.orientation.to_index();
        assert_eq!(corner_orientation, 0);
        let edge_orientation = solved.edges.orientation.to_index();
        assert_eq!(edge_orientation, 0);
        let e_edge_permutation = solved.edges.get_e_edge_permutation_index();
        assert_eq!(e_edge_permutation, 0);
        let index =
            INSTANCE.coords_to_index(corner_orientation, edge_orientation, e_edge_permutation);
        assert_eq!(index, 0);
    }

    #[test]
    fn solved_state_at_distance_0() {
        assert_eq!(INSTANCE.distance(0, 0, 0), 0);
    }

    #[test]
    fn distribution() {
        // Data taken from https://kociemba.org/math/distribution.htm
        // Accessed 2025-08-06
        const EXPECTED_DISTRIBUTION: [usize; two_phase::MAX_PHASE_1_LENGTH + 1] = [
            1, 1, 5, 44, 487, 5841, 68_364, 776_568, 7_950_748, 52_098_876, 76_236_234, 3_771_112,
            129,
        ];

        let pattern_db = &INSTANCE;

        let mut actual_distribution = [0; two_phase::MAX_PHASE_1_LENGTH + 1];
        for idx in 0..Phase1PatternDatabase::COUNT {
            let distance = Phase1PatternDatabase::get_distance(&pattern_db.table, idx);
            actual_distribution[distance] += 1;
        }

        assert_eq!(actual_distribution, EXPECTED_DISTRIBUTION);
    }
}
