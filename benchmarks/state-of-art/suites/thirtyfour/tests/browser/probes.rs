//! What `bench.py` measures apart from the scenarios.

use std::time::Instant;

use crate::support::*;

#[tokio::test]
#[ignore = "a probe for bench.py"]
async fn startup() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        let first_step: f64 = driver.execute("return performance.timeOrigin", vec![]).await?.convert()?;
        println!("first step at {first_step}");
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "a probe for bench.py"]
async fn two_hundred_steps() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/fields")).await?;
        let started = Instant::now();
        for n in 0..100 {
            let (name, value) = (format!("field{}", n % 10 + 1), format!("value {n}"));
            fill(&driver, &name, &value).await?;
            driver.query(By::Name(name)).with_value(value).single().await?;
        }
        println!("200 steps took {}", started.elapsed().as_secs_f64());
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "a probe for bench.py"]
async fn broken() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "wrong").await?;
        button(&driver, "Sign in").await?.click().await?;
        driver.query(By::Css("#email-error")).with_text("do not match".match_partial()).single().await?;
        driver.query(By::Tag("body")).with_text("Welcome back, Taylor".match_partial()).single().await?;
        Ok(())
    })
    .await
}
