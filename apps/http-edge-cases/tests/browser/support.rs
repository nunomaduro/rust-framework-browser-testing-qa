use std::future::IntoFuture;
use std::sync::Arc;
pub use std::time::{Duration, Instant};

pub use app::Portal;
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// The longest that steps may take when nothing has to load. A click takes about 50 milliseconds,
/// and a click that waits for a navigation that never comes takes 5 seconds, so a busy machine
/// has room.
pub const QUICK: Duration = Duration::from_secs(2);

/// Give the test a portal of its own, to read what the server saw.
pub fn portal(app: &Application) -> Arc<Portal> {
    app.swap(Portal::default())
}

/// Run `steps`, and return what they return and how long they took.
pub async fn timed<F: IntoFuture>(steps: F) -> (F::Output, Duration) {
    let started = Instant::now();
    let output = steps.await;

    (output, started.elapsed())
}

/// Run `steps`, and fail when they take longer than a step that loads nothing should.
#[track_caller]
pub fn quickly<F: IntoFuture>(what: &str, steps: F) -> impl Future<Output = F::Output> {
    let location = std::panic::Location::caller();

    async move {
        let (output, took) = timed(steps).await;
        assert!(took < QUICK, "{what} took {took:?}, at {location}");

        output
    }
}

/// The status of the response that the page's document came with.
pub async fn status_of(page: &Page) -> u16 {
    page.script("performance.getEntriesByType('navigation')[0].responseStatus")
        .await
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
