use {
    crate::{
        Orientation, Permutation,
        alg::{Alg, Move},
        indexable_state::IndexableState,
        rubiks2x2x2::{DLB, DLF, DRB, DRF, Rubiks2x2x2, ULB, ULF, URB, URF},
    },
    std::{
        cmp,
        ops::{Mul, MulAssign},
        sync::Arc,
    },
};

// TODO: Cleanup
// TODO: Document everything

const NUM_ORIENTATIONS: usize = 729;
const NUM_PERMUTATIONS: usize = 5040;
const NUM_MOVES: usize = 9;
const MAX_SOLUTION_LENGTH: usize = 11;

const MOVES: [Move; NUM_MOVES] = [
    Move::U1,
    Move::U2,
    Move::U3,
    Move::R1,
    Move::R2,
    Move::R3,
    Move::F1,
    Move::F2,
    Move::F3,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Indexed2x2x2 {
    orientation: u16,
    permutation: u16,
}

impl Indexed2x2x2 {
    /// The identity element of the 2x2x2 Rubik's Cube group. This is the solved cube.
    pub const IDENTITY: Self = Self {
        orientation: 0,
        permutation: 0,
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Fixed2x2x2 {
    pub(crate) orientation: Orientation<7, 3>,
    pub(crate) permutation: Permutation<7>,
}

/// Associated constants.
impl Fixed2x2x2 {
    /// The identity element of the 2x2x2 Rubik's Cube group. This is the solved cube.
    pub const IDENTITY: Self = Self {
        orientation: Orientation::IDENTITY,
        permutation: Permutation::IDENTITY,
    };

    const U1: Self = Self {
        permutation: Permutation::from_array_unchecked([URB, URF, ULF, ULB, DRF, DLF, DRB]),
        orientation: Orientation::IDENTITY,
    };
    const R1: Self = Self {
        permutation: Permutation::from_array_unchecked([DRF, ULF, ULB, URF, DRB, DLF, URB]),
        orientation: Orientation::from_array_unchecked([2, 0, 0, 1, 1, 0, 2]),
    };
    const F1: Self = Self {
        permutation: Permutation::from_array_unchecked([ULF, DLF, ULB, URB, URF, DRF, DRB]),
        orientation: Orientation::from_array_unchecked([1, 2, 0, 0, 2, 1, 0]),
    };
}

impl Mul for Fixed2x2x2 {
    type Output = Self;

    fn mul(mut self, rhs: Self) -> Self {
        self *= rhs;
        self
    }
}

impl MulAssign for Fixed2x2x2 {
    fn mul_assign(&mut self, rhs: Self) {
        self.orientation = rhs.orientation + &rhs.permutation * &self.orientation;
        self.permutation = rhs.permutation * self.permutation;
    }
}

impl TryFrom<&Rubiks2x2x2> for Fixed2x2x2 {
    // FIXME: Use a better error type?
    type Error = ();

    fn try_from(cube: &Rubiks2x2x2) -> Result<Self, Self::Error> {
        let permutation = cube.permutation.as_array();
        let orientation = cube.orientation.as_array();
        if (permutation[7] == DLB) && (orientation[7] == 0) {
            Ok(Self {
                orientation: Orientation::from_array_unchecked(
                    orientation[0..7].try_into().expect("is slice of length 7"),
                ),
                permutation: Permutation::from_array_unchecked(
                    permutation[0..7].try_into().expect("is slice of length 7"),
                ),
            })
        } else {
            Err(())
        }
    }
}

#[derive(Clone, Debug)]
pub struct MoveTable {
    orientation_table: Arc<[u16]>,
    permutation_table: Arc<[u16]>,
}

impl MoveTable {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut cube = Fixed2x2x2::IDENTITY;
        let moves = [
            Fixed2x2x2::U1,
            Fixed2x2x2::U1 * Fixed2x2x2::U1,
            Fixed2x2x2::U1 * Fixed2x2x2::U1 * Fixed2x2x2::U1,
            Fixed2x2x2::R1,
            Fixed2x2x2::R1 * Fixed2x2x2::R1,
            Fixed2x2x2::R1 * Fixed2x2x2::R1 * Fixed2x2x2::R1,
            Fixed2x2x2::F1,
            Fixed2x2x2::F1 * Fixed2x2x2::F1,
            Fixed2x2x2::F1 * Fixed2x2x2::F1 * Fixed2x2x2::F1,
        ];

        let mut orientation_table = Arc::new_uninit_slice(NUM_PERMUTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut orientation_table).expect("no other references");
        for orientation in 0..NUM_ORIENTATIONS {
            for move_idx in 0..NUM_MOVES {
                cube.orientation = Orientation::from_index(orientation);
                cube *= moves[move_idx];
                inner_table[orientation * NUM_MOVES + move_idx]
                    .write(cube.orientation.to_index() as u16);
            }
        }
        let orientation_table = unsafe { orientation_table.assume_init() };

        let mut permutation_table = Arc::new_uninit_slice(NUM_PERMUTATIONS * NUM_MOVES);
        let inner_table = Arc::get_mut(&mut permutation_table).expect("no other references");
        for permutation in 0..NUM_PERMUTATIONS {
            for move_idx in 0..NUM_MOVES {
                cube.permutation = Permutation::from_index(permutation);
                cube *= moves[move_idx];
                inner_table[permutation * NUM_MOVES + move_idx]
                    .write(cube.permutation.to_index() as u16);
            }
        }
        let permutation_table = unsafe { permutation_table.assume_init() };

        Self {
            orientation_table,
            permutation_table,
        }
    }

    fn apply_move_orientation(&self, orientation: u16, mov: usize) -> u16 {
        debug_assert!((orientation as usize) < NUM_ORIENTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.orientation_table[(orientation as usize) * NUM_MOVES + mov]
    }

    fn apply_move_permutation(&self, permutation: u16, mov: usize) -> u16 {
        debug_assert!((permutation as usize) < NUM_PERMUTATIONS);
        debug_assert!(mov < NUM_MOVES);
        self.permutation_table[(permutation as usize) * NUM_MOVES + mov]
    }

    fn apply_move(&self, cube: Indexed2x2x2, mov: usize) -> Indexed2x2x2 {
        Indexed2x2x2 {
            orientation: self.apply_move_orientation(cube.orientation, mov),
            permutation: self.apply_move_permutation(cube.permutation, mov),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PatternDatabase {
    orientation_pattern_db: Arc<[u8]>,
    permutation_pattern_db: Arc<[u8]>,
}

impl PatternDatabase {
    pub fn new(move_table: MoveTable) -> Self {
        // First creating a Vec avoids stack overflows.
        let mut orientation_pattern_db: Arc<[u8]> = vec![u8::MAX; NUM_PERMUTATIONS].into();
        let db_mut = Arc::get_mut(&mut orientation_pattern_db).expect("no other references");
        db_mut[Indexed2x2x2::IDENTITY.orientation as usize] = 0;
        for depth in 1.. {
            let mut changed = false;
            for pattern in 0..NUM_ORIENTATIONS {
                if db_mut[pattern] == depth - 1 {
                    for mov in 0..NUM_MOVES {
                        let orient =
                            move_table.apply_move_orientation(pattern as u16, mov) as usize;
                        if db_mut[orient] == u8::MAX {
                            db_mut[orient] = depth;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }

        // First creating a Vec avoids stack overflows.
        let mut permutation_pattern_db: Arc<[u8]> = vec![u8::MAX; NUM_PERMUTATIONS].into();
        let db_mut = Arc::get_mut(&mut permutation_pattern_db).expect("no other references");
        db_mut[Indexed2x2x2::IDENTITY.permutation as usize] = 0;
        for depth in 1.. {
            let mut changed = false;
            for pattern in 0..NUM_PERMUTATIONS {
                if db_mut[pattern] == depth - 1 {
                    for mov in 0..NUM_MOVES {
                        let perm = move_table.apply_move_permutation(pattern as u16, mov) as usize;
                        if db_mut[perm] == u8::MAX {
                            db_mut[perm] = depth;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }

        Self {
            orientation_pattern_db,
            permutation_pattern_db,
        }
    }

    fn num_moves(&self, cube: Indexed2x2x2) -> usize {
        cmp::max(
            self.permutation_pattern_db[cube.permutation as usize],
            self.orientation_pattern_db[cube.orientation as usize],
        ) as usize
    }
}

#[derive(Clone, Debug)]
pub struct DistanceTable {
    distance_table: Arc<[u8]>,
}

impl DistanceTable {
    /// The depth up to which to initialize depth-first.
    ///
    /// The value of this parameter was tuned by benchmarking.
    const DEPTH_FIRST_INIT_DEPTH: u8 = 7;

    /// The depth up to which to initialize breadth-first.
    ///
    /// The value of this parameter was tuned by benchmarking.
    /// Unsurprisingly however, distance 9 is also the depth at which the largest number of
    /// positions are found.
    /// 51.38% of all positions can be solved optimally in 9 moves.
    /// Above depth nine, it is therefore more efficient to search backwards.
    const BREADTH_FIRST_INIT_DEPTH: u8 = 9;

    pub fn new(move_table: MoveTable) -> Self {
        // Initialization is split into three phases as a performance optimization.
        // Depending on the distance to the solved cube, different initialization methods are more
        // efficient.
        // By applying these optimizations, the initialization time can roughly be cut in half.

        // First creating a Vec avoids stack overflows.
        let mut distance_table: Arc<[u8]> =
            vec![0xFF; NUM_PERMUTATIONS * NUM_ORIENTATIONS / 2].into();
        let db_mut = Arc::get_mut(&mut distance_table).expect("no other references");
        // The solved state is at index 0 and is distance 0 away from the solved state.
        db_mut[0] = 0xF0;

        Self::depth_first_init(db_mut, &move_table, 0, 0, 1, NUM_MOVES);

        // breadth-first init
        for depth in (Self::DEPTH_FIRST_INIT_DEPTH + 1)..=Self::BREADTH_FIRST_INIT_DEPTH {
            for orientation in 0..NUM_ORIENTATIONS {
                // Store the possible next orientations together to improve memory locality and
                // therefore reduce cache misses.
                let mut new_orientations = [0; 9];
                for mov in 0..9 {
                    new_orientations[mov] =
                        move_table.apply_move_orientation(orientation as u16, mov) as usize;
                }
                for permutation in 0..NUM_PERMUTATIONS {
                    let index = orientation * NUM_PERMUTATIONS + permutation;
                    if (db_mut[index / 2] >> (4 * (index & 1))) & 0xF == depth - 1 {
                        for mov in 0..NUM_MOVES {
                            let new_orientation = new_orientations[mov];
                            let new_permutation =
                                move_table.apply_move_permutation(permutation as u16, mov) as usize;
                            let new_index = new_orientation * NUM_PERMUTATIONS + new_permutation;
                            let shift = 4 * (new_index & 1);
                            if (db_mut[new_index / 2] >> shift) & 0xF == 0xF {
                                db_mut[new_index / 2] =
                                    (db_mut[new_index / 2] & !(0xF << shift)) | (depth << shift);
                            }
                        }
                    }
                }
            }
        }

        // reverse breadth-first init
        for depth in (Self::BREADTH_FIRST_INIT_DEPTH + 1)..=(MAX_SOLUTION_LENGTH as u8) {
            for orientation in 0..NUM_ORIENTATIONS {
                // Store the possible next orientations together to improve memory locality and
                // therefore reduce cache misses.
                let mut prev_orientations = [0; 9];
                for mov in 0..9 {
                    prev_orientations[mov] =
                        move_table.apply_move_orientation(orientation as u16, mov) as usize;
                }
                for permutation in 0..NUM_PERMUTATIONS {
                    let index = orientation * NUM_PERMUTATIONS + permutation;
                    let shift = 4 * (index & 1);
                    if (db_mut[index / 2] >> shift) & 0xF == 0xF {
                        for mov in 0..NUM_MOVES {
                            let prev_orientation = prev_orientations[mov];
                            let prev_permutation =
                                move_table.apply_move_permutation(permutation as u16, mov) as usize;
                            let prev_index = prev_orientation * NUM_PERMUTATIONS + prev_permutation;
                            if (db_mut[prev_index / 2] >> (4 * (prev_index & 1))) & 0xF == depth - 1
                            {
                                db_mut[index / 2] =
                                    (db_mut[index / 2] & !(0xF << shift)) | (depth << shift);
                                break;
                            }
                        }
                    }
                }
            }
        }

        Self { distance_table }
    }

    fn depth_first_init(
        distance_table: &mut [u8],
        move_table: &MoveTable,
        orientation: u16,
        permutation: u16,
        depth: u8,
        prev_move: usize,
    ) {
        for mov in 0..9 {
            if mov / 3 == prev_move / 3 {
                continue;
            }
            let new_orientation = move_table.apply_move_orientation(orientation, mov);
            let new_permutation = move_table.apply_move_permutation(permutation, mov);
            let index = (new_orientation as usize) * NUM_PERMUTATIONS + (new_permutation as usize);
            let shift = 4 * (index & 1);
            if ((distance_table[index / 2] >> shift) & 0xF) > depth {
                distance_table[index / 2] =
                    (distance_table[index / 2] & !(0xF << shift)) | (depth << shift);
            }
            if depth < Self::DEPTH_FIRST_INIT_DEPTH {
                Self::depth_first_init(
                    distance_table,
                    move_table,
                    new_orientation,
                    new_permutation,
                    depth + 1,
                    mov,
                );
            }
        }
    }

    fn num_moves(&self, cube: Indexed2x2x2) -> usize {
        let index = (cube.orientation as usize) * NUM_PERMUTATIONS + (cube.permutation as usize);
        ((self.distance_table[index / 2] >> (4 * (index & 1))) & 0xF) as usize
    }
}

/// Returned by [`HeuristicSolver::build`].
///
/// Allows reusing move table and pattern database.
#[derive(Clone, Debug)]
pub struct HeuristicSolverBuilder {
    move_table: Option<MoveTable>,
    pattern_db: Option<PatternDatabase>,
}

impl HeuristicSolverBuilder {
    fn new() -> Self {
        Self {
            move_table: None,
            pattern_db: None,
        }
    }

    pub fn with_move_table(mut self, move_table: MoveTable) -> Self {
        self.move_table = Some(move_table);
        self
    }

    pub fn with_pattern_database(mut self, pattern_db: PatternDatabase) -> Self {
        self.pattern_db = Some(pattern_db);
        self
    }

    pub fn finish(self) -> HeuristicSolver {
        let move_table = self.move_table.unwrap_or_else(MoveTable::new);
        HeuristicSolver {
            pattern_db: self
                .pattern_db
                .unwrap_or_else(|| PatternDatabase::new(move_table.clone())),
            move_table,
        }
    }
}

#[derive(Clone, Debug)]
pub struct HeuristicSolver {
    move_table: MoveTable,
    pattern_db: PatternDatabase,
}

impl HeuristicSolver {
    pub fn build() -> HeuristicSolverBuilder {
        HeuristicSolverBuilder::new()
    }

    pub fn solve(&self, cube: &Rubiks2x2x2) -> Alg {
        self.solve_fixed(&cube.resticker_to_fixed())
    }

    fn solve_fixed(&self, cube: &Fixed2x2x2) -> Alg {
        let orientation = cube.orientation.to_index() as u16;
        let permutation = cube.permutation.to_index() as u16;
        let cube_indexed = Indexed2x2x2 {
            orientation,
            permutation,
        };
        self.solve_indexed(cube_indexed)
    }

    fn solve_indexed(&self, cube: Indexed2x2x2) -> Alg {
        let mut solution = [0; MAX_SOLUTION_LENGTH];
        let mut solution_length = MAX_SOLUTION_LENGTH + 1;
        for depth in 0..=MAX_SOLUTION_LENGTH {
            if self.solve_recursive(cube, 0, depth, &mut solution, NUM_MOVES) {
                solution_length = depth;
                break;
            }
        }
        debug_assert!(solution_length <= MAX_SOLUTION_LENGTH);
        Alg::from_moves(
            solution
                .into_iter()
                .take(solution_length)
                .map(|mov| MOVES[mov as usize]),
        )
    }

    fn solve_recursive(
        &self,
        cube: Indexed2x2x2,
        depth: usize,
        max_depth: usize,
        solution: &mut [u8; MAX_SOLUTION_LENGTH],
        prev_move: usize,
    ) -> bool {
        let heuristic = self.pattern_db.num_moves(cube);
        if depth + heuristic > max_depth {
            return false;
        }
        if cube == Indexed2x2x2::IDENTITY {
            return true;
        }

        for mov in 0..NUM_MOVES {
            // No optimal solution will contain two turns of the same face in a row.
            if mov / 3 == prev_move / 3 {
                continue;
            }
            let next_cube = self.move_table.apply_move(cube, mov);
            if self.solve_recursive(next_cube, depth + 1, max_depth, solution, mov) {
                solution[depth] = mov as u8;
                return true;
            }
        }

        false
    }
}

/// Returned by [`DistanceTableSolver::build`].
///
/// Allows reusing move table and distance table.
#[derive(Clone, Debug)]
pub struct DistanceTableSolverBuilder {
    move_table: Option<MoveTable>,
    distance_table: Option<DistanceTable>,
}

impl DistanceTableSolverBuilder {
    fn new() -> Self {
        Self {
            move_table: None,
            distance_table: None,
        }
    }

    pub fn with_move_table(mut self, move_table: MoveTable) -> Self {
        self.move_table = Some(move_table);
        self
    }

    pub fn with_distance_table(mut self, distance_table: DistanceTable) -> Self {
        self.distance_table = Some(distance_table);
        self
    }

    pub fn finish(self) -> DistanceTableSolver {
        let move_table = self.move_table.unwrap_or_else(MoveTable::new);
        DistanceTableSolver {
            distance_table: self
                .distance_table
                .unwrap_or_else(|| DistanceTable::new(move_table.clone())),
            move_table,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DistanceTableSolver {
    move_table: MoveTable,
    distance_table: DistanceTable,
}

impl DistanceTableSolver {
    pub fn build() -> DistanceTableSolverBuilder {
        DistanceTableSolverBuilder::new()
    }

    pub fn solve(&self, cube: &Rubiks2x2x2) -> Alg {
        self.solve_fixed(&cube.resticker_to_fixed())
    }

    fn solve_fixed(&self, cube: &Fixed2x2x2) -> Alg {
        let orientation = cube.orientation.to_index() as u16;
        let permutation = cube.permutation.to_index() as u16;
        let cube_indexed = Indexed2x2x2 {
            orientation,
            permutation,
        };
        self.solve_indexed(cube_indexed)
    }

    fn solve_indexed(&self, mut cube: Indexed2x2x2) -> Alg {
        let distance = self.distance_table.num_moves(cube);
        let mut solution = [u8::MAX; MAX_SOLUTION_LENGTH];
        let mut prev_move = NUM_MOVES;
        for depth in 0..distance {
            for mov in 0..NUM_MOVES {
                if mov / 3 == prev_move / 3 {
                    continue;
                }
                let next_cube = self.move_table.apply_move(cube, mov);
                let next_distance = self.distance_table.num_moves(next_cube);
                if next_distance < distance - depth {
                    solution[depth] = mov as u8;
                    prev_move = mov;
                    cube = next_cube;
                    break;
                }
            }
        }
        Alg::from_moves(
            solution
                .into_iter()
                .take(distance)
                .map(|mov| MOVES[mov as usize]),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "rand")]
    use {
        rand::{Rng, SeedableRng},
        rand_chacha::ChaCha8Rng,
    };

    #[cfg(feature = "rand")]
    #[test]
    fn heuristic_solver_distance_table_solver_equivalent() {
        let count = 1000;
        let heuristic_solver = HeuristicSolver::build().finish();
        let distance_table_solver = DistanceTableSolver::build().finish();
        let mut rng = ChaCha8Rng::seed_from_u64(2025_06_29_10_46);
        for _ in 0..count {
            let cube = rng.random();
            let heuristic_solution = heuristic_solver.solve(&cube);
            let distance_table_solution = distance_table_solver.solve(&cube);
            assert_eq!(heuristic_solution, distance_table_solution);
        }
    }

    mod heuristic_solver {
        use {super::*, std::str::FromStr};

        #[test]
        fn solve_identity() {
            let solver = HeuristicSolver::build().finish();
            let identity_solution = solver.solve(&Rubiks2x2x2::IDENTITY);
            assert_eq!(identity_solution.into_iter().count(), 0);
        }

        #[test]
        fn solve_single_moves() {
            let single_moves = [
                Move::U1,
                Move::U2,
                Move::U3,
                Move::R1,
                Move::R2,
                Move::R3,
                Move::F1,
                Move::F2,
                Move::F3,
            ];
            let solver = HeuristicSolver::build().finish();
            for mov in single_moves {
                let cube = Rubiks2x2x2::new().apply_move(mov).unwrap();
                let solution_moves = solver.solve(&cube).into_iter().collect::<Vec<_>>();
                assert_eq!(&solution_moves, &[mov.inverse()]);
            }
        }

        #[test]
        fn solve_zajder_world_record() {
            // At the time I wrote this test (2025-06-25), this was the world record
            // scramble and solution for the 2x2x2 Rubik's Cube.
            let solver = HeuristicSolver::build().finish();
            let scramble = Alg::from_str("U' R' F' R2 U' R' U' F R U R").unwrap();
            let cube = Rubiks2x2x2::new().apply_alg(scramble).unwrap();
            let actual = solver.solve(&cube);
            let expected = Alg::from_str("R F R F").unwrap();
            assert_eq!(actual, expected);
        }

        #[cfg(feature = "rand")]
        #[test]
        fn solve_random() {
            let count = 1000;
            let solver = HeuristicSolver::build().finish();
            let mut rng = ChaCha8Rng::seed_from_u64(42);
            for _ in 0..count {
                let cube = rng.random();
                let solution = solver.solve(&cube);
                assert!(
                    cube.apply_alg(&solution)
                        .expect("valid 2x2x2 alg")
                        .is_solved()
                );
            }
        }

        #[test]
        fn solve_11_move_state() {
            let cube = Indexed2x2x2 {
                orientation: 180,
                permutation: 1184,
            };
            let solver = HeuristicSolver::build().finish();
            let solution = solver.solve_indexed(cube);
            assert_eq!(solution.iter().count(), 11);
        }
    }

    mod distance_table_solver {
        use super::*;

        #[test]
        fn solve_identity() {
            let solver = DistanceTableSolver::build().finish();
            let identity_solution = solver.solve(&Rubiks2x2x2::IDENTITY);
            assert_eq!(identity_solution.into_iter().count(), 0);
        }

        #[test]
        fn solve_11_move_state() {
            let cube = Indexed2x2x2 {
                orientation: 180,
                permutation: 1184,
            };
            let solver = DistanceTableSolver::build().finish();
            let solution = solver.solve_indexed(cube);
            assert_eq!(solution.iter().count(), 11);
        }

        #[cfg(feature = "rand")]
        #[test]
        fn solve_random() {
            let count = 10000;
            let solver = DistanceTableSolver::build().finish();
            let mut rng = ChaCha8Rng::seed_from_u64(55);
            for _ in 0..count {
                let cube = rng.random();
                let solution = solver.solve(&cube);
                assert!(
                    cube.apply_alg(&solution)
                        .expect("valid 2x2x2 alg")
                        .is_solved()
                );
            }
        }
    }
}
