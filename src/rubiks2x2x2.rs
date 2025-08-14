//! 2x2x2 Rubik's Cube and related functionality
//!
//! The core class of this module is [`Rubiks2x2x2`], an efficient implementation of a 2x2x2
//! Rubik's Cube.
//! Please refer to the documentation of the struct for more details.
//!
//! # Solvers
//!
//! This module also provides solvers for the 2x2x2 Rubik's Cube.
//! As the following table shows, the solvers are very performant and require only little
//! resources.
//!
//! | Solver                  | Time per Solve | Memory Requirement | Optimal Solver |
//! |-------------------------|----------------|--------------------|----------------|
//! | [`HeuristicSolver`]     |       ~ 100 µs |            107 KiB |            yes |
//! | [`DistanceTableSolver`] |       ~ 360 ns |           1.85 MiB |            yes |
//!
//! "Time per Solve" will obviously be different depending on the machine running the solver.
//! That column only serves as a rough comparison of the relative performance of the solvers.
//!
//! Unless solving performance is crucial, a [`HeuristicSolver`] is a sane default to choose.
//! The reason for this is that the faster [`DistanceTableSolver`] requires the creation of a
//! [`DistanceTable`] which is an expensive operation that is likely to dominate the time needed to
//! actually generate solutions.
//! The [`HeuristicSolver`] on the other hand uses a [`PatternDatabase`] instead of a
//! [`DistanceTable`], which is very cheap to build and also requires significantly less memory.
//!
//! Refer to the documentation of the solvers for more details on the implementations.
//!
// TODO: Improve benchmark time documentation

use {
    crate::{
        alg::{
            ApplyMoveError, ApplyMoveErrorKind, Move,
            moves::{Axis, Face, MoveKind},
        },
        groups::{Orientation, Permutation},
    },
    std::{
        fmt::{self, Debug, Formatter},
        ops::{Mul, MulAssign},
    },
};

#[cfg(feature = "rand")]
use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
};

mod distance_table;
pub use distance_table::DistanceTable;

mod distance_table_solver;
pub use distance_table_solver::DistanceTableSolver;

mod distance_table_solver_builder;
pub use distance_table_solver_builder::DistanceTableSolverBuilder;

mod fixed2x2x2;
pub use fixed2x2x2::Fixed2x2x2;

mod heuristic_solver;
pub use heuristic_solver::HeuristicSolver;

mod heuristic_solver_builder;
pub use heuristic_solver_builder::HeuristicSolverBuilder;

mod indexed2x2x2;
use indexed2x2x2::Indexed2x2x2;

mod move_table;
pub use move_table::MoveTable;

mod pattern_database;
pub use pattern_database::PatternDatabase;

/// God's number for the 2x2x2 Rubik's Cube in the half turn metric.
///
/// Every configuration of the 2x2x2 cube can be solved in 11 moves or fewer.
pub const MAX_SOLUTION_LENGTH: usize = 11;

const NUM_ORIENTATIONS: usize = 729;
const NUM_PERMUTATIONS: usize = 5040;
const NUM_MOVES: usize = 9;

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

// TODO: Add documentation
/// A 2x2x2 Rubik's Cube.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Rubiks2x2x2 {
    pub(crate) orientation: Orientation<8, 3>,
    pub(crate) permutation: Permutation<8>,
}

pub(crate) const URF: usize = 0;
pub(crate) const ULF: usize = 1;
pub(crate) const ULB: usize = 2;
pub(crate) const URB: usize = 3;
pub(crate) const DRF: usize = 4;
pub(crate) const DLF: usize = 5;
pub(crate) const DRB: usize = 6;
pub(crate) const DLB: usize = 7;

const U1: usize = 0;
const U2: usize = 1;
const U3: usize = 2;
const U4: usize = 3;
const R1: usize = 4;
const R2: usize = 5;
const R3: usize = 6;
const R4: usize = 7;
const F1: usize = 8;
const F2: usize = 9;
const F3: usize = 10;
const F4: usize = 11;
const D1: usize = 12;
const D2: usize = 13;
const D3: usize = 14;
const D4: usize = 15;
const L1: usize = 16;
const L2: usize = 17;
const L3: usize = 18;
const L4: usize = 19;
const B1: usize = 20;
const B2: usize = 21;
const B3: usize = 22;
const B4: usize = 23;

const FACELET_POSITIONS: [[usize; 3]; 8] = [
    /* URF */ [U4, R1, F2],
    /* ULF */ [U3, F1, L2],
    /* ULB */ [U1, L1, B2],
    /* URB */ [U2, B1, R2],
    /* DRF */ [D2, F4, R3],
    /* DLF */ [D1, L4, F3],
    /* DRB */ [D4, R4, B3],
    /* DLB */ [D3, B4, L3],
];

