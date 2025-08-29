use {
    crate::alg::{Move, MoveKind, ParseAlgError},
    std::{
        borrow::Borrow,
        fmt::{self, Display, Formatter},
        str::FromStr,
    },
};

mod into_iter;
pub use into_iter::IntoIter;

mod iter;
pub use iter::Iter;

/// A puzzle-independent sequence of moves and higher-level constructs.
///
/// An [`Alg`] is a puzzle-independent representation of an algorithm as it is commonly used in
/// twisty puzzles (e.g. Rubik's Cube).
/// [`Alg`] also supports common higher-level constructs such as groupings (`(R U R' U')3`),
/// commutators (`[R, U]`) and conjugates (`[R: U]`).
///
/// [`Alg`]s can be parsed from their string notation ([`Alg::parse`]) or constructed directly from
/// a sequence of moves ([`Alg::from_moves`]).
/// They can also be formatted back into their textual form via [`Display`], and iterated over to
/// yield a sequence of [`Move`]s.
/// And most importantly, [`Alg`]s can be applied to supported puzzles using the
/// [`ApplyMove`](crate::alg::ApplyMove) trait.
///
/// Parsing of moves is puzzle-specific and relies on the [`MoveKind`] trait, which defines the
/// valid move symbols.
///
/// # Examples
///
// FIXME: Add example of an alg of a different puzzle than a 3x3x3 once that is implemented.
/// ```
/// use cubers::{
///     alg::{Alg, ApplyMove, Move},
///     rubiks3x3x3::Rubiks3x3x3,
///     rubiksNxNxN::moves,
/// };
///
/// // We can parse algs.
/// // (Note how the compiler is able to infer that this is a 3x3x3 alg).
/// let alg = Alg::parse("R U R' U'").expect("valid alg syntax");
///
/// // Create from a sequence of moves.
/// let moves = [moves::R1, moves::U1, moves::R3, moves::U3];
/// let from_moves = Alg::from_moves(&moves);
///
/// // Format to string.
/// assert_eq!(&alg.to_string(), "R U R' U'");
/// assert_eq!(&from_moves.to_string(), "R U R' U'");
///
/// // Apply algs to puzzles using the `ApplyMove` trait.
/// let cube = Rubiks3x3x3::new().apply_alg(&alg);
/// // Or alternatively:
/// let from_alg = Rubiks3x3x3::from_alg(&alg);
/// assert_eq!(cube, from_alg);
///
/// // You can also use commutators.
/// let comm = Alg::parse("[R, U]").expect("valid alg syntax");
/// assert_eq!(&comm.into_iter().collect::<Vec<_>>(), &moves);
/// // Or conjugates.
/// let conj = Alg::parse("[R: U] U'").expect("valid alg syntax");
/// assert_eq!(&conj.into_iter().collect::<Vec<_>>(), &moves);
/// // And you can group moves together.
/// let grouped = Alg::parse("R U (U R)'").expect("valid alg syntax");
/// assert_eq!(&grouped.into_iter().collect::<Vec<_>>(), &moves);
/// ```
///
/// # Syntax
///
/// The following is the full syntax that is supported.
///
/// ```plaintext
/// <opt-alg> ::= <opt-whitespace> | <alg>
/// <alg> ::= <opt-whitespace> <seq-alg-item> <opt-whitespace>
/// <seq-alg-item> ::= <alg-item> <whitespace> <seq-alg-item> | <alg-item>
/// <alg-item> ::= <repeatable> <opt-repetition>
/// <repeatable> ::= <commutator> | <conjugate> | <group> | <movekind>
/// <commutator> ::= "[" <alg> "," <alg> "]"
/// <conjugate> ::= "[" <alg> ":" <alg> "]"
/// <group> ::= "(" <alg> ")"
/// <opt-repetition> ::= "" | <number> | <number> "'"
/// <number> ::= <nonzero-digit> <seq-digit>
/// <seq-digit> ::= <digit> <seq-digit> | <digit>
/// <digit> ::= 0 | <nonzero-digit>
/// <nonzero-digit> ::= 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9
/// <blank> ::= " " | "\t" | "\n" | "\r\n"
/// <whitespace> ::= <blank> <whitespace> | <blank>
/// <opt-whitespace> ::= "" | <whitespace>
/// ```
///
/// `<movekind>` is puzzle-dependent and determined by the implementation of [`MoveKind::parse`].
///
/// `<number>` must be in the range `[-32767, 32767]`.
///
/// # Semantics
///
/// An `<alg>` represents a sequence of moves and higher-level constructs (commutators, conjugates,
/// groups), optionally with repetitions.
/// Its evaluation is puzzle-dependent but follows the general principles below.
///
/// - **`<alg>`:**
///
///   Interpreted as the sequential application of its `<alg-item>`s from left to right.
///
/// - **`<alg-item>`:**
///
///   Consists of a `<repeatable>` followed by an optional repetition count.
///   - Without `<opt-repetition>`, the `<repeatable>` is executed once.
///   - With `<number>`, the `<repeatable>` is repeated that many times.
///   - With `<number>'`, the inverse of the `<repeatable>` is repeated that many times.
///
/// - **`<repeatable>`:**
///
///   A construct that can be executed and optionally repeated:
///   - `<movekind>`: A primitive move (puzzle-specific).
///   - `<group>`: An enclosed algorithm, treated as a single unit.
///   - `<commutator>` and `<conjugate>`: Special constructs defined below.
///
/// - **`<commutator> ::= "[" A "," B "]"`:**
///
///   Evaluates to `A B A' B'`.
///
/// - **`<conjugate> ::= "[" A ":" B "]"`:**
///
///   Evaluates to `A B A'`.
///
/// - **`<group> ::= "(" A ")"`:**
///
///   Evaluates to algorithm `A`, grouped as a unit.
///   Groups are most useful when combined with repetition, e.g. `(R U R' U')3`.
///
/// - **`<movekind>`:**
///
///   A single puzzle-specific move such as `R`, `U`, `F`, etc.
///   The concrete set of valid moves and their inverses is determined by the implementation of
///   `MoveKind::parse`.
///
/// - **`<whitespace>`:**
///
///   Whitespace is ignored except as a separator between items.
#[derive(Clone, Debug)]
pub struct Alg<M: MoveKind> {
    items: Vec<AlgItem<M>>,
}

