//! Contains [`Move`].

use std::{
    error::Error,
    fmt::{self, Debug, Display, Formatter},
    str::FromStr,
};

/// A move that can be applied to an NxNxN Rubik's Cube.
///
/// [`Move`] can represent a range of different types of moves.
/// All moves are of the form
/// ```plaintext
/// <move_kind><turns>
/// ```
///
/// Where `<move_kind>` may be any of the following:
/// - **Face Turn:**
///   Any of `{"U", "R", "F", "L", "D", "B"}` indicating a clockwise turn of the outermost layer
///   from the top, right, front, left, bottom and back respectively.
/// - **Slice Turn:**
///   Any of `{"E", "M", "S"}` indicating a turn of all the inner layers in the direction of a
///   `"D"`, `"L"` or `"F"` move respectively.
/// - **Rotation:**
///   Any of `{"x", "y", "z"}` indicating a rotation of the cube following the `{"R", "U", "F"}`
///   direction respectively.
/// - **Outer Block Moves:**
///   An integer `n > 1` succeeded by any of `{"Uw", "Rw", "Fw", "Lw", "Dw", "Bw"}` indicating a
///   move of the `n` outermost layers from the top, right, front, left, bottom and back
///   respectively.
///
/// `<turns>` is any of
/// - `{"", "1"}`, indicating a turn of 90 degrees clockwise
/// - `{"2"}`, indicating a turn of 180 degrees
/// - `{"'", "3"}`, indicating a turn of 90 degrees counterclockwise
///
/// <https://jperm.net/3x3/moves> provides a nice overview of the notation.
///
/// A [`Move`] can be created from the aforementioned format using [`Self::from_str`].
/// Many moves are also provided as constants (e.g. [`Move::R1`], [`Move::M2`], [`Move::Z3`]).
///
/// To represent sequences of moves, you may want to use an [`Alg`](crate::alg::Alg).
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Move {
    pub(crate) kind: MoveKind,
    pub(crate) num_turns: u8,
}

/// Private helpers
impl Move {
    pub(crate) fn num_turns(self) -> u8 {
        self.num_turns
    }
}

impl Move {
    /// Returns the inverse of this move.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cubers::alg::Move;
    /// assert_eq!(Move::U3.inverse(), Move::U1);
    /// assert_eq!(Move::D1.inverse(), Move::D3);
    /// assert_eq!(Move::L2.inverse(), Move::L2);
    /// assert_eq!(Move::Z3.inverse(), Move::Z1);
    /// assert_eq!(Move::M2.inverse(), Move::M2);
    /// ```
    pub fn inverse(self) -> Self {
        Self {
            kind: self.kind,
            num_turns: 4 - self.num_turns,
        }
    }
}

/// Associated constants.
impl Move {
    /* ======= face turns ======= */

