use {
    criterion::{Criterion, criterion_group, criterion_main},
    cubers::rubiks2x2x2::{
        DistanceTable, MoveTable, PatternDatabase,
        solvers::{DistanceTableSolver, HeuristicSolver},
    },
    rand::{Rng, SeedableRng},
    rand_chacha::ChaCha8Rng,
    std::{hint::black_box, time::Instant},
};

pub fn move_table_new(c: &mut Criterion) {
    c.bench_function("construct move table", |b| b.iter(|| MoveTable::new()));
}

pub fn pattern_database_new(c: &mut Criterion) {
    let move_table = MoveTable::new();
    c.bench_function("construct pattern database", |b| {
        b.iter(|| PatternDatabase::new(move_table.clone()))
    });
}

pub fn distance_table_new(c: &mut Criterion) {
    let move_table = MoveTable::new();
    c.bench_function("construct distance table", |b| {
        b.iter(|| DistanceTable::new(move_table.clone()))
    });
}

pub fn heuristic_solver(c: &mut Criterion) {
    let solver = HeuristicSolver::build().finish();
    c.bench_function("heuristic solver", |b| {
        b.iter_custom(|count| {
            let cubes = ChaCha8Rng::seed_from_u64(2025_06_27)
                .random_iter()
                .take(count as usize)
                .collect::<Vec<_>>();
            let before = Instant::now();
            for cube in cubes {
                solver.solve(black_box(&cube));
            }
            let after = Instant::now();
            after - before
        })
    });
}

pub fn distance_table_solver(c: &mut Criterion) {
    let solver = DistanceTableSolver::build().finish();
    c.bench_function("distance table solver", |b| {
        b.iter_custom(|count| {
            let cubes = ChaCha8Rng::seed_from_u64(2025_06_29_22_53)
                .random_iter()
                .take(count as usize)
                .collect::<Vec<_>>();
            let before = Instant::now();
            for cube in cubes {
                solver.solve(black_box(&cube));
            }
            let after = Instant::now();
            after - before
        })
    });
}

criterion_group!(
    benches,
    move_table_new,
    pattern_database_new,
    distance_table_new,
    heuristic_solver,
    distance_table_solver,
);
criterion_main!(benches);
