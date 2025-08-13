use {
    crate::{
        alg::{
            ApplyMoveError, ApplyMoveErrorKind, Move,
            moves::{Face, MoveKind},
        },
        groups::{Orientation, Permutation},
        rubiks2x2x2::{self, DLB, DLF, DRB, DRF, Indexed2x2x2, Rubiks2x2x2, ULB, ULF, URB, URF},
    },
    std::{
        error::Error,
        fmt::{self, Display, Formatter},
        ops::{Mul, MulAssign},
    },
};

#[cfg(feature = "rand")]
use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
};

/// A 2x2x2 cube with the `DLB` corner fixed in place.
///
/// [`Fixed2x2x2`] is a restricted 2x2x2 Rubik's Cube implementation.
/// Fixing the `DLB` corner into place ensures that every state of the 2x2x2 Rubik's Cube can only
/// be represented in one unique way (instead of 24 as in [`Rubiks2x2x2`]).
///
/// When should you use a [`Fixed2x2x2`] over a [`Rubiks2x2x2`]?
/// 1. Almost never.
///    For most purposes a [`Rubiks2x2x2`] does the job fine.
///    If you don't have a good reason to use a [`Fixed2x2x2`], use a [`Rubiks2x2x2`].
/// 2. If you care about performance.
///    Some functions specialized for [`Fixed2x2x2`]s may outperform their [`Rubiks2x2x2`]
///    counterparts.
/// 3. If you care about the guarantees that a [`Fixed2x2x2`] gives you.
///    For example, in cube solvers it is often useful to have a unique way of representing every
///    state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Fixed2x2x2 {
    pub(crate) orientation: Orientation<7, 3>,
    pub(crate) permutation: Permutation<7>,
}

impl Fixed2x2x2 {
    /// The number of unique states of a 2x2x2 Rubik's Cube.
    ///
    /// States identical up to a rotation are counted once.
    ///
    /// This is the same as [`Rubiks2x2x2::NUM_STATES_UNIQUE`].
    /// ```
    /// # use cubers::rubiks2x2x2::{Rubiks2x2x2, Fixed2x2x2};
    /// assert_eq!(Fixed2x2x2::NUM_STATES, Rubiks2x2x2::NUM_STATES_UNIQUE);
    /// ```
    pub const NUM_STATES: usize = 3_674_160;

    /// The identity element of the 2x2x2 Rubik's Cube group. This is the solved cube.
    pub const IDENTITY: Self = Self {
        orientation: Orientation::IDENTITY,
        permutation: Permutation::IDENTITY,
    };

    /// Create a new [`Fixed2x2x2`]. Returns [`Self::IDENTITY`].
    #[must_use]
    pub const fn new() -> Self {
        Self::IDENTITY
    }

    /// Test if this cube is solved.
    ///
    /// This is the same as comparing to [`Self::IDENTITY`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Fixed2x2x2};
    /// // The identity is solved.
    /// assert!(Fixed2x2x2::IDENTITY.is_solved());
    ///
    /// // But if we apply a move, the cube is not solved anymore.
    /// let mov_cube = Fixed2x2x2::new().apply_move(Move::F3).unwrap();
    /// assert!(!mov_cube.is_solved());
    /// ```
    #[must_use]
    pub fn is_solved(&self) -> bool {
        *self == Self::IDENTITY
    }

