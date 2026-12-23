use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// The address of the PostgreSQL server that the tests use.
pub fn postgres_url() -> String {
    std::env::var("INVENTORY_POSTGRES_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@127.0.0.1:5432/laravel".to_owned())
}

/// The address of the MySQL server that the tests use.
pub fn mysql_url() -> String {
    std::env::var("INVENTORY_MYSQL_URL").unwrap_or_else(|_| "mysql://root:password@127.0.0.1:3306/laravel".to_owned())
}

/// The application with a copy of the database per test, whose changes are never committed.
pub fn create(database_url: &str) -> Application {
    configure(database_url).refresh_database().create()
}

/// The application on the database itself, where each request has a connection of its own and commits.
pub fn create_committing(database_url: &str) -> Application {
    configure(database_url).create()
}

fn configure(database_url: &str) -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("BCRYPT_ROUNDS", "4"),
        ("CACHE_STORE", "memory"),
        ("DATABASE_URL", database_url),
        ("QUEUE_CONNECTION", "sync"),
        ("SESSION_DRIVER", "database"),
        ("OTEL_SDK_DISABLED", "true"),
    ])
}
