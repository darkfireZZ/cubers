//! Contains [`Permutation`].

use {
    crate::{IndexableState, utils},
    std::{
        array,
        error::Error,
        fmt::{self, Display, Formatter},
        ops::{Mul, MulAssign},
    },
};

#[cfg(feature = "rand")]
use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
    seq::SliceRandom,
};

/// The symmetric group of degree `N`.
///
/// The result of the multiplication operation is the concatenation of the two permutations.
/// That is, the right-hand side permutation is applied first and the left-hand side
/// afterwards.
///
/// # Examples
///
/// ```
/// # use cubers::groups::Permutation;
/// let perm1 = Permutation::try_from([2, 1, 0, 4, 3]).unwrap();
/// assert_eq!(perm1.to_string(), "[2 -> 0, 1 -> 1, 0 -> 2, 4 -> 3, 3 -> 4]");
/// let perm2 = Permutation::try_from([4, 0, 3, 2, 1]).unwrap();
/// assert_eq!(perm2.to_string(), "[4 -> 0, 0 -> 1, 3 -> 2, 2 -> 3, 1 -> 4]");
/// let perm3 = Permutation::try_from([2, 3, 4, 0, 1]).unwrap();
/// assert_eq!(perm3.to_string(), "[2 -> 0, 3 -> 1, 4 -> 2, 0 -> 3, 1 -> 4]");
///
/// let perm1mul2 = Permutation::try_from([3, 0, 4, 1, 2]).unwrap();
/// assert_eq!(perm1 * perm2, perm1mul2);
/// assert_eq!(perm1mul2.to_string(), "[3 -> 0, 0 -> 1, 4 -> 2, 1 -> 3, 2 -> 4]");
///
/// // Multiplication is associative
/// assert_eq!((perm1 * perm2) * perm3, perm1 * (perm2 * perm3));
///
/// // Multiplication with the identity leaves the permutation unchanged.
/// assert_eq!(perm1 * Permutation::IDENTITY, perm1);
/// assert_eq!(Permutation::IDENTITY * perm1, perm1);
///
/// // Multiplication with the inverse produces the identity.
/// assert_eq!(perm2 * perm2.inverse(), Permutation::IDENTITY);
/// assert_eq!(perm2.inverse() * perm2, Permutation::IDENTITY);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Permutation<const N: usize> {
    pub(crate) perm: [usize; N],
}

impl<const N: usize> Permutation<N> {
    /* ======= private helpers ======= */

    /// Returns the identity permutation. Use [`Self::IDENTITY`] instead.
    const fn identity() -> Self {
        let mut perm = [0; N];
        let mut idx = 1;
        while idx < N {
            perm[idx] = idx;
            idx += 1;
        }
        Self { perm }
    }

    /// Returns true if the given array contains every integer up to `N` exactly once.
    fn array_is_permutation(perm: &[usize; N]) -> bool {
        let mut contained = [false; N];
        for num in perm {
            if contained[*num] {
                return false;
            } else {
                contained[*num] = true;
            }
        }
        true
    }

    /* ======= public functions ======= */

    /// The identity permutation.
    pub const IDENTITY: Self = Self::identity();

    /// Creates a permutation from an array without validation.
    ///
    /// Use [`Self::try_from`] instead unless absolutely certain that the given array is a valid
    /// permutation.
    /// That is, it contains every non-negative integer up to `N` exactly once.
    pub const fn from_array_unchecked(perm: [usize; N]) -> Self {
        Self { perm }
    }

