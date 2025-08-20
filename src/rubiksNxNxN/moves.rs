//! Contains [`Move`].

use {
    crate::{
        ApplyMove, InvalidMove,
        groups::CubeSymmetry,
        rubiks2x2x2::{Rubiks2x2x2, moves},
        rubiks3x3x3::{self, Rubiks3x3x3},
    },
    std::{
        error::Error,
        fmt::{self, Debug, Display, Formatter},
        str::FromStr,
    },
};

/// A move that can be applied to an N×N×N Rubik's Cube.
///
/// [`Move`] can represent a range of different types of moves.
/// All moves are of the form
/// ```plaintext
/// <move_kind><turns>
/// ```
///
/// Where `<move_kind>` may be any of the following:
/// - **Face Turn:**
///   Any of `{"U", "R", "F", "L", "D", "B"}` indicating a clockwise turn of the outermost layer
///   from the top, right, front, left, bottom and back respectively.
/// - **Slice Turn:**
///   Any of `{"E", "M", "S"}` indicating a turn of all the inner layers in the direction of a
///   `"D"`, `"L"` or `"F"` move respectively.
/// - **Rotation:**
///   Any of `{"x", "y", "z"}` indicating a rotation of the cube following the `{"R", "U", "F"}`
///   direction respectively.
/// - **Outer Block Moves:**
///   An integer `n > 1` succeeded by any of `{"Uw", "Rw", "Fw", "Lw", "Dw", "Bw"}` indicating a
///   move of the `n` outermost layers from the top, right, front, left, bottom and back
///   respectively.
///
/// `<turns>` is any of
/// - `{"", "1"}`, indicating a turn of 90 degrees clockwise
/// - `{"2"}`, indicating a turn of 180 degrees
/// - `{"'", "3"}`, indicating a turn of 90 degrees counterclockwise
///
/// <https://jperm.net/3x3/moves> provides a nice overview of the notation.
///
/// A [`Move`] can be created from the aforementioned format using [`Self::from_str`].
/// Many moves are also provided as constants (e.g. [`Move::R1`], [`Move::M2`], [`Move::Z3`]).
///
/// To represent sequences of moves, you may want to use an [`Alg`](crate::rubiksNxNxN::Alg).
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Move {
    pub(crate) kind: MoveKind,
    pub(crate) num_turns: u8,
}

/// Private helpers
impl Move {
    pub(crate) fn num_turns(self) -> u8 {
        self.num_turns
    }
}

impl Move {
    /// Returns the inverse of this move.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::rubiksNxNxN::Move;
    /// assert_eq!(Move::U3.inverse(), Move::U1);
    /// assert_eq!(Move::D1.inverse(), Move::D3);
    /// assert_eq!(Move::L2.inverse(), Move::L2);
    /// assert_eq!(Move::Z3.inverse(), Move::Z1);
    /// assert_eq!(Move::M2.inverse(), Move::M2);
    /// ```
    #[must_use]
    pub fn inverse(self) -> Self {
        Self {
            kind: self.kind,
            num_turns: 4 - self.num_turns,
        }
    }

    /// Converts a [`CubeSymmetry`] to a [`Move`] with [`MoveKind::Rotation`].
    ///
    /// # Panics
    ///
    /// Panics if the given [`CubeSymmetry`] cannot be represented as a [`Move`].
    const fn rotation_from_cube_symmetry(rotation: CubeSymmetry) -> Self {
        let (axis, num_turns) = match rotation {
            CubeSymmetry::X1 => (Axis::X, 1),
            CubeSymmetry::X2 => (Axis::X, 2),
            CubeSymmetry::X3 => (Axis::X, 3),
            CubeSymmetry::Y1 => (Axis::Y, 1),
            CubeSymmetry::Y2 => (Axis::Y, 2),
            CubeSymmetry::Y3 => (Axis::Y, 3),
            CubeSymmetry::Z1 => (Axis::Z, 1),
            CubeSymmetry::Z2 => (Axis::Z, 2),
            CubeSymmetry::Z3 => (Axis::Z, 3),
            _ => panic!("not a basic rotation"),
        };
        Self {
            kind: MoveKind::Rotation(axis),
            num_turns,
        }
    }

    /// Converts a [`CubeSymmetry`] to the slice move that has the same effect on the centers.
    ///
    /// # Panics
    ///
    /// Panics if the given [`CubeSymmetry`] has no corresponding slice [`Move`].
    const fn slice_move_from_cube_symmetry(rotation: CubeSymmetry) -> Self {
        let (slice, num_turns) = match rotation {
            CubeSymmetry::X1 => (Slice::M, 3),
            CubeSymmetry::X2 => (Slice::M, 2),
            CubeSymmetry::X3 => (Slice::M, 1),
            CubeSymmetry::Y1 => (Slice::E, 3),
            CubeSymmetry::Y2 => (Slice::E, 2),
            CubeSymmetry::Y3 => (Slice::E, 1),
            CubeSymmetry::Z1 => (Slice::S, 1),
            CubeSymmetry::Z2 => (Slice::S, 2),
            CubeSymmetry::Z3 => (Slice::S, 3),
            _ => panic!("not a basic rotation"),
        };
        Self {
            kind: MoveKind::SliceMove(slice),
            num_turns,
        }
    }

