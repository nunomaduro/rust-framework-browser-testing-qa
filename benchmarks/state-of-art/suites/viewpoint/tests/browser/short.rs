//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn home_shows_the_welcome() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        expect(&page.get_by_text_exact("Welcome to Taskboard").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn home_has_its_title() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        expect_page(page).to_have_title("Taskboard").await?;
        Ok(())
    })
}

#[test]
fn home_shows_the_tagline() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        expect(
            &page
                .get_by_text_exact("Plan your week with your team.")
                .last(),
        )
        .to_be_visible()
        .await?;
        expect(
            &page
                .locator("body")
                .locator("*")
                .filter()
                .has_text("Sign out"),
        )
        .to_have_count(0)
        .await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_tasks() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Tasks")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/tasks")).await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_sign_up() {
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
        Ok(())
    })
}

#[test]
fn home_links_to_the_upload() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Upload")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_title("Upload").await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_login() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Log in")
            .build()
            .click()
            .await?;
        expect_page(page).to_have_url(&app.url("/login")).await?;
        Ok(())
    })
}

#[test]
fn login_shows_its_heading() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        expect(&page.get_by_text_exact("Log in to Taskboard").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn login_has_its_title() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        expect_page(page).to_have_title("Log in").await?;
        Ok(())
    })
}

#[test]
fn login_starts_with_an_empty_email() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        expect(&page.get_by_label("Email"))
            .to_have_value("")
            .await?;
        Ok(())
    })
}

#[test]
fn login_keeps_what_the_user_types() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        fill(page, "Email", "taylor@example.com").await?;
        expect(&page.get_by_label("Email"))
            .to_have_value("taylor@example.com")
            .await?;
        Ok(())
    })
}

#[test]
fn login_requires_an_email() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.locator("#email-error"))
            .to_contain_text("required")
            .await?;
        Ok(())
    })
}

#[test]
fn login_requires_a_password() {
    run(async |app, page| {
        page.goto(app.url("/login")).goto().await?;
        page.get_by_role(AriaRole::Button)
            .with_name("Sign in")
            .build()
            .click()
            .await?;
        expect(&page.locator("#password-error"))
            .to_contain_text("required")
            .await?;
        Ok(())
    })
}

#[test]
fn guests_cannot_open_the_dashboard() {
    run(async |app, page| {
        page.goto(app.url("/dashboard")).goto().await?;
        expect_page(page).to_have_url(&app.url("/login")).await?;
        Ok(())
    })
}

#[test]
fn guests_do_not_see_the_dashboard() {
    run(async |app, page| {
        page.goto(app.url("/dashboard")).goto().await?;
        expect(&page.get_by_text_exact("Log in to Taskboard").last())
            .to_be_visible()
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
fn tasks_show_their_total() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        expect(&page.locator("#total"))
            .to_contain_text("3 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn tasks_list_every_row() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        expect(&page.locator("tr.task")).to_have_count(3).await?;
        Ok(())
    })
}

#[test]
fn tasks_show_a_title() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        expect(&page.get_by_text_exact("Buy milk").last())
            .to_be_visible()
            .await?;
        expect(&page.get_by_text_exact("Call Ana").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn tasks_have_their_title() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        expect_page(page).to_have_title("Tasks").await?;
        Ok(())
    })
}

#[test]
fn tasks_link_to_the_form() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("New task")
            .build()
            .click()
            .await?;
        expect_page(page)
            .to_have_url(&app.url("/tasks/create"))
            .await?;
        Ok(())
    })
}

#[test]
fn a_task_links_to_its_form() {
    run(async |app, page| {
        page.goto(app.url("/tasks")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Buy milk")
            .build()
            .click()
            .await?;
        expect(&page.get_by_text_exact("Edit the task").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_task_form_starts_empty() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        expect(&page.get_by_label("Title"))
            .to_have_value("")
            .await?;
        expect(&page.get_by_label("Priority"))
            .to_have_value("normal")
            .await?;
        Ok(())
    })
}

#[test]
fn a_new_task_starts_unfinished() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        expect(&page.get_by_label("Finished"))
            .not()
            .to_be_checked()
            .await?;
        Ok(())
    })
}