const FACELET_CHARS: [[char; 3]; 8] = [
    /* URF */ ['U', 'R', 'F'],
    /* ULF */ ['U', 'F', 'L'],
    /* ULB */ ['U', 'L', 'B'],
    /* URB */ ['U', 'B', 'R'],
    /* DRF */ ['D', 'F', 'R'],
    /* DLF */ ['D', 'L', 'F'],
    /* DRB */ ['D', 'R', 'B'],
    /* DLB */ ['D', 'B', 'L'],
];

impl Rubiks2x2x2 {
    /// The number of possible states of a 2x2x2 Rubik's Cube (including isomorphic states).
    pub const NUM_STATES_ISOMORPHIC: usize = 88_179_840; // 8! * 3**7

    /// The number of unique states of a 2x2x2 Rubik's Cube (excluding isomorphic states).
    ///
    /// The number of unique states is the total number of possible states including rotated
    /// (isomorphic) states divided by the number of rotational symmetries.
    /// ```
    /// use cubers::{groups::CubeSymmetry, rubiks2x2x2::Rubiks2x2x2};
    /// assert_eq!(
    ///     Rubiks2x2x2::NUM_STATES_UNIQUE,
    ///     Rubiks2x2x2::NUM_STATES_ISOMORPHIC / CubeSymmetry::ORDER_ORIENTATION_PRESERVING,
    /// );
    /// ```
    pub const NUM_STATES_UNIQUE: usize = Fixed2x2x2::NUM_STATES;

    /// Create a new [`Rubiks2x2x2`]. Returns [`Self::IDENTITY`].
    #[must_use]
    pub const fn new() -> Self {
        Self::IDENTITY
    }

    // TODO: Finish documentation
    /// Creates a cube from a facelet string.
    ///
    /// The facelet positions are defined as follows:
    /// ```plaintext
    ///          |********|
    ///          |*U1**U2*|
    ///          |********|
    ///          |*U3**U4*|
    ///          |********|
    /// |********|********|********|********|
    /// |*L1**L2*|*F1**F2*|*R1**R2*|*B1**B2*|
    /// |********|********|********|********|
    /// |*L3**L4*|*F3**F4*|*R3**R4*|*B3**B4*|
    /// |********|********|********|********|
    ///          |********|
    ///          |*D1**D2*|
    ///          |********|
    ///          |*D3**D4*|
    ///          |********|
    /// ```
    #[must_use]
    pub fn from_facelet_string(facelet_str: &str) -> Option<Self> {
        let facelets = facelet_str.as_bytes();
        if facelets.len() != 24 {
            return None;
        }

        let mut permutation = [0; 8];
        let mut orientation = [0; 8];

        for i in 0..8 {
            let mut cubie_facelets = FACELET_POSITIONS[i].map(|pos| facelets[pos]);

            let mut rot = 0;
            while cubie_facelets[0] != b'U' && cubie_facelets[0] != b'D' {
                cubie_facelets.rotate_left(1);
                rot += 1;
                if rot == 3 {
                    return None;
                }
            }

            let (expected_facelet_2, cubie) = match (cubie_facelets[0], cubie_facelets[1]) {
                (b'U', b'R') => (b'F', URF),
                (b'U', b'F') => (b'L', ULF),
                (b'U', b'L') => (b'B', ULB),
                (b'U', b'B') => (b'R', URB),
                (b'D', b'F') => (b'R', DRF),
                (b'D', b'L') => (b'F', DLF),
                (b'D', b'R') => (b'B', DRB),
                (b'D', b'B') => (b'L', DLB),
                _ => {
                    return None;
                }
            };

            if cubie_facelets[2] != expected_facelet_2 {
                return None;
            }

            orientation[i] = rot;
            permutation[i] = cubie;
        }

        Some(Self {
            orientation: Orientation::try_from(orientation).ok()?,
            permutation: Permutation::try_from(permutation).ok()?,
        })
    }

