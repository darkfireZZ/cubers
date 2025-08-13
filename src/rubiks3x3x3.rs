//! 3x3x3 Rubik's Cube and related functionality
//!
//! The core class of this module is [`Rubiks3x3x3`], an efficient implementation of a 3x3x3
//! Rubik's Cube.
//! Please refer to the documentation of the struct for more details.

use {
    crate::{
        alg::{
            ApplyMoveError, Move,
            moves::{Axis, Face, MoveKind, Slice},
        },
        groups::{CubeSymmetry, Orientation, Permutation},
        rubiks2x2x2::Rubiks2x2x2,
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

type Corners = Rubiks2x2x2;

mod edges;
use edges::Edges;

// This module is public but hidden from documentation to enable benchmarking of the pattern
// databases.
#[doc(hidden)]
pub mod two_phase;
pub use two_phase::TwoPhaseSolver;

mod index_mappings;

// TODO: See that these constants are used everywhere instead of 8 or 12.
/// The number of corner pieces of Rubik's Cube.
pub const NUM_CORNERS: usize = 8;
/// The number of edge pieces of Rubik's Cube.
pub const NUM_EDGES: usize = 12;

/// God's number for the 3x3x3 Rubik's Cube in the half turn metric.
///
/// Every configuration of Rubik's Cube can be solved in 20 moves or fewer.
/// This was demonstrated in 2010 by Rokicki et al., and their results are summarized on
/// <https://cube20.org>.
pub const MAX_SOLUTION_LENGTH: usize = 20;

// TODO: Add documentation
// TODO: Implement from facelet string
/// A 3x3x3 Rubik's Cube.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Rubiks3x3x3 {
    pub(crate) corners: Corners,
    pub(crate) edges: Edges,
    pub(crate) centers: CubeSymmetry,
}

impl Rubiks3x3x3 {
    /// Create a new [`Rubiks3x3x3`]. Returns [`Self::IDENTITY`].
    #[must_use]
    pub fn new() -> Self {
        Self::IDENTITY
    }

    /// Test if this cube is solved.
    ///
    /// This will also return true if the cube is rotated.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::{Alg, Move}, rubiks3x3x3::Rubiks3x3x3};
    /// // The identity is solved.
    /// assert!(Rubiks3x3x3::IDENTITY.is_solved());
    ///
    /// // If we rotate a cube, it is still solved.
    /// let alg = "x y2".parse::<Alg>().unwrap();
    /// let rot_cube = Rubiks3x3x3::new().apply_alg(&alg).unwrap();
    /// assert!(rot_cube.is_solved());
    ///
    /// // But if we apply a move, the cube is not solved anymore.
    /// let mov_cube = Rubiks3x3x3::new().apply_move(Move::F3).unwrap();
    /// assert!(!mov_cube.is_solved());
    /// ```
    #[must_use]
    pub fn is_solved(&self) -> bool {
        // Rotate the cube such that the centers are solved.
        // If the rotated cube is the identity of the Rubik's Cube group, the cube is solved.
        *self * Self::from_symmetry(self.centers.inverse()) == Self::IDENTITY
    }

    /// Returns true if this cube is reflected (mirrored).
    ///
    /// # Examples
    ///
    /// ```
    /// # use {cubers::{rubiks3x3x3::Rubiks3x3x3, alg::Alg}, std::str::FromStr};
    /// // Cubes generated from algs are not reflected.
    /// let alg = Alg::from_str("R' U R' U' y R' F' R2 U' R' U R' F R F").unwrap();
    /// let v_perm = Rubiks3x3x3::new().apply_alg(&alg).unwrap();
    /// assert!(!v_perm.is_reflected());
    /// // The point reflection is a reflected cube.
    /// assert!(Rubiks3x3x3::POINT_REFLECTION.is_reflected());
    /// ```
    #[must_use]
    pub const fn is_reflected(&self) -> bool {
        !self.centers.is_orientation_preserving()
    }

    const SYM_TO_CUBE_TABLE: [Self; CubeSymmetry::ORDER] = {
        let mut table = [Self::IDENTITY; CubeSymmetry::ORDER];

        // 120 degree clockwise rotation around the URF corner
        let mut urf_cube = Self::X1;
        urf_cube.const_mul(&Self::Y1);

        let urf_sym = CubeSymmetry::X1.const_mul(CubeSymmetry::Y1);

        let mut cube = Self::IDENTITY;
        let mut sym = CubeSymmetry::IDENTITY;

        let mut n_urf = 0;
        while n_urf < 3 {
            let mut n_z2 = 0;
            while n_z2 < 2 {
                let mut n_y1 = 0;
                while n_y1 < 4 {
                    let mut n_mirror = 0;
                    while n_mirror < 2 {
                        table[sym.to_index() as usize] = cube;

                        sym = sym.const_mul(CubeSymmetry::POINT_REFLECTION);
                        cube.const_mul(&Self::POINT_REFLECTION);
                        n_mirror += 1;
                    }
                    sym = sym.const_mul(CubeSymmetry::Y1);
                    cube.const_mul(&Self::Y1);
                    n_y1 += 1;
                }
                sym = sym.const_mul(CubeSymmetry::Z2);
                cube.const_mul(&Self::Z2);
                n_z2 += 1;
            }
            sym = sym.const_mul(urf_sym);
            cube.const_mul(&urf_cube);
            n_urf += 1;
        }

        table
    };

    /// Returns the Rubik's Cube rotation + reflection that corresponds to the given
    /// [`CubeSymmetry`].
    ///
    /// This is an isomorphism between the two groups.
    ///
    /// Note that the cube returned by this function will be reflected if the given symmetry is not
    /// orientation preserving.
    /// This is an operation that is physically impossible on a real Rubik's Cube.
    /// It essentially corresponds to creating a cube like you would see it in a mirror.
    /// Multiplication of such a reflected cube with a cube that is not reflected may yield
    /// unintuitive results.
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::{rubiks3x3x3::Rubiks3x3x3, groups::CubeSymmetry};
    ///
    /// assert_eq!(
    ///     Rubiks3x3x3::from_symmetry(CubeSymmetry::IDENTITY),
    ///     Rubiks3x3x3::IDENTITY,
    /// );
    ///
    /// assert_eq!(Rubiks3x3x3::from_symmetry(CubeSymmetry::X2), Rubiks3x3x3::X2);
    /// assert_eq!(Rubiks3x3x3::from_symmetry(CubeSymmetry::Z1), Rubiks3x3x3::Z1);
    ///
    /// assert_eq!(
    ///     Rubiks3x3x3::from_symmetry(CubeSymmetry::POINT_REFLECTION),
    ///     Rubiks3x3x3::POINT_REFLECTION,
    /// );
    /// ```
    #[must_use]
    pub const fn from_symmetry(sym: CubeSymmetry) -> Self {
        Self::SYM_TO_CUBE_TABLE[sym.to_index() as usize]
    }

    /// Get the inverse of this group element.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::Alg, rubiks3x3x3::Rubiks3x3x3};
    /// // The inverse of the identity is the identity.
    /// assert_eq!(Rubiks3x3x3::IDENTITY.inverse(), Rubiks3x3x3::IDENTITY);
    ///
    /// // The inverse sexy move is the inverse of the sexy move (obviously)
    /// let sexy_alg = "R U R' U'".parse::<Alg>().unwrap();
    /// let inv_sexy_alg = "U R U' R'".parse::<Alg>().unwrap();
    /// let sexy = Rubiks3x3x3::new().apply_alg(&sexy_alg).unwrap();
    /// let inv_sexy = Rubiks3x3x3::new().apply_alg(&inv_sexy_alg).unwrap();
    /// assert_eq!(sexy.inverse(), inv_sexy);
    /// assert_eq!(sexy, inv_sexy.inverse());
    /// // This means that if we multiply the two, we get the identity.
    /// assert_eq!(sexy * inv_sexy, Rubiks3x3x3::IDENTITY);
    /// assert_eq!(inv_sexy * sexy, Rubiks3x3x3::IDENTITY);
    ///
    /// // The Ga and Gb perm PLLs are inverses of each other.
    /// let ga_perm = "R2 U R' U R' U' R U' R2 U' D R' U R D'".parse::<Alg>().unwrap();
    /// let gb_perm = "R' U' R U D' R2 U R' U R U' R U' R2 D ".parse::<Alg>().unwrap();
    /// let ga_cube = Rubiks3x3x3::new().apply_alg(ga_perm).unwrap();
    /// let gb_cube = Rubiks3x3x3::new().apply_alg(gb_perm).unwrap();
    /// assert_eq!(ga_cube.inverse(), gb_cube);
    /// assert_eq!(gb_cube.inverse(), ga_cube);
    /// ```
    #[must_use]
    pub const fn inverse(&self) -> Self {
        Self {
            centers: self.centers.inverse(),
            corners: {
                let mut corners = self.corners.inverse();
                if self.is_reflected() {
                    corners.orientation.invert();
                    // We don't need to invert the orientation of the edges, because any
                    // edge orientation is its own inverse.
                }
                corners
            },
            edges: self.edges.inverse(),
        }
    }

    // FIXME: This function could be more thoroughly tested (especially wide moves and slice moves)
    /// Apply a [`Move`] to the cube.
    ///
    /// # Errors
    ///
    /// Fails if the move cannot be applied to a 3x3x3 cube.
    /// This is the case for example if the move is a wide move that moves more than 2 layers.
    ///
    /// ```
    /// # use cubers::rubiks3x3x3::Rubiks3x3x3;
    /// assert!(Rubiks3x3x3::new().apply_move("3Bw'".parse().unwrap()).is_err());
    /// ```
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
            centers: match mov.kind {
                MoveKind::FaceTurn(_) => self.centers,
                MoveKind::Rotation(axis) => {
                    let rot = match (axis, mov.num_turns()) {
                        (Axis::X, 1) => CubeSymmetry::X1,
                        (Axis::X, 2) => CubeSymmetry::X2,
                        (Axis::X, 3) => CubeSymmetry::X3,
                        (Axis::Y, 1) => CubeSymmetry::Y1,
                        (Axis::Y, 2) => CubeSymmetry::Y2,
                        (Axis::Y, 3) => CubeSymmetry::Y3,
                        (Axis::Z, 1) => CubeSymmetry::Z1,
                        (Axis::Z, 2) => CubeSymmetry::Z2,
                        (Axis::Z, 3) => CubeSymmetry::Z3,
                        _ => unreachable!(),
                    };
                    self.centers * rot
                }
                MoveKind::SliceMove(slice) => {
                    let rot = match (slice, mov.num_turns()) {
                        (Slice::E, 1) => CubeSymmetry::Y3,
                        (Slice::E, 2) => CubeSymmetry::Y2,
                        (Slice::E, 3) => CubeSymmetry::Y1,
                        (Slice::M, 1) => CubeSymmetry::X3,
                        (Slice::M, 2) => CubeSymmetry::X2,
                        (Slice::M, 3) => CubeSymmetry::X1,
                        (Slice::S, 1) => CubeSymmetry::Z1,
                        (Slice::S, 2) => CubeSymmetry::Z2,
                        (Slice::S, 3) => CubeSymmetry::Z3,
                        _ => unreachable!(),
                    };
                    self.centers * rot
                }
                MoveKind::OuterBlockMove { face, num_layers } => {
                    // num_layers should always be 2 here because edges.apply_move will return an
                    // error if num_layers is > 2
                    debug_assert_eq!(num_layers, 2);
                    let rot = match (face, mov.num_turns()) {
                        (Face::U, 1) | (Face::D, 3) => CubeSymmetry::Y1,
                        (Face::U | Face::D, 2) => CubeSymmetry::Y2,
                        (Face::U, 3) | (Face::D, 1) => CubeSymmetry::Y3,
                        (Face::R, 1) | (Face::L, 3) => CubeSymmetry::X1,
                        (Face::R | Face::L, 2) => CubeSymmetry::X2,
                        (Face::R, 3) | (Face::L, 1) => CubeSymmetry::X3,
                        (Face::F, 1) | (Face::B, 3) => CubeSymmetry::Z1,
                        (Face::F | Face::B, 2) => CubeSymmetry::Z2,
                        (Face::F, 3) | (Face::B, 1) => CubeSymmetry::Z3,
                        _ => unreachable!(),
                    };
                    self.centers * rot
                }
            },
        })
    }

    /// Apply a sequence of [`Move`]s to the cube.
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::{
    ///     alg::{Alg, Move},
    ///     rubiks3x3x3::Rubiks3x3x3,
    /// };
    ///
    /// let move_seq = [Move::R1, Move::U1, Move::R3, Move::U3];
    /// let alg = "R U R' U'".parse::<Alg>().unwrap();
    ///
    /// // All of the following are equivalent:
    ///
    /// // Variant 1: Apply single moves
    /// let mut cube_v1 = Rubiks3x3x3::new();
    /// for mov in move_seq {
    ///     cube_v1 = cube_v1.apply_move(mov).unwrap();
    /// }
    ///
    /// // Variant 2: Apply sequence of moves
    /// let cube_v2 = Rubiks3x3x3::new().apply_alg(move_seq).unwrap();
    ///
    /// // Variant 3: Apply alg
    /// let cube_v3 = Rubiks3x3x3::new().apply_alg(&alg).unwrap();
    ///
    /// assert_eq!(cube_v1, cube_v2);
    /// assert_eq!(cube_v2, cube_v3);
    /// ```
    ///
    /// # Errors
    ///
    /// Fails if any move in the alg cannot be applied to a 3x3x3 cube.
    /// This is the case for example if the alg contains a wide move that moves more than 2 layers.
    ///
    /// ```
    /// # use cubers::{alg::Alg, rubiks3x3x3::Rubiks3x3x3};
    /// assert!(Rubiks3x3x3::new().apply_alg("R U2 3Lw B'".parse::<Alg>().unwrap()).is_err());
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

    /// `const` [`Mul`] implementation
    const fn const_mul(&mut self, rhs: &Self) {
        let mut rhs_corners = rhs.corners;
        if self.is_reflected() {
            rhs_corners.orientation.invert();
            // We don't need to invert the orientation of the edges, because any
            // edge orientation is its own inverse.
        }
        self.corners.const_mul(&rhs_corners);
        self.edges.const_mul(&rhs.edges);
        self.centers = self.centers.const_mul(rhs.centers);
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
        centers: CubeSymmetry::IDENTITY,
        corners: Corners::IDENTITY,
        edges: Edges::IDENTITY,
    };

    /// The superflip configuration.
    ///
    /// This is the state of the 3x3x3 Rubik's Cube where all pieces are in their correct places
    /// and the corners are correctly oriented, but all the edges are flipped.
    ///
    /// The superflip is one of the few configurations that require at least 20 moves to solve (in
    /// half turn metric).
    /// In fact it was the first configuration proved to have this property.
    ///
    /// For more details, see also the Wikipedia article: <https://en.wikipedia.org/wiki/Superflip>
    pub const SUPERFLIP: Self = Self {
        centers: CubeSymmetry::IDENTITY,
        corners: Corners::IDENTITY,
        edges: Edges {
            orientation: Orientation::from_array([1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]),
            permutation: Permutation::IDENTITY,
        },
    };

    /// Cube with the U-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::U1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::U1);
    /// ```
    pub const U1: Self = Self {
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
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
        centers: CubeSymmetry::IDENTITY,
        corners: Corners::B3,
        edges: Edges::B3,
    };

    /// Cube rotated 90 degrees around the x-Axis (following the turn of the R face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::X1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::X1);
    /// ```
    pub const X1: Self = Self {
        centers: CubeSymmetry::X1,
        corners: Corners::X1,
        edges: Edges::X1,
    };
    /// Cube rotated 180 degrees around the x-Axis.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::X2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::X2);
    /// ```
    pub const X2: Self = Self {
        centers: CubeSymmetry::X2,
        corners: Corners::X2,
        edges: Edges::X2,
    };
    /// Cube rotated 270 degrees around the x-Axis (following the turn of the R face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::X3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::X3);
    /// ```
    pub const X3: Self = Self {
        centers: CubeSymmetry::X3,
        corners: Corners::X3,
        edges: Edges::X3,
    };
    /// Cube rotated 90 degrees around the y-Axis (following the turn of the U face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::Y1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::Y1);
    /// ```
    pub const Y1: Self = Self {
        centers: CubeSymmetry::Y1,
        corners: Corners::Y1,
        edges: Edges::Y1,
    };
    /// Cube rotated 180 degrees around the y-Axis.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::Y2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::Y2);
    /// ```
    pub const Y2: Self = Self {
        centers: CubeSymmetry::Y2,
        corners: Corners::Y2,
        edges: Edges::Y2,
    };
    /// Cube rotated 270 degrees around the y-Axis (following the turn of the U face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::Y3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::Y3);
    /// ```
    pub const Y3: Self = Self {
        centers: CubeSymmetry::Y3,
        corners: Corners::Y3,
        edges: Edges::Y3,
    };
    /// Cube rotated 90 degrees around the z-Axis (following the turn of the F face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::Z1).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::Z1);
    /// ```
    pub const Z1: Self = Self {
        centers: CubeSymmetry::Z1,
        corners: Corners::Z1,
        edges: Edges::Z1,
    };
    /// Cube rotated 180 degrees around the z-Axis.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::Z2).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::Z2);
    /// ```
    pub const Z2: Self = Self {
        centers: CubeSymmetry::Z2,
        corners: Corners::Z2,
        edges: Edges::Z2,
    };
    /// Cube rotated 270 degrees around the z-Axis (following the turn of the F face).
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks3x3x3::Rubiks3x3x3};
    /// let cube = Rubiks3x3x3::IDENTITY.apply_move(Move::Z3).unwrap();
    /// assert_eq!(cube, Rubiks3x3x3::Z3);
    /// ```
    pub const Z3: Self = Self {
        centers: CubeSymmetry::Z3,
        corners: Corners::Z3,
        edges: Edges::Z3,
    };
    // FIXME: Add slice moves here?

    /// Point reflection of the cube through the origin.
    ///
    /// ```
    /// # use cubers::rubiks3x3x3::Rubiks3x3x3;
    /// assert!(Rubiks3x3x3::POINT_REFLECTION.is_reflected());
    /// ```
    pub const POINT_REFLECTION: Self = Self {
        centers: CubeSymmetry::POINT_REFLECTION,
        corners: Corners::POINT_REFLECTION,
        edges: Edges::POINT_REFLECTION,
    };
}

