use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// The application each `#[laravel::test]` gets: an in-memory SQLite database per test.
pub fn create() -> Application {
    configure().create()
}

/// The application with one login for the main site and every tenant.
pub fn create_with_shared_sessions() -> Application {
    configure().with_envs([("SESSION_DOMAIN", "app.localhost")]).create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("APP_URL", "http://app.localhost"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
        .refresh_database()
}
