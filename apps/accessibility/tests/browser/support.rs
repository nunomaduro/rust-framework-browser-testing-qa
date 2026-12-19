pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Steps that use the keyboard from wherever the focus is, as a person who never touches the
/// mouse would.
pub trait Keyboard {
    /// Press keys on the focused element. `keys` focuses its element first, and `:focus` is the
    /// element that already has the focus.
    fn press_keys(self, keys: impl IntoValues) -> Self;
}

impl Keyboard for Page {
    #[track_caller]
    fn press_keys(self, keys: impl IntoValues) -> Self {
        self.keys(":focus", keys)
    }
}

pub use laravel::testing::IntoValues;

/// Open `path` and press Tab once from the top of the page.
pub async fn tab_in(app: &Application, path: &str) -> Page {
    app.visit(path).await.keys(":is(body)", "Tab").await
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
