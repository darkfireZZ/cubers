use crate::rubiks2x2x2::{DistanceTable, DistanceTableSolver, MoveTable};

/// Returned by [`DistanceTableSolver::build`].
///
/// Allows reusing move table and distance table.
#[derive(Clone, Debug)]
pub struct DistanceTableSolverBuilder {
    move_table: Option<MoveTable>,
    distance_table: Option<DistanceTable>,
}

impl DistanceTableSolverBuilder {
    pub(crate) fn new() -> Self {
        Self {
            move_table: None,
            distance_table: None,
        }
    }

    pub fn with_move_table(mut self, move_table: MoveTable) -> Self {
        self.move_table = Some(move_table);
        self
    }

    pub fn with_distance_table(mut self, distance_table: DistanceTable) -> Self {
        self.distance_table = Some(distance_table);
        self
    }

    pub fn finish(self) -> DistanceTableSolver {
        let move_table = self.move_table.unwrap_or_else(MoveTable::new);
        DistanceTableSolver {
            distance_table: self
                .distance_table
                .unwrap_or_else(|| DistanceTable::new(move_table.clone())),
            move_table,
        }
    }
}
