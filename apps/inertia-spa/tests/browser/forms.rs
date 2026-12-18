use crate::support::*;

#[laravel::test]
async fn the_form_starts_empty(app: Application) {
    app.visit("/tasks/create")
        .await
        .assert_value("title", "")
        .assert_selected("priority", "normal")
        .assert_see_in("#preview", "Preview: (untitled)")
        .assert_button_enabled("Create task")
        .await;
}

#[laravel::test]
async fn the_preview_follows_the_title(app: Application) {
    app.visit("/tasks/create")
        .await
        .type_slowly("title", "Ship")
        .assert_see_in("#preview", "Preview: Ship")
        .fill("title", "Ship it")
        .assert_see_in("#preview", "Preview: Ship it")
        .await;
}

/// A valid task lands on the list with a toast, in the same document.
async fn creates(app: Application, title: &str, priority: &str) {
    let page = mark(app.visit("/tasks/create").await).await;

    page.fill("title", title)
        .select("priority", priority)
        .press("Create task")
        .assert_path_is("/tasks")
        .assert_see_in("[role=status]", &format!("Created “{title}”."))
        .assert_see_in("#count", "4 tasks")
        .assert_see_in("@task-4", title)
        .assert_see_in("@task-4", priority)
        .assert_same_document()
        .await;
}

cases!(creates {
    creating_a_low_priority_task: ("Sweep the floor", "low"),
    creating_a_normal_priority_task: ("Answer email", "normal"),
    creating_a_high_priority_task: ("Fix production", "high"),
    creating_a_three_letter_task: ("Nap", "low"),
    creating_a_sixty_letter_task: (&"t".repeat(60), "normal"),
    creating_a_task_with_unicode: ("Café ☕ 東京", "normal"),
    creating_a_task_with_markup: ("<b>not bold</b>", "normal"),
    creating_a_task_with_digits: ("Pay 3 bills", "high"),
    creating_a_task_with_quotes: ("Say \"hi\"", "low"),
    creating_a_task_with_an_apostrophe: ("Call Mom's office", "normal"),
});

#[laravel::test]
async fn a_new_task_has_its_notes(app: Application) {
    app.visit("/tasks/create")
        .await
        .fill("title", "With notes")
        .fill("notes", "Remember the milk")
        .press("Create task")
        .assert_see("Created “With notes”.")
        .click("With notes")
        .assert_see_in("#notes", "Remember the milk")
        .assert_see_in("#state", "Open")
        .await;
}

/// An invalid task stays on the form with the error, keeping the input and the document.
async fn rejects(app: Application, title: &str, priority: &str, field: &str, message: &str) {
    let page = mark(app.visit("/tasks/create").await).await;

    page.fill("title", title)
        .select("priority", priority)
        .press("Create task")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_path_is("/tasks/create")
        .assert_value("title", title)
        .assert_selected("priority", priority)
        .assert_button_enabled("Create task")
        .assert_same_document()
        .await;
}

cases!(rejects {
    an_empty_title_is_rejected: ("", "normal", "title", "The title field is required."),
    a_two_letter_title_is_rejected: ("ab", "normal", "title", "at least 3 characters"),
    a_sixty_one_letter_title_is_rejected: (&"t".repeat(61), "normal", "title", "greater than 60 characters"),
    a_duplicate_title_is_rejected: ("Water the plants", "low", "title", "You already have a task with this title."),
    a_duplicate_title_in_another_case_is_rejected: ("WATER THE PLANTS", "low", "title", "You already have a task with this title."),
    a_one_letter_title_is_rejected: ("a", "high", "title", "at least 3 characters"),
    a_duplicate_with_another_priority_is_rejected: ("Write the release notes", "low", "title", "You already have a task with this title."),
    an_urgent_priority_is_rejected: ("Panic", "urgent", "priority", "The selected priority is invalid."),
});

#[laravel::test]
async fn long_notes_are_rejected(app: Application) {
    app.visit("/tasks/create")
        .await
        .fill("title", "Verbose")
        .fill("notes", &"n".repeat(201))
        .press("Create task")
        .assert_see_in("#notes-error", "greater than 200 characters")
        .await;
}

#[laravel::test]
async fn two_errors_show_together(app: Application) {
    app.visit("/tasks/create")
        .await
        .select("priority", "urgent")
        .press("Create task")
        .assert_present("#title-error")
        .assert_present("#priority-error")
        .assert_count(".error", 2)
        .await;
}

#[laravel::test]
async fn fixing_the_error_creates_the_task(app: Application) {
    app.visit("/tasks/create")
        .await
        .press("Create task")
        .assert_present("#title-error")
        .fill("title", "Fixed")
        .press("Create task")
        .assert_see("Created “Fixed”.")
        .assert_not_present("#title-error")
        .await;
}

#[laravel::test]
async fn clear_resets_the_form(app: Application) {
    app.visit("/tasks/create")
        .await
        .fill("title", "Something")
        .select("priority", "high")
        .fill("notes", "Some notes")
        .press("Clear")
        .assert_value("title", "")
        .assert_selected("priority", "normal")
        .assert_value("notes", "")
        .await;
}

#[laravel::test]
async fn pressing_enter_submits_the_form(app: Application) {
    app.visit("/tasks/create")
        .await
        .fill("title", "By keyboard")
        .keys("#title", "Enter")
        .assert_path_is("/tasks")
        .assert_see("Created “By keyboard”.")
        .await;
}

#[laravel::test]
async fn back_after_creating_returns_to_an_empty_form(app: Application) {
    app.visit("/tasks/create")
        .await
        .fill("title", "Then back")
        .press("Create task")
        .assert_path_is("/tasks")
        .back()
        .assert_path_is("/tasks/create")
        .await;
}

#[laravel::test]
async fn the_button_shows_saving_while_the_request_runs(app: Application) {
    let page = app.visit("/tasks/create").await.fill("title", "Slow network").await;
    // Hold every Inertia request for a moment, so the processing state is visible...
    page.script("() => { const send = XMLHttpRequest.prototype.send; XMLHttpRequest.prototype.send = function (...args) { setTimeout(() => send.apply(this, args), 600); }; const fetch = window.fetch; window.fetch = (...args) => new Promise((resolve) => setTimeout(() => resolve(fetch(...args)), 600)); }")
        .await;

    page.press("Create task")
        .assert_button_disabled("Saving…")
        .assert_see("Created “Slow network”.")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: `clear` empties a React-controlled input without React seeing the change; see README"]
async fn clear_empties_a_react_controlled_field(app: Application) {
    app.visit("/tasks/create")
        .await
        .fill("title", "Something")
        .assert_see_in("#preview", "Preview: Something")
        .clear("title")
        .assert_see_in("#preview", "Preview: (untitled)")
        .await;
}

#[laravel::test]
async fn replacing_a_react_controlled_field_updates_its_state(app: Application) {
    app.visit("/tasks/create")
        .await
        .fill("title", "First")
        .fill("title", "Second")
        .assert_see_in("#preview", "Preview: Second")
        .await;
}
