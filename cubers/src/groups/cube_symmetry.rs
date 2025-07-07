use {
    crate::groups::Permutation,
    std::ops::{Mul, MulAssign},
};

// TODO: Simplify inverse to a bitflip operation
// TODO: Document internal implementation

#[cfg(feature = "rand")]
use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
};

/// The group of rotational symmetries of a cube (including reflections).
///
/// A [`CubeSymmetry`] represents a linear transformation that maps a cube onto itself.
/// This group is typically called the _octahedral group_ or _cube group_.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct CubeSymmetry {
    index: u8,
}

impl CubeSymmetry {
    /// The identity element of the [`CubeSymmetry`] group.
    ///
    /// Any element of the [`CubeSymmetry`] group multiplied with the identity element will result
    /// in the element again.
    /// ```
    /// # use cubers::groups::CubeSymmetry;
    /// // Iterate through all elements of the group
    /// for sym_idx in 0..(CubeSymmetry::ORDER as u8) {
    ///     let sym = CubeSymmetry::from_index(sym_idx);
    ///     assert_eq!(sym * CubeSymmetry::IDENTITY, sym);
    ///     assert_eq!(CubeSymmetry::IDENTITY * sym, sym);
    /// }
    /// ```
    pub const IDENTITY: Self = Self { index: 0 };

    /// The order of the group.
    ///
    /// The order of a group is the number of elements in that group.
    pub const ORDER: usize = 48;
    /// The order of the orientation-preserving subgroup.
    pub const ORDER_ORIENTATION_PRESERVING: usize = 24;

    const MULTIPLICATION_TABLE: [u8; Self::ORDER_ORIENTATION_PRESERVING
        * Self::ORDER_ORIENTATION_PRESERVING] = {
        let mut table =
            [0; Self::ORDER_ORIENTATION_PRESERVING * Self::ORDER_ORIENTATION_PRESERVING];
        let mut lhs = 0;
        while lhs < Self::ORDER_ORIENTATION_PRESERVING {
            let mut rhs = 0;
            while rhs < Self::ORDER_ORIENTATION_PRESERVING {
                table[lhs * Self::ORDER_ORIENTATION_PRESERVING + rhs] = permutation_to_index(
                    index_to_permutation(lhs as u8).const_mul(&index_to_permutation(rhs as u8)),
                );
                rhs += 1;
            }
            lhs += 1;
        }
        table
    };

    const INVERSE_TABLE: [u8; Self::ORDER_ORIENTATION_PRESERVING] = {
        let mut table = [u8::MAX; Self::ORDER_ORIENTATION_PRESERVING];
        let mut index = 0;
        while index < Self::ORDER_ORIENTATION_PRESERVING {
            if table[index] != u8::MAX {
                index += 1;
                continue;
            }
            let mut inv_index = 0;
            while inv_index < Self::ORDER_ORIENTATION_PRESERVING {
                if Self::MULTIPLICATION_TABLE
                    [index * Self::ORDER_ORIENTATION_PRESERVING + inv_index]
                    == 0
                {
                    table[index] = inv_index as u8;
                    table[inv_index] = index as u8;
                }
                inv_index += 1;
            }
            index += 1;
        }
        table
    };

    /// Maps a unique index between 0 and [`Self::ORDER`] (exclusive) to each group element.
    ///
    /// See [`Self::to_index`] for conversion in the other direction.
    ///
    /// The identity element has index 0.
    /// ```
    /// # use cubers::groups::CubeSymmetry;
    /// assert_eq!(CubeSymmetry::from_index(0), CubeSymmetry::IDENTITY);
    /// ```
    pub const fn from_index(index: u8) -> Self {
        if index > Self::ORDER as u8 {
            panic!("index out of range");
        }
        Self { index }
    }

    /// Returns true if this symmetry is orientation-preserving.
    ///
    /// A rotation is orientation-preserving if the determinant of the corresponding rotation
    /// matrix of this symmetry is +1.
    pub const fn is_orientation_preserving(self) -> bool {
        (self.index & 1) == 0
    }

    /// `const` [`Mul`] implementation.
    pub const fn const_mul(self, rhs: Self) -> Self {
        let lhs_perm = (self.index >> 1) as usize;
        let rhs_perm = (rhs.index >> 1) as usize;
        let new_perm =
            Self::MULTIPLICATION_TABLE[lhs_perm * Self::ORDER_ORIENTATION_PRESERVING + rhs_perm];
        Self {
            index: (new_perm << 1) + ((self.index & 1) ^ (rhs.index & 1)),
        }
    }

    /// Returns the inverse of this group element.
    ///
    /// ```
    /// # use cubers::groups::CubeSymmetry;
    /// // Iterate through all elements of the group
    /// for sym_idx in 0..(CubeSymmetry::ORDER as u8) {
    ///     let sym = CubeSymmetry::from_index(sym_idx);
    ///     assert_eq!(sym * sym.inverse(), CubeSymmetry::IDENTITY);
    ///     assert_eq!(sym.inverse() * sym, CubeSymmetry::IDENTITY);
    /// }
    /// ```
    pub const fn inverse(self) -> Self {
        Self {
            index: (Self::INVERSE_TABLE[(self.index >> 1) as usize] << 1) + (self.index & 1),
        }
    }

