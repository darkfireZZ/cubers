use {
    crate::{
        alg::{
            ApplyMoveError, ApplyMoveErrorKind, Move,
            moves::{Axis, Face, MoveKind, Slice},
        },
        groups::{Orientation, Permutation},
        rubiks3x3x3,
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

pub(crate) const UR: usize = 0;
pub(crate) const UF: usize = 1;
pub(crate) const UL: usize = 2;
pub(crate) const UB: usize = 3;
pub(crate) const DR: usize = 4;
pub(crate) const DF: usize = 5;
pub(crate) const DL: usize = 6;
pub(crate) const DB: usize = 7;
pub(crate) const FR: usize = 8;
pub(crate) const FL: usize = 9;
pub(crate) const BL: usize = 10;
pub(crate) const BR: usize = 11;

/// The edges of the top layer (U-layer).
#[cfg(test)]
pub const U_EDGES: [usize; 4] = [UR, UF, UL, UB];
/// The edges of the bottom layer (D-layer).
#[cfg(test)]
pub const D_EDGES: [usize; 4] = [DR, DF, DL, DB];
/// The edges of the equator slice (E-slice).
#[cfg(test)]
pub const E_EDGES: [usize; 4] = [FR, FL, BL, BR];

/// The edges of a 3x3x3 Rubik's Cube.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Edges {
    pub(crate) orientation: Orientation<{ rubiks3x3x3::NUM_EDGES }, 2>,
    pub(crate) permutation: Permutation<{ rubiks3x3x3::NUM_EDGES }>,
}

impl Edges {
    // FIXME: It would be nice to have this tested more thoroughly (especially slice moves and rotations)
    /// Apply a [`Move`] to the edges.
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
            MoveKind::OuterBlockMove { face, num_layers } => {
                if num_layers != 2 {
                    return Err(ApplyMoveError::with_message(
                        ApplyMoveErrorKind::NotCompatible,
                        "Wide moves affecting more than 2 layers cannot be applied to a 3x3x3 Rubik's Cube",
                    ));
                }
                debug_assert_eq!(num_layers, 2);
                match (face, mov.num_turns()) {
                    (Face::U, 1) => Self::U1 * Self::E3,
                    (Face::U, 2) => Self::U2 * Self::E2,
                    (Face::U, 3) => Self::U3 * Self::E1,
                    (Face::R, 1) => Self::R1 * Self::M3,
                    (Face::R, 2) => Self::R2 * Self::M2,
                    (Face::R, 3) => Self::R3 * Self::M1,
                    (Face::F, 1) => Self::F1 * Self::S1,
                    (Face::F, 2) => Self::F2 * Self::S2,
                    (Face::F, 3) => Self::F3 * Self::S3,
                    (Face::D, 1) => Self::D1 * Self::E1,
                    (Face::D, 2) => Self::D2 * Self::E2,
                    (Face::D, 3) => Self::D3 * Self::E3,
                    (Face::L, 1) => Self::L1 * Self::M1,
                    (Face::L, 2) => Self::L2 * Self::M2,
                    (Face::L, 3) => Self::L3 * Self::M3,
                    (Face::B, 1) => Self::B1 * Self::S3,
                    (Face::B, 2) => Self::B2 * Self::S2,
                    (Face::B, 3) => Self::B3 * Self::S1,
                    _ => unreachable!(),
                }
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
            MoveKind::SliceMove(slice) => match (slice, mov.num_turns()) {
                (Slice::E, 1) => Self::E1,
                (Slice::E, 2) => Self::E2,
                (Slice::E, 3) => Self::E3,
                (Slice::M, 1) => Self::M1,
                (Slice::M, 2) => Self::M2,
                (Slice::M, 3) => Self::M3,
                (Slice::S, 1) => Self::S1,
                (Slice::S, 2) => Self::S2,
                (Slice::S, 3) => Self::S3,
                _ => unreachable!(),
            },
        };
        Ok(self * turn)
    }

    /// Apply a sequence of [`Move`]s to the edges.
    #[cfg(test)]
    pub fn apply_alg<A: IntoIterator<Item = Move>>(
        mut self,
        alg: A,
    ) -> Result<Self, ApplyMoveError> {
        for mov in alg.into_iter() {
            self = self.apply_move(mov)?;
        }
        Ok(self)
    }

    /// Get the inverse of this group element.
    pub const fn inverse(&self) -> Self {
        let permutation = self.permutation.inverse();
        Self {
            permutation,
            orientation: Orientation::const_mul(&permutation, &self.orientation.inverse()),
        }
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
impl Edges {
    /// The identity element of the 3x3x3 edges group. This is the solved state.
    pub const IDENTITY: Self = Self {
        orientation: Orientation::IDENTITY,
        permutation: Permutation::IDENTITY,
    };

    /// Edges with the U-face rotated 90 degrees clockwise.
    pub const U1: Self = Self {
        permutation: Permutation::from_array([UB, UR, UF, UL, DR, DF, DL, DB, FR, FL, BL, BR]),
        orientation: Orientation::IDENTITY,
    };
    /// Edges with the U-face rotated 180 degrees.
    pub const U2: Self = {
        let mut u2 = Self::U1;
        u2.const_mul(&Self::U1);
        u2
    };
    /// Edges with the U-face rotated 90 degrees counterclockwise.
    pub const U3: Self = {
        let mut u3 = Self::U2;
        u3.const_mul(&Self::U1);
        u3
    };
    /// Edges with the R-face rotated 90 degrees clockwise.
    pub const R1: Self = Self {
        permutation: Permutation::from_array([FR, UF, UL, UB, BR, DF, DL, DB, DR, FL, BL, UR]),
        orientation: Orientation::IDENTITY,
    };
    /// Edges with the R-face rotated 180 degrees.
    pub const R2: Self = {
        let mut r2 = Self::R1;
        r2.const_mul(&Self::R1);
        r2
    };
    /// Edges with the R-face rotated 90 degrees counterclockwise.
    pub const R3: Self = {
        let mut r3 = Self::R2;
        r3.const_mul(&Self::R1);
        r3
    };
    /// Edges with the F-face rotated 90 degrees clockwise.
    pub const F1: Self = Self {
        permutation: Permutation::from_array([UR, FL, UL, UB, DR, FR, DL, DB, UF, DF, BL, BR]),
        orientation: Orientation::from_array([0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0]),
    };
    /// Edges with the F-face rotated 180 degrees.
    pub const F2: Self = {
        let mut f2 = Self::F1;
        f2.const_mul(&Self::F1);
        f2
    };
    /// Edges with the F-face rotated 90 degrees counterclockwise.
    pub const F3: Self = {
        let mut f3 = Self::F2;
        f3.const_mul(&Self::F1);
        f3
    };
    /// Edges with the D-face rotated 90 degrees clockwise.
    pub const D1: Self = Self {
        permutation: Permutation::from_array([UR, UF, UL, UB, DF, DL, DB, DR, FR, FL, BL, BR]),
        orientation: Orientation::IDENTITY,
    };
    /// Edges with the D-face rotated 180 degrees.
    pub const D2: Self = {
        let mut d2 = Self::D1;
        d2.const_mul(&Self::D1);
        d2
    };
    /// Edges with the D-face rotated 90 degrees counterclockwise.
    pub const D3: Self = {
        let mut d3 = Self::D2;
        d3.const_mul(&Self::D1);
        d3
    };
    /// Edges with the L-face rotated 90 degrees clockwise.
    pub const L1: Self = Self {
        permutation: Permutation::from_array([UR, UF, BL, UB, DR, DF, FL, DB, FR, UL, DL, BR]),
        orientation: Orientation::IDENTITY,
    };
    /// Edges with the L-face rotated 180 degrees.
    pub const L2: Self = {
        let mut l2 = Self::L1;
        l2.const_mul(&Self::L1);
        l2
    };
    /// Edges with the L-face rotated 90 degrees counterclockwise.
    pub const L3: Self = {
        let mut l3 = Self::L2;
        l3.const_mul(&Self::L1);
        l3
    };
    /// Edges with the B-face rotated 90 degrees clockwise.
    pub const B1: Self = Self {
        permutation: Permutation::from_array([UR, UF, UL, BR, DR, DF, DL, BL, FR, FL, UB, DB]),
        orientation: Orientation::from_array([0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1]),
    };
    /// Edges with the B-face rotated 180 degrees.
    pub const B2: Self = {
        let mut b2 = Self::B1;
        b2.const_mul(&Self::B1);
        b2
    };
    /// Edges with the B-face rotated 90 degrees counterclockwise.
    pub const B3: Self = {
        let mut b3 = Self::B2;
        b3.const_mul(&Self::B1);
        b3
    };
    /// Edges with the E-slice turned once.
    pub const E1: Self = Self {
        permutation: Permutation::from_array([UR, UF, UL, UB, DR, DF, DL, DB, FL, BL, BR, FR]),
        orientation: Orientation::from_array([0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1]),
    };
    /// Edges with the E-face turned twice.
    pub const E2: Self = {
        let mut e2 = Self::E1;
        e2.const_mul(&Self::E1);
        e2
    };
    /// Edges with the E-face turned three times (or once in the opposite direction).
    pub const E3: Self = {
        let mut e3 = Self::E2;
        e3.const_mul(&Self::E1);
        e3
    };
    /// Edges with the M-slice turned once.
    pub const M1: Self = Self {
        permutation: Permutation::from_array([UR, UB, UL, DB, DR, UF, DL, DF, FR, FL, BL, BR]),
        orientation: Orientation::from_array([0, 1, 0, 1, 0, 1, 0, 1, 0, 0, 0, 0]),
    };
    /// Edges with the M-face turned twice.
    pub const M2: Self = {
        let mut m2 = Self::M1;
        m2.const_mul(&Self::M1);
        m2
    };
    /// Edges with the M-face turned three times (or once in the opposite direction).
    pub const M3: Self = {
        let mut m3 = Self::M2;
        m3.const_mul(&Self::M1);
        m3
    };
    /// Edges with the S-slice turned once.
    pub const S1: Self = Self {
        permutation: Permutation::from_array([UL, UF, DL, UB, UR, DF, DR, DB, FR, FL, BL, BR]),
        orientation: Orientation::from_array([1, 0, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0]),
    };
    /// Edges with the S-face turned twice.
    pub const S2: Self = {
        let mut s2 = Self::S1;
        s2.const_mul(&Self::S1);
        s2
    };
    /// Edges with the S-face turned three times (or once in the opposite direction).
    pub const S3: Self = {
        let mut s3 = Self::S2;
        s3.const_mul(&Self::S1);
        s3
    };

    /// Edges rotated 90 degrees around the x-Axis (following the turn of the R face).
    pub const X1: Self = {
        let mut x1 = Self::M3;
        x1.const_mul(&Self::R1);
        x1.const_mul(&Self::L3);
        x1
    };
    /// Edges rotated 180 degrees around the x-Axis.
    pub const X2: Self = {
        let mut x2 = Self::X1;
        x2.const_mul(&Self::X1);
        x2
    };
    /// Edges rotated 270 degrees around the x-Axis (following the turn of the R face).
    pub const X3: Self = {
        let mut x3 = Self::X2;
        x3.const_mul(&Self::X1);
        x3
    };
    /// Edges rotated 90 degrees around the y-Axis (following the turn of the U face).
    pub const Y1: Self = {
        let mut y1 = Self::E3;
        y1.const_mul(&Self::U1);
        y1.const_mul(&Self::D3);
        y1
    };
    /// Edges rotated 180 degrees around the y-Axis.
    pub const Y2: Self = {
        let mut y2 = Self::Y1;
        y2.const_mul(&Self::Y1);
        y2
    };
    /// Edges rotated 270 degrees around the y-Axis (following the turn of the U face).
    pub const Y3: Self = {
        let mut y3 = Self::Y2;
        y3.const_mul(&Self::Y1);
        y3
    };
    /// Edges rotated 90 degrees around the z-Axis (following the turn of the F face).
    pub const Z1: Self = {
        let mut z1 = Self::S1;
        z1.const_mul(&Self::F1);
        z1.const_mul(&Self::B3);
        z1
    };
    /// Edges rotated 180 degrees around the z-Axis.
    pub const Z2: Self = {
        let mut z2 = Self::Z1;
        z2.const_mul(&Self::Z1);
        z2
    };
    /// Edges rotated 270 degrees around the z-Axis (following the turn of the F face).
    pub const Z3: Self = {
        let mut z3 = Self::Z2;
        z3.const_mul(&Self::Z1);
        z3
    };

    /// Point reflection of the cube through the origin.
    pub(crate) const POINT_REFLECTION: Self = Self {
        orientation: Orientation::IDENTITY,
        permutation: Permutation::from_array([DL, DB, DR, DF, UL, UB, UR, UF, BL, BR, FR, FL]),
    };
}

impl Debug for Edges {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if *self == Self::IDENTITY {
            f.write_str("Edges::IDENTITY")
        } else {
            f.debug_struct("Edges")
                .field("orientation", &self.orientation)
                .field("permutation", &self.permutation)
                .finish()
        }
    }
}

impl Default for Edges {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[cfg(feature = "rand")]
impl Distribution<Edges> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Edges {
        Edges {
            orientation: rng.random(),
            permutation: rng.random(),
        }
    }
}

impl Mul for Edges {
    type Output = Self;

    fn mul(mut self, rhs: Self) -> Self {
        self *= rhs;
        self
    }
}

impl MulAssign for Edges {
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
            let mut cube = Edges::IDENTITY;
            cube = cube.apply_move(mov).unwrap();
            assert_ne!(cube, Edges::IDENTITY);
            cube = cube.apply_move(mov.inverse()).unwrap();
            assert_eq!(cube, Edges::IDENTITY);
        }
    }

    #[test]
    fn sexy_move() {
        let sexy_move = Alg::from_str("R U R' U'").unwrap();
        let mut cube = Edges::IDENTITY;
        for _ in 0..2 {
            cube = cube.apply_alg(&sexy_move).unwrap();
            assert_ne!(cube, Edges::IDENTITY);
        }
        cube = cube.apply_alg(&sexy_move).unwrap();
        assert_eq!(cube, Edges::IDENTITY);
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
            let mut cube = Edges::IDENTITY;
            for (i, mov) in alg.iter().enumerate() {
                if i != 0 {
                    assert_ne!(cube, Edges::IDENTITY);
                }
                cube = cube.apply_move(mov).unwrap();
            }
            assert_eq!(cube, Edges::IDENTITY);
        }
    }

    #[cfg(feature = "rand")]
    #[test]
    fn random_inverse() {
        const REPS: usize = 1000;

        let mut rng = ChaCha8Rng::seed_from_u64(2025_07_26_20_18);
        for _ in 0..REPS {
            let cube: Edges = rng.random();
            assert_eq!(cube * cube.inverse(), Edges::IDENTITY);
            assert_eq!(cube.inverse() * cube, Edges::IDENTITY);
        }
    }
}
