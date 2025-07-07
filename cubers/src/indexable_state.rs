//! Contains [`IndexableState`].

// TODO: Currently, this trait is used, but all the implementors could also just implement the
// functions directly.
// Doing so may be cleaner for the user.
// Remove this trait!

/// An object type that can be mapped one-to-one to an index in a contiguous range.
///
/// Properties:
/// - All indices less or equal to [`Self::MAX_INDEX`] can be mapped to a state.
/// - This is a bijective map. That is, every state corresponds to exactly one index and
///   vice-versa.
pub trait IndexableState {
    /// The maximal index any state will be mapped to.
    const MAX_INDEX: usize;

    /// Convert the object to an index.
    ///
    /// # Panics
    ///
    /// Panics if `index` is larger than [`Self::MAX_INDEX`].
    fn from_index(index: usize) -> Self;

    /// Create an object from an index.
    ///
    /// The returned index will not exceed [`Self::MAX_INDEX`].
    fn to_index(&self) -> usize;
}

/// Test suite to validate an implementation of [`IndexableState`].
#[cfg(test)]
macro_rules! indexable_state_tests {
    { $struct:ty } => {
        mod indexable_state {
            #[allow(unused_imports)]
            use {
                crate::IndexableState,
                super::*,
            };

            #[test]
            fn bijective() {
                for index in 0..=<$struct as IndexableState>::MAX_INDEX {
                    let bijected = <$struct as IndexableState>::from_index(index).to_index();
                    assert_eq!(index, bijected);
                }
            }

            #[test]
            #[should_panic]
            fn out_of_bounds_panics() {
                if <$struct as IndexableState>::MAX_INDEX.saturating_add(1) == <$struct as IndexableState>::MAX_INDEX {
                    panic!("all indices are valid");
                } else {
                    <$struct as IndexableState>::from_index(<$struct as IndexableState>::MAX_INDEX + 1);
                }
            }
        }
    }
}
#[cfg(test)]
pub(crate) use indexable_state_tests;