    /// Return the facelet string of this cube.
    ///
    /// See [`Self::from_facelet_string`] for the definition of a facelet string.
    #[must_use]
    pub fn to_facelet_string(&self) -> String {
        let perm = self.permutation.as_array();
        let orie = self.orientation.as_array();
        let facelet =
            |pos: usize, rot: u8| FACELET_CHARS[perm[pos]][(3 + rot - orie[pos]) as usize % 3];
        [
            /* U1 */ facelet(ULB, 0),
            /* U2 */ facelet(URB, 0),
            /* U3 */ facelet(ULF, 0),
            /* U4 */ facelet(URF, 0),
            /* R1 */ facelet(URF, 1),
            /* R2 */ facelet(URB, 2),
            /* R3 */ facelet(DRF, 2),
            /* R4 */ facelet(DRB, 1),
            /* F1 */ facelet(ULF, 1),
            /* F2 */ facelet(URF, 2),
            /* F3 */ facelet(DLF, 2),
            /* F4 */ facelet(DRF, 1),
            /* D1 */ facelet(DLF, 0),
            /* D2 */ facelet(DRF, 0),
            /* D3 */ facelet(DLB, 0),
            /* D4 */ facelet(DRB, 0),
            /* L1 */ facelet(ULB, 1),
            /* L2 */ facelet(ULF, 2),
            /* L3 */ facelet(DLB, 2),
            /* L4 */ facelet(DLF, 1),
            /* B1 */ facelet(URB, 1),
            /* B2 */ facelet(ULB, 2),
            /* B3 */ facelet(DRB, 2),
            /* B4 */ facelet(DLB, 1),
        ]
        .into_iter()
        .collect()
    }

    /// Test if this cube is solved.
    ///
    /// This will also return true if the cube is rotated.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::{Alg, Move}, rubiks2x2x2::Rubiks2x2x2};
    /// // The identity is solved.
    /// assert!(Rubiks2x2x2::IDENTITY.is_solved());
    ///
    /// // If we rotate a cube, it is still solved.
    /// let alg = "x y2".parse::<Alg>().unwrap();
    /// let rot_cube = Rubiks2x2x2::new().apply_alg(&alg).unwrap();
    /// assert!(rot_cube.is_solved());
    ///
    /// // But if we apply a move, the cube is not solved anymore.
    /// let mov_cube = Rubiks2x2x2::new().apply_move(Move::F3).unwrap();
    /// assert!(!mov_cube.is_solved());
    /// ```
    #[must_use]
    pub fn is_solved(&self) -> bool {
        self.to_fixed_isomorphic() == Fixed2x2x2::IDENTITY
    }

    /// Apply a [`Move`] to the cube.
    ///
    /// # Errors
    ///
    /// Fails if the move cannot be applied to a 2x2x2 cube.
    /// This is the case for example if the move is a wide move or a slice move.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// assert!(Rubiks2x2x2::new().apply_move("Dw'".parse().unwrap()).is_err());
    /// assert!(Rubiks2x2x2::new().apply_move(Move::M2).is_err());
    /// ```
    pub fn apply_move(self, mov: Move) -> Result<Self, ApplyMoveError> {
        let turn = match mov.kind {
            MoveKind::FaceTurn(face) => match (face, mov.num_turns()) {
                (Face::U, 1) => Self::U1,
                (Face::U, 2) => Self::U2,
                (Face::U, 3) => Self::U3,
                (Face::R, 1) => Self::R1,
                (Face::R, 2) => Self::R2,
                (Face::R, 3) => Self::R3,
                (Face::F, 1) => Self::F1,
                (Face::F, 2) => Self::F2,
                (Face::F, 3) => Self::F3,
                (Face::D, 1) => Self::D1,
                (Face::D, 2) => Self::D2,
                (Face::D, 3) => Self::D3,
                (Face::L, 1) => Self::L1,
                (Face::L, 2) => Self::L2,
                (Face::L, 3) => Self::L3,
                (Face::B, 1) => Self::B1,
                (Face::B, 2) => Self::B2,
                (Face::B, 3) => Self::B3,
                _ => unreachable!(),
            },
            MoveKind::OuterBlockMove { .. } => {
                return Err(ApplyMoveError::with_message(
                    ApplyMoveErrorKind::NotCompatible,
                    "Wide moves cannot be applied to a 2x2x2 Rubik's Cube",
                ));
            }
            MoveKind::Rotation(axis) => match (axis, mov.num_turns()) {
                (Axis::X, 1) => Self::X1,
                (Axis::X, 2) => Self::X2,
                (Axis::X, 3) => Self::X3,
                (Axis::Y, 1) => Self::Y1,
                (Axis::Y, 2) => Self::Y2,
                (Axis::Y, 3) => Self::Y3,
                (Axis::Z, 1) => Self::Z1,
                (Axis::Z, 2) => Self::Z2,
                (Axis::Z, 3) => Self::Z3,
                _ => unreachable!(),
            },
            MoveKind::SliceMove(_) => {
                return Err(ApplyMoveError::with_message(
                    ApplyMoveErrorKind::NotCompatible,
                    "Slice moves cannot be applied to a 2x2x2 Rubik's Cube",
                ));
            }
        };
        Ok(self * turn)
    }

