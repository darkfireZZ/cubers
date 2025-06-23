use {
    crate::{
        Orientation, Permutation,
        alg::{
            ApplyMoveError, ApplyMoveErrorKind, Move,
            moves::{Axis, Face, MoveKind},
        },
    },
    std::ops::{Mul, MulAssign},
};

// TODO: Add documentation
/// A 2x2x2 Rubik's Cube.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Rubiks2x2x2 {
    orientation: Orientation<8, 3>,
    permutation: Permutation<8>,
}

const URF: usize = 0;
const ULF: usize = 1;
const ULB: usize = 2;
const URB: usize = 3;
const DRF: usize = 4;
const DLF: usize = 5;
const DRB: usize = 6;
const DLB: usize = 7;

impl Rubiks2x2x2 {
    /// Create a new [`Rubiks2x2x2`]. Returns [`Self::IDENTITY`].
    pub fn new() -> Self {
        Self::IDENTITY
    }

    /// Apply a [`Move`] to the cube.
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
            MoveKind::OuterBlockMove { .. } => {
                return Err(ApplyMoveError::with_message(
                    ApplyMoveErrorKind::NotCompatible,
                    "Wide moves cannot be applied to a 2x2x2 Rubik's Cube",
                ));
            }
            MoveKind::Rotation(axis) => match axis {
                Axis::X => Self::R1 * Self::L1 * Self::L1 * Self::L1,
                Axis::Y => Self::U1 * Self::D1 * Self::D1 * Self::D1,
                Axis::Z => Self::F1 * Self::B1 * Self::B1 * Self::B1,
            },
            MoveKind::SliceMove(_) => {
                return Err(ApplyMoveError::with_message(
                    ApplyMoveErrorKind::NotCompatible,
                    "Slice moves cannot be applied to a 2x2x2 Rubik's Cube",
                ));
            }
        };
        for _ in 0..mov.num_turns() {
            self *= turn;
        }
        Ok(self)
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
}

/// Associated constants.
impl Rubiks2x2x2 {
    /// The identity element of the 2x2x2 Rubik's Cube group. This is the solved cube.
    ///
    /// # Examples
    ///
    /// To test if a [`Rubiks2x2x2`] is solved, compare it to the identity element.
    /// ```
    /// # use cubers::Rubiks2x2x2;
    /// fn is_solved(cube: Rubiks2x2x2) -> bool {
    ///     cube == Rubiks2x2x2::IDENTITY
    /// }
    ///
    /// assert!(is_solved(Rubiks2x2x2::new()));
    /// ```
    ///
    /// The identity times the identity is the identity.
    /// ```
    /// # use cubers::Rubiks2x2x2;
    /// assert_eq!(Rubiks2x2x2::IDENTITY, Rubiks2x2x2::IDENTITY * Rubiks2x2x2::IDENTITY);
    /// ```
    ///
    /// An [`Alg`](crate::alg::Alg) that does not change the cube:
    /// ```
    /// # use {
    /// #     cubers::{alg::Alg, Rubiks2x2x2},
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
    /// # use cubers::{alg::Move, Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::U1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::U1);
    /// ```
    pub const U1: Self = Self {
        permutation: Permutation::from_array_unchecked([URB, URF, ULF, ULB, DRF, DLF, DRB, DLB]),
        orientation: Orientation::IDENTITY,
    };
    /// Cube with the U-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::R1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::R1);
    /// ```
    pub const R1: Self = Self {
        permutation: Permutation::from_array_unchecked([DRF, ULF, ULB, URF, DRB, DLF, URB, DLB]),
        orientation: Orientation::from_array_unchecked([2, 0, 0, 1, 1, 0, 2, 0]),
    };
    /// Cube with the U-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::F1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::F1);
    /// ```
    pub const F1: Self = Self {
        permutation: Permutation::from_array_unchecked([ULF, DLF, ULB, URB, URF, DRF, DRB, DLB]),
        orientation: Orientation::from_array_unchecked([1, 2, 0, 0, 2, 1, 0, 0]),
    };
    /// Cube with the U-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::L1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::L1);
    /// ```
    pub const D1: Self = Self {
        permutation: Permutation::from_array_unchecked([URF, ULF, ULB, URB, DLF, DLB, DRF, DRB]),
        orientation: Orientation::IDENTITY,
    };
    /// Cube with the U-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::D1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::D1);
    /// ```
    pub const L1: Self = Self {
        permutation: Permutation::from_array_unchecked([URF, ULB, DLB, URB, DRF, ULF, DRB, DLF]),
        orientation: Orientation::from_array_unchecked([0, 1, 2, 0, 0, 2, 0, 1]),
    };
    /// Cube with the U-face rotated 90 degrees clockwise.
    ///
    /// ```
    /// # use cubers::{alg::Move, Rubiks2x2x2};
    /// let cube = Rubiks2x2x2::IDENTITY.apply_move(Move::B1).unwrap();
    /// assert_eq!(cube, Rubiks2x2x2::B1);
    /// ```
    pub const B1: Self = Self {
        permutation: Permutation::from_array_unchecked([URF, ULF, URB, DRB, DRF, DLF, DLB, ULB]),
        orientation: Orientation::from_array_unchecked([0, 0, 1, 2, 0, 0, 1, 2]),
    };
}

impl Default for Rubiks2x2x2 {
    fn default() -> Self {
        Self::IDENTITY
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
}