    /// Turn the U-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::U1, Move::from_str("U").unwrap());
    /// ```
    pub const U1: Self = Self {
        kind: MoveKind::FaceTurn(Face::U),
        num_turns: 1,
    };
    /// Turn the U-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::U2, Move::from_str("U2").unwrap());
    /// ```
    pub const U2: Self = Self {
        kind: MoveKind::FaceTurn(Face::U),
        num_turns: 2,
    };
    /// Turn the U-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::U3, Move::from_str("U'").unwrap());
    /// ```
    pub const U3: Self = Self {
        kind: MoveKind::FaceTurn(Face::U),
        num_turns: 3,
    };
    /// Turn the R-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::R1, Move::from_str("R").unwrap());
    /// ```
    pub const R1: Self = Self {
        kind: MoveKind::FaceTurn(Face::R),
        num_turns: 1,
    };
    /// Turn the R-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::R2, Move::from_str("R2").unwrap());
    /// ```
    pub const R2: Self = Self {
        kind: MoveKind::FaceTurn(Face::R),
        num_turns: 2,
    };
    /// Turn the R-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::R3, Move::from_str("R'").unwrap());
    /// ```
    pub const R3: Self = Self {
        kind: MoveKind::FaceTurn(Face::R),
        num_turns: 3,
    };
    /// Turn the F-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::F1, Move::from_str("F").unwrap());
    /// ```
    pub const F1: Self = Self {
        kind: MoveKind::FaceTurn(Face::F),
        num_turns: 1,
    };
    /// Turn the F-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::F2, Move::from_str("F2").unwrap());
    /// ```
    pub const F2: Self = Self {
        kind: MoveKind::FaceTurn(Face::F),
        num_turns: 2,
    };
    /// Turn the F-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::F3, Move::from_str("F'").unwrap());
    /// ```
    pub const F3: Self = Self {
        kind: MoveKind::FaceTurn(Face::F),
        num_turns: 3,
    };
    /// Turn the L-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::L1, Move::from_str("L").unwrap());
    /// ```
    pub const L1: Self = Self {
        kind: MoveKind::FaceTurn(Face::L),
        num_turns: 1,
    };
    /// Turn the L-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::L2, Move::from_str("L2").unwrap());
    /// ```
    pub const L2: Self = Self {
        kind: MoveKind::FaceTurn(Face::L),
        num_turns: 2,
    };
    /// Turn the L-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::L3, Move::from_str("L'").unwrap());
    /// ```
    pub const L3: Self = Self {
        kind: MoveKind::FaceTurn(Face::L),
        num_turns: 3,
    };
    /// Turn the D-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::D1, Move::from_str("D").unwrap());
    /// ```
    pub const D1: Self = Self {
        kind: MoveKind::FaceTurn(Face::D),
        num_turns: 1,
    };
    /// Turn the D-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::D2, Move::from_str("D2").unwrap());
    /// ```
    pub const D2: Self = Self {
        kind: MoveKind::FaceTurn(Face::D),
        num_turns: 2,
    };
    /// Turn the D-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::D3, Move::from_str("D'").unwrap());
    /// ```
    pub const D3: Self = Self {
        kind: MoveKind::FaceTurn(Face::D),
        num_turns: 3,
    };
    /// Turn the B-layer 90 degrees clockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::B1, Move::from_str("B").unwrap());
    /// ```
    pub const B1: Self = Self {
        kind: MoveKind::FaceTurn(Face::B),
        num_turns: 1,
    };
    /// Turn the B-layer 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::B2, Move::from_str("B2").unwrap());
    /// ```
    pub const B2: Self = Self {
        kind: MoveKind::FaceTurn(Face::B),
        num_turns: 2,
    };
    /// Turn the B-layer 90 degrees counterclockwise.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::B3, Move::from_str("B'").unwrap());
    /// ```
    pub const B3: Self = Self {
        kind: MoveKind::FaceTurn(Face::B),
        num_turns: 3,
    };

    /* ======= rotations ======= */

    /// Rotate the cube 90 degrees (following the clockwise direction of an R face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::X1, Move::from_str("x").unwrap());
    /// ```
    pub const X1: Self = Self {
        kind: MoveKind::Rotation(Axis::X),
        num_turns: 1,
    };
    /// Rotate the cube 180 degrees (following the direction of an R face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::X2, Move::from_str("x2").unwrap());
    /// ```
    pub const X2: Self = Self {
        kind: MoveKind::Rotation(Axis::X),
        num_turns: 2,
    };
    /// Rotate the cube 90 degrees (following the counterclockwise direction of an R face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::X3, Move::from_str("x'").unwrap());
    /// ```
    pub const X3: Self = Self {
        kind: MoveKind::Rotation(Axis::X),
        num_turns: 3,
    };
    /// Rotate the cube 90 degrees (following the clockwise direction of a U face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::Y1, Move::from_str("y").unwrap());
    /// ```
    pub const Y1: Self = Self {
        kind: MoveKind::Rotation(Axis::Y),
        num_turns: 1,
    };
    /// Rotate the cube 180 degrees (following the direction of a U face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::Y2, Move::from_str("y2").unwrap());
    /// ```
    pub const Y2: Self = Self {
        kind: MoveKind::Rotation(Axis::Y),
        num_turns: 2,
    };
    /// Rotate the cube 90 degrees (following the counterclockwise direction of a U face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::Y3, Move::from_str("y'").unwrap());
    /// ```
    pub const Y3: Self = Self {
        kind: MoveKind::Rotation(Axis::Y),
        num_turns: 3,
    };
    /// Rotate the cube 90 degrees (following the clockwise direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::Z1, Move::from_str("z").unwrap());
    /// ```
    pub const Z1: Self = Self {
        kind: MoveKind::Rotation(Axis::Z),
        num_turns: 1,
    };
    /// Rotate the cube 180 degrees (following the direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::Z2, Move::from_str("z2").unwrap());
    /// ```
    pub const Z2: Self = Self {
        kind: MoveKind::Rotation(Axis::Z),
        num_turns: 2,
    };
    /// Rotate the cube 90 degrees (following the counterclockwise direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::Z3, Move::from_str("z'").unwrap());
    /// ```
    pub const Z3: Self = Self {
        kind: MoveKind::Rotation(Axis::Z),
        num_turns: 3,
    };