    /// Returns the order of this group element.
    ///
    /// That is, if this function returns `n` then this group element multiplied by itself `n`
    /// times will result in the identity element.
    /// Furthermore, the returned `n` is the smallest positive integer with that property.
    ///
    /// ```
    /// # use cubers::groups::CubeSymmetry;
    /// for sym_idx in 0..(CubeSymmetry::ORDER as u8) {
    ///     let sym = CubeSymmetry::from_index(sym_idx);
    ///     let order = sym.order();
    ///     let mut pow = CubeSymmetry::IDENTITY;
    ///     for _ in 0..(order - 1) {
    ///         pow *= sym;
    ///         assert_ne!(pow, CubeSymmetry::IDENTITY);
    ///     }
    ///     pow *= sym;
    ///     assert_eq!(pow, CubeSymmetry::IDENTITY);
    /// }
    /// ```
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::groups::CubeSymmetry;
    /// // The identity has order 1:
    /// assert_eq!(CubeSymmetry::IDENTITY.order(), 1);
    /// // 90 degree rotations have order 4:
    /// assert_eq!(CubeSymmetry::Y3.order(), 4);
    /// assert_eq!(CubeSymmetry::X1.order(), 4);
    /// // A point reflection through the origin has order 2:
    /// assert_eq!(CubeSymmetry::POINT_REFLECTION.order(), 2);
    /// ```
    pub const fn order(self) -> usize {
        let mut i = 1;
        let mut pow = self;
        while pow.index != CubeSymmetry::IDENTITY.index {
            pow = pow.const_mul(self);
            i += 1;
        }
        i
    }

    /// Maps this group element to a unique index between 0 and [`Self::ORDER`] (exclusive).
    ///
    /// See [`Self::from_index`] for conversion in the other direction.
    ///
    /// The identity element has index 0.
    /// ```
    /// # use cubers::groups::CubeSymmetry;
    /// assert_eq!(CubeSymmetry::IDENTITY.to_index(), 0);
    /// ```
    pub const fn to_index(self) -> u8 {
        self.index
    }
}

/// Named constants.
impl CubeSymmetry {
    /// A 90 degrees clockwise rotation around the x-Axis.
    pub const X1: Self = Self {
        index: permutation_to_index(Permutation::from_array_unchecked([2, 3, 1, 0])) << 1,
    };
    /// A 180 degrees rotation around the x-Axis.
    pub const X2: Self = Self::X1.const_mul(Self::X1);
    /// A 90 degrees counter-clockwise rotation around the x-Axis.
    pub const X3: Self = Self::X1.inverse();
    /// A 90 degrees clockwise rotation around the y-Axis.
    pub const Y1: Self = Self {
        index: permutation_to_index(Permutation::from_array_unchecked([3, 0, 1, 2])) << 1,
    };
    /// A 180 degrees rotation around the y-Axis.
    pub const Y2: Self = Self::Y1.const_mul(Self::Y1);
    /// A 90 degrees counter-clockwise rotation around the y-Axis.
    pub const Y3: Self = Self::Y1.inverse();
    /// A 90 degrees clockwise rotation around the z-Axis.
    pub const Z1: Self = Self {
        index: permutation_to_index(Permutation::from_array_unchecked([1, 3, 0, 2])) << 1,
    };
    /// A 180 degrees rotation around the z-Axis.
    pub const Z2: Self = Self::Z1.const_mul(Self::Z1);
    /// A 90 degrees counter-clockwise rotation around the z-Axis.
    pub const Z3: Self = Self::Z1.inverse();

    /// Point reflection through the origin.
    pub const POINT_REFLECTION: Self = Self { index: 1 };
    /// Reflection through the y-z-plane.
    pub const YZ_PLANE_REFLECTION: Self = Self::X2.const_mul(Self::POINT_REFLECTION);
    /// Reflection through the x-z-plane.
    pub const XZ_PLANE_REFLECTION: Self = Self::Y2.const_mul(Self::POINT_REFLECTION);
    /// Reflection through the x-y-plane.
    pub const XY_PLANE_REFLECTION: Self = Self::Z2.const_mul(Self::POINT_REFLECTION);
}

impl Mul for CubeSymmetry {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.const_mul(rhs)
    }
}

impl MulAssign for CubeSymmetry {
    fn mul_assign(&mut self, rhs: Self) {
        *self = self.const_mul(rhs);
    }
}

#[cfg(feature = "rand")]
impl Distribution<CubeSymmetry> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> CubeSymmetry {
        CubeSymmetry {
            index: rng.random_range(0..CubeSymmetry::ORDER as u8),
        }
    }
}

// TODO: Make Permutation::to_index const and use that instead
const fn permutation_to_index(perm: Permutation<4>) -> u8 {
    let mut perm = perm.perm;
    let mut k = 3;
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
    idx as u8
}

