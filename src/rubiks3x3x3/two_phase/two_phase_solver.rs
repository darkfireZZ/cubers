use {
    crate::{
        rubiks3x3x3::{
            self, CubeSymmetry, Rubiks3x3x3, index_mappings,
            two_phase::{self, MoveTable, Phase1PatternDatabase, Phase2PatternDatabase},
        },
        rubiksNxNxN::{self, Move},
        utils::serialization::HashingReader,
    },
    blake3::Hash,
    std::{
        cmp,
        io::{self, Read, Write},
        thread,
        time::{Duration, Instant},
    },
};

const NO_SOLUTION_FOUND: usize = usize::MAX;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase1Result {
    Stop,
    Continue,
}

#[derive(Clone, Copy, Debug)]
struct Phase2Indices {
    corner_permutation: usize,
    u_edge_permutation: usize,
    d_edge_permutation: usize,
}

impl Phase2Indices {
    const UNINITIALIZED: Self = Self {
        corner_permutation: usize::MAX,
        u_edge_permutation: usize::MAX,
        d_edge_permutation: usize::MAX,
    };
}

/// Two-phase solver.
///
/// This is a highly optimized implementation of Herbert Kociemba's two-phase algorithm.
/// [`TwoPhaseSolver`] can find near-optimal solutions to arbitrary configurations of Rubik's Cube
/// in very short times.
///
/// # Examples
///
/// ```
/// # fn main() -> std::io::Result<()> {
/// use {
///     cubers::{
///         alg::{Alg, ApplyMove},
///         rubiks3x3x3::{Rubiks3x3x3, TwoPhaseSolver},
///     },
///     std::{
///         io::{BufReader, BufWriter},
///         fs::{self, File},
///         time::Duration,
///     },
/// };
///
/// // The two-phase solver uses a number of large tables internally that are very expensive to
/// // generate.
/// // However, we can write the tables to disk and thereby avoid calculating them from scratch
/// // every time.
/// let table_path = "two_phase.data";
/// let mut solver = if fs::exists(table_path)? {
///     // Tables are available on disk, we just need to load them.
///     let mut reader = BufReader::new(File::open(table_path)?);
///     TwoPhaseSolver::deserialize(&mut reader)?
/// } else {
///     // We need to generate the tables and write them to disk.
///     let solver = TwoPhaseSolver::new_multi_threaded();
///     let mut writer = BufWriter::new(File::create_new(table_path)?);
///     solver.serialize(&mut writer)?;
///     solver
/// };
///
/// // Using the solver is as easy as calling the solve method.
/// let scramble = Alg::parse("R2 D2 R2 D2 U' F2 D L2 B2 R' D R B2 U2 L R2 D U2 F R2").unwrap();
/// let cube = Rubiks3x3x3::from_alg(&scramble);
/// let solution = solver.solve(&cube);
/// assert!(cube.apply_alg(&solution).is_solved());
///
/// // We can solve even the most difficult configurations such as the superflip in 20 moves.
/// // (It takes a bit of time though.)
/// solver.set_max_solution_length(20);
/// solver.disable_timeout();
/// let superflip_solution = solver.solve(&Rubiks3x3x3::SUPERFLIP);
/// assert_eq!(superflip_solution.len(), 20);
/// assert!(Rubiks3x3x3::SUPERFLIP.apply_alg(&superflip_solution).is_solved());
///
/// // For easy scrambles, the two-phase solver can be used as an optimal solver.
/// // (This will take forever if you try it on a difficult configuration.)
/// solver.set_optimal_solver();
/// // If the solver doesn't find an optimal solution within 10ms, it will stop the search and
/// // return a suboptimal solution.
/// // On modern hardware however, 10ms is more than enough time for the solver to find the
/// // optimal solution for the "sune" configuration.
/// solver.set_timeout(Duration::from_millis(10));
/// let sune = Alg::parse("R U R' U R U2 R'").unwrap();
/// let antisune = Alg::parse("R U2 R' U' R U' R'").unwrap();
/// let cube = Rubiks3x3x3::from_alg(&antisune);
/// let solution = solver.solve(&cube);
/// assert_eq!(solution, sune.into_iter().collect::<Vec<_>>());
/// # Ok(())
/// # }
/// ```
///
/// # Initialization / Serialization
///
/// Use [`TwoPhaseSolver::new_multi_threaded`] to initialize the solver.
/// This is an expensive operation that generates a range of large tables that the solver needs.
/// Expect it to take multiple seconds.
///
/// For this reason, you'll want to avoid creating new solvers whenever possible.
/// If you already have a [`TwoPhaseSolver`] available, you can [`clone`](Clone::clone) it to
/// obtain more solvers.
/// This is cheap because the cloned solver will use the same tables as the original, the tables
/// are *not* duplicated in memory.
/// The memory is deallocated when all solvers using the tables have been dropped.
///
/// Furthermore, [`TwoPhaseSolver::serialize`] and [`TwoPhaseSolver::deserialize`] allow you to
/// persist the tables to disk (or somewhere else) and load them back into memory.
/// This means that the tables need to only be generated once -- ever, because they can be loaded
/// from disk after they have been calculated once.
/// The serialization format is platform-independent and produces identical output across
/// different systems.
///
/// # Continued search
///
/// Even after a solution has already been found, we can continue searching for more solutions
/// using incrementally longer phase 1 solutions.
/// Some of these longer phase 1 solutions will usually have much shorter phase 2 solutions,
/// therefore enabling the solver to find shorter solutions in total.
/// In fact, if we continue searching for long enough, the solver will eventually come to a point
/// where it has searched all the phase 1 solutions shorter than the shortest solution found up to
/// that point.
/// This means that we can even use the solver to find optimal solutions.
///
/// However, the strength of the two-phase algorithm does not lie in finding optimal solutions.
/// Its main advantage is balancing short search times with reasonably short solutions.
/// In this implementation, the tradeoff can be controlled using two parameters: a timeout and a
/// maximum solution length.
/// The solver stops the search as soon as any of the following three conditions is met.
///
///  - An optimal solution has been found.
///  - The search time exceeds the configured timeout and some solution has been found.
///  - A solution is found that is at most as long at the configured maximum solution length.
///
/// These variables can be configured using a range of methods of the [`TwoPhaseSolver`] such as
/// [`Self::set_max_solution_length`], [`Self::set_timeout`] and [`Self::disable_timeout`].
#[derive(Clone, Debug)]
pub struct TwoPhaseSolver {
    // Tables
    move_table: MoveTable,
    phase_1_pattern_db: Phase1PatternDatabase,
    phase_2_pattern_db: Phase2PatternDatabase,
    // Parameters
    max_length: usize,
    timeout: Option<Duration>,
}

