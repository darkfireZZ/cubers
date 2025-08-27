use {
    crate::{
        alg::{self, ApplyMove, InvalidMove},
        groups::CubeSymmetry,
        rubiks2x2x2::{Rubiks2x2x2, moves},
        rubiks3x3x3::{self, Rubiks3x3x3},
        rubiksNxNxN::Move,
    },
    std::fmt::{self, Debug, Display, Formatter},
};

// TODO: Add way to create a MoveKind apart from FromStr

/// A kind of move that can be applied to an N×N×N Rubik's Cube.
///
/// [`MoveKind`] may be any of the following:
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
///   An (optional) integer `n > 1` succeeded by any of `{"Uw", "Rw", "Fw", "Lw", "Dw", "Bw"}`
///   indicating a move of the `n` outermost layers from the top, right, front, left, bottom and
///   back respectively.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct MoveKind {
    pub(crate) inner: MoveKindInternal,
}

impl MoveKind {
    /// Face turn of the upper layer.
    pub const U: MoveKind = MoveKind {
        inner: MoveKindInternal::FaceTurn(Face::U),
    };
    /// Face turn of the right layer.
    pub const R: MoveKind = MoveKind {
        inner: MoveKindInternal::FaceTurn(Face::R),
    };
    /// Face turn of the front layer.
    pub const F: MoveKind = MoveKind {
        inner: MoveKindInternal::FaceTurn(Face::F),
    };
    /// Face turn of the bottom layer.
    pub const D: MoveKind = MoveKind {
        inner: MoveKindInternal::FaceTurn(Face::D),
    };
    /// Face turn of the left layer.
    pub const L: MoveKind = MoveKind {
        inner: MoveKindInternal::FaceTurn(Face::L),
    };
    /// Face turn of the back layer.
    pub const B: MoveKind = MoveKind {
        inner: MoveKindInternal::FaceTurn(Face::B),
    };

    /// Equator slice turn (E-slice).
    pub const E: MoveKind = MoveKind {
        inner: MoveKindInternal::SliceTurn(Slice::E),
    };
    /// Middle slice turn (M-slice).
    pub const M: MoveKind = MoveKind {
        inner: MoveKindInternal::SliceTurn(Slice::M),
    };
    /// Standing slice turn (S-slice).
    pub const S: MoveKind = MoveKind {
        inner: MoveKindInternal::SliceTurn(Slice::S),
    };

    /// Rotation around the x-axis.
    pub const X: MoveKind = MoveKind {
        inner: MoveKindInternal::Rotation(Axis::X),
    };
    /// Rotation around the y-axis.
    pub const Y: MoveKind = MoveKind {
        inner: MoveKindInternal::Rotation(Axis::Y),
    };
    /// Rotation around the z-axis.
    pub const Z: MoveKind = MoveKind {
        inner: MoveKindInternal::Rotation(Axis::Z),
    };
}

impl alg::MoveKind for MoveKind {
    const ORDER: i16 = 4;

    fn parse(s: &mut &str) -> Option<Self> {
        let kind = match s.as_bytes().first()? {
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
                if s.as_bytes().get(1) == Some(&b'w') {
                    *s = &s[2..];
                    MoveKindInternal::OuterBlockMove {
                        face,
                        num_layers: 2,
                    }
                } else {
                    *s = &s[1..];
                    MoveKindInternal::FaceTurn(face)
                }
            }
            /* outer block moves */
            b'0'..=b'9' => {
                let face_pos = s.find(['U', 'R', 'F', 'L', 'D', 'B'])?;
                let num_layers = s[..face_pos].parse().ok()?;
                if num_layers < 2 {
                    return None;
                }
                let face = match s.as_bytes().get(face_pos)? {
                    b'U' => Face::U,
                    b'R' => Face::R,
                    b'F' => Face::F,
                    b'D' => Face::D,
                    b'L' => Face::L,
                    b'B' => Face::B,
                    _ => {
                        return None;
                    }
                };
                if *s.as_bytes().get(face_pos + 1)? != b'w' {
                    return None;
                }
                *s = &s[face_pos + 2..];

                MoveKindInternal::OuterBlockMove { face, num_layers }
            }
            /* rotations */
            b'x' => {
                *s = &s[1..];
                MoveKindInternal::Rotation(Axis::X)
            }
            b'y' => {
                *s = &s[1..];
                MoveKindInternal::Rotation(Axis::Y)
            }
            b'z' => {
                *s = &s[1..];
                MoveKindInternal::Rotation(Axis::Z)
            }
            /* slice moves */
            b'E' => {
                *s = &s[1..];
                MoveKindInternal::SliceTurn(Slice::E)
            }
            b'M' => {
                *s = &s[1..];
                MoveKindInternal::SliceTurn(Slice::M)
            }
            b'S' => {
                *s = &s[1..];
                MoveKindInternal::SliceTurn(Slice::S)
            }
            _ => {
                return None;
            }
        };
        Some(Self { inner: kind })
    }
}

