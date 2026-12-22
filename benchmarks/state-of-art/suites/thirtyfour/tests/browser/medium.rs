//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[tokio::test]
async fn taylor_signs_in() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        assert_url(&driver, &app.url("/dashboard")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Welcome back, Taylor".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn taylor_sees_the_open_tasks_after_signing_in() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Css("#open"))
            .with_text("3 open tasks".match_partial())
            .single()
            .await?;
        assert_title(&driver, "Dashboard").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_wrong_password_is_rejected() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "wrong").await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("do not match".match_partial())
            .single()
            .await?;
        assert_url(&driver, &app.url("/login")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_failed_login_keeps_the_email() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "wrong").await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("do not match".match_partial())
            .single()
            .await?;
        driver
            .query(By::Name("email"))
            .with_value("taylor@example.com")
            .single()
            .await?;
        driver
            .query(By::Name("password"))
            .with_value("")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_unknown_user_is_rejected() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "nobody@example.com").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("do not match".match_partial())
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
async fn a_malformed_email_is_rejected() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("valid email".match_partial())
            .single()
            .await?;
        driver
            .query(By::Name("email"))
            .with_value("taylor")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn signing_in_returns_to_the_page_asked_for() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/dashboard")).await?;
        assert_url(&driver, &app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        assert_url(&driver, &app.url("/dashboard")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn taylor_signs_out() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        assert_url(&driver, &app.url("/dashboard")).await?;
        button(&driver, "Sign out").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("You are signed out.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("Dashboard".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_session_survives_a_reload() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Welcome back, Taylor".match_partial())
            .single()
            .await?;
        driver.refresh().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Welcome back, Taylor".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_navigation_changes_after_signing_in() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Log in to Taskboard".match_partial())
            .single()
            .await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Dashboard".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .with_text("Sign out".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("Log in".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_is_created() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        fill(&driver, "title", "Water plants").await?;
        button(&driver, "Save task").await?.click().await?;
        assert_url(&driver, &app.url("/tasks")).await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Water plants.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#total"))
            .with_text("4 tasks".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_urgent_task_is_created() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::LinkText("New task"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "title", "Fix the roof").await?;
        select(&driver, "priority", "high").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Fix the roof.".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 4).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_finished_task_is_created() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        fill(&driver, "title", "Old chore").await?;
        driver
            .query(By::Name("done"))
            .and_not_selected()
            .single()
            .await?
            .click()
            .await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Old chore.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#tasks"))
            .with_text("finished".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_short_title_is_rejected() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        fill(&driver, "title", "ab").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#title-error"))
            .with_text("at least 3".match_partial())
            .single()
            .await?;
        driver
            .query(By::Name("title"))
            .with_value("ab")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_rejected_task_keeps_its_choices() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        select(&driver, "priority", "low").await?;
        driver
            .query(By::Name("done"))
            .and_not_selected()
            .single()
            .await?
            .click()
            .await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#title-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        driver
            .query(By::Name("priority"))
            .with_value("low")
            .single()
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
async fn a_rejected_task_can_be_fixed() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#title-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        fill(&driver, "title", "Paint the door").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Paint the door.".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 4).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_is_renamed() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::LinkText("Buy milk"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "title", "Buy oat milk").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Saved Buy oat milk.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#tasks"))
            .with_text("Buy oat milk".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 3).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_changes_priority() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/3/edit")).await?;
        driver
            .query(By::Name("priority"))
            .with_value("low")
            .single()
            .await?;
        select(&driver, "priority", "high").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Saved Call Ana.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("low".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_is_finished() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/1/edit")).await?;
        driver
            .query(By::Name("done"))
            .and_not_selected()
            .single()
            .await?;
        driver
            .query(By::Name("done"))
            .and_not_selected()
            .single()
            .await?
            .click()
            .await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Saved Buy milk.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#tasks"))
            .with_text("finished".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_edit_keeps_its_value() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/2/edit")).await?;
        fill(&driver, "title", "Write the report").await?;
        button(&driver, "Save task").await?.click().await?;
        assert_url(&driver, &app.url("/tasks")).await?;
        driver
            .query(By::LinkText("Write the report"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("title"))
            .with_value("Write the report")
            .single()
            .await?;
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
async fn an_empty_edit_is_rejected() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/1/edit")).await?;
        fill(&driver, "title", "").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#title-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        assert_title(&driver, "Edit task").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_is_deleted() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/1/edit")).await?;
        confirm(&driver, "Delete task", "Delete this task?", true).await?;
        assert_url(&driver, &app.url("/tasks")).await?;
        driver
            .query(By::Css("#status"))
            .with_text("Deleted Buy milk.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#total"))
            .with_text("2 tasks".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_dismissed_dialog_keeps_the_task() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/1/edit")).await?;
        confirm(&driver, "Delete task", "Delete this task?", false).await?;
        assert_url(&driver, &app.url("/tasks/1/edit")).await?;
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
async fn a_deleted_task_leaves_the_others() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::LinkText("Call Ana"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        confirm(&driver, "Delete task", "Delete this task?", true).await?;
        driver
            .query(By::Css("#status"))
            .with_text("Deleted Call Ana.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#tasks"))
            .with_text("Buy milk".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#tasks"))
            .with_text("Write report".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 2).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_report_and_its_comments_arrive() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/report")).await?;
        assert_title(&driver, "Report").await?;
        button(&driver, "Load comments").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Ship it".match_partial())
            .single()
            .await?;
        assert_count(&driver, "#comments li", 3).await?;
        driver
            .query(By::Css("#report"))
            .with_text("The report is ready".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn comments_load_twice() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/report")).await?;
        button(&driver, "Load comments").await?.click().await?;
        assert_count(&driver, "#comments li", 3).await?;
        button(&driver, "Load comments").await?.click().await?;
        assert_count(&driver, "#comments li", 6).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_reload_clears_the_comments() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/report")).await?;
        button(&driver, "Load comments").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Needs charts".match_partial())
            .single()
            .await?;
        driver.refresh().await?;
        assert_count(&driver, "#comments li", 0).await?;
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
async fn a_document_is_uploaded() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/upload")).await?;
        fill(&driver, "caption", "Shopping").await?;
        driver
            .query(By::Name("document"))
            .single()
            .await?
            .send_keys(fixture("notes.txt"))
            .await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Shopping: notes.txt has 23 bytes.".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_spreadsheet_is_uploaded() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/upload")).await?;
        driver
            .query(By::Name("document"))
            .single()
            .await?
            .send_keys(fixture("scores.csv"))
            .await?;
        fill(&driver, "caption", "Scores").await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Scores: scores.csv has 17 bytes.".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_image_is_rejected() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/upload")).await?;
        fill(&driver, "caption", "Holiday").await?;
        driver
            .query(By::Name("document"))
            .single()
            .await?
            .send_keys(fixture("photo.gif"))
            .await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#document-error"))
            .with_text("must".match_partial())
            .single()
            .await?;
        driver
            .query(By::Name("caption"))
            .with_value("Holiday")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_upload_needs_a_caption() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/upload")).await?;
        driver
            .query(By::Name("document"))
            .single()
            .await?
            .send_keys(fixture("notes.txt"))
            .await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#caption-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("bytes".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_first_sign_up_step_leads_to_the_second() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        fill(&driver, "name", "Ana").await?;
        fill(&driver, "email", "ana@example.com").await?;
        button(&driver, "Continue").await?.click().await?;
        assert_url(&driver, &app.url("/signup/plan")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Step 2 of 3".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_first_sign_up_step_checks_its_fields() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Css("#name-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        assert_url(&driver, &app.url("/signup/account")).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_first_sign_up_step_keeps_the_name() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        fill(&driver, "name", "Ana").await?;
        fill(&driver, "email", "not an email").await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("valid email".match_partial())
            .single()
            .await?;
        driver
            .query(By::Name("name"))
            .with_value("Ana")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_second_sign_up_step_checks_its_fields() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        fill(&driver, "name", "Ana").await?;
        fill(&driver, "email", "ana@example.com").await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Step 2 of 3".match_partial())
            .single()
            .await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Css("#plan-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#terms-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_sign_up_reaches_the_review() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        fill(&driver, "name", "Ana").await?;
        fill(&driver, "email", "ana@example.com").await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Step 2 of 3".match_partial())
            .single()
            .await?;
        select(&driver, "plan", "team").await?;
        driver
            .query(By::Name("terms"))
            .and_not_selected()
            .single()
            .await?
            .click()
            .await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Css("#price"))
            .with_text("20 euros a month".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_guest_walks_through_the_site() -> TestResult {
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
        driver
            .query(By::LinkText("Upload"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_url(&driver, &app.url("/upload")).await?;
        driver
            .query(By::LinkText("Log in"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_url(&driver, &app.url("/login")).await?;
        driver
            .query(By::LinkText("Home"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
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
async fn the_announcement_leads_back_home() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/old")).await?;
        assert_url(&driver, &app.url("/landing")).await?;
        driver
            .query(By::LinkText("Home"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_url(&driver, &app.url("/")).await?;
        driver
            .query(By::LinkText("Read the announcement"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_url(&driver, &app.url("/landing")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("You have landed".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_second_visit_to_a_task_shows_the_change() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/1/edit")).await?;
        fill(&driver, "title", "Buy bread").await?;
        button(&driver, "Save task").await?.click().await?;
        assert_url(&driver, &app.url("/tasks")).await?;
        driver.goto(app.url("/tasks/1/edit")).await?;
        driver
            .query(By::Name("title"))
            .with_value("Buy bread")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn fields_keep_their_values_apart() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/fields")).await?;
        fill(&driver, "field1", "one").await?;
        fill(&driver, "field2", "two").await?;
        fill(&driver, "field3", "three").await?;
        driver
            .query(By::Name("field1"))
            .with_value("one")
            .single()
            .await?;
        driver
            .query(By::Name("field2"))
            .with_value("two")
            .single()
            .await?;
        driver
            .query(By::Name("field3"))
            .with_value("three")
            .single()
            .await?;
        driver
            .query(By::Name("field4"))
            .with_value("")
            .single()
            .await?;
        Ok(())
    })
    .await
}
