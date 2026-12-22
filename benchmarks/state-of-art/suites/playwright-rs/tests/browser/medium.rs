//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn taylor_signs_in() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect_page(&page).to_have_url("/dashboard").await?;
        expect(page.get_by_text("Welcome back, Taylor", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn taylor_sees_the_open_tasks_after_signing_in() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#open"))
            .to_contain_text("3 open tasks")
            .await?;
        expect_page(&page).to_have_title("Dashboard").await?;
        Ok(())
    })
}

#[test]
fn a_wrong_password_is_rejected() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("wrong", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("do not match")
            .await?;
        expect_page(&page).to_have_url("/login").await?;
        Ok(())
    })
}

#[test]
fn a_failed_login_keeps_the_email() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("wrong", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("do not match")
            .await?;
        expect(page.get_by_label("Email", true))
            .to_have_value("taylor@example.com")
            .await?;
        expect(page.get_by_label("Password", true))
            .to_have_value("")
            .await?;
        Ok(())
    })
}

#[test]
fn an_unknown_user_is_rejected() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("nobody@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("do not match")
            .await?;
        expect(page.get_by_text("Welcome back", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn a_malformed_email_is_rejected() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("taylor", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("valid email")
            .await?;
        expect(page.get_by_label("Email", true))
            .to_have_value("taylor")
            .await?;
        Ok(())
    })
}

#[test]
fn signing_in_returns_to_the_page_asked_for() {
    run(async |page| {
        page.goto("/dashboard", None).await?;
        expect_page(&page).to_have_url("/login").await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect_page(&page).to_have_url("/dashboard").await?;
        Ok(())
    })
}

#[test]
fn taylor_signs_out() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect_page(&page).to_have_url("/dashboard").await?;
        button(&page, "Sign out").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("You are signed out.")
            .await?;
        expect(page.get_by_text("Dashboard", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn a_session_survives_a_reload() {
    run(async |page| {
        page.goto("/login", None).await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.get_by_text("Welcome back, Taylor", false).first())
            .to_be_visible()
            .await?;
        page.reload(None).await?;
        expect(page.get_by_text("Welcome back, Taylor", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_navigation_changes_after_signing_in() {
    run(async |page| {
        page.goto("/login", None).await?;
        expect(page.get_by_text("Log in to Taskboard", false).first())
            .to_be_visible()
            .await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.get_by_text("Dashboard", false).first())
            .to_be_visible()
            .await?;
        expect(page.get_by_text("Sign out", false).first())
            .to_be_visible()
            .await?;
        expect(page.get_by_text("Log in", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn a_task_is_created() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        page.get_by_label("Title", true)
            .fill("Water plants", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect_page(&page).to_have_url("/tasks").await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Water plants.")
            .await?;
        expect(page.locator("#total"))
            .to_contain_text("4 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn an_urgent_task_is_created() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        link(&page, "New task").click(None).await?;
        page.get_by_label("Title", true)
            .fill("Fix the roof", None)
            .await?;
        page.get_by_label("Priority", true)
            .select_option("high", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Fix the roof.")
            .await?;
        expect(page.locator("tr.task")).to_have_count(4).await?;
        Ok(())
    })
}

#[test]
fn a_finished_task_is_created() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        page.get_by_label("Title", true)
            .fill("Old chore", None)
            .await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Old chore.")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        Ok(())
    })
}

#[test]
fn a_short_title_is_rejected() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        page.get_by_label("Title", true).fill("ab", None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#title-error"))
            .to_contain_text("at least 3")
            .await?;
        expect(page.get_by_label("Title", true))
            .to_have_value("ab")
            .await?;
        Ok(())
    })
}

#[test]
fn a_rejected_task_keeps_its_choices() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        page.get_by_label("Priority", true)
            .select_option("low", None)
            .await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#title-error"))
            .to_contain_text("required")
            .await?;
        expect(page.get_by_label("Priority", true))
            .to_have_value("low")
            .await?;
        expect(page.get_by_label("Finished", true))
            .to_be_checked()
            .await?;
        Ok(())
    })
}

#[test]
fn a_rejected_task_can_be_fixed() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#title-error"))
            .to_contain_text("required")
            .await?;
        page.get_by_label("Title", true)
            .fill("Paint the door", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Paint the door.")
            .await?;
        expect(page.locator("tr.task")).to_have_count(4).await?;
        Ok(())
    })
}

#[test]
fn a_task_is_renamed() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        link(&page, "Buy milk").click(None).await?;
        page.get_by_label("Title", true)
            .fill("Buy oat milk", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Buy oat milk.")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("Buy oat milk")
            .await?;
        expect(page.locator("tr.task")).to_have_count(3).await?;
        Ok(())
    })
}

