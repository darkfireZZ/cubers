#![allow(clippy::needless_range_loop, reason = "I don't like this lint")]
#![allow(clippy::op_ref, reason = "Generates a bunch of false positives")]
#![warn(missing_docs)]

pub mod alg;

pub mod groups;

mod indexable_state;
pub use indexable_state::IndexableState;

pub mod rubiks2x2x2;

pub mod rubiks3x3x3;

pub mod utils;
