use crate::{
    alg::Alg,
    rubiks2x2x2::{
        DistanceTable, MAX_SOLUTION_LENGTH, MOVES, MoveTable, NUM_MOVES, Rubiks2x2x2, move_table,
    },
};

/// Optimal 2x2x2 Rubik's Cube solver using precomputed distances to all cube positions.
// TODO: Document more
#[derive(Clone, Debug)]
pub struct DistanceTableSolver {
    pub(crate) move_table: MoveTable,
    pub(crate) distance_table: DistanceTable,
}

impl DistanceTableSolver {
    /// Create a new [`DistanceTableSolver`].
    // TODO: Add more documentation
    #[allow(clippy::new_without_default)]
    #[must_use]
    pub fn new() -> Self {
        let move_table = MoveTable::new();
        let distance_table = DistanceTable::new(&move_table);
        Self {
            move_table,
            distance_table,
        }
    }

    /// Find an [`Alg`] that solves the given [`Rubiks2x2x2`] in the least number of moves
    /// possible (measured in the half turn metric).
    #[must_use]
    pub fn solve(&self, cube: &Rubiks2x2x2) -> Alg {
        let cube = cube.to_fixed_isomorphic();

        let mut orientation = move_table::orientation_to_index(&cube);
        let mut permutation = move_table::permutation_to_index(&cube);

        let distance = self.distance_table.distance(orientation, permutation);
        let mut solution = [u8::MAX; MAX_SOLUTION_LENGTH];
        let mut prev_move = NUM_MOVES;
        for depth in 0..distance {
            for mov in 0..NUM_MOVES {
                if mov / 3 == prev_move / 3 {
                    continue;
                }
                let new_orientation = self.move_table.apply_move_orientation(orientation, mov);
                let new_permutation = self.move_table.apply_move_permutation(permutation, mov);
                let new_distance = self
                    .distance_table
                    .distance(new_orientation, new_permutation);
                if new_distance < distance - depth {
                    solution[depth] = mov as u8;
                    prev_move = mov;
                    orientation = new_orientation;
                    permutation = new_permutation;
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
    use {super::*, crate::rubiks2x2x2::Move, std::str::FromStr};

    #[cfg(feature = "rand")]
    use {
        rand::{Rng, SeedableRng},
        rand_chacha::ChaCha8Rng,
    };

    // TODO: Use a LazyLock for a static DistanceTableSolver

    #[test]
    fn solve_identity() {
        let solver = DistanceTableSolver::new();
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
        let solver = DistanceTableSolver::new();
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
        let solver = DistanceTableSolver::new();
        let scramble = Alg::from_str("U' R' F' R2 U' R' U' F R U R").unwrap();
        let cube = Rubiks2x2x2::new().apply_alg(scramble).unwrap();
        let actual = solver.solve(&cube);
        let expected = Alg::from_str("R F R F").unwrap();
        assert_eq!(actual, expected);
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
            let solver = DistanceTableSolver::new();
            let solution = solver.solve(&pos);
            assert_eq!(solution.iter().count(), 11);
        }
    }

    #[cfg(feature = "rand")]
    #[test]
    fn solve_random() {
        let count = 10000;
        let solver = DistanceTableSolver::new();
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
