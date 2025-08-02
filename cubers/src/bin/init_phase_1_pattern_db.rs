use {
    cubers::rubiks3x3x3::two_phase::{MoveTable, Phase1PatternDatabase},
    std::hint::black_box,
};

fn main() {
    let move_table = MoveTable::new();
    black_box(Phase1PatternDatabase::new(&move_table));
}
