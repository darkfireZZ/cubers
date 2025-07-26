use {
    crate::groups::CubeSymmetry,
    std::{default::Default, iter::FusedIterator},
};

/// An iterator over the elements of [`CubeSymmetry`].
///
/// Returned by [`CubeSymmetry::iter_elements`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct IterElements {
    index: u8,
}

impl IterElements {
    /// Create a new [`IterElements`].
    pub(crate) const fn new() -> Self {
        Self { index: 0 }
    }
}

impl Default for IterElements {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for IterElements {
    type Item = CubeSymmetry;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < CubeSymmetry::ORDER as u8 {
            let ret = Some(CubeSymmetry::from_index(self.index));
            self.index += 1;
            ret
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = CubeSymmetry::ORDER - (self.index as usize);
        (len, Some(len))
    }
}

impl ExactSizeIterator for IterElements {}

impl FusedIterator for IterElements {}
