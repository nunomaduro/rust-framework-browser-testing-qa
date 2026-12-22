use std::sync::Arc;

pub use app::Hall;
pub use laravel::testing::prelude::*;

/// The test's hall, whose seats the test sets.
pub fn hall(app: &Application) -> Arc<Hall> {
    app.swap(Hall::default())
}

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
