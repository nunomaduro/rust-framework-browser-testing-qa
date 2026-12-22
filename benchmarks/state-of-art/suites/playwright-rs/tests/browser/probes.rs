//! What `bench.py` measures apart from the scenarios.

use std::time::Instant;

use crate::support::*;

#[test]
#[ignore = "a probe for bench.py"]
fn startup() {
    run(async |page| {
        page.goto("/", None).await?;
        let first_step: f64 = page.evaluate("performance.timeOrigin", ()).await?;
        println!("first step at {first_step}");
        Ok(())
    })
}

#[test]
#[ignore = "a probe for bench.py"]
fn two_hundred_steps() {
    run(async |page| {
        page.goto("/fields", None).await?;
        let started = Instant::now();
        for n in 0..100 {
            let (label, value) = (format!("Field {}", n % 10 + 1), format!("value {n}"));
            page.get_by_label(&label, true).fill(&value, None).await?;
            expect(page.get_by_label(&label, true)).to_have_value(&value).await?;
        }
        println!("200 steps took {}", started.elapsed().as_secs_f64());
        Ok(())
    })
}

#[test]
#[ignore = "a probe for bench.py"]
fn broken() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true).fill("taylor@example.com", None).await?;
        page.get_by_label("Password", true).fill("wrong", None).await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#email-error")).to_contain_text("do not match").await?;
        expect(page.get_by_text("Welcome back, Taylor", false).first()).to_be_visible().await?;
        Ok(())
    })
}
