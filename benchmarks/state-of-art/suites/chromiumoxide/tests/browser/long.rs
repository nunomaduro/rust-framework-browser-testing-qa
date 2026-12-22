//! Generated from `scenarios.txt` by `generate.py`.

use crate::support::*;

#[test]
fn a_working_day() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_url(&page, &app.url("/dashboard")).await?;
        assert_see_in(&page, "#open", "3 open tasks").await?;
        click_link(&page, "Tasks").await?;
        assert_url(&page, &app.url("/tasks")).await?;
        click_link(&page, "New task").await?;
        fill(&page, "[name=title]", "Book flights").await?;
        select(&page, "[name=priority]", "high").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Book flights.").await?;
        assert_count(&page, "tr.task", 4).await?;
        click_link(&page, "Dashboard").await?;
        assert_see_in(&page, "#open", "4 open tasks").await?;
        press(&page, "Sign out").await?;
        assert_see_in(&page, "#status", "You are signed out.").await?;
        Ok(())
    })
}

#[test]
fn finishing_every_task() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        click_link(&page, "Buy milk").await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Buy milk.").await?;
        click_link(&page, "Call Ana").await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Call Ana.").await?;
        click_link(&page, "Write report").await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Write report.").await?;
        assert_see_in(&page, "#tasks", "finished").await?;
        assert_count(&page, "tr.task", 3).await?;
        Ok(())
    })
}

#[test]
fn deleting_every_task() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        click_link(&page, "Buy milk").await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        assert_see_in(&page, "#status", "Deleted Buy milk.").await?;
        assert_see_in(&page, "#total", "2 tasks").await?;
        click_link(&page, "Call Ana").await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        assert_see_in(&page, "#status", "Deleted Call Ana.").await?;
        assert_see_in(&page, "#total", "1 tasks").await?;
        click_link(&page, "Write report").await?;
        confirm(&page, "Delete task", "Delete this task?", false).await?;
        assert_see(&page, "Edit the task").await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        assert_see_in(&page, "#total", "0 tasks").await?;
        assert_count(&page, "tr.task", 0).await?;
        Ok(())
    })
}

#[test]
fn a_task_from_start_to_end() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#title-error", "required").await?;
        fill(&page, "[name=title]", "Plan the party").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Plan the party.").await?;
        click_link(&page, "Plan the party").await?;
        assert_value(&page, "[name=title]", "Plan the party").await?;
        select(&page, "[name=priority]", "low").await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Plan the party.").await?;
        click_link(&page, "Plan the party").await?;
        assert_checked(&page, "[name=done]", true).await?;
        assert_value(&page, "[name=priority]", "low").await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        assert_see_in(&page, "#status", "Deleted Plan the party.").await?;
        assert_count(&page, "tr.task", 3).await?;
        Ok(())
    })
}

#[test]
fn signing_up_for_a_team() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        click_link(&page, "Sign up").await?;
        assert_see(&page, "Step 1 of 3").await?;
        fill(&page, "[name=name]", "Ana").await?;
        fill(&page, "[name=email]", "ana@example.com").await?;
        press(&page, "Continue").await?;
        assert_see(&page, "Step 2 of 3").await?;
        select(&page, "[name=plan]", "team").await?;
        set_checked(&page, "[name=billing][value=yearly]", true).await?;
        set_checked(&page, "[name=terms]", true).await?;
        press(&page, "Continue").await?;
        assert_see(&page, "Step 3 of 3").await?;
        assert_see_in(&page, "#who", "Ana (ana@example.com)").await?;
        assert_see_in(&page, "#what", "team, yearly").await?;
        assert_see_in(&page, "#price", "200 euros a year").await?;
        press(&page, "Create account").await?;
        assert_see_in(&page, "#status", "Welcome aboard, Ana!").await?;
        Ok(())
    })
}

