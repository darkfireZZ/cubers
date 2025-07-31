use {
    criterion::{Criterion, SamplingMode, criterion_group, criterion_main},
    cubers::{
        alg::Move,
        rubiks3x3x3::{
            Rubiks3x3x3,
            two_phase::{
                CornerPermutationSymmetryReductionTable, FlipsliceSymmetryReductionTable,
                MoveTable, Phase1PatternDatabase, Phase2PatternDatabase,
            },
        },
    },
    rand::{Rng, SeedableRng, distr::Uniform},
    rand_chacha::ChaCha8Rng,
    std::{hint::black_box, time::Instant},
};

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

criterion_group!(
    rubiks3x3x3_group,
    random_face_moves,
    move_table_new,
    phase_1_pattern_database_new,
    phase_2_pattern_database_new
);
