//! What `bench.py` measures apart from the scenarios.

use std::time::Instant;

use crate::support::*;

#[test]
#[ignore = "a probe for bench.py"]
fn startup() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        let first_step = page.evaluate("performance.timeOrigin").await?.into_value::<f64>()?;
        println!("first step at {first_step}");
        Ok(())
    })
}

#[test]
#[ignore = "a probe for bench.py"]
fn two_hundred_steps() {
    run(async |app, page| {
        visit(&page, &app.url("/fields")).await?;
        let started = Instant::now();
        for n in 0..100 {
            let (field, value) = (format!("[name=field{}]", n % 10 + 1), format!("value {n}"));
            fill(&page, &field, &value).await?;
            assert_value(&page, &field, &value).await?;
        }
        println!("200 steps took {}", started.elapsed().as_secs_f64());
        Ok(())
    })
}

#[test]
#[ignore = "a probe for bench.py"]
fn broken() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "wrong").await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#email-error", "do not match").await?;
        assert_see(&page, "Welcome back, Taylor").await?;
        Ok(())
    })
}
