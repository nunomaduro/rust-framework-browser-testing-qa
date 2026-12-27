//! A page that polls the server for one prop, pauses and resumes, and stops when you leave.

use crate::support::*;

#[laravel::test]
async fn polling_shows_the_servers_count(app: Application) {
    let journal = app.swap(Journal::default());
    let page = app.visit("/live").assert_see_in("#visitors", "0 visitors").await;
    journal.state().visitors = 7;
    page.assert_see_in("#visitors", "7 visitors").await;
    journal.state().visitors = 12;

    page.assert_see_in("#visitors", "12 visitors").await;
}

#[laravel::test]
async fn polling_keeps_the_layout_and_the_document(app: Application) {
    let journal = app.swap(Journal::default());
    let page = app.visit("/live")
        .execute("window.marker = 'kept'")
        .type_in_slowly("scratch", "typing while polling")
        .await;
    journal.state().visitors = 3;

    page.assert_see_in("#visitors", "3 visitors")
        .assert_value("scratch", "typing while polling")
        .assert_script("window.layoutMounts", 1)
        .assert_script("window.marker", "kept")
        .assert_path_is("/live")
        .await;
}

#[laravel::test]
async fn pausing_stops_the_updates_until_resumed(app: Application) {
    let journal = app.swap(Journal::default());
    let page = app.visit("/live")
        .press("Pause updates")
        .assert_see_in("#toggle-polling", "Resume updates")
        .await;
    journal.state().visitors = 9;

    // Wait, so that a poll that would change the count has had the time to.
    tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
    page.assert_see_in("#visitors", "0 visitors").press("Resume updates").assert_see_in("#visitors", "9 visitors").await;
}

#[laravel::test]
async fn leaving_the_page_stops_polling(app: Application) {
    let journal = app.swap(Journal::default());
    // The visit runs here, so that the page polls while the test waits.
    let page = app.visit("/live").await;
    tokio::time::sleep(std::time::Duration::from_millis(700)).await;
    assert!(journal.state().polls > 1, "the page should have polled");
    page.click("Entries").assert_path_is("/").await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let before = journal.state().polls;

    tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
    assert_eq!(journal.state().polls, before);
}
