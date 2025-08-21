use {
    crate::alg::{Move, MoveKind},
    std::fmt::{self, Debug, Display, Formatter},
};

/// Represents an invalid move for a puzzle.
///
/// This error type stores both the move that failed and a human-readable reason.
/// It is generic over the move type, allowing it to be reused across different puzzles and move
/// representations.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct InvalidMove<M: MoveKind> {
    mov: Move<M>,
    reason: &'static str,
}

impl<M: MoveKind> InvalidMove<M> {
    /// Create a new [`InvalidMove`].
    pub fn new(mov: Move<M>, reason: &'static str) -> Self {
        Self { mov, reason }
    }

    /// Get the move that failed.
    pub fn mov(&self) -> Move<M> {
        self.mov
    }

    /// Get the reason the move failed.
    pub fn reason(&self) -> &'static str {
        self.reason
    }
}

impl<M: Display + MoveKind> Display for InvalidMove<M> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "invalid move: {} ({})", &self.mov, self.reason)
    }
}

impl<M: Debug + Display + MoveKind> std::error::Error for InvalidMove<M> {}
