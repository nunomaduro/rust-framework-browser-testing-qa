use std::path::PathBuf;
use std::sync::Arc;

pub use app::Journal;
pub use laravel::testing::prelude::*;

/// The test's journal, which the test reads and changes as the server would.
pub fn journal(app: &Application) -> Arc<Journal> {
    app.swap(Journal::default())
}

/// A file of `size` bytes for the test to attach, in a directory of the test's own.
pub fn fixture(test: &str, name: &str, size: usize) -> PathBuf {
    let directory = std::env::temp_dir().join("inertia-vue-fixtures").join(test);
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(name);
    std::fs::write(&path, "x".repeat(size)).unwrap();
    path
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
