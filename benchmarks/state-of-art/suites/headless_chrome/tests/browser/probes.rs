//! What `bench.py` measures apart from the scenarios.

use std::time::Instant;

use crate::support::*;

#[test]
#[ignore = "a probe for bench.py"]
fn startup() {
    run(|app, page| {
        visit(page, &app.url("/"))?;
        let first_step = page.evaluate("performance.timeOrigin", false)?.value.unwrap();
        println!("first step at {first_step}");
        Ok(())
    })
}

#[test]
#[ignore = "a probe for bench.py"]
fn two_hundred_steps() {
    run(|app, page| {
        visit(page, &app.url("/fields"))?;
        let started = Instant::now();
        for n in 0..100 {
            let (field, value) = (format!("[name=field{}]", n % 10 + 1), format!("value {n}"));
            fill(page, &field, &value)?;
            assert_value(page, &field, &value)?;
        }
        println!("200 steps took {}", started.elapsed().as_secs_f64());
        Ok(())
    })
}

#[test]
#[ignore = "a probe for bench.py"]
fn broken() {
    run(|app, page| {
        visit(page, &app.url("/login"))?;
        fill(page, "[name=email]", "taylor@example.com")?;
        fill(page, "[name=password]", "wrong")?;
        press(page, "Sign in")?;
        assert_see_in(page, "#email-error", "do not match")?;
        assert_see(page, "Welcome back, Taylor")?;
        Ok(())
    })
}
