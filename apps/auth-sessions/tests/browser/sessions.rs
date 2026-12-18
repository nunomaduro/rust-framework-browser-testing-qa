use crate::support::*;

#[laravel::test]
async fn a_flashed_message_shows_once(app: Application) {
    app.visit("/flash")
        .await
        .assert_path_is("/")
        .assert_see_in("[role=status]", "This message shows once.")
        .refresh()
        .assert_dont_see("This message shows once.")
        .assert_not_present("[role=status]")
        .await;
}

#[laravel::test]
async fn a_flashed_message_is_gone_after_navigating(app: Application) {
    app.visit("/flash")
        .await
        .assert_see("This message shows once.")
        .click("Notes")
        .assert_dont_see("This message shows once.")
        .click("Home")
        .assert_dont_see("This message shows once.")
        .await;
}

/// The dashboard counts the visits of this session: each refresh adds one.
async fn counts_visits(app: Application, refreshes: usize) {
    let taylor = user("Taylor", "taylor@example.com").await;
    let mut page = app.visit("/dashboard").acting_as(&taylor).await.assert_see("Visits this session: 1").await;

    for _ in 0..refreshes {
        page = page.refresh().await;
    }

    page.assert_see_in("#visits", &format!("Visits this session: {}", refreshes + 1)).await;
}

cases!(counts_visits {
    the_first_visit_counts_one: (0),
    one_refresh_counts_two: (1),
    two_refreshes_count_three: (2),
    three_refreshes_count_four: (3),
    five_refreshes_count_six: (5),
    eight_refreshes_count_nine: (8),
});

#[laravel::test]
async fn the_visit_count_survives_other_pages(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/dashboard")
        .acting_as(&taylor)
        .await
        .click("Profile")
        .click("Dashboard")
        .click("Password")
        .click("Dashboard")
        .assert_see("Visits this session: 3")
        .await;
}

#[laravel::test]
async fn signing_out_and_in_again_starts_a_new_count(app: Application) {
    user("Taylor", "taylor@example.com").await;

    sign_in_from(&app, "/login", "taylor@example.com", "password")
        .await
        .refresh()
        .assert_see("Visits this session: 2")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Visits this session: 1")
        .await;
}

#[laravel::test]
async fn each_test_starts_with_a_fresh_session(app: Application) {
    app.visit("/notes")
        .await
        .assert_see("0 notes in this session")
        .assert_count("#notes li", 0)
        .await;
}

async fn adds_notes(app: Application, notes: &[&str]) {
    let mut page = app.visit("/notes").await;

    for note in notes {
        page = page.fill("note", note).press("Add note").assert_see("Note added.").await;
    }

    page = page
        .assert_see(&format!("{} notes in this session", notes.len()))
        .assert_count("#notes li", notes.len())
        .await;
    for note in notes {
        page = page.assert_see_in("#notes", note).await;
    }
}

cases!(adds_notes {
    adding_one_note: (&["Buy milk"]),
    adding_two_notes: (&["Buy milk", "Walk the dog"]),
    adding_three_notes: (&["One", "Two", "Three"]),
    adding_five_notes: (&["a1", "b2", "c3", "d4", "e5"]),
    adding_a_note_with_markup: (&["<em>not emphasized</em>"]),
    adding_a_note_with_unicode: (&["Café ☕ 東京"]),
    adding_the_same_note_twice: (&["Repeat", "Repeat"]),
});

#[laravel::test]
async fn notes_keep_their_order(app: Application) {
    let page = app
        .visit("/notes")
        .await
        .fill("note", "first")
        .press("Add note")
        .fill("note", "second")
        .press("Add note")
        .fill("note", "third")
        .press("Add note")
        .await;

    assert_eq!(page.text("#notes li:first-child").await, "first");
    assert_eq!(page.text("#notes li:last-child").await, "third");
}

#[laravel::test]
async fn notes_survive_navigation_and_reloads(app: Application) {
    app.visit("/notes")
        .await
        .fill("note", "Keep me")
        .press("Add note")
        .click("Home")
        .click("Notes")
        .assert_see_in("#notes", "Keep me")
        .refresh()
        .assert_see_in("#notes", "Keep me")
        .await;
}

#[laravel::test]
async fn clearing_notes_empties_the_list(app: Application) {
    app.visit("/notes")
        .await
        .fill("note", "One")
        .press("Add note")
        .fill("note", "Two")
        .press("Add note")
        .assert_count("#notes li", 2)
        .press("Clear notes")
        .assert_see("Notes cleared.")
        .assert_count("#notes li", 0)
        .assert_see("0 notes in this session")
        .await;
}

async fn note_is_rejected(app: Application, note: &str, message: &str) {
    app.visit("/notes")
        .await
        .fill("note", note)
        .press("Add note")
        .assert_see_in("#note-error", message)
        .assert_count("#notes li", 0)
        .await;
}

cases!(note_is_rejected {
    an_empty_note_is_rejected: ("", "The note field is required."),
    a_whitespace_note_is_rejected: ("    ", "The note field is required."),
    a_note_over_forty_characters_is_rejected: ("This note is a good deal longer than forty characters", "must not be greater than 40 characters"),
});

#[laravel::test]
async fn notes_survive_signing_in(app: Application) {
    user("Taylor", "taylor@example.com").await;

    app.visit("/notes")
        .await
        .fill("note", "Before login")
        .press("Add note")
        .navigate("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .navigate("/notes")
        .assert_see_in("#notes", "Before login")
        .await;
}

#[laravel::test]
async fn signing_out_forgets_the_notes(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/notes")
        .acting_as(&taylor)
        .await
        .fill("note", "Private")
        .press("Add note")
        .press("Sign out")
        .navigate("/notes")
        .assert_count("#notes li", 0)
        .await;
}
