use crate::{
    alg::{Alg, Move},
    indexable_state::IndexableState,
    rubiks2x2x2::{
        DistanceTable, Fixed2x2x2, Indexed2x2x2, MAX_SOLUTION_LENGTH, MoveTable, NUM_MOVES,
        PatternDatabase, Rubiks2x2x2,
    },
};

// TODO: Cleanup
// TODO: Document everything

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
