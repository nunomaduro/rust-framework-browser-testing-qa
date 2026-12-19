//! A page that polls the server for one prop, pauses and resumes, and stops when you leave.

use crate::support::*;

fn polls(journal: &Journal) -> u64 {
    journal.state().polls
}

#[laravel::test]
async fn polling_shows_the_servers_count(app: Application) {
    let journal = journal(&app);
    let page = app.visit("/live").await.assert_see_in("#visitors", "0 visitors").await;
    journal.state().visitors = 7;
    let page = page.assert_see_in("#visitors", "7 visitors").await;
    journal.state().visitors = 12;

    page.assert_see_in("#visitors", "12 visitors").await;
}

#[laravel::test]
async fn polling_keeps_the_layout_and_the_document(app: Application) {
    let journal = journal(&app);
    let page = mark(app.visit("/live").await).await.type_slowly("scratch", "typing while polling").await;
    journal.state().visitors = 3;

    page.assert_see_in("#visitors", "3 visitors")
        .assert_value("scratch", "typing while polling")
        .assert_layout_mounts(1)
        .assert_same_document()
        .assert_path_is("/live")
        .await;
}

#[laravel::test]
async fn pausing_stops_the_updates_until_resumed(app: Application) {
    let journal = journal(&app);
    let page = app.visit("/live").await.press("Pause updates").assert_see_in("#toggle-polling", "Resume updates").await;
    journal.state().visitors = 9;

    let page = pause(page, 1000).await.assert_see_in("#visitors", "0 visitors").await;
    page.press("Resume updates").assert_see_in("#visitors", "9 visitors").await;
}

#[laravel::test]
async fn leaving_the_page_stops_polling(app: Application) {
    let journal = journal(&app);
    let page = app.visit("/live").await;
    let page = pause(page, 700).await;
    assert!(polls(&journal) > 1, "the page should have polled");
    let page = page.click("Entries").assert_path_is("/").await;
    let page = pause(page, 300).await;
    let before = polls(&journal);

    pause(page, 1000).await;
    assert_eq!(polls(&journal), before);
}
