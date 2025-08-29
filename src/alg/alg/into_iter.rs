use {
    super::{AlgItem, Repeatable},
    crate::alg::{Alg, Move, MoveKind},
    std::iter::FusedIterator,
};

// FIXME: Use [`Rc`] to avoid clones maybe? This could avoid sooo many allocations & improve
//        performance.

// FIXME: We could implement an approximate size_hint.
//        Maybe even [`ExactSizeIterator`]?
//        If you do this, don't forget to also add these features to the borrowed [`Iter`]
//        implementation.

/// An iterator over the moves of an [`Alg`].
///
/// This `struct` is created by [`Alg::into_iter()`].
/// See its documentation for more.
#[derive(Debug, Clone)]
pub struct IntoIter<M: MoveKind> {
    /// Stack of pending [`AlgItem`]s.
    ///
    /// Layout:
    /// - Items are stored **in reverse order** (right-to-left). The end of the [`Vec`] is the top
    ///   of the stack.
    ///   Calling `pop()` returns the next [`AlgItem`] in the left-to-right order of the original
    ///   algorithm.
    /// - This representation makes it cheap to expand grouped constructs (commutators, conjugates,
    ///   groups) by pushing their expanded sequence onto the stack so the iterator can continue
    ///   producing [`Move`]s.
    ///
    /// Example:
    /// if the original algorithm items are `[A, B, C]`, this [`Vec`] will contain `[C, B, A]`.
    /// Popping returns `A`, then `B`, then `C`.
    item_stack: Vec<AlgItem<M>>,
}

impl<M: MoveKind> IntoIter<M> {
    pub(super) fn new(alg: Alg<M>) -> Self {
        let mut item_stack = alg.items;
        item_stack.reverse();
        Self { item_stack }
    }

    fn expand_commutator(&mut self, lhs_alg: Alg<M>, rhs_alg: Alg<M>, inverse: bool) {
        let first;
        let second;
        if inverse {
            first = rhs_alg;
            second = lhs_alg;
        } else {
            first = lhs_alg;
            second = rhs_alg;
        }
        self.item_stack.push(AlgItem {
            elem: Repeatable::Group(second.clone()),
            reps: -1,
        });
        self.item_stack.push(AlgItem {
            elem: Repeatable::Group(first.clone()),
            reps: -1,
        });
        self.item_stack.push(AlgItem {
            elem: Repeatable::Group(second),
            reps: 1,
        });
        self.item_stack.push(AlgItem {
            elem: Repeatable::Group(first),
            reps: 1,
        });
    }

    fn expand_conjugate(&mut self, lhs_alg: Alg<M>, rhs_alg: Alg<M>, inverse: bool) {
        self.item_stack.push(AlgItem {
            elem: Repeatable::Group(lhs_alg.clone()),
            reps: -1,
        });
        self.item_stack.push(AlgItem {
            elem: Repeatable::Group(rhs_alg),
            reps: if inverse { -1 } else { 1 },
        });
        self.item_stack.push(AlgItem {
            elem: Repeatable::Group(lhs_alg),
            reps: 1,
        });
    }

    fn expand_alg(&mut self, mut alg: Alg<M>, inverse: bool) {
        if inverse {
            let prev_len = self.item_stack.len();
            self.item_stack.append(&mut alg.items);
            for item in &mut self.item_stack[prev_len..] {
                item.inverse();
            }
        } else {
            self.item_stack.extend(alg.items.into_iter().rev());
        }
    }
}

impl<M: MoveKind> Iterator for IntoIter<M> {
    type Item = Move<M>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let item = self.item_stack.pop()?;
            if let Repeatable::MoveKind(move_kind) = item.elem {
                return Some(Move::new(move_kind, item.reps));
            }
            debug_assert_ne!(item.reps, 0);
            if item.reps > 1 {
                self.item_stack.push(AlgItem {
                    elem: item.elem.clone(),
                    reps: item.reps - 1,
                });
            } else if item.reps < -1 {
                self.item_stack.push(AlgItem {
                    elem: item.elem.clone(),
                    reps: item.reps + 1,
                });
            }
            let inverse = item.reps < 0;
            match item.elem {
                Repeatable::Commutator(lhs_alg, rhs_alg) => {
                    self.expand_commutator(lhs_alg, rhs_alg, inverse)
                }
                Repeatable::Conjugate(lhs_alg, rhs_alg) => {
                    self.expand_conjugate(lhs_alg, rhs_alg, inverse)
                }
                Repeatable::Group(alg) => self.expand_alg(alg, inverse),
                Repeatable::MoveKind(_) => unreachable!(),
            }
        }
    }
}

impl<M: MoveKind> FusedIterator for IntoIter<M> {}