    /// Apply a [`Move`] to the cube.
    ///
    /// # Errors
    ///
    /// Fails if the move cannot be applied to a [`Fixed2x2x2`].
    /// This is the case for example if the move is a wide move or a slice move.
    ///
    /// ```
    /// # use cubers::{alg::Move, rubiks2x2x2::Fixed2x2x2};
    /// assert!(Fixed2x2x2::new().apply_move("Dw'".parse().unwrap()).is_err());
    /// assert!(Fixed2x2x2::new().apply_move(Move::M2).is_err());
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
                (Face::D | Face::L | Face::B, _) => {
                    return Err(ApplyMoveError::with_message(
                        ApplyMoveErrorKind::NotSupported,
                        "Only U-, R- and F-layer moves are supported",
                    ));
                }
                _ => unreachable!(),
            },
            MoveKind::OuterBlockMove { .. } => {
                return Err(ApplyMoveError::with_message(
                    ApplyMoveErrorKind::NotCompatible,
                    "Wide moves cannot be applied to a 2x2x2 Rubik's Cube",
                ));
            }
            MoveKind::Rotation(_) => {
                return Err(ApplyMoveError::with_message(
                    ApplyMoveErrorKind::NotSupported,
                    "Rotations are not supported",
                ));
            }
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
    ///     rubiks2x2x2::Fixed2x2x2,
    /// };
    ///
    /// let move_seq = [Move::R1, Move::U1, Move::R3, Move::U3];
    /// let alg = "R U R' U'".parse::<Alg>().unwrap();
    ///
    /// // All of the following are equivalent:
    ///
    /// // Variant 1: Apply single moves
    /// let mut cube_v1 = Fixed2x2x2::new();
    /// for mov in move_seq {
    ///     cube_v1 = cube_v1.apply_move(mov).unwrap();
    /// }
    ///
    /// // Variant 2: Apply sequence of moves
    /// let cube_v2 = Fixed2x2x2::new().apply_alg(move_seq).unwrap();
    ///
    /// // Variant 3: Apply alg
    /// let cube_v3 = Fixed2x2x2::new().apply_alg(&alg).unwrap();
    ///
    /// assert_eq!(cube_v1, cube_v2);
    /// assert_eq!(cube_v2, cube_v3);
    /// ```
    ///
    /// # Errors
    ///
    /// Fails if any move in the alg cannot be applied to a [`Fixed2x2x2`].
    /// This is the case for example if the alg contains a wide move or a slice move.
    ///
    /// ```
    /// # use cubers::{alg::Alg, rubiks2x2x2::Fixed2x2x2};
    /// assert!(Fixed2x2x2::new().apply_alg("Rw2".parse::<Alg>().unwrap()).is_err());
    /// assert!(Fixed2x2x2::new().apply_alg("M' U2 M".parse::<Alg>().unwrap()).is_err());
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
        let mut new_orientation = rhs.orientation;
        new_orientation.const_add(&Orientation::const_mul(&rhs.permutation, &self.orientation));
        self.orientation = new_orientation;
        self.permutation = rhs.permutation.const_mul(&self.permutation);
    }

    pub(crate) const U1: Self = Self {
        permutation: Permutation::from_array([URB, URF, ULF, ULB, DRF, DLF, DRB]),
        orientation: Orientation::IDENTITY,
    };
    pub(crate) const U2: Self = {
        let mut u2 = Self::U1;
        u2.const_mul(&Self::U1);
        u2
    };
    pub(crate) const U3: Self = {
        let mut u3 = Self::U2;
        u3.const_mul(&Self::U1);
        u3
    };
    pub(crate) const R1: Self = Self {
        permutation: Permutation::from_array([DRF, ULF, ULB, URF, DRB, DLF, URB]),
        orientation: Orientation::from_array([2, 0, 0, 1, 1, 0, 2]),
    };
    pub(crate) const R2: Self = {
        let mut r2 = Self::R1;
        r2.const_mul(&Self::R1);
        r2
    };
    pub(crate) const R3: Self = {
        let mut r3 = Self::R2;
        r3.const_mul(&Self::R1);
        r3
    };
    pub(crate) const F1: Self = Self {
        permutation: Permutation::from_array([ULF, DLF, ULB, URB, URF, DRF, DRB]),
        orientation: Orientation::from_array([1, 2, 0, 0, 2, 1, 0]),
    };
    pub(crate) const F2: Self = {
        let mut f2 = Self::F1;
        f2.const_mul(&Self::F1);
        f2
    };
    pub(crate) const F3: Self = {
        let mut f3 = Self::F2;
        f3.const_mul(&Self::F1);
        f3
    };

    /// Converts this 2x2x2 to a unique index between 0 and [`Self::NUM_STATES`] (exclusive).
    ///
    /// Index 0 corresponds to the identity element.
    /// ```
    /// # use cubers::rubiks2x2x2::Fixed2x2x2;
    /// assert_eq!(Fixed2x2x2::IDENTITY.to_index(), 0);
    /// ```
    ///
    /// See [`Fixed2x2x2::from_index`] for the mapping in the other direction.
    #[must_use]
    pub fn to_index(&self) -> u32 {
        (self.orientation.to_index() * rubiks2x2x2::NUM_PERMUTATIONS + self.permutation.to_index())
            as u32
    }

    /// Initialize a [`Fixed2x2x2`] from a unique index between 0 and [`Self::NUM_STATES`]
    /// (exclusive).
    ///
    /// Index 0 corresponds to the identity element.
    /// ```
    /// # use cubers::rubiks2x2x2::Fixed2x2x2;
    /// assert_eq!(Fixed2x2x2::from_index(0), Fixed2x2x2::IDENTITY);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of range.
    /// ```should_panic
    /// # use cubers::rubiks2x2x2::Fixed2x2x2;
    /// Fixed2x2x2::from_index(Fixed2x2x2::NUM_STATES as u32);
    /// ```
    #[must_use]
    pub fn from_index(index: u32) -> Self {
        Self {
            orientation: Orientation::from_index(index as usize / rubiks2x2x2::NUM_PERMUTATIONS),
            permutation: Permutation::from_index(index as usize % rubiks2x2x2::NUM_PERMUTATIONS),
        }
    }
}

