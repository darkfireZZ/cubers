use std::fmt::{self, Display, Formatter};

/// The parity of a permutations.
///
/// Returned by [`Permutation::parity`](crate::groups::Permutation::parity).
/// See the documentation of that function for more information.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Parity {
    /// Even parity
    Even,
    /// Odd parity
    Odd,
}

impl Display for Parity {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Even => "even",
            Self::Odd => "odd",
        })
    }
}
