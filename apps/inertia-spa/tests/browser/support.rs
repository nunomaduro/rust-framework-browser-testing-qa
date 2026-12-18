pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Mark the document, so a later `assert_marked` proves no full page load replaced it.
pub async fn mark(page: Page) -> Page {
    page.script("window.marker = 'kept'").await;
    page
}

pub trait PageExt {
    fn assert_same_document(self) -> Self;
    fn assert_new_document(self) -> Self;
    fn assert_visits(self, visits: u32) -> Self;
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

    /// Inertia's client-side visits since the document loaded.
    #[track_caller]
    fn assert_visits(self, visits: u32) -> Self {
        self.assert_script("window.inertiaVisits", visits)
    }
}

/// Answer the page's `confirm` dialogs with `answer`, and count them.
pub async fn answer_confirm(page: &Page, answer: bool) {
    page.script(&format!("() => {{ window.confirms = 0; window.confirm = () => {{ window.confirms++; return {answer}; }}; }}"))
        .await;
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
