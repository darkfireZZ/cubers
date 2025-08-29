//! Contains [`Orientation`].

use {
    crate::groups::{CyclicGroupProduct, Permutation},
    std::{
        default::Default,
        error::Error,
        fmt::{self, Debug, Display, Formatter},
        ops::{Add, AddAssign, Mul},
    },
};

// FIXME: [`Orientation`] used to be public in early development.
//        A bunch of doc-tests are left over from that time.
//        But unfortunately the tests don't run anymore because they need [`Orientation`] to be
//        public.
//        Deleting the tests would be a waste, and using #[doc(hidden)] breaks the private
//        documentation, which is why I opted to just `ignore` the tests.
//
//        Maybe there will be a more elegant solution available in future versions of rust or we
//        just remove all the doc-tests and put them into the lib tests.

#[cfg(feature = "rand")]
use rand::{
    Rng,
    distr::{Distribution, StandardUniform, Uniform},
};

/// Represents the direct product of `N` cyclic groups of order `P` with the additional constraint
/// that all components sum up to a multiple of `P`.
///
/// Note that this is just a restricted wrapper of [`CyclicGroupProduct`].
/// Please refer to the documentation of [`CyclicGroupProduct`] for details.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Orientation<const N: usize, const P: u8> {
    // INVARIANT: the sum of all components always sum up to a multiple of P
    inner: CyclicGroupProduct<N, P>,
}

impl<const N: usize, const P: u8> Orientation<N, P> {
    /// True exactly if `P^(N-1)` does not fit in a [`usize`].
    const INDEX_BOUND_OVERFLOWS: bool = {
        let pow_n2 = (P as usize).overflowing_pow((N - 2) as u32);
        let pow_n1 = (P as usize).overflowing_pow((N - 1) as u32);
        pow_n2.1 || (pow_n1.1 && pow_n1.0 != 0)
    };

    /// Returns true if all entries of the given array are less than `P` and the sum of all
    /// entries is a multiple of `P`.
    const fn array_is_orientation(orientation: &[u8; N]) -> bool {
        let mut sum: u32 = 0;
        let mut i = 0;
        while i < N {
            sum += orientation[i] as u32;
            if orientation[i] >= P {
                return false;
            }
            i += 1;
        }
        sum % (P as u32) == 0
    }

    /// The identity element of the group.
    pub const IDENTITY: Self = Self {
        inner: CyclicGroupProduct::IDENTITY,
    };

    /// Creates an [`Orientation`] from an array without validation.
    ///
    /// Use [`Self::try_from_array`] or [`Self::from_array`] instead unless absolutely certain that
    /// the given array is a valid orientation.
    /// That is, all entries of `perm` are less than `P` and the sum of all entries is a
    /// multiple of `P`.
    #[must_use]
    pub const fn from_array_unchecked(orientation: [u8; N]) -> Self {
        debug_assert!(
            Self::array_is_orientation(&orientation),
            "Not a valid orientation"
        );
        Self {
            inner: CyclicGroupProduct { value: orientation },
        }
    }

    /// Creates an [`Orientation`] from an array.
    ///
    /// # Errors
    ///
    /// The components of the given array must sum up to a multiple of `P`.
    /// Otherwise an error is returned.
    ///
    /// ```ignore
    /// # use cubers::groups::Orientation;
    /// assert!(Orientation::<2, 2>::try_from([0, 1]).is_err());
    /// ```
    pub const fn try_from_array(mut orientation: [u8; N]) -> Result<Self, NotAnOrientation> {
        let mut sum: u32 = 0;
        let mut i = 0;
        while i < N {
            sum += orientation[i] as u32;
            orientation[i] %= P;
            i += 1;
        }
        if sum % (P as u32) == 0 {
            Ok(Self::from_array_unchecked(orientation))
        } else {
            Err(NotAnOrientation {})
        }
    }

    /// Panicking version of [`Self::try_from_array`].
    ///
    /// See [`Self::try_from_array`] for more information.
    ///
    /// # Panics
    ///
    /// This function panics whenever [`Self::try_from_array`] would return an error.
    #[must_use]
    pub const fn from_array(orientation: [u8; N]) -> Self {
        match Self::try_from_array(orientation) {
            Ok(orientation) => orientation,
            Err(_) => panic!("Not a valid orientation"),
        }
    }

    /// Invert this group element in place.
    ///
    /// This is a wrapper of [`CyclicGroupProduct::invert`].
    pub const fn invert(&mut self) {
        self.inner.invert()
    }

    /// Get the inverse of this group element.
    ///
    /// This is a wrapper of [`CyclicGroupProduct::inverse`].
    #[must_use]
    pub const fn inverse(&self) -> Self {
        Self {
            inner: self.inner.inverse(),
        }
    }

    /// `const` [`Mul`] implementation.
    pub(crate) const fn const_mul(lhs: &Permutation<N>, rhs: &Self) -> Self {
        Self {
            inner: CyclicGroupProduct::const_mul(lhs, &rhs.inner),
        }
    }

