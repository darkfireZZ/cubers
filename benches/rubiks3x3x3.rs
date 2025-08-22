use {
    criterion::{
        BatchSize, Criterion, Throughput, criterion_group,
        measurement::{Measurement, ValueFormatter},
    },
    cubers::{
        alg::{ApplyMove, Move},
        rubiks3x3x3::{
            Rubiks3x3x3, TwoPhaseSolver,
            two_phase::{MoveTable, Phase1PatternDatabase, Phase2PatternDatabase},
        },
        rubiksNxNxN::moves,
    },
    rand::{Rng, SeedableRng, distr::Uniform},
    rand_chacha::ChaCha8Rng,
    std::{
        cell::LazyCell,
        fs::{self, File},
        hint::black_box,
        io::{self, BufReader, BufWriter},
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
                    (b'U', b'1') => moves::U1,
                    (b'U', b'2') => moves::U2,
                    (b'U', b'3') => moves::U3,
                    (b'R', b'1') => moves::R1,
                    (b'R', b'2') => moves::R2,
                    (b'R', b'3') => moves::R3,
                    (b'F', b'1') => moves::F1,
                    (b'F', b'2') => moves::F2,
                    (b'F', b'3') => moves::F3,
                    (b'D', b'1') => moves::D1,
                    (b'D', b'2') => moves::D2,
                    (b'D', b'3') => moves::D3,
                    (b'L', b'1') => moves::L1,
                    (b'L', b'2') => moves::L2,
                    (b'L', b'3') => moves::L3,
                    (b'B', b'1') => moves::B1,
                    (b'B', b'2') => moves::B2,
                    (b'B', b'3') => moves::B3,
                    _ => unreachable!(),
                });
            Rubiks3x3x3::from_alg(alg)
        })
        .collect()
}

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
    c.bench_function(
        "rubiks3x3x3::Rubiks3x3x3::apply_move_mut (face move)",
        |b| {
            b.iter_custom(|count| {
                let moves = ChaCha8Rng::seed_from_u64(2025_07_27_09_34)
                    .sample_iter(Uniform::new(0, moves.len()).unwrap())
                    .map(|move_idx: usize| moves[move_idx])
                    .take(count as usize)
                    .collect::<Vec<_>>();
                let mut cube = Rubiks3x3x3::new();
                let before = Instant::now();
                for mov in black_box(moves) {
                    cube.apply_move_mut(black_box(mov));
                }
                black_box(cube);
                let after = Instant::now();
                after - before
            })
        },
    );
}

fn init_two_phase_solver() -> io::Result<TwoPhaseSolver> {
    const TABLES_PATH: &str = "two_phase.data";
    if fs::exists(TABLES_PATH).unwrap() {
        let mut reader = BufReader::new(File::open(TABLES_PATH)?);
        TwoPhaseSolver::deserialize(&mut reader)
    } else {
        let solver = TwoPhaseSolver::new_multi_threaded();
        let mut writer = BufWriter::new(File::create_new(TABLES_PATH)?);
        solver.serialize(&mut writer)?;
        Ok(solver)
    }
}

const SOLVER: LazyCell<TwoPhaseSolver> = LazyCell::new(|| init_two_phase_solver().unwrap());

pub fn move_table_new(c: &mut Criterion) {
    c.bench_function("rubiks3x3x3::two_phase::MoveTable::new", |b| {
        b.iter(|| MoveTable::new())
    });
}

pub fn phase_1_pattern_database_new(c: &mut Criterion) {
    let move_table = MoveTable::new();
    let mut group = c.benchmark_group("phase_1_pattern_database_new");
    group.sample_size(10);
    group.bench_function("rubiks3x3x3::two_phase::Phase1PatternDatabase::new", |b| {
        b.iter(|| Phase1PatternDatabase::new(&move_table))
    });
    group.finish();
}

pub fn phase_2_pattern_database_new(c: &mut Criterion) {
    let move_table = MoveTable::new();
    let mut group = c.benchmark_group("phase_2_pattern_database_new");
    group.sample_size(10);
    group.bench_function("rubiks3x3x3::two_phase::Phase2PatternDatabase::new", |b| {
        b.iter(|| Phase2PatternDatabase::new(&move_table))
    });
    group.finish();
}

pub fn two_phase_solver_solve(c: &mut Criterion) {
    let hard_confs = get_hard_3x3x3_configurations();

    let mut solver = SOLVER.clone();

    solver.disable_timeout();

    let mut group = c.benchmark_group("rubiks3x3x3::TwoPhaseSolver--times");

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

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_max_solution_length(21);
    group.bench_function("sub_21+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_max_solution_length(20);
    group.bench_function("sub_20+random", |b| {
        b.iter_batched(
            || rng.random::<Rubiks3x3x3>(),
            |cube: Rubiks3x3x3| solver.solve(&cube),
            BatchSize::SmallInput,
        )
    });

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_max_solution_length(19);
    group.bench_function("sub_19+random", |b| {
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

    counter = 0;
    solver.set_max_solution_length(21);
    group.bench_function("sub_21+hard", |b| {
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
    solver.set_max_solution_length(20);
    group.bench_function("sub_20+hard", |b| {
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

    let mut group = c.benchmark_group("rubiks3x3x3::TwoPhaseSolver--timeout");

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

    let mut solver = SOLVER.clone();

    let mut group = c.benchmark_group("rubiks3x3x3::TwoPhaseSolver--moves");

    let mut rng = ChaCha8Rng::seed_from_u64(2025_08_01_13_51);
    solver.set_optimal_solver();
    solver.set_timeout(Duration::from_millis(10));
    group.bench_function("10ms+random", |b| {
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
    solver.set_optimal_solver();
    solver.set_timeout(Duration::from_millis(1));
    group.bench_function("1ms+random", |b| {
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
    solver.set_optimal_solver();
    solver.set_timeout(Duration::from_micros(100));
    group.bench_function("100µs+random", |b| {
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
    solver.set_optimal_solver();
    solver.set_timeout(Duration::from_millis(10));
    group.bench_function("10ms+hard", |b| {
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
    solver.set_optimal_solver();
    solver.set_timeout(Duration::from_millis(1));
    group.bench_function("1ms+hard", |b| {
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
    solver.set_optimal_solver();
    solver.set_timeout(Duration::from_micros(100));
    group.bench_function("100µs+hard", |b| {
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

    group.finish();
}

criterion_group!(
    name = moves_measurements_group;
    config = measure_moves();
    targets = two_phase_solver_solve_measure_moves
);
