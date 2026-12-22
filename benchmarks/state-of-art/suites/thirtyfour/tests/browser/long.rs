//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[tokio::test]
async fn a_working_day() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/login")).await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        assert_url(&driver, &app.url("/dashboard")).await?;
        driver
            .query(By::Css("#open"))
            .with_text("3 open tasks".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Tasks"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_url(&driver, &app.url("/tasks")).await?;
        driver
            .query(By::LinkText("New task"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "title", "Book flights").await?;
        select(&driver, "priority", "high").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Book flights.".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 4).await?;
        driver
            .query(By::LinkText("Dashboard"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Css("#open"))
            .with_text("4 open tasks".match_partial())
            .single()
            .await?;
        button(&driver, "Sign out").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("You are signed out.".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn finishing_every_task() -> TestResult {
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
            .query(By::LinkText("Call Ana"))
            .and_clickable()
            .single()
            .await?
            .click()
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
            .with_text("Saved Call Ana.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Write report"))
            .and_clickable()
            .single()
            .await?
            .click()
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
            .with_text("Saved Write report.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#tasks"))
            .with_text("finished".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 3).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn deleting_every_task() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::LinkText("Buy milk"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        confirm(&driver, "Delete task", "Delete this task?", true).await?;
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
            .query(By::Css("#total"))
            .with_text("1 tasks".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Write report"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        confirm(&driver, "Delete task", "Delete this task?", false).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Edit the task".match_partial())
            .single()
            .await?;
        confirm(&driver, "Delete task", "Delete this task?", true).await?;
        driver
            .query(By::Css("#total"))
            .with_text("0 tasks".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 0).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_task_from_start_to_end() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#title-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        fill(&driver, "title", "Plan the party").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Plan the party.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Plan the party"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("title"))
            .with_value("Plan the party")
            .single()
            .await?;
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
            .query(By::Css("#status"))
            .with_text("Saved Plan the party.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Plan the party"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("done"))
            .and_selected()
            .single()
            .await?;
        driver
            .query(By::Name("priority"))
            .with_value("low")
            .single()
            .await?;
        confirm(&driver, "Delete task", "Delete this task?", true).await?;
        driver
            .query(By::Css("#status"))
            .with_text("Deleted Plan the party.".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 3).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn signing_up_for_a_team() -> TestResult {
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
            .query(By::Css("[name=billing][value=yearly]"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("terms"))
            .and_not_selected()
            .single()
            .await?
            .click()
            .await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Step 3 of 3".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#who"))
            .with_text("Ana (ana@example.com)".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#what"))
            .with_text("team, yearly".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#price"))
            .with_text("200 euros a year".match_partial())
            .single()
            .await?;
        button(&driver, "Create account").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Welcome aboard, Ana!".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn signing_up_with_every_mistake() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Css("#name-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        fill(&driver, "name", "Joe").await?;
        fill(&driver, "email", "joe").await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("valid email".match_partial())
            .single()
            .await?;
        fill(&driver, "email", "joe@example.com").await?;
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
        select(&driver, "plan", "starter").await?;
        button(&driver, "Continue").await?.click().await?;
        assert_count(&driver, "#plan-error", 0).await?;
        driver
            .query(By::Css("#terms-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        driver
            .query(By::Name("plan"))
            .with_value("starter")
            .single()
            .await?;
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
            .with_text("5 euros a month".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn changing_the_plan_from_the_review() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        fill(&driver, "name", "Mia").await?;
        fill(&driver, "email", "mia@example.com").await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Step 2 of 3".match_partial())
            .single()
            .await?;
        select(&driver, "plan", "starter").await?;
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
            .with_text("5 euros a month".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Change plan"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("plan"))
            .with_value("starter")
            .single()
            .await?;
        driver
            .query(By::Name("terms"))
            .and_selected()
            .single()
            .await?;
        select(&driver, "plan", "business").await?;
        driver
            .query(By::Css("[name=billing][value=yearly]"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Css("#price"))
            .with_text("500 euros a year".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn changing_the_account_from_the_review() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/signup/account")).await?;
        fill(&driver, "name", "Mia").await?;
        fill(&driver, "email", "mia@example.com").await?;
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
            .query(By::Css("#who"))
            .with_text("Mia (mia@example.com)".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Change account"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("name"))
            .with_value("Mia")
            .single()
            .await?;
        fill(&driver, "name", "Mia Silva").await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Name("plan"))
            .with_value("team")
            .single()
            .await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Css("#who"))
            .with_text("Mia Silva (mia@example.com)".match_partial())
            .single()
            .await?;
        button(&driver, "Create account").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Welcome aboard, Mia Silva!".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn three_uploads_in_a_row() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/upload")).await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#document-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#caption-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        fill(&driver, "caption", "First").await?;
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
            .with_value("First")
            .single()
            .await?;
        driver
            .query(By::Name("document"))
            .single()
            .await?
            .send_keys(fixture("notes.txt"))
            .await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("First: notes.txt has 23 bytes.".match_partial())
            .single()
            .await?;
        fill(&driver, "caption", "Second").await?;
        driver
            .query(By::Name("document"))
            .single()
            .await?
            .send_keys(fixture("scores.csv"))
            .await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Second: scores.csv has 17 bytes.".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_tour_of_every_page() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/")).await?;
        assert_title(&driver, "Taskboard").await?;
        driver
            .query(By::LinkText("Tasks"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_title(&driver, "Tasks").await?;
        driver
            .query(By::LinkText("New task"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_title(&driver, "New task").await?;
        driver
            .query(By::LinkText("Sign up"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_title(&driver, "Your account").await?;
        driver
            .query(By::LinkText("Upload"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_title(&driver, "Upload").await?;
        driver
            .query(By::LinkText("Log in"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_title(&driver, "Log in").await?;
        driver
            .query(By::LinkText("Home"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::LinkText("Read the announcement"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_title(&driver, "Announcement").await?;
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
async fn signing_in_after_two_mistakes() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/dashboard")).await?;
        assert_url(&driver, &app.url("/login")).await?;
        button(&driver, "Sign in").await?.click().await?;
        driver
            .query(By::Css("#email-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#password-error"))
            .with_text("required".match_partial())
            .single()
            .await?;
        fill(&driver, "email", "taylor@example.com").await?;
        fill(&driver, "password", "guess").await?;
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
        fill(&driver, "password", "password").await?;
        button(&driver, "Sign in").await?.click().await?;
        assert_url(&driver, &app.url("/dashboard")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Welcome back, Taylor".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("do not match".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn signing_out_locks_the_dashboard() -> TestResult {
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
        button(&driver, "Sign out").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("You are signed out.".match_partial())
            .single()
            .await?;
        driver.goto(app.url("/dashboard")).await?;
        assert_url(&driver, &app.url("/login")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("Log in to Taskboard".match_partial())
            .single()
            .await?;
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
async fn the_report_during_a_working_day() -> TestResult {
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
        driver.goto(app.url("/report")).await?;
        driver
            .query(By::Tag("body"))
            .with_text("The report is ready".match_partial())
            .single()
            .await?;
        button(&driver, "Load comments").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Nice work".match_partial())
            .single()
            .await?;
        assert_count(&driver, "#comments li", 3).await?;
        driver.refresh().await?;
        assert_count(&driver, "#comments li", 0).await?;
        driver
            .query(By::Tag("body"))
            .with_text("The report is ready".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Dashboard"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Css("#open"))
            .with_text("3 open tasks".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn open_tasks_follow_the_list() -> TestResult {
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
        driver.goto(app.url("/tasks/1/edit")).await?;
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
            .query(By::LinkText("Dashboard"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Css("#open"))
            .with_text("2 open tasks".match_partial())
            .single()
            .await?;
        driver.goto(app.url("/tasks/2/edit")).await?;
        confirm(&driver, "Delete task", "Delete this task?", true).await?;
        driver
            .query(By::Css("#status"))
            .with_text("Deleted Write report.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Dashboard"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Css("#open"))
            .with_text("1 open tasks".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn adding_three_tasks() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        fill(&driver, "title", "Alpha task").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Alpha task.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("New task"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "title", "Beta task").await?;
        select(&driver, "priority", "low").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Beta task.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("New task"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "title", "Gamma task").await?;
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
            .with_text("Created Gamma task.".match_partial())
            .single()
            .await?;
        assert_count(&driver, "tr.task", 6).await?;
        driver
            .query(By::Css("#total"))
            .with_text("6 tasks".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn renaming_a_task_twice() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks")).await?;
        driver
            .query(By::LinkText("Buy milk"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "title", "Buy soy milk").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Saved Buy soy milk.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Buy soy milk"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "title", "x").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#title-error"))
            .with_text("at least 3".match_partial())
            .single()
            .await?;
        driver
            .query(By::Name("title"))
            .with_value("x")
            .single()
            .await?;
        fill(&driver, "title", "Buy rice milk").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Saved Buy rice milk.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#tasks"))
            .with_text("Buy rice milk".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("Buy soy milk".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn unfinishing_a_task() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/3/edit")).await?;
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
            .with_text("Saved Call Ana.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Css("#tasks"))
            .with_text("finished".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Call Ana"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("done"))
            .and_selected()
            .single()
            .await?;
        driver
            .query(By::Name("done"))
            .and_selected()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("done"))
            .and_not_selected()
            .single()
            .await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Saved Call Ana.".match_partial())
            .single()
            .await?;
        driver
            .query(By::Tag("body"))
            .without_text("finished".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Call Ana"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Name("done"))
            .and_not_selected()
            .single()
            .await?;
        assert_title(&driver, "Edit task").await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn filling_ten_fields() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/fields")).await?;
        fill(&driver, "field1", "a").await?;
        fill(&driver, "field2", "b").await?;
        fill(&driver, "field3", "c").await?;
        fill(&driver, "field4", "d").await?;
        fill(&driver, "field5", "e").await?;
        fill(&driver, "field6", "f").await?;
        fill(&driver, "field7", "g").await?;
        fill(&driver, "field8", "h").await?;
        fill(&driver, "field9", "i").await?;
        driver
            .query(By::Name("field1"))
            .with_value("a")
            .single()
            .await?;
        driver
            .query(By::Name("field5"))
            .with_value("e")
            .single()
            .await?;
        driver
            .query(By::Name("field9"))
            .with_value("i")
            .single()
            .await?;
        fill(&driver, "field1", "z").await?;
        driver
            .query(By::Name("field1"))
            .with_value("z")
            .single()
            .await?;
        driver
            .query(By::Name("field10"))
            .with_value("")
            .single()
            .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_upload_between_two_tasks() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/tasks/create")).await?;
        fill(&driver, "title", "Collect notes").await?;
        button(&driver, "Save task").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Created Collect notes.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Upload"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "caption", "Notes").await?;
        driver
            .query(By::Name("document"))
            .single()
            .await?
            .send_keys(fixture("notes.txt"))
            .await?;
        button(&driver, "Send document").await?.click().await?;
        driver
            .query(By::Css("#status"))
            .with_text("Notes: notes.txt has 23 bytes.".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Tasks"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Css("#total"))
            .with_text("4 tasks".match_partial())
            .single()
            .await?;
        driver
            .query(By::LinkText("Collect notes"))
            .and_clickable()
            .single()
            .await?
            .click()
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
            .with_text("Saved Collect notes.".match_partial())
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
async fn a_new_customer_explores() -> TestResult {
    run(async |app, driver| {
        driver.goto(app.url("/old")).await?;
        assert_url(&driver, &app.url("/landing")).await?;
        driver
            .query(By::LinkText("Sign up"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        fill(&driver, "name", "Noor").await?;
        fill(&driver, "email", "noor@example.com").await?;
        button(&driver, "Continue").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Step 2 of 3".match_partial())
            .single()
            .await?;
        select(&driver, "plan", "business").await?;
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
            .with_text("50 euros a month".match_partial())
            .single()
            .await?;
        button(&driver, "Create account").await?.click().await?;
        driver
            .query(By::Tag("body"))
            .with_text("Welcome aboard, Noor!".match_partial())
            .single()
            .await?;
        assert_url(&driver, &app.url("/")).await?;
        driver
            .query(By::LinkText("Tasks"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        assert_count(&driver, "tr.task", 3).await?;
        driver
            .query(By::LinkText("Log in"))
            .and_clickable()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Tag("body"))
            .with_text("Log in to Taskboard".match_partial())
            .single()
            .await?;
        Ok(())
    })
    .await
}