    const CONJ_FACE: [Face; CubeSymmetry::ORDER * 6] = {
        let cubes = [
            rubiks3x3x3::moves::U1.corners.permutation,
            rubiks3x3x3::moves::R1.corners.permutation,
            rubiks3x3x3::moves::F1.corners.permutation,
            rubiks3x3x3::moves::D1.corners.permutation,
            rubiks3x3x3::moves::L1.corners.permutation,
            rubiks3x3x3::moves::B1.corners.permutation,
            rubiks3x3x3::moves::U3.corners.permutation,
            rubiks3x3x3::moves::R3.corners.permutation,
            rubiks3x3x3::moves::F3.corners.permutation,
            rubiks3x3x3::moves::D3.corners.permutation,
            rubiks3x3x3::moves::L3.corners.permutation,
            rubiks3x3x3::moves::B3.corners.permutation,
        ];
        let faces = [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B];

        let mut table = [Face::U; CubeSymmetry::ORDER * 6];
        let mut sym = 0;
        while sym < CubeSymmetry::ORDER {
            let sym_cube = Rubiks3x3x3::from_symmetry(CubeSymmetry::from_index(sym as u8))
                .corners
                .permutation;
            let sym_cube_inv = sym_cube.inverse();
            let mut face = 0;
            while face < 6 {
                let conj_cube = sym_cube.const_mul(&cubes[face]).const_mul(&sym_cube_inv);
                let conj_cube = conj_cube.as_array();
                let mut conj_face = 0;
                'outer: loop {
                    let face_cube = cubes[conj_face].as_array();
                    let mut i = 0;
                    while i < rubiks3x3x3::NUM_CORNERS {
                        if conj_cube[i] != face_cube[i] {
                            conj_face += 1;
                            continue 'outer;
                        }
                        i += 1;
                    }
                    table[sym * 6 + face] = faces[conj_face % 6];
                    break;
                }
                face += 1;
            }
            sym += 1;
        }
        table
    };
    /// Conjugates this moves by a cube symmetry `sym^(-1) * move * sym`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{rubiksNxNxN::Move, groups::CubeSymmetry};
    /// // This is essentially just "rotating" the move
    /// assert_eq!(Move::U1.symmetry_conjugate(CubeSymmetry::Z1), Move::R1);
    /// assert_eq!(Move::F2.symmetry_conjugate(CubeSymmetry::X2), Move::B2);
    /// assert_eq!(Move::D3.symmetry_conjugate(CubeSymmetry::Y3), Move::D3);
    ///
    /// // The identity symmetry leaves the moves unchanged
    /// assert_eq!(Move::D3.symmetry_conjugate(CubeSymmetry::IDENTITY), Move::D3);
    /// assert_eq!(Move::L2.symmetry_conjugate(CubeSymmetry::IDENTITY), Move::L2);
    /// assert_eq!(Move::U3.symmetry_conjugate(CubeSymmetry::IDENTITY), Move::U3);
    ///
    /// // The point reflection reflects the moves through the center of the cube
    /// assert_eq!(Move::R1.symmetry_conjugate(CubeSymmetry::POINT_REFLECTION), Move::L3);
    /// assert_eq!(Move::F2.symmetry_conjugate(CubeSymmetry::POINT_REFLECTION), Move::B2);
    /// assert_eq!(Move::D3.symmetry_conjugate(CubeSymmetry::POINT_REFLECTION), Move::U1);
    ///
    /// // All of this of course also works for rotations, slice moves and wide moves.
    /// assert_eq!(Move::X1.symmetry_conjugate(CubeSymmetry::Z3), Move::Y1);
    /// assert_eq!(Move::M3.symmetry_conjugate(CubeSymmetry::Y3), Move::S3);
    /// let dw: Move = "2Dw3".parse().unwrap();
    /// let uw: Move = "2Uw3".parse().unwrap();
    /// assert_eq!(dw.symmetry_conjugate(CubeSymmetry::X2), uw);
    /// ```
    #[must_use]
    pub fn symmetry_conjugate(self, sym: CubeSymmetry) -> Self {
        match self.kind {
            MoveKind::FaceTurn(face) => {
                let kind = MoveKind::FaceTurn(
                    Self::CONJ_FACE[(sym.to_index() as usize) * 6 + (face as usize)],
                );
                let num_turns = if sym.is_orientation_preserving() {
                    self.num_turns
                } else {
                    4 - self.num_turns
                };
                Self { kind, num_turns }
            }
            MoveKind::OuterBlockMove { face, num_layers } => {
                let kind = MoveKind::OuterBlockMove {
                    face: Self::CONJ_FACE[(sym.to_index() as usize) * 6 + (face as usize)],
                    num_layers,
                };
                let num_turns = if sym.is_orientation_preserving() {
                    self.num_turns
                } else {
                    4 - self.num_turns
                };
                Self { kind, num_turns }
            }
            MoveKind::Rotation(axis) => {
                const CUBE_SYM_FROM_ROT: [CubeSymmetry; 9] = [
                    CubeSymmetry::X1,
                    CubeSymmetry::X2,
                    CubeSymmetry::X3,
                    CubeSymmetry::Y1,
                    CubeSymmetry::Y2,
                    CubeSymmetry::Y3,
                    CubeSymmetry::Z1,
                    CubeSymmetry::Z2,
                    CubeSymmetry::Z3,
                ];
                let rot_sym =
                    CUBE_SYM_FROM_ROT[(axis as usize) * 3 + (self.num_turns as usize) - 1];
                let res_sym = sym.inverse() * rot_sym * sym;
                Self::rotation_from_cube_symmetry(res_sym)
            }
            MoveKind::SliceMove(slice) => {
                const CUBE_SYM_FROM_SLICE: [CubeSymmetry; 9] = [
                    CubeSymmetry::Y3, /* E1 */
                    CubeSymmetry::Y2, /* E2 */
                    CubeSymmetry::Y1, /* E3 */
                    CubeSymmetry::X3, /* M1 */
                    CubeSymmetry::X2, /* M2 */
                    CubeSymmetry::X1, /* M3 */
                    CubeSymmetry::Z1, /* S1 */
                    CubeSymmetry::Z2, /* S2 */
                    CubeSymmetry::Z3, /* S3 */
                ];
                let rot_sym =
                    CUBE_SYM_FROM_SLICE[(slice as usize) * 3 + (self.num_turns as usize) - 1];
                let res_sym = sym.inverse() * rot_sym * sym;
                Self::slice_move_from_cube_symmetry(res_sym)
            }
        }
    }
}

