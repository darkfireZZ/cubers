//! Moves and algs (algorithms)
//!
//! This module mainly contains the [`Alg`] struct which represents sequences of moves that can be
//! applied to any N×N×N Rubik's Cube.

use {
    crate::{
        alg::ParseMoveError,
        groups::CubeSymmetry,
        rubiksNxNxN::{self, Move, MoveKind},
    },
    std::{
        error::Error,
        fmt::{self, Debug, Display, Formatter},
        iter::FusedIterator,
        slice,
        str::FromStr,
        vec,
    },
};

/// A sequence of [`Move`]s.
///
/// An [`Alg`] can be created from a string containing a sequence of moves.
/// Refer to the documentation of [`Move`] for the notation.
/// ```
/// use {cubers::rubiksNxNxN::Alg, std::str::FromStr};
/// // Here is a simple T Perm:
/// assert!(Alg::from_str("R U R' U' R' F R2 U' R' U' R U R' F'").is_ok());
/// // We can also represent more general algs such as the 4x4x4 OLL parity algorithm:
/// assert!(Alg::from_str("Rw U2 x Rw U2 Rw U2 Rw' U2 Lw U2 Rw' U2 Rw U2 Rw' U2 Rw'").is_ok());
/// // And an alg may use tabs and newlines as separators instead of spaces.
/// assert!(Alg::from_str("R\nU\tR'\nU'\t").is_ok());
/// ```
///
/// And of course, we can also apply algs to puzzles:
/// ```
/// use cubers::{rubiksNxNxN::Alg, alg::ApplyMove, rubiks2x2x2::Rubiks2x2x2};
/// let alg = "R F U' R2 U F' R U F2 R2".parse::<Alg>().expect("valid alg");
/// let cube_in_a_cube = Rubiks2x2x2::from_alg(alg);
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Alg {
    moves: Vec<Move>,
}

impl Alg {
    /// Create an [`Alg`] from a sequence of moves.
    ///
    /// # Examples
    ///
    /// The following are equivalent:
    /// ```
    /// # use {cubers::rubiksNxNxN::{Alg, moves}, std::str::FromStr};
    /// let sexy0 = Alg::from_moves([moves::R1, moves::U1, moves::R3, moves::U3]);
    /// let sexy1 = Alg::from_str("R U R' U'").unwrap();
    /// ```
    pub fn from_moves<I: IntoIterator<Item = Move>>(moves: I) -> Self {
        Self {
            moves: moves.into_iter().collect(),
        }
    }

    /// The empty [`Alg`].
    ///
    /// The empty alg is the one that consists of 0 moves.
    /// ```
    /// # use cubers::rubiksNxNxN::Alg;
    /// assert_eq!(Alg::EMPTY.len(), 0);
    /// ```
    pub const EMPTY: Alg = Self { moves: Vec::new() };

    /// Returns the inverse of this [`Alg`].
    ///
    /// Reverses the sequence of moves in the [`Alg`] as well as each move in the [`Alg`]
    /// individually.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::rubiksNxNxN::Alg;
    /// let sune: Alg = "R U R' U R U2 R'".parse().unwrap();
    /// let antisune = "R U2 R' U' R U' R'".parse().unwrap();
    ///
    /// assert_eq!(sune.inverse(), antisune);
    /// assert_eq!(antisune.inverse(), sune);
    /// ```
    #[must_use]
    pub fn inverse(&self) -> Self {
        Self {
            moves: self
                .moves
                .iter()
                .rev()
                .copied()
                .map(Move::inverse)
                .collect(),
        }
    }

    /// Conjugates this [`Alg`] by a cube symmetry `sym^(-1) * move * sym`.
    ///
    /// Applies [`rubiksNxNxN::symmetry_conjugate_move`] to each move in the [`Alg`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::{rubiksNxNxN::Alg, groups::CubeSymmetry};
    /// // Sune algorithm
    /// let mut alg: Alg = "R U R' U R U2 R'".parse().unwrap();
    /// alg.symmetry_conjugate(CubeSymmetry::XY_PLANE_REFLECTION);
    /// let back_sune: Alg = "R' U' R U' R' U2 R".parse().unwrap();
    /// assert_eq!(alg, back_sune);
    /// ```
    pub fn symmetry_conjugate(&mut self, sym: CubeSymmetry) {
        for mov in &mut self.moves {
            *mov = rubiksNxNxN::symmetry_conjugate_move(*mov, sym);
        }
    }

    /// Gets an iterator over the moves.
    #[must_use]
    pub fn iter(&self) -> Iter<'_> {
        self.into_iter()
    }

    /// Returns the number of moves in the [`Alg`].
    #[expect(
        clippy::len_without_is_empty,
        reason = "is_empty is not very useful for an alg"
    )]
    #[must_use]
    pub fn len(&self) -> usize {
        self.moves.len()
    }
}

