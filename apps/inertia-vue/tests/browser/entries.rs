//! Writing an entry with `useForm`: validation errors from the server, `v-model` on each kind of
//! field, a remembered draft, an upload with progress, and the entry it makes.

use crate::support::*;

#[laravel::test]
async fn saving_a_title_alone_makes_an_entry(app: Application) {
    let journal = journal(&app);
    let page = mark(app.visit("/entries/create").await).await;

    page.fill("title", "Quiet morning")
        .press("Save entry")
        .assert_path_is("/entries/46")
        .assert_see_in("#toast", "Saved “Quiet morning”.")
        .assert_see_in(":is(h1)", "Quiet morning")
        .assert_see_in("#mood", "calm")
        .assert_see_in("#tags", "none")
        .assert_see_in("#rating", "3 of 5")
        .assert_see_in("#attachment", "none")
        .assert_same_document()
        .await;
    assert_eq!(journal.state().entries.len(), 46);
}

#[laravel::test]
async fn a_saved_entry_counts_on_the_list(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "One more")
        .press("Save entry")
        .assert_path_is("/entries/46")
        .click("Entries")
        .assert_see_in("#total", "46 entries")
        .await;
}

async fn moods(app: Application, mood: &str) {
    app.visit("/entries/create")
        .await
        .fill("title", "Feeling it")
        .select("mood", mood)
        .press("Save entry")
        .assert_see_in("#mood", mood)
        .await;
}

cases!(moods {
    a_calm_mood_is_saved: ("calm"),
    a_happy_mood_is_saved: ("happy"),
    a_tired_mood_is_saved: ("tired"),
    a_curious_mood_is_saved: ("curious"),
});

#[laravel::test]
async fn a_mood_the_server_doesnt_know_is_rejected(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "Bad mood")
        .select("mood", "grumpy")
        .press("Save entry")
        .assert_see_in("#mood-error", "The selected mood is invalid.")
        .assert_path_is("/entries/create")
        .assert_value("mood", "grumpy")
        .await;
}

async fn tags(app: Application, checks: &[&str], shown: &str) {
    let mut page = app.visit("/entries/create").await.fill("title", "Tagged").await;
    for tag in checks {
        page = page.check(tag).await;
    }

    page.assert_see_in("#tag-count", &format!("{} tags", checks.len()))
        .press("Save entry")
        .assert_see_in("#tags", shown)
        .await;
}

cases!(tags {
    no_tags_save_as_none: (&[], "none"),
    one_tag_is_saved: (&["Outdoors"], "outdoors"),
    two_tags_save_in_the_order_checked: (&["People", "Morning"], "people, morning"),
    every_tag_is_saved: (&["Morning", "Outdoors", "People"], "morning, outdoors, people"),
});

#[laravel::test]
async fn unchecking_a_tag_leaves_it_out(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "Changed my mind")
        .check("Morning")
        .check("People")
        .uncheck("Morning")
        .assert_see_in("#tag-count", "1 tags")
        .press("Save entry")
        .assert_see_in("#tags", "people")
        .await;
}

async fn ratings(app: Application, rating: &str, outcome: Result<&str, &str>) {
    let page = app.visit("/entries/create").await.fill("title", "Rated").fill("rating", rating).await;
    let page = if rating.is_empty() { page } else { page.assert_see_in("#rating-type", "number").await };
    let page = page.press("Save entry").await;

    match outcome {
        Ok(shown) => page.assert_see_in("#rating", shown).await,
        Err(error) => page.assert_see_in("#rating-error", error).assert_path_is("/entries/create").await,
    };
}

cases!(ratings {
    the_lowest_rating_is_saved: ("1", Ok("1 of 5")),
    the_highest_rating_is_saved: ("5", Ok("5 of 5")),
    a_rating_of_zero_is_rejected: ("0", Err("between 1 and 5")),
    a_rating_of_six_is_rejected: ("6", Err("between 1 and 5")),
    an_empty_rating_is_rejected: ("", Err("The rating field is required.")),
});

async fn titles(app: Application, title: &str, error: &str) {
    let journal = journal(&app);
    let page = mark(app.visit("/entries/create").await).await;

    page.fill("title", title)
        .press("Save entry")
        .assert_see_in("#title-error", error)
        .assert_path_is("/entries/create")
        .assert_value("title", title)
        .assert_same_document()
        .await;
    assert_eq!(journal.state().entries.len(), 45);
}

cases!(titles {
    an_empty_title_is_rejected: ("", "The title field is required."),
    a_short_title_is_rejected: ("ab", "must be at least 3 characters"),
    a_long_title_is_rejected: (&"t".repeat(61), "greater than 60 characters"),
});

#[laravel::test]
async fn typing_clears_the_title_error(app: Application) {
    app.visit("/entries/create")
        .await
        .press("Save entry")
        .assert_see_in("#title-error", "required")
        .type_slowly("title", "a")
        .assert_not_present("#title-error")
        .await;
}

#[laravel::test]
async fn long_notes_are_rejected(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "Wordy")
        .fill("body", &"n".repeat(501))
        .press("Save entry")
        .assert_see_in("#body-error", "greater than 500 characters")
        .await;
}

