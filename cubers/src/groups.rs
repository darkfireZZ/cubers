//! Elementary groups used to define the Rubik's Cube groups.
//!
//! This module contains a couple of groups that are then combined to construct the more complex
//! groups.
//! For instance, 2x2x2 and 3x3x3 Rubik's Cubes can be viewed as sets of semi-direct products of a
//! [`Permutation`] applied to an [`Orientation`].
// TODO: Update module-level docs

mod cube_symmetry;
pub use cube_symmetry::CubeSymmetry;

mod cyclic_group_product;
pub use cyclic_group_product::CyclicGroupProduct;

mod orientation;
pub use orientation::Orientation;

mod permutation;
pub use permutation::Permutation;
