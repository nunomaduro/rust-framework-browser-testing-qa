//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn taylor_signs_in() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_url(tab, &app.url("/dashboard"))?;
        assert_see(tab, "Welcome back, Taylor")?;
        Ok(())
    })
}

#[test]
fn taylor_sees_the_open_tasks_after_signing_in() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#open", "3 open tasks")?;
        assert_title(tab, "Dashboard")?;
        Ok(())
    })
}

#[test]
fn a_wrong_password_is_rejected() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "wrong")?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#email-error", "do not match")?;
        assert_url(tab, &app.url("/login"))?;
        Ok(())
    })
}

#[test]
fn a_failed_login_keeps_the_email() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "wrong")?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#email-error", "do not match")?;
        assert_value(tab, "[name=email]", "taylor@example.com")?;
        assert_value(tab, "[name=password]", "")?;
        Ok(())
    })
}

#[test]
fn an_unknown_user_is_rejected() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "nobody@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#email-error", "do not match")?;
        assert_dont_see(tab, "Welcome back")?;
        Ok(())
    })
}

#[test]
fn a_malformed_email_is_rejected() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#email-error", "valid email")?;
        assert_value(tab, "[name=email]", "taylor")?;
        Ok(())
    })
}

#[test]
fn signing_in_returns_to_the_page_asked_for() {
    run(|app, tab| {
        visit(tab, &app.url("/dashboard"))?;
        assert_url(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_url(tab, &app.url("/dashboard"))?;
        Ok(())
    })
}

#[test]
fn taylor_signs_out() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_url(tab, &app.url("/dashboard"))?;
        press(tab, "Sign out")?;
        assert_see_in(tab, "#status", "You are signed out.")?;
        assert_dont_see(tab, "Dashboard")?;
        Ok(())
    })
}

#[test]
fn a_session_survives_a_reload() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_see(tab, "Welcome back, Taylor")?;
        reload(tab)?;
        assert_see(tab, "Welcome back, Taylor")?;
        Ok(())
    })
}

#[test]
fn the_navigation_changes_after_signing_in() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        assert_see(tab, "Log in to Taskboard")?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_see(tab, "Dashboard")?;
        assert_see(tab, "Sign out")?;
        assert_dont_see(tab, "Log in")?;
        Ok(())
    })
}

#[test]
fn a_task_is_created() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        fill(tab, "[name=title]", "Water plants")?;
        press(tab, "Save task")?;
        assert_url(tab, &app.url("/tasks"))?;
        assert_see_in(tab, "#status", "Created Water plants.")?;
        assert_see_in(tab, "#total", "4 tasks")?;
        Ok(())
    })
}

#[test]
fn an_urgent_task_is_created() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        click_link(tab, "New task")?;
        fill(tab, "[name=title]", "Fix the roof")?;
        select(tab, "[name=priority]", "high")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Fix the roof.")?;
        assert_count(tab, "tr.task", 4)?;
        Ok(())
    })
}

#[test]
fn a_finished_task_is_created() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        fill(tab, "[name=title]", "Old chore")?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Old chore.")?;
        assert_see_in(tab, "#tasks", "finished")?;
        Ok(())
    })
}

#[test]
fn a_short_title_is_rejected() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        fill(tab, "[name=title]", "ab")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#title-error", "at least 3")?;
        assert_value(tab, "[name=title]", "ab")?;
        Ok(())
    })
}

#[test]
fn a_rejected_task_keeps_its_choices() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        select(tab, "[name=priority]", "low")?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#title-error", "required")?;
        assert_value(tab, "[name=priority]", "low")?;
        assert_checked(tab, "[name=done]", true)?;
        Ok(())
    })
}

#[test]
fn a_rejected_task_can_be_fixed() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#title-error", "required")?;
        fill(tab, "[name=title]", "Paint the door")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Paint the door.")?;
        assert_count(tab, "tr.task", 4)?;
        Ok(())
    })
}

#[test]
fn a_task_is_renamed() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        click_link(tab, "Buy milk")?;
        fill(tab, "[name=title]", "Buy oat milk")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Buy oat milk.")?;
        assert_see_in(tab, "#tasks", "Buy oat milk")?;
        assert_count(tab, "tr.task", 3)?;
        Ok(())
    })
}