#[test]
fn a_new_task_needs_a_title() {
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
        Ok(())
    })
}

#[test]
fn a_task_form_shows_the_task() {
    run(async |app, page| {
        page.goto(app.url("/tasks/1/edit")).goto().await?;
        expect(&page.get_by_label("Title"))
            .to_have_value("Buy milk")
            .await?;
        Ok(())
    })
}

#[test]
fn a_task_form_shows_the_priority() {
    run(async |app, page| {
        page.goto(app.url("/tasks/2/edit")).goto().await?;
        expect(&page.get_by_label("Priority"))
            .to_have_value("high")
            .await?;
        Ok(())
    })
}

#[test]
fn a_finished_box_can_be_checked() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        page.get_by_label("Finished").check().await?;
        expect(&page.get_by_label("Finished"))
            .to_be_checked()
            .await?;
        Ok(())
    })
}

#[test]
fn a_priority_can_be_selected() {
    run(async |app, page| {
        page.goto(app.url("/tasks/create")).goto().await?;
        page.get_by_label("Priority")
            .select_option()
            .value("high")
            .await?;
        expect(&page.get_by_label("Priority"))
            .to_have_value("high")
            .await?;
        Ok(())
    })
}

#[test]
fn the_report_arrives_late() {
    run(async |app, page| {
        page.goto(app.url("/report")).goto().await?;
        expect(&page.get_by_text_exact("The report is ready").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_report_replaces_the_placeholder() {
    run(async |app, page| {
        page.goto(app.url("/report")).goto().await?;
        expect(&page.locator("#report"))
            .to_contain_text("The report is ready")
            .await?;
        expect(
            &page
                .locator("body")
                .locator("*")
                .filter()
                .has_text("Loading"),
        )
        .to_have_count(0)
        .await?;
        Ok(())
    })
}

#[test]
fn the_report_starts_without_comments() {
    run(async |app, page| {
        page.goto(app.url("/report")).goto().await?;
        expect(&page.locator("#comments li"))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn the_comments_arrive_after_a_click() {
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
        Ok(())
    })
}

#[test]
fn the_upload_shows_its_form() {
    run(async |app, page| {
        page.goto(app.url("/upload")).goto().await?;
        expect(&page.get_by_text_exact("Send a document").last())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_upload_needs_a_document() {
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
        Ok(())
    })
}

#[test]
fn an_old_address_redirects() {
    run(async |app, page| {
        page.goto(app.url("/old")).goto().await?;
        expect_page(page).to_have_url(&app.url("/landing")).await?;
        Ok(())
    })
}

#[test]
fn an_old_address_shows_the_announcement() {
    run(async |app, page| {
        page.goto(app.url("/old")).goto().await?;
        expect(&page.get_by_text_exact("You have landed").last())
            .to_be_visible()
            .await?;
        expect_page(page).to_have_title("Announcement").await?;
        Ok(())
    })
}

#[test]
fn the_announcement_follows_three_redirects() {
    run(async |app, page| {
        page.goto(app.url("/")).goto().await?;
        page.get_by_role(AriaRole::Link)
            .with_name("Read the announcement")
            .build()
            .click()
            .await?;
        expect(&page.locator("#hops"))
            .to_contain_text("Three redirects led here.")
            .await?;
        Ok(())
    })
}

#[test]
fn the_sign_up_starts_at_step_one() {
    run(async |app, page| {
        page.goto(app.url("/signup/account")).goto().await?;
        expect(&page.get_by_text_exact("Step 1 of 3").last())
            .to_be_visible()
            .await?;
        expect_page(page).to_have_title("Your account").await?;
        Ok(())
    })
}

#[test]
fn the_plan_needs_an_account_first() {
    run(async |app, page| {
        page.goto(app.url("/signup/plan")).goto().await?;
        expect_page(page)
            .to_have_url(&app.url("/signup/account"))
            .await?;
        Ok(())
    })
}

#[test]
fn the_review_needs_an_account_first() {
    run(async |app, page| {
        page.goto(app.url("/signup/review")).goto().await?;
        expect_page(page)
            .to_have_url(&app.url("/signup/account"))
            .await?;
        Ok(())
    })
}
