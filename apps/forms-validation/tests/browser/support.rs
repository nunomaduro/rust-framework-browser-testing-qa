pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// The sign-up form, filled in with valid values, terms accepted, not yet submitted.
pub async fn valid_signup(app: &Application) -> Page {
    app.visit("/signup")
        .await
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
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
