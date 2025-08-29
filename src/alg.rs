//! Unified interface for moves and sequences of moves ("algs") on different puzzles.

// TODO: Extend module documentation

use std::borrow::Borrow;

mod alg;
pub use alg::{Alg, IntoIter, Iter};

mod apply_move;
pub use apply_move::ApplyMove;

mod invalid_move;
pub use invalid_move::InvalidMove;

mod mov;
pub use mov::Move;

mod move_kind;
pub use move_kind::MoveKind;

mod parse_alg_error;
pub use parse_alg_error::ParseAlgError;

/// Inverts a sequence of moves.
///
/// This function is written in a very general way for convenience.
/// If you care about performance, you should probably invert the alg yourself, allowing you to
/// make use of the concrete representation of your alg (making use of [`DoubleEndedIterator`] for
/// example).
///
/// # Examples
///
/// ```
/// use cubers::{alg, rubiksNxNxN::moves};
///
/// let alg = [moves::R3, moves::F1, moves::R1, moves::F3];
/// let inv = [moves::F1, moves::R3, moves::F3, moves::R1];
///
/// assert_eq!(&alg::inverse(&alg).collect::<Vec<_>>(), &inv);
/// ```
pub fn inverse<I, K, M>(alg: I) -> impl Iterator<Item = Move<K>>
where
    I: IntoIterator<Item = M>,
    K: MoveKind,
    M: Borrow<Move<K>>,
{
    let moves: Vec<_> = alg.into_iter().map(|mov| mov.borrow().inverse()).collect();
    moves.into_iter().rev()
}
