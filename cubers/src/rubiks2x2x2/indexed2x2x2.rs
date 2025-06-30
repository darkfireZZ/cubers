#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Indexed2x2x2 {
    pub orientation: u16,
    pub permutation: u16,
}

impl Indexed2x2x2 {
    /// The identity element of the 2x2x2 Rubik's Cube group. This is the solved cube.
    pub const IDENTITY: Self = Self {
        orientation: 0,
        permutation: 0,
    };
}
