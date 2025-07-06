use {
    criterion::{Criterion, criterion_group, criterion_main},
    cubers::rubiks3x3x3::MoveTable,
};

pub fn move_table_new(c: &mut Criterion) {
    c.bench_function("rubiks3x3x3::MoveTable::new", |b| {
        b.iter(|| MoveTable::new())
    });
}

criterion_group!(rubiks3x3x3_group, move_table_new);
