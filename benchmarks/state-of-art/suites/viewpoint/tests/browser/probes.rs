//! What `bench.py` measures apart from the scenarios.

use std::time::Instant;

use crate::support::*;

#[test]
#[ignore = "a probe for bench.py"]
fn startup() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        let first_step: f64 = page.evaluate("performance.timeOrigin").await?;
        println!("first step at {first_step}");
        Ok(())
    })
}

#[test]
#[ignore = "a probe for bench.py"]
fn two_hundred_steps() {
    run(async |app, page| {
        page.goto(app.url("/fields")).goto().await?;
        let started = Instant::now();
        for n in 0..100 {
            let (label, value) = (format!("Field {}", n % 10 + 1), format!("value {n}"));
            fill(page, &label, &value).await?;
            expect(&page.get_by_label(&label)).to_have_value(&value).await?;
        }
        println!("200 steps took {}", started.elapsed().as_secs_f64());
        Ok(())
    })
}

#[test]
#[ignore = "a probe for bench.py"]
fn broken() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "wrong").await?;
        page.get_by_role(AriaRole::Button).with_name("Sign in").build().click().await?;
        expect(&page.locator("#email-error")).to_contain_text("do not match").await?;
        expect(&page.get_by_text_exact("Welcome back, Taylor").last()).to_be_visible().await?;
        Ok(())
    })
}
