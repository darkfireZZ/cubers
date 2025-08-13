use crate::{
    alg::Alg,
    rubiks2x2x2::{
        Fixed2x2x2, HeuristicSolverBuilder, Indexed2x2x2, MAX_SOLUTION_LENGTH, MOVES, MoveTable,
        NUM_MOVES, PatternDatabase, Rubiks2x2x2,
    },
};

/// Optimal 2x2x2 Rubik's Cube solver using pattern database heuristics.
///
/// [`HeuristicSolver`] uses an iterative-deepening A* search with [pattern database
/// heuristics](https://doi.org/10.1111/0824-7935.00065) to find optimal solutions for the 2x2x2
/// Rubik's Cube.
///
/// For a comparison between the different solvers refer to the [module-level
/// documentation](crate::rubiks2x2x2#Solvers).
#[derive(Clone, Debug)]
pub struct HeuristicSolver {
    pub(crate) move_table: MoveTable,
    pub(crate) pattern_db: PatternDatabase,
}

impl HeuristicSolver {
    /// Start building a new [`HeuristicSolver`].
    ///
    /// Refer to [`HeuristicSolverBuilder`] for how to finish constructing the solver.
    #[must_use]
    pub fn build() -> HeuristicSolverBuilder {
        HeuristicSolverBuilder::new()
    }

    /// Find an [`Alg`] that solves the given [`Rubiks2x2x2`] in the least number of moves
    /// possible (measured in the half turn metric).
    #[must_use]
    pub fn solve(&self, cube: &Rubiks2x2x2) -> Alg {
        self.solve_fixed(&cube.to_fixed_isomorphic())
    }

    /// Find an [`Alg`] that solves the given [`Fixed2x2x2`] in the least number of moves
    /// possible (measured in the half turn metric).
    #[must_use]
    pub fn solve_fixed(&self, cube: &Fixed2x2x2) -> Alg {
        self.solve_indexed(cube.into())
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

#[cfg(test)]
mod tests {
    use {super::*, crate::alg::Move, std::str::FromStr};

    #[cfg(feature = "rand")]
    use {
        rand::{Rng, SeedableRng},
        rand_chacha::ChaCha8Rng,
    };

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
        let positions = [
            "R U' R2 U' F' R' U F2 R U' F",
            "R U2 R' U' F U2 R' F' R U' F2",
            "R2 U' R U F R2 F U' R' U F'",
            "R2 U R' F U F2 R' U F U2 F'",
            "U R' U2 R' F' R' F U2 R U' F",
            "U' R U R' F2 R F' R U R2 F2",
            "U2 R' U2 R' F' R' F U2 R U' F",
            "U F2 R' U R U F2 U F' R' F",
            "U F' U R' U' F U2 F R F R'",
            "U2 F' U R' U' F U2 F R F R'",
        ]
        .into_iter()
        .map(|alg| {
            Rubiks2x2x2::new()
                .apply_alg(Alg::from_str(alg).unwrap())
                .unwrap()
        });

        for pos in positions {
            let solver = HeuristicSolver::build().finish();
            let solution = solver.solve(&pos);
            assert_eq!(solution.iter().count(), 11);
        }
    }
}
