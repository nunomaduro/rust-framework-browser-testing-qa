use std::sync::Arc;

pub use app::Kitchen;
pub use laravel::testing::Page;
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

/// Open `url` in `mode`, checking the page ran as that mode should.
pub async fn open(app: &Application, mode: Mode, url: &str) -> Page {
    let (pending, enhanced) = match mode {
        Script => (app.visit(url), "yes"),
        Plain => (app.visit(url).cookie("js", "off"), "no"),
    };

    pending.await.assert_attribute(":is(html)", "data-enhanced", enhanced).await
}

/// Mark the window, so `assert_reloaded` can tell a full page load from an update in place.
pub async fn mark(page: Page) -> Page {
    page.script("window.marker = 'kept'").await;
    page
}

/// Check that the page updated in place with a script and loaded anew without one.
pub fn assert_reloaded(page: Page, mode: Mode) -> Page {
    let marker = if mode == Script { "kept" } else { "gone" };
    page.assert_script("window.marker ?? 'gone'", marker)
}

/// Wait, so that something that would change later has had the time to.
pub async fn pause(page: Page, milliseconds: u64) -> Page {
    tokio::time::sleep(std::time::Duration::from_millis(milliseconds)).await;
    page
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
