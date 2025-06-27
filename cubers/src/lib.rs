#![allow(clippy::needless_range_loop, reason = "I don't like this lint")]
#![allow(clippy::op_ref, reason = "Generates a bunch of false positives")]

pub mod alg;

mod cyclic_group_product;
pub use cyclic_group_product::CyclicGroupProduct;

mod indexable_state;
pub use indexable_state::IndexableState;

mod orientation;
pub use orientation::Orientation;

mod permutation;
pub use permutation::Permutation;

pub mod rubiks2x2x2;

pub mod utils;
