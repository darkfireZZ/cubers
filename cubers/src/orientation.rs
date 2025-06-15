/// Contains [`Orientation`].
use {
    crate::{CyclicGroupProduct, Permutation},
    std::{
        default::Default,
        error::Error,
        fmt::{self, Display, Formatter},
        ops::{Add, AddAssign, Mul},
    },
};

/// Represents the direct product of `N` cyclic groups of order `P` with the additional constraint
/// that all components sum up to a multiple of `P`.
///
/// Note that this is just a restricted wrapper of [`CyclicGroupProduct`].
/// Please refer to the documentation of [`CyclicGroupProduct`] for details.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Orientation<const N: usize, const P: u8> {
    // INVARIANT: the sum of all components always sum up to a multiple of P
    inner: CyclicGroupProduct<N, P>,
}

impl<const N: usize, const P: u8> Orientation<N, P> {
    /// The identity element of the group.
    pub const IDENTITY: Self = Self {
        inner: CyclicGroupProduct::IDENTITY,
    };

    /// Invert this group element in place.
    ///
    /// This is a wrapper of [`CyclicGroupProduct::invert`].
    pub fn invert(&mut self) {
        self.inner.invert()
    }

    /// Get the inverse of this group element.
    ///
    /// This is a wrapper of [`CyclicGroupProduct::inverse`].
    pub fn inverse(&self) -> Self {
        Self {
            inner: self.inner.inverse(),
        }
    }
}

/* ============== operator overloads (group operations) ============== */

impl<const N: usize, const P: u8> Add for Orientation<N, P> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            inner: self.inner + rhs.inner,
        }
    }
}

impl<const N: usize, const P: u8> Add for &Orientation<N, P> {
    type Output = Orientation<N, P>;

    fn add(self, rhs: Self) -> Orientation<N, P> {
        Orientation {
            inner: &self.inner + &rhs.inner,
        }
    }
}

impl<const N: usize, const P: u8> AddAssign for Orientation<N, P> {
    fn add_assign(&mut self, rhs: Self) {
        self.inner += rhs.inner;
    }
}

impl<const N: usize, const P: u8> AddAssign<&Self> for Orientation<N, P> {
    fn add_assign(&mut self, rhs: &Self) {
        self.inner += &rhs.inner;
    }
}

impl<const N: usize, const P: u8> Mul<&Orientation<N, P>> for &Permutation<N> {
    type Output = Orientation<N, P>;

    fn mul(self, rhs: &Orientation<N, P>) -> Self::Output {
        Orientation {
            inner: self * &rhs.inner,
        }
    }
}

/* ============== other trait implementations ============== */

impl<const N: usize, const P: u8> Default for Orientation<N, P> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<const N: usize, const P: u8> Display for Orientation<N, P> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl<const N: usize, const P: u8> TryFrom<[u8; N]> for Orientation<N, P> {
    type Error = NotAnOrientation;

    /// Creates a [`Orientation`] from an array (interpreted as vector of integers).
    ///
    /// # Errors
    ///
    /// The components of the given array must sum up to a multiple of `P`.
    /// Otherwise an error is returned.
    ///
    /// ```
    /// # use cubers::Orientation;
    /// assert!(Orientation::<2, 2>::try_from([0, 1]).is_err());
    /// ```
    fn try_from(mut vec: [u8; N]) -> Result<Self, Self::Error> {
        let mut sum: u32 = 0;
        for elem in &mut vec {
            sum += *elem as u32;
            *elem %= P;
        }
        if sum % (P as u32) == 0 {
            Ok(Self {
                inner: CyclicGroupProduct { value: vec },
            })
        } else {
            Err(NotAnOrientation {})
        }
    }
}

/// Indicates that some object is not a valid orientation.
#[derive(Clone, Debug)]
pub struct NotAnOrientation {}

impl Display for NotAnOrientation {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str("Not a valid orientation")
    }
}

impl Error for NotAnOrientation {}

