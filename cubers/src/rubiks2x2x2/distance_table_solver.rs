use crate::{
    alg::Alg,
    indexable_state::IndexableState,
    rubiks2x2x2::{
        DistanceTable, DistanceTableSolverBuilder, Fixed2x2x2, Indexed2x2x2, MAX_SOLUTION_LENGTH,
        MOVES, MoveTable, NUM_MOVES, Rubiks2x2x2,
    },
};

/// Optimal 2x2x2 Rubik's Cube solver using precomputed distances to all cube positions.
///
/// [`DistanceTableSolver`] uses an table storing the shortest distance to the solved state for
/// every possible state of the 2x2x2 Rubik's Cube.
/// Such a [`DistanceTable`] reduces the problem of finding optimal solutions to a short sequence
/// of table lookups, therefore enabling incredibly fast searches.
/// However, this comes at the cost of around ~1.75 MiB of memory.
/// Furthermore, the creation of a [`DistanceTable`] is an expensive operation that has to be
/// performed beforehand.
///
/// For a comparison between the different solvers refer to the [module-level
/// documentation](crate::rubiks2x2x2#Solvers).
#[derive(Clone, Debug)]
pub struct DistanceTableSolver {
    pub(crate) move_table: MoveTable,
    pub(crate) distance_table: DistanceTable,
}

impl DistanceTableSolver {
    /// Start building a new [`DistanceTableSolver`].
    ///
    /// Refer to [`DistanceTableSolverBuilder`] for how to finish constructing the solver.
    pub fn build() -> DistanceTableSolverBuilder {
        DistanceTableSolverBuilder::new()
    }

    /// Find an [`Alg`] that solves the given [`Rubiks2x2x2`] in the least number of moves
    /// possible.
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
        crate::rubiks2x2x2::HeuristicSolver,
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

    #[test]
    fn solve_identity() {
        let solver = DistanceTableSolver::build().finish();
        let identity_solution = solver.solve(&Rubiks2x2x2::IDENTITY);
        assert_eq!(identity_solution.into_iter().count(), 0);
    }

    /* TODO: Fix this test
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
    */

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
