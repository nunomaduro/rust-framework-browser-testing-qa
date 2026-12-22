//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn taylor_signs_in() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_url(&page, &app.url("/dashboard")).await?;
        assert_see(&page, "Welcome back, Taylor").await?;
        Ok(())
    })
}

#[test]
fn taylor_sees_the_open_tasks_after_signing_in() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#open", "3 open tasks").await?;
        assert_title(&page, "Dashboard").await?;
        Ok(())
    })
}

#[test]
fn a_wrong_password_is_rejected() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "wrong").await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#email-error", "do not match").await?;
        assert_url(&page, &app.url("/login")).await?;
        Ok(())
    })
}

#[test]
fn a_failed_login_keeps_the_email() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "wrong").await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#email-error", "do not match").await?;
        assert_value(&page, "[name=email]", "taylor@example.com").await?;
        assert_value(&page, "[name=password]", "").await?;
        Ok(())
    })
}

#[test]
fn an_unknown_user_is_rejected() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "nobody@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#email-error", "do not match").await?;
        assert_dont_see(&page, "Welcome back").await?;
        Ok(())
    })
}

#[test]
fn a_malformed_email_is_rejected() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#email-error", "valid email").await?;
        assert_value(&page, "[name=email]", "taylor").await?;
        Ok(())
    })
}

#[test]
fn signing_in_returns_to_the_page_asked_for() {
    run(async |app, page| {
        visit(&page, &app.url("/dashboard")).await?;
        assert_url(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_url(&page, &app.url("/dashboard")).await?;
        Ok(())
    })
}

#[test]
fn taylor_signs_out() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_url(&page, &app.url("/dashboard")).await?;
        press(&page, "Sign out").await?;
        assert_see_in(&page, "#status", "You are signed out.").await?;
        assert_dont_see(&page, "Dashboard").await?;
        Ok(())
    })
}

#[test]
fn a_session_survives_a_reload() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_see(&page, "Welcome back, Taylor").await?;
        reload(&page).await?;
        assert_see(&page, "Welcome back, Taylor").await?;
        Ok(())
    })
}

#[test]
fn the_navigation_changes_after_signing_in() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        assert_see(&page, "Log in to Taskboard").await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_see(&page, "Dashboard").await?;
        assert_see(&page, "Sign out").await?;
        assert_dont_see(&page, "Log in").await?;
        Ok(())
    })
}

#[test]
fn a_task_is_created() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        fill(&page, "[name=title]", "Water plants").await?;
        press(&page, "Save task").await?;
        assert_url(&page, &app.url("/tasks")).await?;
        assert_see_in(&page, "#status", "Created Water plants.").await?;
        assert_see_in(&page, "#total", "4 tasks").await?;
        Ok(())
    })
}

#[test]
fn an_urgent_task_is_created() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        click_link(&page, "New task").await?;
        fill(&page, "[name=title]", "Fix the roof").await?;
        select(&page, "[name=priority]", "high").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Fix the roof.").await?;
        assert_count(&page, "tr.task", 4).await?;
        Ok(())
    })
}

#[test]
fn a_finished_task_is_created() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        fill(&page, "[name=title]", "Old chore").await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Old chore.").await?;
        assert_see_in(&page, "#tasks", "finished").await?;
        Ok(())
    })
}

#[test]
fn a_short_title_is_rejected() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        fill(&page, "[name=title]", "ab").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#title-error", "at least 3").await?;
        assert_value(&page, "[name=title]", "ab").await?;
        Ok(())
    })
}

#[test]
fn a_rejected_task_keeps_its_choices() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        select(&page, "[name=priority]", "low").await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#title-error", "required").await?;
        assert_value(&page, "[name=priority]", "low").await?;
        assert_checked(&page, "[name=done]", true).await?;
        Ok(())
    })
}

#[test]
fn a_rejected_task_can_be_fixed() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#title-error", "required").await?;
        fill(&page, "[name=title]", "Paint the door").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Paint the door.").await?;
        assert_count(&page, "tr.task", 4).await?;
        Ok(())
    })
}

#[test]
fn a_task_is_renamed() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        click_link(&page, "Buy milk").await?;
        fill(&page, "[name=title]", "Buy oat milk").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Buy oat milk.").await?;
        assert_see_in(&page, "#tasks", "Buy oat milk").await?;
        assert_count(&page, "tr.task", 3).await?;
        Ok(())
    })
}

