use {
    criterion::{
        BatchSize, Criterion, Throughput, criterion_group,
        measurement::{Measurement, ValueFormatter},
    },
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
    std::{
        hint::black_box,
        time::{Duration, Instant},
    },
};

#[derive(Debug)]
pub struct MovesMeasurement;

impl Measurement for MovesMeasurement {
    type Intermediate = usize;
    type Value = usize;

    fn start(&self) -> Self::Intermediate {
        panic!(
            "No automatic measurement possible, use MovesMeasurement in conjunction with Bencher::iter_custom"
        );
    }

    fn end(&self, _i: Self::Intermediate) -> Self::Value {
        panic!(
            "No automatic measurement possible, use MovesMeasurement in conjunction with Bencher::iter_custom"
        );
    }

    fn add(&self, v1: &Self::Value, v2: &Self::Value) -> Self::Value {
        *v1 + *v2
    }

    fn zero(&self) -> Self::Value {
        0
    }

    fn to_f64(&self, value: &Self::Value) -> f64 {
        *value as f64
    }

    fn formatter(&self) -> &dyn ValueFormatter {
        &MovesFormatter
    }
}

#[derive(Debug)]
struct MovesFormatter;

impl ValueFormatter for MovesFormatter {
    fn scale_values(&self, _typical_value: f64, _values: &mut [f64]) -> &'static str {
        "moves"
    }

    fn scale_throughputs(
        &self,
        _typical_value: f64,
        _throughput: &Throughput,
        _values: &mut [f64],
    ) -> &'static str {
        unimplemented!()
    }

    fn scale_for_machines(&self, _values: &mut [f64]) -> &'static str {
        "moves"
    }
}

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

    eprint!("initializing two-phase solver...");
    let mut solver = two_phase::Solver::new();
    eprintln!(" done");

    solver.disable_timeout();

    let mut group = c.benchmark_group("rubiks3x3x3::two_phase::Solver--times");

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.accept_first_solution();
    group.bench_function("accept_first+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_max_solution_length(24);
    group.bench_function("sub_24+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_max_solution_length(23);
    group.bench_function("sub_23+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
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

    let mut group = c.benchmark_group("rubiks3x3x3::two_phase::Solver--timeout");

    solver.set_optimal_solver();

    counter = 0;
    solver.set_timeout(Duration::from_millis(10));
    group.bench_function("10ms", |b| {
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
    solver.set_timeout(Duration::from_millis(1));
    group.bench_function("1ms", |b| {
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
    solver.set_timeout(Duration::from_micros(100));
    group.bench_function("100µs", |b| {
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
    solver.set_timeout(Duration::from_micros(10));
    group.bench_function("10µs", |b| {
        b.iter_batched(
            || {
                counter += 1;
                &hard_confs[counter % hard_confs.len()]
            },
            |cube: &Rubiks3x3x3| solver.solve(cube),
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(
    rubiks3x3x3_group,
    random_face_moves,
    move_table_new,
    phase_1_pattern_database_new,
    phase_2_pattern_database_new,
    two_phase_solver_solve,
);

fn measure_moves() -> Criterion<MovesMeasurement> {
    Criterion::default().with_measurement(MovesMeasurement)
}

fn two_phase_solver_solve_measure_moves(c: &mut Criterion<MovesMeasurement>) {
    let hard_confs = get_hard_3x3x3_configurations();

    eprint!("initializing two-phase solver...");
    let mut solver = two_phase::Solver::new();
    eprintln!(" done");

    let mut group = c.benchmark_group("rubiks3x3x3::two_phase::Solver--moves");

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.accept_first_solution();
    solver.disable_timeout();
    group.bench_function("accept_first+inf_time+random", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube: Rubiks3x3x3 = rng.random();
                let solution = solver.solve(&cube);
                total_len += solution.len();
            }
            total_len
        })
    });

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_max_solution_length(24);
    solver.disable_timeout();
    group.bench_function("sub_24+inf_time+random", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube: Rubiks3x3x3 = rng.random();
                let solution = solver.solve(&cube);
                total_len += solution.len();
            }
            total_len
        })
    });

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_max_solution_length(23);
    solver.disable_timeout();
    group.bench_function("sub_23+inf_time+random", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube: Rubiks3x3x3 = rng.random();
                let solution = solver.solve(&cube);
                total_len += solution.len();
            }
            total_len
        })
    });

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_max_solution_length(22);
    solver.disable_timeout();
    group.bench_function("sub_22+inf_time+random", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube: Rubiks3x3x3 = rng.random();
                let solution = solver.solve(&cube);
                total_len += solution.len();
            }
            total_len
        })
    });

    let mut counter;

    counter = 0;
    solver.accept_first_solution();
    solver.disable_timeout();
    group.bench_function("accept_first+inf_time+hard", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube = &hard_confs[counter % hard_confs.len()];
                counter += 1;
                let solution = solver.solve(cube);
                total_len += solution.len();
            }
            total_len
        })
    });

    counter = 0;
    solver.set_max_solution_length(24);
    solver.disable_timeout();
    group.bench_function("sub_24+inf_time+hard", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube = &hard_confs[counter % hard_confs.len()];
                counter += 1;
                let solution = solver.solve(cube);
                total_len += solution.len();
            }
            total_len
        })
    });

    counter = 0;
    solver.set_max_solution_length(23);
    solver.disable_timeout();
    group.bench_function("sub_23+inf_time+hard", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube = &hard_confs[counter % hard_confs.len()];
                counter += 1;
                let solution = solver.solve(cube);
                total_len += solution.len();
            }
            total_len
        })
    });

    counter = 0;
    solver.set_max_solution_length(22);
    solver.disable_timeout();
    group.bench_function("sub_22+inf_time+hard", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube = &hard_confs[counter % hard_confs.len()];
                counter += 1;
                let solution = solver.solve(cube);
                total_len += solution.len();
            }
            total_len
        })
    });

    /*
    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_optimal_solver
    solver.set_timeout(Duration::from_millis(100));
    group.bench_function("optimal_solver+100ms+random", |b| {
        b.iter_custom(|iters| {
            let mut total_len = 0;
            for _ in 0..iters {
                let cube: Rubiks3x3x3 = rng.random();
                let solution = solver.solve(&cube);
                total_len += solution.len();
            }
            total_len
        })
    });
    */

    group.finish();
}

criterion_group!(
    name = moves_measurements_group;
    config = measure_moves();
    targets = two_phase_solver_solve_measure_moves
);
