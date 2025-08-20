use {
    crate::InvalidMove,
    std::{borrow::Borrow, fmt::Display},
};

/// A trait for types representing puzzles that can be modified by applying moves.
///
/// This trait provides a unified interface for applying individual moves or sequences of moves to
/// a puzzle, either in-place or on a clone of the puzzle. It separates **fallible operations**
/// (which return a [`Result`]) from **panicking operations** (which will panic if a move cannot
/// be applied). This makes it flexible for both safe runtime use and convenient prototyping.
///
/// # Examples
///
/// ```
/// use cubers::{ApplyMove, rubiksNxNxN::{Alg, Move}, rubiks3x3x3::Rubiks3x3x3};
///
/// let mut cube = Rubiks3x3x3::new();
///
/// // We can apply an alg to a cube in-place
/// cube.apply_alg_mut("R U R' U'".parse::<Alg>().unwrap());
/// // ... or a single move.
/// cube.apply_move_mut(Move::B2);
/// // It is also possible to directly create a cube from an alg.
/// let sune = Rubiks3x3x3::from_alg("R U R' U R U2 R'".parse::<Alg>().unwrap());
/// // There are also fallible versions of the functions
/// assert!(cube.try_apply_move_mut("7Rw'".parse::<Move>().unwrap()).is_err());
/// // ... and versions that operate on shared references and return a clone.
/// let new_cube = cube.apply_alg("R' F R F'".parse::<Alg>().unwrap());
/// ```
///
/// # Notes
///
/// - The trait assumes moves are **cheap to copy** (`M: Copy`)
/// - Implementors should ensure that failing to apply a move **does not modify the puzzle state**.
/// - Using panicking versions in production should be done with caution, as invalid moves will
///   trigger runtime panics.
/// - In-place operations (`*_mut`) are generally more efficient than their convenient
///   cloning-based counterparts, especially for large puzzle states.
pub trait ApplyMove<Move: Copy> {
    /// Apply a single move in-place.
    ///
    /// # Errors
    ///
    /// Fails if the move cannot be applied to the current state of the puzzle.
    /// In that case, the state of the puzzle is not altered.
    fn try_apply_move_mut(&mut self, mov: Move) -> Result<&mut Self, InvalidMove<Move>>;

    /// Apply a single move to a clone.
    ///
    /// Because this function clones the object, [`try_apply_move_mut`](Self::try_apply_move_mut)
    /// may be more efficient, especially for large objects.
    ///
    /// # Errors
    ///
    /// Fails if the move cannot be applied to the current state of the puzzle.
    fn try_apply_move(&self, mov: Move) -> Result<Self, InvalidMove<Move>>
    where
        Self: Clone,
    {
        let mut clone = self.clone();
        clone.try_apply_move_mut(mov)?;
        Ok(clone)
    }

    /// Apply a sequence of moves in-place.
    ///
    /// # Errors
    ///
    /// Fails if any of the moves in the sequence cannot be applied to the puzzle.
    /// In that case, the puzzle remains in the state that it was in before the illegal move was
    /// attempted.
    fn try_apply_alg_mut<Alg>(&mut self, alg: Alg) -> Result<&mut Self, InvalidMove<Move>>
    where
        Alg: IntoIterator<Item: Borrow<Move>>,
    {
        for mov in alg {
            self.try_apply_move_mut(*mov.borrow())?;
        }
        Ok(self)
    }

    /// Apply a sequence of moves to a clone.
    ///
    /// Because this function clones the object, [`try_apply_alg_mut`](Self::try_apply_alg_mut) may
    /// be more efficient, especially for large objects.
    ///
    /// # Errors
    ///
    /// Fails if any of the moves in the sequence cannot be applied to the puzzle.
    fn try_apply_alg<Alg>(&self, alg: Alg) -> Result<Self, InvalidMove<Move>>
    where
        Alg: IntoIterator<Item: Borrow<Move>>,
        Self: Clone,
    {
        let mut clone = self.clone();
        clone.try_apply_alg_mut(alg)?;
        Ok(clone)
    }

    /// Create a new instance of this puzzle from a sequence of moves.
    ///
    /// # Errors
    ///
    /// Fails if any of the moves in the sequence cannot be applied to the puzzle.
    fn try_from_alg<Alg>(alg: Alg) -> Result<Self, InvalidMove<Move>>
    where
        Alg: IntoIterator<Item: Borrow<Move>>,
        Self: Default,
    {
        let mut puzzle = Self::default();
        puzzle.try_apply_alg_mut(alg)?;
        Ok(puzzle)
    }

    /// Panicking version of [`try_apply_move_mut`](Self::try_apply_move_mut).
    ///
    /// # Panics
    ///
    /// Panics whenever [`try_apply_move_mut`](Self::try_apply_move_mut) would fail.
    fn apply_move_mut(&mut self, mov: Move) -> &mut Self
    where
        Move: Display,
    {
        self.try_apply_move_mut(mov)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Panicking version of [`try_apply_move`](Self::try_apply_move).
    ///
    /// # Panics
    ///
    /// Panics whenever [`try_apply_move`](Self::try_apply_move) would fail.
    #[must_use]
    fn apply_move(&self, mov: Move) -> Self
    where
        Move: Display,
        Self: Clone,
    {
        self.try_apply_move(mov)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Panicking version of [`try_apply_alg_mut`](Self::try_apply_alg_mut).
    ///
    /// # Panics
    ///
    /// Panics whenever [`try_apply_alg_mut`](Self::try_apply_alg_mut) would fail.
    fn apply_alg_mut<Alg>(&mut self, alg: Alg) -> &mut Self
    where
        Alg: IntoIterator<Item: Borrow<Move>>,
        Move: Display,
    {
        self.try_apply_alg_mut(alg)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Panicking version of [`try_apply_alg`](Self::try_apply_alg).
    ///
    /// # Panics
    ///
    /// Panics whenever [`try_apply_alg`](Self::try_apply_alg) would fail.
    #[must_use]
    fn apply_alg<Alg>(&self, alg: Alg) -> Self
    where
        Alg: IntoIterator<Item: Borrow<Move>>,
        Move: Display,
        Self: Clone,
    {
        self.try_apply_alg(alg)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Panicking version of [`try_from_alg`](Self::try_from_alg).
    ///
    /// # Panics
    ///
    /// Panics whenever [`try_from_alg`](Self::try_from_alg) would fail.
    #[must_use]
    fn from_alg<Alg>(alg: Alg) -> Self
    where
        Alg: IntoIterator<Item: Borrow<Move>>,
        Move: Display,
        Self: Default,
    {
        Self::try_from_alg(alg).unwrap_or_else(|error| panic!("{error}"))
    }
}
