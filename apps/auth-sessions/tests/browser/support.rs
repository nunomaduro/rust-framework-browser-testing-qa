pub use app::models::User;
pub use laravel::model::create;
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// A user whose password is `password`.
pub async fn user(name: &str, email: &str) -> User {
    create!(User {
        name,
        email,
        password: "password",
    })
    .await
    .expect("the user should be created")
}

pub async fn admin(name: &str, email: &str) -> User {
    create!(User {
        name,
        email,
        password: "password",
        is_admin: true,
    })
    .await
    .expect("the admin should be created")
}

/// Sign in through the login form, starting at `path`.
pub async fn sign_in_from(app: &Application, path: &str, email: &str, password: &str) -> Page {
    app.visit(path)
        .await
        .fill("email", email)
        .fill("password", password)
        .press("Sign in")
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
