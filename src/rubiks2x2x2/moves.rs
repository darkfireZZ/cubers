//! Move constants for [`Rubiks2x2x2`].

use crate::{
    groups::{Orientation, Permutation},
    rubiks2x2x2::{self, DLB, DLF, DRB, DRF, Rubiks2x2x2, ULB, ULF, URB, URF},
};

/// Cube with the U-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::U1);
/// assert_eq!(cube, rubiks2x2x2::moves::U1);
/// ```
pub const U1: Rubiks2x2x2 = Rubiks2x2x2 {
    permutation: Permutation::from_array([URB, URF, ULF, ULB, DRF, DLF, DRB, DLB]),
    orientation: Orientation::IDENTITY,
};
/// Cube with the U-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::U2);
/// assert_eq!(cube, rubiks2x2x2::moves::U2);
/// ```
pub const U2: Rubiks2x2x2 = {
    let mut u2 = rubiks2x2x2::moves::U1;
    u2.const_mul(&rubiks2x2x2::moves::U1);
    u2
};
/// Cube with the U-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::U3);
/// assert_eq!(cube, rubiks2x2x2::moves::U3);
/// ```
pub const U3: Rubiks2x2x2 = {
    let mut u3 = rubiks2x2x2::moves::U2;
    u3.const_mul(&rubiks2x2x2::moves::U1);
    u3
};
/// Cube with the R-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::R1);
/// assert_eq!(cube, rubiks2x2x2::moves::R1);
/// ```
pub const R1: Rubiks2x2x2 = Rubiks2x2x2 {
    permutation: Permutation::from_array([DRF, ULF, ULB, URF, DRB, DLF, URB, DLB]),
    orientation: Orientation::from_array([2, 0, 0, 1, 1, 0, 2, 0]),
};
/// Cube with the R-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::R2);
/// assert_eq!(cube, rubiks2x2x2::moves::R2);
/// ```
pub const R2: Rubiks2x2x2 = {
    let mut r2 = rubiks2x2x2::moves::R1;
    r2.const_mul(&rubiks2x2x2::moves::R1);
    r2
};
/// Cube with the R-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::R3);
/// assert_eq!(cube, rubiks2x2x2::moves::R3);
/// ```
pub const R3: Rubiks2x2x2 = {
    let mut r3 = rubiks2x2x2::moves::R2;
    r3.const_mul(&rubiks2x2x2::moves::R1);
    r3
};
/// Cube with the F-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::F1);
/// assert_eq!(cube, rubiks2x2x2::moves::F1);
/// ```
pub const F1: Rubiks2x2x2 = Rubiks2x2x2 {
    permutation: Permutation::from_array([ULF, DLF, ULB, URB, URF, DRF, DRB, DLB]),
    orientation: Orientation::from_array([1, 2, 0, 0, 2, 1, 0, 0]),
};
/// Cube with the F-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::F2);
/// assert_eq!(cube, rubiks2x2x2::moves::F2);
/// ```
pub const F2: Rubiks2x2x2 = {
    let mut f2 = rubiks2x2x2::moves::F1;
    f2.const_mul(&rubiks2x2x2::moves::F1);
    f2
};
/// Cube with the F-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::F3);
/// assert_eq!(cube, rubiks2x2x2::moves::F3);
/// ```
pub const F3: Rubiks2x2x2 = {
    let mut f3 = rubiks2x2x2::moves::F2;
    f3.const_mul(&rubiks2x2x2::moves::F1);
    f3
};
/// Cube with the D-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::D1);
/// assert_eq!(cube, rubiks2x2x2::moves::D1);
/// ```
pub const D1: Rubiks2x2x2 = Rubiks2x2x2 {
    permutation: Permutation::from_array([URF, ULF, ULB, URB, DLF, DLB, DRF, DRB]),
    orientation: Orientation::IDENTITY,
};
/// Cube with the D-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::D2);
/// assert_eq!(cube, rubiks2x2x2::moves::D2);
/// ```
pub const D2: Rubiks2x2x2 = {
    let mut d2 = rubiks2x2x2::moves::D1;
    d2.const_mul(&rubiks2x2x2::moves::D1);
    d2
};
/// Cube with the D-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::D3);
/// assert_eq!(cube, rubiks2x2x2::moves::D3);
/// ```
pub const D3: Rubiks2x2x2 = {
    let mut d3 = rubiks2x2x2::moves::D2;
    d3.const_mul(&rubiks2x2x2::moves::D1);
    d3
};
/// Cube with the L-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::L1);
/// assert_eq!(cube, rubiks2x2x2::moves::L1);
/// ```
pub const L1: Rubiks2x2x2 = Rubiks2x2x2 {
    permutation: Permutation::from_array([URF, ULB, DLB, URB, DRF, ULF, DRB, DLF]),
    orientation: Orientation::from_array([0, 1, 2, 0, 0, 2, 0, 1]),
};
/// Cube with the L-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::L2);
/// assert_eq!(cube, rubiks2x2x2::moves::L2);
/// ```
pub const L2: Rubiks2x2x2 = {
    let mut l2 = rubiks2x2x2::moves::L1;
    l2.const_mul(&rubiks2x2x2::moves::L1);
    l2
};
/// Cube with the L-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::L3);
/// assert_eq!(cube, rubiks2x2x2::moves::L3);
/// ```
pub const L3: Rubiks2x2x2 = {
    let mut l3 = rubiks2x2x2::moves::L2;
    l3.const_mul(&rubiks2x2x2::moves::L1);
    l3
};
/// Cube with the B-face rotated 90 degrees clockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::B1);
/// assert_eq!(cube, rubiks2x2x2::moves::B1);
/// ```
pub const B1: Rubiks2x2x2 = Rubiks2x2x2 {
    permutation: Permutation::from_array([URF, ULF, URB, DRB, DRF, DLF, DLB, ULB]),
    orientation: Orientation::from_array([0, 0, 1, 2, 0, 0, 1, 2]),
};
/// Cube with the B-face rotated 180 degrees.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::B2);
/// assert_eq!(cube, rubiks2x2x2::moves::B2);
/// ```
pub const B2: Rubiks2x2x2 = {
    let mut b2 = rubiks2x2x2::moves::B1;
    b2.const_mul(&rubiks2x2x2::moves::B1);
    b2
};
/// Cube with the B-face rotated 90 degrees counterclockwise.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::B3);
/// assert_eq!(cube, rubiks2x2x2::moves::B3);
/// ```
pub const B3: Rubiks2x2x2 = {
    let mut b3 = rubiks2x2x2::moves::B2;
    b3.const_mul(&rubiks2x2x2::moves::B1);
    b3
};
/// Cube rotated 90 degrees around the x-Axis (following the turn of the R face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::X1);
/// assert_eq!(cube, rubiks2x2x2::moves::X1);
/// ```
pub const X1: Rubiks2x2x2 = {
    let mut x1 = rubiks2x2x2::moves::R1;
    x1.const_mul(&rubiks2x2x2::moves::L3);
    x1
};
/// Cube rotated 180 degrees around the x-Axis.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::X2);
/// assert_eq!(cube, rubiks2x2x2::moves::X2);
/// ```
pub const X2: Rubiks2x2x2 = {
    let mut x2 = rubiks2x2x2::moves::X1;
    x2.const_mul(&rubiks2x2x2::moves::X1);
    x2
};
/// Cube rotated 270 degrees around the x-Axis (following the turn of the R face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::X3);
/// assert_eq!(cube, rubiks2x2x2::moves::X3);
/// ```
pub const X3: Rubiks2x2x2 = {
    let mut x3 = rubiks2x2x2::moves::X2;
    x3.const_mul(&rubiks2x2x2::moves::X1);
    x3
};
/// Cube rotated 90 degrees around the y-Axis (following the turn of the U face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::Y1);
/// assert_eq!(cube, rubiks2x2x2::moves::Y1);
/// ```
pub const Y1: Rubiks2x2x2 = {
    let mut y1 = rubiks2x2x2::moves::U1;
    y1.const_mul(&rubiks2x2x2::moves::D3);
    y1
};
/// Cube rotated 180 degrees around the y-Axis.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::Y2);
/// assert_eq!(cube, rubiks2x2x2::moves::Y2);
/// ```
pub const Y2: Rubiks2x2x2 = {
    let mut y2 = rubiks2x2x2::moves::Y1;
    y2.const_mul(&rubiks2x2x2::moves::Y1);
    y2
};
/// Cube rotated 270 degrees around the y-Axis (following the turn of the U face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::Y3);
/// assert_eq!(cube, rubiks2x2x2::moves::Y3);
/// ```
pub const Y3: Rubiks2x2x2 = {
    let mut y3 = rubiks2x2x2::moves::Y2;
    y3.const_mul(&rubiks2x2x2::moves::Y1);
    y3
};
/// Cube rotated 90 degrees around the z-Axis (following the turn of the F face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::Z1);
/// assert_eq!(cube, rubiks2x2x2::moves::Z1);
/// ```
pub const Z1: Rubiks2x2x2 = {
    let mut z1 = rubiks2x2x2::moves::F1;
    z1.const_mul(&rubiks2x2x2::moves::B3);
    z1
};
/// Cube rotated 180 degrees around the z-Axis.
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::Z2);
/// assert_eq!(cube, rubiks2x2x2::moves::Z2);
/// ```
pub const Z2: Rubiks2x2x2 = {
    let mut z2 = rubiks2x2x2::moves::Z1;
    z2.const_mul(&rubiks2x2x2::moves::Z1);
    z2
};
/// Cube rotated 270 degrees around the z-Axis (following the turn of the F face).
///
/// ```
/// # use cubers::{alg::ApplyMove, rubiksNxNxN, rubiks2x2x2::{self, Rubiks2x2x2}};
/// let cube = Rubiks2x2x2::IDENTITY.apply_move(rubiksNxNxN::moves::Z3);
/// assert_eq!(cube, rubiks2x2x2::moves::Z3);
/// ```
pub const Z3: Rubiks2x2x2 = {
    let mut z3 = rubiks2x2x2::moves::Z2;
    z3.const_mul(&rubiks2x2x2::moves::Z1);
    z3
};
