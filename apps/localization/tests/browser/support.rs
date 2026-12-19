use std::sync::Arc;

pub use app::Hall;
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// The test's hall, whose seats the test sets.
pub fn hall(app: &Application) -> Arc<Hall> {
    app.swap(Hall::default())
}

/// Open `url` with the site in `lang`, chosen through a `?lang=` link, which leaves the address
/// once the choice is saved.
pub async fn open_in(app: &Application, lang: &str, url: &str) -> Page {
    app.visit(&format!("{url}?lang={lang}"))
        .await
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is(url)
        .assert_query_string_missing("lang")
        .await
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