impl<M: MoveKind> Alg<M> {
    /// Constructs an [`Alg`] from a sequence of moves.
    ///
    /// This method is primarily useful when you already have a sequence of [`Move`]s that you want
    /// to format to string.
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::{alg::Alg, rubiksNxNxN::moves};
    /// let sexy = [moves::R1, moves::U1, moves::R3, moves::U3];
    /// let sexy_str = Alg::from_moves(sexy).to_string();
    /// assert_eq!(sexy_str, "R U R' U'");
    /// ```
    pub fn from_moves<I, B>(moves: I) -> Self
    where
        I: IntoIterator<Item = B>,
        B: Borrow<Move<M>>,
    {
        Self {
            items: moves
                .into_iter()
                .map(|mov| {
                    let mov = mov.borrow();
                    AlgItem {
                        elem: Repeatable::MoveKind(mov.kind()),
                        reps: mov.turns(),
                    }
                })
                .collect(),
        }
    }

    /// Parses an alg from a string slice.
    ///
    /// See the [struct-level documentation](Alg) for more information and examples.
    ///
    /// This is equivalent to the [`FromStr`] implementation.
    ///
    /// # Errors
    ///
    /// Fails if the given string does not a valid representation of an [`Alg`].
    /// See also the [syntax](Alg#syntax).
    ///
    /// # Examples
    ///
    /// ```
    /// use cubers::{alg::{Alg, ApplyMove}, rubiks3x3x3::Rubiks3x3x3};
    ///
    /// let alg = Alg::parse("R U R' U R U2 R'").unwrap();
    /// let sune = Rubiks3x3x3::from_alg(&alg);
    /// ```
    pub fn parse(alg: &str) -> Result<Self, ParseAlgError> {
        alg.parse()
    }

    /// Returns an iterator over the moves of the [`Alg`].
    #[must_use]
    pub fn iter(&self) -> Iter<'_, M> {
        self.into_iter()
    }

    fn parse_alg(s: &mut &str) -> Result<Self, String> {
        skip_whitespace(s);
        let mut items = Vec::new();
        loop {
            items.push(AlgItem::parse(s)?);
            skip_whitespace(s);
            // FIXME: Specifying the stopping characters explicitly is prone to introduce bugs when
            // new stopping characters are introduced.
            // Ideally, the parser should be refactored so that this is not required.
            if s.bytes()
                .next()
                .is_none_or(|c| matches!(c, b']' | b')' | b',' | b':'))
            {
                break;
            }
        }
        Ok(Self { items })
    }

    fn parse_opt_alg(s: &mut &str) -> Result<Self, String> {
        skip_whitespace(s);
        if s.is_empty() {
            Ok(Self { items: Vec::new() })
        } else {
            let alg = Self::parse_alg(s)?;
            if let Some(next_char) = s.chars().next() {
                Err(format!("unexpected character: '{next_char}'"))
            } else {
                Ok(alg)
            }
        }
    }
}