    /// Get the inverse of this group element.
    ///
    /// # Examples
    ///
    /// The inverse of the identity is the identity:
    /// ```
    /// # use cubers::{IndexableState, groups::Permutation};
    /// assert_eq!(Permutation::<7>::IDENTITY.inverse(), Permutation::IDENTITY);
    /// ```
    ///
    /// The inverse of a swap is itself:
    /// ```
    /// # use cubers::{IndexableState, groups::Permutation};
    /// let swap = Permutation::try_from([1, 0]).unwrap();
    /// assert_eq!(swap.inverse(), swap);
    /// // And of course, a permutation times its inverse is the identity
    /// assert_eq!(swap * swap.inverse(), Permutation::IDENTITY);
    /// ```
    ///
    /// And here is another example:
    /// ```
    /// # use cubers::{IndexableState, groups::Permutation};
    /// let perm = Permutation::try_from([5, 2, 1, 0, 4, 3]).unwrap();
    /// let inverse = Permutation::try_from([3, 2, 1, 5, 4, 0]).unwrap();
    /// assert_eq!(perm.inverse(), inverse);
    /// assert_eq!(perm * inverse, Permutation::IDENTITY);
    /// assert_eq!(inverse * perm, Permutation::IDENTITY);
    /// ```
    pub fn inverse(&self) -> Self {
        let mut inverse = [0; N];
        for (idx, num) in self.perm.iter().enumerate() {
            inverse[*num] = idx;
        }
        Self { perm: inverse }
    }

    /// Returns the array representation of the permutation.
    pub const fn as_array(&self) -> &[usize; N] {
        &self.perm
    }

    /// Apply the permutation to an array.
    ///
    /// All elements of the array are cloned once in the process.
    pub fn permute_array<T: Clone>(&self, array: &[T; N]) -> [T; N] {
        array::from_fn(|idx| array[self.perm[idx]].clone())
    }

    /// `const` [`Mul`] implementation.
    pub(crate) const fn const_mul(&self, rhs: &Self) -> Self {
        let mut result = [0; N];
        let mut idx = 0;
        while idx < N {
            result[idx] = rhs.perm[self.perm[idx]];
            idx += 1;
        }
        Self { perm: result }
    }
}

impl<const N: usize> IndexableState for Permutation<N> {
    const MAX_INDEX: usize = utils::factorial(N) - 1;

    /// Maps this permutation to a unique index in `[0, N!)`.
    ///
    /// The identity permutation is mapped to the index 0.
    /// ```
    /// # use cubers::{IndexableState, groups::Permutation};
    /// let id = Permutation::<{ cubers::utils::FACTORIAL_MAX_N }>::IDENTITY;
    /// assert_eq!(id.to_index(), 0);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `N!` does not fit in a [`usize`].
    /// [`utils::FACTORIAL_MAX_N`] can be used to determine if it does.
    ///
    /// ```should_panic
    /// # use cubers::{IndexableState, groups::Permutation};
    /// Permutation::<{ cubers::utils::FACTORIAL_MAX_N + 1 }>::IDENTITY.to_index();
    /// ```
    fn to_index(&self) -> usize {
        if N > utils::FACTORIAL_MAX_N {
            panic!("N out of range");
        }

        let mut perm = self.perm;
        let mut encoded = 0;
        for i in 0..(N - 1) {
            let idx = perm[i..]
                .iter()
                .position(|&item| item == i)
                .expect("invariant violated");
            perm[i..].rotate_left(idx);
            debug_assert_eq!(perm[i], i);
            encoded += idx * utils::factorial(N - 1 - i);
        }
        debug_assert!(encoded < utils::factorial(N));
        encoded
    }

    /// Maps this permutation to a unique index in `[0, N!)`.
    ///
    /// Index 0 is mapped to the identity permutation.
    /// ```
    /// # use cubers::{IndexableState, groups::Permutation};
    /// let expected = Permutation::<{ cubers::utils::FACTORIAL_MAX_N }>::IDENTITY;
    /// let actual = Permutation::from_index(0);
    /// assert_eq!(actual, expected);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `N!` does not fit in a [`usize`].
    /// [`utils::FACTORIAL_MAX_N`] can be used to determine if it does.
    ///
    /// ```should_panic
    /// # use cubers::{IndexableState, groups::Permutation};
    /// Permutation::<{ cubers::utils::FACTORIAL_MAX_N + 1 }>::from_index(0);
    /// ```
    fn from_index(mut index: usize) -> Self {
        if N > utils::FACTORIAL_MAX_N {
            panic!("N out of range");
        }
        if index >= utils::factorial(N) {
            panic!("index out of range");
        }

        let mut perm = Self::IDENTITY.perm;
        for i in 1..N {
            let rem = index % utils::factorial(i + 1);
            index -= rem;
            let rot_right = rem / utils::factorial(i);
            perm[N - 1 - i..].rotate_right(rot_right);
        }
        Self { perm }
    }
}

