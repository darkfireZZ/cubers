//! Everything related to the 3x3x3 Rubik's Cube.
//!
//! The core class of this module is of course [`Rubiks3x3x3`], an efficient implementation of a
//! 3x3x3 Rubik's Cube.
//! Please refer to the documentation of the struct for more details.
//!
//! # Solvers
//!
// TODO: Document solvers

use {
    crate::{
        alg::{ApplyMoveError, Move, moves::MoveKind},
        rubiks2x2x2::Rubiks2x2x2,
    },
    std::ops::{Mul, MulAssign},
};

#[cfg(feature = "rand")]
use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
};

mod edges;
use edges::Edges;

mod index_mappings;

mod move_table;
pub use move_table::MoveTable;

const NUM_CORNER_PERMUTATIONS: usize = 40320;
const NUM_CORNER_ORIENTATIONS: usize = 2187;
const NUM_EDGE_ORIENTATIONS: usize = 2048;
const NUM_MOVES: usize = 18;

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

// TODO: Add documentation
// TODO: Implement centers
// TODO: Implement inverse function
// TODO: Implement from facelet string
/// A 3x3x3 Rubik's Cube.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Rubiks3x3x3 {
    corners: Corners,
    edges: Edges,
}

type Corners = Rubiks2x2x2;

impl Rubiks3x3x3 {
    /// Create a new [`Rubiks3x3x3`]. Returns [`Self::IDENTITY`].
    pub fn new() -> Self {
        Self::IDENTITY
    }

    // FIXME: This function could be more thoroughly tested (especially wide moves and slice moves)
    /// Apply a [`Move`] to the cube.
    pub fn apply_move(self, mov: Move) -> Result<Self, ApplyMoveError> {
        Ok(Self {
            edges: self.edges.apply_move(mov)?,
            corners: match mov.kind {
                MoveKind::FaceTurn(_) | MoveKind::Rotation(_) => self.corners.apply_move(mov)?,
                MoveKind::SliceMove(_) => self.corners,
                MoveKind::OuterBlockMove { face, num_layers } => {
                    // num_layers should always be 2 here because edges.apply_move will return an
                    // error if num_layers is > 2
                    debug_assert_eq!(num_layers, 2);
                    self.corners.apply_move(Move {
                        kind: MoveKind::FaceTurn(face),
                        num_turns: mov.num_turns(),
                    })?
                }
            },
        })
    }

    /// Apply a sequence of [`Move`]s to the cube.
    pub fn apply_alg<A: IntoIterator<Item = Move>>(
        mut self,
        alg: A,
    ) -> Result<Self, ApplyMoveError> {
        for mov in alg.into_iter() {
            self = self.apply_move(mov)?;
        }
        Ok(self)
    }

    /// `const` [`Mul`] implementation
    const fn const_mul(&mut self, rhs: &Self) {
        self.corners.const_mul(&rhs.corners);
        self.edges.const_mul(&rhs.edges);
    }
}

/// Associated constants.
impl Rubiks3x3x3 {
    // TODO: Improve documentation of identity
    /// The identity element of the 3x3x3 Rubik's Cube group. This is the solved cube.
    ///
    /// # Examples
    ///
    /// The identity times the identity is the identity.
    /// ```
    /// # use cubers::rubiks3x3x3::Rubiks3x3x3;
    /// assert_eq!(Rubiks3x3x3::IDENTITY, Rubiks3x3x3::IDENTITY * Rubiks3x3x3::IDENTITY);
    /// ```
    pub const IDENTITY: Self = Self {
        corners: Corners::IDENTITY,
        edges: Edges::IDENTITY,
    };