#[test]
fn signing_up_with_every_mistake() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#name-error", "required").await?;
        fill(&page, "[name=name]", "Joe").await?;
        fill(&page, "[name=email]", "joe").await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#email-error", "valid email").await?;
        fill(&page, "[name=email]", "joe@example.com").await?;
        press(&page, "Continue").await?;
        assert_see(&page, "Step 2 of 3").await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#plan-error", "required").await?;
        select(&page, "[name=plan]", "starter").await?;
        press(&page, "Continue").await?;
        assert_count(&page, "#plan-error", 0).await?;
        assert_see_in(&page, "#terms-error", "required").await?;
        assert_value(&page, "[name=plan]", "starter").await?;
        set_checked(&page, "[name=terms]", true).await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#price", "5 euros a month").await?;
        Ok(())
    })
}

#[test]
fn changing_the_plan_from_the_review() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        fill(&page, "[name=name]", "Mia").await?;
        fill(&page, "[name=email]", "mia@example.com").await?;
        press(&page, "Continue").await?;
        assert_see(&page, "Step 2 of 3").await?;
        select(&page, "[name=plan]", "starter").await?;
        set_checked(&page, "[name=terms]", true).await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#price", "5 euros a month").await?;
        click_link(&page, "Change plan").await?;
        assert_value(&page, "[name=plan]", "starter").await?;
        assert_checked(&page, "[name=terms]", true).await?;
        select(&page, "[name=plan]", "business").await?;
        set_checked(&page, "[name=billing][value=yearly]", true).await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#price", "500 euros a year").await?;
        Ok(())
    })
}

#[test]
fn changing_the_account_from_the_review() {
    run(async |app, page| {
        visit(&page, &app.url("/signup/account")).await?;
        fill(&page, "[name=name]", "Mia").await?;
        fill(&page, "[name=email]", "mia@example.com").await?;
        press(&page, "Continue").await?;
        assert_see(&page, "Step 2 of 3").await?;
        select(&page, "[name=plan]", "team").await?;
        set_checked(&page, "[name=terms]", true).await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#who", "Mia (mia@example.com)").await?;
        click_link(&page, "Change account").await?;
        assert_value(&page, "[name=name]", "Mia").await?;
        fill(&page, "[name=name]", "Mia Silva").await?;
        press(&page, "Continue").await?;
        assert_value(&page, "[name=plan]", "team").await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#who", "Mia Silva (mia@example.com)").await?;
        press(&page, "Create account").await?;
        assert_see(&page, "Welcome aboard, Mia Silva!").await?;
        Ok(())
    })
}

