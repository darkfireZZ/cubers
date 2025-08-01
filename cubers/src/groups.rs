//! Elementary group implementations.
//!
//! This module contains a couple of elementary groups that are then used for various purposes.
//!
//! Some of the groups serve as building blocks to construct more complex groups.
//! For instance, 2x2x2 and 3x3x3 Rubik's Cubes can be viewed as sets of semi-direct products of a
//! [`Permutation`] applied to an [`Orientation`].

pub mod cube_symmetry;
pub use cube_symmetry::CubeSymmetry;

mod cyclic_group_product;
pub use cyclic_group_product::CyclicGroupProduct;

mod orientation;
pub use orientation::Orientation;

mod parity;
pub use parity::Parity;

mod permutation;
pub use permutation::Permutation;
