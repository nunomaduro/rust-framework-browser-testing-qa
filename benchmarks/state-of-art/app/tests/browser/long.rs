//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[laravel::test]
async fn a_working_day(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .assert_see_in("#open", "3 open tasks")
        .click("Tasks")
        .assert_path_is("/tasks")
        .click("New task")
        .fill("title", "Book flights")
        .select("priority", "high")
        .press("Save task")
        .assert_see_in("#status", "Created Book flights.")
        .assert_count("tr.task", 4)
        .click("Dashboard")
        .assert_see_in("#open", "4 open tasks")
        .press("Sign out")
        .assert_see_in("#status", "You are signed out.")
        .await;
}

#[laravel::test]
async fn finishing_every_task(app: Application) {
    app.visit("/tasks")
        .click("Buy milk")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Buy milk.")
        .click("Call Ana")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Call Ana.")
        .click("Write report")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Write report.")
        .assert_see_in("#tasks", "finished")
        .assert_count("tr.task", 3)
        .await;
}

#[laravel::test]
async fn deleting_every_task(app: Application) {
    app.visit("/tasks")
        .click("Buy milk")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .accept_dialog()
        .assert_see_in("#status", "Deleted Buy milk.")
        .assert_see_in("#total", "2 tasks")
        .click("Call Ana")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .accept_dialog()
        .assert_see_in("#status", "Deleted Call Ana.")
        .assert_see_in("#total", "1 tasks")
        .click("Write report")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .dismiss_dialog()
        .assert_see("Edit the task")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .accept_dialog()
        .assert_see_in("#total", "0 tasks")
        .assert_count("tr.task", 0)
        .await;
}

#[laravel::test]
async fn a_task_from_start_to_end(app: Application) {
    app.visit("/tasks/create")
        .press("Save task")
        .assert_see_in("#title-error", "required")
        .fill("title", "Plan the party")
        .press("Save task")
        .assert_see_in("#status", "Created Plan the party.")
        .click("Plan the party")
        .assert_value("title", "Plan the party")
        .select("priority", "low")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Plan the party.")
        .click("Plan the party")
        .assert_checked("done")
        .assert_value("priority", "low")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .accept_dialog()
        .assert_see_in("#status", "Deleted Plan the party.")
        .assert_count("tr.task", 3)
        .await;
}

#[laravel::test]
async fn signing_up_for_a_team(app: Application) {
    app.visit("/")
        .click("Sign up")
        .assert_see("Step 1 of 3")
        .fill("name", "Ana")
        .fill("email", "ana@example.com")
        .press("Continue")
        .assert_see("Step 2 of 3")
        .select("plan", "team")
        .radio("billing", "yearly")
        .check("terms")
        .press("Continue")
        .assert_see("Step 3 of 3")
        .assert_see_in("#who", "Ana (ana@example.com)")
        .assert_see_in("#what", "team, yearly")
        .assert_see_in("#price", "200 euros a year")
        .press("Create account")
        .assert_see_in("#status", "Welcome aboard, Ana!")
        .await;
}

#[laravel::test]
async fn signing_up_with_every_mistake(app: Application) {
    app.visit("/signup/account")
        .press("Continue")
        .assert_see_in("#name-error", "required")
        .fill("name", "Joe")
        .fill("email", "joe")
        .press("Continue")
        .assert_see_in("#email-error", "valid email")
        .fill("email", "joe@example.com")
        .press("Continue")
        .assert_see("Step 2 of 3")
        .press("Continue")
        .assert_see_in("#plan-error", "required")
        .select("plan", "starter")
        .press("Continue")
        .assert_count("#plan-error", 0)
        .assert_see_in("#terms-error", "required")
        .assert_value("plan", "starter")
        .check("terms")
        .press("Continue")
        .assert_see_in("#price", "5 euros a month")
        .await;
}

