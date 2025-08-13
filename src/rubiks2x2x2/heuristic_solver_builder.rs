use crate::rubiks2x2x2::{HeuristicSolver, MoveTable, PatternDatabase};

/// Returned by [`HeuristicSolver::build`].
///
/// A [`HeuristicSolver`] requires both a [`MoveTable`] and a [`PatternDatabase`].
/// By using the [`with_move_table`](HeuristicSolverBuilder::with_move_table) and
/// [`with_distance_table`](HeuristicSolverBuilder::with_pattern_database) functions, existing
/// tables can be reused, thus avoiding expensive operations.
/// Any table that is not provided will be freshly created when
/// [`finish`](HeuristicSolverBuilder::finish) is called.
#[derive(Clone, Debug)]
pub struct HeuristicSolverBuilder {
    move_table: Option<MoveTable>,
    pattern_db: Option<PatternDatabase>,
}

impl HeuristicSolverBuilder {
    /// Create a new [`HeuristicSolverBuilder`].
    pub(crate) fn new() -> Self {
        Self {
            move_table: None,
            pattern_db: None,
        }
    }

    /// Reuse an existing [`MoveTable`].
    #[must_use]
    pub fn with_move_table(mut self, move_table: MoveTable) -> Self {
        self.move_table = Some(move_table);
        self
    }

    /// Reuse an existing [`PatternDatabase`].
    #[must_use]
    pub fn with_pattern_database(mut self, pattern_db: PatternDatabase) -> Self {
        self.pattern_db = Some(pattern_db);
        self
    }

    /// Finish building the [`HeuristicSolver`].
    ///
    /// [`MoveTable`] or [`PatternDatabase`] will be constructed if they have not been provided
    /// using the [`with_move_table`](HeuristicSolverBuilder::with_move_table) and
    /// [`with_distance_table`](HeuristicSolverBuilder::with_pattern_database) functions
    /// respectively.
    pub fn finish(self) -> HeuristicSolver {
        let move_table = self.move_table.unwrap_or_else(MoveTable::new);
        HeuristicSolver {
            pattern_db: self
                .pattern_db
                .unwrap_or_else(|| PatternDatabase::new(&move_table)),
            move_table,
        }
    }
}
