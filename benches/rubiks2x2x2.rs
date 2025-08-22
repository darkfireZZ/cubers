use {
    criterion::{Criterion, criterion_group},
    cubers::{
        alg::{ApplyMove, Move},
        rubiks2x2x2::{OptimalSolver, Rubiks2x2x2},
        rubiksNxNxN::moves,
    },
    rand::{Rng, SeedableRng, distr::Uniform},
    rand_chacha::ChaCha8Rng,
    std::{hint::black_box, time::Instant},
};

pub fn random_face_moves(c: &mut Criterion) {
    let moves = [
        moves::U1,
        moves::U2,
        moves::U3,
        moves::R1,
        moves::R2,
        moves::R3,
        moves::F1,
        moves::F2,
        moves::F3,
        moves::D1,
        moves::D2,
        moves::D3,
        moves::L1,
        moves::L2,
        moves::L3,
        moves::B1,
        moves::B2,
        moves::B3,
    ];
    c.bench_function("rubiks2x2x2::Rubiks2x2x2::apply_move_mut", |b| {
        b.iter_custom(|count| {
            let moves = ChaCha8Rng::seed_from_u64(2025_07_09_21_24)
                .sample_iter(Uniform::new(0, moves.len()).unwrap())
                .map(|move_idx: usize| moves[move_idx])
                .take(count as usize)
                .collect::<Vec<_>>();
            let mut cube = Rubiks2x2x2::new();
            let before = Instant::now();
            for mov in black_box(moves) {
                cube.apply_move_mut(black_box(mov));
            }
            black_box(cube);
            let after = Instant::now();
            after - before
        })
    });
}

pub fn distance_table_solver_new(c: &mut Criterion) {
    c.bench_function("rubiks2x2x2::OptimalSolver::new", |b| {
        b.iter(|| OptimalSolver::new())
    });
}

pub fn distance_table_solver_fixed(c: &mut Criterion) {
    let solver = OptimalSolver::new();
    c.bench_function("rubiks2x2x2::OptimalSolver::solve--fixed", |b| {
        b.iter_custom(|count| {
            let cubes = ChaCha8Rng::seed_from_u64(2025_06_29_22_53)
                .random_iter()
                .take(count as usize)
                .map(|cube: Rubiks2x2x2| Rubiks2x2x2::from(cube.to_fixed_isomorphic()))
                .collect::<Vec<_>>();
            let before = Instant::now();
            for cube in black_box(cubes) {
                black_box(solver.solve(black_box(&cube)));
            }
            let after = Instant::now();
            after - before
        })
    });
}

pub fn distance_table_solver_arbitrary(c: &mut Criterion) {
    let solver = OptimalSolver::new();
    c.bench_function("rubiks2x2x2::OptimalSolver::solve--arbitrary", |b| {
        b.iter_custom(|count| {
            let cubes = ChaCha8Rng::seed_from_u64(2025_06_29_22_53)
                .random_iter()
                .take(count as usize)
                .collect::<Vec<_>>();
            let before = Instant::now();
            for cube in black_box(cubes) {
                black_box(solver.solve(black_box(&cube)));
            }
            let after = Instant::now();
            after - before
        })
    });
}

criterion_group!(
    rubiks2x2x2_group,
    random_face_moves,
    distance_table_solver_new,
    distance_table_solver_fixed,
    distance_table_solver_arbitrary,
);