impl Default for Alg {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Display for Alg {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        for (idx, mov) in self.moves.iter().enumerate() {
            if idx != 0 {
                write!(f, " ")?;
            }
            write!(f, "{mov}")?;
        }
        Ok(())
    }
}

impl FromStr for Alg {
    type Err = ParseAlgError;

    fn from_str(alg: &str) -> Result<Self, Self::Err> {
        let moves = alg
            .split_ascii_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|err| ParseAlgError { inner: err })?;
        Ok(Self { moves })
    }
}

/// Indicates a failure to parse an [`Alg`] from a string.
#[derive(Clone, Debug)]
pub struct ParseAlgError {
    inner: ParseMoveError<MoveKind>,
}

impl Display for ParseAlgError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        Display::fmt(&self.inner, f)
    }
}

impl Error for ParseAlgError {}

/* ============== iterator implementations ============== */

impl IntoIterator for Alg {
    type Item = Move;
    type IntoIter = IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            inner: self.moves.into_iter(),
        }
    }
}

/// An iterator that moves out of an [`Alg`].
///
/// This struct is created by [`Alg::into_iter`].
#[derive(Clone, Debug)]
pub struct IntoIter {
    inner: vec::IntoIter<Move>,
}

impl FusedIterator for IntoIter {}

impl Iterator for IntoIter {
    type Item = Move;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }
}

impl<'a> IntoIterator for &'a Alg {
    type Item = Move;
    type IntoIter = Iter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        Iter {
            inner: self.moves.iter(),
        }
    }
}

/// Immutable [`Alg`] iterator.
#[derive(Clone, Debug)]
pub struct Iter<'a> {
    inner: slice::Iter<'a, Move>,
}

impl FusedIterator for Iter<'_> {}

impl Iterator for Iter<'_> {
    type Item = Move;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_alg() {
        assert_eq!(Alg::EMPTY, Alg::default());
        assert_eq!(Alg::EMPTY, Alg::from_str("").unwrap());

        let moves_ref = Alg::EMPTY.iter().collect::<Vec<_>>();
        assert!(moves_ref.is_empty());
        let moves_owned = Alg::EMPTY.into_iter().collect::<Vec<_>>();
        assert!(moves_owned.is_empty());
    }

    #[test]
    fn inverse_empty_alg() {
        assert_eq!(Alg::EMPTY, Alg::EMPTY.inverse());
    }

    #[test]
    fn whitespace_is_empty_alg() {
        let whitespace_alg = Alg::from_str("\t \r \n  ").unwrap();
        assert_eq!(whitespace_alg, Alg::EMPTY);
    }

    #[test]
    fn tabs_are_whitespace() {
        let alg_blanks = Alg::from_str("R1 U1 R3 F3 R1 U1 R3 U3 R3 F1 R2 U3 R3").unwrap();
        let alg_tabs = Alg::from_str("R\tU\tR'\tF'\tR\tU\tR'\tU'\tR'\tF\tR2\tU'\tR'").unwrap();
        assert_eq!(alg_blanks, alg_tabs);
    }

    #[test]
    fn newlines_are_whitespace() {
        let alg_blanks = Alg::from_str("R1 U1 R3 F3 R1 U1 R3 U3 R3 F1 R2 U3 R3").unwrap();
        let alg_newlines = Alg::from_str("R\nU\nR'\nF'\nR\nU\nR'\nU'\nR'\nF\nR2\nU'\nR'").unwrap();
        assert_eq!(alg_blanks, alg_newlines);
    }

    #[test]
    fn carriage_returns_are_whitespace() {
        let alg_blanks = Alg::from_str("R1 U1 R3 F3 R1 U1 R3 U3 R3 F1 R2 U3 R3").unwrap();
        let alg_cr = Alg::from_str("R\rU\rR'\rF'\rR\rU\rR'\rU'\rR'\rF\rR2\rU'\rR'").unwrap();
        assert_eq!(alg_blanks, alg_cr);
    }

    #[test]
    fn crlfs_are_whitespace() {
        let alg_blanks = Alg::from_str("R1 U1 R3 F3 R1 U1 R3 U3 R3 F1 R2 U3 R3").unwrap();
        let alg_crlf =
            Alg::from_str("R\r\nU\r\nR'\r\nF'\r\nR\r\nU\r\nR'\r\nU'\r\nR'\r\nF\r\nR2\r\nU'\r\nR'")
                .unwrap();
        assert_eq!(alg_blanks, alg_crlf);
    }
}
