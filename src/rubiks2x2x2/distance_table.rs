use {
    crate::rubiks2x2x2::{
        MAX_SOLUTION_LENGTH, MoveTable, NUM_MOVES, NUM_ORIENTATIONS, NUM_PERMUTATIONS,
    },
    std::sync::Arc,
};

/// Stores the minimum distance to the solved state for each state of the 2x2x2 Rubik's Cube.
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

    /// Create a new [`DistanceTable`].
    #[allow(clippy::missing_panics_doc, reason = "never panics")]
    #[must_use]
    pub fn new(move_table: &MoveTable) -> Self {
        // Initialization is split into three phases as a performance optimization.
        // Depending on the distance to the solved cube, different initialization methods are more
        // efficient.
        // By applying these optimizations, the initialization time can roughly be cut in half.

        let mut distance_table = vec![0xFF; NUM_PERMUTATIONS * NUM_ORIENTATIONS / 2];
        // The solved state is at index 0 and is distance 0 away from the solved state.
        distance_table[0] = 0xF0;

        Self::depth_first_init(&mut distance_table, move_table, 0, 0, 1, NUM_MOVES);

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
                    if (distance_table[index / 2] >> (4 * (index & 1))) & 0xF == depth - 1 {
                        for mov in 0..NUM_MOVES {
                            let new_orientation = new_orientations[mov];
                            let new_permutation =
                                move_table.apply_move_permutation(permutation as u16, mov) as usize;
                            let new_index = new_orientation * NUM_PERMUTATIONS + new_permutation;
                            let shift = 4 * (new_index & 1);
                            if (distance_table[new_index / 2] >> shift) & 0xF == 0xF {
                                distance_table[new_index / 2] = (distance_table[new_index / 2]
                                    & !(0xF << shift))
                                    | (depth << shift);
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
                    if (distance_table[index / 2] >> shift) & 0xF == 0xF {
                        for mov in 0..NUM_MOVES {
                            let prev_orientation = prev_orientations[mov];
                            let prev_permutation =
                                move_table.apply_move_permutation(permutation as u16, mov) as usize;
                            let prev_index = prev_orientation * NUM_PERMUTATIONS + prev_permutation;
                            if (distance_table[prev_index / 2] >> (4 * (prev_index & 1))) & 0xF
                                == depth - 1
                            {
                                distance_table[index / 2] = (distance_table[index / 2]
                                    & !(0xF << shift))
                                    | (depth << shift);
                                break;
                            }
                        }
                    }
                }
            }
        }

        Self {
            distance_table: Arc::from(distance_table),
        }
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

    pub fn distance(&self, orientation: u16, permutation: u16) -> usize {
        let index = (orientation as usize) * NUM_PERMUTATIONS + (permutation as usize);
        ((self.distance_table[index / 2] >> (4 * (index & 1))) & 0xF) as usize
    }

    #[cfg(test)]
    pub fn distance_cube(&self, cube: &crate::rubiks2x2x2::Rubiks2x2x2) -> usize {
        let cube = cube.to_fixed_isomorphic();
        let orientation = crate::rubiks2x2x2::move_table::orientation_to_index(&cube);
        let permutation = crate::rubiks2x2x2::move_table::permutation_to_index(&cube);
        self.distance(orientation, permutation)
    }
}

#[cfg(test)]
mod tests {
    use {
        super::*,
        crate::{
            alg::{Alg, Move},
            rubiks2x2x2::Rubiks2x2x2,
        },
    };

    #[test]
    fn test() {
        let distance_table = DistanceTable::new(&MoveTable::new());
        // The solved cube requires 0 moves to solve.
        let solved = Rubiks2x2x2::new();
        assert_eq!(distance_table.distance_cube(&solved), 0);
        // A rotation of the solved cube is still solved.
        let rotated_solved = Rubiks2x2x2::new().apply_move(Move::Z2).unwrap();
        assert_eq!(distance_table.distance_cube(&rotated_solved), 0);
        // The sexy move requires 4 half turn moves to solve.
        let sexy = Rubiks2x2x2::new()
            .apply_alg("R U R' U'".parse::<Alg>().unwrap())
            .unwrap();
        assert_eq!(distance_table.distance_cube(&sexy), 4);
        // And this is one of the hard 11-move posiitons.
        let hard = Rubiks2x2x2::new()
            .apply_alg("R2 U R' F U F2 R' U F U2 F'".parse::<Alg>().unwrap())
            .unwrap();
        assert_eq!(distance_table.distance_cube(&hard), 11);
    }
}
