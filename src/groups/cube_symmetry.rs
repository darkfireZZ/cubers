//! Contains [`CubeSymmetry`] and related functionality.

use {
    crate::groups::Permutation,
    std::{
        fmt::{self, Debug, Formatter},
        ops::{Mul, MulAssign},
    },
};

#[cfg(feature = "rand")]
use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
};

mod iter_elements;
pub use iter_elements::IterElements;

/// The group of rotational symmetries of a cube (including reflections).
///
/// A [`CubeSymmetry`] represents a linear transformation that maps a cube onto itself.
/// This group is typically called the _octahedral group_ or _cube group_.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct CubeSymmetry {
    // Internally, we represent a symmetry by an index from 0 to 48 (exclusive).
    //
    // In order to generate the indices we use the fact that the cube group is isometric to
    // S_4 x Z_2 where S_4 corresponds to the permutation of the 4 corner-corner axes and Z_2
    // corresponds to whether the group element is orientation preserving.
    //
    // We map group elements to unique indices by encoding in the first bit of the index whether
    // the group element is orientation preserving and adding to that the unique index of the
    // permutation of the axes left-shifted by one.
    pub(crate) index: u8,
}

impl CubeSymmetry {
    /// The identity element of the [`CubeSymmetry`] group.
    ///
    /// Any element of the [`CubeSymmetry`] group multiplied with the identity element will result
    /// in the element again.
    /// ```
    /// # use cubers::groups::CubeSymmetry;
    /// for sym in CubeSymmetry::iter_elements() {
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

    /// The number of elements of the D4H subgroup.
    pub(crate) const ORDER_D4H_SUBGROUP: usize = 16;

