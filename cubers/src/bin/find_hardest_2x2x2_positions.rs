//! Find algs that generate the 2644 11-move positions (in half turn metric).

use cubers::rubiks2x2x2::{DistanceTable, DistanceTableSolver, Fixed2x2x2, MoveTable};

fn main() {
    let move_table = MoveTable::new();
    let distance_table = DistanceTable::new(move_table.clone());
    let distance_table_solver = DistanceTableSolver::build()
        .with_move_table(move_table)
        .with_distance_table(distance_table.clone())
        .finish();
    let mut count = 0;
    for index in 0..Fixed2x2x2::NUM_STATES as u32 {
        let cube = Fixed2x2x2::from_index(index);
        if distance_table.distance_fixed(&cube) == 11 {
            let alg = distance_table_solver.solve_fixed(&cube);
            // Technically we should reverse `alg`, but since the inverse of every 11-move state is
            // also an 11-move state, we will also iterate through all 11-move states if we don't
            // reverse it.
            println!("{alg}");
            count += 1;
        }
    }
    assert_eq!(count, 2644);
}
