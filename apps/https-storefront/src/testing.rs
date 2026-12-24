use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// The application each `#[laravel::test]` gets: the shop at `https://shop.test`.
pub fn create() -> Application {
    at("https://shop.test").create()
}

/// The shop with one session for `shop.test` and `account.shop.test`.
pub fn create_with_shared_sessions() -> Application {
    at("https://shop.test").with_envs([("SESSION_DOMAIN", "shop.test")]).create()
}

/// The shop at another address.
pub fn at(app_url: &str) -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("APP_URL", app_url),
        ("CACHE_STORE", "memory"),
        ("QUEUE_CONNECTION", "sync"),
        ("SESSION_DRIVER", "memory"),
        ("OTEL_SDK_DISABLED", "true"),
    ])
}