    /* ======= slice moves ======= */

    /// Turn the E-slice 90 degrees (following the clockwise direction of a D face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::E1, Move::from_str("E").unwrap());
    /// ```
    pub const E1: Self = Self {
        kind: MoveKind::SliceMove(Slice::E),
        num_turns: 1,
    };
    /// Turn the E-slice 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::E2, Move::from_str("E2").unwrap());
    /// ```
    pub const E2: Self = Self {
        kind: MoveKind::SliceMove(Slice::E),
        num_turns: 2,
    };
    /// Turn the E-slice 90 degrees (following the counterclockwise direction of a D face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::E3, Move::from_str("E'").unwrap());
    /// ```
    pub const E3: Self = Self {
        kind: MoveKind::SliceMove(Slice::E),
        num_turns: 3,
    };
    /// Turn the M-slice 90 degrees (following the clockwise direction of an L face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::M1, Move::from_str("M").unwrap());
    /// ```
    pub const M1: Self = Self {
        kind: MoveKind::SliceMove(Slice::M),
        num_turns: 1,
    };
    /// Turn the M-slice 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::M2, Move::from_str("M2").unwrap());
    /// ```
    pub const M2: Self = Self {
        kind: MoveKind::SliceMove(Slice::M),
        num_turns: 2,
    };
    /// Turn the M-slice 90 degrees (following the counterclockwise direction of an L face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::M3, Move::from_str("M'").unwrap());
    /// ```
    pub const M3: Self = Self {
        kind: MoveKind::SliceMove(Slice::M),
        num_turns: 3,
    };
    /// Turn the S-slice 90 degrees (following the clockwise direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::S1, Move::from_str("S").unwrap());
    /// ```
    pub const S1: Self = Self {
        kind: MoveKind::SliceMove(Slice::S),
        num_turns: 1,
    };
    /// Turn the S-slice 180 degrees.
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::S2, Move::from_str("S2").unwrap());
    /// ```
    pub const S2: Self = Self {
        kind: MoveKind::SliceMove(Slice::S),
        num_turns: 2,
    };
    /// Turn the S-slice 90 degrees (following the counterclockwise direction of an F face turn).
    ///
    /// ```
    /// # use {cubers::alg::Move, std::str::FromStr};
    /// assert_eq!(Move::S3, Move::from_str("S'").unwrap());
    /// ```
    pub const S3: Self = Self {
        kind: MoveKind::SliceMove(Slice::S),
        num_turns: 3,
    };
}

impl Debug for Move {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        <Self as Display>::fmt(self, f)
    }
}

impl Display for Move {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        Display::fmt(&self.kind, f)?;
        match self.num_turns {
            1 => Ok(()),
            2 => f.write_str("2"),
            3 => f.write_str("'"),
            _ => unreachable!(),
        }
    }
}

impl FromStr for Move {
    type Err = ParseMoveError;

