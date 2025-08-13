//! Contains [`ApplyMoveError`].

use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

/// Indicates a failure to apply a move to a puzzle.
#[derive(Clone, Debug)]
pub struct ApplyMoveError {
    /// Error kind.
    kind: ApplyMoveErrorKind,
    /// Error message
    msg: Option<String>,
}

impl ApplyMoveError {
    /// Create an [`ApplyMoveError`].
    ///
    /// You may want to use [`Self::with_message`] instead.
    #[must_use]
    pub fn new(kind: ApplyMoveErrorKind) -> Self {
        Self { kind, msg: None }
    }

    /// Create an [`ApplyMoveError`] and overwrite the default error message.
    #[must_use]
    pub fn with_message<M: Into<String>>(kind: ApplyMoveErrorKind, msg: M) -> Self {
        Self {
            kind,
            msg: Some(msg.into()),
        }
    }

    /// Returns the corresponding [`ApplyMoveErrorKind`] for this error.
    #[must_use]
    pub fn kind(&self) -> ApplyMoveErrorKind {
        self.kind
    }
}

impl Display for ApplyMoveError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let msg = match (self.msg.as_ref(), self.kind) {
            (Some(msg), _) => msg,
            (None, ApplyMoveErrorKind::NotCompatible) => "Move is not compatible with the puzzle",
            (None, ApplyMoveErrorKind::NotSupported) => {
                "Move is not supported by the implementation of the puzzle"
            }
            (None, ApplyMoveErrorKind::Other) => "Failed to apply move",
        };
        f.write_str(msg)
    }
}

impl Error for ApplyMoveError {}

/// Provides different categories of [`ApplyMoveError`]s.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApplyMoveErrorKind {
    /// The move is fundamentally incompatible with the puzzle.
    ///
    /// For instance, this error could be returned if a slice move (e.g. `"M2"`) is applied to a
    /// 2x2x2 Rubik's Cube.
    NotCompatible,
    /// The move is not supported by the implementation of the puzzle.
    ///
    /// For instance, this error could be returned if a wide move (e.g. `"Rw2"`) is applied to a
    /// 3x3x3 Rubik's Cube, but the implementation of the puzzle does not support wide moves.
    NotSupported,
    /// An error of some other kind occurred.
    ///
    /// Implementations that return errors of this kind should document under what circumstances
    /// that happens.
    Other,
}