#[laravel::test]
async fn changing_the_plan_from_the_review(app: Application) {
    app.visit("/signup/account")
        .fill("name", "Mia")
        .fill("email", "mia@example.com")
        .press("Continue")
        .assert_see("Step 2 of 3")
        .select("plan", "starter")
        .check("terms")
        .press("Continue")
        .assert_see_in("#price", "5 euros a month")
        .click("Change plan")
        .assert_value("plan", "starter")
        .assert_checked("terms")
        .select("plan", "business")
        .radio("billing", "yearly")
        .press("Continue")
        .assert_see_in("#price", "500 euros a year")
        .await;
}

#[laravel::test]
async fn changing_the_account_from_the_review(app: Application) {
    app.visit("/signup/account")
        .fill("name", "Mia")
        .fill("email", "mia@example.com")
        .press("Continue")
        .assert_see("Step 2 of 3")
        .select("plan", "team")
        .check("terms")
        .press("Continue")
        .assert_see_in("#who", "Mia (mia@example.com)")
        .click("Change account")
        .assert_value("name", "Mia")
        .fill("name", "Mia Silva")
        .press("Continue")
        .assert_value("plan", "team")
        .press("Continue")
        .assert_see_in("#who", "Mia Silva (mia@example.com)")
        .press("Create account")
        .assert_see("Welcome aboard, Mia Silva!")
        .await;
}

#[laravel::test]
async fn three_uploads_in_a_row(app: Application) {
    app.visit("/upload")
        .press("Send document")
        .assert_see_in("#document-error", "required")
        .assert_see_in("#caption-error", "required")
        .fill("caption", "First")
        .attach("document", "tests/fixtures/photo.gif")
        .press("Send document")
        .assert_see_in("#document-error", "must")
        .assert_value("caption", "First")
        .attach("document", "tests/fixtures/notes.txt")
        .press("Send document")
        .assert_see_in("#status", "First: notes.txt has 23 bytes.")
        .fill("caption", "Second")
        .attach("document", "tests/fixtures/scores.csv")
        .press("Send document")
        .assert_see_in("#status", "Second: scores.csv has 17 bytes.")
        .await;
}

#[laravel::test]
async fn a_tour_of_every_page(app: Application) {
    app.visit("/")
        .assert_title("Taskboard")
        .click("Tasks")
        .assert_title("Tasks")
        .click("New task")
        .assert_title("New task")
        .click("Sign up")
        .assert_title("Your account")
        .click("Upload")
        .assert_title("Upload")
        .click("Log in")
        .assert_title("Log in")
        .click("Home")
        .click("Read the announcement")
        .assert_title("Announcement")
        .assert_see("You have landed")
        .await;
}

