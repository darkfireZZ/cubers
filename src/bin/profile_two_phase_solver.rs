#[cfg(feature = "profiling")]
use {
    cubers::rubiks3x3x3::TwoPhaseSolver,
    rand::{Rng, SeedableRng},
    rand_chacha::ChaCha8Rng,
    std::hint::black_box,
};

#[cfg(feature = "profiling")]
fn main() {
    const REPS: usize = 100;

    eprint!("Initializing solver...");
    let mut solver = TwoPhaseSolver::new_multi_threaded();
    eprintln!(" done");
    solver.disable_timeout();
    solver.set_max_solution_length(19);

    #[expect(clippy::inconsistent_digit_grouping)]
    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_13_11_56);
    for _ in 0..REPS {
        let cube = rng.random();
        black_box(solver.solve(black_box(&cube)));
    }
}

#[cfg(not(feature = "profiling"))]
fn main() {
    eprintln!("Run with --features profiling");
}