// TODO: Make Permutation::from_index const and use that instead
const fn index_to_permutation(perm_idx: u8) -> Permutation<4> {
    let perm_idx = perm_idx as usize;
    let i1 = perm_idx % 2;
    let i2 = (perm_idx / 2) % 3;
    let i3 = perm_idx / 6;
    let mut perm = [0, 1, 2, 3];
    perm.swap(1 - i1, 1);
    perm.swap(2 - i2, 2);
    perm.swap(3 - i3, 3);
    Permutation::from_array_unchecked(perm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_permutation_conversion_bijective() {
        for idx in 0..CubeSymmetry::ORDER_ORIENTATION_PRESERVING as u8 {
            let perm = index_to_permutation(idx);
            let bijected = permutation_to_index(perm);
            assert_eq!(idx, bijected);
        }
    }

    #[test]
    fn orientation_preserving_subgroup_closed_under_multiplication() {
        let orientation_preserving_elements = (0..CubeSymmetry::ORDER as u8)
            .map(|idx| CubeSymmetry::from_index(idx))
            .filter(|sym| sym.is_orientation_preserving());
        for s1 in orientation_preserving_elements.clone() {
            for s2 in orientation_preserving_elements.clone() {
                assert!((s1 * s2).is_orientation_preserving());
            }
        }
    }

    #[test]
    fn clockwise_axis_rotations_order_4() {
        let rots = [
            CubeSymmetry::X1,
            CubeSymmetry::X3,
            CubeSymmetry::Y1,
            CubeSymmetry::Y3,
            CubeSymmetry::Z1,
            CubeSymmetry::Z3,
        ];
        for rot in rots {
            assert_eq!(rot.order(), 4);
        }
    }

    #[test]
    fn double_axis_rotations_order_2() {
        let rots = [CubeSymmetry::X2, CubeSymmetry::Y2, CubeSymmetry::Z2];
        for rot in rots {
            assert_ne!(rot, CubeSymmetry::IDENTITY);
            assert_eq!(rot * rot, CubeSymmetry::IDENTITY);
            assert_eq!(rot, rot.inverse());
        }
    }

    #[test]
    fn point_reflection_commutes() {
        for index in 0..CubeSymmetry::ORDER as u8 {
            assert_eq!(
                CubeSymmetry::from_index(index) * CubeSymmetry::POINT_REFLECTION,
                CubeSymmetry::POINT_REFLECTION * CubeSymmetry::from_index(index),
            );
        }
    }

    #[test]
    fn point_reflection_different_from_identity() {
        assert_ne!(CubeSymmetry::POINT_REFLECTION, CubeSymmetry::IDENTITY);
    }

    #[test]
    fn point_reflection_is_involution() {
        assert_eq!(
            CubeSymmetry::POINT_REFLECTION.inverse(),
            CubeSymmetry::POINT_REFLECTION
        );
    }

    #[test]
    fn coordinate_plane_reflections_not_identity() {
        assert_ne!(CubeSymmetry::YZ_PLANE_REFLECTION, CubeSymmetry::IDENTITY);
        assert_ne!(CubeSymmetry::XZ_PLANE_REFLECTION, CubeSymmetry::IDENTITY);
        assert_ne!(CubeSymmetry::XY_PLANE_REFLECTION, CubeSymmetry::IDENTITY);
    }

    #[test]
    fn coordinate_plane_reflections_involution() {
        assert_eq!(
            CubeSymmetry::YZ_PLANE_REFLECTION.inverse(),
            CubeSymmetry::YZ_PLANE_REFLECTION
        );
        assert_eq!(
            CubeSymmetry::XZ_PLANE_REFLECTION.inverse(),
            CubeSymmetry::XZ_PLANE_REFLECTION
        );
        assert_eq!(
            CubeSymmetry::XY_PLANE_REFLECTION.inverse(),
            CubeSymmetry::XY_PLANE_REFLECTION
        );
    }

    #[test]
    fn associativity() {
        let all_syms = (0..CubeSymmetry::ORDER as u8)
            .into_iter()
            .map(|i| CubeSymmetry::from_index(i));
        for a in all_syms.clone() {
            for b in all_syms.clone() {
                for c in all_syms.clone() {
                    assert_eq!((a * b) * c, a * (b * c));
                }
            }
        }
    }

    #[test]
    fn element_orders_count() {
        let mut orders_orientation_preserving = [0; 6];
        let mut orders_mirrored = [0; 6];

        for sym_idx in 0..CubeSymmetry::ORDER as u8 {
            let sym = CubeSymmetry::from_index(sym_idx);
            let order = sym.order();
            if sym.is_orientation_preserving() {
                orders_orientation_preserving[order - 1] += 1;
            } else {
                orders_mirrored[order - 1] += 1;
            }
        }

        assert_eq!(orders_orientation_preserving, [1, 9, 8, 6, 0, 0]);
        assert_eq!(orders_mirrored, [0, 10, 0, 6, 0, 8]);
    }
}