impl<M: MoveKind + Display> Display for Alg<M> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let mut first = true;
        for item in &self.items {
            if !first {
                f.write_str(" ")?;
            }
            item.fmt(f)?;
            first = false;
        }
        Ok(())
    }
}

impl<M: MoveKind> FromStr for Alg<M> {
    type Err = ParseAlgError;

    fn from_str(mut s: &str) -> Result<Self, Self::Err> {
        let orig = s;
        Self::parse_opt_alg(&mut s).map_err(|msg| {
            let offset = orig.len() - s.len();
            ParseAlgError::new(orig.to_owned(), offset, msg)
        })
    }
}

impl<M: MoveKind> IntoIterator for Alg<M> {
    type Item = Move<M>;
    type IntoIter = IntoIter<M>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter::new(self)
    }
}

impl<'a, M: MoveKind> IntoIterator for &'a Alg<M> {
    type Item = Move<M>;
    type IntoIter = Iter<'a, M>;

    fn into_iter(self) -> Self::IntoIter {
        Iter::new(self)
    }
}

#[derive(Clone, Debug)]
struct AlgItem<M: MoveKind> {
    elem: Repeatable<M>,
    // INVARIANT: reps != 0 && reps != i16::MIN
    reps: i16,
}

impl<M: MoveKind> AlgItem<M> {
    fn inverse(&mut self) {
        debug_assert_ne!(self.reps, 0);
        debug_assert_ne!(self.reps, i16::MIN);
        self.reps = -self.reps;
    }

    fn parse(s: &mut &str) -> Result<Self, String> {
        let elem = Repeatable::parse(s)?;
        let reps = parse_repetition(s)?;
        debug_assert_ne!(reps, 0);
        debug_assert_ne!(reps, i16::MIN);
        Ok(Self { elem, reps })
    }
}

impl<M: MoveKind + Display> Display for AlgItem<M> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.elem.fmt(f)?;
        fmt_repetition(self.reps, f)
    }
}

#[derive(Clone, Debug)]
enum Repeatable<M: MoveKind> {
    Commutator(Alg<M>, Alg<M>),
    Conjugate(Alg<M>, Alg<M>),
    Group(Alg<M>),
    MoveKind(M),
}

impl<M: MoveKind> Repeatable<M> {
    fn parse(s: &mut &str) -> Result<Self, String> {
        match s.bytes().next() {
            Some(b'(') => Self::parse_group(s),
            Some(b'[') => Self::parse_commutator_or_conjugate(s),
            Some(_) => Ok(Repeatable::MoveKind(M::parse(s).ok_or_else(|| {
                let next_char = s
                    .chars()
                    .next()
                    .expect("s is not modified if parsing move fails");
                format!("expected move, found '{next_char}'")
            })?)),
            None => Err(String::from("unexpected end, expected '(', '[' or move")),
        }
    }

    fn parse_group(s: &mut &str) -> Result<Self, String> {
        debug_assert_eq!(s.bytes().next(), Some(b'('));
        *s = &s[1..];
        let alg = Alg::parse_alg(s)?;
        if s.bytes().next() == Some(b')') {
            *s = &s[1..];
            Ok(Self::Group(alg))
        } else {
            Err(String::from("missing closing ')'"))
        }
    }

    fn parse_commutator_or_conjugate(s: &mut &str) -> Result<Self, String> {
        debug_assert_eq!(s.bytes().next(), Some(b'['));
        *s = &s[1..];
        let lhs_alg = Alg::parse_alg(s)?;
        let commutator = match s.chars().next() {
            Some(',') => true,
            Some(':') => false,
            Some(c) => {
                return Err(format!("expected ',' or ':', found: '{c}'"));
            }
            None => {
                return Err(String::from("unexpected end, expected ',' or ':'"));
            }
        };
        *s = &s[1..];
        let rhs_alg = Alg::parse_alg(s)?;
        if s.bytes().next() != Some(b']') {
            return Err(String::from("missing closing ']'"));
        }
        *s = &s[1..];

        if commutator {
            Ok(Self::Commutator(lhs_alg, rhs_alg))
        } else {
            Ok(Self::Conjugate(lhs_alg, rhs_alg))
        }
    }
}

