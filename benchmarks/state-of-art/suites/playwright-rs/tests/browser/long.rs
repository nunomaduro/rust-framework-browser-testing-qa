//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn a_working_day() {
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
        expect(page.locator("#open"))
            .to_contain_text("3 open tasks")
            .await?;
        link(&page, "Tasks").click(None).await?;
        expect_page(&page).to_have_url("/tasks").await?;
        link(&page, "New task").click(None).await?;
        page.get_by_label("Title", true)
            .fill("Book flights", None)
            .await?;
        page.get_by_label("Priority", true)
            .select_option("high", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Book flights.")
            .await?;
        expect(page.locator("tr.task")).to_have_count(4).await?;
        link(&page, "Dashboard").click(None).await?;
        expect(page.locator("#open"))
            .to_contain_text("4 open tasks")
            .await?;
        button(&page, "Sign out").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("You are signed out.")
            .await?;
        Ok(())
    })
}

#[test]
fn finishing_every_task() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        link(&page, "Buy milk").click(None).await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Buy milk.")
            .await?;
        link(&page, "Call Ana").click(None).await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Call Ana.")
            .await?;
        link(&page, "Write report").click(None).await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Write report.")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        expect(page.locator("tr.task")).to_have_count(3).await?;
        Ok(())
    })
}

#[test]
fn deleting_every_task() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        link(&page, "Buy milk").click(None).await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        expect(page.locator("#status"))
            .to_contain_text("Deleted Buy milk.")
            .await?;
        expect(page.locator("#total"))
            .to_contain_text("2 tasks")
            .await?;
        link(&page, "Call Ana").click(None).await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        expect(page.locator("#status"))
            .to_contain_text("Deleted Call Ana.")
            .await?;
        expect(page.locator("#total"))
            .to_contain_text("1 tasks")
            .await?;
        link(&page, "Write report").click(None).await?;
        confirm(&page, "Delete task", "Delete this task?", false).await?;
        expect(page.get_by_text("Edit the task", false).first())
            .to_be_visible()
            .await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        expect(page.locator("#total"))
            .to_contain_text("0 tasks")
            .await?;
        expect(page.locator("tr.task")).to_have_count(0).await?;
        Ok(())
    })
}

#[test]
fn a_task_from_start_to_end() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#title-error"))
            .to_contain_text("required")
            .await?;
        page.get_by_label("Title", true)
            .fill("Plan the party", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Plan the party.")
            .await?;
        link(&page, "Plan the party").click(None).await?;
        expect(page.get_by_label("Title", true))
            .to_have_value("Plan the party")
            .await?;
        page.get_by_label("Priority", true)
            .select_option("low", None)
            .await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Plan the party.")
            .await?;
        link(&page, "Plan the party").click(None).await?;
        expect(page.get_by_label("Finished", true))
            .to_be_checked()
            .await?;
        expect(page.get_by_label("Priority", true))
            .to_have_value("low")
            .await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        expect(page.locator("#status"))
            .to_contain_text("Deleted Plan the party.")
            .await?;
        expect(page.locator("tr.task")).to_have_count(3).await?;
        Ok(())
    })
}

#[test]
fn signing_up_for_a_team() {
    run(async |page| {
        page.goto("/", None).await?;
        link(&page, "Sign up").click(None).await?;
        expect(page.get_by_text("Step 1 of 3", false).first())
            .to_be_visible()
            .await?;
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
        page.get_by_label("Yearly", true).check(None).await?;
        page.get_by_label("I accept the terms", true)
            .check(None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.get_by_text("Step 3 of 3", false).first())
            .to_be_visible()
            .await?;
        expect(page.locator("#who"))
            .to_contain_text("Ana (ana@example.com)")
            .await?;
        expect(page.locator("#what"))
            .to_contain_text("team, yearly")
            .await?;
        expect(page.locator("#price"))
            .to_contain_text("200 euros a year")
            .await?;
        button(&page, "Create account").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Welcome aboard, Ana!")
            .await?;
        Ok(())
    })
}

