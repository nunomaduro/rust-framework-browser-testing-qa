//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn taylor_signs_in() {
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
        expect(&page.get_by_text_exact("Welcome back, Taylor").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn taylor_sees_the_open_tasks_after_signing_in() {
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
        expect_page(page).to_have_title("Dashboard").await?;
        Ok(())
    })
}

#[test]
fn a_wrong_password_is_rejected() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "wrong").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.locator("#email-error"))
            .to_contain_text("do not match")
            .await?;
        expect_page(page).to_have_url(&app.url("/login")).await?;
        Ok(())
    })
}

#[test]
fn a_failed_login_keeps_the_email() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor@example.com").await?;
        fill(page, "Password", "wrong").await?;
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
        expect(&page.get_by_label("Password"))
            .to_have_value("")
            .await?;
        Ok(())
    })
}

#[test]
fn an_unknown_user_is_rejected() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "nobody@example.com").await?;
        fill(page, "Password", "password").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.locator("#email-error"))
            .to_contain_text("do not match")
            .await?;
        expect(
            &page
                .locator("body")
                .locator("*")
                .filter()
                .has_text("Welcome back"),
        )
        .to_have_count(0)
        .await?;
        Ok(())
    })
}

#[test]
fn a_malformed_email_is_rejected() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor").await?;
        fill(page, "Password", "password").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.locator("#email-error"))
            .to_contain_text("valid email")
            .await?;
        expect(&page.get_by_label("Email"))
            .to_have_value("taylor")
            .await?;
        Ok(())
    })
}

#[test]
fn signing_in_returns_to_the_page_asked_for() {
    run(async |app, page| {
        page.goto(app.url("/dashboard")).goto().await?;
        expect_page(page).to_have_url(&app.url("/login")).await?;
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
        Ok(())
    })
}

#[test]
fn taylor_signs_out() {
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
        page.get_by_role(AriaRole::Button)
            .with_name("Sign out")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("You are signed out.")
            .await?;
        expect(
            &page
                .locator("body")
                .locator("*")
                .filter()
                .has_text("Dashboard"),
        )
        .to_have_count(0)
        .await?;
        Ok(())
    })
}

#[test]
fn a_session_survives_a_reload() {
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
        page.reload().await?;
        expect(&page.get_by_text_exact("Welcome back, Taylor").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_navigation_changes_after_signing_in() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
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
        expect(&page.get_by_text_exact("Dashboard").last())
            .to_be_visible()
            .await?;
        expect(&page.get_by_text_exact("Sign out").last())
            .to_be_visible()
            .await?;
        expect(
            &page
                .locator("body")
                .locator("*")
                .filter()
                .has_text("Log in"),
        )
        .to_have_count(0)
        .await?;
        Ok(())
    })
}

#[test]
fn a_task_is_created() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        fill(page, "Title", "Water plants").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/tasks")).await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Water plants.")
            .await?;
        expect(&page.locator("#total"))
            .to_contain_text("4 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn an_urgent_task_is_created() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("New task")
            .build()
            .click()
            .await?;
        fill(page, "Title", "Fix the roof").await?;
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
            .to_contain_text("Created Fix the roof.")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(4).await?;
        Ok(())
    })
}

#[test]
fn a_finished_task_is_created() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        fill(page, "Title", "Old chore").await?;
        page.get_by_label("Finished").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Old chore.")
            .await?;
        expect(&page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        Ok(())
    })
}

#[test]
fn a_short_title_is_rejected() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        fill(page, "Title", "ab").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#title-error"))
            .to_contain_text("at least 3")
            .await?;
        expect(&page.get_by_label("Title"))
            .to_have_value("ab")
            .await?;
        Ok(())
    })
}

#[test]
fn a_rejected_task_keeps_its_choices() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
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
        expect(&page.locator("#title-error"))
            .to_contain_text("required")
            .await?;
        expect(&page.get_by_label("Priority"))
            .to_have_value("low")
            .await?;
        expect(&page.get_by_label("Finished"))
            .to_be_checked()
            .await?;
        Ok(())
    })
}

#[test]
fn a_rejected_task_can_be_fixed() {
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
        fill(page, "Title", "Paint the door").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Created Paint the door.")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(4).await?;
        Ok(())
    })
}

#[test]
fn a_task_is_renamed() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Buy milk")
            .build()
            .click()
            .await?;
        fill(page, "Title", "Buy oat milk").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Saved Buy oat milk.")
            .await?;
        expect(&page.locator("#tasks"))
            .to_contain_text("Buy oat milk")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(3).await?;
        Ok(())
    })
}

