pub use laravel::storage::{self, FakeDisk};
pub use laravel::testing::prelude::*;

/// Fake both disks, so uploads land in the test's own temporary directories.
pub fn disks() -> (FakeDisk, FakeDisk) {
    (
        storage::fake("public").expect("the public disk should fake"),
        storage::fake("local").expect("the local disk should fake"),
    )
}

pub fn fixture(name: &str) -> String {
    format!("tests/fixtures/{name}")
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