impl Default for Fixed2x2x2 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Mul for Fixed2x2x2 {
    type Output = Self;

    fn mul(mut self, rhs: Self) -> Self {
        self *= rhs;
        self
    }
}

impl MulAssign for Fixed2x2x2 {
    fn mul_assign(&mut self, rhs: Self) {
        self.orientation = rhs.orientation + &rhs.permutation * &self.orientation;
        self.permutation = rhs.permutation * self.permutation;
    }
}

impl TryFrom<&Rubiks2x2x2> for Fixed2x2x2 {
    type Error = NotConvertibleToFixed2x2x2;

    fn try_from(cube: &Rubiks2x2x2) -> Result<Self, Self::Error> {
        let permutation = cube.permutation.as_array();
        let orientation = cube.orientation.as_array();
        if (permutation[7] == DLB) && (orientation[7] == 0) {
            Ok(Self {
                orientation: Orientation::from_array_unchecked(
                    orientation[0..7].try_into().expect("is slice of length 7"),
                ),
                permutation: Permutation::from_array_unchecked(
                    permutation[0..7].try_into().expect("is slice of length 7"),
                ),
            })
        } else {
            Err(NotConvertibleToFixed2x2x2)
        }
    }
}

/// Indicates a failure to convert a [`Rubiks2x2x2`] to a [`Fixed2x2x2`].
#[derive(Debug, Clone, Copy)]
pub struct NotConvertibleToFixed2x2x2;

impl Display for NotConvertibleToFixed2x2x2 {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str("Rubiks2x2x2 cannot be converted to Fixed2x2x2")
    }
}

impl Error for NotConvertibleToFixed2x2x2 {}

impl From<Indexed2x2x2> for Fixed2x2x2 {
    fn from(indexed: Indexed2x2x2) -> Self {
        Self {
            orientation: Orientation::from_index(indexed.orientation as usize),
            permutation: Permutation::from_index(indexed.permutation as usize),
        }
    }
}

#[cfg(feature = "rand")]
impl Distribution<Fixed2x2x2> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Fixed2x2x2 {
        Fixed2x2x2 {
            orientation: rng.random(),
            permutation: rng.random(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_mapping_bijective() {
        for index in 0..Fixed2x2x2::NUM_STATES as u32 {
            let bijected = Fixed2x2x2::from_index(index).to_index();
            assert_eq!(index, bijected);
        }
    }
}
