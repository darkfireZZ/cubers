use {
    crate::{
        groups::{Orientation, Permutation},
        rubiks2x2x2::{DLB, DLF, DRB, DRF, Indexed2x2x2, Rubiks2x2x2, ULB, ULF, URB, URF},
    },
    std::ops::{Mul, MulAssign},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fixed2x2x2 {
    pub orientation: Orientation<7, 3>,
    pub permutation: Permutation<7>,
}

/// Associated constants.
impl Fixed2x2x2 {
    /// The identity element of the 2x2x2 Rubik's Cube group. This is the solved cube.
    pub const IDENTITY: Self = Self {
        orientation: Orientation::IDENTITY,
        permutation: Permutation::IDENTITY,
    };

    pub const U1: Self = Self {
        permutation: Permutation::from_array_unchecked([URB, URF, ULF, ULB, DRF, DLF, DRB]),
        orientation: Orientation::IDENTITY,
    };
    pub const R1: Self = Self {
        permutation: Permutation::from_array_unchecked([DRF, ULF, ULB, URF, DRB, DLF, URB]),
        orientation: Orientation::from_array_unchecked([2, 0, 0, 1, 1, 0, 2]),
    };
    pub const F1: Self = Self {
        permutation: Permutation::from_array_unchecked([ULF, DLF, ULB, URB, URF, DRF, DRB]),
        orientation: Orientation::from_array_unchecked([1, 2, 0, 0, 2, 1, 0]),
    };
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
    // FIXME: Use a better error type?
    type Error = ();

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
            Err(())
        }
    }
}

impl From<Indexed2x2x2> for Fixed2x2x2 {
    fn from(indexed: Indexed2x2x2) -> Self {
        Self {
            orientation: Orientation::from_index(indexed.orientation as usize),
            permutation: Permutation::from_index(indexed.permutation as usize),
        }
    }
}