    /// Apply a sequence of [`Move`]s to the cube.
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::{
    ///     alg::{Alg, Move},
    ///     rubiks2x2x2::Rubiks2x2x2,
    /// };
    ///
    /// let move_seq = [Move::R1, Move::U1, Move::R3, Move::U3];
    /// let alg = "R U R' U'".parse::<Alg>().unwrap();
    ///
    /// // All of the following are equivalent:
    ///
    /// // Variant 1: Apply single moves
    /// let mut cube_v1 = Rubiks2x2x2::new();
    /// for mov in move_seq {
    ///     cube_v1 = cube_v1.apply_move(mov).unwrap();
    /// }
    ///
    /// // Variant 2: Apply sequence of moves
    /// let cube_v2 = Rubiks2x2x2::new().apply_alg(move_seq).unwrap();
    ///
    /// // Variant 3: Apply alg
    /// let cube_v3 = Rubiks2x2x2::new().apply_alg(&alg).unwrap();
    ///
    /// assert_eq!(cube_v1, cube_v2);
    /// assert_eq!(cube_v2, cube_v3);
    /// ```
    ///
    /// # Errors
    ///
    /// Fails if any move in the alg cannot be applied to a 2x2x2 cube.
    /// This is the case for example if the alg contains a wide move or a slice move.
    ///
    /// ```
    /// # use cubers::{alg::Alg, rubiks2x2x2::Rubiks2x2x2};
    /// assert!(Rubiks2x2x2::new().apply_alg("Rw2".parse::<Alg>().unwrap()).is_err());
    /// assert!(Rubiks2x2x2::new().apply_alg("M' U2 M".parse::<Alg>().unwrap()).is_err());
    /// ```
    pub fn apply_alg<A: IntoIterator<Item = Move>>(
        mut self,
        alg: A,
    ) -> Result<Self, ApplyMoveError> {
        for mov in alg {
            self = self.apply_move(mov)?;
        }
        Ok(self)
    }

    /// Get the inverse of this group element.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::Alg, rubiks2x2x2::Rubiks2x2x2};
    /// // The inverse of the identity is the identity.
    /// assert_eq!(Rubiks2x2x2::IDENTITY.inverse(), Rubiks2x2x2::IDENTITY);
    ///
    /// // The inverse sexy move is the inverse of the sexy move (obviously)
    /// let sexy_alg = "R U R' U'".parse::<Alg>().unwrap();
    /// let inv_sexy_alg = "U R U' R'".parse::<Alg>().unwrap();
    /// let sexy = Rubiks2x2x2::new().apply_alg(&sexy_alg).unwrap();
    /// let inv_sexy = Rubiks2x2x2::new().apply_alg(&inv_sexy_alg).unwrap();
    /// assert_eq!(sexy.inverse(), inv_sexy);
    /// assert_eq!(sexy, inv_sexy.inverse());
    /// // This means that if we multiply the two, we get the identity.
    /// assert_eq!(sexy * inv_sexy, Rubiks2x2x2::IDENTITY);
    /// assert_eq!(inv_sexy * sexy, Rubiks2x2x2::IDENTITY);
    ///
    /// // The T perm is its own inverse
    /// let alg = "R U R' U' R' F R2 U' R' U' R U R' F'".parse::<Alg>().unwrap();
    /// let t_perm = Rubiks2x2x2::new().apply_alg(&alg).unwrap();
    /// assert_eq!(t_perm.inverse(), t_perm);
    /// ```
    #[must_use]
    pub const fn inverse(&self) -> Self {
        let permutation = self.permutation.inverse();
        Self {
            permutation,
            orientation: Orientation::const_mul(&permutation, &self.orientation.inverse()),
        }
    }

    /// Converts this 2x2x2 to an isomorphic [`Fixed2x2x2`] state.
    ///
    /// Essentially, what this function does is equivalent to changing the stickers of the `DLB`
    /// corner such that this corner solved and then change the colors of all other stickers in an
    /// analoguous fashion such that the puzzle remains the same up to a change of color scheme.
    /// That is, a solution to the original puzzle will still be a solution to the resulting
    /// puzzle.
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::{rubiks2x2x2::Rubiks2x2x2, alg::Alg};
    ///
    /// // Set up a cube that can be solved using F' U' R'.
    /// let scramble = "x2 y R U F".parse::<Alg>().unwrap();
    /// let solution = "F' U' R'".parse::<Alg>().unwrap();
    /// let cube = Rubiks2x2x2::new().apply_alg(&scramble).unwrap();
    /// assert!(cube.apply_alg(&solution).unwrap().is_solved());
    ///
    /// let fixed = cube.to_fixed_isomorphic();
    /// // The resulting cube is isomorphic to the original cube, that is, any solution to the
    /// // original cube is also a solution to the new one.
    /// assert!(fixed.apply_alg(&solution).unwrap().is_solved());
    ///
    /// // The difference between the original cube and the fixed one lies in a prior rotation:
    /// // We take the same cube, but without a prior rotation ...
    /// let scramble_no_rot = "R U F".parse::<Alg>().unwrap();
    /// let cube_no_rot = Rubiks2x2x2::new().apply_alg(&scramble_no_rot).unwrap();
    /// // ... and observe that fixing the cube is the same as removing the prior rotations.
    /// assert_eq!(cube_no_rot, Rubiks2x2x2::from(fixed));
    /// ```
    #[allow(clippy::missing_panics_doc, reason = "never panics")]
    #[must_use]
    pub fn to_fixed_isomorphic(&self) -> Fixed2x2x2 {
        let facelet_string = self.to_facelet_string();
        let facelets = facelet_string.as_bytes();
        let d3 = facelets[14];
        let l3 = facelets[18];
        let b4 = facelets[23];
        let facelet_to_index = |facelet| match facelet {
            b'U' => 0,
            b'R' => 1,
            b'F' => 2,
            b'D' => 3,
            b'L' => 4,
            b'B' => 5,
            _ => unreachable!(),
        };
        let mut mappings = [0; 6];
        mappings[facelet_to_index(d3)] = b'D';
        mappings[facelet_to_index(l3)] = b'L';
        mappings[facelet_to_index(b4)] = b'B';
        mappings[(facelet_to_index(d3) + 3) % 6] = b'U';
        mappings[(facelet_to_index(l3) + 3) % 6] = b'R';
        mappings[(facelet_to_index(b4) + 3) % 6] = b'F';
        let restickered = facelets
            .iter()
            .map(|facelet| {
                char::from(match facelet {
                    b'U' => mappings[0],
                    b'R' => mappings[1],
                    b'F' => mappings[2],
                    b'D' => mappings[3],
                    b'L' => mappings[4],
                    b'B' => mappings[5],
                    _ => unreachable!(),
                })
            })
            .collect::<String>();
        (&Rubiks2x2x2::from_facelet_string(&restickered).expect("always a valid facelet string"))
            .try_into()
            .expect("always works after restickering")
    }

    /// `const` [`Mul`] implementation
    pub(crate) const fn const_mul(&mut self, rhs: &Self) {
        let mut new_orientation = rhs.orientation;
        new_orientation.const_add(&Orientation::const_mul(&rhs.permutation, &self.orientation));
        self.orientation = new_orientation;
        self.permutation = rhs.permutation.const_mul(&self.permutation);
    }
}

/// Associated constants.
impl Rubiks2x2x2 {
    /// The identity element of the 2x2x2 Rubik's Cube group. This is the solved cube.
    ///
    /// # Examples
    ///
    /// The identity times the identity is the identity.
    /// ```
    /// # use cubers::rubiks2x2x2::Rubiks2x2x2;
    /// assert_eq!(Rubiks2x2x2::IDENTITY, Rubiks2x2x2::IDENTITY * Rubiks2x2x2::IDENTITY);
    /// ```
    ///
    /// An [`Alg`](crate::alg::Alg) that does not change the cube:
    /// ```
    /// # use {
    /// #     cubers::{alg::Alg, rubiks2x2x2::Rubiks2x2x2},
    /// #     std::str::FromStr,
    /// # };
    /// #
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let alg = Alg::from_str("R2 U2 R2 L2 D2 L2")?;
    /// assert_eq!(Rubiks2x2x2::new().apply_alg(alg)?, Rubiks2x2x2::IDENTITY);
    /// # Ok(())
    /// # }
    /// ```
    pub const IDENTITY: Self = Self {
        orientation: Orientation::IDENTITY,
        permutation: Permutation::IDENTITY,
    };

