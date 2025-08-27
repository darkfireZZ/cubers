use {
    crate::alg::MoveKind,
    std::{
        fmt::{self, Debug, Display, Formatter},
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

    fn parse(s: &mut &str) -> Option<Self> {
        let before = *s;

        let kind = M::parse(s)?;
        let Some(turns) = Self::parse_turns(s) else {
            *s = before;
            return None;
        };

        Some(Self::new(kind, turns))
    }

    fn parse_turns(s: &mut &str) -> Option<i16> {
        let mut pos = 0;
        let abs_turns;
        if s.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            pos = s
                .bytes()
                .position(|c| !c.is_ascii_digit())
                .unwrap_or(s.len());
            abs_turns = s[..pos].parse().ok()?;
        } else {
            abs_turns = 1;
        }

        let sign = if s.as_bytes().get(pos) == Some(&b'\'') {
            pos += 1;
            -1
        } else {
            1
        };

        *s = &s[pos..];

        Some(sign * abs_turns)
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

impl<M: MoveKind> FromStr for Move<M> {
    // TODO: Implement error type
    type Err = ();

    fn from_str(mut s: &str) -> Result<Self, Self::Err> {
        let mov = Self::parse(&mut s).ok_or(())?;
        if s.is_empty() { Ok(mov) } else { Err(()) }
    }
}
