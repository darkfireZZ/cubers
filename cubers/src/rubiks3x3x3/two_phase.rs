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

mod phase_1_pattern_database;
pub use phase_1_pattern_database::Phase1PatternDatabase;
mod phase_2_pattern_database;
pub use phase_2_pattern_database::Phase2PatternDatabase;
mod move_table;
pub use move_table::MoveTable;

const MAX_PHASE_1_LENGTH: usize = 12;
const MAX_PHASE_2_LENGTH: usize = 18;

const LIMIT_PHASE_2_LENGTH: usize = 13;

const MAX_SOLUTION_LENGTH: usize = MAX_PHASE_1_LENGTH + LIMIT_PHASE_2_LENGTH;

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

const NUM_MOVES_PHASE_2: usize = 10;

const MOVES_PHASE_2: [Rubiks3x3x3; NUM_MOVES_PHASE_2] = [
    Rubiks3x3x3::U1,
    Rubiks3x3x3::U2,
    Rubiks3x3x3::U3,
    Rubiks3x3x3::R2,
    Rubiks3x3x3::F2,
    Rubiks3x3x3::D1,
    Rubiks3x3x3::D2,
    Rubiks3x3x3::D3,
    Rubiks3x3x3::L2,
    Rubiks3x3x3::B2,
];

