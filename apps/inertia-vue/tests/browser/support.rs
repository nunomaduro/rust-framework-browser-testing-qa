use std::path::PathBuf;
use std::sync::Arc;

pub use app::Journal;
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// The test's journal, which the test reads and changes as the server would.
pub fn journal(app: &Application) -> Arc<Journal> {
    app.swap(Journal::default())
}

/// Mark the document, so `assert_same_document` proves no full page load replaced it.
pub async fn mark(page: Page) -> Page {
    page.script("window.marker = 'kept'").await;
    page
}

/// Scroll the window to `y`, and wait until Inertia has saved the position in the history entry,
/// which it does a moment after the scroll.
pub async fn scroll_to(page: Page, y: u32) -> Page {
    page.script(&format!("window.scrollTo(0, {y})")).await;
    page.assert_scrolled(y).assert_script("history.state.documentScrollPosition.top", y).await
}

/// Scroll the sidebar, the layout's scroll region, so that `bookmark` is near its top, and return
/// the scroll position, once Inertia has saved it.
pub async fn scroll_sidebar_to(page: Page, bookmark: u32) -> (Page, u32) {
    let top = page
        .script(&format!(
            "(() => {{ const sidebar = document.getElementById('sidebar'); \
             const link = [...sidebar.querySelectorAll('a')][{index}]; \
             sidebar.scrollTop = link.offsetTop - sidebar.offsetTop - 40; return sidebar.scrollTop; }})()",
            index = bookmark - 1
        ))
        .await
        .as_u64()
        .unwrap() as u32;
    let page = page
        .assert_sidebar_scrolled(top)
        .assert_script("history.state.scrollRegions[0].top", top)
        .await;
    (page, top)
}

/// Wait, so that something that would change later has had the time to.
pub async fn pause(page: Page, milliseconds: u64) -> Page {
    tokio::time::sleep(std::time::Duration::from_millis(milliseconds)).await;
    page
}

/// A file of `size` bytes for the test to attach, in a directory of the test's own.
pub fn fixture(test: &str, name: &str, size: usize) -> PathBuf {
    let directory = std::env::temp_dir().join("inertia-vue-fixtures").join(test);
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(name);
    std::fs::write(&path, "x".repeat(size)).unwrap();
    path
}

pub trait PageExt {
    fn assert_same_document(self) -> Self;
    fn assert_new_document(self) -> Self;
    fn assert_scrolled(self, y: u32) -> Self;
    fn assert_sidebar_scrolled(self, top: u32) -> Self;
    fn assert_layout_mounts(self, mounts: u32) -> Self;
}

impl PageExt for Page {
    #[track_caller]
    fn assert_same_document(self) -> Self {
        self.assert_script("window.marker", "kept")
    }

    #[track_caller]
    fn assert_new_document(self) -> Self {
        self.assert_script("typeof window.marker", "undefined")
    }

    /// The window's scroll position, give or take a pixel.
    #[track_caller]
    fn assert_scrolled(self, y: u32) -> Self {
        self.assert_script(&format!("Math.abs(window.scrollY - {y}) <= 1"), true)
    }

    #[track_caller]
    fn assert_sidebar_scrolled(self, top: u32) -> Self {
        self.assert_script(&format!("Math.abs(document.getElementById('sidebar').scrollTop - {top}) <= 1"), true)
    }

    /// How many times the layout mounted in this document.
    #[track_caller]
    fn assert_layout_mounts(self, mounts: u32) -> Self {
        self.assert_script("window.layoutMounts", mounts)
    }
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