#[test]
fn signing_up_with_every_mistake() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#name-error"))
            .to_contain_text("required")
            .await?;
        page.get_by_label("Name", true).fill("Joe", None).await?;
        page.get_by_label("Email", true).fill("joe", None).await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("valid email")
            .await?;
        page.get_by_label("Email", true)
            .fill("joe@example.com", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.get_by_text("Step 2 of 3", false).first())
            .to_be_visible()
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#plan-error"))
            .to_contain_text("required")
            .await?;
        page.get_by_label("Plan", true)
            .select_option("starter", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#plan-error")).to_have_count(0).await?;
        expect(page.locator("#terms-error"))
            .to_contain_text("required")
            .await?;
        expect(page.get_by_label("Plan", true))
            .to_have_value("starter")
            .await?;
        page.get_by_label("I accept the terms", true)
            .check(None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#price"))
            .to_contain_text("5 euros a month")
            .await?;
        Ok(())
    })
}

#[test]
fn changing_the_plan_from_the_review() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        page.get_by_label("Name", true).fill("Mia", None).await?;
        page.get_by_label("Email", true)
            .fill("mia@example.com", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.get_by_text("Step 2 of 3", false).first())
            .to_be_visible()
            .await?;
        page.get_by_label("Plan", true)
            .select_option("starter", None)
            .await?;
        page.get_by_label("I accept the terms", true)
            .check(None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#price"))
            .to_contain_text("5 euros a month")
            .await?;
        link(&page, "Change plan").click(None).await?;
        expect(page.get_by_label("Plan", true))
            .to_have_value("starter")
            .await?;
        expect(page.get_by_label("I accept the terms", true))
            .to_be_checked()
            .await?;
        page.get_by_label("Plan", true)
            .select_option("business", None)
            .await?;
        page.get_by_label("Yearly", true).check(None).await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#price"))
            .to_contain_text("500 euros a year")
            .await?;
        Ok(())
    })
}

#[test]
fn changing_the_account_from_the_review() {
    run(async |page| {
        page.goto("/signup/account", None).await?;
        page.get_by_label("Name", true).fill("Mia", None).await?;
        page.get_by_label("Email", true)
            .fill("mia@example.com", None)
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
        expect(page.locator("#who"))
            .to_contain_text("Mia (mia@example.com)")
            .await?;
        link(&page, "Change account").click(None).await?;
        expect(page.get_by_label("Name", true))
            .to_have_value("Mia")
            .await?;
        page.get_by_label("Name", true)
            .fill("Mia Silva", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.get_by_label("Plan", true))
            .to_have_value("team")
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#who"))
            .to_contain_text("Mia Silva (mia@example.com)")
            .await?;
        button(&page, "Create account").click(None).await?;
        expect(
            page.get_by_text("Welcome aboard, Mia Silva!", false)
                .first(),
        )
        .to_be_visible()
        .await?;
        Ok(())
    })
}

#[test]
fn three_uploads_in_a_row() {
    run(async |page| {
        page.goto("/upload", None).await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#document-error"))
            .to_contain_text("required")
            .await?;
        expect(page.locator("#caption-error"))
            .to_contain_text("required")
            .await?;
        page.get_by_label("Caption", true)
            .fill("First", None)
            .await?;
        page.get_by_label("Document", true)
            .set_input_files(&fixture("photo.gif"), None)
            .await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#document-error"))
            .to_contain_text("must")
            .await?;
        expect(page.get_by_label("Caption", true))
            .to_have_value("First")
            .await?;
        page.get_by_label("Document", true)
            .set_input_files(&fixture("notes.txt"), None)
            .await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("First: notes.txt has 23 bytes.")
            .await?;
        page.get_by_label("Caption", true)
            .fill("Second", None)
            .await?;
        page.get_by_label("Document", true)
            .set_input_files(&fixture("scores.csv"), None)
            .await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Second: scores.csv has 17 bytes.")
            .await?;
        Ok(())
    })
}

