use {
    criterion::{BatchSize, Criterion, criterion_group, criterion_main},
    cubers::{
        alg::Move,
        rubiks3x3x3::{
            Rubiks3x3x3,
            two_phase::{
                self, CornerPermutationSymmetryReductionTable, FlipsliceSymmetryReductionTable,
                MoveTable, Phase1PatternDatabase, Phase2PatternDatabase,
            },
        },
    },
    rand::{Rng, SeedableRng, distr::Uniform},
    rand_chacha::ChaCha8Rng,
    std::{hint::black_box, time::Instant},
};

/// Scrambles for 1000 of the hardest 3x3x3 configurations.
///
/// Each of the configuration takes at least 20 moves to solve (in half turn metric).
/// The file with the scrambles was obtained from <https://cube20.org/distance20s/>, a website by
/// Tomas Rokicki, Herbert Kociemba, Morley Davidson and John Dethridge.
const HARD_CONFIGURATIONS_STR: &'static str = include_str!("hard_configurations_1000.txt");

fn get_hard_3x3x3_configurations() -> Vec<Rubiks3x3x3> {
    HARD_CONFIGURATIONS_STR
        .lines()
        .map(|line| {
            let alg = line
                .as_bytes()
                .chunks(2)
                .map(|chunk| match (chunk[0], chunk[1]) {
                    (b'U', b'1') => Move::U1,
                    (b'U', b'2') => Move::U2,
                    (b'U', b'3') => Move::U3,
                    (b'R', b'1') => Move::R1,
                    (b'R', b'2') => Move::R2,
                    (b'R', b'3') => Move::R3,
                    (b'F', b'1') => Move::F1,
                    (b'F', b'2') => Move::F2,
                    (b'F', b'3') => Move::F3,
                    (b'D', b'1') => Move::D1,
                    (b'D', b'2') => Move::D2,
                    (b'D', b'3') => Move::D3,
                    (b'L', b'1') => Move::L1,
                    (b'L', b'2') => Move::L2,
                    (b'L', b'3') => Move::L3,
                    (b'B', b'1') => Move::B1,
                    (b'B', b'2') => Move::B2,
                    (b'B', b'3') => Move::B3,
                    _ => unreachable!(),
                });
            Rubiks3x3x3::new().apply_alg(alg).unwrap()
        })
        .collect()
}

pub fn random_face_moves(c: &mut Criterion) {
    // TODO: Replace these by a constant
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
    c.bench_function("rubiks3x3x3::Rubiks3x3x3::apply_move (face move)", |b| {
        b.iter_custom(|count| {
            let moves = ChaCha8Rng::seed_from_u64(2025_07_27_09_34)
                .sample_iter(Uniform::new(0, moves.len()).unwrap())
                .map(|move_idx: usize| moves[move_idx])
                .take(count as usize)
                .collect::<Vec<_>>();
            let mut cube = Rubiks3x3x3::new();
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
    c.bench_function("rubiks3x3x3::MoveTable::new", |b| {
        b.iter(|| MoveTable::new())
    });
}

pub fn phase_1_pattern_database_new(c: &mut Criterion) {
    let move_table = MoveTable::new();
    let symmetry_reduction_table = FlipsliceSymmetryReductionTable::new();
    let mut group = c.benchmark_group("phase_1_pattern_database_new");
    group.sample_size(10);
    group.bench_function("rubiks3x3x3::two_phase::Phase1PatternDatabase::new", |b| {
        b.iter(|| Phase1PatternDatabase::new(&move_table, &symmetry_reduction_table))
    });
    group.finish();
}

pub fn phase_2_pattern_database_new(c: &mut Criterion) {
    let move_table = MoveTable::new();
    let symmetry_reduction_table = CornerPermutationSymmetryReductionTable::new();
    let mut group = c.benchmark_group("phase_2_pattern_database_new");
    group.sample_size(10);
    group.bench_function("rubiks3x3x3::two_phase::Phase2PatternDatabase::new", |b| {
        b.iter(|| Phase2PatternDatabase::new(&move_table, &symmetry_reduction_table))
    });
    group.finish();
}

pub fn two_phase_solver_solve(c: &mut Criterion) {
    let hard_confs = get_hard_3x3x3_configurations();

    let mut solver = two_phase::Solver::new();
    solver.disable_timeout();

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);

    let mut group = c.benchmark_group("rubiks3x3x3::two_phase::Solver");

    solver.accept_first_solution();
    group.bench_function("accept_first+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    solver.set_max_solution_length(24);
    group.bench_function("sub_24+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    solver.set_max_solution_length(23);
    group.bench_function("sub_23+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    solver.set_max_solution_length(22);
    group.bench_function("sub_22+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    let mut counter;

    counter = 0;
    solver.accept_first_solution();
    group.bench_function("accept_first+hard", |b| {
        b.iter_batched(
            || {
                counter += 1;
                &hard_confs[counter % hard_confs.len()]
            },
            |cube: &Rubiks3x3x3| solver.solve(cube),
            BatchSize::SmallInput,
        )
    });

    counter = 0;
    solver.set_max_solution_length(24);
    group.bench_function("sub_24+hard", |b| {
        b.iter_batched(
            || {
                counter += 1;
                &hard_confs[counter % hard_confs.len()]
            },
            |cube: &Rubiks3x3x3| solver.solve(cube),
            BatchSize::SmallInput,
        )
    });

    counter = 0;
    solver.set_max_solution_length(23);
    group.bench_function("sub_23+hard", |b| {
        b.iter_batched(
            || {
                counter += 1;
                &hard_confs[counter % hard_confs.len()]
            },
            |cube: &Rubiks3x3x3| solver.solve(cube),
            BatchSize::SmallInput,
        )
    });

    counter = 0;
    solver.set_max_solution_length(22);
    group.bench_function("sub_22+hard", |b| {
        b.iter_batched(
            || {
                counter += 1;
                &hard_confs[counter % hard_confs.len()]
            },
            |cube: &Rubiks3x3x3| solver.solve(cube),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

criterion_group!(
    rubiks3x3x3_group,
    random_face_moves,
    move_table_new,
    phase_1_pattern_database_new,
    phase_2_pattern_database_new,
    two_phase_solver_solve,
);