    fn from_str(mut mov: &str) -> Result<Self, Self::Err> {
        let error = || ParseMoveError {
            invalid_move: mov.to_owned(),
        };
        let kind = match mov.as_bytes().first().ok_or_else(error)? {
            /* face turns */
            face @ (b'U' | b'R' | b'F' | b'D' | b'L' | b'B') => {
                let face = match face {
                    b'U' => Face::U,
                    b'R' => Face::R,
                    b'F' => Face::F,
                    b'D' => Face::D,
                    b'L' => Face::L,
                    b'B' => Face::B,
                    _ => unreachable!(),
                };
                if mov.as_bytes().get(1) == Some(&b'w') {
                    mov = &mov[1..];
                    MoveKind::OuterBlockMove {
                        face,
                        num_layers: 2,
                    }
                } else {
                    MoveKind::FaceTurn(face)
                }
            }
            /* outer block moves */
            b'0'..=b'9' => {
                let face_pos = mov.find(['U', 'R', 'F', 'L', 'D', 'B']).ok_or_else(error)?;
                let num_layers = mov[..face_pos].parse().map_err(|_| error())?;
                if num_layers < 2 {
                    return Err(error());
                }
                let face = match mov.as_bytes().get(face_pos).ok_or_else(error)? {
                    b'U' => Face::U,
                    b'R' => Face::R,
                    b'F' => Face::F,
                    b'D' => Face::D,
                    b'L' => Face::L,
                    b'B' => Face::B,
                    _ => {
                        return Err(error());
                    }
                };
                if mov.as_bytes().get(face_pos + 1) != Some(&b'w') {
                    return Err(error());
                }
                mov = &mov[face_pos + 1..];
                MoveKind::OuterBlockMove { face, num_layers }
            }
            /* rotations */
            b'x' => MoveKind::Rotation(Axis::X),
            b'y' => MoveKind::Rotation(Axis::Y),
            b'z' => MoveKind::Rotation(Axis::Z),
            /* slice moves */
            b'E' => MoveKind::SliceMove(Slice::E),
            b'M' => MoveKind::SliceMove(Slice::M),
            b'S' => MoveKind::SliceMove(Slice::S),
            _ => {
                return Err(error());
            }
        };
        let num_turns = match &mov[1..] {
            "" | "1" => 1,
            "2" => 2,
            "'" | "3" => 3,
            _ => {
                return Err(error());
            }
        };
        Ok(Self { kind, num_turns })
    }
}

/// Indicates a failure to create a [`Move`] from a string.
#[derive(Clone, Debug)]
pub struct ParseMoveError {
    invalid_move: String,
}

impl Display for ParseMoveError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "Failed to parse move: \"{}\"", self.invalid_move)
    }
}

impl Error for ParseMoveError {}

/* ============== helper structs ============== */

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum MoveKind {
    FaceTurn(Face),
    OuterBlockMove { face: Face, num_layers: u16 },
    Rotation(Axis),
    SliceMove(Slice),
}

impl Display for MoveKind {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match *self {
            Self::FaceTurn(face) => Display::fmt(&face, f),
            Self::OuterBlockMove { face, num_layers } => {
                if num_layers == 2 {
                    write!(f, "{face}w")
                } else {
                    write!(f, "{num_layers}{face}w")
                }
            }
            Self::Rotation(axis) => Display::fmt(&axis, f),
            Self::SliceMove(slice) => Display::fmt(&slice, f),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }
}

impl Display for Axis {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum Face {
    U,
    R,
    F,
    D,
    L,
    B,
}

impl Face {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::U => "U",
            Self::R => "R",
            Self::F => "F",
            Self::L => "L",
            Self::D => "D",
            Self::B => "B",
        }
    }
}

impl Display for Face {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum Slice {
    E,
    M,
    S,
}

impl Slice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::E => "E",
            Self::M => "M",
            Self::S => "S",
        }
    }
}

impl Display for Slice {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn face_turn_to_string() {
        assert_eq!(Move::U1.to_string(), "U");
        assert_eq!(Move::R1.to_string(), "R");
        assert_eq!(Move::F2.to_string(), "F2");
        assert_eq!(Move::L2.to_string(), "L2");
        assert_eq!(Move::D3.to_string(), "D'");
        assert_eq!(Move::B3.to_string(), "B'");
    }

