//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[laravel::test]
async fn home_shows_the_welcome(app: Application) {
    app.visit("/").assert_see("Welcome to Taskboard").await;
}

#[laravel::test]
async fn home_has_its_title(app: Application) {
    app.visit("/").assert_title("Taskboard").await;
}

#[laravel::test]
async fn home_shows_the_tagline(app: Application) {
    app.visit("/")
        .assert_see("Plan your week with your team.")
        .assert_dont_see("Sign out")
        .await;
}

#[laravel::test]
async fn home_links_to_the_tasks(app: Application) {
    app.visit("/").click("Tasks").assert_path_is("/tasks").await;
}

#[laravel::test]
async fn home_links_to_the_sign_up(app: Application) {
    app.visit("/")
        .click("Sign up")
        .assert_see("Step 1 of 3")
        .await;
}

#[laravel::test]
async fn home_links_to_the_upload(app: Application) {
    app.visit("/").click("Upload").assert_title("Upload").await;
}

#[laravel::test]
async fn home_links_to_the_login(app: Application) {
    app.visit("/")
        .click("Log in")
        .assert_path_is("/login")
        .await;
}

#[laravel::test]
async fn login_shows_its_heading(app: Application) {
    app.visit("/login").assert_see("Log in to Taskboard").await;
}

#[laravel::test]
async fn login_has_its_title(app: Application) {
    app.visit("/login").assert_title("Log in").await;
}

#[laravel::test]
async fn login_starts_with_an_empty_email(app: Application) {
    app.visit("/login").assert_value("email", "").await;
}

#[laravel::test]
async fn login_keeps_what_the_user_types(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .assert_value("email", "taylor@example.com")
        .await;
}

#[laravel::test]
async fn login_requires_an_email(app: Application) {
    app.visit("/login")
        .press("Sign in")
        .assert_see_in("#email-error", "required")
        .await;
}

#[laravel::test]
async fn login_requires_a_password(app: Application) {
    app.visit("/login")
        .press("Sign in")
        .assert_see_in("#password-error", "required")
        .await;
}

#[laravel::test]
async fn guests_cannot_open_the_dashboard(app: Application) {
    app.visit("/dashboard").assert_path_is("/login").await;
}

#[laravel::test]
async fn guests_do_not_see_the_dashboard(app: Application) {
    app.visit("/dashboard")
        .assert_see("Log in to Taskboard")
        .assert_dont_see("Welcome back")
        .await;
}

#[laravel::test]
async fn tasks_show_their_total(app: Application) {
    app.visit("/tasks").assert_see_in("#total", "3 tasks").await;
}

#[laravel::test]
async fn tasks_list_every_row(app: Application) {
    app.visit("/tasks").assert_count("tr.task", 3).await;
}

#[laravel::test]
async fn tasks_show_a_title(app: Application) {
    app.visit("/tasks")
        .assert_see("Buy milk")
        .assert_see("Call Ana")
        .await;
}

#[laravel::test]
async fn tasks_have_their_title(app: Application) {
    app.visit("/tasks").assert_title("Tasks").await;
}

#[laravel::test]
async fn tasks_link_to_the_form(app: Application) {
    app.visit("/tasks")
        .click("New task")
        .assert_path_is("/tasks/create")
        .await;
}

#[laravel::test]
async fn a_task_links_to_its_form(app: Application) {
    app.visit("/tasks")
        .click("Buy milk")
        .assert_see("Edit the task")
        .await;
}

#[laravel::test]
async fn the_task_form_starts_empty(app: Application) {
    app.visit("/tasks/create")
        .assert_value("title", "")
        .assert_value("priority", "normal")
        .await;
}

#[laravel::test]
async fn a_new_task_starts_unfinished(app: Application) {
    app.visit("/tasks/create").assert_not_checked("done").await;
}

#[laravel::test]
async fn a_new_task_needs_a_title(app: Application) {
    app.visit("/tasks/create")
        .press("Save task")
        .assert_see_in("#title-error", "required")
        .await;
}

#[laravel::test]
async fn a_task_form_shows_the_task(app: Application) {
    app.visit("/tasks/1/edit")
        .assert_value("title", "Buy milk")
        .await;
}

#[laravel::test]
async fn a_task_form_shows_the_priority(app: Application) {
    app.visit("/tasks/2/edit")
        .assert_value("priority", "high")
        .await;
}

#[laravel::test]
async fn a_finished_box_can_be_checked(app: Application) {
    app.visit("/tasks/create")
        .check("done")
        .assert_checked("done")
        .await;
}

#[laravel::test]
async fn a_priority_can_be_selected(app: Application) {
    app.visit("/tasks/create")
        .select("priority", "high")
        .assert_value("priority", "high")
        .await;
}

#[laravel::test]
async fn the_report_arrives_late(app: Application) {
    app.visit("/report").assert_see("The report is ready").await;
}

#[laravel::test]
async fn the_report_replaces_the_placeholder(app: Application) {
    app.visit("/report")
        .assert_see_in("#report", "The report is ready")
        .assert_dont_see("Loading")
        .await;
}

#[laravel::test]
async fn the_report_starts_without_comments(app: Application) {
    app.visit("/report").assert_count("#comments li", 0).await;
}

#[laravel::test]
async fn the_comments_arrive_after_a_click(app: Application) {
    app.visit("/report")
        .press("Load comments")
        .assert_count("#comments li", 3)
        .await;
}

#[laravel::test]
async fn the_upload_shows_its_form(app: Application) {
    app.visit("/upload").assert_see("Send a document").await;
}

#[laravel::test]
async fn the_upload_needs_a_document(app: Application) {
    app.visit("/upload")
        .press("Send document")
        .assert_see_in("#document-error", "required")
        .await;
}

#[laravel::test]
async fn an_old_address_redirects(app: Application) {
    app.visit("/old").assert_path_is("/landing").await;
}

#[laravel::test]
async fn an_old_address_shows_the_announcement(app: Application) {
    app.visit("/old")
        .assert_see("You have landed")
        .assert_title("Announcement")
        .await;
}

#[laravel::test]
async fn the_announcement_follows_three_redirects(app: Application) {
    app.visit("/")
        .click("Read the announcement")
        .assert_see_in("#hops", "Three redirects led here.")
        .await;
}

#[laravel::test]
async fn the_sign_up_starts_at_step_one(app: Application) {
    app.visit("/signup/account")
        .assert_see("Step 1 of 3")
        .assert_title("Your account")
        .await;
}

#[laravel::test]
async fn the_plan_needs_an_account_first(app: Application) {
    app.visit("/signup/plan")
        .assert_path_is("/signup/account")
        .await;
}

#[laravel::test]
async fn the_review_needs_an_account_first(app: Application) {
    app.visit("/signup/review")
        .assert_path_is("/signup/account")
        .await;
}
