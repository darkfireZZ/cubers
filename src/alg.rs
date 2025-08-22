//! Unified interface for moves and sequences of moves ("algs") on different puzzles.

// TODO: Extend module documentation

mod apply_move;
pub use apply_move::ApplyMove;

mod invalid_move;
pub use invalid_move::InvalidMove;

mod mov;
pub use mov::{Move, ParseMoveError};

mod move_kind;
pub use move_kind::MoveKind;