/// Associated constants.
impl Move {
    /* ======= face turns ======= */

    /// Turn the U-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::U1, Move::from_str("U").unwrap());
    /// ```
    pub const U1: Self = Self {
        kind: MoveKind::FaceTurn(Face::U),
        num_turns: 1,
    };
    /// Turn the U-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::U2, Move::from_str("U2").unwrap());
    /// ```
    pub const U2: Self = Self {
        kind: MoveKind::FaceTurn(Face::U),
        num_turns: 2,
    };
    /// Turn the U-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::U3, Move::from_str("U'").unwrap());
    /// ```
    pub const U3: Self = Self {
        kind: MoveKind::FaceTurn(Face::U),
        num_turns: 3,
    };
    /// Turn the R-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::R1, Move::from_str("R").unwrap());
    /// ```
    pub const R1: Self = Self {
        kind: MoveKind::FaceTurn(Face::R),
        num_turns: 1,
    };
    /// Turn the R-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::R2, Move::from_str("R2").unwrap());
    /// ```
    pub const R2: Self = Self {
        kind: MoveKind::FaceTurn(Face::R),
        num_turns: 2,
    };
    /// Turn the R-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::R3, Move::from_str("R'").unwrap());
    /// ```
    pub const R3: Self = Self {
        kind: MoveKind::FaceTurn(Face::R),
        num_turns: 3,
    };
    /// Turn the F-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::F1, Move::from_str("F").unwrap());
    /// ```
    pub const F1: Self = Self {
        kind: MoveKind::FaceTurn(Face::F),
        num_turns: 1,
    };
    /// Turn the F-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::F2, Move::from_str("F2").unwrap());
    /// ```
    pub const F2: Self = Self {
        kind: MoveKind::FaceTurn(Face::F),
        num_turns: 2,
    };
    /// Turn the F-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::F3, Move::from_str("F'").unwrap());
    /// ```
    pub const F3: Self = Self {
        kind: MoveKind::FaceTurn(Face::F),
        num_turns: 3,
    };
    /// Turn the L-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::L1, Move::from_str("L").unwrap());
    /// ```
    pub const L1: Self = Self {
        kind: MoveKind::FaceTurn(Face::L),
        num_turns: 1,
    };
    /// Turn the L-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::L2, Move::from_str("L2").unwrap());
    /// ```
    pub const L2: Self = Self {
        kind: MoveKind::FaceTurn(Face::L),
        num_turns: 2,
    };
    /// Turn the L-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::L3, Move::from_str("L'").unwrap());
    /// ```
    pub const L3: Self = Self {
        kind: MoveKind::FaceTurn(Face::L),
        num_turns: 3,
    };
    /// Turn the D-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::D1, Move::from_str("D").unwrap());
    /// ```
    pub const D1: Self = Self {
        kind: MoveKind::FaceTurn(Face::D),
        num_turns: 1,
    };
    /// Turn the D-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::D2, Move::from_str("D2").unwrap());
    /// ```
    pub const D2: Self = Self {
        kind: MoveKind::FaceTurn(Face::D),
        num_turns: 2,
    };
    /// Turn the D-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::D3, Move::from_str("D'").unwrap());
    /// ```
    pub const D3: Self = Self {
        kind: MoveKind::FaceTurn(Face::D),
        num_turns: 3,
    };
    /// Turn the B-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::B1, Move::from_str("B").unwrap());
    /// ```
    pub const B1: Self = Self {
        kind: MoveKind::FaceTurn(Face::B),
        num_turns: 1,
    };
    /// Turn the B-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::B2, Move::from_str("B2").unwrap());
    /// ```
    pub const B2: Self = Self {
        kind: MoveKind::FaceTurn(Face::B),
        num_turns: 2,
    };
    /// Turn the B-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::B3, Move::from_str("B'").unwrap());
    /// ```
    pub const B3: Self = Self {
        kind: MoveKind::FaceTurn(Face::B),
        num_turns: 3,
    };

    /* ======= rotations ======= */

