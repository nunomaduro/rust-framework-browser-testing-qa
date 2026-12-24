use std::future::IntoFuture;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub use app::{Drive, Person};
use futures_util::FutureExt;
pub use laravel::testing::prelude::*;

pub const BUDGET: u32 = 2;
pub const ROADMAP: u32 = 3;
pub const PHOTO: u32 = 4;
pub const MEETING: u32 = 5;

/// The test's drive, which the test reads as the server has it.
pub fn drive(app: &Application) -> Arc<Drive> {
    app.swap(Drive::default())
}

/// A drive whose trash holds the files with these ids.
pub fn drive_with_trash(app: &Application, trashed: &[u32]) -> Arc<Drive> {
    let drive = drive(app);
    for file in drive.all().iter_mut().filter(|file| trashed.contains(&file.id)) {
        file.trashed = true;
    }

    drive
}

pub fn row(id: u32) -> String {
    format!("[data-test=file-{id}]")
}

/// The button that opens a row's menu.
pub fn more(id: u32) -> String {
    format!("[data-test=file-{id}] .more")
}

/// The button that opens the share dialog for a row.
pub fn share(id: u32) -> String {
    format!("[data-test=file-{id}] .share")
}

/// Run steps that may fail, and return the first line of the failure and how long it took.
///
/// A `#[should_panic]` test can check only the first failure of a test, and not what the page looks like after it.
pub async fn failure(steps: impl IntoFuture) -> Option<(String, Duration)> {
    let started = Instant::now();
    let panic = AssertUnwindSafe(async { drop(steps.await) }).catch_unwind().await.err()?;
    let message = panic.downcast_ref::<String>().cloned().unwrap_or_default();

    Some((message.lines().next().unwrap_or_default().to_owned(), started.elapsed()))
}

/// Generate one test per row, each calling `$check` with the row's arguments.
macro_rules! cases {
    ($check:path { $($(#[$attribute:meta])* $name:ident: ($($argument:expr),* $(,)?),)* }) => {
        $(
            #[laravel::test]
            $(#[$attribute])*
            async fn $name(app: Application) {
                $check(app, $($argument),*).await;
            }
        )*
    };
}
pub(crate) use cases;
