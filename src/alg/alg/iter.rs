use {
    crate::alg::{Alg, IntoIter, Move, MoveKind},
    std::{iter::FusedIterator, marker::PhantomData},
};

// For now, [`Iter`] just clones the [`Alg`] and delegates to [`IntoIter`].
// This makes the implementation very simple, but comes at the possible cost of performance.
//
// Changing the internal implementation should not require a breaking API change in the future.
// This is why we store a [`PhantomData`] with the lifetime of the alg.
// In this way, we could change the implementation to store a reference to the [`Alg`] being
// iterated.

/// An iterator over the moves of an [`Alg`].
///
/// This `struct` is created by [`Alg::iter()`].
/// See its documentation for more.
#[derive(Clone, Debug)]
pub struct Iter<'a, M: MoveKind> {
    inner: IntoIter<M>,
    phantom: PhantomData<&'a Alg<M>>,
}

impl<'a, M: MoveKind> Iter<'a, M> {
    pub(super) fn new(alg: &'a Alg<M>) -> Self {
        Self {
            inner: IntoIter::new(alg.clone()),
            phantom: PhantomData,
        }
    }
}

impl<M: MoveKind> Iterator for Iter<'_, M> {
    type Item = Move<M>;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }
}

impl<M: MoveKind> FusedIterator for Iter<'_, M> {}
