use std::time::Duration;

pub use app::Violations;
pub use laravel::testing::prelude::*;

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
