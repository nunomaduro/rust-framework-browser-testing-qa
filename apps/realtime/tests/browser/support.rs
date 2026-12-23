use std::sync::Arc;

pub use app::Hub;
pub use laravel::testing::prelude::*;

/// The test's hub, which the test reads and acts on as the server would.
pub fn hub(app: &Application) -> Arc<Hub> {
    app.swap(Hub::default())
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