impl<const N: usize> Mul for Permutation<N> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        &self * &rhs
    }
}

impl<const N: usize> Mul for &Permutation<N> {
    type Output = Permutation<N>;
    fn mul(self, rhs: Self) -> Permutation<N> {
        Permutation {
            perm: self.permute_array(&rhs.perm),
        }
    }
}

impl<const N: usize> MulAssign<&Self> for Permutation<N> {
    fn mul_assign(&mut self, rhs: &Self) {
        *self = &*self * rhs;
    }
}

impl<const N: usize> MulAssign for Permutation<N> {
    fn mul_assign(&mut self, rhs: Self) {
        *self *= &rhs;
    }
}

impl<const N: usize> Default for Permutation<N> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<const N: usize> Display for Permutation<N> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str("[")?;
        for (i, elem) in self.perm.iter().enumerate() {
            if i != 0 {
                f.write_str(", ")?;
            }
            write!(f, "{elem} -> {i}")?;
        }
        f.write_str("]")
    }
}

#[cfg(feature = "rand")]
impl<const N: usize> Distribution<Permutation<N>> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Permutation<N> {
        let mut array = Permutation::<N>::IDENTITY.perm;
        array.shuffle(rng);
        Permutation::from_array_unchecked(array)
    }
}

impl<const N: usize> TryFrom<[usize; N]> for Permutation<N> {
    type Error = NotAPermutation;

    /// Creates a permutation from an array.
    ///
    /// The array should specify at each position what index of the permuted object is placed at that
    /// position.
    ///
    /// # Errors
    ///
    /// The given array must contain every non-negative integer up to `N` exactly once.
    /// Otherwise an error is returned.
    fn try_from(perm: [usize; N]) -> Result<Self, Self::Error> {
        if Self::array_is_permutation(&perm) {
            Ok(Self { perm })
        } else {
            Err(NotAPermutation {})
        }
    }
}

/// Indicates that some object is not a valid permutation.
#[derive(Clone, Debug)]
pub struct NotAPermutation {}

impl Display for NotAPermutation {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str("Not a valid permutation")
    }
}

impl Error for NotAPermutation {}

#[cfg(test)]
mod tests {
    use {
        super::*,
        crate::{indexable_state::indexable_state_tests, utils},
    };

    #[cfg(feature = "rand")]
    use {
        rand::{Rng, SeedableRng},
        rand_chacha::ChaCha8Rng,
    };

    const MAX_N: usize = 8;
    const N: usize = if utils::FACTORIAL_MAX_N > MAX_N {
        MAX_N
    } else {
        utils::FACTORIAL_MAX_N
    };

    indexable_state_tests! { crate::groups::Permutation<{ N }> }

    #[cfg(feature = "rand")]
    #[test]
    fn const_mul_consistent() {
        const REPS: usize = 1000;
        let mut rng = ChaCha8Rng::seed_from_u64(2025_07_06_20_44);
        for _ in 0..REPS {
            let p1: Permutation<11> = rng.random();
            let p2: Permutation<11> = rng.random();
            assert_eq!(&p1 * &p2, p1.const_mul(&p2));
        }
    }

    #[cfg(feature = "rand")]
    #[test]
    fn mul_permute_array_consistent() {
        const REPS: usize = 1000;
        let mut rng = ChaCha8Rng::seed_from_u64(2025_07_06_20_49);
        for _ in 0..REPS {
            let p1: Permutation<13> = rng.random();
            let p2: Permutation<13> = rng.random();
            let permute_array_mul =
                Permutation::from_array_unchecked(p1.permute_array(p2.as_array()));
            assert_eq!(&p1 * &p2, permute_array_mul);
        }
    }
}
