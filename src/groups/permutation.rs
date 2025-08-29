//! Contains [`Permutation`].

use {
    crate::{groups::Parity, utils},
    std::{
        array,
        error::Error,
        fmt::{self, Debug, Display, Formatter},
        mem::MaybeUninit,
        ops::{Mul, MulAssign},
        ptr,
    },
};

#[cfg(feature = "rand")]
use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
    seq::SliceRandom,
};

// FIXME: [`Permutation`] used to be public in early development.
//        A bunch of doc-tests are left over from that time.
//        But unfortunately the tests don't run anymore because they need [`Permutation`] to be
//        public.
//        Deleting the tests would be a waste, and using #[doc(hidden)] breaks the private
//        documentation, which is why I opted to just `ignore` the tests.
//
//        Maybe there will be a more elegant solution available in future versions of rust or we
//        just remove all the doc-tests and put them into the lib tests.

/// The symmetric group of degree `N`.
///
/// The result of the multiplication operation is the concatenation of the two permutations.
/// That is, the right-hand side permutation is applied first and the left-hand side
/// afterwards.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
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
    const fn array_is_permutation(perm: &[usize; N]) -> bool {
        let mut contained = [false; N];
        let mut i = 0;
        while i < N {
            if contained[perm[i]] {
                return false;
            }
            contained[perm[i]] = true;
            i += 1;
        }
        true
    }

    /* ======= public functions ======= */

    /// The identity permutation.
    pub const IDENTITY: Self = Self::identity();

    /// Creates a permutation from an array.
    ///
    /// The array should specify at each position what index of the permuted object is placed at that
    /// position.
    ///
    /// # Errors
    ///
    /// The given array must contain every non-negative integer up to `N` exactly once.
    /// Otherwise an error is returned.
    pub const fn try_from_array(perm: [usize; N]) -> Result<Self, NotAPermutation> {
        if Self::array_is_permutation(&perm) {
            Ok(Self { perm })
        } else {
            Err(NotAPermutation {})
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
    pub const fn from_array(perm: [usize; N]) -> Self {
        match Self::try_from_array(perm) {
            Ok(perm) => perm,
            Err(_) => panic!("Not a valid permutation"),
        }
    }

    /// Creates a permutation from an array without validation.
    ///
    /// Use [`Self::from_array`] instead unless absolutely certain that the given array is a valid
    /// permutation.
    /// That is, it contains every non-negative integer up to `N` exactly once.
    #[must_use]
    pub const fn from_array_unchecked(perm: [usize; N]) -> Self {
        debug_assert!(Self::array_is_permutation(&perm), "Not a valid permutation");
        Self { perm }
    }

    /// Get the inverse of this group element.
    ///
    /// # Examples
    ///
    /// The inverse of the identity is the identity:
    /// ```ignore
    /// # use cubers::groups::Permutation;
    /// assert_eq!(Permutation::<7>::IDENTITY.inverse(), Permutation::IDENTITY);
    /// ```
    ///
    /// The inverse of a swap is itself:
    /// ```ignore
    /// # use cubers::groups::Permutation;
    /// let swap = Permutation::try_from([1, 0]).unwrap();
    /// assert_eq!(swap.inverse(), swap);
    /// // And of course, a permutation times its inverse is the identity
    /// assert_eq!(swap * swap.inverse(), Permutation::IDENTITY);
    /// ```
    ///
    /// And here is another example:
    /// ```ignore
    /// # use cubers::groups::Permutation;
    /// let perm = Permutation::try_from([5, 2, 1, 0, 4, 3]).unwrap();
    /// let inverse = Permutation::try_from([3, 2, 1, 5, 4, 0]).unwrap();
    /// assert_eq!(perm.inverse(), inverse);
    /// assert_eq!(perm * inverse, Permutation::IDENTITY);
    /// assert_eq!(inverse * perm, Permutation::IDENTITY);
    /// ```
    #[must_use]
    pub const fn inverse(&self) -> Self {
        let mut inverse = [0; N];
        let mut i = 0;
        while i < N {
            inverse[self.perm[i]] = i;
            i += 1;
        }
        Self { perm: inverse }
    }

    /// Returns the array representation of the permutation.
    #[must_use]
    pub const fn as_array(&self) -> &[usize; N] {
        &self.perm
    }

    /// Apply the permutation to an array.
    ///
    /// All elements of the array are cloned once in the process.
    pub fn permute_array<T: Clone>(&self, array: &[T; N]) -> [T; N] {
        array::from_fn(|idx| array[self.perm[idx]].clone())
    }

    /// `const` implementation of [`Self::permute_array`].
    pub(crate) const fn const_permute_array<T: Copy>(&self, array: &[T; N]) -> [T; N] {
        assert!(
            Self::array_is_permutation(&self.perm),
            "Not a valid permutation"
        );

        let mut result: [MaybeUninit<T>; N] = [const { MaybeUninit::uninit() }; N];
        let mut i = 0;
        while i < N {
            result[i].write(array[self.perm[i]]);
            i += 1;
        }
        // SAFETY: All elements of `result` have been initialized exactly once in the loop above.
        // - `self.perm` is a valid permutation of `0..N` (checked by `array_is_permutation`),
        //   so every index in `0..N` is written to and no index is skipped or written twice.
        // - After initialization, `result` contains valid `T` values in every slot, so it is
        //   sound to transmute from `[MaybeUninit<T>; N]` to `[T; N]` without reading uninitialized memory.
        // FIXME: This can use `array_assume_init` once stabilized.
        unsafe { ptr::read((&raw const result).cast::<[T; N]>()) }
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

    /// Maps this permutation to a unique index in `[0, N!)`.
    ///
    /// The identity permutation is mapped to the index 0.
    /// ```ignore
    /// # use cubers::groups::Permutation;
    /// let id = Permutation::<{ cubers::utils::FACTORIAL_MAX_N }>::IDENTITY;
    /// assert_eq!(id.to_index(), 0);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `N!` does not fit in a [`usize`].
    /// [`utils::FACTORIAL_MAX_N`] can be used to determine if it does.
    ///
    /// ```should_panic, ignore
    /// # use cubers::groups::Permutation;
    /// Permutation::<{ cubers::utils::FACTORIAL_MAX_N + 1 }>::IDENTITY.to_index();
    /// ```
    #[expect(clippy::wrong_self_convention)]
    #[must_use]
    pub const fn to_index(&self) -> usize {
        assert!(N <= utils::FACTORIAL_MAX_N, "N out of range");

        let mut perm = self.perm;
        let mut k = N - 1;
        let mut idx = 0;
        while k > 0 {
            let mut i = 0;
            loop {
                if perm[i] == k {
                    break;
                }
                i += 1;
            }
            perm.swap(i, k);
            idx = (idx + (k - i)) * k;
            k -= 1;
        }
        idx
    }

    /// Maps this permutation to a unique index in `[0, N!)`.
    ///
    /// Index 0 is mapped to the identity permutation.
    /// ```ignore
    /// # use cubers::groups::Permutation;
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
    /// ```should_panic, ignore
    /// # use cubers::groups::Permutation;
    /// Permutation::<{ cubers::utils::FACTORIAL_MAX_N + 1 }>::from_index(0);
    /// ```
    #[must_use]
    pub const fn from_index(mut index: usize) -> Self {
        assert!(N <= utils::FACTORIAL_MAX_N, "N out of range");
        assert!(index < utils::factorial(N), "index out of range");

        let mut perm = Self::IDENTITY.perm;
        let mut i = 1;
        while i < N {
            let pos = index % (i + 1);
            perm.swap(i - pos, i);
            index /= i + 1;
            i += 1;
        }
        Self { perm }
    }

    /// Calculate the parity of the permutation.
    ///
    /// Refer to the Wikipedia article for a mathematical definition:
    /// <https://en.wikipedia.org/wiki/Parity_of_a_permutation>
    ///
    /// # Examples
    ///
    /// ```ignore
    /// # use cubers::groups::{Parity, Permutation};
    /// // The identity permutation is even
    /// assert_eq!(Permutation::<5>::IDENTITY.parity(), Parity::Even);
    /// // A single swap is odd
    /// assert_eq!(Permutation::from_array([0, 1, 3, 2, 4, 5]).parity(), Parity::Odd);
    /// // A 3-cycle is even
    /// assert_eq!(Permutation::from_array([1, 2, 0]).parity(), Parity::Even);
    /// ```
    #[must_use]
    pub fn parity(&self) -> Parity {
        let mut perm = self.perm;
        let mut idx = 0;
        for i in 0..(N - 1) {
            let mut k = i;
            while perm[k] != i {
                k += 1;
            }
            if k != i {
                perm.swap(i, k);
                idx += 1;
            }
        }
        if idx % 2 == 0 {
            Parity::Even
        } else {
            Parity::Odd
        }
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

impl<const N: usize> Debug for Permutation<N> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if *self == Self::IDENTITY {
            f.write_str("Permutation::IDENTITY")
        } else {
            f.debug_struct("Permutation")
                .field("perm", &self.perm)
                .finish()
        }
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
        Permutation { perm: array }
    }
}

impl<const N: usize> TryFrom<[usize; N]> for Permutation<N> {
    type Error = NotAPermutation;

    fn try_from(perm: [usize; N]) -> Result<Self, Self::Error> {
        Self::try_from_array(perm)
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
    use {super::*, crate::utils};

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

    /// This used to be the struct-level doc-test when [`Permutation`] was public.
    ///
    /// If we ever decide to make [`Permutation`] public again, we could make this a doc-test
    /// again.
    #[test]
    fn old_doc_test_struct_permutation() {
        let perm1 = Permutation::try_from([2, 1, 0, 4, 3]).unwrap();
        assert_eq!(
            perm1.to_string(),
            "[2 -> 0, 1 -> 1, 0 -> 2, 4 -> 3, 3 -> 4]"
        );
        let perm2 = Permutation::try_from([4, 0, 3, 2, 1]).unwrap();
        assert_eq!(
            perm2.to_string(),
            "[4 -> 0, 0 -> 1, 3 -> 2, 2 -> 3, 1 -> 4]"
        );
        let perm3 = Permutation::try_from([2, 3, 4, 0, 1]).unwrap();
        assert_eq!(
            perm3.to_string(),
            "[2 -> 0, 3 -> 1, 4 -> 2, 0 -> 3, 1 -> 4]"
        );

        let perm1mul2 = Permutation::try_from([3, 0, 4, 1, 2]).unwrap();
        assert_eq!(perm1 * perm2, perm1mul2);
        assert_eq!(
            perm1mul2.to_string(),
            "[3 -> 0, 0 -> 1, 4 -> 2, 1 -> 3, 2 -> 4]"
        );

        // Multiplication is associative
        assert_eq!((perm1 * perm2) * perm3, perm1 * (perm2 * perm3));

        // Multiplication with the identity leaves the permutation unchanged.
        assert_eq!(perm1 * Permutation::IDENTITY, perm1);
        assert_eq!(Permutation::IDENTITY * perm1, perm1);

        // Multiplication with the inverse produces the identity.
        assert_eq!(perm2 * perm2.inverse(), Permutation::IDENTITY);
        assert_eq!(perm2.inverse() * perm2, Permutation::IDENTITY);
    }

    #[test]
    fn index_mapping_bijective() {
        for idx in 0..utils::factorial(N) {
            let perm = Permutation::<N>::from_index(idx);
            let bijected = perm.to_index();
            assert_eq!(idx, bijected);
        }
    }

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
            let permute_array_mul = Permutation::from_array(p1.permute_array(p2.as_array()));
            assert_eq!(&p1 * &p2, permute_array_mul);
        }
    }

    #[test]
    fn identity_is_even_parity() {
        assert_eq!(Permutation::<1>::IDENTITY.parity(), Parity::Even);
        assert_eq!(Permutation::<2>::IDENTITY.parity(), Parity::Even);
        assert_eq!(Permutation::<3>::IDENTITY.parity(), Parity::Even);
        assert_eq!(Permutation::<4>::IDENTITY.parity(), Parity::Even);
        assert_eq!(Permutation::<5>::IDENTITY.parity(), Parity::Even);
        assert_eq!(Permutation::<6>::IDENTITY.parity(), Parity::Even);
        assert_eq!(Permutation::<7>::IDENTITY.parity(), Parity::Even);
        assert_eq!(Permutation::<8>::IDENTITY.parity(), Parity::Even);
        assert_eq!(Permutation::<9>::IDENTITY.parity(), Parity::Even);
    }

    #[test]
    fn single_swap_is_odd_parity() {
        assert_eq!(Permutation::from_array([1, 0]).parity(), Parity::Odd);
        assert_eq!(Permutation::from_array([1, 0, 2]).parity(), Parity::Odd);
        assert_eq!(Permutation::from_array([1, 0, 2, 3]).parity(), Parity::Odd);
        assert_eq!(
            Permutation::from_array([1, 0, 2, 3, 4]).parity(),
            Parity::Odd
        );

        assert_eq!(Permutation::from_array([0, 2, 1]).parity(), Parity::Odd);
        assert_eq!(Permutation::from_array([0, 2, 1, 3]).parity(), Parity::Odd);
        assert_eq!(
            Permutation::from_array([0, 2, 1, 3, 4]).parity(),
            Parity::Odd
        );

        assert_eq!(Permutation::from_array([2, 1, 0]).parity(), Parity::Odd);
        assert_eq!(Permutation::from_array([2, 1, 0, 3]).parity(), Parity::Odd);
        assert_eq!(
            Permutation::from_array([2, 1, 0, 3, 4]).parity(),
            Parity::Odd
        );

        assert_eq!(Permutation::from_array([0, 1, 3, 2]).parity(), Parity::Odd);
        assert_eq!(
            Permutation::from_array([0, 1, 3, 2, 4]).parity(),
            Parity::Odd
        );

        assert_eq!(Permutation::from_array([3, 1, 2, 0]).parity(), Parity::Odd);
        assert_eq!(
            Permutation::from_array([4, 1, 2, 3, 0]).parity(),
            Parity::Odd
        );
    }

    #[test]
    fn double_swap_is_even_parity() {
        assert_eq!(Permutation::from_array([1, 2, 0]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([2, 0, 1]).parity(), Parity::Even);

        assert_eq!(Permutation::from_array([0, 2, 3, 1]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([0, 3, 1, 2]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([2, 1, 3, 0]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([3, 1, 0, 2]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([1, 3, 2, 0]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([3, 0, 2, 1]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([1, 2, 0, 3]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([2, 0, 1, 3]).parity(), Parity::Even);

        assert_eq!(Permutation::from_array([1, 0, 3, 2]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([2, 3, 0, 1]).parity(), Parity::Even);
        assert_eq!(Permutation::from_array([3, 2, 1, 0]).parity(), Parity::Even);
    }

    #[test]
    fn parity_is_additive() {
        const N: usize = 4;

        for i in 0..utils::factorial(N) {
            let i_perm = Permutation::<N>::from_index(i);
            let i_parity = i_perm.parity();
            for k in 0..utils::factorial(N) {
                let k_perm = Permutation::<N>::from_index(k);
                let k_parity = k_perm.parity();

                let res_parity = if i_parity == k_parity {
                    Parity::Even
                } else {
                    Parity::Odd
                };

                assert_eq!((i_perm * k_perm).parity(), res_parity);
                assert_eq!((k_perm * i_perm).parity(), res_parity);
            }
        }
    }
}