    /// Rotate the cube 90 degrees (following the clockwise direction of an R face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::X1, Move::from_str("x").unwrap());
    /// ```
    pub const X1: Self = Self {
        kind: MoveKind::Rotation(Axis::X),
        num_turns: 1,
    };
    /// Rotate the cube 180 degrees (following the direction of an R face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::X2, Move::from_str("x2").unwrap());
    /// ```
    pub const X2: Self = Self {
        kind: MoveKind::Rotation(Axis::X),
        num_turns: 2,
    };
    /// Rotate the cube 90 degrees (following the counterclockwise direction of an R face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::X3, Move::from_str("x'").unwrap());
    /// ```
    pub const X3: Self = Self {
        kind: MoveKind::Rotation(Axis::X),
        num_turns: 3,
    };
    /// Rotate the cube 90 degrees (following the clockwise direction of a U face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::Y1, Move::from_str("y").unwrap());
    /// ```
    pub const Y1: Self = Self {
        kind: MoveKind::Rotation(Axis::Y),
        num_turns: 1,
    };
    /// Rotate the cube 180 degrees (following the direction of a U face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::Y2, Move::from_str("y2").unwrap());
    /// ```
    pub const Y2: Self = Self {
        kind: MoveKind::Rotation(Axis::Y),
        num_turns: 2,
    };
    /// Rotate the cube 90 degrees (following the counterclockwise direction of a U face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::Y3, Move::from_str("y'").unwrap());
    /// ```
    pub const Y3: Self = Self {
        kind: MoveKind::Rotation(Axis::Y),
        num_turns: 3,
    };
    /// Rotate the cube 90 degrees (following the clockwise direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::Z1, Move::from_str("z").unwrap());
    /// ```
    pub const Z1: Self = Self {
        kind: MoveKind::Rotation(Axis::Z),
        num_turns: 1,
    };
    /// Rotate the cube 180 degrees (following the direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::Z2, Move::from_str("z2").unwrap());
    /// ```
    pub const Z2: Self = Self {
        kind: MoveKind::Rotation(Axis::Z),
        num_turns: 2,
    };
    /// Rotate the cube 90 degrees (following the counterclockwise direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::Z3, Move::from_str("z'").unwrap());
    /// ```
    pub const Z3: Self = Self {
        kind: MoveKind::Rotation(Axis::Z),
        num_turns: 3,
    };

    /* ======= slice moves ======= */

    /// Turn the E-slice 90 degrees (following the clockwise direction of a D face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::E1, Move::from_str("E").unwrap());
    /// ```
    pub const E1: Self = Self {
        kind: MoveKind::SliceMove(Slice::E),
        num_turns: 1,
    };
    /// Turn the E-slice 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::E2, Move::from_str("E2").unwrap());
    /// ```
    pub const E2: Self = Self {
        kind: MoveKind::SliceMove(Slice::E),
        num_turns: 2,
    };
    /// Turn the E-slice 90 degrees (following the counterclockwise direction of a D face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::E3, Move::from_str("E'").unwrap());
    /// ```
    pub const E3: Self = Self {
        kind: MoveKind::SliceMove(Slice::E),
        num_turns: 3,
    };
    /// Turn the M-slice 90 degrees (following the clockwise direction of an L face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::M1, Move::from_str("M").unwrap());
    /// ```
    pub const M1: Self = Self {
        kind: MoveKind::SliceMove(Slice::M),
        num_turns: 1,
    };
    /// Turn the M-slice 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::M2, Move::from_str("M2").unwrap());
    /// ```
    pub const M2: Self = Self {
        kind: MoveKind::SliceMove(Slice::M),
        num_turns: 2,
    };
    /// Turn the M-slice 90 degrees (following the counterclockwise direction of an L face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::M3, Move::from_str("M'").unwrap());
    /// ```
    pub const M3: Self = Self {
        kind: MoveKind::SliceMove(Slice::M),
        num_turns: 3,
    };
    /// Turn the S-slice 90 degrees (following the clockwise direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::S1, Move::from_str("S").unwrap());
    /// ```
    pub const S1: Self = Self {
        kind: MoveKind::SliceMove(Slice::S),
        num_turns: 1,
    };
    /// Turn the S-slice 180 degrees.
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::S2, Move::from_str("S2").unwrap());
    /// ```
    pub const S2: Self = Self {
        kind: MoveKind::SliceMove(Slice::S),
        num_turns: 2,
    };
    /// Turn the S-slice 90 degrees (following the counterclockwise direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::rubiksNxNxN::Move, std::str::FromStr};
    /// assert_eq!(Move::S3, Move::from_str("S'").unwrap());
    /// ```
    pub const S3: Self = Self {
        kind: MoveKind::SliceMove(Slice::S),
        num_turns: 3,
    };
}

impl Debug for Move {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        <Self as Display>::fmt(self, f)
    }
}

impl Display for Move {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        Display::fmt(&self.kind, f)?;
        match self.num_turns {
            1 => Ok(()),
            2 => f.write_str("2"),
            3 => f.write_str("'"),
            _ => unreachable!(),
        }
    }
}

impl FromStr for Move {
    type Err = ParseMoveError;