#[test]
fn a_task_changes_priority() {
    run(async |app, page| {
        page.goto(app.url("/tasks/3/edit")).goto().await?;
        expect(&page.get_by_label("Priority"))
            .to_have_value("low")
            .await?;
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
            .to_contain_text("Saved Call Ana.")
            .await?;
        expect(&page.locator("body").locator("*").filter().has_text("low"))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn a_task_is_finished() {
    run(async |app, page| {
        page.goto(app.url("/tasks/1/edit")).goto().await?;
        expect(&page.get_by_label("Finished"))
            .not()
            .to_be_checked()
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
        expect(&page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        Ok(())
    })
}

#[test]
fn an_edit_keeps_its_value() {
    run(async |app, page| {
        page.goto(app.url("/tasks/2/edit")).goto().await?;
        fill(page, "Title", "Write the report").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/tasks")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Write the report")
            .build()
            .click()
            .await?;
        expect(&page.get_by_label("Title"))
            .to_have_value("Write the report")
            .await?;
        expect(&page.get_by_label("Priority"))
            .to_have_value("high")
            .await?;
        Ok(())
    })
}

#[test]
fn an_empty_edit_is_rejected() {
    run(async |app, page| {
        page.goto(app.url("/tasks/1/edit")).goto().await?;
        fill(page, "Title", "").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect(&page.locator("#title-error"))
            .to_contain_text("required")
            .await?;
        expect_page(page).to_have_title("Edit task").await?;
        Ok(())
    })
}

#[test]
fn a_task_is_deleted() {
    run(async |app, page| {
        page.goto(app.url("/tasks/1/edit")).goto().await?;
        confirm(page, "Delete task", "Delete this task?", true).await?;
        expect_page(page).to_have_url(&app.url("/tasks")).await?;
        expect(&page.locator("#status"))
            .to_contain_text("Deleted Buy milk.")
            .await?;
        expect(&page.locator("#total"))
            .to_contain_text("2 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn a_dismissed_dialog_keeps_the_task() {
    run(async |app, page| {
        page.goto(app.url("/tasks/1/edit")).goto().await?;
        confirm(page, "Delete task", "Delete this task?", false).await?;
        expect_page(page)
            .to_have_url(&app.url("/tasks/1/edit"))
            .await?;
        page.goto(app.url("/tasks")).goto().await?;
        expect(&page.locator("#total"))
            .to_contain_text("3 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn a_deleted_task_leaves_the_others() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Call Ana")
            .build()
            .click()
            .await?;
        confirm(page, "Delete task", "Delete this task?", true).await?;
        expect(&page.locator("#status"))
            .to_contain_text("Deleted Call Ana.")
            .await?;
        expect(&page.locator("#tasks"))
            .to_contain_text("Buy milk")
            .await?;
        expect(&page.locator("#tasks"))
            .to_contain_text("Write report")
            .await?;
        expect(&page.locator("tr.task")).to_have_count(2).await?;
        Ok(())
    })
}

#[test]
fn the_report_and_its_comments_arrive() {
    run(async |app, page| {
        page.goto(app.url("/report")).goto().await?;
        expect_page(page).to_have_title("Report").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Load comments")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Ship it").last())
            .to_be_visible()
            .await?;
        expect(&page.locator("#comments li"))
            .to_have_count(3)
            .await?;
        expect(&page.locator("#report"))
            .to_contain_text("The report is ready")
            .await?;
        Ok(())
    })
}

#[test]
fn comments_load_twice() {
    run(async |app, page| {
        page.goto(app.url("/report")).goto().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Load comments")
            .build()
            .click()
            .await?;
        expect(&page.locator("#comments li"))
            .to_have_count(3)
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Load comments")
            .build()
            .click()
            .await?;
        expect(&page.locator("#comments li"))
            .to_have_count(6)
            .await?;
        Ok(())
    })
}

#[test]
fn a_reload_clears_the_comments() {
    run(async |app, page| {
        page.goto(app.url("/report")).goto().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Load comments")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Needs charts").last())
            .to_be_visible()
            .await?;
        page.reload().await?;
        expect(&page.locator("#comments li"))
            .to_have_count(0)
            .await?;
        expect(&page.get_by_text_exact("The report is ready").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn a_document_is_uploaded() {
    run(async |app, page| {
        page.goto(app.url("/upload")).goto().await?;
        fill(page, "Caption", "Shopping").await?;
        page.get_by_label("Document")
            .set_input_files(&[fixture("notes.txt")])
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Send document")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Shopping: notes.txt has 23 bytes.")
            .await?;
        Ok(())
    })
}

#[test]
fn a_spreadsheet_is_uploaded() {
    run(async |app, page| {
        page.goto(app.url("/upload")).goto().await?;
        page.get_by_label("Document")
            .set_input_files(&[fixture("scores.csv")])
            .await?;
        fill(page, "Caption", "Scores").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Send document")
            .build()
            .click()
            .await?;
        expect(&page.locator("#status"))
            .to_contain_text("Scores: scores.csv has 17 bytes.")
            .await?;
        Ok(())
    })
}

#[test]
fn an_image_is_rejected() {
    run(async |app, page| {
        page.goto(app.url("/upload")).goto().await?;
        fill(page, "Caption", "Holiday").await?;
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
            .to_have_value("Holiday")
            .await?;
        Ok(())
    })
}

#[test]
fn an_upload_needs_a_caption() {
    run(async |app, page| {
        page.goto(app.url("/upload")).goto().await?;
        page.get_by_label("Document")
            .set_input_files(&[fixture("notes.txt")])
            .await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Send document")
            .build()
            .click()
            .await?;
        expect(&page.locator("#caption-error"))
            .to_contain_text("required")
            .await?;
        expect(&page.locator("body").locator("*").filter().has_text("bytes"))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_leads_to_the_second() {
    run(async |app, page| {
        page.goto(app.url("/signup/account")).goto().await?;
        fill(page, "Name", "Ana").await?;
        fill(page, "Email", "ana@example.com").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect_page(page)
            .to_have_url(&app.url("/signup/plan"))
            .await?;
        expect(&page.get_by_text_exact("Step 2 of 3").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_checks_its_fields() {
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
        expect(&page.locator("#email-error"))
            .to_contain_text("required")
            .await?;
        expect_page(page)
            .to_have_url(&app.url("/signup/account"))
            .await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_keeps_the_name() {
    run(async |app, page| {
        page.goto(app.url("/signup/account")).goto().await?;
        fill(page, "Name", "Ana").await?;
        fill(page, "Email", "not an email").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#email-error"))
            .to_contain_text("valid email")
            .await?;
        expect(&page.get_by_label("Name"))
            .to_have_value("Ana")
            .await?;
        Ok(())
    })
}

#[test]
fn the_second_sign_up_step_checks_its_fields() {
    run(async |app, page| {
        page.goto(app.url("/signup/account")).goto().await?;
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
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#plan-error"))
            .to_contain_text("required")
            .await?;
        expect(&page.locator("#terms-error"))
            .to_contain_text("required")
            .await?;
        Ok(())
    })
}

#[test]
fn the_sign_up_reaches_the_review() {
    run(async |app, page| {
        page.goto(app.url("/signup/account")).goto().await?;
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
        page.get_by_label("I accept the terms").check().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Continue")
            .build()
            .click()
            .await?;
        expect(&page.locator("#price"))
            .to_contain_text("20 euros a month")
            .await?;
        Ok(())
    })
}

#[test]
fn a_guest_walks_through_the_site() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Tasks")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/tasks")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Upload")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/upload")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Log in")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/login")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Home")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Welcome to Taskboard").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_announcement_leads_back_home() {
    run(async |app, page| {
        page.goto(app.url("/old")).goto().await?;
        expect_page(page).to_have_url(&app.url("/landing")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Home")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/")).await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Read the announcement")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/landing")).await?;
        expect(&page.get_by_text_exact("You have landed").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn a_second_visit_to_a_task_shows_the_change() {
    run(async |app, page| {
        page.goto(app.url("/tasks/1/edit")).goto().await?;
        fill(page, "Title", "Buy bread").await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Save task")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/tasks")).await?;
        page.goto(app.url("/tasks/1/edit")).goto().await?;
        expect(&page.get_by_label("Title"))
            .to_have_value("Buy bread")
            .await?;
        Ok(())
    })
}

#[test]
fn fields_keep_their_values_apart() {
    run(async |app, page| {
        page.goto(app.url("/fields")).goto().await?;
        fill(page, "Field 1", "one").await?;
        fill(page, "Field 2", "two").await?;
        fill(page, "Field 3", "three").await?;
        expect(&page.get_by_label("Field 1"))
            .to_have_value("one")
            .await?;
        expect(&page.get_by_label("Field 2"))
            .to_have_value("two")
            .await?;
        expect(&page.get_by_label("Field 3"))
            .to_have_value("three")
            .await?;
        expect(&page.get_by_label("Field 4"))
            .to_have_value("")
            .await?;
        Ok(())
    })
}