    /// Cube with the U-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::U1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::U1);
    /// ```
    pub const U1: Self = Self {
        corners: Corners::U1,
        edges: Edges::U1,
    };
    /// Cube with the U-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::U2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::U2);
    /// ```
    pub const U2: Self = Self {
        corners: Corners::U2,
        edges: Edges::U2,
    };
    /// Cube with the U-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::U3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::U3);
    /// ```
    pub const U3: Self = Self {
        corners: Corners::U3,
        edges: Edges::U3,
    };
    /// Cube with the R-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::R1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::R1);
    /// ```
    pub const R1: Self = Self {
        corners: Corners::R1,
        edges: Edges::R1,
    };
    /// Cube with the R-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::R2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::R2);
    /// ```
    pub const R2: Self = Self {
        corners: Corners::R2,
        edges: Edges::R2,
    };
    /// Cube with the R-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::R3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::R3);
    /// ```
    pub const R3: Self = Self {
        corners: Corners::R3,
        edges: Edges::R3,
    };
    /// Cube with the F-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::F1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::F1);
    /// ```
    pub const F1: Self = Self {
        corners: Corners::F1,
        edges: Edges::F1,
    };
    /// Cube with the F-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::F2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::F2);
    /// ```
    pub const F2: Self = Self {
        corners: Corners::F2,
        edges: Edges::F2,
    };
    /// Cube with the F-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::F3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::F3);
    /// ```
    pub const F3: Self = Self {
        corners: Corners::F3,
        edges: Edges::F3,
    };
    /// Cube with the D-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::D1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::D1);
    /// ```
    pub const D1: Self = Self {
        corners: Corners::D1,
        edges: Edges::D1,
    };
    /// Cube with the D-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::D2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::D2);
    /// ```
    pub const D2: Self = Self {
        corners: Corners::D2,
        edges: Edges::D2,
    };
    /// Cube with the D-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::D3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::D3);
    /// ```
    pub const D3: Self = Self {
        corners: Corners::D3,
        edges: Edges::D3,
    };
    /// Cube with the L-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::L1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::L1);
    /// ```
    pub const L1: Self = Self {
        corners: Corners::L1,
        edges: Edges::L1,
    };
    /// Cube with the L-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::L2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::L2);
    /// ```
    pub const L2: Self = Self {
        corners: Corners::L2,
        edges: Edges::L2,
    };
    /// Cube with the L-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::L3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::L3);
    /// ```
    pub const L3: Self = Self {
        corners: Corners::L3,
        edges: Edges::L3,
    };
    /// Cube with the B-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::B1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::B1);
    /// ```
    pub const B1: Self = Self {
        corners: Corners::B1,
        edges: Edges::B1,
    };
    /// Cube with the B-face rotated 180 degrees.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::B2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::B2);
    /// ```
    pub const B2: Self = Self {
        corners: Corners::B2,
        edges: Edges::B2,
    };
    /// Cube with the B-face rotated 90 degrees counterclockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::B3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::B3);
    /// ```
    pub const B3: Self = Self {
        corners: Corners::B3,
        edges: Edges::B3,
    };
    // FIXME: Add slice moves here?
}

impl Default for Rubiks3x3x3 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[cfg(feature = "rand")]
impl Distribution<Rubiks3x3x3> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Rubiks3x3x3 {
        Rubiks3x3x3 {
            corners: rng.random(),
            edges: rng.random(),
        }
    }
}

impl Mul for Rubiks3x3x3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            corners: self.corners * rhs.corners,
            edges: self.edges * rhs.edges,
        }
    }
}

impl MulAssign for Rubiks3x3x3 {
    fn mul_assign(&mut self, rhs: Self) {
        self.corners *= rhs.corners;
        self.edges *= rhs.edges;
    }
}

#[cfg(test)]
mod test {
    use {super::*, crate::alg::Alg, std::str::FromStr};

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
            let mut cube = Rubiks3x3x3::IDENTITY;
            cube = cube.apply_move(mov).unwrap();
            assert_ne!(cube, Rubiks3x3x3::IDENTITY);
            cube = cube.apply_move(mov.inverse()).unwrap();
            assert_eq!(cube, Rubiks3x3x3::IDENTITY);
        }
    }

    #[test]
    fn triple_wide_move_errors() {
        let cube = Rubiks3x3x3::new();
        let moves = [
            Move::from_str("3Rw").unwrap(),
            Move::from_str("4Lw'").unwrap(),
            Move::from_str("7Bw2").unwrap(),
        ];
        for mov in moves {
            assert!(cube.apply_move(mov).is_err());
        }
    }

    #[test]
    fn sexy_move() {
        let sexy_move = Alg::from_str("R U R' U'").unwrap();
        let mut cube = Rubiks3x3x3::IDENTITY;
        for _ in 0..5 {
            cube = cube.apply_alg(&sexy_move).unwrap();
            assert_ne!(cube, Rubiks3x3x3::IDENTITY);
        }
        cube = cube.apply_alg(&sexy_move).unwrap();
        assert_eq!(cube, Rubiks3x3x3::IDENTITY);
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
            let mut cube = Rubiks3x3x3::IDENTITY;
            for (i, mov) in alg.iter().enumerate() {
                if i != 0 {
                    assert_ne!(cube, Rubiks3x3x3::IDENTITY);
                }
                cube = cube.apply_move(mov).unwrap();
            }
            assert_eq!(cube, Rubiks3x3x3::IDENTITY);
        }
    }
}