#[laravel::test]
async fn notes_are_saved(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "Notes")
        .fill("body", "Saw a heron by the river.")
        .press("Save entry")
        .assert_see_in("#body", "Saw a heron by the river.")
        .await;
}

async fn attaches(app: Application, test: &str, name: &str, size: usize, outcome: Result<(), &str>) {
    let file = fixture(test, name, size);
    let page = app.visit("/entries/create").await.fill("title", "With a file").attach("attachment", file).press("Save entry").await;

    match outcome {
        Ok(()) => page.assert_see_in("#attachment", &format!("{name} ({size} bytes)")).await,
        Err(error) => page.assert_see_in("#attachment-error", error).assert_path_is("/entries/create").await,
    };
}

cases!(attaches {
    a_text_file_is_attached: ("text", "notes.txt", 12, Ok(())),
    a_csv_file_is_attached: ("csv", "counts.csv", 30, Ok(())),
    a_markdown_file_is_attached: ("markdown", "draft.md", 5, Ok(())),
    a_file_of_exactly_64_kilobytes_is_attached: ("limit", "big.txt", 64 * 1024, Ok(())),
    a_file_over_64_kilobytes_is_rejected: ("over", "huge.txt", 64 * 1024 + 1, Err("64 kilobytes")),
    an_image_is_rejected: ("image", "photo.png", 10, Err("must have one of the following extensions: txt, csv, md")),
});

#[laravel::test]
async fn an_upload_shows_its_progress_while_the_server_works(app: Application) {
    let journal = journal(&app);
    journal.state().save_delay = 1000;
    let file = fixture("progress", "field.txt", 60 * 1024);

    app.visit("/entries/create")
        .await
        .fill("title", "Uploading")
        .attach("attachment", file)
        .press("Save entry")
        .assert_attribute("#progress", "value", "100")
        .assert_see_in("#save", "Saving…")
        .assert_button_disabled("#save")
        .assert_path_is("/entries/46")
        .assert_see_in("#attachment", "field.txt (61440 bytes)")
        .await;
}

#[laravel::test]
async fn saving_shows_that_its_busy(app: Application) {
    let journal = journal(&app);
    journal.state().save_delay = 1000;

    app.visit("/entries/create")
        .await
        .fill("title", "Patience")
        .press("Save entry")
        .assert_see_in("#save", "Saving…")
        .assert_button_disabled("#save")
        .assert_path_is("/entries/46")
        .await;
}

#[laravel::test]
async fn the_form_knows_when_its_changed(app: Application) {
    app.visit("/entries/create")
        .await
        .assert_not_present("#dirty")
        .fill("title", "Changed")
        .assert_see_in("#dirty", "Unsaved changes")
        .clear("title")
        .assert_not_present("#dirty")
        .await;
}

#[laravel::test]
async fn discarding_resets_the_draft_and_its_errors(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "ab")
        .select("mood", "happy")
        .check("People")
        .press("Save entry")
        .assert_see_in("#title-error", "at least 3")
        .press("Discard draft")
        .assert_value("title", "")
        .assert_value("mood", "calm")
        .assert_not_checked("[name=tags][value=people]")
        .assert_not_present("#title-error")
        .assert_not_present("#dirty")
        .await;
}

#[laravel::test]
async fn the_draft_comes_back_after_going_back(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "Half written")
        .select("mood", "curious")
        .check("Outdoors")
        .click("Settings")
        .assert_path_is("/settings")
        .back()
        .assert_path_is("/entries/create")
        .assert_value("title", "Half written")
        .assert_value("mood", "curious")
        .assert_checked("[name=tags][value=outdoors]")
        .await;
}

#[laravel::test]
async fn a_new_visit_to_the_form_starts_empty(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "Abandoned")
        .click("Settings")
        .click("New entry")
        .assert_value("title", "")
        .await;
}

#[laravel::test]
async fn errors_come_back_with_the_draft(app: Application) {
    app.visit("/entries/create")
        .await
        .fill("title", "ab")
        .press("Save entry")
        .assert_see_in("#title-error", "at least 3")
        .click("Live")
        .back()
        .assert_value("title", "ab")
        .assert_see_in("#title-error", "at least 3")
        .await;
}

async fn neighbours(app: Application, id: u32, previous: bool, next: bool) {
    let page = app.visit(&format!("/entries/{id}")).await;
    let page = if previous { page.assert_present("#previous").await } else { page.assert_not_present("#previous").await };
    if next { page.assert_present("#next").await } else { page.assert_not_present("#next").await };
}

cases!(neighbours {
    the_first_entry_has_only_a_next: (1, false, true),
    a_middle_entry_has_both: (20, true, true),
    the_last_entry_has_only_a_previous: (45, true, false),
});

#[laravel::test]
async fn next_and_previous_walk_the_entries(app: Application) {
    let page = mark(app.visit("/entries/1").await).await;

    page.click("Next entry")
        .assert_path_is("/entries/2")
        .click("Next entry")
        .assert_path_is("/entries/3")
        .click("Previous entry")
        .assert_path_is("/entries/2")
        .assert_see_in(":is(h1)", "Entry 2")
        .assert_same_document()
        .await;
}

#[laravel::test]
async fn a_missing_entry_is_not_found(app: Application) {
    app.visit("/entries/99").await.assert_see("404").await;
}