    #[test]
    fn slice_move_to_string() {
        assert_eq!(Move::E1.to_string(), "E");
        assert_eq!(Move::E2.to_string(), "E2");
        assert_eq!(Move::E3.to_string(), "E'");
        assert_eq!(Move::M1.to_string(), "M");
        assert_eq!(Move::M2.to_string(), "M2");
        assert_eq!(Move::M3.to_string(), "M'");
        assert_eq!(Move::S1.to_string(), "S");
        assert_eq!(Move::S2.to_string(), "S2");
        assert_eq!(Move::S3.to_string(), "S'");
    }

    #[test]
    fn rotation_to_string() {
        assert_eq!(Move::X1.to_string(), "x");
        assert_eq!(Move::X2.to_string(), "x2");
        assert_eq!(Move::X3.to_string(), "x'");
        assert_eq!(Move::Y1.to_string(), "y");
        assert_eq!(Move::Y2.to_string(), "y2");
        assert_eq!(Move::Y3.to_string(), "y'");
        assert_eq!(Move::Z1.to_string(), "z");
        assert_eq!(Move::Z2.to_string(), "z2");
        assert_eq!(Move::Z3.to_string(), "z'");
    }

    #[test]
    fn wide_move_to_string() {
        assert_eq!(Move::from_str("Uw").unwrap().to_string(), "Uw");
        assert_eq!(Move::from_str("Rw1").unwrap().to_string(), "Rw");
        assert_eq!(Move::from_str("Fw2").unwrap().to_string(), "Fw2");
        assert_eq!(Move::from_str("Dw2").unwrap().to_string(), "Dw2");
        assert_eq!(Move::from_str("Lw3").unwrap().to_string(), "Lw'");
        assert_eq!(Move::from_str("Bw'").unwrap().to_string(), "Bw'");

        assert_eq!(Move::from_str("2Uw'").unwrap().to_string(), "Uw'");
        assert_eq!(Move::from_str("3Rw2").unwrap().to_string(), "3Rw2");
        assert_eq!(Move::from_str("4Fw").unwrap().to_string(), "4Fw");
        assert_eq!(Move::from_str("7Dw1").unwrap().to_string(), "7Dw");
        assert_eq!(Move::from_str("12345Lw3").unwrap().to_string(), "12345Lw'");
        assert_eq!(Move::from_str("2Bw2").unwrap().to_string(), "Bw2");
    }

    mod from_str {
        use super::*;

