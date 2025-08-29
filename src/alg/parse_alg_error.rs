use std::fmt::{self, Display, Formatter};

// FIXME: It would be useful to have a bunch of helper methods that help with displaying the exact
//        position where the error occurred.
//        Currently, the user only gets the byte offset.
//        Having higher-level abstractions would be handy.

/// Error returned when parsing an [`Alg`](crate::alg::Alg) or [`Move`](crate::alg::Move) fails.
///
/// [`ParseAlgError`] provides the input `alg` that produced the error, a human-readable message
/// describing the problem, and an offset pointing into the input string where the parser detected
/// the error.
///
/// ## Examples
///
/// ```
/// # use cubers::{alg::{Alg, ParseAlgError}, rubiksNxNxN};
/// let err = Alg::<rubiksNxNxN::MoveKind>::parse("R T R'").unwrap_err();
/// assert_eq!(err.alg(), "R T R'");
/// assert_eq!(err.message(), "expected move, found 'T'");
/// assert_eq!(err.offset(), 2);
/// ```
#[derive(Clone, Debug)]
pub struct ParseAlgError {
    /// The invalid algorithm string
    alg: String,
    /// Byte offset into `alg` where the error originates from.
    offset: usize,
    /// Human-readable error message.
    msg: String,
}

impl ParseAlgError {
    /// Create a new `ParseAlgError`.
    ///
    /// # Panics
    ///
    /// Panics if `offset` is greater than `alg.len()` or not on a valid UTF-8 character boundary.
    pub(super) fn new(alg: String, offset: usize, msg: String) -> Self {
        assert!(
            (offset <= alg.len()),
            "offset {offset} out of bounds (alg.len() = {})",
            alg.len()
        );
        assert!(
            alg.is_char_boundary(offset),
            "offset {offset} is not on a UTF-8 character boundary"
        );
        Self { alg, offset, msg }
    }

    /// Get the invalid alg string slice.
    #[must_use]
    pub fn alg(&self) -> &str {
        &self.alg
    }

    /// Get the error message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.msg
    }

    /// Get the offset into the alg string where the error originated.
    #[must_use]
    pub fn offset(&self) -> usize {
        self.offset
    }
}

impl Display for ParseAlgError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&self.msg)
    }
}

impl std::error::Error for ParseAlgError {}
