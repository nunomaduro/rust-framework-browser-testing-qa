use std::sync::Arc;

pub use app::Kitchen;
pub use laravel::testing::prelude::*;
pub use Mode::{Plain, Script};

/// How the page runs: with its script, or as a browser without JavaScript would run it, from
/// pages the server sends without their scripts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Script,
    Plain,
}

/// The test's kitchen, whose recipes and switches the test reads and flips.
pub fn kitchen(app: &Application) -> Arc<Kitchen> {
    app.swap(Kitchen::default())
}

/// What a failing kitchen says.
pub const BUSY: &str = "The kitchen is busy. Nothing changed, so try again.";

/// Generate one test per row, each calling `$check` with the row's arguments.
macro_rules! cases {
    ($check:path { $($name:ident: ($($argument:expr),* $(,)?),)* }) => {
        $(
            #[laravel::test]
            async fn $name(app: Application) {
                $check(app, $($argument),*).await;
            }
        )*
    };
}
pub(crate) use cases;
