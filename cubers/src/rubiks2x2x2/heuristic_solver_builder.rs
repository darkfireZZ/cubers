use crate::rubiks2x2x2::{HeuristicSolver, MoveTable, PatternDatabase};

/// Returned by [`HeuristicSolver::build`].
///
/// Allows reusing move table and pattern database.
#[derive(Clone, Debug)]
pub struct HeuristicSolverBuilder {
    move_table: Option<MoveTable>,
    pattern_db: Option<PatternDatabase>,
}

impl HeuristicSolverBuilder {
    pub(crate) fn new() -> Self {
        Self {
            move_table: None,
            pattern_db: None,
        }
    }

    pub fn with_move_table(mut self, move_table: MoveTable) -> Self {
        self.move_table = Some(move_table);
        self
    }

    pub fn with_pattern_database(mut self, pattern_db: PatternDatabase) -> Self {
        self.pattern_db = Some(pattern_db);
        self
    }

    pub fn finish(self) -> HeuristicSolver {
        let move_table = self.move_table.unwrap_or_else(MoveTable::new);
        HeuristicSolver {
            pattern_db: self
                .pattern_db
                .unwrap_or_else(|| PatternDatabase::new(move_table.clone())),
            move_table,
        }
    }
}