impl Debug for MoveKind {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        Display::fmt(&self.inner, f)
    }
}

impl Display for MoveKind {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        Display::fmt(&self.inner, f)
    }
}

/* ============== helper structs ============== */

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum MoveKindInternal {
    // TODO: Combine FaceTurn and OuterBlockMove into one?
    FaceTurn(Face),
    OuterBlockMove { face: Face, num_layers: u16 },
    Rotation(Axis),
    SliceTurn(Slice),
}

impl Display for MoveKindInternal {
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
            Self::SliceTurn(slice) => Display::fmt(&slice, f),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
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
    U = 0,
    R = 1,
    F = 2,
    D = 3,
    L = 4,
    B = 5,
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
    E = 0,
    M = 1,
    S = 2,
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

impl ApplyMove<MoveKind> for Rubiks2x2x2 {
    fn try_apply_move_mut(&mut self, mov: Move) -> Result<&mut Self, InvalidMove<MoveKind>> {
        let turn = match mov.kind().inner {
            MoveKindInternal::FaceTurn(face) => match (face, mov.turns()) {
                (Face::U, 1) => moves::U1,
                (Face::U, 2) => moves::U2,
                (Face::U, -1) => moves::U3,
                (Face::R, 1) => moves::R1,
                (Face::R, 2) => moves::R2,
                (Face::R, -1) => moves::R3,
                (Face::F, 1) => moves::F1,
                (Face::F, 2) => moves::F2,
                (Face::F, -1) => moves::F3,
                (Face::D, 1) => moves::D1,
                (Face::D, 2) => moves::D2,
                (Face::D, -1) => moves::D3,
                (Face::L, 1) => moves::L1,
                (Face::L, 2) => moves::L2,
                (Face::L, -1) => moves::L3,
                (Face::B, 1) => moves::B1,
                (Face::B, 2) => moves::B2,
                (Face::B, -1) => moves::B3,
                _ => unreachable!("move is normalized"),
            },
            MoveKindInternal::OuterBlockMove { .. } => {
                return Err(InvalidMove::new(mov, "cannot apply wide moves to 2x2x2"));
            }
            MoveKindInternal::SliceTurn(_) => {
                return Err(InvalidMove::new(mov, "cannot apply slice moves to 2x2x2"));
            }
            MoveKindInternal::Rotation(axis) => match (axis, mov.turns()) {
                (Axis::X, 1) => moves::X1,
                (Axis::X, 2) => moves::X2,
                (Axis::X, -1) => moves::X3,
                (Axis::Y, 1) => moves::Y1,
                (Axis::Y, 2) => moves::Y2,
                (Axis::Y, -1) => moves::Y3,
                (Axis::Z, 1) => moves::Z1,
                (Axis::Z, 2) => moves::Z2,
                (Axis::Z, -1) => moves::Z3,
                _ => unreachable!("move is normalized"),
            },
        };
        *self *= turn;
        Ok(self)
    }
}

impl ApplyMove<MoveKind> for rubiks3x3x3::Edges {
    fn try_apply_move_mut(&mut self, mov: Move) -> Result<&mut Self, InvalidMove<MoveKind>> {
        let turn = match mov.kind().inner {
            MoveKindInternal::FaceTurn(face) => match (face, mov.turns()) {
                (Face::U, 1) => Self::U1,
                (Face::U, 2) => Self::U2,
                (Face::U, -1) => Self::U3,
                (Face::R, 1) => Self::R1,
                (Face::R, 2) => Self::R2,
                (Face::R, -1) => Self::R3,
                (Face::F, 1) => Self::F1,
                (Face::F, 2) => Self::F2,
                (Face::F, -1) => Self::F3,
                (Face::D, 1) => Self::D1,
                (Face::D, 2) => Self::D2,
                (Face::D, -1) => Self::D3,
                (Face::L, 1) => Self::L1,
                (Face::L, 2) => Self::L2,
                (Face::L, -1) => Self::L3,
                (Face::B, 1) => Self::B1,
                (Face::B, 2) => Self::B2,
                (Face::B, -1) => Self::B3,
                _ => unreachable!("move is normalized"),
            },
            MoveKindInternal::OuterBlockMove { face, num_layers } => {
                if num_layers != 2 {
                    return Err(InvalidMove::new(
                        mov,
                        "cannot move more than 2 layers on 3x3x3",
                    ));
                }
                debug_assert_eq!(num_layers, 2);
                match (face, mov.turns()) {
                    (Face::U, 1) => Self::U1 * Self::E3,
                    (Face::U, 2) => Self::U2 * Self::E2,
                    (Face::U, -1) => Self::U3 * Self::E1,
                    (Face::R, 1) => Self::R1 * Self::M3,
                    (Face::R, 2) => Self::R2 * Self::M2,
                    (Face::R, -1) => Self::R3 * Self::M1,
                    (Face::F, 1) => Self::F1 * Self::S1,
                    (Face::F, 2) => Self::F2 * Self::S2,
                    (Face::F, -1) => Self::F3 * Self::S3,
                    (Face::D, 1) => Self::D1 * Self::E1,
                    (Face::D, 2) => Self::D2 * Self::E2,
                    (Face::D, -1) => Self::D3 * Self::E3,
                    (Face::L, 1) => Self::L1 * Self::M1,
                    (Face::L, 2) => Self::L2 * Self::M2,
                    (Face::L, -1) => Self::L3 * Self::M3,
                    (Face::B, 1) => Self::B1 * Self::S3,
                    (Face::B, 2) => Self::B2 * Self::S2,
                    (Face::B, -1) => Self::B3 * Self::S1,
                    _ => unreachable!("move is normalized"),
                }
            }
            MoveKindInternal::Rotation(axis) => match (axis, mov.turns()) {
                (Axis::X, 1) => Self::X1,
                (Axis::X, 2) => Self::X2,
                (Axis::X, -1) => Self::X3,
                (Axis::Y, 1) => Self::Y1,
                (Axis::Y, 2) => Self::Y2,
                (Axis::Y, -1) => Self::Y3,
                (Axis::Z, 1) => Self::Z1,
                (Axis::Z, 2) => Self::Z2,
                (Axis::Z, -1) => Self::Z3,
                _ => unreachable!("move is normalized"),
            },
            MoveKindInternal::SliceTurn(slice) => match (slice, mov.turns()) {
                (Slice::E, 1) => Self::E1,
                (Slice::E, 2) => Self::E2,
                (Slice::E, -1) => Self::E3,
                (Slice::M, 1) => Self::M1,
                (Slice::M, 2) => Self::M2,
                (Slice::M, -1) => Self::M3,
                (Slice::S, 1) => Self::S1,
                (Slice::S, 2) => Self::S2,
                (Slice::S, -1) => Self::S3,
                _ => unreachable!("move is normalized"),
            },
        };
        *self *= turn;
        Ok(self)
    }
}

impl ApplyMove<MoveKind> for Rubiks3x3x3 {
    // FIXME: This function could be more thoroughly tested (especially wide moves and slice moves)
    fn try_apply_move_mut(&mut self, mov: Move) -> Result<&mut Self, InvalidMove<MoveKind>> {
        self.edges.try_apply_move_mut(mov)?;

        match mov.kind().inner {
            MoveKindInternal::FaceTurn(_) | MoveKindInternal::Rotation(_) => {
                self.corners
                    .try_apply_move_mut(mov)
                    .expect("move is legal, because there was no error when applying it to edges");
            }
            MoveKindInternal::SliceTurn(_) => (),
            MoveKindInternal::OuterBlockMove { face, num_layers } => {
                // num_layers should always be 2 here because edges.apply_move will return an
                // error if num_layers is > 2
                debug_assert_eq!(num_layers, 2);
                self.corners
                    .try_apply_move_mut(Move::new(
                        MoveKind {
                            inner: MoveKindInternal::FaceTurn(face),
                        },
                        mov.turns(),
                    ))
                    .expect("move is legal, because there was no error when applying it to edges");
            }
        }

        let rot = match mov.kind().inner {
            MoveKindInternal::FaceTurn(_) => self.centers,
            MoveKindInternal::Rotation(axis) => match (axis, mov.turns()) {
                (Axis::X, 1) => CubeSymmetry::X1,
                (Axis::X, 2) => CubeSymmetry::X2,
                (Axis::X, -1) => CubeSymmetry::X3,
                (Axis::Y, 1) => CubeSymmetry::Y1,
                (Axis::Y, 2) => CubeSymmetry::Y2,
                (Axis::Y, -1) => CubeSymmetry::Y3,
                (Axis::Z, 1) => CubeSymmetry::Z1,
                (Axis::Z, 2) => CubeSymmetry::Z2,
                (Axis::Z, -1) => CubeSymmetry::Z3,
                _ => unreachable!("move is normalized"),
            },
            MoveKindInternal::SliceTurn(slice) => match (slice, mov.turns()) {
                (Slice::E, 1) => CubeSymmetry::Y3,
                (Slice::E, 2) => CubeSymmetry::Y2,
                (Slice::E, -1) => CubeSymmetry::Y1,
                (Slice::M, 1) => CubeSymmetry::X3,
                (Slice::M, 2) => CubeSymmetry::X2,
                (Slice::M, -1) => CubeSymmetry::X1,
                (Slice::S, 1) => CubeSymmetry::Z1,
                (Slice::S, 2) => CubeSymmetry::Z2,
                (Slice::S, -1) => CubeSymmetry::Z3,
                _ => unreachable!("move is normalized"),
            },
            MoveKindInternal::OuterBlockMove { face, num_layers } => {
                // num_layers should always be 2 here because edges.apply_move will return an
                // error if num_layers is > 2
                debug_assert_eq!(num_layers, 2);
                match (face, mov.turns()) {
                    (Face::U, 1) | (Face::D, -1) => CubeSymmetry::Y1,
                    (Face::U | Face::D, 2) => CubeSymmetry::Y2,
                    (Face::U, -1) | (Face::D, 1) => CubeSymmetry::Y3,
                    (Face::R, 1) | (Face::L, -1) => CubeSymmetry::X1,
                    (Face::R | Face::L, 2) => CubeSymmetry::X2,
                    (Face::R, -1) | (Face::L, 1) => CubeSymmetry::X3,
                    (Face::F, 1) | (Face::B, -1) => CubeSymmetry::Z1,
                    (Face::F | Face::B, 2) => CubeSymmetry::Z2,
                    (Face::F, -1) | (Face::B, 1) => CubeSymmetry::Z3,
                    _ => unreachable!("move is normalized"),
                }
            }
        };
        self.centers *= rot;

        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use {super::*, std::str::FromStr};

    #[test]
    fn face_turn_to_string() {
        assert_eq!(MoveKind::U.to_string(), "U");
        assert_eq!(MoveKind::R.to_string(), "R");
        assert_eq!(MoveKind::F.to_string(), "F");
        assert_eq!(MoveKind::D.to_string(), "D");
        assert_eq!(MoveKind::L.to_string(), "L");
        assert_eq!(MoveKind::B.to_string(), "B");
    }

    #[test]
    fn slice_move_to_string() {
        assert_eq!(MoveKind::E.to_string(), "E");
        assert_eq!(MoveKind::M.to_string(), "M");
        assert_eq!(MoveKind::S.to_string(), "S");
    }

    #[test]
    fn rotation_to_string() {
        assert_eq!(MoveKind::X.to_string(), "x");
        assert_eq!(MoveKind::Y.to_string(), "y");
        assert_eq!(MoveKind::Z.to_string(), "z");
    }

    #[test]
    fn wide_move_to_string() {
        assert_eq!(Move::from_str("Uw'").unwrap().to_string(), "Uw'");
        assert_eq!(Move::from_str("Rw2").unwrap().to_string(), "Rw2");
        assert_eq!(Move::from_str("Fw").unwrap().to_string(), "Fw");
        assert_eq!(Move::from_str("Dw2").unwrap().to_string(), "Dw2");
        assert_eq!(Move::from_str("Lw1").unwrap().to_string(), "Lw");
        assert_eq!(Move::from_str("Bw'").unwrap().to_string(), "Bw'");

        assert_eq!(Move::from_str("2Uw2").unwrap().to_string(), "Uw2");
        assert_eq!(Move::from_str("3Rw2").unwrap().to_string(), "3Rw2");
        assert_eq!(Move::from_str("4Fw").unwrap().to_string(), "4Fw");
        assert_eq!(Move::from_str("7Dw'").unwrap().to_string(), "7Dw'");
        assert_eq!(Move::from_str("12345Lw").unwrap().to_string(), "12345Lw");
        assert_eq!(Move::from_str("2Bw3").unwrap().to_string(), "Bw'");
    }

    mod from_str {
        use super::*;

        #[test]
        fn face_moves() {
            assert_eq!(Move::from_str("U").unwrap().kind(), MoveKind::U);
            assert_eq!(Move::from_str("R").unwrap().kind(), MoveKind::R);
            assert_eq!(Move::from_str("F").unwrap().kind(), MoveKind::F);
            assert_eq!(Move::from_str("D").unwrap().kind(), MoveKind::D);
            assert_eq!(Move::from_str("L").unwrap().kind(), MoveKind::L);
            assert_eq!(Move::from_str("B").unwrap().kind(), MoveKind::B);
        }

        #[test]
        fn slice_moves() {
            assert_eq!(Move::from_str("E").unwrap().kind(), MoveKind::E);
            assert_eq!(Move::from_str("M").unwrap().kind(), MoveKind::M);
            assert_eq!(Move::from_str("S").unwrap().kind(), MoveKind::S);
        }

        #[test]
        fn lowercase_moves_not_supported() {
            Move::from_str("u").unwrap_err();
            Move::from_str("r").unwrap_err();
            Move::from_str("f").unwrap_err();
            Move::from_str("d").unwrap_err();
            Move::from_str("l").unwrap_err();
            Move::from_str("b").unwrap_err();
        }

        #[test]
        fn wide_move_max_num_layers() {
            Move::from_str("65535Fw").unwrap();
            Move::from_str("65536Fw").unwrap_err();
        }

        #[test]
        fn invalid_wide_move() {
            Move::from_str("-1Bw").unwrap_err();
            Move::from_str("0Bw").unwrap_err();
            Move::from_str("1Lw").unwrap_err();
            Move::from_str("65536Uw").unwrap_err();
        }

        #[test]
        fn empty_string() {
            Move::from_str("").unwrap_err();
        }

        #[test]
        fn whitespace() {
            Move::from_str(" ").unwrap_err();
            Move::from_str("\t").unwrap_err();
            Move::from_str("\n").unwrap_err();

            Move::from_str("R ").unwrap_err();
            Move::from_str("D\t").unwrap_err();
            Move::from_str("\nB").unwrap_err();
        }
    }
}
