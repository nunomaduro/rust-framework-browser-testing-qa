use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// The application each `#[laravel::test]` gets: an in-memory SQLite database per test, migrated.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
        .refresh_database()
}