    /// Cube with the U-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::U1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::U1);
    /// ```
    pub const U1: Self = Self {
        permutation: Permutation::from_array([URB, URF, ULF, ULB, DRF, DLF, DRB, DLB]),
        orientation: Orientation::IDENTITY,
    };
    /// Cube with the U-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::U2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::U2);
    /// ```
    pub const U2: Self = {
        let mut u2 = Self::U1;
        u2.const_mul(&Self::U1);
        u2
    };
    /// Cube with the U-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::U3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::U3);
    /// ```
    pub const U3: Self = {
        let mut u3 = Self::U2;
        u3.const_mul(&Self::U1);
        u3
    };
    /// Cube with the R-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::R1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::R1);
    /// ```
    pub const R1: Self = Self {
        permutation: Permutation::from_array([DRF, ULF, ULB, URF, DRB, DLF, URB, DLB]),
        orientation: Orientation::from_array([2, 0, 0, 1, 1, 0, 2, 0]),
    };
    /// Cube with the R-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::R2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::R2);
    /// ```
    pub const R2: Self = {
        let mut r2 = Self::R1;
        r2.const_mul(&Self::R1);
        r2
    };
    /// Cube with the R-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::R3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::R3);
    /// ```
    pub const R3: Self = {
        let mut r3 = Self::R2;
        r3.const_mul(&Self::R1);
        r3
    };
    /// Cube with the F-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::F1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::F1);
    /// ```
    pub const F1: Self = Self {
        permutation: Permutation::from_array([ULF, DLF, ULB, URB, URF, DRF, DRB, DLB]),
        orientation: Orientation::from_array([1, 2, 0, 0, 2, 1, 0, 0]),
    };
    /// Cube with the F-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::F2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::F2);
    /// ```
    pub const F2: Self = {
        let mut f2 = Self::F1;
        f2.const_mul(&Self::F1);
        f2
    };
    /// Cube with the F-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::F3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::F3);
    /// ```
    pub const F3: Self = {
        let mut f3 = Self::F2;
        f3.const_mul(&Self::F1);
        f3
    };
    /// Cube with the D-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::D1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::D1);
    /// ```
    pub const D1: Self = Self {
        permutation: Permutation::from_array([URF, ULF, ULB, URB, DLF, DLB, DRF, DRB]),
        orientation: Orientation::IDENTITY,
    };
    /// Cube with the D-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::D2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::D2);
    /// ```
    pub const D2: Self = {
        let mut d2 = Self::D1;
        d2.const_mul(&Self::D1);
        d2
    };
    /// Cube with the D-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::D3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::D3);
    /// ```
    pub const D3: Self = {
        let mut d3 = Self::D2;
        d3.const_mul(&Self::D1);
        d3
    };
    /// Cube with the L-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::L1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::L1);
    /// ```
    pub const L1: Self = Self {
        permutation: Permutation::from_array([URF, ULB, DLB, URB, DRF, ULF, DRB, DLF]),
        orientation: Orientation::from_array([0, 1, 2, 0, 0, 2, 0, 1]),
    };
    /// Cube with the L-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::L2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::L2);
    /// ```
    pub const L2: Self = {
        let mut l2 = Self::L1;
        l2.const_mul(&Self::L1);
        l2
    };
    /// Cube with the L-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::L3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::L3);
    /// ```
    pub const L3: Self = {
        let mut l3 = Self::L2;
        l3.const_mul(&Self::L1);
        l3
    };
    /// Cube with the B-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::B1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::B1);
    /// ```
    pub const B1: Self = Self {
        permutation: Permutation::from_array([URF, ULF, URB, DRB, DRF, DLF, DLB, ULB]),
        orientation: Orientation::from_array([0, 0, 1, 2, 0, 0, 1, 2]),
    };
    /// Cube with the B-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::B2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::B2);
    /// ```
    pub const B2: Self = {
        let mut b2 = Self::B1;
        b2.const_mul(&Self::B1);
        b2
    };
    /// Cube with the B-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::B3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::B3);
    /// ```
    pub const B3: Self = {
        let mut b3 = Self::B2;
        b3.const_mul(&Self::B1);
        b3
    };
    /// Cube rotated 90 degrees around the x-Axis (following the turn of the R face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::X1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::X1);
    /// ```
    pub const X1: Self = {
        let mut x1 = Self::R1;
        x1.const_mul(&Self::L3);
        x1
    };
    /// Cube rotated 180 degrees around the x-Axis.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::X2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::X2);
    /// ```
    pub const X2: Self = {
        let mut x2 = Self::X1;
        x2.const_mul(&Self::X1);
        x2
    };
    /// Cube rotated 270 degrees around the x-Axis (following the turn of the R face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::X3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::X3);
    /// ```
    pub const X3: Self = {
        let mut x3 = Self::X2;
        x3.const_mul(&Self::X1);
        x3
    };
    /// Cube rotated 90 degrees around the y-Axis (following the turn of the U face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::Y1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::Y1);
    /// ```
    pub const Y1: Self = {
        let mut y1 = Self::U1;
        y1.const_mul(&Self::D3);
        y1
    };
    /// Cube rotated 180 degrees around the y-Axis.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::Y2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::Y2);
    /// ```
    pub const Y2: Self = {
        let mut y2 = Self::Y1;
        y2.const_mul(&Self::Y1);
        y2
    };
    /// Cube rotated 270 degrees around the y-Axis (following the turn of the U face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::Y3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::Y3);
    /// ```
    pub const Y3: Self = {
        let mut y3 = Self::Y2;
        y3.const_mul(&Self::Y1);
        y3
    };
    /// Cube rotated 90 degrees around the z-Axis (following the turn of the F face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::Z1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::Z1);
    /// ```
    pub const Z1: Self = {
        let mut z1 = Self::F1;
        z1.const_mul(&Self::B3);
        z1
    };
    /// Cube rotated 180 degrees around the z-Axis.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::Z2).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::Z2);
    /// ```
    pub const Z2: Self = {
        let mut z2 = Self::Z1;
        z2.const_mul(&Self::Z1);
        z2
    };
    /// Cube rotated 270 degrees around the z-Axis (following the turn of the F face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::Z3).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::Z3);
    /// ```
    pub const Z3: Self = {
        let mut z3 = Self::Z2;
        z3.const_mul(&Self::Z1);
        z3
    };

