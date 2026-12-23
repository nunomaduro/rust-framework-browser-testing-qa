use std::sync::Arc;
use std::time::Duration;

pub use app::Violations;
use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// What the browser reports that the policy stopped, which must stay empty unless a test says otherwise.
pub fn violations(app: &Application) -> Arc<Violations> {
    app.swap(Violations::default())
}

/// Wait until the browser has reported `expected`, in any order.
pub async fn assert_stopped(violations: &Violations, expected: &[&str]) {
    let mut seen = Vec::new();
    for _ in 0..100 {
        seen.clone_from(&violations.all());
        seen.sort();
        if seen == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("expected the browser to report {expected:?}, but it reported {seen:?}");
}

pub async fn log_in(app: &Application, name: &str) -> Page {
    app.visit("/").fill("name", name).press("Log in").assert_see(&format!("Hello {name}")).await
}
