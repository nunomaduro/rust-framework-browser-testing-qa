//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn a_working_day() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "password").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect_page(page)
            .to_have_url(&app.url("/dashboard"))
            .await?;
        expect(&page.locator("#open"))
            .to_contain_text("3 open tasks")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Tasks")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/tasks")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("New task")
            .build()
            .click()
            .await?;
        fill(page, "Title", "Book flights").await?;
        page.get_by_label("Priority")
            .select_option()
            .value("high")
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Book flights.")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(4).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Dashboard")
            .build()
            .click()
            .await?;
        expect(&page.locator("#open"))
            .to_contain_text("4 open tasks")
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign out")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("You are signed out.")
            .await?;
        Ok(())
    })
}

#[test]
fn finishing_every_task() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Buy milk")
            .build()
            .click()
            .await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Buy milk.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Call Ana")
            .build()
            .click()
            .await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Call Ana.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Write report")
            .build()
            .click()
            .await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Write report.")
            .await?;
        expect(&page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(3).await?;
        Ok(())
    })
}

#[test]
fn deleting_every_task() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Buy milk")
            .build()
            .click()
            .await?;
        confirm(page, "Delete task", "Delete this task?", true).await?;
        expect(&page.locator("#status"))
            .to_contain_text("Deleted Buy milk.")
            .await?;
        expect(&page.locator("#total"))
            .to_contain_text("2 tasks")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Call Ana")
            .build()
            .click()
            .await?;
        confirm(page, "Delete task", "Delete this task?", true).await?;
        expect(&page.locator("#status"))
            .to_contain_text("Deleted Call Ana.")
            .await?;
        expect(&page.locator("#total"))
            .to_contain_text("1 tasks")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Write report")
            .build()
            .click()
            .await?;
        confirm(page, "Delete task", "Delete this task?", false).await?;
        expect(&page.get_by_text_exact("Edit the task").last())
            .to_be_visible()
            .await?;
        confirm(page, "Delete task", "Delete this task?", true).await?;
        expect(&page.locator("#total"))
            .to_contain_text("0 tasks")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(0).await?;
        Ok(())
    })
}

#[test]
fn a_task_from_start_to_end() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#title-error"))
            .to_contain_text("required")
            .await?;
        fill(page, "Title", "Plan the party").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Plan the party.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Plan the party")
            .build()
            .click()
            .await?;
        expect(&page.get_by_label("Title"))
            .to_have_value("Plan the party")
            .await?;
        page.get_by_label("Priority")
            .select_option()
            .value("low")
            .await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Plan the party.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Plan the party")
            .build()
            .click()
            .await?;
        expect(&page.get_by_label("Finished"))
            .to_be_checked()
            .await?;
        expect(&page.get_by_label("Priority"))
            .to_have_value("low")
            .await?;
        confirm(page, "Delete task", "Delete this task?", true).await?;
        expect(&page.locator("#status"))
            .to_contain_text("Deleted Plan the party.")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(3).await?;
        Ok(())
    })
}

#[test]
fn signing_up_for_a_team() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Sign up")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Step 1 of 3").last())
            .to_be_visible()
            .await?;
        fill(page, "Name", "Ana").await?;
        fill(page, "Email", "ana@example.com").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Step 2 of 3").last())
            .to_be_visible()
            .await?;
        page.get_by_label("Plan")
            .select_option()
            .value("team")
            .await?;
        page.get_by_label("Yearly").check().await?;
        page.get_by_label("I accept the terms").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Step 3 of 3").last())
            .to_be_visible()
            .await?;
        expect(&page.locator("#who"))
            .to_contain_text("Ana (ana@example.com)")
            .await?;
        expect(&page.locator("#what"))
            .to_contain_text("team, yearly")
            .await?;
        expect(&page.locator("#price"))
            .to_contain_text("200 euros a year")
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Create account")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Welcome aboard, Ana!")
            .await?;
        Ok(())
    })
}