#[test]
fn three_uploads_in_a_row() {
    run(async |app, page| {
        visit(&page, &app.url("/upload")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#document-error", "required").await?;
        assert_see_in(&page, "#caption-error", "required").await?;
        fill(&page, "[name=caption]", "First").await?;
        attach(&page, "[name=document]", &fixture("photo.gif")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#document-error", "must").await?;
        assert_value(&page, "[name=caption]", "First").await?;
        attach(&page, "[name=document]", &fixture("notes.txt")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#status", "First: notes.txt has 23 bytes.").await?;
        fill(&page, "[name=caption]", "Second").await?;
        attach(&page, "[name=document]", &fixture("scores.csv")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#status", "Second: scores.csv has 17 bytes.").await?;
        Ok(())
    })
}

#[test]
fn a_tour_of_every_page() {
    run(async |app, page| {
        visit(&page, &app.url("/")).await?;
        assert_title(&page, "Taskboard").await?;
        click_link(&page, "Tasks").await?;
        assert_title(&page, "Tasks").await?;
        click_link(&page, "New task").await?;
        assert_title(&page, "New task").await?;
        click_link(&page, "Sign up").await?;
        assert_title(&page, "Your account").await?;
        click_link(&page, "Upload").await?;
        assert_title(&page, "Upload").await?;
        click_link(&page, "Log in").await?;
        assert_title(&page, "Log in").await?;
        click_link(&page, "Home").await?;
        click_link(&page, "Read the announcement").await?;
        assert_title(&page, "Announcement").await?;
        assert_see(&page, "You have landed").await?;
        Ok(())
    })
}

#[test]
fn signing_in_after_two_mistakes() {
    run(async |app, page| {
        visit(&page, &app.url("/dashboard")).await?;
        assert_url(&page, &app.url("/login")).await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#email-error", "required").await?;
        assert_see_in(&page, "#password-error", "required").await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "guess").await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#email-error", "do not match").await?;
        assert_value(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_url(&page, &app.url("/dashboard")).await?;
        assert_see(&page, "Welcome back, Taylor").await?;
        assert_dont_see(&page, "do not match").await?;
        Ok(())
    })
}

#[test]
fn signing_out_locks_the_dashboard() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_see(&page, "Welcome back, Taylor").await?;
        press(&page, "Sign out").await?;
        assert_see_in(&page, "#status", "You are signed out.").await?;
        visit(&page, &app.url("/dashboard")).await?;
        assert_url(&page, &app.url("/login")).await?;
        assert_see(&page, "Log in to Taskboard").await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_url(&page, &app.url("/dashboard")).await?;
        assert_see(&page, "Welcome back, Taylor").await?;
        Ok(())
    })
}

#[test]
fn the_report_during_a_working_day() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_see(&page, "Welcome back, Taylor").await?;
        visit(&page, &app.url("/report")).await?;
        assert_see(&page, "The report is ready").await?;
        press(&page, "Load comments").await?;
        assert_see(&page, "Nice work").await?;
        assert_count(&page, "#comments li", 3).await?;
        reload(&page).await?;
        assert_count(&page, "#comments li", 0).await?;
        assert_see(&page, "The report is ready").await?;
        click_link(&page, "Dashboard").await?;
        assert_see_in(&page, "#open", "3 open tasks").await?;
        Ok(())
    })
}

#[test]
fn open_tasks_follow_the_list() {
    run(async |app, page| {
        visit(&page, &app.url("/login")).await?;
        fill(&page, "[name=email]", "taylor@example.com").await?;
        fill(&page, "[name=password]", "password").await?;
        press(&page, "Sign in").await?;
        assert_see_in(&page, "#open", "3 open tasks").await?;
        visit(&page, &app.url("/tasks/1/edit")).await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Buy milk.").await?;
        click_link(&page, "Dashboard").await?;
        assert_see_in(&page, "#open", "2 open tasks").await?;
        visit(&page, &app.url("/tasks/2/edit")).await?;
        confirm(&page, "Delete task", "Delete this task?", true).await?;
        assert_see_in(&page, "#status", "Deleted Write report.").await?;
        click_link(&page, "Dashboard").await?;
        assert_see_in(&page, "#open", "1 open tasks").await?;
        Ok(())
    })
}

#[test]
fn adding_three_tasks() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        fill(&page, "[name=title]", "Alpha task").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Alpha task.").await?;
        click_link(&page, "New task").await?;
        fill(&page, "[name=title]", "Beta task").await?;
        select(&page, "[name=priority]", "low").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Beta task.").await?;
        click_link(&page, "New task").await?;
        fill(&page, "[name=title]", "Gamma task").await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Gamma task.").await?;
        assert_count(&page, "tr.task", 6).await?;
        assert_see_in(&page, "#total", "6 tasks").await?;
        Ok(())
    })
}

#[test]
fn renaming_a_task_twice() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks")).await?;
        click_link(&page, "Buy milk").await?;
        fill(&page, "[name=title]", "Buy soy milk").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Buy soy milk.").await?;
        click_link(&page, "Buy soy milk").await?;
        fill(&page, "[name=title]", "x").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#title-error", "at least 3").await?;
        assert_value(&page, "[name=title]", "x").await?;
        fill(&page, "[name=title]", "Buy rice milk").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Buy rice milk.").await?;
        assert_see_in(&page, "#tasks", "Buy rice milk").await?;
        assert_dont_see(&page, "Buy soy milk").await?;
        Ok(())
    })
}

