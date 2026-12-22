//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[tokio::test]
async fn home_shows_the_welcome() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Welcome to Taskboard".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn home_has_its_title() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        assert_title(&driver, "Taskboard").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn home_shows_the_tagline() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Plan your week with your team.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("Sign out".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn home_links_to_the_tasks() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        driver
            .query(By::LinkText("Tasks"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_url(&driver, &app.url("/tasks")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn home_links_to_the_sign_up() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        driver
            .query(By::LinkText("Sign up"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Tag("body"))
            .with_text("Step 1 of 3".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn home_links_to_the_upload() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        driver
            .query(By::LinkText("Upload"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_title(&driver, "Upload").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn home_links_to_the_login() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        driver
            .query(By::LinkText("Log in"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_url(&driver, &app.url("/login")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn login_shows_its_heading() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Log in to Taskboard".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn login_has_its_title() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        assert_title(&driver, "Log in").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn login_starts_with_an_empty_email() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        driver
            .query(By::Name("email"))
            .with_value("")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn login_keeps_what_the_user_types() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        driver
            .query(By::Name("email"))
            .with_value("taylor@example.com")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn login_requires_an_email() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn login_requires_a_password() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Css("#password-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn guests_cannot_open_the_dashboard() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/dashboard")).await?;
        assert_url(&driver, &app.url("/login")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn guests_do_not_see_the_dashboard() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/dashboard")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Log in to Taskboard".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("Welcome back".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn tasks_show_their_total() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::Css("#total"))
            .with_text("3 tasks".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn tasks_list_every_row() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        assert_count(&driver, "tr.task", 3).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn tasks_show_a_title() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Buy milk".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .with_text("Call Ana".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn tasks_have_their_title() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        assert_title(&driver, "Tasks").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn tasks_link_to_the_form() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::LinkText("New task"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_url(&driver, &app.url("/tasks/create")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_links_to_its_form() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::LinkText("Buy milk"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Tag("body"))
            .with_text("Edit the task".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_task_form_starts_empty() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        driver
            .query(By::Name("title"))
            .with_value("")
            .single()
            .await?;
        driver
            .query(By::Name("priority"))
            .with_value("normal")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_new_task_starts_unfinished() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        driver
            .query(By::Name("done"))
            .and_not_selected()
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_new_task_needs_a_title() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#title-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_form_shows_the_task() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/1/edit")).await?;
        driver
            .query(By::Name("title"))
            .with_value("Buy milk")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_form_shows_the_priority() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/2/edit")).await?;
        driver
            .query(By::Name("priority"))
            .with_value("high")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_finished_box_can_be_checked() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        driver
            .query(By::Name("done"))
            .and_not_selected()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("done"))
            .and_selected()
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_priority_can_be_selected() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        select(&driver, "priority", "high").await?;
        driver
            .query(By::Name("priority"))
            .with_value("high")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_report_arrives_late() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/report")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("The report is ready".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_report_replaces_the_placeholder() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/report")).await?;
        driver
            .query(By::Css("#report"))
            .with_text("The report is ready".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("Loading".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_report_starts_without_comments() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/report")).await?;
        assert_count(&driver, "#comments li", 0).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_comments_arrive_after_a_click() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/report")).await?;
        button(&driver, "Load comments").await?.click().await?;
        assert_count(&driver, "#comments li", 3).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_upload_shows_its_form() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/upload")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Send a document".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_upload_needs_a_document() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/upload")).await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#document-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_old_address_redirects() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/old")).await?;
        assert_url(&driver, &app.url("/landing")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_old_address_shows_the_announcement() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/old")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("You have landed".match_partial())
            .single()
            .await?;
        assert_title(&driver, "Announcement").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_announcement_follows_three_redirects() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        driver
            .query(By::LinkText("Read the announcement"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Css("#hops"))
            .with_text("Three redirects led here.".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_sign_up_starts_at_step_one() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Step 1 of 3".match_partial())
            .single()
            .await?;
        assert_title(&driver, "Your account").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_plan_needs_an_account_first() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/plan")).await?;
        assert_url(&driver, &app.url("/signup/account")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_review_needs_an_account_first() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/review")).await?;
        assert_url(&driver, &app.url("/signup/account")).await?;
        Ok(())
    })
    .await
}