    fn from_str(mut mov: &str) -> Result<Self, Self::Err> {
        let error = || ParseMoveError {
            invalid_move: mov.to_owned(),
        };
        let kind = match mov.as_bytes().first().ok_or_else(error)? {
            /* face turns */
            face @ (b'U' | b'R' | b'F' | b'D' | b'L' | b'B') => {
                let face = match face {
                    b'U' => Face::U,
                    b'R' => Face::R,
                    b'F' => Face::F,
                    b'D' => Face::D,
                    b'L' => Face::L,
                    b'B' => Face::B,
                    _ => unreachable!(),
                };
                if mov.as_bytes().get(1) == Some(&b'w') {
                    mov = &mov[1..];
                    MoveKind::OuterBlockMove {
                        face,
                        num_layers: 2,
                    }
                } else {
                    MoveKind::FaceTurn(face)
                }
            }
            /* outer block moves */
            b'0'..=b'9' => {
                let face_pos = mov.find(['U', 'R', 'F', 'L', 'D', 'B']).ok_or_else(error)?;
                let num_layers = mov[..face_pos].parse().map_err(|_| error())?;
                if num_layers < 2 {
                    return Err(error());
                }
                let face = match mov.as_bytes().get(face_pos).ok_or_else(error)? {
                    b'U' => Face::U,
                    b'R' => Face::R,
                    b'F' => Face::F,
                    b'D' => Face::D,
                    b'L' => Face::L,
                    b'B' => Face::B,
                    _ => {
                        return Err(error());
                    }
                };
                if mov.as_bytes().get(face_pos + 1) != Some(&b'w') {
                    return Err(error());
                }
                mov = &mov[face_pos + 1..];
                MoveKind::OuterBlockMove { face, num_layers }
            }
            /* rotations */
            b'x' => MoveKind::Rotation(Axis::X),
            b'y' => MoveKind::Rotation(Axis::Y),
            b'z' => MoveKind::Rotation(Axis::Z),
            /* slice moves */
            b'E' => MoveKind::SliceMove(Slice::E),
            b'M' => MoveKind::SliceMove(Slice::M),
            b'S' => MoveKind::SliceMove(Slice::S),
            _ => {
                return Err(error());
            }
        };
        let num_turns = match &mov[1..] {
            "" | "1" => 1,
            "2" => 2,
            "'" | "3" => 3,
            _ => {
                return Err(error());
            }
        };
        Ok(Self { kind, num_turns })
    }
}

/// Indicates a failure to create a [`Move`] from a string.
#[derive(Clone, Debug)]
pub struct ParseMoveError {
    invalid_move: String,
}

impl Display for ParseMoveError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "Failed to parse move: \"{}\"", self.invalid_move)
    }
}

impl Error for ParseMoveError {}

/* ============== helper structs ============== */

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum MoveKind {
    // TODO: Combine FaceTurn and OuterBlockMove into one?
    FaceTurn(Face),
    OuterBlockMove { face: Face, num_layers: u16 },
    Rotation(Axis),
    SliceMove(Slice),
}

impl Display for MoveKind {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match *self {
            Self::FaceTurn(face) => Display::fmt(&face, f),
            Self::OuterBlockMove { face, num_layers } => {
                if num_layers == 2 {
                    write!(f, "{face}w")
                } else {
                    write!(f, "{num_layers}{face}w")
                }
            }
            Self::Rotation(axis) => Display::fmt(&axis, f),
            Self::SliceMove(slice) => Display::fmt(&slice, f),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
}

impl Axis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }
}

impl Display for Axis {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum Face {
    U = 0,
    R = 1,
    F = 2,
    D = 3,
    L = 4,
    B = 5,
}

impl Face {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::U => "U",
            Self::R => "R",
            Self::F => "F",
            Self::L => "L",
            Self::D => "D",
            Self::B => "B",
        }
    }
}

impl Display for Face {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum Slice {
    E = 0,
    M = 1,
    S = 2,
}

impl Slice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::E => "E",
            Self::M => "M",
            Self::S => "S",
        }
    }
}