#[test]
fn unfinishing_a_task() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/3/edit")).await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Call Ana.").await?;
        assert_see_in(&page, "#tasks", "finished").await?;
        click_link(&page, "Call Ana").await?;
        assert_checked(&page, "[name=done]", true).await?;
        set_checked(&page, "[name=done]", false).await?;
        assert_checked(&page, "[name=done]", false).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Call Ana.").await?;
        assert_dont_see(&page, "finished").await?;
        click_link(&page, "Call Ana").await?;
        assert_checked(&page, "[name=done]", false).await?;
        assert_title(&page, "Edit task").await?;
        Ok(())
    })
}

#[test]
fn filling_ten_fields() {
    run(async |app, page| {
        visit(&page, &app.url("/fields")).await?;
        fill(&page, "[name=field1]", "a").await?;
        fill(&page, "[name=field2]", "b").await?;
        fill(&page, "[name=field3]", "c").await?;
        fill(&page, "[name=field4]", "d").await?;
        fill(&page, "[name=field5]", "e").await?;
        fill(&page, "[name=field6]", "f").await?;
        fill(&page, "[name=field7]", "g").await?;
        fill(&page, "[name=field8]", "h").await?;
        fill(&page, "[name=field9]", "i").await?;
        assert_value(&page, "[name=field1]", "a").await?;
        assert_value(&page, "[name=field5]", "e").await?;
        assert_value(&page, "[name=field9]", "i").await?;
        fill(&page, "[name=field1]", "z").await?;
        assert_value(&page, "[name=field1]", "z").await?;
        assert_value(&page, "[name=field10]", "").await?;
        Ok(())
    })
}

#[test]
fn an_upload_between_two_tasks() {
    run(async |app, page| {
        visit(&page, &app.url("/tasks/create")).await?;
        fill(&page, "[name=title]", "Collect notes").await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Created Collect notes.").await?;
        click_link(&page, "Upload").await?;
        fill(&page, "[name=caption]", "Notes").await?;
        attach(&page, "[name=document]", &fixture("notes.txt")).await?;
        press(&page, "Send document").await?;
        assert_see_in(&page, "#status", "Notes: notes.txt has 23 bytes.").await?;
        click_link(&page, "Tasks").await?;
        assert_see_in(&page, "#total", "4 tasks").await?;
        click_link(&page, "Collect notes").await?;
        set_checked(&page, "[name=done]", true).await?;
        press(&page, "Save task").await?;
        assert_see_in(&page, "#status", "Saved Collect notes.").await?;
        assert_see_in(&page, "#tasks", "finished").await?;
        Ok(())
    })
}

#[test]
fn a_new_customer_explores() {
    run(async |app, page| {
        visit(&page, &app.url("/old")).await?;
        assert_url(&page, &app.url("/landing")).await?;
        click_link(&page, "Sign up").await?;
        fill(&page, "[name=name]", "Noor").await?;
        fill(&page, "[name=email]", "noor@example.com").await?;
        press(&page, "Continue").await?;
        assert_see(&page, "Step 2 of 3").await?;
        select(&page, "[name=plan]", "business").await?;
        set_checked(&page, "[name=terms]", true).await?;
        press(&page, "Continue").await?;
        assert_see_in(&page, "#price", "50 euros a month").await?;
        press(&page, "Create account").await?;
        assert_see(&page, "Welcome aboard, Noor!").await?;
        assert_url(&page, &app.url("/")).await?;
        click_link(&page, "Tasks").await?;
        assert_count(&page, "tr.task", 3).await?;
        click_link(&page, "Log in").await?;
        assert_see(&page, "Log in to Taskboard").await?;
        Ok(())
    })
}
