//! Functionality that applies to general N×N×N cubes.

use {
    crate::{
        groups::CubeSymmetry,
        rubiks3x3x3::{self, Rubiks3x3x3},
    },
    move_kind::{Face, MoveKindInternal},
};

/// [`Move`](crate::alg::Move) constants for N×N×N cubes.
pub mod moves;

mod alg;
pub use alg::Alg;

mod move_kind;
pub use move_kind::{MoveKind, ParseMoveKindError};

/// Type alias for a move on a general N×N×N cube.
pub type Move = crate::alg::Move<MoveKind>;

/// Converts a [`CubeSymmetry`] to a [`Move`] that represents a rotation.
///
/// # Panics
///
/// Panics if the given [`CubeSymmetry`] cannot be represented as a [`Move`].
const fn rotation_from_cube_symmetry(rotation: CubeSymmetry) -> Move {
    match rotation {
        CubeSymmetry::X1 => Move::new(MoveKind::X, 1),
        CubeSymmetry::X2 => Move::new(MoveKind::X, 2),
        CubeSymmetry::X3 => Move::new(MoveKind::X, -1),
        CubeSymmetry::Y1 => Move::new(MoveKind::Y, 1),
        CubeSymmetry::Y2 => Move::new(MoveKind::Y, 2),
        CubeSymmetry::Y3 => Move::new(MoveKind::Y, -1),
        CubeSymmetry::Z1 => Move::new(MoveKind::Z, 1),
        CubeSymmetry::Z2 => Move::new(MoveKind::Z, 2),
        CubeSymmetry::Z3 => Move::new(MoveKind::Z, -1),
        _ => panic!("not a basic rotation"),
    }
}

/// Converts a [`CubeSymmetry`] to the slice move that has the same effect on the centers.
///
/// # Panics
///
/// Panics if the given [`CubeSymmetry`] has no corresponding slice [`Move`].
const fn slice_move_from_cube_symmetry(rotation: CubeSymmetry) -> Move {
    match rotation {
        CubeSymmetry::X1 => Move::new(MoveKind::M, -1),
        CubeSymmetry::X2 => Move::new(MoveKind::M, 2),
        CubeSymmetry::X3 => Move::new(MoveKind::M, 1),
        CubeSymmetry::Y1 => Move::new(MoveKind::E, -1),
        CubeSymmetry::Y2 => Move::new(MoveKind::E, 2),
        CubeSymmetry::Y3 => Move::new(MoveKind::E, 1),
        CubeSymmetry::Z1 => Move::new(MoveKind::S, 1),
        CubeSymmetry::Z2 => Move::new(MoveKind::S, 2),
        CubeSymmetry::Z3 => Move::new(MoveKind::S, -1),
        _ => panic!("not a basic rotation"),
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
/// # use cubers::{rubiksNxNxN::{self, moves, Move}, groups::CubeSymmetry};
/// // This is essentially just "rotating" the move
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::U1, CubeSymmetry::Z1), moves::R1);
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::F2, CubeSymmetry::X2), moves::B2);
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::D3, CubeSymmetry::Y3), moves::D3);
///
/// // The identity symmetry leaves the moves unchanged
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::D3, CubeSymmetry::IDENTITY), moves::D3);
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::L2, CubeSymmetry::IDENTITY), moves::L2);
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::U3, CubeSymmetry::IDENTITY), moves::U3);
///
/// // The point reflection reflects the moves through the center of the cube
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::R1, CubeSymmetry::POINT_REFLECTION), moves::L3);
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::F2, CubeSymmetry::POINT_REFLECTION), moves::B2);
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::D3, CubeSymmetry::POINT_REFLECTION), moves::U1);
///
/// // All of this of course also works for rotations, slice moves and wide moves.
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::X1, CubeSymmetry::Z3), moves::Y1);
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(moves::M3, CubeSymmetry::Y3), moves::S3);
/// let dw: Move = "2Dw3".parse().unwrap();
/// let uw: Move = "2Uw3".parse().unwrap();
/// assert_eq!(rubiksNxNxN::symmetry_conjugate_move(dw, CubeSymmetry::X2), uw);
/// ```
#[must_use]
pub fn symmetry_conjugate_move(mov: Move, sym: CubeSymmetry) -> Move {
    match mov.kind().inner {
        MoveKindInternal::FaceTurn(face) => {
            let kind = MoveKind {
                inner: MoveKindInternal::FaceTurn(
                    CONJ_FACE[(sym.to_index() as usize) * 6 + (face as usize)],
                ),
            };
            let res = Move::new(kind, mov.turns());
            if sym.is_orientation_preserving() {
                res
            } else {
                res.inverse()
            }
        }
        MoveKindInternal::OuterBlockMove { face, num_layers } => {
            let kind = MoveKind {
                inner: MoveKindInternal::OuterBlockMove {
                    face: CONJ_FACE[(sym.to_index() as usize) * 6 + (face as usize)],
                    num_layers,
                },
            };
            let res = Move::new(kind, mov.turns());
            if sym.is_orientation_preserving() {
                res
            } else {
                res.inverse()
            }
        }
        MoveKindInternal::Rotation(axis) => {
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
            #[allow(clippy::cast_sign_loss)]
            let turns_idx = mov.turns().rem_euclid(4) as usize - 1;
            let rot_sym = CUBE_SYM_FROM_ROT[(axis as usize) * 3 + turns_idx];
            let res_sym = sym.inverse() * rot_sym * sym;
            rotation_from_cube_symmetry(res_sym)
        }
        MoveKindInternal::SliceTurn(slice) => {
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
            #[allow(clippy::cast_sign_loss)]
            let turns_idx = mov.turns().rem_euclid(4) as usize - 1;
            let rot_sym = CUBE_SYM_FROM_SLICE[(slice as usize) * 3 + turns_idx];
            let res_sym = sym.inverse() * rot_sym * sym;
            slice_move_from_cube_symmetry(res_sym)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conjugate_rotation() {
        let rotations = [
            (Move::new(MoveKind::X, 1), CubeSymmetry::X1),
            (Move::new(MoveKind::X, 2), CubeSymmetry::X2),
            (Move::new(MoveKind::X, 3), CubeSymmetry::X3),
            (Move::new(MoveKind::Y, 1), CubeSymmetry::Y1),
            (Move::new(MoveKind::Y, 2), CubeSymmetry::Y2),
            (Move::new(MoveKind::Y, 3), CubeSymmetry::Y3),
            (Move::new(MoveKind::Z, 1), CubeSymmetry::Z1),
            (Move::new(MoveKind::Z, 2), CubeSymmetry::Z2),
            (Move::new(MoveKind::Z, 3), CubeSymmetry::Z3),
        ];

        for (conjugand_move, conjugand_sym) in &rotations {
            for (_, conjugator_sym) in &rotations {
                let conjugate_move = symmetry_conjugate_move(*conjugand_move, *conjugator_sym);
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
}
