//! The service worker answers when the server doesn't.

use crate::support::*;

#[laravel::test]
async fn a_cached_page_opens_without_the_server(app: Application) {
    let server = server(&app);
    let page = installed(&app).await;

    server.go_down();
    page.refresh()
        .assert_title("Field notes")
        .assert_see("Ready to work offline.")
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
async fn any_other_page_shows_the_offline_page_under_its_own_url(app: Application) {
    let server = server(&app);
    let page = installed(&app).await;

    server.go_down();
    page.click("About")
        .assert_see("You're offline")
        .assert_title("Offline")
        .assert_path_is("/about")
        .await;

    server.come_back();
    page.press("Try again").assert_path_is("/about").assert_see("The server runs version 1.").await;
}

#[laravel::test]
async fn the_history_works_while_the_server_is_away(app: Application) {
    let server = server(&app);
    let page = installed(&app).await;
    page.click("About").assert_title("About").await;

    server.go_down();
    page.back()
        .assert_path_is("/")
        .assert_title("Field notes")
        .navigate("/gallery")
        .assert_see("You're offline")
        .back()
        .assert_path_is("/")
        .forward()
        .assert_path_is("/gallery")
        .assert_see("You're offline")
        .await;
}

/// The worker passes the server's own answer on, so a missing page isn't an offline one.
#[laravel::test]
async fn a_missing_page_is_still_missing(app: Application) {
    server(&app);
    let page = installed(&app).await;

    page.navigate("/nowhere").assert_title_contains("404").await;
}

#[laravel::test]
async fn a_new_person_has_no_worker_yet(app: Application) {
    let server = server(&app);
    let _installed = installed(&app).await;

    server.go_down();
    app.visit("/").assert_see("The server can't be reached.").await;
}

#[laravel::test]
async fn a_second_tab_shares_the_worker(app: Application) {
    let server = server(&app);
    let page = installed(&app).await;

    server.go_down();
    page.execute("void window.open('/about')")
        .assert_tab_count(2)
        .assert_see("You're offline")
        .switch_to_tab(0)
        .assert_see("Field notes")
        .await;
}