/// The following functions may only be used if `P^(N-1)` fits inside a [`usize`].
impl<const N: usize, const P: u8> Orientation<N, P> {
    /// True exactly if `P^(N-1)` does not fit in a [`usize`].
    const INDEX_BOUND_OVERFLOWS: bool = {
        let pow_n2 = (P as usize).overflowing_pow((N - 2) as u32);
        let pow_n1 = (P as usize).overflowing_pow((N - 1) as u32);
        pow_n2.1 || (pow_n1.1 && pow_n1.0 != 0)
    };
    const INDEX_BOUND: usize = (P as usize).wrapping_pow((N - 1) as u32).wrapping_sub(1);

    /// Maps this orientation to a unique index in `[0, P^(N-1))`.
    /// Otherwise it's only testing 0..N, which misses most permutations.
    /// The identity orientation is mapped to the index 0.
    /// ```
    /// # use cubers::Orientation;
    /// let id = Orientation::<7, 7>::IDENTITY;
    /// assert_eq!(id.to_unique_index(), 0);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `P^(N-1)` does not fit in a [`usize`].
    ///
    /// This is allowed:
    /// ```
    /// # use cubers::Orientation;
    /// let mut max_arr = [1; 65];
    /// max_arr[64] = 0;
    /// assert_eq!(
    ///     Orientation::<{ (usize::BITS + 1) as usize }, 2>::try_from(max_arr).unwrap().to_unique_index(),
    ///     usize::MAX,
    /// );
    /// ```
    ///
    /// While this will panic:
    /// ```should_panic
    /// # use cubers::Orientation;
    /// Orientation::<{ (usize::BITS + 2) as usize }, 2>::IDENTITY.to_unique_index();
    /// ```
    pub fn to_unique_index(&self) -> usize {
        if Self::INDEX_BOUND_OVERFLOWS {
            panic!("(N, P) combination out of range");
        }

        let mut index = 0;
        for i in (0..(N - 1)).rev() {
            index = index * (P as usize) + (self.inner.value[i] as usize);
        }
        index
    }

    /// Maps this orientation to a unique index in `[0, P^(N-1))`.
    ///
    /// Index 0 is mapped to the identity orientation.
    /// ```
    /// # use cubers::Orientation;
    /// let expected = Orientation::<9, 8>::IDENTITY;
    /// let actual = Orientation::from_unique_index(0);
    /// assert_eq!(actual, expected);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `P^(N-1)` does not fit in a [`usize`].
    ///
    /// This is allowed:
    /// ```
    /// # use cubers::Orientation;
    /// let mut max_arr = [1; 65];
    /// max_arr[64] = 0;
    /// assert_eq!(
    ///     Orientation::<{ (usize::BITS + 1) as usize }, 2>::from_unique_index(usize::MAX),
    ///     Orientation::try_from(max_arr).unwrap(),
    /// );
    /// ```
    ///
    /// While this will panic:
    /// ```should_panic
    /// # use cubers::Orientation;
    /// Orientation::<{ (usize::BITS + 2) as usize }, 2>::from_unique_index(0);
    /// ```
    pub fn from_unique_index(mut index: usize) -> Self {
        if Self::INDEX_BOUND_OVERFLOWS {
            panic!("(N, P) combination out of range");
        }
        if index > Self::INDEX_BOUND {
            panic!("index out of range");
        }

        let mut value = [0; N];
        let mut sum: usize = 0;
        for i in 0..(N - 1) {
            let val = index % (P as usize);
            value[i] = val as u8;
            sum += val;
            index /= P as usize;
        }
        value[N - 1] = ((N * (P as usize) - sum) % (P as usize)) as u8;
        Self {
            inner: CyclicGroupProduct { value },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_and_from_unique_index_bijective() {
        const N: usize = 7;
        const P: u8 = 3;
        for idx in 0..(P as usize).pow((N - 1) as u32) {
            let bijected = Orientation::<N, P>::from_unique_index(idx).to_unique_index();
            assert_eq!(idx, bijected);
        }
    }

    #[test]
    #[should_panic]
    fn index_out_of_bounds() {
        Orientation::<7, 3>::from_unique_index(3usize.pow(7 - 1));
    }
}