#[laravel::test]
async fn signing_in_after_two_mistakes(app: Application) {
    app.visit("/dashboard")
        .assert_path_is("/login")
        .press("Sign in")
        .assert_see_in("#email-error", "required")
        .assert_see_in("#password-error", "required")
        .fill("email", "taylor@example.com")
        .fill("password", "guess")
        .press("Sign in")
        .assert_see_in("#email-error", "do not match")
        .assert_value("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .assert_see("Welcome back, Taylor")
        .assert_dont_see("do not match")
        .await;
}

#[laravel::test]
async fn signing_out_locks_the_dashboard(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Welcome back, Taylor")
        .press("Sign out")
        .assert_see_in("#status", "You are signed out.")
        .navigate("/dashboard")
        .assert_path_is("/login")
        .assert_see("Log in to Taskboard")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .assert_see("Welcome back, Taylor")
        .await;
}

#[laravel::test]
async fn the_report_during_a_working_day(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Welcome back, Taylor")
        .navigate("/report")
        .assert_see("The report is ready")
        .press("Load comments")
        .assert_see("Nice work")
        .assert_count("#comments li", 3)
        .refresh()
        .assert_count("#comments li", 0)
        .assert_see("The report is ready")
        .click("Dashboard")
        .assert_see_in("#open", "3 open tasks")
        .await;
}

#[laravel::test]
async fn open_tasks_follow_the_list(app: Application) {
    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see_in("#open", "3 open tasks")
        .navigate("/tasks/1/edit")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Buy milk.")
        .click("Dashboard")
        .assert_see_in("#open", "2 open tasks")
        .navigate("/tasks/2/edit")
        .press("Delete task")
        .assert_dialog_opened("Delete this task?")
        .accept_dialog()
        .assert_see_in("#status", "Deleted Write report.")
        .click("Dashboard")
        .assert_see_in("#open", "1 open tasks")
        .await;
}

#[laravel::test]
async fn adding_three_tasks(app: Application) {
    app.visit("/tasks/create")
        .fill("title", "Alpha task")
        .press("Save task")
        .assert_see_in("#status", "Created Alpha task.")
        .click("New task")
        .fill("title", "Beta task")
        .select("priority", "low")
        .press("Save task")
        .assert_see_in("#status", "Created Beta task.")
        .click("New task")
        .fill("title", "Gamma task")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Created Gamma task.")
        .assert_count("tr.task", 6)
        .assert_see_in("#total", "6 tasks")
        .await;
}

#[laravel::test]
async fn renaming_a_task_twice(app: Application) {
    app.visit("/tasks")
        .click("Buy milk")
        .fill("title", "Buy soy milk")
        .press("Save task")
        .assert_see_in("#status", "Saved Buy soy milk.")
        .click("Buy soy milk")
        .fill("title", "x")
        .press("Save task")
        .assert_see_in("#title-error", "at least 3")
        .assert_value("title", "x")
        .fill("title", "Buy rice milk")
        .press("Save task")
        .assert_see_in("#status", "Saved Buy rice milk.")
        .assert_see_in("#tasks", "Buy rice milk")
        .assert_dont_see("Buy soy milk")
        .await;
}

#[laravel::test]
async fn unfinishing_a_task(app: Application) {
    app.visit("/tasks/3/edit")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Call Ana.")
        .assert_see_in("#tasks", "finished")
        .click("Call Ana")
        .assert_checked("done")
        .uncheck("done")
        .assert_not_checked("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Call Ana.")
        .assert_dont_see("finished")
        .click("Call Ana")
        .assert_not_checked("done")
        .assert_title("Edit task")
        .await;
}

#[laravel::test]
async fn filling_ten_fields(app: Application) {
    app.visit("/fields")
        .fill("field1", "a")
        .fill("field2", "b")
        .fill("field3", "c")
        .fill("field4", "d")
        .fill("field5", "e")
        .fill("field6", "f")
        .fill("field7", "g")
        .fill("field8", "h")
        .fill("field9", "i")
        .assert_value("field1", "a")
        .assert_value("field5", "e")
        .assert_value("field9", "i")
        .fill("field1", "z")
        .assert_value("field1", "z")
        .assert_value("field10", "")
        .await;
}

#[laravel::test]
async fn an_upload_between_two_tasks(app: Application) {
    app.visit("/tasks/create")
        .fill("title", "Collect notes")
        .press("Save task")
        .assert_see_in("#status", "Created Collect notes.")
        .click("Upload")
        .fill("caption", "Notes")
        .attach("document", "tests/fixtures/notes.txt")
        .press("Send document")
        .assert_see_in("#status", "Notes: notes.txt has 23 bytes.")
        .click("Tasks")
        .assert_see_in("#total", "4 tasks")
        .click("Collect notes")
        .check("done")
        .press("Save task")
        .assert_see_in("#status", "Saved Collect notes.")
        .assert_see_in("#tasks", "finished")
        .await;
}

#[laravel::test]
async fn a_new_customer_explores(app: Application) {
    app.visit("/old")
        .assert_path_is("/landing")
        .click("Sign up")
        .fill("name", "Noor")
        .fill("email", "noor@example.com")
        .press("Continue")
        .assert_see("Step 2 of 3")
        .select("plan", "business")
        .check("terms")
        .press("Continue")
        .assert_see_in("#price", "50 euros a month")
        .press("Create account")
        .assert_see("Welcome aboard, Noor!")
        .assert_path_is("/")
        .click("Tasks")
        .assert_count("tr.task", 3)
        .click("Log in")
        .assert_see("Log in to Taskboard")
        .await;
}