impl Debug for Rubiks3x3x3 {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if *self == Self::IDENTITY {
            f.write_str("Rubiks3x3x3::IDENTITY")
        } else {
            f.debug_struct("Rubiks3x3x3")
                .field("centers", &self.centers)
                .field("corners", &self.corners)
                .field("edges", &self.edges)
                .finish()
        }
    }
}

impl Default for Rubiks3x3x3 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

// TODO: The behaviour of this function should be documented somewhere
#[cfg(feature = "rand")]
impl Distribution<Rubiks3x3x3> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Rubiks3x3x3 {
        let corners: Corners = rng.random();
        let mut edges: Edges = rng.random();
        if corners.permutation.parity() != edges.permutation.parity() {
            let mut perm = *edges.permutation.as_array();
            perm.swap(0, 1);
            edges.permutation = Permutation::from_array_unchecked(perm);
        }
        debug_assert_eq!(corners.permutation.parity(), edges.permutation.parity());
        Rubiks3x3x3 {
            centers: CubeSymmetry::IDENTITY,
            corners,
            edges,
        }
    }
}

impl Mul for Rubiks3x3x3 {
    type Output = Self;

    //FIXME: Pass rhs by reference
    fn mul(mut self, rhs: Self) -> Self {
        self.const_mul(&rhs);
        self
    }
}