#[test]
fn a_task_changes_priority() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/3/edit")).await?;
        assert_value(&page, "[name=priority]", "low").await?;
        select(&page, "[name=priority]", "high").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Call Ana.").await?;
        assert_dont_see(&page, "low").await?;
        Ok(())
    })
}

#[test]
fn a_task_is_finished() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/1/edit")).await?;
        assert_checked(&page, "[name=done]", false).await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Buy milk.").await?;
        assert_see_in(&page, "#tasks", "finished").await?;
        Ok(())
    })
}

#[test]
fn an_edit_keeps_its_value() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/2/edit")).await?;
        fill(&page, "[name=title]", "Write the report").await?;
        press(&page, "Save task").await?;
        assert_url(&page, &app.url("/tasks")).await?;
        click_link(&page, "Write the report").await?;
        assert_value(&page, "[name=title]", "Write the report").await?;
        assert_value(&page, "[name=priority]", "high").await?;
        Ok(())
    })
}

#[test]
fn an_empty_edit_is_rejected() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/1/edit")).await?;
        fill(&page, "[name=title]", "").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#title-error", "required").await?;
        assert_title(&page, "Edit task").await?;
        Ok(())
    })
}

#[test]
fn a_task_is_deleted() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/1/edit")).await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        assert_url(&page, &app.url("/tasks")).await?;
        assert_see_in(&page, "#status", "Deleted Buy milk.").await?;
        assert_see_in(&page, "#total", "2 tasks").await?;
        Ok(())
    })
}

#[test]
fn a_dismissed_dialog_keeps_the_task() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/1/edit")).await?;
        confirm(&page, "Delete task", "Delete this task?", false).await?;
        assert_url(&page, &app.url("/tasks/1/edit")).await?;
        visit(&page, &app.url("/tasks")).await?;
        assert_see_in(&page, "#total", "3 tasks").await?;
        Ok(())
    })
}

#[test]
fn a_deleted_task_leaves_the_others() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        click_link(&page, "Call Ana").await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        assert_see_in(&page, "#status", "Deleted Call Ana.").await?;
        assert_see_in(&page, "#tasks", "Buy milk").await?;
        assert_see_in(&page, "#tasks", "Write report").await?;
        assert_count(&page, "tr.task", 2).await?;
        Ok(())
    })
}

#[test]
fn the_report_and_its_comments_arrive() {
    run(async |app, page| {
        visit(&page, &app.url("/report")).await?;
        assert_title(&page, "Report").await?;
        press(&page, "Load comments").await?;
        assert_see(&page, "Ship it").await?;
        assert_count(&page, "#comments li", 3).await?;
        assert_see_in(&page, "#report", "The report is ready").await?;
        Ok(())
    })
}

#[test]
fn comments_load_twice() {
    run(async |app, page| {
        visit(&page, &app.url("/report")).await?;
        press(&page, "Load comments").await?;
        assert_count(&page, "#comments li", 3).await?;
        press(&page, "Load comments").await?;
        assert_count(&page, "#comments li", 6).await?;
        Ok(())
    })
}

#[test]
fn a_reload_clears_the_comments() {
    run(async |app, page| {
        visit(&page, &app.url("/report")).await?;
        press(&page, "Load comments").await?;
        assert_see(&page, "Needs charts").await?;
        reload(&page).await?;
        assert_count(&page, "#comments li", 0).await?;
        assert_see(&page, "The report is ready").await?;
        Ok(())
    })
}

