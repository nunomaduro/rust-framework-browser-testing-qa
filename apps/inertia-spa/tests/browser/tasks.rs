use crate::support::*;

#[laravel::test]
async fn the_list_shows_the_seeded_tasks(app: Application) {
    app.visit("/tasks")
        .await
        .assert_see_in("#count", "3 tasks")
        .assert_count("#tasks li", 3)
        .assert_count("#tasks li.done", 1)
        .assert_see_in("@task-1", "Write the release notes")
        .assert_see_in("@task-1", "high")
        .assert_see_in("@task-3", "Reopen")
        .assert_see_in("@task-1", "Complete")
        .await;
}

/// Typing in the search box filters the list after a pause, without leaving the field.
async fn searches(app: Application, typed: &str, count: usize) {
    let page = mark(app.visit("/tasks").await).await;

    page.type_slowly("search", typed)
        .assert_see_in("#count", &format!("{count} tasks"))
        .assert_query_string_has("search", typed)
        .assert_focused("#search")
        .assert_value("search", typed)
        .assert_same_document()
        .await;
}

cases!(searches {
    searching_one_word: ("plants", 1),
    searching_ignores_case: ("REVIEW", 1),
    searching_a_letter: ("e", 3),
    searching_two_words: ("the p", 2),
    searching_with_no_match: ("zzz", 0),
    searching_a_shared_word: ("the", 3),
    searching_pull: ("pull", 1),
    searching_notes: ("notes", 1),
    searching_water: ("water", 1),
    searching_two_whole_words: ("release notes", 1),
    searching_part_of_a_word: ("plant", 1),
});

#[laravel::test]
async fn a_search_with_no_match_says_so(app: Application) {
    app.visit("/tasks")
        .await
        .fill("search", "nothing like this")
        .assert_see("Nothing to do.")
        .assert_count("#tasks li", 0)
        .await;
}

#[laravel::test]
#[ignore = "framework bug: `clear` empties a React-controlled input without React seeing the change; see README"]
async fn clearing_the_search_shows_every_task(app: Application) {
    app.visit("/tasks?search=plants")
        .await
        .assert_see_in("#count", "1 tasks")
        .assert_value("search", "plants")
        .clear("search")
        .assert_see_in("#count", "3 tasks")
        .assert_query_string_missing("search")
        .await;
}

#[laravel::test]
async fn the_search_replaces_the_history_entry(app: Application) {
    app.visit("/")
        .await
        .click("Tasks")
        .type_slowly("search", "water")
        .assert_see_in("#count", "1 tasks")
        .back()
        .assert_path_is("/")
        .await;
}

async fn filters_status(app: Application, status: &str, count: usize) {
    let page = mark(app.visit("/tasks").await).await;

    page.select("status", status)
        .assert_see_in("#count", &format!("{count} tasks"))
        .assert_query_string_has("status", status)
        .assert_selected("status", status)
        .assert_same_document()
        .await;
}

cases!(filters_status {
    filtering_open_tasks: ("open", 2),
    filtering_done_tasks: ("done", 1),
});

#[laravel::test]
async fn search_and_status_combine(app: Application) {
    app.visit("/tasks?status=open")
        .await
        .fill("search", "write")
        .assert_see_in("#count", "1 tasks")
        .assert_query_string_has("status", "open")
        .assert_query_string_has("search", "write")
        .await;
}

#[laravel::test]
async fn back_undoes_a_status_filter(app: Application) {
    app.visit("/tasks")
        .await
        .select("status", "done")
        .assert_see_in("#count", "1 tasks")
        .back()
        .assert_query_string_missing("status")
        .assert_see_in("#count", "3 tasks")
        .await;
}

#[laravel::test]
async fn an_unknown_status_in_the_url_shows_every_task(app: Application) {
    app.visit("/tasks?status=archived").await.assert_see_in("#count", "3 tasks").await;
}

/// Completing or reopening a task flips it and flashes a toast, on the same page.
async fn toggles(app: Application, id: usize, button: &str, toast: &str, class: &str) {
    let page = mark(app.visit("/tasks").await).await;

    page.click(&format!("[data-test=task-{id}] button:first-of-type"))
        .assert_see_in("[role=status]", toast)
        .assert_path_is("/tasks")
        .assert_present(&format!("li.{class}[data-test=task-{id}]"))
        .assert_see_in(&format!("@task-{id}"), button)
        .assert_same_document()
        .await;
}

cases!(toggles {
    completing_the_first_task: (1, "Reopen", "Completed “Write the release notes”.", "done"),
    completing_the_second_task: (2, "Reopen", "Completed “Review the pull request”.", "done"),
    reopening_the_third_task: (3, "Complete", "Reopened “Water the plants”.", "open"),
});