#[test]
fn a_tour_of_every_page() {
    run(async |page| {
        page.goto("/", None).await?;
        expect_page(&page).to_have_title("Taskboard").await?;
        link(&page, "Tasks").click(None).await?;
        expect_page(&page).to_have_title("Tasks").await?;
        link(&page, "New task").click(None).await?;
        expect_page(&page).to_have_title("New task").await?;
        link(&page, "Sign up").click(None).await?;
        expect_page(&page).to_have_title("Your account").await?;
        link(&page, "Upload").click(None).await?;
        expect_page(&page).to_have_title("Upload").await?;
        link(&page, "Log in").click(None).await?;
        expect_page(&page).to_have_title("Log in").await?;
        link(&page, "Home").click(None).await?;
        link(&page, "Read the announcement").click(None).await?;
        expect_page(&page).to_have_title("Announcement").await?;
        expect(page.get_by_text("You have landed", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn signing_in_after_two_mistakes() {
    run(async |page| {
        page.goto("/dashboard", None).await?;
        expect_page(&page).to_have_url("/login").await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("required")
            .await?;
        expect(page.locator("#password-error"))
            .to_contain_text("required")
            .await?;
        page.get_by_label("Email", true)
            .fill("taylor@example.com", None)
            .await?;
        page.get_by_label("Password", true)
            .fill("guess", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect(page.locator("#email-error"))
            .to_contain_text("do not match")
            .await?;
        expect(page.get_by_label("Email", true))
            .to_have_value("taylor@example.com")
            .await?;
        page.get_by_label("Password", true)
            .fill("password", None)
            .await?;
        button(&page, "Sign in").click(None).await?;
        expect_page(&page).to_have_url("/dashboard").await?;
        expect(page.get_by_text("Welcome back, Taylor", false).first())
            .to_be_visible()
            .await?;
        expect(page.get_by_text("do not match", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn signing_out_locks_the_dashboard() {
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
        button(&page, "Sign out").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("You are signed out.")
            .await?;
        page.goto("/dashboard", None).await?;
        expect_page(&page).to_have_url("/login").await?;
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
        expect_page(&page).to_have_url("/dashboard").await?;
        expect(page.get_by_text("Welcome back, Taylor", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}

#[test]
fn the_report_during_a_working_day() {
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
        page.goto("/report", None).await?;
        expect(page.get_by_text("The report is ready", false).first())
            .to_be_visible()
            .await?;
        button(&page, "Load comments").click(None).await?;
        expect(page.get_by_text("Nice work", false).first())
            .to_be_visible()
            .await?;
        expect(page.locator("#comments li"))
            .to_have_count(3)
            .await?;
        page.reload(None).await?;
        expect(page.locator("#comments li"))
            .to_have_count(0)
            .await?;
        expect(page.get_by_text("The report is ready", false).first())
            .to_be_visible()
            .await?;
        link(&page, "Dashboard").click(None).await?;
        expect(page.locator("#open"))
            .to_contain_text("3 open tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn open_tasks_follow_the_list() {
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
        page.goto("/tasks/1/edit", None).await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Buy milk.")
            .await?;
        link(&page, "Dashboard").click(None).await?;
        expect(page.locator("#open"))
            .to_contain_text("2 open tasks")
            .await?;
        page.goto("/tasks/2/edit", None).await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        expect(page.locator("#status"))
            .to_contain_text("Deleted Write report.")
            .await?;
        link(&page, "Dashboard").click(None).await?;
        expect(page.locator("#open"))
            .to_contain_text("1 open tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn adding_three_tasks() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        page.get_by_label("Title", true)
            .fill("Alpha task", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Alpha task.")
            .await?;
        link(&page, "New task").click(None).await?;
        page.get_by_label("Title", true)
            .fill("Beta task", None)
            .await?;
        page.get_by_label("Priority", true)
            .select_option("low", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Beta task.")
            .await?;
        link(&page, "New task").click(None).await?;
        page.get_by_label("Title", true)
            .fill("Gamma task", None)
            .await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Gamma task.")
            .await?;
        expect(page.locator("tr.task")).to_have_count(6).await?;
        expect(page.locator("#total"))
            .to_contain_text("6 tasks")
            .await?;
        Ok(())
    })
}

#[test]
fn renaming_a_task_twice() {
    run(async |page| {
        page.goto("/tasks", None).await?;
        link(&page, "Buy milk").click(None).await?;
        page.get_by_label("Title", true)
            .fill("Buy soy milk", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Buy soy milk.")
            .await?;
        link(&page, "Buy soy milk").click(None).await?;
        page.get_by_label("Title", true).fill("x", None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#title-error"))
            .to_contain_text("at least 3")
            .await?;
        expect(page.get_by_label("Title", true))
            .to_have_value("x")
            .await?;
        page.get_by_label("Title", true)
            .fill("Buy rice milk", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Buy rice milk.")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("Buy rice milk")
            .await?;
        expect(page.get_by_text("Buy soy milk", false))
            .to_have_count(0)
            .await?;
        Ok(())
    })
}

#[test]
fn unfinishing_a_task() {
    run(async |page| {
        page.goto("/tasks/3/edit", None).await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Call Ana.")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        link(&page, "Call Ana").click(None).await?;
        expect(page.get_by_label("Finished", true))
            .to_be_checked()
            .await?;
        page.get_by_label("Finished", true).uncheck(None).await?;
        expect(page.get_by_label("Finished", true))
            .to_be_unchecked()
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Call Ana.")
            .await?;
        expect(page.get_by_text("finished", false))
            .to_have_count(0)
            .await?;
        link(&page, "Call Ana").click(None).await?;
        expect(page.get_by_label("Finished", true))
            .to_be_unchecked()
            .await?;
        expect_page(&page).to_have_title("Edit task").await?;
        Ok(())
    })
}

#[test]
fn filling_ten_fields() {
    run(async |page| {
        page.goto("/fields", None).await?;
        page.get_by_label("Field 1", true).fill("a", None).await?;
        page.get_by_label("Field 2", true).fill("b", None).await?;
        page.get_by_label("Field 3", true).fill("c", None).await?;
        page.get_by_label("Field 4", true).fill("d", None).await?;
        page.get_by_label("Field 5", true).fill("e", None).await?;
        page.get_by_label("Field 6", true).fill("f", None).await?;
        page.get_by_label("Field 7", true).fill("g", None).await?;
        page.get_by_label("Field 8", true).fill("h", None).await?;
        page.get_by_label("Field 9", true).fill("i", None).await?;
        expect(page.get_by_label("Field 1", true))
            .to_have_value("a")
            .await?;
        expect(page.get_by_label("Field 5", true))
            .to_have_value("e")
            .await?;
        expect(page.get_by_label("Field 9", true))
            .to_have_value("i")
            .await?;
        page.get_by_label("Field 1", true).fill("z", None).await?;
        expect(page.get_by_label("Field 1", true))
            .to_have_value("z")
            .await?;
        expect(page.get_by_label("Field 10", true))
            .to_have_value("")
            .await?;
        Ok(())
    })
}

#[test]
fn an_upload_between_two_tasks() {
    run(async |page| {
        page.goto("/tasks/create", None).await?;
        page.get_by_label("Title", true)
            .fill("Collect notes", None)
            .await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Created Collect notes.")
            .await?;
        link(&page, "Upload").click(None).await?;
        page.get_by_label("Caption", true)
            .fill("Notes", None)
            .await?;
        page.get_by_label("Document", true)
            .set_input_files(&fixture("notes.txt"), None)
            .await?;
        button(&page, "Send document").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Notes: notes.txt has 23 bytes.")
            .await?;
        link(&page, "Tasks").click(None).await?;
        expect(page.locator("#total"))
            .to_contain_text("4 tasks")
            .await?;
        link(&page, "Collect notes").click(None).await?;
        page.get_by_label("Finished", true).check(None).await?;
        button(&page, "Save task").click(None).await?;
        expect(page.locator("#status"))
            .to_contain_text("Saved Collect notes.")
            .await?;
        expect(page.locator("#tasks"))
            .to_contain_text("finished")
            .await?;
        Ok(())
    })
}

#[test]
fn a_new_customer_explores() {
    run(async |page| {
        page.goto("/old", None).await?;
        expect_page(&page).to_have_url("/landing").await?;
        link(&page, "Sign up").click(None).await?;
        page.get_by_label("Name", true).fill("Noor", None).await?;
        page.get_by_label("Email", true)
            .fill("noor@example.com", None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.get_by_text("Step 2 of 3", false).first())
            .to_be_visible()
            .await?;
        page.get_by_label("Plan", true)
            .select_option("business", None)
            .await?;
        page.get_by_label("I accept the terms", true)
            .check(None)
            .await?;
        button(&page, "Continue").click(None).await?;
        expect(page.locator("#price"))
            .to_contain_text("50 euros a month")
            .await?;
        button(&page, "Create account").click(None).await?;
        expect(page.get_by_text("Welcome aboard, Noor!", false).first())
            .to_be_visible()
            .await?;
        expect_page(&page).to_have_url("/").await?;
        link(&page, "Tasks").click(None).await?;
        expect(page.locator("tr.task")).to_have_count(3).await?;
        link(&page, "Log in").click(None).await?;
        expect(page.get_by_text("Log in to Taskboard", false).first())
            .to_be_visible()
            .await?;
        Ok(())
    })
}
