//! 2x2x2 Rubik's Cube and related functionality
//!
//! This module provides an efficient and fully featured implementation of the **2x2x2 Rubik's
//! Cube**, also known as the *Pocket Cube*.
//!
//! The core struct is [`Rubiks2x2x2`], which represents a cube state that can be conveniently
//! manipulated through moves, algorithms, and group operations.
//! Please refer to the documentation of the struct for more details.
//!
//! ## Solving
//!
//! This module also provides the [`OptimalSolver`], which is a fast solver capable of computing
//! optimal half-turn metric solutions to 2x2x2 cube configurations.

use {
    crate::groups::{Orientation, Permutation},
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

pub mod moves;

mod optimal_solver;
pub use optimal_solver::OptimalSolver;

/// God's number for the 2x2x2 Rubik's Cube in the half turn metric.
///
/// Every configuration of the 2x2x2 cube can be solved in 11 moves or fewer.
pub const MAX_SOLUTION_LENGTH: usize = 11;

/// A 2x2x2 Rubik's Cube.
///
/// # Examples
///
/// Start with a solved cube:
/// ```
/// # use cubers::rubiks2x2x2::Rubiks2x2x2;
/// let cube = Rubiks2x2x2::new();
/// assert!(cube.is_solved());
/// ```
///
/// Apply an algorithm and undo it with its inverse:
/// ```
/// # use cubers::{alg::{self, Alg, ApplyMove}, rubiks2x2x2::Rubiks2x2x2};
/// let sexy = Alg::parse("R U R' U'").expect("valid alg syntax");
/// let cube = Rubiks2x2x2::from_alg(&sexy);
/// assert_eq!(cube * cube.inverse(), Rubiks2x2x2::IDENTITY);
/// // or alternatively
/// let unsexy = cube.apply_alg(alg::inverse(&sexy));
/// assert_eq!(unsexy, Rubiks2x2x2::IDENTITY);
/// ```
///
/// # See also
/// - [`OptimalSolver`] for computing optimal solutions to cube configurations.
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
    /// # use cubers::{alg::{Alg, ApplyMove}, rubiks2x2x2::Rubiks2x2x2};
    /// let alg = Alg::parse("R2 U2 R2 L2 D2 L2").unwrap();
    /// assert_eq!(Rubiks2x2x2::from_alg(alg), Rubiks2x2x2::IDENTITY);
    /// ```
    pub const IDENTITY: Self = Self {
        orientation: Orientation::IDENTITY,
        permutation: Permutation::IDENTITY,
    };

    /// Create a new [`Rubiks2x2x2`]. Returns [`Self::IDENTITY`].
    #[must_use]
    pub const fn new() -> Self {
        Self::IDENTITY
    }

    /// Test if this cube is solved.
    ///
    /// This will also return true if the cube is rotated.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::{Alg, ApplyMove}, rubiksNxNxN, rubiks2x2x2::Rubiks2x2x2};
    /// // The identity is solved.
    /// assert!(Rubiks2x2x2::IDENTITY.is_solved());
    ///
    /// // If we rotate a cube, it is still solved.
    /// let alg = Alg::parse("x y2").unwrap();
    /// let rot_cube = Rubiks2x2x2::from_alg(&alg);
    /// assert!(rot_cube.is_solved());
    ///
    /// // But if we apply a move, the cube is not solved anymore.
    /// let mov_cube = Rubiks2x2x2::new().apply_move(rubiksNxNxN::moves::F3);
    /// assert!(!mov_cube.is_solved());
    /// ```
    #[must_use]
    pub fn is_solved(&self) -> bool {
        self.to_fixed_isomorphic() == Rubiks2x2x2::IDENTITY
    }

    /// Get the inverse of this group element.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::{Alg, ApplyMove}, rubiks2x2x2::Rubiks2x2x2};
    /// // The inverse of the identity is the identity.
    /// assert_eq!(Rubiks2x2x2::IDENTITY.inverse(), Rubiks2x2x2::IDENTITY);
    ///
    /// // The inverse sexy move is the inverse of the sexy move (obviously)
    /// let sexy_alg = Alg::parse("R U R' U'").unwrap();
    /// let inv_sexy_alg = Alg::parse("U R U' R'").unwrap();
    /// let sexy = Rubiks2x2x2::from_alg(&sexy_alg);
    /// let inv_sexy = Rubiks2x2x2::from_alg(&inv_sexy_alg);
    /// assert_eq!(sexy.inverse(), inv_sexy);
    /// assert_eq!(sexy, inv_sexy.inverse());
    /// // This means that if we multiply the two, we get the identity.
    /// assert_eq!(sexy * inv_sexy, Rubiks2x2x2::IDENTITY);
    /// assert_eq!(inv_sexy * sexy, Rubiks2x2x2::IDENTITY);
    ///
    /// // The T perm is its own inverse
    /// let alg = Alg::parse("R U R' U' R' F R2 U' R' U' R U R' F'").unwrap();
    /// let t_perm = Rubiks2x2x2::from_alg(&alg);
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

    /// Creates a cube from a facelet string.
    ///
    /// A facelet string is a string of the form `"ULUFRUURFDFFDRDDBLLLBRBB"` which describes the
    /// state of a 2x2x2 Rubik's Cube.
    /// To this end, the tiles of each face (the facelets) are assigned indices as follows:
    ///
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
    ///
    /// Furthermore, we order the faces as `U=0 < R=1 < F=2 < D=3 < L=4 < B=5`.
    /// The character at index `i` in a facelet string specifies the facelet at index `i % 4` on
    /// face `i / 4`.
    ///
    /// This means that the facelet string `"UUUURRRRFFFFDDDDLLLLBBBB"` represents the solved state
    /// of the cube.
    ///
    /// If the given string is not a valid facelet string, [`None`] is returned.
    ///
    /// ```
    /// # use cubers::rubiks2x2x2::Rubiks2x2x2;
    /// assert_eq!(
    ///     Rubiks2x2x2::from_facelet_string("UUUURRRRFFFFDDDDLLLLBBBB").unwrap(),
    ///     Rubiks2x2x2::IDENTITY,
    /// );
    /// ```
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::{Alg, ApplyMove}, rubiks2x2x2::Rubiks2x2x2};
    /// assert_eq!(
    ///     Rubiks2x2x2::from_alg(Alg::parse("R' F R F'").unwrap()),
    ///     Rubiks2x2x2::from_facelet_string("UFBRDURRRFFUDFDDLULLLBBB").unwrap(),
    /// );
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

    /// Return the facelet string representation of this cube.
    ///
    /// See [`Self::from_facelet_string`] for the definition of a facelet string.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::{Alg, ApplyMove}, rubiks2x2x2::Rubiks2x2x2};
    /// let sledgehammer = Rubiks2x2x2::from_alg(Alg::parse("R' F R F'").unwrap());
    /// assert_eq!(
    ///     sledgehammer.to_facelet_string(),
    ///     "UFBRDURRRFFUDFDDLULLLBBB",
    /// );
    /// ```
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

    /// Converts this 2x2x2 to an isomorphic configuration with the DLB corner in the correct
    /// position and with the correct orientation.
    ///
    /// Essentially, what this function does is equivalent to changing the stickers of the `DLB`
    /// corner such that this corner is solved and then change the colors of all other stickers in
    /// an analoguous fashion such that the puzzle remains the same up to a change of color scheme.
    /// That is, a solution to the original puzzle will still be a solution to the resulting
    /// puzzle.
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::{alg::{Alg, ApplyMove}, rubiks2x2x2::Rubiks2x2x2};
    ///
    /// // Set up a cube that can be solved using F' U' R'.
    /// let scramble = Alg::parse("x2 y R U F").unwrap();
    /// let solution = Alg::parse("F' U' R'").unwrap();
    /// let cube = Rubiks2x2x2::from_alg(&scramble);
    /// assert!(cube.apply_alg(&solution).is_solved());
    ///
    /// let fixed = cube.to_fixed_isomorphic();
    /// // The resulting cube is isomorphic to the original cube, that is, any solution to the
    /// // original cube is also a solution to the new one.
    /// assert!(fixed.apply_alg(&solution).is_solved());
    ///
    /// // The difference between the original cube and the fixed one lies in a prior rotation:
    /// // We take the same cube, but without a prior rotation ...
    /// let scramble_no_rot = Alg::parse("R U F").unwrap();
    /// let cube_no_rot = Rubiks2x2x2::from_alg(&scramble_no_rot);
    /// // ... and observe that fixing the cube is the same as removing the prior rotations.
    /// assert_eq!(cube_no_rot, fixed);
    /// ```
    #[expect(clippy::missing_panics_doc, reason = "never panics")]
    #[must_use]
    // FIXME: This function is very slow and unoptimized
    pub fn to_fixed_isomorphic(&self) -> Self {
        if self.is_fixed() {
            // This is significantly faster if the cube is already a "fixed" cube
            *self
        } else {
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
            Rubiks2x2x2::from_facelet_string(&restickered).expect("always a valid facelet string")
        }
    }

    /// Returns true if the DLB corner is in the correct position and correctly oriented.
    fn is_fixed(&self) -> bool {
        (self.permutation.as_array()[7] == DLB) && (self.orientation.as_array()[7] == 0)
    }

    /// `const` [`Mul`] implementation
    pub(crate) const fn const_mul(&mut self, rhs: &Self) {
        let mut new_orientation = rhs.orientation;
        new_orientation.const_add(&Orientation::const_mul(&rhs.permutation, &self.orientation));
        self.orientation = new_orientation;
        self.permutation = rhs.permutation.const_mul(&self.permutation);
    }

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
    use {
        super::*,
        crate::{
            alg::{Alg, ApplyMove},
            rubiksNxNxN::moves,
        },
    };

    #[cfg(feature = "rand")]
    use {rand::SeedableRng, rand_chacha::ChaCha8Rng};

    #[test]
    fn move_inverse_move() {
        let moves = [
            /* face turns */
            moves::U1,
            moves::U2,
            moves::U3,
            moves::R1,
            moves::R2,
            moves::R3,
            moves::F1,
            moves::F2,
            moves::F3,
            moves::D1,
            moves::D2,
            moves::D3,
            moves::L1,
            moves::L2,
            moves::L3,
            moves::B1,
            moves::B2,
            moves::B3,
            /* rotations */
            moves::X1,
            moves::X2,
            moves::X3,
            moves::Y1,
            moves::Y2,
            moves::Y3,
            moves::Z1,
            moves::Z2,
            moves::Z3,
        ];

        for mov in moves {
            let mut cube = Rubiks2x2x2::IDENTITY;
            cube = cube.apply_move(mov);
            assert_ne!(cube, Rubiks2x2x2::IDENTITY);
            cube = cube.apply_move(mov.inverse());
            assert_eq!(cube, Rubiks2x2x2::IDENTITY);
        }
    }

    #[test]
    fn sexy_move() {
        let sexy_move: Alg<_> = "R U R' U'".parse().unwrap();
        let mut cube = Rubiks2x2x2::IDENTITY;
        for _ in 0..5 {
            cube = cube.apply_alg(&sexy_move);
            assert_ne!(cube, Rubiks2x2x2::IDENTITY);
        }
        cube = cube.apply_alg(&sexy_move);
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
            let alg: Alg<_> = alg.parse().unwrap();
            let mut cube = Rubiks2x2x2::IDENTITY;
            for (i, mov) in alg.iter().enumerate() {
                if i != 0 {
                    assert_ne!(cube, Rubiks2x2x2::IDENTITY);
                }
                cube = cube.apply_move(mov);
            }
            assert_eq!(cube, Rubiks2x2x2::IDENTITY);
        }
    }

    #[test]
    fn zajder_world_record() {
        // At the time I wrote this test (2025-06-20), this was the world record
        // scramble and solution for the 2x2x2 Rubik's Cube.
        let alg: Alg<_> = "U' R' F' R2 U' R' U' F R U R\nR F R F".parse().unwrap();

        let mut cube = Rubiks2x2x2::IDENTITY;
        for (i, mov) in alg.into_iter().enumerate() {
            if i != 0 {
                assert_ne!(cube, Rubiks2x2x2::IDENTITY);
            }
            cube = cube.apply_move(mov);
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
        let alg: Alg<_> = "R U D2 F B2 U' L'".parse().unwrap();
        let cube = Rubiks2x2x2::from_alg(alg);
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