#[test]
fn signing_up_with_every_mistake() {
    run(async |app, page| {
        page.goto(app.url("/signup/account")).goto().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#name-error"))
            .to_contain_text("required")
            .await?;
        fill(page, "Name", "Joe").await?;
        fill(page, "Email", "joe").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#email-error"))
            .to_contain_text("valid email")
            .await?;
        fill(page, "Email", "joe@example.com").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Step 2 of 3").last())
            .to_be_visible()
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#plan-error"))
            .to_contain_text("required")
            .await?;
        page.get_by_label("Plan")
            .select_option()
            .value("starter")
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#plan-error"))
            .to_have_count(0)
            .await?;
        expect(&page.locator("#terms-error"))
            .to_contain_text("required")
            .await?;
        expect(&page.get_by_label("Plan"))
            .to_have_value("starter")
            .await?;
        page.get_by_label("I accept the terms").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#price"))
            .to_contain_text("5 euros a month")
            .await?;
        Ok(())
    })
}

#[test]
fn changing_the_plan_from_the_review() {
    run(async |app, page| {
        page.goto(app.url("/signup/account")).goto().await?;
        fill(page, "Name", "Mia").await?;
        fill(page, "Email", "mia@example.com").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Step 2 of 3").last())
            .to_be_visible()
            .await?;
        page.get_by_label("Plan")
            .select_option()
            .value("starter")
            .await?;
        page.get_by_label("I accept the terms").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#price"))
            .to_contain_text("5 euros a month")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Change plan")
            .build()
            .click()
            .await?;
        expect(&page.get_by_label("Plan"))
            .to_have_value("starter")
            .await?;
        expect(&page.get_by_label("I accept the terms"))
            .to_be_checked()
            .await?;
        page.get_by_label("Plan")
            .select_option()
            .value("business")
            .await?;
        page.get_by_label("Yearly").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#price"))
            .to_contain_text("500 euros a year")
            .await?;
        Ok(())
    })
}

#[test]
fn changing_the_account_from_the_review() {
    run(async |app, page| {
        page.goto(app.url("/signup/account")).goto().await?;
        fill(page, "Name", "Mia").await?;
        fill(page, "Email", "mia@example.com").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Step 2 of 3").last())
            .to_be_visible()
            .await?;
        page.get_by_label("Plan")
            .select_option()
            .value("team")
            .await?;
        page.get_by_label("I accept the terms").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#who"))
            .to_contain_text("Mia (mia@example.com)")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Change account")
            .build()
            .click()
            .await?;
        expect(&page.get_by_label("Name"))
            .to_have_value("Mia")
            .await?;
        fill(page, "Name", "Mia Silva").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.get_by_label("Plan"))
            .to_have_value("team")
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#who"))
            .to_contain_text("Mia Silva (mia@example.com)")
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Create account")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Welcome aboard, Mia Silva!").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn three_uploads_in_a_row() {
    run(async |app, page| {
        page.goto(app.url("/upload")).goto().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Send document")
            .build()
            .click()
            .await?;
        expect(&page.locator("#document-error"))
            .to_contain_text("required")
            .await?;
        expect(&page.locator("#caption-error"))
            .to_contain_text("required")
            .await?;
        fill(page, "Caption", "First").await?;
        page.get_by_label("Document")
            .set_input_files(&[fixture("photo.gif")])
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Send document")
            .build()
            .click()
            .await?;
        expect(&page.locator("#document-error"))
            .to_contain_text("must")
            .await?;
        expect(&page.get_by_label("Caption"))
            .to_have_value("First")
            .await?;
        page.get_by_label("Document")
            .set_input_files(&[fixture("notes.txt")])
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Send document")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("First: notes.txt has 23 bytes.")
            .await?;
        fill(page, "Caption", "Second").await?;
        page.get_by_label("Document")
            .set_input_files(&[fixture("scores.csv")])
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Send document")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Second: scores.csv has 17 bytes.")
            .await?;
        Ok(())
    })
}