    /// `const` [`AddAssign`] implementation
    pub(crate) const fn const_add(&mut self, rhs: &Self) {
        self.inner.const_add(&rhs.inner)
    }

    /// Returns the array representation of the orientation.
    #[must_use]
    pub const fn as_array(&self) -> &[u8; N] {
        self.inner.as_array()
    }

    const MAX_INDEX: usize = (P as usize).wrapping_pow((N - 1) as u32).wrapping_sub(1);

    /// Maps this orientation to a unique index in `[0, P^(N-1))`.
    ///
    /// The identity orientation is mapped to the index 0.
    /// ```ignore
    /// # use cubers::groups::Orientation;
    /// let id = Orientation::<7, 7>::IDENTITY;
    /// assert_eq!(id.to_index(), 0);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `P^(N-1) - 1` does not fit in a [`usize`].
    ///
    /// This is allowed:
    /// ```ignore
    /// # use cubers::groups::Orientation;
    /// let mut max_arr = [1; 65];
    /// max_arr[64] = 0;
    /// assert_eq!(
    ///     Orientation::<{ (usize::BITS + 1) as usize }, 2>::try_from(max_arr).unwrap().to_index(),
    ///     usize::MAX,
    /// );
    /// ```
    ///
    /// While this will panic:
    /// ```should_panic, ignore
    /// # use cubers::groups::Orientation;
    /// Orientation::<{ (usize::BITS + 2) as usize }, 2>::IDENTITY.to_index();
    /// ```
    #[expect(clippy::wrong_self_convention)]
    #[must_use]
    pub fn to_index(&self) -> usize {
        assert!(
            !Self::INDEX_BOUND_OVERFLOWS,
            "(N, P) combination out of range"
        );

        let mut index = 0;
        for i in (0..(N - 1)).rev() {
            index = index * (P as usize) + (self.inner.value[i] as usize);
        }
        index
    }

    /// Maps this orientation to a unique index in `[0, P^(N-1))`.
    ///
    /// Index 0 is mapped to the identity orientation.
    /// ```ignore
    /// # use cubers::groups::Orientation;
    /// let expected = Orientation::<9, 8>::IDENTITY;
    /// let actual = Orientation::from_index(0);
    /// assert_eq!(actual, expected);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `P^(N-1) - 1` does not fit in a [`usize`].
    ///
    /// This is allowed:
    /// ```ignore
    /// # use cubers::groups::Orientation;
    /// let mut max_arr = [1; 65];
    /// max_arr[64] = 0;
    /// assert_eq!(
    ///     Orientation::<{ (usize::BITS + 1) as usize }, 2>::from_index(usize::MAX),
    ///     Orientation::try_from(max_arr).unwrap(),
    /// );
    /// ```
    ///
    /// While this will panic:
    /// ```should_panic, ignore
    /// # use cubers::groups::Orientation;
    /// Orientation::<{ (usize::BITS + 2) as usize }, 2>::from_index(0);
    /// ```
    #[must_use]
    pub fn from_index(mut index: usize) -> Self {
        assert!(
            !Self::INDEX_BOUND_OVERFLOWS,
            "(N, P) combination out of range"
        );
        assert!(index <= Self::MAX_INDEX, "index out of range");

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

impl<const N: usize, const P: u8> Debug for Orientation<N, P> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if *self == Self::IDENTITY {
            f.write_str("Self::IDENTITY")
        } else {
            f.debug_struct("Orientation")
                .field("inner", &self.inner)
                .finish()
        }
    }
}

impl<const N: usize, const P: u8> Display for Orientation<N, P> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        Display::fmt(&self.inner, f)
    }
}

#[cfg(feature = "rand")]
impl<const N: usize, const P: u8> Distribution<Orientation<N, P>> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Orientation<N, P> {
        let mut array = [0; N];
        let distr = Uniform::new(0, P).expect("never fails");
        let mut sum: u64 = 0;
        for (idx, sample) in distr.sample_iter(rng).take(N - 1).enumerate() {
            array[idx] = sample;
            sum += u64::from(sample);
        }
        let sum_mod = (sum % u64::from(P)) as u8;
        array[N - 1] = if sum_mod == 0 { sum_mod } else { P - sum_mod };
        Orientation::from_array_unchecked(array)
    }
}

impl<const N: usize, const P: u8> TryFrom<[u8; N]> for Orientation<N, P> {
    type Error = NotAnOrientation;

    fn try_from(orientation: [u8; N]) -> Result<Self, Self::Error> {
        Self::try_from_array(orientation)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_mapping_bijective() {
        for idx in 0..=Orientation::<7, 3>::MAX_INDEX {
            let orient = Orientation::<7, 3>::from_index(idx);
            let bijected = orient.to_index();
            assert_eq!(idx, bijected);
        }
    }
}
