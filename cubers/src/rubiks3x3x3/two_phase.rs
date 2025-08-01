use {
    crate::{
        alg::Move,
        rubiks3x3x3::{self, Rubiks3x3x3, index_mappings},
    },
    std::{
        cmp, thread,
        time::{Duration, Instant},
    },
};

// TODO: Rename slice to e_edge_permutation

mod corner_permutation_symmetry_reduction_table;
pub use corner_permutation_symmetry_reduction_table::CornerPermutationSymmetryReductionTable;
mod flipslice_symmetry_reduction_table;
pub use flipslice_symmetry_reduction_table::FlipsliceSymmetryReductionTable;
mod phase_1_pattern_database;
pub use phase_1_pattern_database::Phase1PatternDatabase;
mod phase_2_pattern_database;
pub use phase_2_pattern_database::Phase2PatternDatabase;
mod move_table;
pub use move_table::MoveTable;

const MAX_PHASE_1_LENGTH: usize = 12;
const MAX_PHASE_2_LENGTH: usize = 18;

const MOVES: [Move; rubiks3x3x3::NUM_MOVES] = [
    Move::U1,
    Move::U2,
    Move::U3,
    Move::R1,
    Move::R2,
    Move::R3,
    Move::F1,
    Move::F2,
    Move::F3,
    Move::D1,
    Move::D2,
    Move::D3,
    Move::L1,
    Move::L2,
    Move::L3,
    Move::B1,
    Move::B2,
    Move::B3,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase1Result {
    Stop,
    Continue,
}

#[derive(Clone, Debug)]
pub struct Solver {
    // Tables
    move_table: MoveTable,
    phase_1_pattern_db: Phase1PatternDatabase,
    phase_2_pattern_db: Phase2PatternDatabase,
    // Parameters
    max_length: usize,
    timeout: Option<Duration>,
}

impl Solver {
    const DEFAULT_MAX_LENGTH: usize = 20;
    // TODO: Find a sensible default timeout
    const DEFAULT_TIMEOUT: Duration = Duration::from_millis(10);

    pub fn new() -> Self {
        let move_table = MoveTable::new();

        // TODO: This multithreaded implementation is only a temporary solution to speed up
        // development and testing.
        // It should and will be replaced by a more elegant, permanent solution later.
        let phase_1_move_table = move_table.clone();
        let phase_1_init_thread = thread::spawn(move || {
            let flipslice_symmetry_reduction_table = FlipsliceSymmetryReductionTable::new();
            Phase1PatternDatabase::new(&phase_1_move_table, &flipslice_symmetry_reduction_table)
        });

        let corner_permutation_symmetry_reduction_table =
            CornerPermutationSymmetryReductionTable::new();
        let phase_2_pattern_db =
            Phase2PatternDatabase::new(&move_table, &corner_permutation_symmetry_reduction_table);

        let phase_1_pattern_db = phase_1_init_thread.join().unwrap();

        Self {
            // Tables
            phase_1_pattern_db,
            phase_2_pattern_db,
            move_table,
            // Parameters
            max_length: Self::DEFAULT_MAX_LENGTH,
            timeout: Some(Self::DEFAULT_TIMEOUT),
        }
    }

    pub fn set_max_solution_length(&mut self, max_length: usize) {
        self.max_length = max_length;
    }

    pub fn accept_first_solution(&mut self) {
        self.max_length = usize::MAX;
    }

    pub fn set_optimal_solver(&mut self) {
        self.max_length = 0;
    }

    pub fn disable_timeout(&mut self) {
        self.timeout = None;
    }

    pub fn set_timeout(&mut self, timeout: Duration) {
        // TODO: Validate timeout
        self.timeout = Some(timeout);
    }

    // TODO: Properly deal with rotated cubes.
    pub fn solve(&self, cube: &Rubiks3x3x3) -> Vec<Move> {
        let corner_orientation = cube.corners.orientation.to_index() as u16;
        let edge_orientation = cube.edges.orientation.to_index() as u16;
        let e_edge_permutation = cube.edges.get_e_slice_permutation_index() as u16;
        let slice = e_edge_permutation / (index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2 as u16);
        let distance_phase_1 =
            self.phase_1_pattern_db
                .distance(corner_orientation, edge_orientation, slice);

        // TODO: Get rid of magic number 40
        // should be max phase 1 len + max phase 2 len
        // unless we cap phase 2 len, then it should be smaller
        let mut shortest_solution = [0; 40];
        let mut shortest_solution_len = usize::MAX;
        // TODO: Get rid of magic number 40
        let mut moves_buffer = [0; 40];
        for phase_1_length in distance_phase_1..rubiks3x3x3::MAX_SOLUTION_LENGTH {
            if phase_1_length >= shortest_solution_len {
                // We found the shortest possible solution, we can stop the search
                break;
            }

            // TODO: Check timer here?
            let result = self.search_phase_1(
                &cube,
                &mut shortest_solution,
                &mut shortest_solution_len,
                &mut moves_buffer,
                corner_orientation,
                edge_orientation,
                e_edge_permutation,
                distance_phase_1,
                0,
                phase_1_length,
                Instant::now(),
            );
            if result == Phase1Result::Stop {
                break;
            }
        }

        debug_assert_ne!(shortest_solution_len, usize::MAX);

        shortest_solution[..shortest_solution_len]
            .into_iter()
            .map(|mov| MOVES[*mov as usize])
            .collect()
    }

    fn search_phase_1(
        &self,
        cube: &Rubiks3x3x3,
        shortest_solution: &mut [u8],
        shortest_solution_len: &mut usize,
        solution: &mut [u8],
        corner_orientation: u16,
        edge_orientation: u16,
        slice: u16,
        distance: usize,
        depth: usize,
        phase_1_length: usize,
        start_time: Instant,
    ) -> Phase1Result {
        if depth == phase_1_length {
            // If we are here, phase 1 is solved
            debug_assert_eq!(corner_orientation, 0);
            debug_assert_eq!(edge_orientation, 0);
            debug_assert!(slice < (index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2 as u16));

            // TODO: Should we check time here? What to do if timeout is reached?

            // TODO: Phase 1 solution pair optimization? Is it worth it?

            let mut corner_permutation = cube.corners.permutation.to_index() as u16;
            let mut u_edge_permutation = cube.edges.get_u_edge_permutation_index() as u16;
            let mut d_edge_permutation = cube.edges.get_d_edge_permutation_index() as u16;
            for i in 0..phase_1_length {
                let mov = solution[i] as usize;
                corner_permutation = self
                    .move_table
                    .apply_move_corner_permutation(corner_permutation, mov);
                u_edge_permutation = self
                    .move_table
                    .apply_move_u_edge_permutation(u_edge_permutation, mov);
                d_edge_permutation = self
                    .move_table
                    .apply_move_d_edge_permutation(d_edge_permutation, mov);
            }
            let ud_edge_permutation = self
                .move_table
                .combine_u_and_d_edge_permutation(u_edge_permutation, d_edge_permutation);

            let distance_phase_2 = self
                .phase_2_pattern_db
                .distance(corner_permutation, ud_edge_permutation);

            // TODO: Check timer here?

            // TODO: Cap phase 2 length at some arbitrary constant? That could speed up the solver.
            // TODO: Does using max_length here significantly speed up the search? If no, remove it
            // and allow any solution.
            let max_length = cmp::min(
                *shortest_solution_len - 1,
                phase_1_length + MAX_PHASE_2_LENGTH,
            );
            for length in (phase_1_length + distance_phase_2)..=max_length {
                let solution_found = self.search_phase_2(
                    solution,
                    corner_permutation,
                    ud_edge_permutation,
                    slice as u8,
                    distance_phase_2,
                    depth,
                    length,
                    start_time,
                );

                if solution_found {
                    shortest_solution[..length].copy_from_slice(&solution[..length]);
                    *shortest_solution_len = length;
                    break;
                }
            }

            if *shortest_solution_len != usize::MAX {
                // If we found any solution

                if *shortest_solution_len <= self.max_length {
                    return Phase1Result::Stop;
                }
                if let Some(timeout) = self.timeout {
                    if Instant::now() - start_time > timeout {
                        return Phase1Result::Stop;
                    }
                }
            }
        } else {
            for mov in 0..rubiks3x3x3::NUM_MOVES {
                // TODO: dist 0 optimization? Is it worth it?

                if depth > 0 {
                    // TODO: Remove this optimization and verify the same solutions are generated.
                    let prev_mov = solution[depth - 1];
                    let face = (mov / 3) as u8;
                    let prev_face = prev_mov / 3;
                    // Skip
                    //  - consecutive moves on same face
                    //  - consecutive moves on same axis in wrong order
                    if (face == prev_face) || ((6 + prev_face - face) == 3) {
                        continue;
                    }
                }

                let new_corner_orientation = self
                    .move_table
                    .apply_move_corner_orientation(corner_orientation, mov);
                let new_edge_orientation = self
                    .move_table
                    .apply_move_edge_orientation(edge_orientation, mov);
                let new_slice = self.move_table.apply_move_e_edge_permutation(slice, mov);

                let new_distance = self.phase_1_pattern_db.update_distance(
                    distance,
                    new_corner_orientation,
                    new_edge_orientation,
                    new_slice / (index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2 as u16),
                );
                if new_distance + depth >= phase_1_length {
                    continue;
                }

                solution[depth] = mov as u8;
                let result = self.search_phase_1(
                    cube,
                    shortest_solution,
                    shortest_solution_len,
                    solution,
                    new_corner_orientation,
                    new_edge_orientation,
                    new_slice,
                    new_distance,
                    depth + 1,
                    phase_1_length,
                    start_time,
                );
                if result == Phase1Result::Stop {
                    return Phase1Result::Stop;
                }
            }
        }
        Phase1Result::Continue
    }

    fn search_phase_2(
        &self,
        solution: &mut [u8],
        corner_permutation: u16,
        ud_edge_permutation: u16,
        slice: u8,
        distance: usize,
        depth: usize,
        length: usize,
        // TODO: Don't pass start time here?
        start_time: Instant,
    ) -> bool {
        if (depth == length) && (slice == 0) {
            // If we are here, phase 2 is solved
            debug_assert_eq!(corner_permutation, 0);
            debug_assert_eq!(ud_edge_permutation, 0);

            // TODO: Should we check time here? What to do if timeout is reached?

            // We found a solution, return true
            true
        } else {
            for phase_2_mov in 0..move_table::NUM_MOVES_PHASE_2 {
                let mov = move_table::phase_2_move_to_phase_1_move_index(phase_2_mov);
                if depth > 0 {
                    // TODO: Remove this optimization and verify the same solutions are generated.
                    let prev_mov = solution[depth - 1];
                    let face = (mov / 3) as u8;
                    let prev_face = prev_mov / 3;
                    // Skip
                    //  - consecutive moves on same face
                    //  - consecutive moves on same axis in wrong order
                    if (face == prev_face) || ((6 + prev_face - face) == 3) {
                        continue;
                    }
                }

                let new_corner_permutation = self
                    .move_table
                    .apply_phase_2_move_corner_permutation(corner_permutation, phase_2_mov);
                let new_ud_edge_permutation = self
                    .move_table
                    .apply_phase_2_move_ud_edge_permutation(ud_edge_permutation, phase_2_mov);
                let new_slice =
                    self.move_table
                        .apply_move_e_edge_permutation(slice as u16, mov) as u8;

                let new_distance = self.phase_2_pattern_db.update_distance(
                    distance,
                    new_corner_permutation,
                    new_ud_edge_permutation,
                );
                if new_distance + depth >= length {
                    continue;
                }

                solution[depth] = mov as u8;
                let solution_found = self.search_phase_2(
                    solution,
                    new_corner_permutation,
                    new_ud_edge_permutation,
                    new_slice,
                    new_distance,
                    depth + 1,
                    length,
                    start_time,
                );
                if solution_found {
                    return true;
                }
            }

            // We didn't find any solution
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alg::Alg;

    #[cfg(feature = "rand")]
    use {
        rand::{Rng, SeedableRng},
        rand_chacha::ChaCha8Rng,
    };

    #[cfg(feature = "rand")]
    #[test]
    #[ignore = "slow"]
    fn solver_works() {
        let mut solver = Solver::new();

        // ======= solve the identity configuration ======= //

        solver.disable_timeout();
        solver.set_optimal_solver();
        assert!(solver.solve(&Rubiks3x3x3::IDENTITY).is_empty());

        // ======= solve random states ======= //

        const RAND_REPS: usize = 20000;

        solver.disable_timeout();
        solver.accept_first_solution();
        let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_12_16);
        for _ in 0..RAND_REPS {
            let cube: Rubiks3x3x3 = rng.random();
            let solution = solver.solve(&cube);
            assert_eq!(cube.apply_alg(solution).unwrap(), Rubiks3x3x3::IDENTITY);
        }

        // ======= solve superflip ======= //

        solver.disable_timeout();
        solver.accept_first_solution();
        let superflip_solution = solver.solve(&Rubiks3x3x3::SUPERFLIP);
        assert_eq!(
            Rubiks3x3x3::SUPERFLIP
                .apply_alg(superflip_solution)
                .unwrap(),
            Rubiks3x3x3::IDENTITY
        );

        // ======= test optimal solver ======= //

        const OPT_REPS: usize = 100;

        solver.disable_timeout();
        solver.set_optimal_solver();
        let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_20_23);
        for len in 1..=10 {
            for _ in 0..OPT_REPS {
                let mut cube = Rubiks3x3x3::new();
                let mut moves = Vec::new();
                for _ in 0..len {
                    let mov = MOVES[rng.random_range(0..18)];
                    cube = cube.apply_move(mov).unwrap();
                    moves.push(mov);
                }
                let solution = solver.solve(&cube);
                let scramble_alg = Alg::from_moves(moves);
                let solution_alg = Alg::from_moves(solution.iter().copied());
                assert!(
                    solution.len() <= len,
                    "len: {len}, scramble: {scramble_alg}, solution: {solution_alg}"
                );
                assert_eq!(cube.apply_alg(solution).unwrap(), Rubiks3x3x3::IDENTITY);
            }
        }
    }
}