/// Toggling a task twice brings it back, with a toast for each change.
async fn toggles_back(app: Application, id: usize, class: &str, toast: &str) {
    let button = format!("[data-test=task-{id}] button:first-of-type");
    app.visit("/tasks")
        .await
        .click(&button)
        .assert_not_present(&format!("li.{class}[data-test=task-{id}]"))
        .click(&button)
        .assert_see_in("[role=status]", toast)
        .assert_present(&format!("li.{class}[data-test=task-{id}]"))
        .await;
}

cases!(toggles_back {
    the_first_task_toggles_back: (1, "open", "Reopened “Write the release notes”."),
    the_second_task_toggles_back: (2, "open", "Reopened “Review the pull request”."),
    the_third_task_toggles_back: (3, "done", "Completed “Water the plants”."),
});

/// Confirming a delete removes only that task.
async fn deletes(app: Application, id: usize, title: &str) {
    let page = app.visit("/tasks").await;
    answer_confirm(&page, true).await;

    page.click(&format!("@delete-{id}"))
        .assert_see_in("[role=status]", &format!("Deleted “{title}”."))
        .assert_count("#tasks li", 2)
        .assert_not_present(&format!("[data-test=task-{id}]"))
        .await;
}

cases!(deletes {
    deleting_the_first_task: (1, "Write the release notes"),
    deleting_the_second_task: (2, "Review the pull request"),
    deleting_the_third_task: (3, "Water the plants"),
});

#[laravel::test]
async fn completing_every_task_updates_the_home_summary(app: Application) {
    app.visit("/tasks")
        .await
        .click("[data-test=task-1] button:first-of-type")
        .assert_see("Completed “Write the release notes”.")
        .click("[data-test=task-2] button:first-of-type")
        .assert_see("Completed “Review the pull request”.")
        .click("Home")
        .assert_see_in("#summary", "0 open, 3 done")
        .await;
}

#[laravel::test]
async fn toggling_keeps_the_filter(app: Application) {
    app.visit("/tasks?status=open")
        .await
        .assert_see_in("#count", "2 tasks")
        .click("[data-test=task-1] button:first-of-type")
        .assert_see("Completed")
        .assert_query_string_has("status", "open")
        .assert_see_in("#count", "1 tasks")
        .await;
}

#[laravel::test]
async fn confirming_a_delete_removes_the_task(app: Application) {
    let page = mark(app.visit("/tasks").await).await;
    answer_confirm(&page, true).await;

    page.click("@delete-2")
        .assert_see_in("[role=status]", "Deleted “Review the pull request”.")
        .assert_count("#tasks li", 2)
        .assert_dont_see_in("#tasks", "Review the pull request")
        .assert_script("window.confirms", 1)
        .assert_same_document()
        .await;
}

#[laravel::test]
async fn cancelling_a_delete_keeps_the_task(app: Application) {
    let page = app.visit("/tasks").await;
    answer_confirm(&page, false).await;

    page.click("@delete-2")
        .assert_script("window.confirms", 1)
        .assert_count("#tasks li", 3)
        .assert_not_present("[role=status]")
        .await;
}

#[laravel::test]
async fn deleting_every_task_empties_the_list(app: Application) {
    let page = app.visit("/tasks").await;
    answer_confirm(&page, true).await;

    page.click("@delete-1")
        .assert_count("#tasks li", 2)
        .click("@delete-2")
        .assert_count("#tasks li", 1)
        .click("@delete-3")
        .assert_see("Nothing to do.")
        .assert_script("window.confirms", 3)
        .await;
}

#[laravel::test]
async fn a_deleted_task_is_not_found(app: Application) {
    let page = app.visit("/tasks").await;
    answer_confirm(&page, true).await;

    page.click("@delete-1")
        .assert_count("#tasks li", 2)
        .navigate("/tasks/1")
        .assert_see_in("#status", "404")
        .await;
}

#[laravel::test]
async fn the_toast_goes_away_on_the_next_visit(app: Application) {
    app.visit("/tasks")
        .await
        .click("[data-test=task-1] button:first-of-type")
        .assert_visible("[role=status]")
        .click("About")
        .assert_not_present("[role=status]")
        .await;
}

#[laravel::test]
async fn the_toast_does_not_come_back_with_the_back_button(app: Application) {
    app.visit("/tasks")
        .await
        .click("[data-test=task-1] button:first-of-type")
        .assert_visible("[role=status]")
        .click("About")
        .back()
        .assert_path_is("/tasks")
        .assert_not_present("[role=status]")
        .await;
}