// FIXME: This could be optimized a lot more
fn phase_2_move_to_phase_1_move_index(phase_2_mov: usize) -> usize {
    match phase_2_mov {
        0 => 0,  // U
        1 => 1,  // U2
        2 => 2,  // U'
        3 => 4,  // R2
        4 => 7,  // F2
        5 => 9,  // D
        6 => 10, // D2
        7 => 11, // D'
        8 => 13, // L2
        9 => 16, // B2
        _ => panic!("phase 2 move index out of range"),
    }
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
        let phase_1_init_thread =
            thread::spawn(move || Phase1PatternDatabase::new(&phase_1_move_table));

        let phase_2_pattern_db = Phase2PatternDatabase::new(&move_table);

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
        let corner_orientation = cube.corners.orientation.to_index();
        let edge_orientation = cube.edges.orientation.to_index();
        let e_edge_permutation = cube.edges.get_e_slice_permutation_index();
        let slice = e_edge_permutation / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
        let distance_phase_1 =
            self.phase_1_pattern_db
                .distance(corner_orientation, edge_orientation, slice);

        let mut shortest_solution = [0; MAX_SOLUTION_LENGTH];
        let mut shortest_solution_len = usize::MAX;
        let mut moves_buffer = [0; MAX_SOLUTION_LENGTH];
        for phase_1_length in distance_phase_1..=rubiks3x3x3::MAX_SOLUTION_LENGTH {
            if phase_1_length >= shortest_solution_len {
                // We found the shortest possible solution, we can stop the search
                break;
            }

            // TODO: Check timer here?
            let result = self.search_phase_1(
                cube,
                &mut shortest_solution,
                &mut shortest_solution_len,
                &mut moves_buffer,
                corner_orientation as u16,
                edge_orientation as u16,
                e_edge_permutation as u16,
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
            .iter()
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
            debug_assert!(phase_1_length < *shortest_solution_len);

            // TODO: Phase 1 solution pair optimization? Is it worth it?

            let max_phase_2_length = cmp::min(
                *shortest_solution_len - 1 - phase_1_length,
                LIMIT_PHASE_2_LENGTH,
            );

            // TODO: This should probably not be calculated anew everytime
            let mut corner_permutation = cube.corners.permutation.to_index();
            for i in 0..phase_1_length {
                let mov = solution[i] as usize;
                corner_permutation = self
                    .move_table
                    .apply_move_corner_permutation(corner_permutation, mov);
            }
            let corner_slice_distance = self
                .phase_2_pattern_db
                .corner_slice_distance(corner_permutation, slice as usize);

            // TODO: This doesn't seem to provide any improvement. Remove this? Analzye more in
            // depth.
            if corner_slice_distance > max_phase_2_length {
                return Phase1Result::Continue;
            }

            // TODO: These 2 should probably not be calculated anew everytime
            let mut u_edge_permutation = cube.edges.get_u_edge_permutation_index() as u16;
            let mut d_edge_permutation = cube.edges.get_d_edge_permutation_index() as u16;
            for i in 0..phase_1_length {
                let mov = solution[i] as usize;
                u_edge_permutation = self
                    .move_table
                    .apply_move_u_edge_permutation(u_edge_permutation, mov);
                d_edge_permutation = self
                    .move_table
                    .apply_move_d_edge_permutation(d_edge_permutation, mov);
            }
            let ud_edge_permutation = self
                .move_table
                .combine_u_and_d_edge_permutation(u_edge_permutation, d_edge_permutation)
                as usize;

            let distance_phase_2 = self
                .phase_2_pattern_db
                .distance(corner_permutation, ud_edge_permutation);

            for phase_2_length in distance_phase_2..=max_phase_2_length {
                let length = phase_1_length + phase_2_length;
                let solution_found = self.search_phase_2(
                    solution,
                    corner_permutation as u16,
                    ud_edge_permutation as u16,
                    slice as u8,
                    distance_phase_2,
                    depth,
                    length,
                    start_time,
                );

                if solution_found {
                    shortest_solution[..length].copy_from_slice(&solution[..length]);
                    *shortest_solution_len = length;
                    // If we found a solution that is short enough or if we found the optimal
                    // solution, stop the search.
                    if (*shortest_solution_len <= self.max_length)
                        || (*shortest_solution_len == phase_1_length)
                    {
                        return Phase1Result::Stop;
                    }
                    break;
                }
            }

            // TODO: Replace usize::MAX with a constant
            if *shortest_solution_len != usize::MAX {
                if let Some(timeout) = self.timeout {
                    if Instant::now() - start_time > timeout {
                        return Phase1Result::Stop;
                    }
                }
            }
        } else {
            for mov in 0..rubiks3x3x3::NUM_MOVES {
                // TODO: This does seem to provide some speedup, especially for longer searches.
                // However, it needs to be reevalutated later when other optimizations have been
                // implemented.
                // TODO: Remove this optimization and verify the same solutions are generated.
                // This optimization may be incorrect.
                //
                // Any sequence of < 5 moves that maps a solved phase 1 state to another solved
                // phase 1 state consists of only phase 2 moves.
                // Therefore, if phase 1 is already solved and there are less than 5 moves
                // remaining, all moves must be phase 2 moves which we can explore in phase 2.
                if distance == 0 {
                    if phase_1_length - depth < 5 {
                        return Phase1Result::Continue;
                    }
                }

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
                    .apply_move_corner_orientation(corner_orientation as usize, mov);
                let new_edge_orientation = self
                    .move_table
                    .apply_move_edge_orientation(edge_orientation as usize, mov);
                let new_slice = self
                    .move_table
                    .apply_move_e_edge_permutation(slice as usize, mov);

                let new_distance = self.phase_1_pattern_db.update_distance(
                    distance,
                    new_corner_orientation,
                    new_edge_orientation,
                    new_slice / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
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
                    new_corner_orientation as u16,
                    new_edge_orientation as u16,
                    new_slice as u16,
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

            // We found a solution, return true
            true
        } else {
            for phase_2_mov in 0..NUM_MOVES_PHASE_2 {
                let mov = phase_2_move_to_phase_1_move_index(phase_2_mov);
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

                let new_corner_permutation = self.move_table.apply_phase_2_move_corner_permutation(
                    corner_permutation as usize,
                    phase_2_mov,
                );
                let new_ud_edge_permutation =
                    self.move_table.apply_phase_2_move_ud_edge_permutation(
                        ud_edge_permutation as usize,
                        phase_2_mov,
                    );
                let new_slice = self
                    .move_table
                    .apply_move_e_edge_permutation(slice as usize, mov)
                    as u8;

                let new_distance = self.phase_2_pattern_db.update_distance(
                    distance,
                    new_corner_permutation,
                    new_ud_edge_permutation,
                );
                if new_distance + depth >= length {
                    continue;
                }
                debug_assert!(new_distance < LIMIT_PHASE_2_LENGTH);

                let corner_slice_distance = self
                    .phase_2_pattern_db
                    .corner_slice_distance(new_corner_permutation, new_slice as usize);
                if corner_slice_distance + depth >= length {
                    continue;
                }

                solution[depth] = mov as u8;
                let solution_found = self.search_phase_2(
                    solution,
                    new_corner_permutation as u16,
                    new_ud_edge_permutation as u16,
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

        const OPT_REPS: usize = 200;

        solver.disable_timeout();
        solver.set_optimal_solver();
        let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_20_23);
        for len in 1..=13 {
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