// TODO: Reorder methods for documentation purposes
impl TwoPhaseSolver {
    /// Upper bound of the solution length.
    ///
    /// [`TwoPhaseSolver`] never returns a solution longer than
    /// [`TwoPhaseSolver::MAX_SOLUTION_LENGTH`].
    pub const MAX_SOLUTION_LENGTH: usize =
        two_phase::MAX_PHASE_1_LENGTH + two_phase::LIMIT_PHASE_2_LENGTH;

    /// Default maximum length of the solver.
    pub const DEFAULT_MAX_LENGTH: usize = 22;
    /// Default timeout of the solver.
    pub const DEFAULT_TIMEOUT: Duration = Duration::from_micros(500);

    /// Initialize a new solver using multiple threads.
    ///
    /// This takes multiple seconds on most computers.
    /// It is much faster to initialize the solver from disk using [`TwoPhaseSolver::deserialize`].
    #[must_use]
    pub fn new_multi_threaded() -> Self {
        match thread::available_parallelism() {
            Ok(n) if n.get() == 1 => Self::new_single_threaded(),
            Ok(_) | Err(_) => Self::new_multi_threaded_internal(),
        }
    }

    // FIXME: Currently, we are only using 2 threads. Can we parallelize more?
    fn new_multi_threaded_internal() -> Self {
        let move_table = MoveTable::new();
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

    /// Initialize a new solver using a single thread.
    ///
    /// This takes multiple seconds on most computers.
    ///
    /// Under most circumstances you probably want to use [`TwoPhaseSolver::new_multi_threaded`]
    /// instead or initialize the solver from disk using [`TwoPhaseSolver::deserialize`].
    #[must_use]
    pub fn new_single_threaded() -> Self {
        let move_table = MoveTable::new();
        let phase_1_pattern_db = Phase1PatternDatabase::new(&move_table);
        let phase_2_pattern_db = Phase2PatternDatabase::new(&move_table);
        Self {
            // Tables
            phase_1_pattern_db,
            phase_2_pattern_db,
            move_table,
            // Parameters,
            max_length: Self::DEFAULT_MAX_LENGTH,
            timeout: Some(Self::DEFAULT_TIMEOUT),
        }
    }

    // FIXME: This function still has a lot of potential for optimization
    /// Deserialize the tables of the solver from a stream of bytes.
    ///
    /// It is much faster to read the tables of the solver from disk using
    /// [`TwoPhaseSolver::deserialize`] compared to generating them from scratch with
    /// [`TwoPhaseSolver::new_multi_threaded`].
    ///
    /// This function verifies the integrity of the tables by comparing against a known hash of the
    /// tables.
    /// An [`io::Error`] of kind [`io::ErrorKind::InvalidData`] is returned if the integrity check
    /// fails.
    ///
    /// # Errors
    ///
    /// An error is returned if the integrity check fails or if an error occurs in the underlying
    /// reader.
    pub fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        const CORRECT_HASH: Hash = Hash::from_bytes(*b"\x6c\x59\x60\x87\x48\x14\x74\xfa\x63\x45\xf6\x6c\x32\xf6\x0d\x34\xdf\x22\xe5\x2d\x32\x95\x81\x7a\x6a\xd4\x94\x72\x69\xd9\x22\xd8");
        let mut reader = HashingReader::new(reader);
        let move_table = MoveTable::deserialize(&mut reader)?;
        let phase_1_pattern_db = Phase1PatternDatabase::deserialize(&mut reader)?;
        let phase_2_pattern_db = Phase2PatternDatabase::deserialize(&mut reader)?;
        let hash = reader.finalize();
        if hash == CORRECT_HASH {
            Ok(Self {
                // Tables
                move_table,
                phase_1_pattern_db,
                phase_2_pattern_db,
                // Parameters
                max_length: Self::DEFAULT_MAX_LENGTH,
                timeout: Some(Self::DEFAULT_TIMEOUT),
            })
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "two-phase solver tables are corrupted",
            ))
        }
    }

    // TODO: Document size
    /// Serialize the tables of the solver to a stream of bytes.
    ///
    /// This method allows to persist the tables of [`TwoPhaseSolver`] (e.g. on disk) to speed up
    /// initialization by not generating the tables from scratch.
    ///
    /// See also [`TwoPhaseSolver::deserialize`].
    ///
    /// # Errors
    ///
    /// Fails if an errors occurs in the underlying writer.
    pub fn serialize<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        self.move_table.serialize(writer)?;
        self.phase_1_pattern_db.serialize(writer)?;
        self.phase_2_pattern_db.serialize(writer)?;
        Ok(())
    }

    /// Configure the maximum solution length of the solver.
    ///
    /// Generally, the solver can continue searching for shorter solutions after a first solution
    /// is found.
    /// This option determines what is considered "short enough".
    /// The solver returns immediately as soon as it finds a solution that is at most as long as
    /// the maximum solution length.
    ///
    /// Setting this option does not guarantee that the length solutions are less than or equal to
    /// the maximum solution length.
    /// The solver also stops the search if it reaches the timeout (see [`Self::set_timeout`]) or
    /// if it determines that shortest possible solution has been found (which may be longer than
    /// the maximum solution length).
    pub fn set_max_solution_length(&mut self, max_length: usize) {
        self.max_length = max_length;
    }

    /// Set the solver to immediately return once it has found a solution.
    ///
    /// Generally, the solver can continue searching for shorter solutions after a first solution
    /// is found.
    /// Setting the solver to accept the first solution disables this feature entirely.
    ///
    /// This is equivalent to configuring the maximum solution length to [`usize::MAX`] using
    /// [`Self::set_max_solution_length`].
    pub fn accept_first_solution(&mut self) {
        self.max_length = usize::MAX;
    }

    /// Set the solver to find optimal solutions.
    ///
    /// If this option is set, the solver searches until it can guarantee that it found the
    /// shortest possible solution or until it times out (see [`Self::set_timeout`]).
    ///
    /// [`Self::disable_timeout`] can be used in conjunction with this option to always search
    /// until an optimal solution is found, no matter the time it takes.
    /// This is not recommended however.
    /// Finding optimal solutions may take a very long time because this solver is not primarily
    /// designed to find optimal solutions.
    ///
    /// This is equivalent to configuring the maximum solution length to `0` using
    /// [`Self::set_max_solution_length`].
    pub fn set_optimal_solver(&mut self) {
        self.max_length = 0;
    }

    /// Disables the timeout mechanism of the solver.
    ///
    /// Setting this option forces the solver to always search until an optimal solution or a
    /// solution at most as long as the configured maximum solution length is found (see also
    /// [`Self::set_max_solution_length`]).
    pub fn disable_timeout(&mut self) {
        self.timeout = None;
    }

    /// Set a timeout for the solver.
    ///
    /// Generally, the solver can continue searching for shorter solutions after a first solution
    /// is found.
    /// Setting a timeout limits how long the solver is allowed to search.
    /// More precisely, if the time since the start of the search exceeds the configured timeout,
    /// the solver stops looking for shorter solutions and return the best solution it has found
    /// within this timeframe.
    /// However, if no solution has been found up to that point, the solver continues searching
    /// until it finds a first solution.
    ///
    /// Timeout can be disabled with [`Self::disable_timeout`].
    pub fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = Some(timeout);
    }

    /// Returns true if the timeout is reached.
    fn time_expired(&self, start_time: Instant) -> bool {
        if let Some(timeout) = self.timeout {
            start_time.elapsed() > timeout
        } else {
            false
        }
    }

    /// Find a solution to a 3x3x3 Rubik's Cube.
    ///
    /// See the [`struct-level documentation`](TwoPhaseSolver) for more information and examples.
    #[must_use]
    pub fn solve(&self, cube: &Rubiks3x3x3) -> Vec<Move> {
        let start_time = Instant::now();

        let cube = Rubiks3x3x3::from_symmetry(cube.centers.inverse()) * *cube;

        // If the maximum solution length is a large value, the overhead of solving rotated/inverse
        // configurations outweighs the benefits.
        // In that case we just search for solutions to the original configuration.
        let sym_solve = self.max_length <= two_phase::MAX_SYM_SOLVE_SOLUTION_LENGTH;

        // By rotating the cube along a space diagonal we find different phase 1 solutions.
        // Furthermore, we can also search the inverse configuration and yet again get more
        // solutions.
        //
        // This optimization speeds up the search significantly.
        //
        // This trick is inspired by Kociemba's python implementation (accessed 2025-08-13):
        // https://github.com/hkociemba/RubiksCube-TwophaseSolver
        let sym_1 = CubeSymmetry::X1 * CubeSymmetry::Y1;
        let sym_2 = sym_1 * sym_1;
        let cubes = if sym_solve {
            let sym_cube_1 = Rubiks3x3x3::from_symmetry(sym_1);
            let sym_cube_2 = Rubiks3x3x3::from_symmetry(sym_2);
            let inverse = cube.inverse();
            [
                cube,
                sym_cube_1 * cube * sym_cube_2,
                sym_cube_2 * cube * sym_cube_1,
                inverse,
                sym_cube_1 * inverse * sym_cube_2,
                sym_cube_2 * inverse * sym_cube_1,
            ]
        } else {
            [cube; 6]
        };

        let sym_indices = if sym_solve { 0..6 } else { 0..1 };

        let mut phase_2_indices = [Phase2Indices::UNINITIALIZED; 6];
        let mut corner_orientation = [0; 6];
        let mut edge_orientation = [0; 6];
        let mut e_edge_permutation = [0; 6];
        let mut distance_phase_1 = [0; 6];
        let mut min_distance_phase_1 = usize::MAX;
        for i in sym_indices.clone() {
            phase_2_indices[i] = Phase2Indices {
                corner_permutation: cubes[i].corners.permutation.to_index(),
                u_edge_permutation: cubes[i].edges.get_u_edge_permutation_index(),
                d_edge_permutation: cubes[i].edges.get_d_edge_permutation_index(),
            };
            corner_orientation[i] = cubes[i].corners.orientation.to_index();
            edge_orientation[i] = cubes[i].edges.orientation.to_index();
            e_edge_permutation[i] = cubes[i].edges.get_e_edge_permutation_index();
            distance_phase_1[i] = self.phase_1_pattern_db.distance(
                corner_orientation[i],
                edge_orientation[i],
                e_edge_permutation[i],
            );
            if distance_phase_1[i] < min_distance_phase_1 {
                min_distance_phase_1 = distance_phase_1[i];
            }
        }

        let mut shortest_solution = [0; Self::MAX_SOLUTION_LENGTH];
        let mut shortest_solution_len = NO_SOLUTION_FOUND;
        let mut moves_buffer = [0; Self::MAX_SOLUTION_LENGTH];
        let mut prev_shortest_solution_len = NO_SOLUTION_FOUND;
        let mut shortest_solution_sym = 6;
        'outer: for phase_1_length in min_distance_phase_1..=rubiks3x3x3::MAX_SOLUTION_LENGTH {
            // TODO: Is this check even necessary?
            if phase_1_length >= shortest_solution_len {
                // We found the shortest possible solution, we can stop the search
                break;
            }

            for i in sym_indices.clone() {
                if distance_phase_1[i] > phase_1_length {
                    continue;
                }
                let result = self.search_phase_1(
                    &phase_2_indices[i],
                    &mut shortest_solution,
                    &mut shortest_solution_len,
                    &mut moves_buffer,
                    corner_orientation[i],
                    edge_orientation[i],
                    e_edge_permutation[i],
                    distance_phase_1[i],
                    0,
                    phase_1_length,
                    start_time,
                );
                if shortest_solution_len != prev_shortest_solution_len {
                    // We only accept solutions that are shorter.
                    // Entering this if statement therefore means we found a new solution in the
                    // previous search.
                    prev_shortest_solution_len = shortest_solution_len;
                    shortest_solution_sym = i;
                }
                if result == Phase1Result::Stop {
                    break 'outer;
                }
                if (shortest_solution_len != NO_SOLUTION_FOUND) && self.time_expired(start_time) {
                    break 'outer;
                }
            }
        }

        debug_assert_ne!(shortest_solution_len, NO_SOLUTION_FOUND);

        let solution = shortest_solution[..shortest_solution_len]
            .iter()
            .map(|mov| {
                let mov = two_phase::MOVES[*mov as usize];
                // Cube may have been rotated, transform the solution accordingly.
                match shortest_solution_sym % 3 {
                    0 => mov,
                    1 => rubiksNxNxN::symmetry_conjugate_move(mov, sym_1),
                    2 => rubiksNxNxN::symmetry_conjugate_move(mov, sym_2),
                    _ => unreachable!(),
                }
            });

        // Cube may have been inverted, transform the solution accordingly.
        if shortest_solution_sym < 3 {
            solution.collect()
        } else {
            solution.rev().map(Move::inverse).collect()
        }
    }

    // TODO: This function shouldn't need distance as argument
    #[expect(clippy::too_many_arguments)]
    fn search_phase_1(
        &self,
        phase_2_indices: &Phase2Indices,
        shortest_solution: &mut [u8],
        shortest_solution_len: &mut usize,
        solution: &mut [u8],
        corner_orientation: usize,
        edge_orientation: usize,
        e_edge_permutation: usize,
        distance: usize,
        depth: usize,
        phase_1_length: usize,
        start_time: Instant,
    ) -> Phase1Result {
        if depth == phase_1_length {
            // If we are here, phase 1 is solved
            debug_assert_eq!(corner_orientation, 0);
            debug_assert_eq!(edge_orientation, 0);
            debug_assert!(e_edge_permutation < index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2);
            debug_assert!(phase_1_length < *shortest_solution_len);

            // TODO: Phase 1 solution pair optimization? Is it worth it?

            let max_phase_2_length = cmp::min(
                *shortest_solution_len - 1 - phase_1_length,
                two_phase::LIMIT_PHASE_2_LENGTH,
            );

            let mut corner_permutation = phase_2_indices.corner_permutation;
            for i in 0..phase_1_length {
                let mov = solution[i] as usize;
                corner_permutation = self
                    .move_table
                    .apply_move_corner_permutation(corner_permutation, mov);
            }
            let corner_e_slice_distance = self
                .phase_2_pattern_db
                .corner_e_slice_distance(corner_permutation, e_edge_permutation);

            // TODO: This doesn't seem to provide any improvement. Remove this? Analzye more in
            // depth.
            if corner_e_slice_distance > max_phase_2_length {
                return Phase1Result::Continue;
            }

            let mut u_edge_permutation = phase_2_indices.u_edge_permutation;
            let mut d_edge_permutation = phase_2_indices.d_edge_permutation;
            for i in 0..phase_1_length {
                let mov = solution[i] as usize;
                u_edge_permutation = self
                    .move_table
                    .apply_move_u_edge_permutation(u_edge_permutation, mov);
                d_edge_permutation = self
                    .move_table
                    .apply_move_d_edge_permutation(d_edge_permutation, mov);
            }
            let ud_edge_permutation = index_mappings::combine_u_and_d_edge_permutation_indices(
                u_edge_permutation,
                d_edge_permutation,
            );

            let distance_phase_2 = self
                .phase_2_pattern_db
                .distance(corner_permutation, ud_edge_permutation);

            for phase_2_length in distance_phase_2..=max_phase_2_length {
                let length = phase_1_length + phase_2_length;
                let solution_found = self.search_phase_2(
                    solution,
                    corner_permutation,
                    ud_edge_permutation,
                    e_edge_permutation,
                    depth,
                    length,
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

            if (*shortest_solution_len != NO_SOLUTION_FOUND) && self.time_expired(start_time) {
                return Phase1Result::Stop;
            }
        } else {
            for mov in 0..two_phase::NUM_MOVES_PHASE_1 {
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
                if (distance == 0) && (phase_1_length - depth < 5) {
                    return Phase1Result::Continue;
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
                    .apply_move_corner_orientation(corner_orientation, mov);
                let new_edge_orientation = self
                    .move_table
                    .apply_move_edge_orientation(edge_orientation, mov);
                let new_e_edge_permutation = self
                    .move_table
                    .apply_move_e_edge_permutation(e_edge_permutation, mov);

                let new_distance = self.phase_1_pattern_db.distance(
                    new_corner_orientation,
                    new_edge_orientation,
                    new_e_edge_permutation,
                );
                if new_distance + depth >= phase_1_length {
                    continue;
                }

                solution[depth] = mov as u8;
                let result = self.search_phase_1(
                    phase_2_indices,
                    shortest_solution,
                    shortest_solution_len,
                    solution,
                    new_corner_orientation,
                    new_edge_orientation,
                    new_e_edge_permutation,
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
        corner_permutation: usize,
        ud_edge_permutation: usize,
        e_edge_permutation: usize,
        depth: usize,
        length: usize,
    ) -> bool {
        if (depth == length) && (e_edge_permutation == 0) {
            // If we are here, phase 2 is solved
            debug_assert_eq!(corner_permutation, 0);
            debug_assert_eq!(ud_edge_permutation, 0);

            // We found a solution, return true
            true
        } else {
            for phase_2_mov in 0..two_phase::NUM_MOVES_PHASE_2 {
                let mov = two_phase::phase_2_move_to_phase_1_move_index(phase_2_mov);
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
                let new_e_edge_permutation = self
                    .move_table
                    .apply_move_e_edge_permutation(e_edge_permutation, mov);

                let new_distance = self
                    .phase_2_pattern_db
                    .distance(new_corner_permutation, new_ud_edge_permutation);
                if new_distance + depth >= length {
                    continue;
                }
                debug_assert!(new_distance < two_phase::LIMIT_PHASE_2_LENGTH);

                let corner_e_slice_distance = self
                    .phase_2_pattern_db
                    .corner_e_slice_distance(new_corner_permutation, new_e_edge_permutation);
                if corner_e_slice_distance + depth >= length {
                    continue;
                }

                solution[depth] = mov as u8;
                let solution_found = self.search_phase_2(
                    solution,
                    new_corner_permutation,
                    new_ud_edge_permutation,
                    new_e_edge_permutation,
                    depth + 1,
                    length,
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
    use {
        super::*,
        crate::alg::{Alg, ApplyMove},
        std::sync::LazyLock,
    };

    #[cfg(feature = "rand")]
    use {
        rand::{Rng, SeedableRng},
        rand_chacha::ChaCha8Rng,
    };

    pub static SOLVER_INSTANCE: LazyLock<TwoPhaseSolver> = LazyLock::new(|| TwoPhaseSolver {
        move_table: MoveTable::new(),
        phase_1_pattern_db: two_phase::phase_1_pattern_database::tests::INSTANCE.clone(),
        phase_2_pattern_db: two_phase::phase_2_pattern_database::tests::INSTANCE.clone(),
        max_length: 0,
        timeout: None,
    });

    #[test]
    fn solve_identity() {
        let mut solver = SOLVER_INSTANCE.clone();
        solver.set_optimal_solver();
        solver.disable_timeout();
        assert_eq!(solver.solve(&Rubiks3x3x3::IDENTITY).len(), 0);
    }

    #[cfg(feature = "rand")]
    #[test]
    fn solve_random() {
        const REPS: usize = 20000;

        let mut solver = SOLVER_INSTANCE.clone();
        solver.disable_timeout();
        solver.accept_first_solution();
        let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_12_16);
        for _ in 0..REPS {
            let cube: Rubiks3x3x3 = rng.random();
            let solution = solver.solve(&cube);
            assert_eq!(cube.apply_alg(solution), Rubiks3x3x3::IDENTITY);
        }
    }

    #[test]
    fn solve_superflip() {
        let mut solver = SOLVER_INSTANCE.clone();
        solver.disable_timeout();
        solver.accept_first_solution();
        let superflip_solution = solver.solve(&Rubiks3x3x3::SUPERFLIP);
        assert_eq!(
            Rubiks3x3x3::SUPERFLIP.apply_alg(superflip_solution),
            Rubiks3x3x3::IDENTITY
        );
    }

    #[test]
    fn solve_rotated_sune() {
        let mut solver = SOLVER_INSTANCE.clone();
        solver.disable_timeout();
        solver.set_optimal_solver();
        let scramble: Alg<_> = "R U R' U R U2 R' z".parse().unwrap();
        let cube = Rubiks3x3x3::from_alg(&scramble);
        let solution = solver.solve(&cube);
        let expected_solution: Alg<_> = "D R2 D' R' D R' D'".parse().unwrap();
        assert_eq!(solution, expected_solution.into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn solve_mirrored_niklas() {
        let mut solver = SOLVER_INSTANCE.clone();
        solver.disable_timeout();
        solver.set_optimal_solver();
        let scramble: Alg<_> = "R U' L' U R' U' L U".parse().unwrap();
        let cube = Rubiks3x3x3::from_alg(&scramble)
            * Rubiks3x3x3::from_symmetry(CubeSymmetry::YZ_PLANE_REFLECTION);
        let solution = solver.solve(&cube);
        let expected_solution: Alg<_> = "B U' F' U B' U' F U".parse().unwrap();
        assert_eq!(solution, expected_solution.into_iter().collect::<Vec<_>>());
    }

    #[cfg(feature = "rand")]
    #[test]
    fn optimal_solver() {
        const REPS: usize = 50;

        let mut solver = SOLVER_INSTANCE.clone();
        solver.disable_timeout();
        solver.set_optimal_solver();
        let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_20_23);
        for len in 1..=12 {
            for _ in 0..REPS {
                let mut cube = Rubiks3x3x3::new();
                let mut moves = Vec::new();
                for _ in 0..len {
                    let mov = two_phase::MOVES[rng.random_range(0..18)];
                    cube.apply_move_mut(mov);
                    moves.push(mov);
                }
                let solution = solver.solve(&cube);
                let solution_alg = Alg::from_moves(&solution);
                let scramble_alg = Alg::from_moves(moves);
                assert!(
                    solution.len() <= len,
                    "len: {len}, scramble: {scramble_alg}, solution: {solution_alg}"
                );
                assert_eq!(cube.apply_alg(solution), Rubiks3x3x3::IDENTITY);
            }
        }
    }
}