#[test]
fn a_tour_of_every_page() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        expect_page(page).to_have_title("Taskboard").await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Tasks")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_title("Tasks").await?;
        page.get_by_role(AriaRole::Link)
            .with_name("New task")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_title("New task").await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Sign up")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_title("Your account").await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Upload")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_title("Upload").await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Log in")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_title("Log in").await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Home")
            .build()
            .click()
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Read the announcement")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_title("Announcement").await?;
        expect(&page.get_by_text_exact("You have landed").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn signing_in_after_two_mistakes() {
    run(async |app, page| {
        page.goto(app.url("/dashboard")).goto().await?;
        expect_page(page).to_have_url(&app.url("/login")).await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.locator("#email-error"))
            .to_contain_text("required")
            .await?;
        expect(&page.locator("#password-error"))
            .to_contain_text("required")
            .await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "guess").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.locator("#email-error"))
            .to_contain_text("do not match")
            .await?;
        expect(&page.get_by_label("Email"))
            .to_have_value("taylor@example.com")
            .await?;
        fill(page, "Password", "password").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect_page(page)
            .to_have_url(&app.url("/dashboard"))
            .await?;
        expect(&page.get_by_text_exact("Welcome back, Taylor").last())
            .to_be_visible()
            .await?;
        expect(
            &page
                .locator("body")
                .locator("*")
                .filter()
                .has_text("do not match"),
        )
        .to_have_count(0)
        .await?;
        Ok(())
    })
}

#[test]
fn signing_out_locks_the_dashboard() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "password").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Welcome back, Taylor").last())
            .to_be_visible()
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign out")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("You are signed out.")
            .await?;
        page.goto(app.url("/dashboard")).goto().await?;
        expect_page(page).to_have_url(&app.url("/login")).await?;
        expect(&page.get_by_text_exact("Log in to Taskboard").last())
            .to_be_visible()
            .await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "password").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect_page(page)
            .to_have_url(&app.url("/dashboard"))
            .await?;
        expect(&page.get_by_text_exact("Welcome back, Taylor").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_report_during_a_working_day() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "password").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Welcome back, Taylor").last())
            .to_be_visible()
            .await?;
        page.goto(app.url("/report")).goto().await?;
        expect(&page.get_by_text_exact("The report is ready").last())
            .to_be_visible()
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Load comments")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Nice work").last())
            .to_be_visible()
            .await?;
        expect(&page.locator("#comments li"))
            .to_have_count(3)
            .await?;
        page.reload().await?;
        expect(&page.locator("#comments li"))
            .to_have_count(0)
            .await?;
        expect(&page.get_by_text_exact("The report is ready").last())
            .to_be_visible()
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Dashboard")
            .build()
            .click()
            .await?;
        expect(&page.locator("#open"))
            .to_contain_text("3 open tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn open_tasks_follow_the_list() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "password").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.locator("#open"))
            .to_contain_text("3 open tasks")
            .await?;
        page.goto(app.url("/tasks/1/edit")).goto().await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Buy milk.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Dashboard")
            .build()
            .click()
            .await?;
        expect(&page.locator("#open"))
            .to_contain_text("2 open tasks")
            .await?;
        page.goto(app.url("/tasks/2/edit")).goto().await?;
        confirm(page, "Delete task", "Delete this task?", true).await?;
        expect(&page.locator("#status"))
            .to_contain_text("Deleted Write report.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Dashboard")
            .build()
            .click()
            .await?;
        expect(&page.locator("#open"))
            .to_contain_text("1 open tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn adding_three_tasks() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        fill(page, "Title", "Alpha task").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Alpha task.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("New task")
            .build()
            .click()
            .await?;
        fill(page, "Title", "Beta task").await?;
        page.get_by_label("Priority")
            .select_option()
            .value("low")
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Beta task.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("New task")
            .build()
            .click()
            .await?;
        fill(page, "Title", "Gamma task").await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Gamma task.")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(6).await?;
        expect(&page.locator("#total"))
            .to_contain_text("6 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn renaming_a_task_twice() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Buy milk")
            .build()
            .click()
            .await?;
        fill(page, "Title", "Buy soy milk").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Buy soy milk.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Buy soy milk")
            .build()
            .click()
            .await?;
        fill(page, "Title", "x").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#title-error"))
            .to_contain_text("at least 3")
            .await?;
        expect(&page.get_by_label("Title"))
            .to_have_value("x")
            .await?;
        fill(page, "Title", "Buy rice milk").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Buy rice milk.")
            .await?;
        expect(&page.locator("#tasks"))
            .to_contain_text("Buy rice milk")
            .await?;
        expect(
            &page
                .locator("body")
                .locator("*")
                .filter()
                .has_text("Buy soy milk"),
        )
        .to_have_count(0)
        .await?;
        Ok(())
    })
}

