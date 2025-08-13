use {
    crate::{
        groups::{CubeSymmetry, Orientation},
        rubiks3x3x3::{
            Edges, Rubiks3x3x3, index_mappings,
            two_phase::{self, MoveTable},
        },
        utils,
    },
    std::sync::Arc,
};

// TODO: Document modulo 3 storage

mod conjugate_corner_orientation_table;
use conjugate_corner_orientation_table::ConjugateCornerOrientationTable;

mod flipslice_symmetry_reduction_table;
use flipslice_symmetry_reduction_table::FlipsliceSymmetryReductionTable;

/// The integer type that the table entries are packed into.
///
/// This may be any unsigned integer.
/// On the machine tested, u16, u32 and u64 seem to perform similarly well.
type UintPacked = u32;

const ENTRIES_PER_INT: usize = (UintPacked::BITS / 2) as usize;
const UNINITIALIZED: usize = 0b11;

/// The phase 1 index of the solved/identity configuration of the Rubik's Cube.
const SOLVED_INDEX: usize = 0;

/// From this depth on, search backwards instead of forwards.
/// This constant is empirically chosen as the value that minimizes initialization time.
const BACKWARDS_INIT_DEPTH: usize = 10;

/// Pattern database for phase 1 of the two-phase solver.
#[derive(Clone, Debug)]
pub struct Phase1PatternDatabase {
    move_table: MoveTable,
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

impl Phase1PatternDatabase {
    const COUNT: usize = flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
        * two_phase::NUM_CORNER_ORIENTATIONS;

