use {
    crate::{
        groups::{CubeSymmetry, Permutation},
        rubiks3x3x3::{
            Rubiks3x3x3, index_mappings,
            two_phase::{self, MoveTable},
        },
        utils::{self, serialization},
    },
    std::{
        io::{self, Read, Write},
        sync::Arc,
    },
};

mod conjugate_ud_edge_permutation_table;
use conjugate_ud_edge_permutation_table::ConjugateUdEdgePermutationTable;

mod corner_permutation_symmetry_reduction_table;
use corner_permutation_symmetry_reduction_table::CornerPermutationSymmetryReductionTable;

mod corner_e_slice_pattern_database;
use corner_e_slice_pattern_database::CornerSlicePatternDatabase;

/// The integer type that the table entries are packed into.
///
/// This may be any unsigned integer.
/// On the machine tested, u64 gives the best performance.
type UintPacked = u64;

const ENTRIES_PER_INT: usize = (UintPacked::BITS / 2) as usize;
const UNINITIALIZED: usize = 0b11;

/// The phase 2 index of the solved/identity configuration of the Rubik's Cube.
const SOLVED_INDEX: usize = 0;

// The phase 2 pattern database is public for benchmarking purposes.
#[doc(hidden)]
/// Pattern database for phase 2 of the two-phase solver.
#[derive(Clone, Debug)]
pub struct Phase2PatternDatabase {
    move_table: MoveTable,
    symmetry_reduction_table: CornerPermutationSymmetryReductionTable,
    conj_ud_edge_perm_table: ConjugateUdEdgePermutationTable,
    corner_e_slice_pattern_db: CornerSlicePatternDatabase,
    table: Arc<[UintPacked]>,
}

