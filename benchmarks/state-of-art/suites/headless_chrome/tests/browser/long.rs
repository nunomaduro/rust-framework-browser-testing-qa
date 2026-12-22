//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn a_working_day() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_url(tab, &app.url("/dashboard"))?;
        assert_see_in(tab, "#open", "3 open tasks")?;
        click_link(tab, "Tasks")?;
        assert_url(tab, &app.url("/tasks"))?;
        click_link(tab, "New task")?;
        fill(tab, "[name=title]", "Book flights")?;
        select(tab, "[name=priority]", "high")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Book flights.")?;
        assert_count(tab, "tr.task", 4)?;
        click_link(tab, "Dashboard")?;
        assert_see_in(tab, "#open", "4 open tasks")?;
        press(tab, "Sign out")?;
        assert_see_in(tab, "#status", "You are signed out.")?;
        Ok(())
    })
}

#[test]
fn finishing_every_task() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        click_link(tab, "Buy milk")?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Buy milk.")?;
        click_link(tab, "Call Ana")?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Call Ana.")?;
        click_link(tab, "Write report")?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Write report.")?;
        assert_see_in(tab, "#tasks", "finished")?;
        assert_count(tab, "tr.task", 3)?;
        Ok(())
    })
}

#[test]
fn deleting_every_task() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        click_link(tab, "Buy milk")?;
        confirm(tab, "Delete task", "Delete this task?", true)?;
        assert_see_in(tab, "#status", "Deleted Buy milk.")?;
        assert_see_in(tab, "#total", "2 tasks")?;
        click_link(tab, "Call Ana")?;
        confirm(tab, "Delete task", "Delete this task?", true)?;
        assert_see_in(tab, "#status", "Deleted Call Ana.")?;
        assert_see_in(tab, "#total", "1 tasks")?;
        click_link(tab, "Write report")?;
        confirm(tab, "Delete task", "Delete this task?", false)?;
        assert_see(tab, "Edit the task")?;
        confirm(tab, "Delete task", "Delete this task?", true)?;
        assert_see_in(tab, "#total", "0 tasks")?;
        assert_count(tab, "tr.task", 0)?;
        Ok(())
    })
}

#[test]
fn a_task_from_start_to_end() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#title-error", "required")?;
        fill(tab, "[name=title]", "Plan the party")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Plan the party.")?;
        click_link(tab, "Plan the party")?;
        assert_value(tab, "[name=title]", "Plan the party")?;
        select(tab, "[name=priority]", "low")?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Plan the party.")?;
        click_link(tab, "Plan the party")?;
        assert_checked(tab, "[name=done]", true)?;
        assert_value(tab, "[name=priority]", "low")?;
        confirm(tab, "Delete task", "Delete this task?", true)?;
        assert_see_in(tab, "#status", "Deleted Plan the party.")?;
        assert_count(tab, "tr.task", 3)?;
        Ok(())
    })
}

#[test]
fn signing_up_for_a_team() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        click_link(tab, "Sign up")?;
        assert_see(tab, "Step 1 of 3")?;
        fill(tab, "[name=name]", "Ana")?;
        fill(tab, "[name=email]", "ana@example.com")?;
        press(tab, "Continue")?;
        assert_see(tab, "Step 2 of 3")?;
        select(tab, "[name=plan]", "team")?;
        set_checked(tab, "[name=billing][value=yearly]", true)?;
        set_checked(tab, "[name=terms]", true)?;
        press(tab, "Continue")?;
        assert_see(tab, "Step 3 of 3")?;
        assert_see_in(tab, "#who", "Ana (ana@example.com)")?;
        assert_see_in(tab, "#what", "team, yearly")?;
        assert_see_in(tab, "#price", "200 euros a year")?;
        press(tab, "Create account")?;
        assert_see_in(tab, "#status", "Welcome aboard, Ana!")?;
        Ok(())
    })
}

#[test]
fn signing_up_with_every_mistake() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#name-error", "required")?;
        fill(tab, "[name=name]", "Joe")?;
        fill(tab, "[name=email]", "joe")?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#email-error", "valid email")?;
        fill(tab, "[name=email]", "joe@example.com")?;
        press(tab, "Continue")?;
        assert_see(tab, "Step 2 of 3")?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#plan-error", "required")?;
        select(tab, "[name=plan]", "starter")?;
        press(tab, "Continue")?;
        assert_count(tab, "#plan-error", 0)?;
        assert_see_in(tab, "#terms-error", "required")?;
        assert_value(tab, "[name=plan]", "starter")?;
        set_checked(tab, "[name=terms]", true)?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#price", "5 euros a month")?;
        Ok(())
    })
}

