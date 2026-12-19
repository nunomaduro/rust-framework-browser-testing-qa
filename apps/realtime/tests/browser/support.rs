use std::sync::Arc;

pub use app::Hub;
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Join the chat as `name` and wait for the page's live connection.
pub async fn join(app: &Application, name: &str) -> Page {
    app.visit("/")
        .await
        .fill("name", name)
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await
}

/// The test's hub, which the test reads and acts on as the server would.
pub fn hub(app: &Application) -> Arc<Hub> {
    app.swap(Hub::default())
}

/// Tests with a second browser run one at a time. Each browser holds one of the browser slots, and
/// a test waits for its second slot without a time limit, so several such tests at once could each
/// hold one slot and wait for another forever.
static SECOND_BROWSERS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Two people's browsers in one test: the test's application, and a second application on the
/// same hub, each with a browser of its own.
pub struct Pair {
    pub hub: Arc<Hub>,
    pub other: Application,
    _turn: tokio::sync::MutexGuard<'static, ()>,
}

/// Start a second application on the test's hub. Call it before the test's first visit.
pub async fn pair(app: &Application) -> Pair {
    let turn = SECOND_BROWSERS.lock().await;
    let hub = hub(app);
    let other = app::testing::create();
    other.swap_as(Arc::clone(&hub));

    Pair { hub, other, _turn: turn }
}

/// Wait, so that a later negative assertion shows something never arrived.
pub async fn pause(page: Page, milliseconds: u64) -> Page {
    tokio::time::sleep(std::time::Duration::from_millis(milliseconds)).await;
    page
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