impl<M: MoveKind + Display> Display for Repeatable<M> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match &self {
            Self::Commutator(lhs_alg, rhs_alg) => {
                write!(f, "[{lhs_alg}, {rhs_alg}]")
            }
            Self::Conjugate(lhs_alg, rhs_alg) => {
                write!(f, "[{lhs_alg}: {rhs_alg}]")
            }
            Self::Group(alg) => {
                write!(f, "({alg})")
            }
            Self::MoveKind(move_kind) => move_kind.fmt(f),
        }
    }
}

/// Formats a repetition count into its textual representation.
///
/// The formatting follows the same conventions as [`parse_repetition`]:
fn fmt_repetition(mut reps: i16, f: &mut Formatter) -> fmt::Result {
    debug_assert_ne!(reps, 0);
    let inv = reps < 0;
    if inv {
        debug_assert_ne!(reps, i16::MIN, "overflow is not possible");
        reps = -reps;
    }
    if reps != 1 {
        write!(f, "{reps}")?;
    }
    if inv {
        f.write_str("'")?;
    }
    Ok(())
}

/// Parses a repetition count with an optional prime mark (') from the beginning of the input string.
///
/// A repetition consists of:
/// - An optional positive integer (`1`, `2`, ...) indicating how many repetitions.
///   - If no number is given, the repetition defaults to `1`.
///   - The number must be greater than `0`.
/// - An optional trailing apostrophe (`'`), which negates the number of repetitions.
///
/// After parsing, the input string slice `s` is advanced past the parsed portion.
///
/// A repetition count of [`i16::MIN`] results in an error.
/// This ensures the range of valid counts is symmetric.
pub(super) fn parse_repetition(s: &mut &str) -> Result<i16, String> {
    let mut pos = 0;
    let abs_turns;
    if s.as_bytes()
        .first()
        .is_some_and(|c| (b'1'..b'9').contains(c))
    {
        pos = s
            .bytes()
            .position(|c| !c.is_ascii_digit())
            .unwrap_or(s.len());
        abs_turns = s[..pos]
            .parse()
            .map_err(|_| format!("too many repetitions: {}", &s[..pos]))?;
        if abs_turns == 0 {
            return Err(String::from("repetitions must be > 0"));
        }
    } else {
        abs_turns = 1;
    }

    let turns = if s.as_bytes().get(pos) == Some(&b'\'') {
        pos += 1;
        -abs_turns
    } else {
        abs_turns
    };

    *s = &s[pos..];

    Ok(turns)
}

/// Skips leading ASCII whitespace characters in the given string slice.
///
/// This function advances the provided `&mut &str` past any leading whitespace characters,
/// including:
/// - Space (`' '`)
/// - Horizontal tab (`'\t'`)
/// - Newline (`'\n'`)
/// - Carriage return followed by newline (`"\r\n"`)
///
/// A lone carriage return (`'\r'` not followed by `'\n'`) is **not** skipped and will stop the
/// scan.
///
/// After the call, `s` will point to the substring starting from the first non-whitespace
/// character (or be empty if the input contained only whitespace).
fn skip_whitespace(s: &mut &str) {
    let bytes = s.as_bytes();
    let mut idx = 0;
    loop {
        match bytes.get(idx) {
            Some(b' ' | b'\t' | b'\n') => {
                idx += 1;
            }
            Some(b'\r') => {
                if bytes.get(idx + 1) == Some(&b'\n') {
                    idx += 2;
                } else {
                    break;
                }
            }
            _ => {
                break;
            }
        }
    }
    *s = &s[idx..];
}

#[cfg(test)]
mod tests {
    use crate::{alg::ApplyMove, rubiks3x3x3::Rubiks3x3x3, rubiksNxNxN::moves};

    type Alg = super::Alg<crate::rubiksNxNxN::MoveKind>;

    #[test]
    fn nested_alg() {
        let alg_str = "([[R: U], D])3";
        let alg = Alg::parse(alg_str).unwrap();
        assert_eq!(&alg.to_string(), alg_str);
        assert_eq!(Rubiks3x3x3::from_alg(&alg), Rubiks3x3x3::IDENTITY);
    }