    /// Point reflection of the cube through the origin.
    pub(crate) const POINT_REFLECTION: Self = Self {
        orientation: Orientation::IDENTITY,
        permutation: Permutation::from_array([DLB, DRB, DRF, DLF, ULB, URB, ULF, URF]),
    };
}

impl Debug for Rubiks2x2x2 {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if *self == Self::IDENTITY {
            f.write_str("Rubiks2x2x2::IDENTITY")
        } else {
            f.debug_struct("Rubiks2x2x2")
                .field("orientation", &self.orientation)
                .field("permutation", &self.permutation)
                .finish()
        }
    }
}

impl Default for Rubiks2x2x2 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[cfg(feature = "rand")]
impl Distribution<Rubiks2x2x2> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Rubiks2x2x2 {
        Rubiks2x2x2 {
            orientation: rng.random(),
            permutation: rng.random(),
        }
    }
}

impl From<Fixed2x2x2> for Rubiks2x2x2 {
    fn from(fixed: Fixed2x2x2) -> Self {
        let mut orientation = [0; 8];
        orientation[0..7].copy_from_slice(fixed.orientation.as_array());
        let mut permutation = [0; 8];
        permutation[0..7].copy_from_slice(fixed.permutation.as_array());
        permutation[7] = DLB;
        Self {
            orientation: Orientation::from_array_unchecked(orientation),
            permutation: Permutation::from_array_unchecked(permutation),
        }
    }
}

