//! Contains [`CyclicGroupProduct`].
use {
    crate::groups::Permutation,
    std::{
        default::Default,
        fmt::{self, Display, Formatter},
        ops::{Add, AddAssign, Mul},
    },
};

// FIXME: [`CyclicGroupProduct`] used to be public in early development.
//        A bunch of doc-tests are left over from that time.
//        But unfortunately the tests don't run anymore because they need [`CyclicGroupProduct`]
//        to be public.
//        Deleting the tests would be a waste, and using #[doc(hidden)] breaks the private
//        documentation, which is why I opted to just `ignore` the tests.
//
//        Maybe there will be a more elegant solution available in future versions of rust or we
//        just remove all the doc-tests and put them into the lib tests.

/// Represents the direct product of `N` cyclic groups of order `P`.
///
/// This type represents an abelian group of order `P^N`.
/// It does not require `P` to be prime.
///
/// `P` must be non-zero. Otherwise this struct may not behave as expected.
/// As of now, there are no run- or compile-time checks to enforce this constraint.
///
/// # Examples
///
/// ```ignore
/// # use cubers::groups::CyclicGroupProduct;
/// let elem1 = CyclicGroupProduct::<3, 7>::from([0, 1, 2]);
/// let elem2 = CyclicGroupProduct::from([6, 6, 6]);
/// let elem3 = CyclicGroupProduct::from([4, 1, 3]);
///
/// let elem1plus2 = CyclicGroupProduct::from([6, 0, 1]);
/// assert_eq!(elem1 + elem2, elem1plus2);
/// let elem2plus3 = CyclicGroupProduct::from([3, 0, 2]);
/// assert_eq!(elem2 + elem3, elem2plus3);
///
/// // Addition is associative
/// assert_eq!((elem1 + elem2) + elem3, elem1 + (elem2 + elem3));
///
/// // Addition with the identity leaves the group element unchanged.
/// assert_eq!(elem1 + CyclicGroupProduct::IDENTITY, elem1);
/// assert_eq!(CyclicGroupProduct::IDENTITY + elem1, elem1);
///
/// // Addition with the inverse produces the identity.
/// assert_eq!(elem3 + elem3.inverse(), CyclicGroupProduct::IDENTITY);
/// assert_eq!(elem3.inverse() + elem3, CyclicGroupProduct::IDENTITY);
/// ```
// FIXME: Enforce P > 0
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct CyclicGroupProduct<const N: usize, const P: u8> {
    // INVARIANT: all elements of this array are always < P
    pub(crate) value: [u8; N],
}

impl<const N: usize, const P: u8> CyclicGroupProduct<N, P> {
    /// The identity element of the group.
    pub const IDENTITY: Self = Self { value: [0; N] };

    /// Invert this group element in place.
    ///
    /// See [`Self::inverse`] for more information.
    pub const fn invert(&mut self) {
        let mut i = 0;
        while i < N {
            if self.value[i] != 0 {
                self.value[i] = P - self.value[i];
            }
            i += 1;
        }
    }

    /// `const` in-place addition.
    pub(crate) const fn const_add(&mut self, rhs: &Self) {
        let mut i = 0;
        while i < N {
            self.value[i] = (self.value[i] + rhs.value[i]) % P;
            i += 1;
        }
    }

    /// `const` [`Mul`] implementation.
    pub(crate) const fn const_mul(lhs: &Permutation<N>, rhs: &Self) -> Self {
        Self {
            value: lhs.const_permute_array(&rhs.value),
        }
    }

    /// Get the inverse of this group element.
    ///
    /// # Examples
    ///
    /// The inverse of the identity is the identity:
    /// ```ignore
    /// # use cubers::groups::CyclicGroupProduct;
    /// assert_eq!(CyclicGroupProduct::<7, 5>::IDENTITY.inverse(), CyclicGroupProduct::IDENTITY);
    /// ```
    ///
    /// And here is another example:
    /// ```ignore
    /// # use cubers::groups::CyclicGroupProduct;
    /// let a = CyclicGroupProduct::<8, 4>::from([0, 1, 2, 3, 2, 0, 3, 0]);
    /// let a_inverse = CyclicGroupProduct::from([0, 3, 2, 1, 2, 0, 1, 0]);
    /// assert_eq!(a.inverse(), a_inverse);
    /// assert_eq!(a + a_inverse, CyclicGroupProduct::IDENTITY);
    /// assert_eq!(a_inverse + a, CyclicGroupProduct::IDENTITY);
    /// ```
    #[must_use]
    pub const fn inverse(&self) -> Self {
        let mut inverse = *self;
        inverse.invert();
        inverse
    }

    /// Returns the array representation of the group element.
    #[must_use]
    pub const fn as_array(&self) -> &[u8; N] {
        &self.value
    }
}

/* ============== operator overloads (group operations) ============== */

impl<const N: usize, const P: u8> Add for CyclicGroupProduct<N, P> {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self {
        self += rhs;
        self
    }
}

impl<const N: usize, const P: u8> Add for &CyclicGroupProduct<N, P> {
    type Output = CyclicGroupProduct<N, P>;

    fn add(self, rhs: Self) -> CyclicGroupProduct<N, P> {
        let mut clone = *self;
        clone += rhs;
        clone
    }
}

impl<const N: usize, const P: u8> AddAssign for CyclicGroupProduct<N, P> {
    fn add_assign(&mut self, rhs: Self) {
        *self += &rhs;
    }
}

impl<const N: usize, const P: u8> AddAssign<&Self> for CyclicGroupProduct<N, P> {
    fn add_assign(&mut self, rhs: &Self) {
        self.const_add(rhs)
    }
}

impl<const N: usize, const P: u8> Mul<&CyclicGroupProduct<N, P>> for &Permutation<N> {
    type Output = CyclicGroupProduct<N, P>;
    fn mul(self, rhs: &CyclicGroupProduct<N, P>) -> Self::Output {
        CyclicGroupProduct {
            value: self.permute_array(&rhs.value),
        }
    }
}

/* ============== other trait implementations ============== */

impl<const N: usize, const P: u8> Default for CyclicGroupProduct<N, P> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<const N: usize, const P: u8> Display for CyclicGroupProduct<N, P> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str("[")?;
        for (i, elem) in self.value.iter().enumerate() {
            if i != 0 {
                f.write_str(", ")?;
            }
            elem.fmt(f)?;
        }
        f.write_str("]")
    }
}

impl<const N: usize, const P: u8> From<[u8; N]> for CyclicGroupProduct<N, P> {
    /// Creates a [`CyclicGroupProduct`] from an array (interpreted as vector of integers).
    fn from(mut vec: [u8; N]) -> Self {
        for elem in &mut vec {
            *elem %= P;
        }
        Self { value: vec }
    }
}
