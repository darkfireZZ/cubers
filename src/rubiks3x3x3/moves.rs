//! Move constants for [`Rubiks3x3x3`].

use crate::{
    groups::CubeSymmetry,
    rubiks2x2x2,
    rubiks3x3x3::{Edges, Rubiks3x3x3},
};

/// Cube with the U-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::U1);
/// assert_eq!(cube, rubiks3x3x3::moves::U1);
/// ```
pub const U1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::U1,
    edges: Edges::U1,
};
/// Cube with the U-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::U2);
/// assert_eq!(cube, rubiks3x3x3::moves::U2);
/// ```
pub const U2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::U2,
    edges: Edges::U2,
};
/// Cube with the U-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::U3);
/// assert_eq!(cube, rubiks3x3x3::moves::U3);
/// ```
pub const U3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::U3,
    edges: Edges::U3,
};
/// Cube with the R-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::R1);
/// assert_eq!(cube, rubiks3x3x3::moves::R1);
/// ```
pub const R1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::R1,
    edges: Edges::R1,
};
/// Cube with the R-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::R2);
/// assert_eq!(cube, rubiks3x3x3::moves::R2);
/// ```
pub const R2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::R2,
    edges: Edges::R2,
};
/// Cube with the R-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::R3);
/// assert_eq!(cube, rubiks3x3x3::moves::R3);
/// ```
pub const R3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::R3,
    edges: Edges::R3,
};
/// Cube with the F-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::F1);
/// assert_eq!(cube, rubiks3x3x3::moves::F1);
/// ```
pub const F1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::F1,
    edges: Edges::F1,
};
/// Cube with the F-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::F2);
/// assert_eq!(cube, rubiks3x3x3::moves::F2);
/// ```
pub const F2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::F2,
    edges: Edges::F2,
};
/// Cube with the F-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::F3);
/// assert_eq!(cube, rubiks3x3x3::moves::F3);
/// ```
pub const F3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::F3,
    edges: Edges::F3,
};
/// Cube with the D-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::D1);
/// assert_eq!(cube, rubiks3x3x3::moves::D1);
/// ```
pub const D1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::D1,
    edges: Edges::D1,
};
/// Cube with the D-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::D2);
/// assert_eq!(cube, rubiks3x3x3::moves::D2);
/// ```
pub const D2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::D2,
    edges: Edges::D2,
};
/// Cube with the D-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::D3);
/// assert_eq!(cube, rubiks3x3x3::moves::D3);
/// ```
pub const D3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::D3,
    edges: Edges::D3,
};
/// Cube with the L-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::L1);
/// assert_eq!(cube, rubiks3x3x3::moves::L1);
/// ```
pub const L1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::L1,
    edges: Edges::L1,
};
/// Cube with the L-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::L2);
/// assert_eq!(cube, rubiks3x3x3::moves::L2);
/// ```
pub const L2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::L2,
    edges: Edges::L2,
};
/// Cube with the L-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::L3);
/// assert_eq!(cube, rubiks3x3x3::moves::L3);
/// ```
pub const L3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::L3,
    edges: Edges::L3,
};
/// Cube with the B-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::B1);
/// assert_eq!(cube, rubiks3x3x3::moves::B1);
/// ```
pub const B1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::B1,
    edges: Edges::B1,
};
/// Cube with the B-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::B2);
/// assert_eq!(cube, rubiks3x3x3::moves::B2);
/// ```
pub const B2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::B2,
    edges: Edges::B2,
};
/// Cube with the B-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::B3);
/// assert_eq!(cube, rubiks3x3x3::moves::B3);
/// ```
pub const B3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::IDENTITY,
    corners: rubiks2x2x2::moves::B3,
    edges: Edges::B3,
};

/// Cube rotated 90 degrees around the x-Axis (following the turn of the R face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::X1);
/// assert_eq!(cube, rubiks3x3x3::moves::X1);
/// ```
pub const X1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::X1,
    corners: rubiks2x2x2::moves::X1,
    edges: Edges::X1,
};
/// Cube rotated 180 degrees around the x-Axis.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::X2);
/// assert_eq!(cube, rubiks3x3x3::moves::X2);
/// ```
pub const X2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::X2,
    corners: rubiks2x2x2::moves::X2,
    edges: Edges::X2,
};
/// Cube rotated 270 degrees around the x-Axis (following the turn of the R face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::X3);
/// assert_eq!(cube, rubiks3x3x3::moves::X3);
/// ```
pub const X3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::X3,
    corners: rubiks2x2x2::moves::X3,
    edges: Edges::X3,
};
/// Cube rotated 90 degrees around the y-Axis (following the turn of the U face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::Y1);
/// assert_eq!(cube, rubiks3x3x3::moves::Y1);
/// ```
pub const Y1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::Y1,
    corners: rubiks2x2x2::moves::Y1,
    edges: Edges::Y1,
};
/// Cube rotated 180 degrees around the y-Axis.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::Y2);
/// assert_eq!(cube, rubiks3x3x3::moves::Y2);
/// ```
pub const Y2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::Y2,
    corners: rubiks2x2x2::moves::Y2,
    edges: Edges::Y2,
};
/// Cube rotated 270 degrees around the y-Axis (following the turn of the U face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::Y3);
/// assert_eq!(cube, rubiks3x3x3::moves::Y3);
/// ```
pub const Y3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::Y3,
    corners: rubiks2x2x2::moves::Y3,
    edges: Edges::Y3,
};
/// Cube rotated 90 degrees around the z-Axis (following the turn of the F face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::Z1);
/// assert_eq!(cube, rubiks3x3x3::moves::Z1);
/// ```
pub const Z1: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::Z1,
    corners: rubiks2x2x2::moves::Z1,
    edges: Edges::Z1,
};
/// Cube rotated 180 degrees around the z-Axis.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::Z2);
/// assert_eq!(cube, rubiks3x3x3::moves::Z2);
/// ```
pub const Z2: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::Z2,
    corners: rubiks2x2x2::moves::Z2,
    edges: Edges::Z2,
};
/// Cube rotated 270 degrees around the z-Axis (following the turn of the F face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks3x3x3::{self, Rubiks3x3x3}};
/// let cube = Rubiks3x3x3::IDENTITY.apply_move(rubiksNxNxN::moves::Z3);
/// assert_eq!(cube, rubiks3x3x3::moves::Z3);
/// ```
pub const Z3: Rubiks3x3x3 = Rubiks3x3x3 {
    centers: CubeSymmetry::Z3,
    corners: rubiks2x2x2::moves::Z3,
    edges: Edges::Z3,
};

// FIXME: Add slice moves here?
