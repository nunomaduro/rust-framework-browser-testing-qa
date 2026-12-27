pub use app::models::{Item, User};
pub use laravel::model::create;
pub use laravel::testing::prelude::*;

pub fn postgres() -> Application {
    app::testing::create(&app::testing::postgres_url())
}

pub fn mysql() -> Application {
    app::testing::create(&app::testing::mysql_url())
}

/// Generate each test twice, on PostgreSQL and on MySQL.
macro_rules! on_both_databases {
    ($($(#[$attribute:meta])* async fn $name:ident($app:ident: Application) $body:block)*) => {
        mod postgres {
            use super::*;
            $($(#[$attribute])* #[laravel::test(app = crate::support::postgres)] async fn $name($app: Application) $body)*
        }

        mod mysql {
            use super::*;
            $($(#[$attribute])* #[laravel::test(app = crate::support::mysql)] async fn $name($app: Application) $body)*
        }
    };
}
pub(crate) use on_both_databases;

pub async fn user(name: &str) -> User {
    create!(User { name, email: format!("{name}@example.com"), password: "password" })
        .await
        .expect("the user should be created")
}
