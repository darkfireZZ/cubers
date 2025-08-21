use crate::rubiksNxNxN::{Move, MoveKind};

// TODO: This module should be named differently from the modules that contain 3x3x3 moves and
// 2x2x2 moves to avoid confusion.

/// U
pub const U1: Move = Move::new(MoveKind::U, 1);
/// U2
pub const U2: Move = Move::new(MoveKind::U, 2);
/// U'
pub const U3: Move = Move::new(MoveKind::U, 3);
/// R
pub const R1: Move = Move::new(MoveKind::R, 1);
/// R2
pub const R2: Move = Move::new(MoveKind::R, 2);
/// R'
pub const R3: Move = Move::new(MoveKind::R, 3);
/// F
pub const F1: Move = Move::new(MoveKind::F, 1);
/// F2
pub const F2: Move = Move::new(MoveKind::F, 2);
/// F'
pub const F3: Move = Move::new(MoveKind::F, 3);
/// D
pub const D1: Move = Move::new(MoveKind::D, 1);
/// D2
pub const D2: Move = Move::new(MoveKind::D, 2);
/// D'
pub const D3: Move = Move::new(MoveKind::D, 3);
/// L
pub const L1: Move = Move::new(MoveKind::L, 1);
/// L2
pub const L2: Move = Move::new(MoveKind::L, 2);
/// L'
pub const L3: Move = Move::new(MoveKind::L, 3);
/// B
pub const B1: Move = Move::new(MoveKind::B, 1);
/// B2
pub const B2: Move = Move::new(MoveKind::B, 2);
/// B'
pub const B3: Move = Move::new(MoveKind::B, 3);

/// E
pub const E1: Move = Move::new(MoveKind::E, 1);
/// E2
pub const E2: Move = Move::new(MoveKind::E, 2);
/// E'
pub const E3: Move = Move::new(MoveKind::E, 3);
/// M
pub const M1: Move = Move::new(MoveKind::M, 1);
/// M2
pub const M2: Move = Move::new(MoveKind::M, 2);
/// M'
pub const M3: Move = Move::new(MoveKind::M, 3);
/// S
pub const S1: Move = Move::new(MoveKind::S, 1);
/// S2
pub const S2: Move = Move::new(MoveKind::S, 2);
/// S'
pub const S3: Move = Move::new(MoveKind::S, 3);

/// x
pub const X1: Move = Move::new(MoveKind::X, 1);
/// x2
pub const X2: Move = Move::new(MoveKind::X, 2);
/// x'
pub const X3: Move = Move::new(MoveKind::X, 3);
/// y
pub const Y1: Move = Move::new(MoveKind::Y, 1);
/// y2
pub const Y2: Move = Move::new(MoveKind::Y, 2);
/// y'
pub const Y3: Move = Move::new(MoveKind::Y, 3);
/// z
pub const Z1: Move = Move::new(MoveKind::Z, 1);
/// z2
pub const Z2: Move = Move::new(MoveKind::Z, 2);
/// z'
pub const Z3: Move = Move::new(MoveKind::Z, 3);