    #[test]
    fn integer_formatting_unaffected_by_format_strings() {
        // Integer formatting is affected by format strings
        assert_eq!(&format!("{:04}", 2), "0002");
        // But integer formatting in algs should not be affected
        let alg = Alg::parse("R2").unwrap();
        assert_eq!(&format!("{alg:04}"), "R2");
    }

    #[test]
    fn parse_single_moves() {
        assert_eq!(Alg::parse("R").unwrap().to_string(), "R");
        assert_eq!(Alg::parse("U'").unwrap().to_string(), "U'");
        assert_eq!(Alg::parse("F2").unwrap().to_string(), "F2");
        assert_eq!(Alg::parse("L2'").unwrap().to_string(), "L2'");
        assert_eq!(Alg::parse("D3").unwrap().to_string(), "D3");
        assert_eq!(Alg::parse("B3'").unwrap().to_string(), "B3'");
    }

    #[test]
    fn parse_group_repetition() {
        let alg = Alg::parse("(R U R' U')3").unwrap();
        let moves: Vec<_> = alg.iter().collect();
        let expected = [moves::R1, moves::U1, moves::R3, moves::U3];
        assert_eq!(moves, expected.repeat(3));
    }

    #[test]
    fn parse_group_repetition_inverse() {
        let alg = Alg::parse("(R U R' U')3'").unwrap();
        let moves: Vec<_> = alg.iter().collect();
        let expected = [moves::U1, moves::R1, moves::U3, moves::R3];
        assert_eq!(moves, expected.repeat(3));
    }

    #[test]
    fn parse_commutator() {
        let alg = Alg::parse("[R, U]").unwrap();
        let moves: Vec<_> = alg.iter().collect();
        let expected = [moves::R1, moves::U1, moves::R3, moves::U3];
        assert_eq!(&moves, &expected);
    }

    #[test]
    fn parse_commutator_inverse() {
        let alg = Alg::parse("[R, U]'").unwrap();
        let moves: Vec<_> = alg.iter().collect();
        let expected = [moves::U1, moves::R1, moves::U3, moves::R3];
        assert_eq!(&moves, &expected);
    }

    #[test]
    fn parse_commutator_repetition_inverse() {
        let alg = Alg::parse("[R, U]3'").unwrap();
        let moves: Vec<_> = alg.iter().collect();
        let expected = [moves::U1, moves::R1, moves::U3, moves::R3];
        assert_eq!(moves, expected.repeat(3));
    }

    #[test]
    fn parse_conjugate() {
        let alg = Alg::parse("[R: U]").unwrap();
        let moves: Vec<_> = alg.iter().collect();
        assert_eq!(&moves, &[moves::R1, moves::U1, moves::R3],);
    }

    #[test]
    fn parse_conjugate_inverse() {
        let alg = Alg::parse("[R: U]'").unwrap();
        let moves: Vec<_> = alg.iter().collect();
        assert_eq!(&moves, &[moves::R1, moves::U3, moves::R3],);
    }

    #[test]
    fn parse_empty() {
        Alg::parse("").unwrap();
        Alg::parse("\n").unwrap();
        Alg::parse("\t").unwrap();
        Alg::parse("\r\n").unwrap();
    }

    #[test]
    fn parse_lots_of_whitespace() {
        Alg::parse(" [\nR ,\r\nU\t  \n]\t\t").unwrap();
        Alg::parse("   [\tR : \nU  \n\n]\t ").unwrap();
        Alg::parse("\r\n(\tR \nU R' U' \n) ").unwrap();
    }

    #[test]
    fn parse_nested_group() {
        Alg::parse("(((((((R)))))))").unwrap();
    }

    #[test]
    fn parse_highest_possible_repetition_count() {
        Alg::parse("R32767").unwrap();
        Alg::parse("U32767'").unwrap();
        Alg::parse("(R U R')32767").unwrap();
        Alg::parse("[R, U]32767'").unwrap();
        Alg::parse("[R: U]32767'").unwrap();

        Alg::parse("L32768").unwrap_err();
        Alg::parse("D32768'").unwrap_err();
    }