impl Display for Slice {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl ApplyMove<Move> for Rubiks2x2x2 {
    fn try_apply_move_mut(&mut self, mov: Move) -> Result<&mut Self, InvalidMove<Move>> {
        let turn = match mov.kind {
            MoveKind::FaceTurn(face) => match (face, mov.num_turns()) {
                (Face::U, 1) => moves::U1,
                (Face::U, 2) => moves::U2,
                (Face::U, 3) => moves::U3,
                (Face::R, 1) => moves::R1,
                (Face::R, 2) => moves::R2,
                (Face::R, 3) => moves::R3,
                (Face::F, 1) => moves::F1,
                (Face::F, 2) => moves::F2,
                (Face::F, 3) => moves::F3,
                (Face::D, 1) => moves::D1,
                (Face::D, 2) => moves::D2,
                (Face::D, 3) => moves::D3,
                (Face::L, 1) => moves::L1,
                (Face::L, 2) => moves::L2,
                (Face::L, 3) => moves::L3,
                (Face::B, 1) => moves::B1,
                (Face::B, 2) => moves::B2,
                (Face::B, 3) => moves::B3,
                _ => unreachable!(),
            },
            MoveKind::OuterBlockMove { .. } => {
                return Err(InvalidMove::new(mov, "cannot apply wide moves to 2x2x2"));
            }
            MoveKind::SliceMove(_) => {
                return Err(InvalidMove::new(mov, "cannot apply slice moves to 2x2x2"));
            }
            MoveKind::Rotation(axis) => match (axis, mov.num_turns()) {
                (Axis::X, 1) => moves::X1,
                (Axis::X, 2) => moves::X2,
                (Axis::X, 3) => moves::X3,
                (Axis::Y, 1) => moves::Y1,
                (Axis::Y, 2) => moves::Y2,
                (Axis::Y, 3) => moves::Y3,
                (Axis::Z, 1) => moves::Z1,
                (Axis::Z, 2) => moves::Z2,
                (Axis::Z, 3) => moves::Z3,
                _ => unreachable!(),
            },
        };
        *self *= turn;
        Ok(self)
    }
}

impl ApplyMove<Move> for rubiks3x3x3::Edges {
    fn try_apply_move_mut(&mut self, mov: Move) -> Result<&mut Self, InvalidMove<Move>> {
        let turn = match mov.kind {
            MoveKind::FaceTurn(face) => match (face, mov.num_turns()) {
                (Face::U, 1) => Self::U1,
                (Face::U, 2) => Self::U2,
                (Face::U, 3) => Self::U3,
                (Face::R, 1) => Self::R1,
                (Face::R, 2) => Self::R2,
                (Face::R, 3) => Self::R3,
                (Face::F, 1) => Self::F1,
                (Face::F, 2) => Self::F2,
                (Face::F, 3) => Self::F3,
                (Face::D, 1) => Self::D1,
                (Face::D, 2) => Self::D2,
                (Face::D, 3) => Self::D3,
                (Face::L, 1) => Self::L1,
                (Face::L, 2) => Self::L2,
                (Face::L, 3) => Self::L3,
                (Face::B, 1) => Self::B1,
                (Face::B, 2) => Self::B2,
                (Face::B, 3) => Self::B3,
                _ => unreachable!(),
            },
            MoveKind::OuterBlockMove { face, num_layers } => {
                if num_layers != 2 {
                    return Err(InvalidMove::new(
                        mov,
                        "cannot move more than 2 layers on 3x3x3",
                    ));
                }
                debug_assert_eq!(num_layers, 2);
                match (face, mov.num_turns()) {
                    (Face::U, 1) => Self::U1 * Self::E3,
                    (Face::U, 2) => Self::U2 * Self::E2,
                    (Face::U, 3) => Self::U3 * Self::E1,
                    (Face::R, 1) => Self::R1 * Self::M3,
                    (Face::R, 2) => Self::R2 * Self::M2,
                    (Face::R, 3) => Self::R3 * Self::M1,
                    (Face::F, 1) => Self::F1 * Self::S1,
                    (Face::F, 2) => Self::F2 * Self::S2,
                    (Face::F, 3) => Self::F3 * Self::S3,
                    (Face::D, 1) => Self::D1 * Self::E1,
                    (Face::D, 2) => Self::D2 * Self::E2,
                    (Face::D, 3) => Self::D3 * Self::E3,
                    (Face::L, 1) => Self::L1 * Self::M1,
                    (Face::L, 2) => Self::L2 * Self::M2,
                    (Face::L, 3) => Self::L3 * Self::M3,
                    (Face::B, 1) => Self::B1 * Self::S3,
                    (Face::B, 2) => Self::B2 * Self::S2,
                    (Face::B, 3) => Self::B3 * Self::S1,
                    _ => unreachable!(),
                }
            }
            MoveKind::Rotation(axis) => match (axis, mov.num_turns()) {
                (Axis::X, 1) => Self::X1,
                (Axis::X, 2) => Self::X2,
                (Axis::X, 3) => Self::X3,
                (Axis::Y, 1) => Self::Y1,
                (Axis::Y, 2) => Self::Y2,
                (Axis::Y, 3) => Self::Y3,
                (Axis::Z, 1) => Self::Z1,
                (Axis::Z, 2) => Self::Z2,
                (Axis::Z, 3) => Self::Z3,
                _ => unreachable!(),
            },
            MoveKind::SliceMove(slice) => match (slice, mov.num_turns()) {
                (Slice::E, 1) => Self::E1,
                (Slice::E, 2) => Self::E2,
                (Slice::E, 3) => Self::E3,
                (Slice::M, 1) => Self::M1,
                (Slice::M, 2) => Self::M2,
                (Slice::M, 3) => Self::M3,
                (Slice::S, 1) => Self::S1,
                (Slice::S, 2) => Self::S2,
                (Slice::S, 3) => Self::S3,
                _ => unreachable!(),
            },
        };
        *self *= turn;
        Ok(self)
    }
}

impl ApplyMove<Move> for Rubiks3x3x3 {
    // FIXME: This function could be more thoroughly tested (especially wide moves and slice moves)
    fn try_apply_move_mut(&mut self, mov: Move) -> Result<&mut Self, InvalidMove<Move>> {
        self.edges.try_apply_move_mut(mov)?;

        match mov.kind {
            MoveKind::FaceTurn(_) | MoveKind::Rotation(_) => {
                self.corners
                    .try_apply_move_mut(mov)
                    .expect("move is legal, because there was no error when applying it to edges");
            }
            MoveKind::SliceMove(_) => (),
            MoveKind::OuterBlockMove { face, num_layers } => {
                // num_layers should always be 2 here because edges.apply_move will return an
                // error if num_layers is > 2
                debug_assert_eq!(num_layers, 2);
                self.corners
                    .try_apply_move_mut(Move {
                        kind: MoveKind::FaceTurn(face),
                        num_turns: mov.num_turns(),
                    })
                    .expect("move is legal, because there was no error when applying it to edges");
            }
        }

        let rot = match mov.kind {
            MoveKind::FaceTurn(_) => self.centers,
            MoveKind::Rotation(axis) => match (axis, mov.num_turns()) {
                (Axis::X, 1) => CubeSymmetry::X1,
                (Axis::X, 2) => CubeSymmetry::X2,
                (Axis::X, 3) => CubeSymmetry::X3,
                (Axis::Y, 1) => CubeSymmetry::Y1,
                (Axis::Y, 2) => CubeSymmetry::Y2,
                (Axis::Y, 3) => CubeSymmetry::Y3,
                (Axis::Z, 1) => CubeSymmetry::Z1,
                (Axis::Z, 2) => CubeSymmetry::Z2,
                (Axis::Z, 3) => CubeSymmetry::Z3,
                _ => unreachable!(),
            },
            MoveKind::SliceMove(slice) => match (slice, mov.num_turns()) {
                (Slice::E, 1) => CubeSymmetry::Y3,
                (Slice::E, 2) => CubeSymmetry::Y2,
                (Slice::E, 3) => CubeSymmetry::Y1,
                (Slice::M, 1) => CubeSymmetry::X3,
                (Slice::M, 2) => CubeSymmetry::X2,
                (Slice::M, 3) => CubeSymmetry::X1,
                (Slice::S, 1) => CubeSymmetry::Z1,
                (Slice::S, 2) => CubeSymmetry::Z2,
                (Slice::S, 3) => CubeSymmetry::Z3,
                _ => unreachable!(),
            },
            MoveKind::OuterBlockMove { face, num_layers } => {
                // num_layers should always be 2 here because edges.apply_move will return an
                // error if num_layers is > 2
                debug_assert_eq!(num_layers, 2);
                match (face, mov.num_turns()) {
                    (Face::U, 1) | (Face::D, 3) => CubeSymmetry::Y1,
                    (Face::U | Face::D, 2) => CubeSymmetry::Y2,
                    (Face::U, 3) | (Face::D, 1) => CubeSymmetry::Y3,
                    (Face::R, 1) | (Face::L, 3) => CubeSymmetry::X1,
                    (Face::R | Face::L, 2) => CubeSymmetry::X2,
                    (Face::R, 3) | (Face::L, 1) => CubeSymmetry::X3,
                    (Face::F, 1) | (Face::B, 3) => CubeSymmetry::Z1,
                    (Face::F | Face::B, 2) => CubeSymmetry::Z2,
                    (Face::F, 3) | (Face::B, 1) => CubeSymmetry::Z3,
                    _ => unreachable!(),
                }
            }
        };
        self.centers *= rot;

        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conjugate_rotation() {
        let rotations = [
            (Move::X1, CubeSymmetry::X1),
            (Move::X2, CubeSymmetry::X2),
            (Move::X3, CubeSymmetry::X3),
            (Move::Y1, CubeSymmetry::Y1),
            (Move::Y2, CubeSymmetry::Y2),
            (Move::Y3, CubeSymmetry::Y3),
            (Move::Z1, CubeSymmetry::Z1),
            (Move::Z2, CubeSymmetry::Z2),
            (Move::Z3, CubeSymmetry::Z3),
        ];

        for (conjugand_move, conjugand_sym) in &rotations {
            for (_, conjugator_sym) in &rotations {
                let conjugate_move = conjugand_move.symmetry_conjugate(*conjugator_sym);
                let conjugate_sym = rotations
                    .iter()
                    .find(|(mov, _)| *mov == conjugate_move)
                    .unwrap()
                    .1;
                let expected_conjugate_sym =
                    conjugator_sym.inverse() * *conjugand_sym * *conjugator_sym;
                assert_eq!(conjugate_sym, expected_conjugate_sym);
            }
        }
    }

    #[test]
    fn face_turn_to_string() {
        assert_eq!(Move::U1.to_string(), "U");
        assert_eq!(Move::R1.to_string(), "R");
        assert_eq!(Move::F2.to_string(), "F2");
        assert_eq!(Move::L2.to_string(), "L2");
        assert_eq!(Move::D3.to_string(), "D'");
        assert_eq!(Move::B3.to_string(), "B'");
    }

    #[test]
    fn slice_move_to_string() {
        assert_eq!(Move::E1.to_string(), "E");
        assert_eq!(Move::E2.to_string(), "E2");
        assert_eq!(Move::E3.to_string(), "E'");
        assert_eq!(Move::M1.to_string(), "M");
        assert_eq!(Move::M2.to_string(), "M2");
        assert_eq!(Move::M3.to_string(), "M'");
        assert_eq!(Move::S1.to_string(), "S");
        assert_eq!(Move::S2.to_string(), "S2");
        assert_eq!(Move::S3.to_string(), "S'");
    }

    #[test]
    fn rotation_to_string() {
        assert_eq!(Move::X1.to_string(), "x");
        assert_eq!(Move::X2.to_string(), "x2");
        assert_eq!(Move::X3.to_string(), "x'");
        assert_eq!(Move::Y1.to_string(), "y");
        assert_eq!(Move::Y2.to_string(), "y2");
        assert_eq!(Move::Y3.to_string(), "y'");
        assert_eq!(Move::Z1.to_string(), "z");
        assert_eq!(Move::Z2.to_string(), "z2");
        assert_eq!(Move::Z3.to_string(), "z'");
    }

    #[test]
    fn wide_move_to_string() {
        assert_eq!(Move::from_str("Uw").unwrap().to_string(), "Uw");
        assert_eq!(Move::from_str("Rw1").unwrap().to_string(), "Rw");
        assert_eq!(Move::from_str("Fw2").unwrap().to_string(), "Fw2");
        assert_eq!(Move::from_str("Dw2").unwrap().to_string(), "Dw2");
        assert_eq!(Move::from_str("Lw3").unwrap().to_string(), "Lw'");
        assert_eq!(Move::from_str("Bw'").unwrap().to_string(), "Bw'");

        assert_eq!(Move::from_str("2Uw'").unwrap().to_string(), "Uw'");
        assert_eq!(Move::from_str("3Rw2").unwrap().to_string(), "3Rw2");
        assert_eq!(Move::from_str("4Fw").unwrap().to_string(), "4Fw");
        assert_eq!(Move::from_str("7Dw1").unwrap().to_string(), "7Dw");
        assert_eq!(Move::from_str("12345Lw3").unwrap().to_string(), "12345Lw'");
        assert_eq!(Move::from_str("2Bw2").unwrap().to_string(), "Bw2");
    }

    mod from_str {
        use super::*;

        #[test]
        fn all_move_constants() {
            /* ======= face turns ======= */

            assert_eq!(Move::from_str("U").unwrap(), Move::U1);
            assert_eq!(Move::from_str("R").unwrap(), Move::R1);
            assert_eq!(Move::from_str("F").unwrap(), Move::F1);
            assert_eq!(Move::from_str("L").unwrap(), Move::L1);
            assert_eq!(Move::from_str("D").unwrap(), Move::D1);
            assert_eq!(Move::from_str("B").unwrap(), Move::B1);

            assert_eq!(Move::from_str("U1").unwrap(), Move::U1);
            assert_eq!(Move::from_str("R1").unwrap(), Move::R1);
            assert_eq!(Move::from_str("F1").unwrap(), Move::F1);
            assert_eq!(Move::from_str("L1").unwrap(), Move::L1);
            assert_eq!(Move::from_str("D1").unwrap(), Move::D1);
            assert_eq!(Move::from_str("B1").unwrap(), Move::B1);

            assert_eq!(Move::from_str("U2").unwrap(), Move::U2);
            assert_eq!(Move::from_str("R2").unwrap(), Move::R2);
            assert_eq!(Move::from_str("F2").unwrap(), Move::F2);
            assert_eq!(Move::from_str("L2").unwrap(), Move::L2);
            assert_eq!(Move::from_str("D2").unwrap(), Move::D2);
            assert_eq!(Move::from_str("B2").unwrap(), Move::B2);

            assert_eq!(Move::from_str("U'").unwrap(), Move::U3);
            assert_eq!(Move::from_str("R'").unwrap(), Move::R3);
            assert_eq!(Move::from_str("F'").unwrap(), Move::F3);
            assert_eq!(Move::from_str("L'").unwrap(), Move::L3);
            assert_eq!(Move::from_str("D'").unwrap(), Move::D3);
            assert_eq!(Move::from_str("B'").unwrap(), Move::B3);

            assert_eq!(Move::from_str("U3").unwrap(), Move::U3);
            assert_eq!(Move::from_str("R3").unwrap(), Move::R3);
            assert_eq!(Move::from_str("F3").unwrap(), Move::F3);
            assert_eq!(Move::from_str("L3").unwrap(), Move::L3);
            assert_eq!(Move::from_str("D3").unwrap(), Move::D3);
            assert_eq!(Move::from_str("B3").unwrap(), Move::B3);

            /* ======= slice moves ======= */

            assert_eq!(Move::from_str("E").unwrap(), Move::E1);
            assert_eq!(Move::from_str("M").unwrap(), Move::M1);
            assert_eq!(Move::from_str("S").unwrap(), Move::S1);

            assert_eq!(Move::from_str("E1").unwrap(), Move::E1);
            assert_eq!(Move::from_str("M1").unwrap(), Move::M1);
            assert_eq!(Move::from_str("S1").unwrap(), Move::S1);

            assert_eq!(Move::from_str("E2").unwrap(), Move::E2);
            assert_eq!(Move::from_str("M2").unwrap(), Move::M2);
            assert_eq!(Move::from_str("S2").unwrap(), Move::S2);

            assert_eq!(Move::from_str("E'").unwrap(), Move::E3);
            assert_eq!(Move::from_str("M'").unwrap(), Move::M3);
            assert_eq!(Move::from_str("S'").unwrap(), Move::S3);

            assert_eq!(Move::from_str("E3").unwrap(), Move::E3);
            assert_eq!(Move::from_str("M3").unwrap(), Move::M3);
            assert_eq!(Move::from_str("S3").unwrap(), Move::S3);
        }

        #[test]
        fn lowercase_moves_not_supported() {
            assert!(Move::from_str("u").is_err());
            assert!(Move::from_str("r").is_err());
            assert!(Move::from_str("f").is_err());
            assert!(Move::from_str("d").is_err());
            assert!(Move::from_str("l").is_err());
            assert!(Move::from_str("b").is_err());
        }

        #[test]
        fn wide_move_max_num_layers() {
            assert!(Move::from_str("65535Fw").is_ok());
            assert!(Move::from_str("65536Fw").is_err());
        }

        #[test]
        fn invalid_wide_move() {
            assert!(Move::from_str("-1Bw2").is_err());
            assert!(Move::from_str("0Bw'").is_err());
            assert!(Move::from_str("1Lw2").is_err());
            assert!(Move::from_str("65536Uw'").is_err());
        }

        #[test]
        fn empty_string() {
            assert!(Move::from_str("").is_err());
        }

        #[test]
        fn whitespace() {
            assert!(Move::from_str(" ").is_err());
            assert!(Move::from_str("\t").is_err());
            assert!(Move::from_str("\n").is_err());

            assert!(Move::from_str("R ").is_err());
            assert!(Move::from_str("D'\t").is_err());
            assert!(Move::from_str("\nB").is_err());
        }

        #[test]
        fn zero_turns() {
            assert!(Move::from_str("R0").is_err());
            assert!(Move::from_str("U0").is_err());
            assert!(Move::from_str("F0").is_err());
            assert!(Move::from_str("L0").is_err());
            assert!(Move::from_str("D0").is_err());
            assert!(Move::from_str("B0").is_err());
        }

        #[test]
        fn more_than_3_turns() {
            assert!(Move::from_str("R256").is_err());
            assert!(Move::from_str("U7").is_err());
            assert!(Move::from_str("F4").is_err());
            assert!(Move::from_str("L4").is_err());
            assert!(Move::from_str("D8").is_err());
            assert!(Move::from_str("B5").is_err());
        }
    }
}
