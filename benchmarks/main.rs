#![expect(clippy::inconsistent_digit_grouping)]

use criterion::criterion_main;

mod rubiks2x2x2;
mod rubiks3x3x3;

criterion_main!(
    rubiks2x2x2::rubiks2x2x2_group,
    rubiks3x3x3::rubiks3x3x3_group,
    rubiks3x3x3::moves_measurements_group,
);
