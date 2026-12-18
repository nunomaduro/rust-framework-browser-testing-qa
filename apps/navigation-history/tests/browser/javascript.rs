use crate::support::*;

#[laravel::test]
async fn the_gallery_starts_on_the_first_photo(app: Application) {
    app.visit("/gallery")
        .await
        .assert_see_in("#caption", "Lisbon")
        .assert_see_in("#position", "1 of 4")
        .assert_title("Lisbon - Gallery")
        .assert_button_disabled("Previous photo")
        .assert_button_enabled("Next photo")
        .assert_query_string_missing("photo")
        .await;
}

/// A photo in the query string opens on that photo; a bad one falls back to the first.
async fn opens(app: Application, url: &str, caption: &str) {
    app.visit(url).await.assert_see_in("#caption", caption).await;
}

cases!(opens {
    photo_two: ("/gallery?photo=2", "Porto"),
    photo_four: ("/gallery?photo=4", "Madeira"),
    photo_nine_falls_back: ("/gallery?photo=9", "Lisbon"),
    photo_zero_falls_back: ("/gallery?photo=0", "Lisbon"),
    a_word_falls_back: ("/gallery?photo=two", "Lisbon"),
});

#[laravel::test]
async fn next_pushes_a_history_entry(app: Application) {
    app.visit("/gallery")
        .await
        .press("Next photo")
        .assert_query_string_has("photo", "2")
        .assert_see_in("#caption", "Porto")
        .assert_title("Porto - Gallery")
        .press("Next photo")
        .assert_query_string_has("photo", "3")
        .back()
        .assert_query_string_has("photo", "2")
        .assert_see_in("#caption", "Porto")
        .back()
        .assert_query_string_missing("photo")
        .assert_see_in("#caption", "Lisbon")
        .assert_path_is("/gallery")
        .forward()
        .assert_see_in("#caption", "Porto")
        .await;
}

#[laravel::test]
async fn the_last_photo_disables_next(app: Application) {
    app.visit("/gallery?photo=3")
        .await
        .press("Next photo")
        .assert_see_in("#position", "4 of 4")
        .assert_button_disabled("Next photo")
        .assert_button_enabled("Previous photo")
        .await;
}

#[laravel::test]
async fn jumping_replaces_the_entry(app: Application) {
    app.visit("/gallery")
        .await
        .press("Next photo")
        .press("Next photo")
        .press("Jump to first")
        .assert_query_string_has("photo", "1")
        .assert_see_in("#caption", "Lisbon")
        .back()
        .assert_query_string_has("photo", "2")
        .assert_see_in("#caption", "Porto")
        .await;
}

#[laravel::test]
async fn a_pushed_url_survives_a_refresh(app: Application) {
    app.visit("/gallery")
        .await
        .press("Next photo")
        .press("Next photo")
        .refresh()
        .assert_query_string_has("photo", "3")
        .assert_see_in("#caption", "Sintra")
        .await;
}

#[laravel::test]
async fn back_from_the_gallery_leaves_it(app: Application) {
    app.visit("/docs/intro")
        .await
        .click("Gallery")
        .press("Next photo")
        .back()
        .back()
        .assert_path_is("/docs/intro")
        .await;
}

#[laravel::test]
async fn the_inbox_opens_received_mail(app: Application) {
    app.visit("/inbox")
        .await
        .assert_see_in("#folder", "Received")
        .assert_present("#folders a[aria-current][href='#/inbox']")
        .assert_see_in("#changes", "0")
        .await;
}

/// A folder in the fragment opens that folder without a hash change.
async fn folder(app: Application, fragment: &str, name: &str) {
    app.visit(&format!("/inbox#{fragment}"))
        .await
        .assert_see_in("#folder", name)
        .assert_fragment_is(fragment)
        .assert_see_in("#changes", "0")
        .await;
}

cases!(folder {
    the_received_folder: ("/inbox", "Received"),
    the_sent_folder: ("/sent", "Sent mail"),
    the_drafts_folder: ("/drafts", "Drafts"),
    an_unknown_folder: ("/spam", "Received"),
});

#[laravel::test]
async fn switching_folders_changes_the_hash(app: Application) {
    app.visit("/inbox")
        .await
        .click("#folders a[href='#/sent']")
        .assert_fragment_is("/sent")
        .assert_see_in("#folder", "Sent mail")
        .assert_present("#folders a[aria-current][href='#/sent']")
        .assert_not_present("#folders a[aria-current][href='#/inbox']")
        .click("#folders a[href='#/drafts']")
        .assert_see_in("#changes", "2")
        .back()
        .assert_fragment_is("/sent")
        .assert_see_in("#folder", "Sent mail")
        .assert_see_in("#changes", "3")
        .back()
        .assert_fragment_is("")
        .assert_see_in("#folder", "Received")
        .assert_path_is("/inbox")
        .await;
}

#[laravel::test]
async fn location_replace_leaves_no_entry(app: Application) {
    app.visit("/")
        .await
        .click("Bouncing page")
        .assert_path_is("/docs/install")
        .back()
        .assert_path_is("/")
        .await;
}

#[laravel::test]
async fn a_page_that_moves_from_a_timer(app: Application) {
    app.visit("/")
        .await
        .click("Page that moves later")
        .assert_path_is("/docs/usage")
        .assert_fragment_is("faq")
        .assert_title("Usage - Docs")
        .await;
}