// TODO: Optimize performance
// TODO: Cleanup. Make this code more readable
// FIXME: Abstract the bit array away into a new type?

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

        Self::set_distance_mod_3(&mut table, SOLVED_INDEX, 0);

        // Breadth-first initialization up to LIMIT_PHASE_2_LENGTH
        for depth in 1..=two_phase::LIMIT_PHASE_2_LENGTH {
            let prev_depth_mod_3 = (depth + 2) % 3;

            let mut idx = 0;
            for corner_permutation_class in
                0..corner_permutation_symmetry_reduction_table::NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES
            {
                let mut ud_edge_permutation = 0;
                while ud_edge_permutation < index_mappings::NUM_UD_EDGE_PERMUTATIONS {
                    if (idx % ENTRIES_PER_INT == 0)
                        && (ud_edge_permutation + ENTRIES_PER_INT
                            < index_mappings::NUM_UD_EDGE_PERMUTATIONS)
                        && (table[idx / ENTRIES_PER_INT] == UintPacked::MAX)
                    {
                        ud_edge_permutation += ENTRIES_PER_INT;
                        idx += ENTRIES_PER_INT;
                        continue;
                    }

                    if Self::get_distance_mod_3(&table, idx) == prev_depth_mod_3 {
                        let corner_permutation_representant =
                            symmetry_reduction_table.representant(corner_permutation_class);
                        for mov in 0..two_phase::NUM_MOVES_PHASE_2 {
                            let new_corner_permutation = move_table.apply_phase_2_move_corner_permutation(corner_permutation_representant, mov);
                            let new_corner_permutation_class = symmetry_reduction_table
                                .symmetry_class(new_corner_permutation);
                            let new_ud_edge_permutation = {
                                let sym = symmetry_reduction_table
                                    .d4h_symmetry_index(new_corner_permutation);
                                let perm = move_table
                                    .apply_phase_2_move_ud_edge_permutation(ud_edge_permutation, mov);
                                conj_ud_edge_perm_table.conjugate(perm, sym)
                            };
                            let new_idx =
                                new_corner_permutation_class * index_mappings::NUM_UD_EDGE_PERMUTATIONS
                                    + new_ud_edge_permutation;
                            if Self::get_distance_mod_3(&table, new_idx) == UNINITIALIZED {
                                Self::set_distance_mod_3(&mut table, new_idx, depth % 3);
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
            move_table: move_table.clone(),
            symmetry_reduction_table,
            conj_ud_edge_perm_table,
            corner_e_slice_pattern_db: CornerSlicePatternDatabase::new(move_table),
            table: Arc::from(table),
        }
    }

    pub(crate) fn deserialize<R: Read>(reader: &mut R, move_table: &MoveTable) -> io::Result<Self> {
        Ok(Self {
            move_table: move_table.clone(),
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
        table[base] &= !((0b11 as UintPacked) << shift) & UintPacked::MAX;
        table[base] |= (value as UintPacked) << shift;
    }

    fn coords_to_index(&self, corner_permutation: usize, ud_edge_permutation: usize) -> usize {
        debug_assert!(corner_permutation < two_phase::NUM_CORNER_PERMUTATIONS);
        debug_assert!(ud_edge_permutation < index_mappings::NUM_UD_EDGE_PERMUTATIONS);

        let corner_permutation_class = self
            .symmetry_reduction_table
            .symmetry_class(corner_permutation);
        let sym = self
            .symmetry_reduction_table
            .d4h_symmetry_index(corner_permutation);
        let conj_ud_edge_permutation = self
            .conj_ud_edge_perm_table
            .conjugate(ud_edge_permutation, sym);
        corner_permutation_class * index_mappings::NUM_UD_EDGE_PERMUTATIONS
            + conj_ud_edge_permutation
    }

    pub(crate) fn corner_e_slice_distance(
        &self,
        corner_permutation: usize,
        e_edge_permutation: usize,
    ) -> usize {
        self.corner_e_slice_pattern_db
            .distance(corner_permutation, e_edge_permutation)
    }

    pub(crate) fn distance(
        &self,
        mut corner_permutation: usize,
        mut ud_edge_permutation: usize,
    ) -> usize {
        let mut index = self.coords_to_index(corner_permutation, ud_edge_permutation);
        let mut distance_mod_3 = Self::get_distance_mod_3(&self.table, index);

        if distance_mod_3 == UNINITIALIZED {
            return two_phase::LIMIT_PHASE_2_LENGTH + 1;
        }

        let mut depth = 0;
        while index != 0 {
            for mov in 0..two_phase::NUM_MOVES_PHASE_2 {
                let new_corner_permutation = self
                    .move_table
                    .apply_phase_2_move_corner_permutation(corner_permutation, mov);
                let new_ud_edge_permutation = self
                    .move_table
                    .apply_phase_2_move_ud_edge_permutation(ud_edge_permutation, mov);

                index = self.coords_to_index(new_corner_permutation, new_ud_edge_permutation);

                let new_distance_mod_3 = Self::get_distance_mod_3(&self.table, index);
                if (new_distance_mod_3 != UNINITIALIZED)
                    && ((new_distance_mod_3 + 1) % 3 == distance_mod_3)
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
        corner_permutation: usize,
        ud_edge_permutation: usize,
    ) -> usize {
        let index = self.coords_to_index(corner_permutation, ud_edge_permutation);
        let new_distance_mod_3 = Self::get_distance_mod_3(&self.table, index);
        if new_distance_mod_3 == UNINITIALIZED {
            two_phase::LIMIT_PHASE_2_LENGTH + 1
        } else {
            utils::update_distance_from_mod_3(old_distance, new_distance_mod_3)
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
        let pattern_db = &INSTANCE;

        // We check distance mod 3 because that is what we actually store in the pattern database
        // and is therefore much faster to check.

        // Data taken from https://kociemba.org/math/distribution.htm
        // Accessed 2025-08-06
        const EXPECTED_DISTRIBUTION: [usize; two_phase::MAX_PHASE_2_LENGTH + 1] = [
            1, 3, 10, 52, 285, 1318, 5671, 26502, 115467, 470846, 1853056, 6535823, 18349792,
            32843350, 34118883, 15974563, 1290346, 19777, 15,
        ];

        let mut expected_distr_mod_3 = [0; 4];
        for (idx, count) in EXPECTED_DISTRIBUTION.iter().enumerate() {
            if idx <= two_phase::LIMIT_PHASE_2_LENGTH {
                expected_distr_mod_3[idx % 3] += *count;
            } else {
                expected_distr_mod_3[3] += *count;
            }
        }

        let mut actual_distr_mod_3 = [0; 4];
        for idx in 0..Phase2PatternDatabase::COUNT {
            let dist_mod_3 = Phase2PatternDatabase::get_distance_mod_3(&pattern_db.table, idx);
            actual_distr_mod_3[dist_mod_3] += 1;
        }

        assert_eq!(actual_distr_mod_3, expected_distr_mod_3);
    }
}
