use {
    cubers::rubiks3x3x3::two_phase::{
        FlipsliceSymmetryReductionTable, MoveTable, Phase1PatternDatabase,
    },
    std::hint::black_box,
};

fn main() {
    let move_table = MoveTable::new();
    let symmetry_reduction_table = FlipsliceSymmetryReductionTable::new();
    black_box(Phase1PatternDatabase::new(
        &move_table,
        &symmetry_reduction_table,
    ));
}
