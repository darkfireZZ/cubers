use crate::{
    groups::{Orientation, Permutation},
    rubiks2x2x2::{self, Rubiks2x2x2},
    rubiksNxNxN::{Move, moves},
};

mod distance_table;
use distance_table::DistanceTable;

mod move_table;
use move_table::MoveTable;

const NUM_ORIENTATIONS: usize = 729;
const NUM_PERMUTATIONS: usize = 5040;
const NUM_MOVES: usize = 9;

const MOVES: [Move; NUM_MOVES] = [
    moves::U1,
    moves::U2,
    moves::U3,
    moves::R1,
    moves::R2,
    moves::R3,
    moves::F1,
    moves::F2,
    moves::F3,
];

/// 2x2x2 Rubik's Cube optimal solver.
// TODO: Document more
#[derive(Clone, Debug)]
pub struct OptimalSolver {
    pub(crate) move_table: MoveTable,
    pub(crate) distance_table: DistanceTable,
}

impl OptimalSolver {
    /// Create a new [`OptimalSolver`].
    // TODO: Add more documentation
    #[expect(clippy::new_without_default)]
    #[must_use]
    pub fn new() -> Self {
        let move_table = MoveTable::new();
        let distance_table = DistanceTable::new(&move_table);
        Self {
            move_table,
            distance_table,
        }
    }

    /// Find a sequence of moves that solves the given [`Rubiks2x2x2`] in the least number of moves
    /// possible (measured in the half turn metric).
    #[must_use]
    pub fn solve(&self, cube: &Rubiks2x2x2) -> Vec<Move> {
        let cube = cube.to_fixed_isomorphic();

        let mut orientation = orientation_to_index(&cube);
        let mut permutation = permutation_to_index(&cube);

        let distance = self.distance_table.distance(orientation, permutation);
        let mut solution = [u8::MAX; rubiks2x2x2::MAX_SOLUTION_LENGTH];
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

        solution
            .into_iter()
            .take(distance)
            .map(|mov| MOVES[mov as usize])
            .collect()
    }
}

// ======= helper functions ======= //

fn orientation_to_index(cube: &Rubiks2x2x2) -> usize {
    debug_assert!(cube.is_fixed());
    let mut array = [0; 7];
    array.copy_from_slice(&cube.orientation.as_array()[0..7]);
    Orientation::<7, 3>::from_array_unchecked(array).to_index()
}

fn permutation_to_index(cube: &Rubiks2x2x2) -> usize {
    debug_assert!(cube.is_fixed());
    let mut array = [0; 7];
    array.copy_from_slice(&cube.permutation.as_array()[0..7]);
    Permutation::from_array_unchecked(array).to_index()
}

fn orientation_from_index(orientation: usize) -> Orientation<8, 3> {
    let orientation = Orientation::<7, 3>::from_index(orientation);
    let mut array = [0; 8];
    array[0..7].copy_from_slice(orientation.as_array());
    Orientation::from_array_unchecked(array)
}

fn permutation_from_index(permutation: usize) -> Permutation<8> {
    let permutation = Permutation::<7>::from_index(permutation);
    let mut array = [0; 8];
    array[0..7].copy_from_slice(permutation.as_array());
    array[7] = rubiks2x2x2::DLB;
    Permutation::from_array_unchecked(array)
}

#[cfg(test)]
mod tests {
    use {
        super::*,
        crate::{alg::ApplyMove, rubiksNxNxN::Alg},
        std::sync::LazyLock,
    };

    #[cfg(feature = "rand")]
    use {
        rand::{Rng, SeedableRng},
        rand_chacha::ChaCha8Rng,
    };

    pub static SOLVER_INSTANCE: LazyLock<OptimalSolver> = LazyLock::new(OptimalSolver::new);

    #[test]
    fn solve_identity() {
        let solver = SOLVER_INSTANCE.clone();
        let identity_solution = solver.solve(&Rubiks2x2x2::IDENTITY);
        assert_eq!(identity_solution.len(), 0);
    }

    #[test]
    fn solve_single_moves() {
        let single_moves = [
            moves::U1,
            moves::U2,
            moves::U3,
            moves::R1,
            moves::R2,
            moves::R3,
            moves::F1,
            moves::F2,
            moves::F3,
        ];
        let solver = SOLVER_INSTANCE.clone();
        for mov in single_moves {
            let cube = Rubiks2x2x2::new().apply_move(mov);
            let solution_moves = solver.solve(&cube);
            assert_eq!(solution_moves.as_slice(), &[mov.inverse()]);
        }
    }

    #[test]
    fn solve_zajder_world_record() {
        // At the time I wrote this test (2025-06-25), this was the world record
        // scramble and solution for the 2x2x2 Rubik's Cube.
        let solver = SOLVER_INSTANCE.clone();
        let scramble = "U' R' F' R2 U' R' U' F R U R".parse::<Alg>().unwrap();
        let cube = Rubiks2x2x2::from_alg(scramble);
        let actual = solver.solve(&cube);
        let expected = "R F R F"
            .parse::<Alg>()
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>();
        assert_eq!(actual.as_slice(), &expected);
    }

    #[test]
    fn solve_11_move_state() {
        let solver = SOLVER_INSTANCE.clone();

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
        .map(|alg| Rubiks2x2x2::new().apply_alg(alg.parse::<Alg>().unwrap()));

        for pos in positions {
            let solution = solver.solve(&pos);
            assert_eq!(solution.len(), 11);
        }
    }

    #[cfg(feature = "rand")]
    #[test]
    fn solve_random() {
        let count = 10000;
        let solver = SOLVER_INSTANCE.clone();
        let mut rng = ChaCha8Rng::seed_from_u64(55);
        for _ in 0..count {
            let cube = rng.random();
            let solution = solver.solve(&cube);
            assert!(cube.apply_alg(&solution).is_solved());
        }
    }
}
