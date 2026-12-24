use std::future::IntoFuture;
pub use std::time::Instant;

pub use app::{Attachment, Attachments, Entry, Load, archive_byte, checksum, entry};
pub use laravel::testing::prelude::*;

/// The log table at its largest.
pub const BIG: &str = "/logs?rows=20000";

pub fn logs(rows: u32) -> String {
    format!("/logs?rows={rows}")
}

pub fn row(id: u32) -> String {
    format!("[data-row='{id}']")
}

/// A page in a browser of the test's own. The first visit of a test waits for one of the browsers that
/// every suite on the machine shares, so a test that times how long a page takes to open goes there from here.
pub async fn opened(app: &Application) -> laravel::testing::Page {
    app.visit("/incidents").await
}

/// Await `steps`, print how long they took, and fail when that's over `budget` milliseconds.
pub async fn within<F: IntoFuture>(budget: u128, what: &str, steps: F) -> F::Output {
    let (output, took) = timed(steps).await;
    eprintln!("TIMING {what}: {took} ms of {budget} ms");
    assert!(took <= budget, "{what} took {took} ms, over its budget of {budget} ms");

    output
}

/// Await `steps`, and return how many milliseconds they took.
pub async fn timed<F: IntoFuture>(steps: F) -> (F::Output, u128) {
    let started = Instant::now();
    let output = steps.await;

    (output, started.elapsed().as_millis())
}

/// The text of an entry's row, as `textContent` gives it.
pub fn row_text(id: u32) -> String {
    let Entry { time, level, service, message, .. } = entry(id);
    let acknowledge = if level == "error" { " Acknowledge" } else { "" };

    format!("::{time}{}{service}{message}Inspect {id}{acknowledge}", level.to_uppercase())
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