#[test]
fn a_task_changes_priority() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/3/edit"))?;
        assert_value(tab, "[name=priority]", "low")?;
        select(tab, "[name=priority]", "high")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Call Ana.")?;
        assert_dont_see(tab, "low")?;
        Ok(())
    })
}

#[test]
fn a_task_is_finished() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/1/edit"))?;
        assert_checked(tab, "[name=done]", false)?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Buy milk.")?;
        assert_see_in(tab, "#tasks", "finished")?;
        Ok(())
    })
}

#[test]
fn an_edit_keeps_its_value() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/2/edit"))?;
        fill(tab, "[name=title]", "Write the report")?;
        press(tab, "Save task")?;
        assert_url(tab, &app.url("/tasks"))?;
        click_link(tab, "Write the report")?;
        assert_value(tab, "[name=title]", "Write the report")?;
        assert_value(tab, "[name=priority]", "high")?;
        Ok(())
    })
}

#[test]
fn an_empty_edit_is_rejected() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/1/edit"))?;
        fill(tab, "[name=title]", "")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#title-error", "required")?;
        assert_title(tab, "Edit task")?;
        Ok(())
    })
}

#[test]
fn a_task_is_deleted() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/1/edit"))?;
        confirm(tab, "Delete task", "Delete this task?", true)?;
        assert_url(tab, &app.url("/tasks"))?;
        assert_see_in(tab, "#status", "Deleted Buy milk.")?;
        assert_see_in(tab, "#total", "2 tasks")?;
        Ok(())
    })
}

#[test]
fn a_dismissed_dialog_keeps_the_task() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/1/edit"))?;
        confirm(tab, "Delete task", "Delete this task?", false)?;
        assert_url(tab, &app.url("/tasks/1/edit"))?;
        visit(tab, &app.url("/tasks"))?;
        assert_see_in(tab, "#total", "3 tasks")?;
        Ok(())
    })
}

#[test]
fn a_deleted_task_leaves_the_others() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        click_link(tab, "Call Ana")?;
        confirm(tab, "Delete task", "Delete this task?", true)?;
        assert_see_in(tab, "#status", "Deleted Call Ana.")?;
        assert_see_in(tab, "#tasks", "Buy milk")?;
        assert_see_in(tab, "#tasks", "Write report")?;
        assert_count(tab, "tr.task", 2)?;
        Ok(())
    })
}

#[test]
fn the_report_and_its_comments_arrive() {
    run(|app, tab| {
        visit(tab, &app.url("/report"))?;
        assert_title(tab, "Report")?;
        press(tab, "Load comments")?;
        assert_see(tab, "Ship it")?;
        assert_count(tab, "#comments li", 3)?;
        assert_see_in(tab, "#report", "The report is ready")?;
        Ok(())
    })
}

#[test]
fn comments_load_twice() {
    run(|app, tab| {
        visit(tab, &app.url("/report"))?;
        press(tab, "Load comments")?;
        assert_count(tab, "#comments li", 3)?;
        press(tab, "Load comments")?;
        assert_count(tab, "#comments li", 6)?;
        Ok(())
    })
}

#[test]
fn a_reload_clears_the_comments() {
    run(|app, tab| {
        visit(tab, &app.url("/report"))?;
        press(tab, "Load comments")?;
        assert_see(tab, "Needs charts")?;
        reload(tab)?;
        assert_count(tab, "#comments li", 0)?;
        assert_see(tab, "The report is ready")?;
        Ok(())
    })
}