impl Mul for Rubiks2x2x2 {
    type Output = Self;

    fn mul(mut self, rhs: Self) -> Self {
        self *= rhs;
        self
    }
}

impl MulAssign for Rubiks2x2x2 {
    fn mul_assign(&mut self, rhs: Self) {
        self.orientation = rhs.orientation + &rhs.permutation * &self.orientation;
        self.permutation = rhs.permutation * self.permutation;
    }
}

#[cfg(test)]
mod tests {
    use {super::*, crate::alg::Alg, std::str::FromStr};

    #[cfg(feature = "rand")]
    use {rand::SeedableRng, rand_chacha::ChaCha8Rng};

    #[test]
    fn move_inverse_move() {
        let moves = [
            /* face turns */
            Move::U1,
            Move::U2,
            Move::U3,
            Move::R1,
            Move::R2,
            Move::R3,
            Move::F1,
            Move::F2,
            Move::F3,
            Move::L1,
            Move::L2,
            Move::L3,
            Move::D1,
            Move::D2,
            Move::D3,
            Move::B1,
            Move::B2,
            Move::B3,
            /* rotations */
            Move::X1,
            Move::X2,
            Move::X3,
            Move::Y1,
            Move::Y2,
            Move::Y3,
            Move::Z1,
            Move::Z2,
            Move::Z3,
        ];

        for mov in moves {
            let mut cube = Rubiks2x2x2::IDENTITY;
            cube = cube.apply_move(mov).unwrap();
            assert_ne!(cube, Rubiks2x2x2::IDENTITY);
            cube = cube.apply_move(mov.inverse()).unwrap();
            assert_eq!(cube, Rubiks2x2x2::IDENTITY);
        }
    }