#[test]
fn a_task_changes_priority() {
    run(async |page| {
        page.goto("/tasks/3/edit", None).await?;
        expect(page.get_by_label("Priority", true))
            .to_have_value("low")
            .await?;
        page.get_by_label("Priority", true)
            .select_option("high", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Call Ana.")
            .await?;
        expect(page.get_by_text("low", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn a_task_is_finished() {
    run(async |page| {
        page.goto("/tasks/1/edit", None).await?;
        expect(page.get_by_label("Finished", true))
            .to_be_unchecked()
            .await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Buy milk.")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        Ok(())
    })
}

#[test]
fn an_edit_keeps_its_value() {
    run(async |page| {
        page.goto("/tasks/2/edit", None).await?;
        page.get_by_label("Title", true)
            .fill("Write the report", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect_page(&page).to_have_url("/tasks").await?;
        link(&page, "Write the report").click(None).await?;
        expect(page.get_by_label("Title", true))
            .to_have_value("Write the report")
            .await?;
        expect(page.get_by_label("Priority", true))
            .to_have_value("high")
            .await?;
        Ok(())
    })
}

#[test]
fn an_empty_edit_is_rejected() {
    run(async |page| {
        page.goto("/tasks/1/edit", None).await?;
        page.get_by_label("Title", true).fill("", None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#title-error"))
            .to_contain_text("required")
            .await?;
        expect_page(&page).to_have_title("Edit task").await?;
        Ok(())
    })
}

#[test]
fn a_task_is_deleted() {
    run(async |page| {
        page.goto("/tasks/1/edit", None).await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        expect_page(&page).to_have_url("/tasks").await?;
        expect(page.locator("#status"))
            .to_contain_text("Deleted Buy milk.")
            .await?;
        expect(page.locator("#total"))
            .to_contain_text("2 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn a_dismissed_dialog_keeps_the_task() {
    run(async |page| {
        page.goto("/tasks/1/edit", None).await?;
        confirm(&page, "Delete task", "Delete this task?", false).await?;
        expect_page(&page).to_have_url("/tasks/1/edit").await?;
        page.goto("/tasks", None).await?;
        expect(page.locator("#total"))
            .to_contain_text("3 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn a_deleted_task_leaves_the_others() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        link(&page, "Call Ana").click(None).await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        expect(page.locator("#status"))
            .to_contain_text("Deleted Call Ana.")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("Buy milk")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("Write report")
            .await?;
        expect(page.locator("tr.task")).to_have_count(2).await?;
        Ok(())
    })
}

#[test]
fn the_report_and_its_comments_arrive() {
    run(async |page| {
        page.goto("/report", None).await?;
        expect_page(&page).to_have_title("Report").await?;
        button(&page, "Load comments").click(None).await?;
        expect(page.get_by_text("Ship it", false).first())
            .to_be_visible()
            .await?;
        expect(page.locator("#comments li"))
            .to_have_count(3)
            .await?;
        expect(page.locator("#report"))
            .to_contain_text("The report is ready")
            .await?;
        Ok(())
    })
}

#[test]
fn comments_load_twice() {
    run(async |page| {
        page.goto("/report", None).await?;
        button(&page, "Load comments").click(None).await?;
        expect(page.locator("#comments li"))
            .to_have_count(3)
            .await?;
        button(&page, "Load comments").click(None).await?;
        expect(page.locator("#comments li"))
            .to_have_count(6)
            .await?;
        Ok(())
    })
}

#[test]
fn a_reload_clears_the_comments() {
    run(async |page| {
        page.goto("/report", None).await?;
        button(&page, "Load comments").click(None).await?;
        expect(page.get_by_text("Needs charts", false).first())
            .to_be_visible()
            .await?;
        page.reload(None).await?;
        expect(page.locator("#comments li"))
            .to_have_count(0)
            .await?;
        expect(page.get_by_text("The report is ready", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn a_document_is_uploaded() {
    run(async |page| {
        page.goto("/upload", None).await?;
        page.get_by_label("Caption", true)
            .fill("Shopping", None)
            .await?;
        page.get_by_label("Document", true)
            .set_input_files(&fixture("notes.txt"), None)
            .await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Shopping: notes.txt has 23 bytes.")
            .await?;
        Ok(())
    })
}

#[test]
fn a_spreadsheet_is_uploaded() {
    run(async |page| {
        page.goto("/upload", None).await?;
        page.get_by_label("Document", true)
            .set_input_files(&fixture("scores.csv"), None)
            .await?;
        page.get_by_label("Caption", true)
            .fill("Scores", None)
            .await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Scores: scores.csv has 17 bytes.")
            .await?;
        Ok(())
    })
}

#[test]
fn an_image_is_rejected() {
    run(async |page| {
        page.goto("/upload", None).await?;
        page.get_by_label("Caption", true)
            .fill("Holiday", None)
            .await?;
        page.get_by_label("Document", true)
            .set_input_files(&fixture("photo.gif"), None)
            .await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#document-error"))
            .to_contain_text("must")
            .await?;
        expect(page.get_by_label("Caption", true))
            .to_have_value("Holiday")
            .await?;
        Ok(())
    })
}

#[test]
fn an_upload_needs_a_caption() {
    run(async |page| {
        page.goto("/upload", None).await?;
        page.get_by_label("Document", true)
            .set_input_files(&fixture("notes.txt"), None)
            .await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#caption-error"))
            .to_contain_text("required")
            .await?;
        expect(page.get_by_text("bytes", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_leads_to_the_second() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        page.get_by_label("Name", true).fill("Ana", None).await?;
        page.get_by_label("Email", true)
            .fill("ana@example.com", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect_page(&page).to_have_url("/signup/plan").await?;
        expect(page.get_by_text("Step 2 of 3", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_checks_its_fields() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#name-error"))
            .to_contain_text("required")
            .await?;
        expect(page.locator("#email-error"))
            .to_contain_text("required")
            .await?;
        expect_page(&page).to_have_url("/signup/account").await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_keeps_the_name() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        page.get_by_label("Name", true).fill("Ana", None).await?;
        page.get_by_label("Email", true)
            .fill("not an email", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("valid email")
            .await?;
        expect(page.get_by_label("Name", true))
            .to_have_value("Ana")
            .await?;
        Ok(())
    })
}

#[test]
fn the_second_sign_up_step_checks_its_fields() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        page.get_by_label("Name", true).fill("Ana", None).await?;
        page.get_by_label("Email", true)
            .fill("ana@example.com", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.get_by_text("Step 2 of 3", false).first())
            .to_be_visible()
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#plan-error"))
            .to_contain_text("required")
            .await?;
        expect(page.locator("#terms-error"))
            .to_contain_text("required")
            .await?;
        Ok(())
    })
}

#[test]
fn the_sign_up_reaches_the_review() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        page.get_by_label("Name", true).fill("Ana", None).await?;
        page.get_by_label("Email", true)
            .fill("ana@example.com", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.get_by_text("Step 2 of 3", false).first())
            .to_be_visible()
            .await?;
        page.get_by_label("Plan", true)
            .select_option("team", None)
            .await?;
        page.get_by_label("I accept the terms", true)
            .check(None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#price"))
            .to_contain_text("20 euros a month")
            .await?;
        Ok(())
    })
}

#[test]
fn a_guest_walks_through_the_site() {
    run(async |page| {
        page.goto("/", None).await?;
        link(&page, "Tasks").click(None).await?;
        expect_page(&page).to_have_url("/tasks").await?;
        link(&page, "Upload").click(None).await?;
        expect_page(&page).to_have_url("/upload").await?;
        link(&page, "Log in").click(None).await?;
        expect_page(&page).to_have_url("/login").await?;
        link(&page, "Home").click(None).await?;
        expect(page.get_by_text("Welcome to Taskboard", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_announcement_leads_back_home() {
    run(async |page| {
        page.goto("/old", None).await?;
        expect_page(&page).to_have_url("/landing").await?;
        link(&page, "Home").click(None).await?;
        expect_page(&page).to_have_url("/").await?;
        link(&page, "Read the announcement").click(None).await?;
        expect_page(&page).to_have_url("/landing").await?;
        expect(page.get_by_text("You have landed", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn a_second_visit_to_a_task_shows_the_change() {
    run(async |page| {
        page.goto("/tasks/1/edit", None).await?;
        page.get_by_label("Title", true)
            .fill("Buy bread", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect_page(&page).to_have_url("/tasks").await?;
        page.goto("/tasks/1/edit", None).await?;
        expect(page.get_by_label("Title", true))
            .to_have_value("Buy bread")
            .await?;
        Ok(())
    })
}

#[test]
fn fields_keep_their_values_apart() {
    run(async |page| {
        page.goto("/fields", None).await?;
        page.get_by_label("Field 1", true).fill("one", None).await?;
        page.get_by_label("Field 2", true).fill("two", None).await?;
        page.get_by_label("Field 3", true)
            .fill("three", None)
            .await?;
        expect(page.get_by_label("Field 1", true))
            .to_have_value("one")
            .await?;
        expect(page.get_by_label("Field 2", true))
            .to_have_value("two")
            .await?;
        expect(page.get_by_label("Field 3", true))
            .to_have_value("three")
            .await?;
        expect(page.get_by_label("Field 4", true))
            .to_have_value("")
            .await?;
        Ok(())
    })
}
