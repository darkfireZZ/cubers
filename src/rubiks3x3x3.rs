//! 3x3x3 Rubik's Cube and related functionality
//!
//! The core class of this module is [`Rubiks3x3x3`], an efficient implementation of a 3x3x3
//! Rubik's Cube.
//! Please refer to the documentation of the struct for more details.

use {
    crate::{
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
pub(crate) use edges::Edges;

pub mod moves;

// This module is public but hidden from documentation to enable benchmarking of the pattern
// databases.
#[doc(hidden)]
pub mod two_phase;
pub use two_phase::TwoPhaseSolver;

mod index_mappings;

/// The number of corner pieces of Rubik's Cube.
pub(crate) const NUM_CORNERS: usize = 8;
/// The number of edge pieces of Rubik's Cube.
pub(crate) const NUM_EDGES: usize = 12;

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
    /// In fact, it was the first configuration proved to have this property.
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
    /// # use cubers::{rubiksNxNxN::{self, Alg}, alg::ApplyMove, rubiks3x3x3::Rubiks3x3x3};
    /// // The identity is solved.
    /// assert!(Rubiks3x3x3::IDENTITY.is_solved());
    ///
    /// // If we rotate a cube, it is still solved.
    /// let alg = "x y2".parse::<Alg>().unwrap();
    /// let rot_cube = Rubiks3x3x3::from_alg(&alg);
    /// assert!(rot_cube.is_solved());
    ///
    /// // But if we apply a move, the cube is not solved anymore.
    /// let mov_cube = Rubiks3x3x3::new().apply_move(rubiksNxNxN::moves::F3);
    /// assert!(!mov_cube.is_solved());
    /// ```
    #[must_use]
    pub fn is_solved(&self) -> bool {
        // Rotate the cube such that the centers are solved.
        // If the rotated cube is the identity of the Rubik's Cube group, the cube is solved.
        *self * Self::from_symmetry(self.centers.inverse()) == Self::IDENTITY
    }

    /// Get the inverse of this group element.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{rubiksNxNxN::Alg, alg::ApplyMove, rubiks3x3x3::Rubiks3x3x3};
    /// // The inverse of the identity is the identity.
    /// assert_eq!(Rubiks3x3x3::IDENTITY.inverse(), Rubiks3x3x3::IDENTITY);
    ///
    /// // The inverse sexy move is the inverse of the sexy move (obviously)
    /// let sexy_alg = "R U R' U'".parse::<Alg>().unwrap();
    /// let inv_sexy_alg = "U R U' R'".parse::<Alg>().unwrap();
    /// let sexy = Rubiks3x3x3::from_alg(&sexy_alg);
    /// let inv_sexy = Rubiks3x3x3::from_alg(&inv_sexy_alg);
    /// assert_eq!(sexy.inverse(), inv_sexy);
    /// assert_eq!(sexy, inv_sexy.inverse());
    /// // This means that if we multiply the two, we get the identity.
    /// assert_eq!(sexy * inv_sexy, Rubiks3x3x3::IDENTITY);
    /// assert_eq!(inv_sexy * sexy, Rubiks3x3x3::IDENTITY);
    ///
    /// // The Ga and Gb perm PLLs are inverses of each other.
    /// let ga_perm = "R2 U R' U R' U' R U' R2 U' D R' U R D'".parse::<Alg>().unwrap();
    /// let gb_perm = "R' U' R U D' R2 U R' U R U' R U' R2 D ".parse::<Alg>().unwrap();
    /// let ga_cube = Rubiks3x3x3::from_alg(&ga_perm);
    /// let gb_cube = Rubiks3x3x3::from_alg(&gb_perm);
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

    /// Returns true if this cube is reflected (mirrored).
    ///
    /// # Examples
    ///
    /// ```
    /// # use {cubers::{rubiks3x3x3::Rubiks3x3x3, rubiksNxNxN::Alg, alg::ApplyMove}, std::str::FromStr};
    /// // Cubes generated from algs are not reflected.
    /// let alg = Alg::from_str("R' U R' U' y R' F' R2 U' R' U R' F R F").unwrap();
    /// let v_perm = Rubiks3x3x3::from_alg(&alg);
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
        let mut urf_cube = moves::X1;
        urf_cube.const_mul(&moves::Y1);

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
                    cube.const_mul(&moves::Y1);
                    n_y1 += 1;
                }
                sym = sym.const_mul(CubeSymmetry::Z2);
                cube.const_mul(&moves::Z2);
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
    /// use cubers::{rubiks3x3x3::{self, Rubiks3x3x3}, groups::CubeSymmetry};
    ///
    /// assert_eq!(
    ///     Rubiks3x3x3::from_symmetry(CubeSymmetry::IDENTITY),
    ///     Rubiks3x3x3::IDENTITY,
    /// );
    ///
    /// assert_eq!(Rubiks3x3x3::from_symmetry(CubeSymmetry::X2), rubiks3x3x3::moves::X2);
    /// assert_eq!(Rubiks3x3x3::from_symmetry(CubeSymmetry::Z1), rubiks3x3x3::moves::Z1);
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
    use {
        super::*,
        crate::{
            alg::{ApplyMove, Move},
            rubiksNxNxN::{self, Alg},
        },
        std::str::FromStr,
    };

    #[cfg(feature = "rand")]
    use {rand::SeedableRng, rand_chacha::ChaCha8Rng};

    #[test]
    fn move_inverse_move() {
        let moves = [
            /* face turns */
            rubiksNxNxN::moves::U1,
            rubiksNxNxN::moves::U2,
            rubiksNxNxN::moves::U3,
            rubiksNxNxN::moves::R1,
            rubiksNxNxN::moves::R2,
            rubiksNxNxN::moves::R3,
            rubiksNxNxN::moves::F1,
            rubiksNxNxN::moves::F2,
            rubiksNxNxN::moves::F3,
            rubiksNxNxN::moves::D1,
            rubiksNxNxN::moves::D2,
            rubiksNxNxN::moves::D3,
            rubiksNxNxN::moves::L1,
            rubiksNxNxN::moves::L2,
            rubiksNxNxN::moves::L3,
            rubiksNxNxN::moves::B1,
            rubiksNxNxN::moves::B2,
            rubiksNxNxN::moves::B3,
            /* rotations */
            rubiksNxNxN::moves::X1,
            rubiksNxNxN::moves::X2,
            rubiksNxNxN::moves::X3,
            rubiksNxNxN::moves::Y1,
            rubiksNxNxN::moves::Y2,
            rubiksNxNxN::moves::Y3,
            rubiksNxNxN::moves::Z1,
            rubiksNxNxN::moves::Z2,
            rubiksNxNxN::moves::Z3,
        ];

        for mov in moves {
            let mut cube = Rubiks3x3x3::IDENTITY;
            cube = cube.apply_move(mov);
            assert_ne!(cube, Rubiks3x3x3::IDENTITY);
            cube = cube.apply_move(mov.inverse());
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
            assert!(cube.try_apply_move(mov).is_err());
        }
    }

    #[test]
    fn sexy_move() {
        let sexy_move = Alg::from_str("R U R' U'").unwrap();
        let mut cube = Rubiks3x3x3::IDENTITY;
        for _ in 0..5 {
            cube = cube.apply_alg(&sexy_move);
            assert_ne!(cube, Rubiks3x3x3::IDENTITY);
        }
        cube = cube.apply_alg(&sexy_move);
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
                cube = cube.apply_move(mov);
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
            assert_eq!(cube, moves::X1 * moves::Z2);
            assert_eq!(cube * cube, Rubiks3x3x3::IDENTITY);
        }
    }
}
