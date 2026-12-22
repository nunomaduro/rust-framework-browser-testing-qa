//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn home_shows_the_welcome() {
    run(async |page| {
        page.goto("/", None).await?;
        expect(page.get_by_text("Welcome to Taskboard", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn home_has_its_title() {
    run(async |page| {
        page.goto("/", None).await?;
        expect_page(&page).to_have_title("Taskboard").await?;
        Ok(())
    })
}

#[test]
fn home_shows_the_tagline() {
    run(async |page| {
        page.goto("/", None).await?;
        expect(
            page.get_by_text("Plan your week with your team.", false)
                .first(),
        )
        .to_be_visible()
        .await?;
        expect(page.get_by_text("Sign out", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_tasks() {
    run(async |page| {
        page.goto("/", None).await?;
        link(&page, "Tasks").click(None).await?;
        expect_page(&page).to_have_url("/tasks").await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_sign_up() {
    run(async |page| {
        page.goto("/", None).await?;
        link(&page, "Sign up").click(None).await?;
        expect(page.get_by_text("Step 1 of 3", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_upload() {
    run(async |page| {
        page.goto("/", None).await?;
        link(&page, "Upload").click(None).await?;
        expect_page(&page).to_have_title("Upload").await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_login() {
    run(async |page| {
        page.goto("/", None).await?;
        link(&page, "Log in").click(None).await?;
        expect_page(&page).to_have_url("/login").await?;
        Ok(())
    })
}

#[test]
fn login_shows_its_heading() {
    run(async |page| {
        page.goto("/login", None).await?;
        expect(page.get_by_text("Log in to Taskboard", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn login_has_its_title() {
    run(async |page| {
        page.goto("/login", None).await?;
        expect_page(&page).to_have_title("Log in").await?;
        Ok(())
    })
}

#[test]
fn login_starts_with_an_empty_email() {
    run(async |page| {
        page.goto("/login", None).await?;
        expect(page.get_by_label("Email", true))
            .to_have_value("")
            .await?;
        Ok(())
    })
}

#[test]
fn login_keeps_what_the_user_types() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        expect(page.get_by_label("Email", true))
            .to_have_value("taylor@example.com")
            .await?;
        Ok(())
    })
}

#[test]
fn login_requires_an_email() {
    run(async |page| {
        page.goto("/login", None).await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("required")
            .await?;
        Ok(())
    })
}

#[test]
fn login_requires_a_password() {
    run(async |page| {
        page.goto("/login", None).await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#password-error"))
            .to_contain_text("required")
            .await?;
        Ok(())
    })
}

#[test]
fn guests_cannot_open_the_dashboard() {
    run(async |page| {
        page.goto("/dashboard", None).await?;
        expect_page(&page).to_have_url("/login").await?;
        Ok(())
    })
}

#[test]
fn guests_do_not_see_the_dashboard() {
    run(async |page| {
        page.goto("/dashboard", None).await?;
        expect(page.get_by_text("Log in to Taskboard", false).first())
            .to_be_visible()
            .await?;
        expect(page.get_by_text("Welcome back", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn tasks_show_their_total() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        expect(page.locator("#total"))
            .to_contain_text("3 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn tasks_list_every_row() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        expect(page.locator("tr.task")).to_have_count(3).await?;
        Ok(())
    })
}

#[test]
fn tasks_show_a_title() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        expect(page.get_by_text("Buy milk", false).first())
            .to_be_visible()
            .await?;
        expect(page.get_by_text("Call Ana", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn tasks_have_their_title() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        expect_page(&page).to_have_title("Tasks").await?;
        Ok(())
    })
}

#[test]
fn tasks_link_to_the_form() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        link(&page, "New task").click(None).await?;
        expect_page(&page).to_have_url("/tasks/create").await?;
        Ok(())
    })
}

#[test]
fn a_task_links_to_its_form() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        link(&page, "Buy milk").click(None).await?;
        expect(page.get_by_text("Edit the task", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_task_form_starts_empty() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        expect(page.get_by_label("Title", true))
            .to_have_value("")
            .await?;
        expect(page.get_by_label("Priority", true))
            .to_have_value("normal")
            .await?;
        Ok(())
    })
}

#[test]
fn a_new_task_starts_unfinished() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        expect(page.get_by_label("Finished", true))
            .to_be_unchecked()
            .await?;
        Ok(())
    })
}

#[test]
fn a_new_task_needs_a_title() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#title-error"))
            .to_contain_text("required")
            .await?;
        Ok(())
    })
}

#[test]
fn a_task_form_shows_the_task() {
    run(async |page| {
        page.goto("/tasks/1/edit", None).await?;
        expect(page.get_by_label("Title", true))
            .to_have_value("Buy milk")
            .await?;
        Ok(())
    })
}

#[test]
fn a_task_form_shows_the_priority() {
    run(async |page| {
        page.goto("/tasks/2/edit", None).await?;
        expect(page.get_by_label("Priority", true))
            .to_have_value("high")
            .await?;
        Ok(())
    })
}

#[test]
fn a_finished_box_can_be_checked() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        page.get_by_label("Finished", true).check(None).await?;
        expect(page.get_by_label("Finished", true))
            .to_be_checked()
            .await?;
        Ok(())
    })
}

#[test]
fn a_priority_can_be_selected() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        page.get_by_label("Priority", true)
            .select_option("high", None)
            .await?;
        expect(page.get_by_label("Priority", true))
            .to_have_value("high")
            .await?;
        Ok(())
    })
}

#[test]
fn the_report_arrives_late() {
    run(async |page| {
        page.goto("/report", None).await?;
        expect(page.get_by_text("The report is ready", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_report_replaces_the_placeholder() {
    run(async |page| {
        page.goto("/report", None).await?;
        expect(page.locator("#report"))
            .to_contain_text("The report is ready")
            .await?;
        expect(page.get_by_text("Loading", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn the_report_starts_without_comments() {
    run(async |page| {
        page.goto("/report", None).await?;
        expect(page.locator("#comments li"))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn the_comments_arrive_after_a_click() {
    run(async |page| {
        page.goto("/report", None).await?;
        button(&page, "Load comments").click(None).await?;
        expect(page.locator("#comments li"))
            .to_have_count(3)
            .await?;
        Ok(())
    })
}

#[test]
fn the_upload_shows_its_form() {
    run(async |page| {
        page.goto("/upload", None).await?;
        expect(page.get_by_text("Send a document", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_upload_needs_a_document() {
    run(async |page| {
        page.goto("/upload", None).await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#document-error"))
            .to_contain_text("required")
            .await?;
        Ok(())
    })
}

#[test]
fn an_old_address_redirects() {
    run(async |page| {
        page.goto("/old", None).await?;
        expect_page(&page).to_have_url("/landing").await?;
        Ok(())
    })
}

#[test]
fn an_old_address_shows_the_announcement() {
    run(async |page| {
        page.goto("/old", None).await?;
        expect(page.get_by_text("You have landed", false).first())
            .to_be_visible()
            .await?;
        expect_page(&page).to_have_title("Announcement").await?;
        Ok(())
    })
}

#[test]
fn the_announcement_follows_three_redirects() {
    run(async |page| {
        page.goto("/", None).await?;
        link(&page, "Read the announcement").click(None).await?;
        expect(page.locator("#hops"))
            .to_contain_text("Three redirects led here.")
            .await?;
        Ok(())
    })
}

#[test]
fn the_sign_up_starts_at_step_one() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        expect(page.get_by_text("Step 1 of 3", false).first())
            .to_be_visible()
            .await?;
        expect_page(&page).to_have_title("Your account").await?;
        Ok(())
    })
}

#[test]
fn the_plan_needs_an_account_first() {
    run(async |page| {
        page.goto("/signup/plan", None).await?;
        expect_page(&page).to_have_url("/signup/account").await?;
        Ok(())
    })
}

#[test]
fn the_review_needs_an_account_first() {
    run(async |page| {
        page.goto("/signup/review", None).await?;
        expect_page(&page).to_have_url("/signup/account").await?;
        Ok(())
    })
}
