use {
    crate::alg::MoveKind,
    std::{
        fmt::{self, Debug, Display, Formatter},
        num::ParseIntError,
        str::FromStr,
    },
};

// TODO: Test FromStr & Display

// TODO: Improve documentation
/// A move.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Move<M: MoveKind> {
    kind: M,
    // INVARIANT: -((M::ORDER - 1) / 2) <= turns <= (M::ORDER / 2)
    turns: i16,
}

impl<M: MoveKind> Move<M> {
    const OFFSET: i16 = (M::ORDER - 1) / 2;

    /// Create a new [`Move`].
    #[must_use]
    pub const fn new(kind: M, turns: i16) -> Self {
        assert!(M::ORDER > 0);
        Self {
            kind,
            turns: (turns as i32 + Self::OFFSET as i32).rem_euclid(M::ORDER as i32) as i16
                - Self::OFFSET,
        }
    }

    /// The kind of the move.
    #[must_use]
    pub fn kind(self) -> M {
        self.kind
    }

    /// The number of turns of the move.
    ///
    /// This is guaranteed to always be between `-(M::ORDER - 1) / 2` and `M::ORDER / 2` (both
    /// inclusive).
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::rubiksNxNxN::moves;
    ///
    /// assert_eq!(moves::R1.turns(), 1);
    /// assert_eq!(moves::X2.turns(), 2);
    /// assert_eq!(moves::S3.turns(), -1);
    /// ```
    #[must_use]
    pub fn turns(self) -> i16 {
        debug_assert!(self.turns >= -(M::ORDER - 1) / 2);
        debug_assert!(self.turns <= M::ORDER / 2);
        self.turns
    }

    /// Returns the inverse of this move.
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::rubiksNxNxN::moves;
    ///
    /// assert_eq!(moves::B1.inverse(), moves::B3);
    /// assert_eq!(moves::B3.inverse(), moves::B1);
    /// assert_eq!(moves::M2.inverse(), moves::M2);
    /// assert_eq!(moves::Y3.inverse(), moves::Y1);
    /// ```
    ///
    #[must_use]
    pub fn inverse(self) -> Self {
        debug_assert!(self.turns >= -(M::ORDER - 1) / 2);
        debug_assert!(self.turns <= M::ORDER / 2);
        Self {
            kind: self.kind,
            turns: if M::ORDER % 2 == 1 {
                // range is symmetric
                -self.turns
            } else {
                // range is asymmetric
                (-self.turns + Self::OFFSET).rem_euclid(M::ORDER) - Self::OFFSET
            },
        }
    }
}

impl<M: Display + MoveKind> Display for Move<M> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        Display::fmt(&self.kind, f)?;
        let abs_turns = self.turns.abs();
        if abs_turns != 1 {
            Display::fmt(&abs_turns, f)?;
        }
        if self.turns < 0 {
            f.write_str("'")?;
        }
        Ok(())
    }
}

impl<M: FromStr + MoveKind> FromStr for Move<M> {
    type Err = ParseMoveError<M>;

    fn from_str(mut s: &str) -> Result<Self, Self::Err> {
        let len = s.len();

        let sign;
        if s.ends_with('\'') {
            s = &s[..len - 1];
            sign = -1;
        } else {
            sign = 1;
        }

        let turns;
        if s.ends_with(|c: char| char::is_ascii_digit(&c)) {
            let index = s
                .rfind(|c: char| !c.is_ascii_digit())
                .map_or(0, |idx| idx + 1);
            let turns_str = &s[index..];
            s = &s[..index];
            turns = turns_str.parse()?;
        } else {
            turns = 1;
        }

        let kind = s.parse().map_err(ParseMoveError::InvalidMoveKind)?;

        Ok(Self::new(kind, turns * sign))
    }
}

// TODO: Make this error type opaque
/// The error type returned if parsing a [`Move`] fails.
pub enum ParseMoveError<M: FromStr + MoveKind> {
    /// Indicates a failure to parse the move kind.
    InvalidMoveKind(<M as FromStr>::Err),
    /// Indicates a failure to parse the number of turns.
    InvalidTurns(ParseIntError),
}

impl<M: FromStr + MoveKind> Clone for ParseMoveError<M>
where
    <M as FromStr>::Err: Clone,
{
    fn clone(&self) -> Self {
        match self {
            ParseMoveError::InvalidMoveKind(err) => ParseMoveError::InvalidMoveKind(err.clone()),
            ParseMoveError::InvalidTurns(err) => ParseMoveError::InvalidTurns(err.clone()),
        }
    }
}

impl<M: FromStr + MoveKind> Display for ParseMoveError<M>
where
    <M as FromStr>::Err: Display,
{
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::InvalidMoveKind(err) => Display::fmt(err, f),
            Self::InvalidTurns(err) => Display::fmt(err, f),
        }
    }
}

// We cannot derive `Debug` because `<M as FromStr>::Err` might not implement `Debug`.
impl<M: FromStr + MoveKind> Debug for ParseMoveError<M>
where
    <M as FromStr>::Err: Debug,
{
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::InvalidMoveKind(err) => f.debug_tuple("InvalidMoveKind").field(err).finish(),
            Self::InvalidTurns(err) => f.debug_tuple("InvalidTurns").field(err).finish(),
        }
    }
}

impl<M: FromStr + MoveKind> From<ParseIntError> for ParseMoveError<M> {
    fn from(error: ParseIntError) -> Self {
        Self::InvalidTurns(error)
    }
}

impl<M: Debug + FromStr + MoveKind> std::error::Error for ParseMoveError<M> where
    <M as FromStr>::Err: std::error::Error
{
}