        #[test]
        fn all_move_constants() {
            /* ======= face turns ======= */

            assert_eq!(Move::from_str("U").unwrap(), Move::U1);
            assert_eq!(Move::from_str("R").unwrap(), Move::R1);
            assert_eq!(Move::from_str("F").unwrap(), Move::F1);
            assert_eq!(Move::from_str("L").unwrap(), Move::L1);
            assert_eq!(Move::from_str("D").unwrap(), Move::D1);
            assert_eq!(Move::from_str("B").unwrap(), Move::B1);

            assert_eq!(Move::from_str("U1").unwrap(), Move::U1);
            assert_eq!(Move::from_str("R1").unwrap(), Move::R1);
            assert_eq!(Move::from_str("F1").unwrap(), Move::F1);
            assert_eq!(Move::from_str("L1").unwrap(), Move::L1);
            assert_eq!(Move::from_str("D1").unwrap(), Move::D1);
            assert_eq!(Move::from_str("B1").unwrap(), Move::B1);

            assert_eq!(Move::from_str("U2").unwrap(), Move::U2);
            assert_eq!(Move::from_str("R2").unwrap(), Move::R2);
            assert_eq!(Move::from_str("F2").unwrap(), Move::F2);
            assert_eq!(Move::from_str("L2").unwrap(), Move::L2);
            assert_eq!(Move::from_str("D2").unwrap(), Move::D2);
            assert_eq!(Move::from_str("B2").unwrap(), Move::B2);

            assert_eq!(Move::from_str("U'").unwrap(), Move::U3);
            assert_eq!(Move::from_str("R'").unwrap(), Move::R3);
            assert_eq!(Move::from_str("F'").unwrap(), Move::F3);
            assert_eq!(Move::from_str("L'").unwrap(), Move::L3);
            assert_eq!(Move::from_str("D'").unwrap(), Move::D3);
            assert_eq!(Move::from_str("B'").unwrap(), Move::B3);

            assert_eq!(Move::from_str("U3").unwrap(), Move::U3);
            assert_eq!(Move::from_str("R3").unwrap(), Move::R3);
            assert_eq!(Move::from_str("F3").unwrap(), Move::F3);
            assert_eq!(Move::from_str("L3").unwrap(), Move::L3);
            assert_eq!(Move::from_str("D3").unwrap(), Move::D3);
            assert_eq!(Move::from_str("B3").unwrap(), Move::B3);

            /* ======= slice moves ======= */

            assert_eq!(Move::from_str("E").unwrap(), Move::E1);
            assert_eq!(Move::from_str("M").unwrap(), Move::M1);
            assert_eq!(Move::from_str("S").unwrap(), Move::S1);

            assert_eq!(Move::from_str("E1").unwrap(), Move::E1);
            assert_eq!(Move::from_str("M1").unwrap(), Move::M1);
            assert_eq!(Move::from_str("S1").unwrap(), Move::S1);

            assert_eq!(Move::from_str("E2").unwrap(), Move::E2);
            assert_eq!(Move::from_str("M2").unwrap(), Move::M2);
            assert_eq!(Move::from_str("S2").unwrap(), Move::S2);

            assert_eq!(Move::from_str("E'").unwrap(), Move::E3);
            assert_eq!(Move::from_str("M'").unwrap(), Move::M3);
            assert_eq!(Move::from_str("S'").unwrap(), Move::S3);

            assert_eq!(Move::from_str("E3").unwrap(), Move::E3);
            assert_eq!(Move::from_str("M3").unwrap(), Move::M3);
            assert_eq!(Move::from_str("S3").unwrap(), Move::S3);
        }

        #[test]
        fn lowercase_moves_not_supported() {
            assert!(Move::from_str("u").is_err());
            assert!(Move::from_str("r").is_err());
            assert!(Move::from_str("f").is_err());
            assert!(Move::from_str("d").is_err());
            assert!(Move::from_str("l").is_err());
            assert!(Move::from_str("b").is_err());
        }

        #[test]
        fn wide_move_max_num_layers() {
            assert!(Move::from_str("65535Fw").is_ok());
            assert!(Move::from_str("65536Fw").is_err());
        }

        #[test]
        fn invalid_wide_move() {
            assert!(Move::from_str("-1Bw2").is_err());
            assert!(Move::from_str("0Bw'").is_err());
            assert!(Move::from_str("1Lw2").is_err());
            assert!(Move::from_str("65536Uw'").is_err());
        }

        #[test]
        fn empty_string() {
            assert!(Move::from_str("").is_err());
        }

        #[test]
        fn whitespace() {
            assert!(Move::from_str(" ").is_err());
            assert!(Move::from_str("\t").is_err());
            assert!(Move::from_str("\n").is_err());

            assert!(Move::from_str("R ").is_err());
            assert!(Move::from_str("D'\t").is_err());
            assert!(Move::from_str("\nB").is_err());
        }

        #[test]
        fn zero_turns() {
            assert!(Move::from_str("R0").is_err());
            assert!(Move::from_str("U0").is_err());
            assert!(Move::from_str("F0").is_err());
            assert!(Move::from_str("L0").is_err());
            assert!(Move::from_str("D0").is_err());
            assert!(Move::from_str("B0").is_err());
        }

        #[test]
        fn more_than_3_turns() {
            assert!(Move::from_str("R256").is_err());
            assert!(Move::from_str("U7").is_err());
            assert!(Move::from_str("F4").is_err());
            assert!(Move::from_str("L4").is_err());
            assert!(Move::from_str("D8").is_err());
            assert!(Move::from_str("B5").is_err());
        }
    }
}