#[test]
fn unfinishing_a_task() {
    run(async |app, page| {
        page.goto(app.url("/tasks/3/edit")).goto().await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Call Ana.")
            .await?;
        expect(&page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Call Ana")
            .build()
            .click()
            .await?;
        expect(&page.get_by_label("Finished"))
            .to_be_checked()
            .await?;
        page.get_by_label("Finished").uncheck().await?;
        expect(&page.get_by_label("Finished"))
            .not()
            .to_be_checked()
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Call Ana.")
            .await?;
        expect(
            &page
                .locator("body")
                .locator("*")
                .filter()
                .has_text("finished"),
        )
        .to_have_count(0)
        .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Call Ana")
            .build()
            .click()
            .await?;
        expect(&page.get_by_label("Finished"))
            .not()
            .to_be_checked()
            .await?;
        expect_page(page).to_have_title("Edit task").await?;
        Ok(())
    })
}

#[test]
fn filling_ten_fields() {
    run(async |app, page| {
        page.goto(app.url("/fields")).goto().await?;
        fill(page, "Field 1", "a").await?;
        fill(page, "Field 2", "b").await?;
        fill(page, "Field 3", "c").await?;
        fill(page, "Field 4", "d").await?;
        fill(page, "Field 5", "e").await?;
        fill(page, "Field 6", "f").await?;
        fill(page, "Field 7", "g").await?;
        fill(page, "Field 8", "h").await?;
        fill(page, "Field 9", "i").await?;
        expect(&page.get_by_label("Field 1"))
            .to_have_value("a")
            .await?;
        expect(&page.get_by_label("Field 5"))
            .to_have_value("e")
            .await?;
        expect(&page.get_by_label("Field 9"))
            .to_have_value("i")
            .await?;
        fill(page, "Field 1", "z").await?;
        expect(&page.get_by_label("Field 1"))
            .to_have_value("z")
            .await?;
        expect(&page.get_by_label("Field 10"))
            .to_have_value("")
            .await?;
        Ok(())
    })
}

#[test]
fn an_upload_between_two_tasks() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        fill(page, "Title", "Collect notes").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Collect notes.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Upload")
            .build()
            .click()
            .await?;
        fill(page, "Caption", "Notes").await?;
        page.get_by_label("Document")
            .set_input_files(&[fixture("notes.txt")])
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Send document")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Notes: notes.txt has 23 bytes.")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Tasks")
            .build()
            .click()
            .await?;
        expect(&page.locator("#total"))
            .to_contain_text("4 tasks")
            .await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Collect notes")
            .build()
            .click()
            .await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Collect notes.")
            .await?;
        expect(&page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        Ok(())
    })
}

#[test]
fn a_new_customer_explores() {
    run(async |app, page| {
        page.goto(app.url("/old")).goto().await?;
        expect_page(page).to_have_url(&app.url("/landing")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Sign up")
            .build()
            .click()
            .await?;
        fill(page, "Name", "Noor").await?;
        fill(page, "Email", "noor@example.com").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Step 2 of 3").last())
            .to_be_visible()
            .await?;
        page.get_by_label("Plan")
            .select_option()
            .value("business")
            .await?;
        page.get_by_label("I accept the terms").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#price"))
            .to_contain_text("50 euros a month")
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Create account")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Welcome aboard, Noor!").last())
            .to_be_visible()
            .await?;
        expect_page(page).to_have_url(&app.url("/")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Tasks")
            .build()
            .click()
            .await?;
        expect(&page.locator("tr.task")).to_have_count(3).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Log in")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Log in to Taskboard").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}