#[test]
fn changing_the_plan_from_the_review() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        fill(tab, "[name=name]", "Mia")?;
        fill(tab, "[name=email]", "mia@example.com")?;
        press(tab, "Continue")?;
        assert_see(tab, "Step 2 of 3")?;
        select(tab, "[name=plan]", "starter")?;
        set_checked(tab, "[name=terms]", true)?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#price", "5 euros a month")?;
        click_link(tab, "Change plan")?;
        assert_value(tab, "[name=plan]", "starter")?;
        assert_checked(tab, "[name=terms]", true)?;
        select(tab, "[name=plan]", "business")?;
        set_checked(tab, "[name=billing][value=yearly]", true)?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#price", "500 euros a year")?;
        Ok(())
    })
}

#[test]
fn changing_the_account_from_the_review() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        fill(tab, "[name=name]", "Mia")?;
        fill(tab, "[name=email]", "mia@example.com")?;
        press(tab, "Continue")?;
        assert_see(tab, "Step 2 of 3")?;
        select(tab, "[name=plan]", "team")?;
        set_checked(tab, "[name=terms]", true)?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#who", "Mia (mia@example.com)")?;
        click_link(tab, "Change account")?;
        assert_value(tab, "[name=name]", "Mia")?;
        fill(tab, "[name=name]", "Mia Silva")?;
        press(tab, "Continue")?;
        assert_value(tab, "[name=plan]", "team")?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#who", "Mia Silva (mia@example.com)")?;
        press(tab, "Create account")?;
        assert_see(tab, "Welcome aboard, Mia Silva!")?;
        Ok(())
    })
}

#[test]
fn three_uploads_in_a_row() {
    run(|app, tab| {
        visit(tab, &app.url("/upload"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#document-error", "required")?;
        assert_see_in(tab, "#caption-error", "required")?;
        fill(tab, "[name=caption]", "First")?;
        attach(tab, "[name=document]", &fixture("photo.gif"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#document-error", "must")?;
        assert_value(tab, "[name=caption]", "First")?;
        attach(tab, "[name=document]", &fixture("notes.txt"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#status", "First: notes.txt has 23 bytes.")?;
        fill(tab, "[name=caption]", "Second")?;
        attach(tab, "[name=document]", &fixture("scores.csv"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#status", "Second: scores.csv has 17 bytes.")?;
        Ok(())
    })
}

#[test]
fn a_tour_of_every_page() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        assert_title(tab, "Taskboard")?;
        click_link(tab, "Tasks")?;
        assert_title(tab, "Tasks")?;
        click_link(tab, "New task")?;
        assert_title(tab, "New task")?;
        click_link(tab, "Sign up")?;
        assert_title(tab, "Your account")?;
        click_link(tab, "Upload")?;
        assert_title(tab, "Upload")?;
        click_link(tab, "Log in")?;
        assert_title(tab, "Log in")?;
        click_link(tab, "Home")?;
        click_link(tab, "Read the announcement")?;
        assert_title(tab, "Announcement")?;
        assert_see(tab, "You have landed")?;
        Ok(())
    })
}

#[test]
fn signing_in_after_two_mistakes() {
    run(|app, tab| {
        visit(tab, &app.url("/dashboard"))?;
        assert_url(tab, &app.url("/login"))?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#email-error", "required")?;
        assert_see_in(tab, "#password-error", "required")?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "guess")?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#email-error", "do not match")?;
        assert_value(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_url(tab, &app.url("/dashboard"))?;
        assert_see(tab, "Welcome back, Taylor")?;
        assert_dont_see(tab, "do not match")?;
        Ok(())
    })
}

#[test]
fn signing_out_locks_the_dashboard() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_see(tab, "Welcome back, Taylor")?;
        press(tab, "Sign out")?;
        assert_see_in(tab, "#status", "You are signed out.")?;
        visit(tab, &app.url("/dashboard"))?;
        assert_url(tab, &app.url("/login"))?;
        assert_see(tab, "Log in to Taskboard")?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_url(tab, &app.url("/dashboard"))?;
        assert_see(tab, "Welcome back, Taylor")?;
        Ok(())
    })
}

#[test]
fn the_report_during_a_working_day() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_see(tab, "Welcome back, Taylor")?;
        visit(tab, &app.url("/report"))?;
        assert_see(tab, "The report is ready")?;
        press(tab, "Load comments")?;
        assert_see(tab, "Nice work")?;
        assert_count(tab, "#comments li", 3)?;
        reload(tab)?;
        assert_count(tab, "#comments li", 0)?;
        assert_see(tab, "The report is ready")?;
        click_link(tab, "Dashboard")?;
        assert_see_in(tab, "#open", "3 open tasks")?;
        Ok(())
    })
}

