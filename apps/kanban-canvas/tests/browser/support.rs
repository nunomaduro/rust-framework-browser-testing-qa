use std::sync::Arc;

pub use app::Board;
pub use laravel::testing::prelude::*;

/// The test's board, which the test reads as the server has it.
pub fn board(app: &Application) -> Arc<Board> {
    app.swap(Board::default())
}
