/// A type of move on a puzzle, such as a face rotation on a Rubik's Cube.
///
/// Types that implement `MoveKind` represent a category of moves, e.g., rotating
/// a specific face of the cube.
pub trait MoveKind: Copy {
    /// The number of turns of this move kind required to return to the original state.
    ///
    /// This is also referred to as the "order" of the move.
    /// For example a quarter-turn face rotation on a Rubik's Cube of arbitrary dimension has an
    /// order of 4.
    ///
    /// ```rust
    /// # use cubers::alg::MoveKind;
    /// assert_eq!(cubers::rubiksNxNxN::MoveKind::ORDER, 4);
    /// ```
    const ORDER: i16;
}