    /// Create a new [`Phase1PatternDatabase`] instance.
    ///
    /// This is a very expensive operation.
    /// If you have another instance of [`Phase1PatternDatabase`] available, you should use that
    /// instead or create a clone of it (which is cheap).
    pub fn new(move_table: &MoveTable) -> Self {
        // Creating the phase 1 pattern database is a very expensive operation.
        // This function uses many small tricks and optimizations thereby reducing that cost
        // drastically.

        // Initialize auxiliary tables
        let symmetry_reduction_table = FlipsliceSymmetryReductionTable::new();
        let flipslice_symmetries_bitarrays =
            flipslice_symmetry_bitarrays(&symmetry_reduction_table);
        let conj_co_table = ConjugateCornerOrientationTable::new();

        let mut table = vec![UintPacked::MAX; Self::COUNT.div_ceil(ENTRIES_PER_INT)];

        Self::set_distance_mod_3(&mut table, SOLVED_INDEX, 0);

        // There is only a single distance 1 position. We can hardcode it and avoid the depth 1
        // search.
        Self::set_distance_mod_3(&mut table, 46623258, 1);

        // Breadth-first search to initialize all entries up to BACKWARDS_INIT_DEPTH.
        for depth in 2..BACKWARDS_INIT_DEPTH {
            let prev_depth_mod_3 = (depth + 2) % 3;

            let mut idx: usize = 0;
            for flipslice_class in
                0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
            {
                let flipslice_representant = symmetry_reduction_table.representant(flipslice_class);
                let e_edge_permutation = flipslice_representant / two_phase::NUM_EDGE_ORIENTATIONS;
                let edge_orientation = flipslice_representant % two_phase::NUM_EDGE_ORIENTATIONS;

                let mut new_flipslice_class = [0usize; two_phase::NUM_MOVES_PHASE_1];
                let mut d4h_symmetry_idx = [0u8; two_phase::NUM_MOVES_PHASE_1];

                for mov in 0..two_phase::NUM_MOVES_PHASE_1 {
                    let new_flipslice_idx = {
                        let new_edge_orientation =
                            move_table.apply_move_edge_orientation(edge_orientation, mov);
                        let new_e_edge_permutation = move_table.apply_move_e_edge_permutation(
                            e_edge_permutation * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
                            mov,
                        )
                            / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
                        new_e_edge_permutation * two_phase::NUM_EDGE_ORIENTATIONS
                            + new_edge_orientation
                    };
                    new_flipslice_class[mov] =
                        symmetry_reduction_table.symmetry_class(new_flipslice_idx);
                    d4h_symmetry_idx[mov] =
                        symmetry_reduction_table.d4h_symmetry_index(new_flipslice_idx);
                }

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

                    if Self::get_distance_mod_3(&table, idx) == prev_depth_mod_3 {
                        // TODO: Use symmetries to skip past uninteresting moves?
                        for mov in 0..two_phase::NUM_MOVES_PHASE_1 {
                            let new_flipslice_class = new_flipslice_class[mov];
                            let new_corner_orientation = {
                                let co = move_table
                                    .apply_move_corner_orientation(corner_orientation, mov);
                                conj_co_table.conjugate(co, d4h_symmetry_idx[mov])
                            };
                            let new_idx = new_flipslice_class * two_phase::NUM_CORNER_ORIENTATIONS
                                + new_corner_orientation;
                            if Self::get_distance_mod_3(&table, new_idx) == UNINITIALIZED {
                                Self::set_distance_mod_3(&mut table, new_idx, depth % 3);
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
                    corner_orientation += 1;
                }
            }
        }

        // When there are few entries left uninitialized, search backwards is much faster.
        for depth in BACKWARDS_INIT_DEPTH..=(two_phase::MAX_PHASE_1_LENGTH - 1) {
            let prev_depth_mod_3 = (depth + 2) % 3;

            let mut idx: usize = 0;
            for flipslice_class in
                0..flipslice_symmetry_reduction_table::NUM_FLIPSLICE_SYMMETRY_CLASSES
            {
                let flipslice_representant = symmetry_reduction_table.representant(flipslice_class);
                let e_edge_permutation = flipslice_representant / two_phase::NUM_EDGE_ORIENTATIONS;
                let edge_orientation = flipslice_representant % two_phase::NUM_EDGE_ORIENTATIONS;

                let mut new_flipslice_class = [0usize; two_phase::NUM_MOVES_PHASE_1];
                let mut d4h_symmetry_idx = [0u8; two_phase::NUM_MOVES_PHASE_1];

                for mov in 0..two_phase::NUM_MOVES_PHASE_1 {
                    let new_flipslice_idx = {
                        let new_edge_orientation =
                            move_table.apply_move_edge_orientation(edge_orientation, mov);
                        let new_e_edge_permutation = move_table.apply_move_e_edge_permutation(
                            e_edge_permutation * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
                            mov,
                        )
                            / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
                        new_e_edge_permutation * two_phase::NUM_EDGE_ORIENTATIONS
                            + new_edge_orientation
                    };
                    new_flipslice_class[mov] =
                        symmetry_reduction_table.symmetry_class(new_flipslice_idx);
                    d4h_symmetry_idx[mov] =
                        symmetry_reduction_table.d4h_symmetry_index(new_flipslice_idx);
                }

                for corner_orientation in 0..two_phase::NUM_CORNER_ORIENTATIONS {
                    if Self::get_distance_mod_3(&table, idx) == UNINITIALIZED {
                        let mut init = false;
                        for mov in 0..two_phase::NUM_MOVES_PHASE_1 {
                            let new_corner_orientation = {
                                let co = move_table
                                    .apply_move_corner_orientation(corner_orientation, mov);
                                conj_co_table.conjugate(co, d4h_symmetry_idx[mov])
                            };
                            let new_idx = new_flipslice_class[mov]
                                * two_phase::NUM_CORNER_ORIENTATIONS
                                + new_corner_orientation;
                            if Self::get_distance_mod_3(&table, new_idx) == prev_depth_mod_3 {
                                Self::set_distance_mod_3(&mut table, idx, depth % 3);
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
                            Self::set_distance_mod_3(
                                &mut table,
                                idx,
                                two_phase::MAX_PHASE_1_LENGTH % 3,
                            );
                        }
                    }
                    idx += 1;
                }
            }
        }

        Self {
            move_table: move_table.clone(),
            symmetry_reduction_table,
            conj_co_table,
            table: Arc::from(table),
        }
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
        let flipslice_class = self.symmetry_reduction_table.symmetry_class(flipslice);
        let sym = self.symmetry_reduction_table.d4h_symmetry_index(flipslice);
        let conj_corner_orientation = self.conj_co_table.conjugate(corner_orientation, sym);
        flipslice_class * two_phase::NUM_CORNER_ORIENTATIONS + conj_corner_orientation
    }

    pub(crate) fn distance(
        &self,
        mut corner_orientation: usize,
        mut edge_orientation: usize,
        mut e_edge_permutation: usize,
    ) -> usize {
        let mut index =
            self.coords_to_index(corner_orientation, edge_orientation, e_edge_permutation);
        let mut depth = 0;
        let mut distance_mod_3 = Self::get_distance_mod_3(&self.table, index);
        while index != 0 {
            for mov in 0..two_phase::NUM_MOVES_PHASE_1 {
                let new_corner_orientation = self
                    .move_table
                    .apply_move_corner_orientation(corner_orientation, mov);
                let new_edge_orientation = self
                    .move_table
                    .apply_move_edge_orientation(edge_orientation, mov);
                let new_e_edge_permutation = self
                    .move_table
                    .apply_move_e_edge_permutation(e_edge_permutation, mov);

                index = self.coords_to_index(
                    new_corner_orientation,
                    new_edge_orientation,
                    new_e_edge_permutation,
                );
                let new_distance_mod_3 = Self::get_distance_mod_3(&self.table, index);
                if (new_distance_mod_3 + 1) % 3 == distance_mod_3 {
                    depth += 1;
                    corner_orientation = new_corner_orientation;
                    edge_orientation = new_edge_orientation;
                    e_edge_permutation = new_e_edge_permutation;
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
        corner_orientation: usize,
        edge_orientation: usize,
        e_edge_permutation: usize,
    ) -> usize {
        let index = self.coords_to_index(corner_orientation, edge_orientation, e_edge_permutation);
        let new_distance_mod_3 = Self::get_distance_mod_3(&self.table, index);
        utils::update_distance_from_mod_3(old_distance, new_distance_mod_3)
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
        let pattern_db = &INSTANCE;

        // We check distance mod 3 because that is what we actually store in the pattern database
        // and is therefore much faster to check.

        // Data taken from https://kociemba.org/math/distribution.htm
        // Accessed 2025-08-06
        const EXPECTED_DISTRIBUTION: [usize; two_phase::MAX_PHASE_1_LENGTH + 1] = [
            1, 1, 5, 44, 487, 5841, 68364, 776568, 7950748, 52098876, 76236234, 3771112, 129,
        ];

        let mut expected_distr_mod_3 = [0; 3];
        for (idx, count) in EXPECTED_DISTRIBUTION.iter().enumerate() {
            expected_distr_mod_3[idx % 3] += *count;
        }

        let mut actual_distr_mod_3 = [0; 3];
        for idx in 0..Phase1PatternDatabase::COUNT {
            let dist_mod_3 = Phase1PatternDatabase::get_distance_mod_3(&pattern_db.table, idx);
            actual_distr_mod_3[dist_mod_3] += 1;
        }

        assert_eq!(actual_distr_mod_3, expected_distr_mod_3);
    }
}
