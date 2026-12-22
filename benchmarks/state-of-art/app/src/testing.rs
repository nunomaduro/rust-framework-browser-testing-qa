//! The application that every suite tests: an in-memory SQLite database, migrated and seeded.
//! Laravel's tests each create one. The other tools' tests start `src/bin/server.rs`, which serves one.

use laravel::Application;
use laravel::model::create;

use crate::models::{Task, User};

pub fn create() -> Application {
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
        .seed(seed)
        .create()
}

/// The rows every scenario starts with: one user and three tasks.
pub async fn seed() -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;
    for (title, priority) in [("Buy milk", "normal"), ("Write report", "high"), ("Call Ana", "low")] {
        create!(Task { title, priority }).await?;
    }

    Ok(())
}
