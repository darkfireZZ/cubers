use {
    cubers::{
        alg::Alg,
        rubiks3x3x3::{Rubiks3x3x3, two_phase::Solver},
    },
    std::time::Duration,
};

fn main() {
    let j_perm = "R U R' F' R U R' U' R' F R2 U' R' U'"
        .parse::<Alg>()
        .unwrap();
    let cube = Rubiks3x3x3::new().apply_alg(&j_perm).unwrap();
    let mut solver = Solver::new();
    eprintln!("solver initialized");
    solver.set_timeout(Duration::from_millis(100));
    let solution = Alg::from_moves(solver.solve(&cube));
    println!("solution: {solution}");
}