#[test]
fn a_document_is_uploaded() {
    run(async |app, page| {
        visit(&page, &app.url("/upload")).await?;
        fill(&page, "[name=caption]", "Shopping").await?;
        attach(&page, "[name=document]", &fixture("notes.txt")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#status", "Shopping: notes.txt has 23 bytes.").await?;
        Ok(())
    })
}

#[test]
fn a_spreadsheet_is_uploaded() {
    run(async |app, page| {
        visit(&page, &app.url("/upload")).await?;
        attach(&page, "[name=document]", &fixture("scores.csv")).await?;
        fill(&page, "[name=caption]", "Scores").await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#status", "Scores: scores.csv has 17 bytes.").await?;
        Ok(())
    })
}

#[test]
fn an_image_is_rejected() {
    run(async |app, page| {
        visit(&page, &app.url("/upload")).await?;
        fill(&page, "[name=caption]", "Holiday").await?;
        attach(&page, "[name=document]", &fixture("photo.gif")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#document-error", "must").await?;
        assert_value(&page, "[name=caption]", "Holiday").await?;
        Ok(())
    })
}

#[test]
fn an_upload_needs_a_caption() {
    run(async |app, page| {
        visit(&page, &app.url("/upload")).await?;
        attach(&page, "[name=document]", &fixture("notes.txt")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#caption-error", "required").await?;
        assert_dont_see(&page, "bytes").await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_leads_to_the_second() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        fill(&page, "[name=name]", "Ana").await?;
        fill(&page, "[name=email]", "ana@example.com").await?;
        press(&page, "Continue").await?;
        assert_url(&page, &app.url("/signup/plan")).await?;
        assert_see(&page, "Step 2 of 3").await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_checks_its_fields() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#name-error", "required").await?;
        assert_see_in(&page, "#email-error", "required").await?;
        assert_url(&page, &app.url("/signup/account")).await?;
        Ok(())
    })
}

#[test]
fn the_first_sign_up_step_keeps_the_name() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        fill(&page, "[name=name]", "Ana").await?;
        fill(&page, "[name=email]", "not an email").await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#email-error", "valid email").await?;
        assert_value(&page, "[name=name]", "Ana").await?;
        Ok(())
    })
}

#[test]
fn the_second_sign_up_step_checks_its_fields() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        fill(&page, "[name=name]", "Ana").await?;
        fill(&page, "[name=email]", "ana@example.com").await?;
        press(&page, "Continue").await?;
        assert_see(&page, "Step 2 of 3").await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#plan-error", "required").await?;
        assert_see_in(&page, "#terms-error", "required").await?;
        Ok(())
    })
}

#[test]
fn the_sign_up_reaches_the_review() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        fill(&page, "[name=name]", "Ana").await?;
        fill(&page, "[name=email]", "ana@example.com").await?;
        press(&page, "Continue").await?;
        assert_see(&page, "Step 2 of 3").await?;
        select(&page, "[name=plan]", "team").await?;
        set_checked(&page, "[name=terms]", true).await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#price", "20 euros a month").await?;
        Ok(())
    })
}

#[test]
fn a_guest_walks_through_the_site() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        click_link(&page, "Tasks").await?;
        assert_url(&page, &app.url("/tasks")).await?;
        click_link(&page, "Upload").await?;
        assert_url(&page, &app.url("/upload")).await?;
        click_link(&page, "Log in").await?;
        assert_url(&page, &app.url("/login")).await?;
        click_link(&page, "Home").await?;
        assert_see(&page, "Welcome to Taskboard").await?;
        Ok(())
    })
}

#[test]
fn the_announcement_leads_back_home() {
    run(async |app, page| {
        visit(&page, &app.url("/old")).await?;
        assert_url(&page, &app.url("/landing")).await?;
        click_link(&page, "Home").await?;
        assert_url(&page, &app.url("/")).await?;
        click_link(&page, "Read the announcement").await?;
        assert_url(&page, &app.url("/landing")).await?;
        assert_see(&page, "You have landed").await?;
        Ok(())
    })
}

#[test]
fn a_second_visit_to_a_task_shows_the_change() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/1/edit")).await?;
        fill(&page, "[name=title]", "Buy bread").await?;
        press(&page, "Save task").await?;
        assert_url(&page, &app.url("/tasks")).await?;
        visit(&page, &app.url("/tasks/1/edit")).await?;
        assert_value(&page, "[name=title]", "Buy bread").await?;
        Ok(())
    })
}

#[test]
fn fields_keep_their_values_apart() {
    run(async |app, page| {
        visit(&page, &app.url("/fields")).await?;
        fill(&page, "[name=field1]", "one").await?;
        fill(&page, "[name=field2]", "two").await?;
        fill(&page, "[name=field3]", "three").await?;
        assert_value(&page, "[name=field1]", "one").await?;
        assert_value(&page, "[name=field2]", "two").await?;
        assert_value(&page, "[name=field3]", "three").await?;
        assert_value(&page, "[name=field4]", "").await?;
        Ok(())
    })
}
