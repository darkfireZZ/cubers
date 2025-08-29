#![doc = include_str!("../README.md")]
#![warn(missing_docs)]
// Disable some default clippy lints
#![expect(clippy::needless_range_loop, reason = "I don't like this lint")]
#![expect(clippy::module_inception, reason = "I don't like this lint")]
#![expect(clippy::op_ref, reason = "Generates a bunch of false positives")]
#![allow(
    clippy::inconsistent_digit_grouping,
    reason = "Many false positives in cfg(test)"
)]
// Enable clippy::pedantic lints, but disable some that are too aggressive
#![warn(clippy::pedantic)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::copy_iterator,
    clippy::semicolon_if_nothing_returned,
    clippy::similar_names,
    clippy::struct_field_names,
    clippy::too_many_lines
)]
// Enable some additional useful lints from the clippy::restrictions group
#![warn(
    clippy::allow_attributes,
    clippy::assertions_on_result_states,
    clippy::dbg_macro,
    clippy::print_stderr,
    clippy::print_stdout,
    clippy::pub_without_shorthand,
    clippy::todo,
    clippy::undocumented_unsafe_blocks,
    clippy::unimplemented,
    clippy::unused_result_ok,
    clippy::use_debug
)]

// ======= public types ======= //

pub mod alg;

// ======= submodules ======= //

pub mod groups;

pub mod rubiks2x2x2;

pub mod rubiks3x3x3;

#[expect(non_snake_case)]
pub mod rubiksNxNxN;

// This is currently public, because parts of it are used in doc tests.
// TODO: This should not be public.
#[doc(hidden)]
pub mod utils;
