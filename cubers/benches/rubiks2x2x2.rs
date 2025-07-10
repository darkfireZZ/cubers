use {
    criterion::{Criterion, criterion_group, criterion_main},
    cubers::{
        alg::Move,
        rubiks2x2x2::{
            DistanceTable, DistanceTableSolver, Fixed2x2x2, HeuristicSolver, MoveTable,
            PatternDatabase, Rubiks2x2x2,
        },
    },
    rand::{Rng, SeedableRng, distr::Uniform},
    rand_chacha::ChaCha8Rng,
    std::{hint::black_box, time::Instant},
};

pub fn random_face_moves(c: &mut Criterion) {
    let moves = [
        Move::U1,
        Move::U2,
        Move::U3,
        Move::R1,
        Move::R2,
        Move::R3,
        Move::F1,
        Move::F2,
        Move::F3,
        Move::D1,
        Move::D2,
        Move::D3,
        Move::L1,
        Move::L2,
        Move::L3,
        Move::B1,
        Move::B2,
        Move::B3,
    ];
    c.bench_function("rubiks2x2x2::Rubiks2x2x2::apply_move", |b| {
        b.iter_custom(|count| {
            let moves = ChaCha8Rng::seed_from_u64(2025_07_09_21_24)
                .sample_iter(Uniform::new(0, moves.len()).unwrap())
                .map(|move_idx: usize| moves[move_idx])
                .take(count as usize)
                .collect::<Vec<_>>();
            let mut cube = Rubiks2x2x2::new();
            let before = Instant::now();
            for mov in moves {
                cube = cube.apply_move(black_box(mov)).unwrap();
            }
            let after = Instant::now();
            after - before
        })
    });
}

pub fn random_face_moves_fixed(c: &mut Criterion) {
    let moves = [
        Move::U1,
        Move::U2,
        Move::U3,
        Move::R1,
        Move::R2,
        Move::R3,
        Move::F1,
        Move::F2,
        Move::F3,
    ];
    c.bench_function("rubiks2x2x2::Fixed2x2x2::apply_move", |b| {
        b.iter_custom(|count| {
            let moves = ChaCha8Rng::seed_from_u64(2025_07_09_21_24)
                .sample_iter(Uniform::new(0, moves.len()).unwrap())
                .map(|move_idx: usize| moves[move_idx])
                .take(count as usize)
                .collect::<Vec<_>>();
            let mut cube = Fixed2x2x2::new();
            let before = Instant::now();
            for mov in moves {
                cube = cube.apply_move(black_box(mov)).unwrap();
            }
            let after = Instant::now();
            after - before
        })
    });
}

pub fn move_table_new(c: &mut Criterion) {
    c.bench_function("rubiks2x2x2::MoveTable::new", |b| {
        b.iter(|| MoveTable::new())
    });
}

pub fn pattern_database_new(c: &mut Criterion) {
    let move_table = MoveTable::new();
    c.bench_function("rubiks2x2x2::PatternDatabase::new", |b| {
        b.iter(|| PatternDatabase::new(move_table.clone()))
    });
}

pub fn distance_table_new(c: &mut Criterion) {
    let move_table = MoveTable::new();
    c.bench_function("rubiks2x2x2::DistanceTable::new", |b| {
        b.iter(|| DistanceTable::new(move_table.clone()))
    });
}

pub fn heuristic_solver(c: &mut Criterion) {
    let solver = HeuristicSolver::build().finish();
    c.bench_function("rubiks2x2x2::HeuristicSolver::solve", |b| {
        b.iter_custom(|count| {
            let cubes = ChaCha8Rng::seed_from_u64(2025_06_27)
                .random_iter()
                .take(count as usize)
                .collect::<Vec<_>>();
            let before = Instant::now();
            for cube in cubes {
                solver.solve_fixed(black_box(&cube));
            }
            let after = Instant::now();
            after - before
        })
    });
}

pub fn distance_table_solver(c: &mut Criterion) {
    let solver = DistanceTableSolver::build().finish();
    c.bench_function("rubiks2x2x2::DistanceTableSolver::solve", |b| {
        b.iter_custom(|count| {
            let cubes = ChaCha8Rng::seed_from_u64(2025_06_29_22_53)
                .random_iter()
                .take(count as usize)
                .collect::<Vec<_>>();
            let before = Instant::now();
            for cube in cubes {
                solver.solve_fixed(black_box(&cube));
            }
            let after = Instant::now();
            after - before
        })
    });
}

criterion_group!(
    rubiks2x2x2_group,
    random_face_moves,
    random_face_moves_fixed,
    move_table_new,
    pattern_database_new,
    distance_table_new,
    heuristic_solver,
    distance_table_solver,
);
