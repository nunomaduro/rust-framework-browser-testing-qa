use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// The application each `#[laravel::test]` gets, at `http://localhost`.
pub fn create() -> Application {
    configure().create()
}

/// The application as it runs in production, at an `https` address of its own.
pub fn create_secure() -> Application {
    configure().with_envs([("APP_URL", "https://workbench.test")]).create()
}

fn configure() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("CACHE_STORE", "memory"),
        ("QUEUE_CONNECTION", "sync"),
        ("SESSION_DRIVER", "memory"),
        ("OTEL_SDK_DISABLED", "true"),
    ])
}
