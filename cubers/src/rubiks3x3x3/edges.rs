use {
    crate::{
        alg::{
            ApplyMoveError, ApplyMoveErrorKind, Move,
            moves::{Axis, Face, MoveKind, Slice},
        },
        groups::{Orientation, Permutation},
    },
    std::ops::{Mul, MulAssign},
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
pub const U_EDGES: [usize; 4] = [UR, UF, UL, UB];
/// The edges of the bottom layer (D-layer).
pub const D_EDGES: [usize; 4] = [DR, DF, DL, DB];
/// The edges of the equator slice (E-slice).
pub const E_EDGES: [usize; 4] = [FR, FL, BL, BR];

// TODO: Document
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Edges {
    pub(crate) orientation: Orientation<12, 2>,
    pub(crate) permutation: Permutation<12>,
}

impl Edges {
    // FIXME: It would be nice to have this tested more thoroughly (especially slice moves and rotations)
    /// Apply a [`Move`] to the edges.
    pub fn apply_move(mut self, mov: Move) -> Result<Self, ApplyMoveError> {
        let turn = match mov.kind {
            MoveKind::FaceTurn(face) => match face {
                Face::U => Self::U1,
                Face::R => Self::R1,
                Face::F => Self::F1,
                Face::D => Self::D1,
                Face::L => Self::L1,
                Face::B => Self::B1,
            },
            MoveKind::OuterBlockMove { face, num_layers } => {
                if num_layers != 2 {
                    return Err(ApplyMoveError::with_message(
                        ApplyMoveErrorKind::NotCompatible,
                        "Wide moves affecting more than 2 layers cannot be applied to a 3x3x3 Rubik's Cube",
                    ));
                }
                debug_assert_eq!(num_layers, 2);
                match face {
                    Face::U => Self::U1 * Self::E1 * Self::E1 * Self::E1,
                    Face::R => Self::R1 * Self::M1 * Self::M1 * Self::M1,
                    Face::F => Self::F1 * Self::S1,
                    Face::D => Self::D1 * Self::E1,
                    Face::L => Self::L1 * Self::M1,
                    Face::B => Self::B1 * Self::S1 * Self::S1 * Self::S1,
                }
            }
            MoveKind::Rotation(axis) => match axis {
                Axis::X => {
                    let l_wide = Self::L1 * Self::M1;
                    Self::R1 * l_wide * l_wide * l_wide
                }
                Axis::Y => {
                    let d_wide = Self::D1 * Self::E1;
                    Self::U1 * d_wide * d_wide * d_wide
                }
                Axis::Z => Self::F1 * Self::S1 * Self::B1 * Self::B1 * Self::B1,
            },
            MoveKind::SliceMove(slice) => match slice {
                Slice::E => Self::E1,
                Slice::M => Self::M1,
                Slice::S => Self::S1,
            },
        };
        for _ in 0..mov.num_turns() {
            self *= turn;
        }
        Ok(self)
    }

    /// Apply a sequence of [`Move`]s to the edges.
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
        orientation: Orientation::from_array_unchecked([0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0]),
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
        orientation: Orientation::from_array_unchecked([0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1]),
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
        orientation: Orientation::from_array_unchecked([0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1]),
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
        orientation: Orientation::from_array_unchecked([0, 1, 0, 1, 0, 1, 0, 1, 0, 0, 0, 0]),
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
        orientation: Orientation::from_array_unchecked([1, 0, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0]),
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
}
