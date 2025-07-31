use {
    cubers::{
        alg::Alg,
        rubiks3x3x3::{Rubiks3x3x3, two_phase::Solver},
    },
    std::time::Duration,
};

fn main() {
    let mut solver = Solver::new();
    solver.set_timeout(Duration::from_secs(10));
    eprintln!("solver initialized");

    let j_perm = "R U R' F' R U R' U' R' F R2 U' R' U'"
        .parse::<Alg>()
        .unwrap();
    let cube = Rubiks3x3x3::new().apply_alg(&j_perm).unwrap();
    let solution = Alg::from_moves(solver.solve(&cube).unwrap());
    println!("J perm: {solution}");

    let superflip = "M' U M' U M' U M' U x y' M' U M' U M' U M' U x y' M' U M' U M' U M' U x y'"
        .parse::<Alg>()
        .unwrap();
    let cube = Rubiks3x3x3::new().apply_alg(&superflip).unwrap();
    let solution = Alg::from_moves(solver.solve(&cube).unwrap());
    println!("superflip: {solution}");
}
