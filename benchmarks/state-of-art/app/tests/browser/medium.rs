//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[laravel::test]
async fn taylor_signs_in(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .assert_see("Welcome back, Taylor")
        .await;
}

#[laravel::test]
async fn taylor_sees_the_open_tasks_after_signing_in(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see_in("#open", "3 open tasks")
        .assert_title("Dashboard")
        .await;
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "wrong")
        .press("Sign in")
        .assert_see_in("#email-error", "do not match")
        .assert_path_is("/login")
        .await;
}

#[laravel::test]
async fn a_failed_login_keeps_the_email(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "wrong")
        .press("Sign in")
        .assert_see_in("#email-error", "do not match")
        .assert_value("email", "taylor@example.com")
        .assert_value("password", "")
        .await;
}

#[laravel::test]
async fn an_unknown_user_is_rejected(app: Application) {
    app.visit("/login")
        .fill("email", "nobody@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see_in("#email-error", "do not match")
        .assert_dont_see("Welcome back")
        .await;
}

#[laravel::test]
async fn a_malformed_email_is_rejected(app: Application) {
    app.visit("/login")
        .fill("email", "taylor")
        .fill("password", "password")
        .press("Sign in")
        .assert_see_in("#email-error", "valid email")
        .assert_value("email", "taylor")
        .await;
}

#[laravel::test]
async fn signing_in_returns_to_the_page_asked_for(app: Application) {
    app.visit("/dashboard")
        .assert_path_is("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn taylor_signs_out(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .press("Sign out")
        .assert_see_in("#status", "You are signed out.")
        .assert_dont_see("Dashboard")
        .await;
}

#[laravel::test]
async fn a_session_survives_a_reload(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Welcome back, Taylor")
        .refresh()
        .assert_see("Welcome back, Taylor")
        .await;
}

#[laravel::test]
async fn the_navigation_changes_after_signing_in(app: Application) {
    app.visit("/login")
        .assert_see("Log in to Taskboard")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Dashboard")
        .assert_see("Sign out")
        .assert_dont_see("Log in")
        .await;
}

#[laravel::test]
async fn a_task_is_created(app: Application) {
    app.visit("/tasks/create")
        .fill("title", "Water plants")
        .press("Save task")
        .assert_path_is("/tasks")
        .assert_see_in("#status", "Created Water plants.")
        .assert_see_in("#total", "4 tasks")
        .await;
}

#[laravel::test]
async fn an_urgent_task_is_created(app: Application) {
    app.visit("/tasks")
        .click("New task")
        .fill("title", "Fix the roof")
        .select("priority", "high")
        .press("Save task")
        .assert_see_in("#status", "Created Fix the roof.")
        .assert_count("tr.task", 4)
        .await;
}

#[laravel::test]
async fn a_finished_task_is_created(app: Application) {
    app.visit("/tasks/create")
        .fill("title", "Old chore")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Created Old chore.")
        .assert_see_in("#tasks", "finished")
        .await;
}

#[laravel::test]
async fn a_short_title_is_rejected(app: Application) {
    app.visit("/tasks/create")
        .fill("title", "ab")
        .press("Save task")
        .assert_see_in("#title-error", "at least 3")
        .assert_value("title", "ab")
        .await;
}

#[laravel::test]
async fn a_rejected_task_keeps_its_choices(app: Application) {
    app.visit("/tasks/create")
        .select("priority", "low")
        .check("done")
        .press("Save task")
        .assert_see_in("#title-error", "required")
        .assert_value("priority", "low")
        .assert_checked("done")
        .await;
}

#[laravel::test]
async fn a_rejected_task_can_be_fixed(app: Application) {
    app.visit("/tasks/create")
        .press("Save task")
        .assert_see_in("#title-error", "required")
        .fill("title", "Paint the door")
        .press("Save task")
        .assert_see_in("#status", "Created Paint the door.")
        .assert_count("tr.task", 4)
        .await;
}

#[laravel::test]
async fn a_task_is_renamed(app: Application) {
    app.visit("/tasks")
        .click("Buy milk")
        .fill("title", "Buy oat milk")
        .press("Save task")
        .assert_see_in("#status", "Saved Buy oat milk.")
        .assert_see_in("#tasks", "Buy oat milk")
        .assert_count("tr.task", 3)
        .await;
}

#[laravel::test]
async fn a_task_changes_priority(app: Application) {
    app.visit("/tasks/3/edit")
        .assert_value("priority", "low")
        .select("priority", "high")
        .press("Save task")
        .assert_see_in("#status", "Saved Call Ana.")
        .assert_dont_see("low")
        .await;
}

#[laravel::test]
async fn a_task_is_finished(app: Application) {
    app.visit("/tasks/1/edit")
        .assert_not_checked("done")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Buy milk.")
        .assert_see_in("#tasks", "finished")
        .await;
}

#[laravel::test]
async fn an_edit_keeps_its_value(app: Application) {
    app.visit("/tasks/2/edit")
        .fill("title", "Write the report")
        .press("Save task")
        .assert_path_is("/tasks")
        .click("Write the report")
        .assert_value("title", "Write the report")
        .assert_value("priority", "high")
        .await;
}

#[laravel::test]
async fn an_empty_edit_is_rejected(app: Application) {
    app.visit("/tasks/1/edit")
        .fill("title", "")
        .press("Save task")
        .assert_see_in("#title-error", "required")
        .assert_title("Edit task")
        .await;
}

#[laravel::test]
async fn a_task_is_deleted(app: Application) {
    app.visit("/tasks/1/edit")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .accept_dialog()
        .assert_path_is("/tasks")
        .assert_see_in("#status", "Deleted Buy milk.")
        .assert_see_in("#total", "2 tasks")
        .await;
}

#[laravel::test]
async fn a_dismissed_dialog_keeps_the_task(app: Application) {
    app.visit("/tasks/1/edit")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .dismiss_dialog()
        .assert_path_is("/tasks/1/edit")
        .navigate("/tasks")
        .assert_see_in("#total", "3 tasks")
        .await;
}

#[laravel::test]
async fn a_deleted_task_leaves_the_others(app: Application) {
    app.visit("/tasks")
        .click("Call Ana")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .accept_dialog()
        .assert_see_in("#status", "Deleted Call Ana.")
        .assert_see_in("#tasks", "Buy milk")
        .assert_see_in("#tasks", "Write report")
        .assert_count("tr.task", 2)
        .await;
}

#[laravel::test]
async fn the_report_and_its_comments_arrive(app: Application) {
    app.visit("/report")
        .assert_title("Report")
        .press("Load comments")
        .assert_see("Ship it")
        .assert_count("#comments li", 3)
        .assert_see_in("#report", "The report is ready")
        .await;
}

#[laravel::test]
async fn comments_load_twice(app: Application) {
    app.visit("/report")
        .press("Load comments")
        .assert_count("#comments li", 3)
        .press("Load comments")
        .assert_count("#comments li", 6)
        .await;
}

#[laravel::test]
async fn a_reload_clears_the_comments(app: Application) {
    app.visit("/report")
        .press("Load comments")
        .assert_see("Needs charts")
        .refresh()
        .assert_count("#comments li", 0)
        .assert_see("The report is ready")
        .await;
}

#[laravel::test]
async fn a_document_is_uploaded(app: Application) {
    app.visit("/upload")
        .fill("caption", "Shopping")
        .attach("document", "tests/fixtures/notes.txt")
        .press("Send document")
        .assert_see_in("#status", "Shopping: notes.txt has 23 bytes.")
        .await;
}

#[laravel::test]
async fn a_spreadsheet_is_uploaded(app: Application) {
    app.visit("/upload")
        .attach("document", "tests/fixtures/scores.csv")
        .fill("caption", "Scores")
        .press("Send document")
        .assert_see_in("#status", "Scores: scores.csv has 17 bytes.")
        .await;
}

#[laravel::test]
async fn an_image_is_rejected(app: Application) {
    app.visit("/upload")
        .fill("caption", "Holiday")
        .attach("document", "tests/fixtures/photo.gif")
        .press("Send document")
        .assert_see_in("#document-error", "must")
        .assert_value("caption", "Holiday")
        .await;
}

#[laravel::test]
async fn an_upload_needs_a_caption(app: Application) {
    app.visit("/upload")
        .attach("document", "tests/fixtures/notes.txt")
        .press("Send document")
        .assert_see_in("#caption-error", "required")
        .assert_dont_see("bytes")
        .await;
}

#[laravel::test]
async fn the_first_sign_up_step_leads_to_the_second(app: Application) {
    app.visit("/signup/account")
        .fill("name", "Ana")
        .fill("email", "ana@example.com")
        .press("Continue")
        .assert_path_is("/signup/plan")
        .assert_see("Step 2 of 3")
        .await;
}

#[laravel::test]
async fn the_first_sign_up_step_checks_its_fields(app: Application) {
    app.visit("/signup/account")
        .press("Continue")
        .assert_see_in("#name-error", "required")
        .assert_see_in("#email-error", "required")
        .assert_path_is("/signup/account")
        .await;
}

#[laravel::test]
async fn the_first_sign_up_step_keeps_the_name(app: Application) {
    app.visit("/signup/account")
        .fill("name", "Ana")
        .fill("email", "not an email")
        .press("Continue")
        .assert_see_in("#email-error", "valid email")
        .assert_value("name", "Ana")
        .await;
}

#[laravel::test]
async fn the_second_sign_up_step_checks_its_fields(app: Application) {
    app.visit("/signup/account")
        .fill("name", "Ana")
        .fill("email", "ana@example.com")
        .press("Continue")
        .assert_see("Step 2 of 3")
        .press("Continue")
        .assert_see_in("#plan-error", "required")
        .assert_see_in("#terms-error", "required")
        .await;
}

#[laravel::test]
async fn the_sign_up_reaches_the_review(app: Application) {
    app.visit("/signup/account")
        .fill("name", "Ana")
        .fill("email", "ana@example.com")
        .press("Continue")
        .assert_see("Step 2 of 3")
        .select("plan", "team")
        .check("terms")
        .press("Continue")
        .assert_see_in("#price", "20 euros a month")
        .await;
}

#[laravel::test]
async fn a_guest_walks_through_the_site(app: Application) {
    app.visit("/")
        .click("Tasks")
        .assert_path_is("/tasks")
        .click("Upload")
        .assert_path_is("/upload")
        .click("Log in")
        .assert_path_is("/login")
        .click("Home")
        .assert_see("Welcome to Taskboard")
        .await;
}

#[laravel::test]
async fn the_announcement_leads_back_home(app: Application) {
    app.visit("/old")
        .assert_path_is("/landing")
        .click("Home")
        .assert_path_is("/")
        .click("Read the announcement")
        .assert_path_is("/landing")
        .assert_see("You have landed")
        .await;
}

#[laravel::test]
async fn a_second_visit_to_a_task_shows_the_change(app: Application) {
    app.visit("/tasks/1/edit")
        .fill("title", "Buy bread")
        .press("Save task")
        .assert_path_is("/tasks")
        .navigate("/tasks/1/edit")
        .assert_value("title", "Buy bread")
        .await;
}

#[laravel::test]
async fn fields_keep_their_values_apart(app: Application) {
    app.visit("/fields")
        .fill("field1", "one")
        .fill("field2", "two")
        .fill("field3", "three")
        .assert_value("field1", "one")
        .assert_value("field2", "two")
        .assert_value("field3", "three")
        .assert_value("field4", "")
        .await;
}
