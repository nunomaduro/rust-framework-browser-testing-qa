use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// What the application and its Reverb server share.
pub const CREDENTIALS: [(&str, &str); 3] =
    [("REVERB_APP_ID", "chat"), ("REVERB_APP_KEY", "chat-key"), ("REVERB_APP_SECRET", "chat-secret")];

/// An application that broadcasts to the Reverb server on `port`.
pub fn create(port: u16) -> Application {
    configure(port).create()
}

pub fn configure(port: u16) -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(CREDENTIALS)
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "reverb"),
            ("CACHE_STORE", "memory"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("QUEUE_CONNECTION", "sync"),
            ("REVERB_HOST", "127.0.0.1"),
            ("REVERB_PORT", &port.to_string()),
            ("REVERB_SCHEME", "http"),
            ("SESSION_DRIVER", "memory"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
        .refresh_database()
}
