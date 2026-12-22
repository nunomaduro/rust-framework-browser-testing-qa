//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn home_shows_the_welcome() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        assert_see(&page, "Welcome to Taskboard").await?;
        Ok(())
    })
}

#[test]
fn home_has_its_title() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        assert_title(&page, "Taskboard").await?;
        Ok(())
    })
}

#[test]
fn home_shows_the_tagline() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        assert_see(&page, "Plan your week with your team.").await?;
        assert_dont_see(&page, "Sign out").await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_tasks() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        click_link(&page, "Tasks").await?;
        assert_url(&page, &app.url("/tasks")).await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_sign_up() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        click_link(&page, "Sign up").await?;
        assert_see(&page, "Step 1 of 3").await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_upload() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        click_link(&page, "Upload").await?;
        assert_title(&page, "Upload").await?;
        Ok(())
    })
}

#[test]
fn home_links_to_the_login() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        click_link(&page, "Log in").await?;
        assert_url(&page, &app.url("/login")).await?;
        Ok(())
    })
}

#[test]
fn login_shows_its_heading() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        assert_see(&page, "Log in to Taskboard").await?;
        Ok(())
    })
}

#[test]
fn login_has_its_title() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        assert_title(&page, "Log in").await?;
        Ok(())
    })
}

#[test]
fn login_starts_with_an_empty_email() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        assert_value(&page, "[name=email]", "").await?;
        Ok(())
    })
}

#[test]
fn login_keeps_what_the_user_types() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        assert_value(&page, "[name=email]", "taylor@example.com").await?;
        Ok(())
    })
}

#[test]
fn login_requires_an_email() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#email-error", "required").await?;
        Ok(())
    })
}

#[test]
fn login_requires_a_password() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#password-error", "required").await?;
        Ok(())
    })
}

#[test]
fn guests_cannot_open_the_dashboard() {
    run(async |app, page| {
        visit(&page, &app.url("/dashboard")).await?;
        assert_url(&page, &app.url("/login")).await?;
        Ok(())
    })
}

#[test]
fn guests_do_not_see_the_dashboard() {
    run(async |app, page| {
        visit(&page, &app.url("/dashboard")).await?;
        assert_see(&page, "Log in to Taskboard").await?;
        assert_dont_see(&page, "Welcome back").await?;
        Ok(())
    })
}

#[test]
fn tasks_show_their_total() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        assert_see_in(&page, "#total", "3 tasks").await?;
        Ok(())
    })
}

#[test]
fn tasks_list_every_row() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        assert_count(&page, "tr.task", 3).await?;
        Ok(())
    })
}

#[test]
fn tasks_show_a_title() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        assert_see(&page, "Buy milk").await?;
        assert_see(&page, "Call Ana").await?;
        Ok(())
    })
}

#[test]
fn tasks_have_their_title() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        assert_title(&page, "Tasks").await?;
        Ok(())
    })
}

#[test]
fn tasks_link_to_the_form() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        click_link(&page, "New task").await?;
        assert_url(&page, &app.url("/tasks/create")).await?;
        Ok(())
    })
}

#[test]
fn a_task_links_to_its_form() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        click_link(&page, "Buy milk").await?;
        assert_see(&page, "Edit the task").await?;
        Ok(())
    })
}

#[test]
fn the_task_form_starts_empty() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        assert_value(&page, "[name=title]", "").await?;
        assert_value(&page, "[name=priority]", "normal").await?;
        Ok(())
    })
}

#[test]
fn a_new_task_starts_unfinished() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        assert_checked(&page, "[name=done]", false).await?;
        Ok(())
    })
}

#[test]
fn a_new_task_needs_a_title() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#title-error", "required").await?;
        Ok(())
    })
}

#[test]
fn a_task_form_shows_the_task() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/1/edit")).await?;
        assert_value(&page, "[name=title]", "Buy milk").await?;
        Ok(())
    })
}

#[test]
fn a_task_form_shows_the_priority() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/2/edit")).await?;
        assert_value(&page, "[name=priority]", "high").await?;
        Ok(())
    })
}

#[test]
fn a_finished_box_can_be_checked() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        set_checked(&page, "[name=done]", true).await?;
        assert_checked(&page, "[name=done]", true).await?;
        Ok(())
    })
}

#[test]
fn a_priority_can_be_selected() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        select(&page, "[name=priority]", "high").await?;
        assert_value(&page, "[name=priority]", "high").await?;
        Ok(())
    })
}

#[test]
fn the_report_arrives_late() {
    run(async |app, page| {
        visit(&page, &app.url("/report")).await?;
        assert_see(&page, "The report is ready").await?;
        Ok(())
    })
}

#[test]
fn the_report_replaces_the_placeholder() {
    run(async |app, page| {
        visit(&page, &app.url("/report")).await?;
        assert_see_in(&page, "#report", "The report is ready").await?;
        assert_dont_see(&page, "Loading").await?;
        Ok(())
    })
}

#[test]
fn the_report_starts_without_comments() {
    run(async |app, page| {
        visit(&page, &app.url("/report")).await?;
        assert_count(&page, "#comments li", 0).await?;
        Ok(())
    })
}

#[test]
fn the_comments_arrive_after_a_click() {
    run(async |app, page| {
        visit(&page, &app.url("/report")).await?;
        press(&page, "Load comments").await?;
        assert_count(&page, "#comments li", 3).await?;
        Ok(())
    })
}

#[test]
fn the_upload_shows_its_form() {
    run(async |app, page| {
        visit(&page, &app.url("/upload")).await?;
        assert_see(&page, "Send a document").await?;
        Ok(())
    })
}

#[test]
fn the_upload_needs_a_document() {
    run(async |app, page| {
        visit(&page, &app.url("/upload")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#document-error", "required").await?;
        Ok(())
    })
}

#[test]
fn an_old_address_redirects() {
    run(async |app, page| {
        visit(&page, &app.url("/old")).await?;
        assert_url(&page, &app.url("/landing")).await?;
        Ok(())
    })
}

#[test]
fn an_old_address_shows_the_announcement() {
    run(async |app, page| {
        visit(&page, &app.url("/old")).await?;
        assert_see(&page, "You have landed").await?;
        assert_title(&page, "Announcement").await?;
        Ok(())
    })
}

#[test]
fn the_announcement_follows_three_redirects() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        click_link(&page, "Read the announcement").await?;
        assert_see_in(&page, "#hops", "Three redirects led here.").await?;
        Ok(())
    })
}

#[test]
fn the_sign_up_starts_at_step_one() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        assert_see(&page, "Step 1 of 3").await?;
        assert_title(&page, "Your account").await?;
        Ok(())
    })
}

#[test]
fn the_plan_needs_an_account_first() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/plan")).await?;
        assert_url(&page, &app.url("/signup/account")).await?;
        Ok(())
    })
}

#[test]
fn the_review_needs_an_account_first() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/review")).await?;
        assert_url(&page, &app.url("/signup/account")).await?;
        Ok(())
    })
}