    #[test]
    fn parse_error_missing_brackets() {
        Alg::parse("[").unwrap_err();
        Alg::parse("[R").unwrap_err();
        Alg::parse("[R, U").unwrap_err();
        Alg::parse("[R: U").unwrap_err();
        Alg::parse("(").unwrap_err();
        Alg::parse("(R").unwrap_err();
    }

    #[test]
    fn parse_error_too_many_repetitions() {
        Alg::parse("R32768").unwrap_err();
        Alg::parse("F32768'").unwrap_err();
        Alg::parse("(R)32768").unwrap_err();
        Alg::parse("(F2 U')32768'").unwrap_err();

        Alg::parse("R12392394820384102").unwrap_err();
        Alg::parse("B8891939'").unwrap_err();
    }

    #[test]
    fn parse_error_0_repetitions() {
        Alg::parse("R0").unwrap_err();
        Alg::parse("U0'").unwrap_err();
        Alg::parse("(R U R' U')0").unwrap_err();
        Alg::parse("(R U R' U')0'").unwrap_err();
        Alg::parse("[R, U]0").unwrap_err();
        Alg::parse("[R, U]0'").unwrap_err();
        Alg::parse("[R: U]0").unwrap_err();
        Alg::parse("[R: U]0'").unwrap_err();
    }

    #[test]
    fn parse_error_repetitions_0_prefix() {
        Alg::parse("R01").unwrap_err();
        Alg::parse("U02").unwrap_err();
        Alg::parse("U02'").unwrap_err();
        Alg::parse("(R U R' U')01").unwrap_err();
        Alg::parse("(R U R' U')02'").unwrap_err();
        Alg::parse("[R, U]03").unwrap_err();
        Alg::parse("[R, U]04'").unwrap_err();
        Alg::parse("[R: U]05").unwrap_err();
        Alg::parse("[R: U]06'").unwrap_err();
        Alg::parse("[R: U]0007'").unwrap_err();
    }

    #[test]
    fn parse_error_space_before_repetition() {
        Alg::parse("R 1").unwrap_err();
        Alg::parse("R 2").unwrap_err();
        Alg::parse("R '").unwrap_err();
        Alg::parse("R 2'").unwrap_err();
    }

    #[test]
    fn parse_error_invalid_suffix() {
        Alg::parse("Rhui").unwrap_err();
        Alg::parse("U [hui").unwrap_err();
        Alg::parse("R [").unwrap_err();
        Alg::parse("F (").unwrap_err();
        Alg::parse("D .").unwrap_err();
        Alg::parse("[R, U]:").unwrap_err();
    }

    #[test]
    fn parse_error_invalid_prefix() {
        Alg::parse("h R").unwrap_err();
        Alg::parse(". R").unwrap_err();
        Alg::parse(": R").unwrap_err();
        Alg::parse("] R").unwrap_err();
        Alg::parse("[ R").unwrap_err();
        Alg::parse(") R").unwrap_err();
        Alg::parse("( R").unwrap_err();
        Alg::parse("]R").unwrap_err();
        Alg::parse("[R").unwrap_err();
        Alg::parse(")R").unwrap_err();
        Alg::parse("(R").unwrap_err();
    }

    #[test]
    fn parse_error_empty_group() {
        Alg::parse("()").unwrap_err();
    }

    #[test]
    fn parse_error_empty_commutator() {
        Alg::parse("[]").unwrap_err();
        Alg::parse("[,]").unwrap_err();
        Alg::parse("[ , ]").unwrap_err();
        Alg::parse("[R, ]").unwrap_err();
        Alg::parse("[ ,U]").unwrap_err();
    }

    #[test]
    fn parse_error_empty_conjugate() {
        Alg::parse("[]").unwrap_err();
        Alg::parse("[:]").unwrap_err();
        Alg::parse("[ : ]").unwrap_err();
        Alg::parse("[R: ]").unwrap_err();
        Alg::parse("[ :U]").unwrap_err();
    }

    #[test]
    fn parse_error_carriage_return() {
        Alg::parse("\r").unwrap_err();
    }

    #[test]
    fn parse_error_unexpected_characters() {
        Alg::parse(".").unwrap_err();
        Alg::parse(":").unwrap_err();
        Alg::parse("]").unwrap_err();
        Alg::parse(")").unwrap_err();
        Alg::parse("*").unwrap_err();
        Alg::parse("'").unwrap_err();
    }

    #[test]
    fn parse_error_invalid_commutator_separator() {
        Alg::parse("[R; U]").unwrap_err();
    }
}
