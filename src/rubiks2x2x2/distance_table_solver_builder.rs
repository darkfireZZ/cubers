use crate::rubiks2x2x2::{DistanceTable, DistanceTableSolver, MoveTable};

/// Returned by [`DistanceTableSolver::build`].
///
/// A [`DistanceTableSolver`] requires both a [`MoveTable`] and a [`DistanceTable`].
/// By using the [`with_move_table`](DistanceTableSolverBuilder::with_move_table) and
/// [`with_distance_table`](DistanceTableSolverBuilder::with_distance_table) functions, existing
/// tables can be reused, thus avoiding expensive operations.
/// Any table that is not provided will be freshly created when
/// [`finish`](DistanceTableSolverBuilder::finish) is called.
#[derive(Clone, Debug)]
pub struct DistanceTableSolverBuilder {
    move_table: Option<MoveTable>,
    distance_table: Option<DistanceTable>,
}

impl DistanceTableSolverBuilder {
    /// Create a new [`DistanceTableSolverBuilder`].
    pub(crate) fn new() -> Self {
        Self {
            move_table: None,
            distance_table: None,
        }
    }

    /// Reuse an existing [`MoveTable`].
    #[must_use]
    pub fn with_move_table(mut self, move_table: MoveTable) -> Self {
        self.move_table = Some(move_table);
        self
    }

    /// Reuse an existing [`DistanceTable`].
    #[must_use]
    pub fn with_distance_table(mut self, distance_table: DistanceTable) -> Self {
        self.distance_table = Some(distance_table);
        self
    }

    /// Finish building the [`DistanceTableSolver`].
    ///
    /// [`MoveTable`] or [`DistanceTable`] will be constructed if they have not been provided
    /// using the [`with_move_table`](DistanceTableSolverBuilder::with_move_table) and
    /// [`with_distance_table`](DistanceTableSolverBuilder::with_distance_table) functions
    /// respectively.
    pub fn finish(self) -> DistanceTableSolver {
        let move_table = self.move_table.unwrap_or_else(MoveTable::new);
        DistanceTableSolver {
            distance_table: self
                .distance_table
                .unwrap_or_else(|| DistanceTable::new(&move_table)),
            move_table,
        }
    }
}