#[test]
fn open_tasks_follow_the_list() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        fill(tab, "[name=password]", "password")?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#open", "3 open tasks")?;
        visit(tab, &app.url("/tasks/1/edit"))?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Buy milk.")?;
        click_link(tab, "Dashboard")?;
        assert_see_in(tab, "#open", "2 open tasks")?;
        visit(tab, &app.url("/tasks/2/edit"))?;
        confirm(tab, "Delete task", "Delete this task?", true)?;
        assert_see_in(tab, "#status", "Deleted Write report.")?;
        click_link(tab, "Dashboard")?;
        assert_see_in(tab, "#open", "1 open tasks")?;
        Ok(())
    })
}

#[test]
fn adding_three_tasks() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        fill(tab, "[name=title]", "Alpha task")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Alpha task.")?;
        click_link(tab, "New task")?;
        fill(tab, "[name=title]", "Beta task")?;
        select(tab, "[name=priority]", "low")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Beta task.")?;
        click_link(tab, "New task")?;
        fill(tab, "[name=title]", "Gamma task")?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Gamma task.")?;
        assert_count(tab, "tr.task", 6)?;
        assert_see_in(tab, "#total", "6 tasks")?;
        Ok(())
    })
}

#[test]
fn renaming_a_task_twice() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        click_link(tab, "Buy milk")?;
        fill(tab, "[name=title]", "Buy soy milk")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Buy soy milk.")?;
        click_link(tab, "Buy soy milk")?;
        fill(tab, "[name=title]", "x")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#title-error", "at least 3")?;
        assert_value(tab, "[name=title]", "x")?;
        fill(tab, "[name=title]", "Buy rice milk")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Buy rice milk.")?;
        assert_see_in(tab, "#tasks", "Buy rice milk")?;
        assert_dont_see(tab, "Buy soy milk")?;
        Ok(())
    })
}

#[test]
fn unfinishing_a_task() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/3/edit"))?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Call Ana.")?;
        assert_see_in(tab, "#tasks", "finished")?;
        click_link(tab, "Call Ana")?;
        assert_checked(tab, "[name=done]", true)?;
        set_checked(tab, "[name=done]", false)?;
        assert_checked(tab, "[name=done]", false)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Call Ana.")?;
        assert_dont_see(tab, "finished")?;
        click_link(tab, "Call Ana")?;
        assert_checked(tab, "[name=done]", false)?;
        assert_title(tab, "Edit task")?;
        Ok(())
    })
}

#[test]
fn filling_ten_fields() {
    run(|app, tab| {
        visit(tab, &app.url("/fields"))?;
        fill(tab, "[name=field1]", "a")?;
        fill(tab, "[name=field2]", "b")?;
        fill(tab, "[name=field3]", "c")?;
        fill(tab, "[name=field4]", "d")?;
        fill(tab, "[name=field5]", "e")?;
        fill(tab, "[name=field6]", "f")?;
        fill(tab, "[name=field7]", "g")?;
        fill(tab, "[name=field8]", "h")?;
        fill(tab, "[name=field9]", "i")?;
        assert_value(tab, "[name=field1]", "a")?;
        assert_value(tab, "[name=field5]", "e")?;
        assert_value(tab, "[name=field9]", "i")?;
        fill(tab, "[name=field1]", "z")?;
        assert_value(tab, "[name=field1]", "z")?;
        assert_value(tab, "[name=field10]", "")?;
        Ok(())
    })
}

#[test]
fn an_upload_between_two_tasks() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        fill(tab, "[name=title]", "Collect notes")?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Created Collect notes.")?;
        click_link(tab, "Upload")?;
        fill(tab, "[name=caption]", "Notes")?;
        attach(tab, "[name=document]", &fixture("notes.txt"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#status", "Notes: notes.txt has 23 bytes.")?;
        click_link(tab, "Tasks")?;
        assert_see_in(tab, "#total", "4 tasks")?;
        click_link(tab, "Collect notes")?;
        set_checked(tab, "[name=done]", true)?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#status", "Saved Collect notes.")?;
        assert_see_in(tab, "#tasks", "finished")?;
        Ok(())
    })
}

#[test]
fn a_new_customer_explores() {
    run(|app, tab| {
        visit(tab, &app.url("/old"))?;
        assert_url(tab, &app.url("/landing"))?;
        click_link(tab, "Sign up")?;
        fill(tab, "[name=name]", "Noor")?;
        fill(tab, "[name=email]", "noor@example.com")?;
        press(tab, "Continue")?;
        assert_see(tab, "Step 2 of 3")?;
        select(tab, "[name=plan]", "business")?;
        set_checked(tab, "[name=terms]", true)?;
        press(tab, "Continue")?;
        assert_see_in(tab, "#price", "50 euros a month")?;
        press(tab, "Create account")?;
        assert_see(tab, "Welcome aboard, Noor!")?;
        assert_url(tab, &app.url("/"))?;
        click_link(tab, "Tasks")?;
        assert_count(tab, "tr.task", 3)?;
        click_link(tab, "Log in")?;
        assert_see(tab, "Log in to Taskboard")?;
        Ok(())
    })
}