    const MULTIPLICATION_TABLE: [u8; Self::ORDER_ORIENTATION_PRESERVING
        * Self::ORDER_ORIENTATION_PRESERVING] = {
        let mut table =
            [0; Self::ORDER_ORIENTATION_PRESERVING * Self::ORDER_ORIENTATION_PRESERVING];
        let mut lhs = 0;
        while lhs < Self::ORDER_ORIENTATION_PRESERVING {
            let mut rhs = 0;
            while rhs < Self::ORDER_ORIENTATION_PRESERVING {
                table[lhs * Self::ORDER_ORIENTATION_PRESERVING + rhs] =
                    Permutation::<4>::from_index(rhs)
                        .const_mul(&Permutation::from_index(lhs))
                        .to_index() as u8;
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
    #[must_use]
    pub const fn from_index(index: u8) -> Self {
        assert!(index <= Self::ORDER as u8, "index out of range");
        Self { index }
    }

    /// Returns true if this symmetry is orientation-preserving.
    ///
    /// A rotation is orientation-preserving if the determinant of the corresponding rotation
    /// matrix of this symmetry is +1.
    #[must_use]
    pub const fn is_orientation_preserving(self) -> bool {
        (self.index & 1) == 0
    }

    /// `const` [`Mul`] implementation.
    #[must_use]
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
    /// for sym in CubeSymmetry::iter_elements() {
    ///     assert_eq!(sym * sym.inverse(), CubeSymmetry::IDENTITY);
    ///     assert_eq!(sym.inverse() * sym, CubeSymmetry::IDENTITY);
    /// }
    /// ```
    #[must_use]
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
    /// for sym in CubeSymmetry::iter_elements() {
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
    #[must_use]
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
    #[must_use]
    pub const fn to_index(self) -> u8 {
        self.index
    }

    /// Returns the elements of the D4H subgroup (with y as the principal Axis).
    pub(crate) fn d4h_subgroup() -> [Self; Self::ORDER_D4H_SUBGROUP] {
        let mut d4h_subgroup = [Self::IDENTITY; Self::ORDER_D4H_SUBGROUP];
        let mut sym = Self::IDENTITY;
        let mut idx = 0;
        let mut n_z2 = 0;
        while n_z2 < 2 {
            let mut n_y1 = 0;
            while n_y1 < 4 {
                let mut n_mirror = 0;
                while n_mirror < 2 {
                    d4h_subgroup[idx] = sym;
                    sym = sym.const_mul(Self::POINT_REFLECTION);
                    n_mirror += 1;
                    idx += 1;
                }
                sym = sym.const_mul(CubeSymmetry::Y1);
                n_y1 += 1;
            }
            sym = sym.const_mul(CubeSymmetry::Z2);
            n_z2 += 1;
        }
        d4h_subgroup
    }

    /// Returns an iterator over all elements of the [`CubeSymmetry`] group.
    #[must_use]
    pub fn iter_elements() -> IterElements {
        IterElements::new()
    }
}

/// Named constants.
impl CubeSymmetry {
    /// A 90 degrees clockwise rotation around the x-Axis.
    pub const X1: Self = Self {
        index: (Permutation::from_array([2, 3, 1, 0]).to_index() as u8) << 1,
    };
    /// A 180 degrees rotation around the x-Axis.
    pub const X2: Self = Self::X1.const_mul(Self::X1);
    /// A 90 degrees counter-clockwise rotation around the x-Axis.
    pub const X3: Self = Self::X1.inverse();
    /// A 90 degrees clockwise rotation around the y-Axis.
    pub const Y1: Self = Self {
        index: (Permutation::from_array([3, 0, 1, 2]).to_index() as u8) << 1,
    };
    /// A 180 degrees rotation around the y-Axis.
    pub const Y2: Self = Self::Y1.const_mul(Self::Y1);
    /// A 90 degrees counter-clockwise rotation around the y-Axis.
    pub const Y3: Self = Self::Y1.inverse();
    /// A 90 degrees clockwise rotation around the z-Axis.
    pub const Z1: Self = Self {
        index: (Permutation::from_array([1, 3, 0, 2]).to_index() as u8) << 1,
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

impl Debug for CubeSymmetry {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let output = match *self {
            Self::IDENTITY => "CubeSymmetry::IDENTITY",
            Self::X1 => "CubeSymmetry::X1",
            Self::X2 => "CubeSymmetry::X2",
            Self::X3 => "CubeSymmetry::X3",
            Self::Y1 => "CubeSymmetry::Y1",
            Self::Y2 => "CubeSymmetry::Y2",
            Self::Y3 => "CubeSymmetry::Y3",
            Self::Z1 => "CubeSymmetry::Z1",
            Self::Z2 => "CubeSymmetry::Z2",
            Self::Z3 => "CubeSymmetry::Z3",
            Self::POINT_REFLECTION => "CubeSymmetry::POINT_REFLECTION",
            Self::YZ_PLANE_REFLECTION => "CubeSymmetry::YZ_PLANE_REFLECTION",
            Self::XZ_PLANE_REFLECTION => "CubeSymmetry::XZ_PLANE_REFLECTION",
            Self::XY_PLANE_REFLECTION => "CubeSymmetry::XY_PLANE_REFLECTION",
            _ => {
                return f
                    .debug_struct("CubeSymmetry")
                    .field("index", &self.index)
                    .finish();
            }
        };
        f.write_str(output)
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_preserving_subgroup_closed_under_multiplication() {
        let orientation_preserving_elements =
            CubeSymmetry::iter_elements().filter(|sym| sym.is_orientation_preserving());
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
        for sym in CubeSymmetry::iter_elements() {
            assert_eq!(
                sym * CubeSymmetry::POINT_REFLECTION,
                CubeSymmetry::POINT_REFLECTION * sym,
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
        for a in CubeSymmetry::iter_elements() {
            for b in CubeSymmetry::iter_elements() {
                for c in CubeSymmetry::iter_elements() {
                    assert_eq!((a * b) * c, a * (b * c));
                }
            }
        }
    }

    #[test]
    fn element_orders_count() {
        let mut orders_orientation_preserving = [0; 6];
        let mut orders_mirrored = [0; 6];

        for sym in CubeSymmetry::iter_elements() {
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

    #[test]
    fn xyzxyz() {
        let xyz = CubeSymmetry::X1 * CubeSymmetry::Y1 * CubeSymmetry::Z1;
        assert_eq!(xyz, CubeSymmetry::X2 * CubeSymmetry::Y1);
        assert_eq!(xyz, CubeSymmetry::Y1 * CubeSymmetry::Z2);
        let res = xyz * xyz;
        assert_eq!(res, CubeSymmetry::IDENTITY);
    }
}