#[test]
fn a_document_is_uploaded() {
    run(|app, tab| {
        visit(tab, &app.url("/upload"))?;
        fill(tab, "[name=caption]", "Shopping")?;
        attach(tab, "[name=document]", &fixture("notes.txt"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#status", "Shopping: notes.txt has 23 bytes.")?;
        Ok(())
    })
}

#[test]
fn a_spreadsheet_is_uploaded() {
    run(|app, tab| {
        visit(tab, &app.url("/upload"))?;
        attach(tab, "[name=document]", &fixture("scores.csv"))?;
        fill(tab, "[name=caption]", "Scores")?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#status", "Scores: scores.csv has 17 bytes.")?;
        Ok(())
    })
}

#[test]
fn an_image_is_rejected() {
    run(|app, tab| {
        visit(tab, &app.url("/upload"))?;
        fill(tab, "[name=caption]", "Holiday")?;
        attach(tab, "[name=document]", &fixture("photo.gif"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#document-error", "must")?;
        assert_value(tab, "[name=caption]", "Holiday")?;
        Ok(())
    })
}

#[test]
fn an_upload_needs_a_caption() {
    run(|app, tab| {
        visit(tab, &app.url("/upload"))?;
        attach(tab, "[name=document]", &fixture("notes.txt"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#caption-error", "required")?;
        assert_dont_see(tab, "bytes")?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_leads_to_the_second() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        fill(tab, "[name=name]", "Ana")?;
        fill(tab, "[name=email]", "ana@example.com")?;
        press(tab, "Continue")?;
        assert_url(tab, &app.url("/signup/plan"))?;
        assert_see(tab, "Step 2 of 3")?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_checks_its_fields() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#name-error", "required")?;
        assert_see_in(tab, "#email-error", "required")?;
        assert_url(tab, &app.url("/signup/account"))?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_keeps_the_name() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        fill(tab, "[name=name]", "Ana")?;
        fill(tab, "[name=email]", "not an email")?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#email-error", "valid email")?;
        assert_value(tab, "[name=name]", "Ana")?;
        Ok(())
    })
}

#[test]
fn the_second_sign_up_step_checks_its_fields() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        fill(tab, "[name=name]", "Ana")?;
        fill(tab, "[name=email]", "ana@example.com")?;
        press(tab, "Continue")?;
        assert_see(tab, "Step 2 of 3")?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#plan-error", "required")?;
        assert_see_in(tab, "#terms-error", "required")?;
        Ok(())
    })
}

#[test]
fn the_sign_up_reaches_the_review() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        fill(tab, "[name=name]", "Ana")?;
        fill(tab, "[name=email]", "ana@example.com")?;
        press(tab, "Continue")?;
        assert_see(tab, "Step 2 of 3")?;
        select(tab, "[name=plan]", "team")?;
        set_checked(tab, "[name=terms]", true)?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#price", "20 euros a month")?;
        Ok(())
    })
}

#[test]
fn a_guest_walks_through_the_site() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        click_link(tab, "Tasks")?;
        assert_url(tab, &app.url("/tasks"))?;
        click_link(tab, "Upload")?;
        assert_url(tab, &app.url("/upload"))?;
        click_link(tab, "Log in")?;
        assert_url(tab, &app.url("/login"))?;
        click_link(tab, "Home")?;
        assert_see(tab, "Welcome to Taskboard")?;
        Ok(())
    })
}

#[test]
fn the_announcement_leads_back_home() {
    run(|app, tab| {
        visit(tab, &app.url("/old"))?;
        assert_url(tab, &app.url("/landing"))?;
        click_link(tab, "Home")?;
        assert_url(tab, &app.url("/"))?;
        click_link(tab, "Read the announcement")?;
        assert_url(tab, &app.url("/landing"))?;
        assert_see(tab, "You have landed")?;
        Ok(())
    })
}

#[test]
fn a_second_visit_to_a_task_shows_the_change() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/1/edit"))?;
        fill(tab, "[name=title]", "Buy bread")?;
        press(tab, "Save task")?;
        assert_url(tab, &app.url("/tasks"))?;
        visit(tab, &app.url("/tasks/1/edit"))?;
        assert_value(tab, "[name=title]", "Buy bread")?;
        Ok(())
    })
}

#[test]
fn fields_keep_their_values_apart() {
    run(|app, tab| {
        visit(tab, &app.url("/fields"))?;
        fill(tab, "[name=field1]", "one")?;
        fill(tab, "[name=field2]", "two")?;
        fill(tab, "[name=field3]", "three")?;
        assert_value(tab, "[name=field1]", "one")?;
        assert_value(tab, "[name=field2]", "two")?;
        assert_value(tab, "[name=field3]", "three")?;
        assert_value(tab, "[name=field4]", "")?;
        Ok(())
    })
}
