use {
    crate::{
        groups::{CubeSymmetry, Permutation},
        rubiks3x3x3::{
            Rubiks3x3x3, index_mappings,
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

mod conjugate_ud_edge_permutation_table;
use conjugate_ud_edge_permutation_table::ConjugateUdEdgePermutationTable;

mod corner_permutation_symmetry_reduction_table;
use corner_permutation_symmetry_reduction_table::{
    CornerPermutationSymmetryReductionTable, SymmetryReduction,
};

mod corner_e_slice_pattern_database;
use corner_e_slice_pattern_database::CornerSlicePatternDatabase;

// TODO: Play around with this some more.
/// The integer type that the table entries are packed into.
///
/// This may be any unsigned integer.
/// On the machine tested, u64 gives the best performance.
type UintPacked = u64;

const ENTRIES_PER_INT: usize = (UintPacked::BITS / 4) as usize;
const UNINITIALIZED: usize = 0b1111;

/// The phase 2 index of the solved/identity configuration of the Rubik's Cube.
const SOLVED_INDEX: usize = 0;

// The phase 2 pattern database is public for benchmarking purposes.
#[doc(hidden)]
/// Pattern database for phase 2 of the two-phase solver.
#[derive(Clone, Debug)]
pub struct Phase2PatternDatabase {
    symmetry_reduction_table: CornerPermutationSymmetryReductionTable,
    conj_ud_edge_perm_table: ConjugateUdEdgePermutationTable,
    corner_e_slice_pattern_db: CornerSlicePatternDatabase,
    table: Arc<[UintPacked]>,
}

fn corner_permutation_symmetry_bitarrays(
    symmetry_reduction_table: &CornerPermutationSymmetryReductionTable,
) -> Vec<u16> {
    let d4h_symmetries = CubeSymmetry::d4h_subgroup();
    let mut cube = Rubiks3x3x3::IDENTITY;
    let mut corner_permutation_symmetries: Vec<u16> = vec![
            0;
            corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES
        ];
    for symmetry_class in
        0..corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES
    {
        let representant = symmetry_reduction_table.representant(symmetry_class);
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
    corner_permutation_symmetries
}

fn get_reductions(
    symmetry_reduction_table: &CornerPermutationSymmetryReductionTable,
    move_table: &MoveTable,
    corner_permutation_class: usize,
) -> [SymmetryReduction; two_phase::NUM_MOVES_PHASE_2] {
    let representant = symmetry_reduction_table.representant(corner_permutation_class);
    array::from_fn(|mov| {
        let new_corner_permutation =
            move_table.apply_phase_2_move_corner_permutation(representant, mov);
        symmetry_reduction_table.reduce(new_corner_permutation)
    })
}

impl Phase2PatternDatabase {
    const COUNT: usize =
        corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES
            * index_mappings::NUM_UD_EDGE_PERMUTATIONS;

    const LEN: usize = Self::COUNT.div_ceil(ENTRIES_PER_INT);

    /// Create a new [`Phase2PatternDatabase`] instance.
    ///
    /// This is a very expensive operation.
    /// If you have another instance of [`Phase2PatternDatabase`] available, you should use that
    /// instead or create a clone of it (which is cheap).
    #[must_use]
    pub fn new(move_table: &MoveTable) -> Self {
        // Initialize auxiliary tables
        let symmetry_reduction_table = CornerPermutationSymmetryReductionTable::new();
        let corner_perm_symmetries_bitarrays =
            corner_permutation_symmetry_bitarrays(&symmetry_reduction_table);
        let conj_ud_edge_perm_table = ConjugateUdEdgePermutationTable::new();

        let mut table = vec![UintPacked::MAX; Self::LEN];

        Self::set_distance(&mut table, SOLVED_INDEX, 0);

        // Breadth-first initialization up to LIMIT_PHASE_2_LENGTH
        for depth in 1..=two_phase::LIMIT_PHASE_2_LENGTH {
            let mut idx = 0;
            for corner_permutation_class in
                0..corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES
            {
                let reductions =
                    get_reductions(&symmetry_reduction_table, move_table, corner_permutation_class);
                let mut ud_edge_permutation = 0;
                while ud_edge_permutation < index_mappings::NUM_UD_EDGE_PERMUTATIONS {
                    // When many entries are still uninitialized, we can skip past multiple entries
                    // at once and achieve a drastic speedup.
                    if (idx % ENTRIES_PER_INT == 0)
                        && (ud_edge_permutation + ENTRIES_PER_INT
                            < index_mappings::NUM_UD_EDGE_PERMUTATIONS)
                        && (table[idx / ENTRIES_PER_INT] == UintPacked::MAX)
                    {
                        ud_edge_permutation += ENTRIES_PER_INT;
                        idx += ENTRIES_PER_INT;
                        continue;
                    }

                    if Self::get_distance(&table, idx) == depth - 1 {
                        for mov in 0..two_phase::NUM_MOVES_PHASE_2 {
                            let new_corner_permutation_class = reductions[mov].class();
                            let new_ud_edge_permutation = {
                                let perm = move_table
                                    .apply_phase_2_move_ud_edge_permutation(ud_edge_permutation, mov);
                                conj_ud_edge_perm_table.conjugate(perm, reductions[mov].d4h_symmetry_index())
                            };
                            let new_idx =
                                new_corner_permutation_class * index_mappings::NUM_UD_EDGE_PERMUTATIONS
                                    + new_ud_edge_permutation;
                            if Self::get_distance(&table, new_idx) == UNINITIALIZED {
                                Self::set_distance(&mut table, new_idx, depth);
                                let mut symmetries = corner_perm_symmetries_bitarrays[new_corner_permutation_class];
                                // For symmetric configurations, multiple moves act on the
                                // corner permutation class in the same way.
                                // However, the moves typically don't act on UD-edge permutations in
                                // the same way.
                                // Therefore, we need to initialize all the UD-edge permutations
                                // that are not invariant under the symmetries of the current
                                // corner permutation class.

                                // Every configuration of the cube has the identity symmetry.
                                symmetries >>= 1;
                                let mut d4h_sym_idx = 1;
                                while symmetries != 0 {
                                    if symmetries & 1 == 1 {
                                        let sym_ud_edge_permutation = conj_ud_edge_perm_table
                                            .conjugate(
                                                new_ud_edge_permutation,
                                                d4h_sym_idx,
                                            );
                                        let sym_idx = new_corner_permutation_class
                                            * index_mappings::NUM_UD_EDGE_PERMUTATIONS
                                            + sym_ud_edge_permutation;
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
                    ud_edge_permutation += 1;
                }
            }
        }

        Self {
            symmetry_reduction_table,
            conj_ud_edge_perm_table,
            corner_e_slice_pattern_db: CornerSlicePatternDatabase::new(move_table),
            table: Arc::from(table),
        }
    }

    pub(crate) fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            symmetry_reduction_table: CornerPermutationSymmetryReductionTable::deserialize(reader)?,
            conj_ud_edge_perm_table: ConjugateUdEdgePermutationTable::deserialize(reader)?,
            corner_e_slice_pattern_db: CornerSlicePatternDatabase::deserialize(reader)?,
            table: Arc::from(serialization::deserialize_table(Self::LEN, reader)?),
        })
    }

    pub(crate) fn serialize<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        self.symmetry_reduction_table.serialize(writer)?;
        self.conj_ud_edge_perm_table.serialize(writer)?;
        self.corner_e_slice_pattern_db.serialize(writer)?;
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
        debug_assert!(value <= two_phase::LIMIT_PHASE_2_LENGTH);
        let shift = (idx % ENTRIES_PER_INT) * 4;
        let base = idx / ENTRIES_PER_INT;
        table[base] &= !((0b1111 as UintPacked) << shift) & UintPacked::MAX;
        table[base] |= (value as UintPacked) << shift;
    }

    fn coords_to_index(&self, corner_permutation: usize, ud_edge_permutation: usize) -> usize {
        debug_assert!(corner_permutation < two_phase::NUM_CORNER_PERMUTATIONS);
        debug_assert!(ud_edge_permutation < index_mappings::NUM_UD_EDGE_PERMUTATIONS);

        let sym_reduction = self.symmetry_reduction_table.reduce(corner_permutation);
        let conj_ud_edge_permutation = self
            .conj_ud_edge_perm_table
            .conjugate(ud_edge_permutation, sym_reduction.d4h_symmetry_index());
        sym_reduction.class() * index_mappings::NUM_UD_EDGE_PERMUTATIONS + conj_ud_edge_permutation
    }

    pub(crate) fn corner_e_slice_distance(
        &self,
        corner_permutation: usize,
        e_edge_permutation: usize,
    ) -> usize {
        self.corner_e_slice_pattern_db
            .distance(corner_permutation, e_edge_permutation)
    }

    pub(crate) fn distance(&self, corner_permutation: usize, ud_edge_permutation: usize) -> usize {
        let index = self.coords_to_index(corner_permutation, ud_edge_permutation);
        let distance = Self::get_distance(&self.table, index);
        if distance == UNINITIALIZED {
            two_phase::LIMIT_PHASE_2_LENGTH + 1
        } else {
            distance
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use {super::*, std::sync::LazyLock};

    /// Initialization of the pattern database takes a long time.
    /// We use a single global instance for testing.
    pub static INSTANCE: LazyLock<Phase2PatternDatabase> =
        LazyLock::new(|| Phase2PatternDatabase::new(&MoveTable::new()));

    #[test]
    fn index_0_is_solved() {
        let solved = Rubiks3x3x3::IDENTITY;
        let corner_permutation = solved.corners.permutation.to_index();
        assert_eq!(corner_permutation, 0);
        let ud_edge_permutation = solved.edges.get_ud_edge_permutation_index();
        assert_eq!(ud_edge_permutation, 0);
        let index = INSTANCE.coords_to_index(corner_permutation, ud_edge_permutation);
        assert_eq!(index, 0);
    }

    #[test]
    fn solved_state_at_distance_0() {
        assert_eq!(INSTANCE.distance(0, 0), 0);
    }

    #[test]
    fn distribution() {
        // Data taken from https://kociemba.org/math/distribution.htm
        // Accessed 2025-08-06
        const EXPECTED_DISTRIBUTION: [usize; two_phase::MAX_PHASE_2_LENGTH + 1] = [
            1, 3, 10, 52, 285, 1318, 5671, 26_502, 115_467, 470_846, 1_853_056, 6_535_823,
            18_349_792, 32_843_350, 34_118_883, 15_974_563, 1_290_346, 19_777, 15,
        ];

        let pattern_db = &INSTANCE;

        let expected_out_of_distr: usize = EXPECTED_DISTRIBUTION
            .iter()
            .skip(two_phase::LIMIT_PHASE_2_LENGTH + 1)
            .sum();

        let mut actual_distr = [0; two_phase::LIMIT_PHASE_2_LENGTH + 1];
        let mut actual_out_of_distr = 0;
        for idx in 0..Phase2PatternDatabase::COUNT {
            let distance = Phase2PatternDatabase::get_distance(&pattern_db.table, idx);
            if distance == UNINITIALIZED {
                actual_out_of_distr += 1;
            } else {
                actual_distr[distance] += 1;
            }
        }

        assert_eq!(
            actual_distr,
            EXPECTED_DISTRIBUTION[0..=two_phase::LIMIT_PHASE_2_LENGTH]
        );
        assert_eq!(actual_out_of_distr, expected_out_of_distr);
    }
}