    #[test]
    fn sexy_move() {
        let sexy_move = Alg::from_str("R U R' U'").unwrap();
        let mut cube = Rubiks2x2x2::IDENTITY;
        for _ in 0..5 {
            cube = cube.apply_alg(&sexy_move).unwrap();
            assert_ne!(cube, Rubiks2x2x2::IDENTITY);
        }
        cube = cube.apply_alg(&sexy_move).unwrap();
        assert_eq!(cube, Rubiks2x2x2::IDENTITY);
    }

    #[test]
    fn rotation_identities() {
        let algs = [
            "x y x y x y",
            "x z x z x z",
            "y x y x y x",
            "y z y z y z",
            "z x z x z x",
            "z y z y z y",
            "x y z x y z",
            "x2 y2 z2",
        ];

        for alg in algs {
            let alg = Alg::from_str(alg).unwrap();
            let mut cube = Rubiks2x2x2::IDENTITY;
            for (i, mov) in alg.iter().enumerate() {
                if i != 0 {
                    assert_ne!(cube, Rubiks2x2x2::IDENTITY);
                }
                cube = cube.apply_move(mov).unwrap();
            }
            assert_eq!(cube, Rubiks2x2x2::IDENTITY);
        }
    }

    #[test]
    fn zajder_world_record() {
        // At the time I wrote this test (2025-06-20), this was the world record
        // scramble and solution for the 2x2x2 Rubik's Cube.
        let alg = Alg::from_str("U' R' F' R2 U' R' U' F R U R\nR F R F").unwrap();

        let mut cube = Rubiks2x2x2::IDENTITY;
        for (i, mov) in alg.into_iter().enumerate() {
            if i != 0 {
                assert_ne!(cube, Rubiks2x2x2::IDENTITY);
            }
            cube = cube.apply_move(mov).unwrap();
        }
        assert_eq!(cube, Rubiks2x2x2::IDENTITY);
    }

    #[test]
    fn identity_to_facelet_string() {
        assert_eq!(
            &Rubiks2x2x2::IDENTITY.to_facelet_string(),
            "UUUURRRRFFFFDDDDLLLLBBBB"
        );
    }

    #[test]
    fn alg_to_facelet_string() {
        let expected = "LDBRURFFLBURLURUFDDBFDLB";
        let alg = Alg::from_str("R U D2 F B2 U' L'").unwrap();
        let cube = Rubiks2x2x2::new().apply_alg(alg).unwrap();
        let actual = cube.to_facelet_string();
        assert_eq!(actual, expected);
    }

    #[test]
    fn from_facelet_string_identity() {
        assert_eq!(
            Rubiks2x2x2::from_facelet_string("UUUURRRRFFFFDDDDLLLLBBBB"),
            Some(Rubiks2x2x2::IDENTITY)
        );
    }

    #[test]
    fn empty_string_from_facelet_string() {
        assert!(Rubiks2x2x2::from_facelet_string("").is_none());
    }

    #[test]
    fn from_facelet_string_invalid_length() {
        assert!(Rubiks2x2x2::from_facelet_string("UUUURRRRFFFFDDDDLLLLBBB").is_none());
    }

    #[test]
    fn from_facelet_string_duplicate_cubie() {
        assert!(Rubiks2x2x2::from_facelet_string("UUUURRRRFFFFDDDDFLLLBLBB").is_none());
    }

    #[test]
    fn from_facelet_string_invalid_cubie() {
        assert!(Rubiks2x2x2::from_facelet_string("UUURURRRFFFFDDDDLLLLBBBB").is_none());
    }

    #[cfg(feature = "rand")]
    #[test]
    fn random_to_and_from_facelet_string_bijection() {
        const REPS: usize = 500;

        let mut rng = ChaCha8Rng::seed_from_u64(42);
        for _ in 0..REPS {
            let original: Rubiks2x2x2 = rng.random();
            let facelet_string = original.to_facelet_string();
            let clone =
                Rubiks2x2x2::from_facelet_string(&facelet_string).expect("valid facelet string");
            assert_eq!(clone, original);
        }
    }

    #[cfg(feature = "rand")]
    #[test]
    fn random_inverse() {
        const REPS: usize = 1000;

        let mut rng = ChaCha8Rng::seed_from_u64(2025_07_26_20_11);
        for _ in 0..REPS {
            let cube: Rubiks2x2x2 = rng.random();
            assert_eq!(cube * cube.inverse(), Rubiks2x2x2::IDENTITY);
            assert_eq!(cube.inverse() * cube, Rubiks2x2x2::IDENTITY);
        }
    }
}
