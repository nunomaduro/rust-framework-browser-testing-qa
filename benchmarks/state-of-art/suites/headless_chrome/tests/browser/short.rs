//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn home_shows_the_welcome() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        assert_see(tab, "Welcome to Taskboard")?;
        Ok(())
    })
}

#[test]
fn home_has_its_title() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        assert_title(tab, "Taskboard")?;
        Ok(())
    })
}

#[test]
fn home_shows_the_tagline() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        assert_see(tab, "Plan your week with your team.")?;
        assert_dont_see(tab, "Sign out")?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_tasks() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        click_link(tab, "Tasks")?;
        assert_url(tab, &app.url("/tasks"))?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_sign_up() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        click_link(tab, "Sign up")?;
        assert_see(tab, "Step 1 of 3")?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_upload() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        click_link(tab, "Upload")?;
        assert_title(tab, "Upload")?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_login() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        click_link(tab, "Log in")?;
        assert_url(tab, &app.url("/login"))?;
        Ok(())
    })
}

#[test]
fn login_shows_its_heading() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        assert_see(tab, "Log in to Taskboard")?;
        Ok(())
    })
}

#[test]
fn login_has_its_title() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        assert_title(tab, "Log in")?;
        Ok(())
    })
}

#[test]
fn login_starts_with_an_empty_email() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        assert_value(tab, "[name=email]", "")?;
        Ok(())
    })
}

#[test]
fn login_keeps_what_the_user_types() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        fill(tab, "[name=email]", "taylor@example.com")?;
        assert_value(tab, "[name=email]", "taylor@example.com")?;
        Ok(())
    })
}

#[test]
fn login_requires_an_email() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#email-error", "required")?;
        Ok(())
    })
}

#[test]
fn login_requires_a_password() {
    run(|app, tab| {
        visit(tab, &app.url("/login"))?;
        press(tab, "Sign in")?;
        assert_see_in(tab, "#password-error", "required")?;
        Ok(())
    })
}

#[test]
fn guests_cannot_open_the_dashboard() {
    run(|app, tab| {
        visit(tab, &app.url("/dashboard"))?;
        assert_url(tab, &app.url("/login"))?;
        Ok(())
    })
}

#[test]
fn guests_do_not_see_the_dashboard() {
    run(|app, tab| {
        visit(tab, &app.url("/dashboard"))?;
        assert_see(tab, "Log in to Taskboard")?;
        assert_dont_see(tab, "Welcome back")?;
        Ok(())
    })
}

#[test]
fn tasks_show_their_total() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        assert_see_in(tab, "#total", "3 tasks")?;
        Ok(())
    })
}

#[test]
fn tasks_list_every_row() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        assert_count(tab, "tr.task", 3)?;
        Ok(())
    })
}

#[test]
fn tasks_show_a_title() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        assert_see(tab, "Buy milk")?;
        assert_see(tab, "Call Ana")?;
        Ok(())
    })
}

#[test]
fn tasks_have_their_title() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        assert_title(tab, "Tasks")?;
        Ok(())
    })
}

#[test]
fn tasks_link_to_the_form() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        click_link(tab, "New task")?;
        assert_url(tab, &app.url("/tasks/create"))?;
        Ok(())
    })
}

#[test]
fn a_task_links_to_its_form() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks"))?;
        click_link(tab, "Buy milk")?;
        assert_see(tab, "Edit the task")?;
        Ok(())
    })
}

#[test]
fn the_task_form_starts_empty() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        assert_value(tab, "[name=title]", "")?;
        assert_value(tab, "[name=priority]", "normal")?;
        Ok(())
    })
}

#[test]
fn a_new_task_starts_unfinished() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        assert_checked(tab, "[name=done]", false)?;
        Ok(())
    })
}

#[test]
fn a_new_task_needs_a_title() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        press(tab, "Save task")?;
        assert_see_in(tab, "#title-error", "required")?;
        Ok(())
    })
}

#[test]
fn a_task_form_shows_the_task() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/1/edit"))?;
        assert_value(tab, "[name=title]", "Buy milk")?;
        Ok(())
    })
}

#[test]
fn a_task_form_shows_the_priority() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/2/edit"))?;
        assert_value(tab, "[name=priority]", "high")?;
        Ok(())
    })
}

#[test]
fn a_finished_box_can_be_checked() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        set_checked(tab, "[name=done]", true)?;
        assert_checked(tab, "[name=done]", true)?;
        Ok(())
    })
}

#[test]
fn a_priority_can_be_selected() {
    run(|app, tab| {
        visit(tab, &app.url("/tasks/create"))?;
        select(tab, "[name=priority]", "high")?;
        assert_value(tab, "[name=priority]", "high")?;
        Ok(())
    })
}

#[test]
fn the_report_arrives_late() {
    run(|app, tab| {
        visit(tab, &app.url("/report"))?;
        assert_see(tab, "The report is ready")?;
        Ok(())
    })
}

#[test]
fn the_report_replaces_the_placeholder() {
    run(|app, tab| {
        visit(tab, &app.url("/report"))?;
        assert_see_in(tab, "#report", "The report is ready")?;
        assert_dont_see(tab, "Loading")?;
        Ok(())
    })
}

#[test]
fn the_report_starts_without_comments() {
    run(|app, tab| {
        visit(tab, &app.url("/report"))?;
        assert_count(tab, "#comments li", 0)?;
        Ok(())
    })
}

#[test]
fn the_comments_arrive_after_a_click() {
    run(|app, tab| {
        visit(tab, &app.url("/report"))?;
        press(tab, "Load comments")?;
        assert_count(tab, "#comments li", 3)?;
        Ok(())
    })
}

#[test]
fn the_upload_shows_its_form() {
    run(|app, tab| {
        visit(tab, &app.url("/upload"))?;
        assert_see(tab, "Send a document")?;
        Ok(())
    })
}

#[test]
fn the_upload_needs_a_document() {
    run(|app, tab| {
        visit(tab, &app.url("/upload"))?;
        press(tab, "Send document")?;
        assert_see_in(tab, "#document-error", "required")?;
        Ok(())
    })
}

#[test]
fn an_old_address_redirects() {
    run(|app, tab| {
        visit(tab, &app.url("/old"))?;
        assert_url(tab, &app.url("/landing"))?;
        Ok(())
    })
}

#[test]
fn an_old_address_shows_the_announcement() {
    run(|app, tab| {
        visit(tab, &app.url("/old"))?;
        assert_see(tab, "You have landed")?;
        assert_title(tab, "Announcement")?;
        Ok(())
    })
}

#[test]
fn the_announcement_follows_three_redirects() {
    run(|app, tab| {
        visit(tab, &app.url("/"))?;
        click_link(tab, "Read the announcement")?;
        assert_see_in(tab, "#hops", "Three redirects led here.")?;
        Ok(())
    })
}

#[test]
fn the_sign_up_starts_at_step_one() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/account"))?;
        assert_see(tab, "Step 1 of 3")?;
        assert_title(tab, "Your account")?;
        Ok(())
    })
}

#[test]
fn the_plan_needs_an_account_first() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/plan"))?;
        assert_url(tab, &app.url("/signup/account"))?;
        Ok(())
    })
}

#[test]
fn the_review_needs_an_account_first() {
    run(|app, tab| {
        visit(tab, &app.url("/signup/review"))?;
        assert_url(tab, &app.url("/signup/account"))?;
        Ok(())
    })
}