impl MulAssign for Rubiks3x3x3 {
    //FIXME: Pass rhs by reference
    fn mul_assign(&mut self, rhs: Self) {
        self.const_mul(&rhs)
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

    #[cfg(feature = "rand")]
    #[test]
    fn random_inverse() {
        const REPS: usize = 1000;

        let mut rng = ChaCha8Rng::seed_from_u64(2025_07_26_20_20);
        for _ in 0..REPS {
            let cube: Rubiks3x3x3 = rng.random();
            assert_eq!(cube * cube.inverse(), Rubiks3x3x3::IDENTITY);
            assert_eq!(cube.inverse() * cube, Rubiks3x3x3::IDENTITY);
        }
    }

    mod from_symmetry {
        use super::*;

        #[test]
        fn sym_to_cube_table_fully_init() {
            for i in 1..CubeSymmetry::ORDER {
                assert_ne!(Rubiks3x3x3::SYM_TO_CUBE_TABLE[i], Rubiks3x3x3::IDENTITY);
            }
        }

        #[test]
        fn solved() {
            for sym in CubeSymmetry::iter_elements() {
                let cube = Rubiks3x3x3::from_symmetry(sym);
                assert!(cube.is_solved());
            }
        }

        #[test]
        fn all_different() {
            for sym_1 in CubeSymmetry::iter_elements() {
                let cube_1 = Rubiks3x3x3::from_symmetry(sym_1);
                for sym_2 in CubeSymmetry::iter_elements() {
                    if sym_1 == sym_2 {
                        continue;
                    }
                    let cube_2 = Rubiks3x3x3::from_symmetry(sym_2);
                    assert_ne!(cube_1, cube_2);
                }
            }
        }

        #[test]
        fn homomorphism() {
            for sym_1 in CubeSymmetry::iter_elements() {
                for sym_2 in CubeSymmetry::iter_elements() {
                    assert_eq!(
                        Rubiks3x3x3::from_symmetry(sym_1) * Rubiks3x3x3::from_symmetry(sym_2),
                        Rubiks3x3x3::from_symmetry(sym_1 * sym_2),
                    );
                }
            }
        }

        #[test]
        fn regression_x1_z2() {
            let sym = CubeSymmetry::X1 * CubeSymmetry::Z2;
            assert_eq!(sym.to_index(), 12);
            assert_eq!(sym * sym, CubeSymmetry::IDENTITY);
            let cube = Rubiks3x3x3::from_symmetry(sym);
            assert_eq!(cube, Rubiks3x3x3::X1 * Rubiks3x3x3::Z2);
            assert_eq!(cube * cube, Rubiks3x3x3::IDENTITY);
        }
    }
}
