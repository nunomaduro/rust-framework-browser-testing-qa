//! What `bench.py` measures apart from the scenarios.

use std::time::Instant;

use crate::support::*;

#[laravel::test]
#[ignore = "a probe for bench.py"]
async fn startup(app: Application) {
    let page = app.visit("/").await;
    let first_step: f64 = page.script("performance.timeOrigin").await;
    println!("first step at {first_step}");
}

#[laravel::test]
#[ignore = "a probe for bench.py"]
async fn two_hundred_steps(app: Application) {
    let page = app.visit("/fields").await;
    let started = Instant::now();
    let mut steps = page.fill("field1", "value 0").assert_value("field1", "value 0");
    for n in 1..100 {
        let (field, value) = (format!("field{}", n % 10 + 1), format!("value {n}"));
        steps = steps.fill(&field, &value).assert_value(&field, &value);
    }
    steps.await;
    println!("200 steps took {}", started.elapsed().as_secs_f64());
}

#[laravel::test]
#[ignore = "a probe for bench.py"]
async fn broken(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "wrong")
        .press("Sign in")
        .assert_see_in("#email-error", "do not match")
        .assert_see("Welcome back, Taylor")
        .await;
}
