//! Notes stay in IndexedDB until the server has them.

use crate::support::*;

fn texts(server: &Server) -> Vec<String> {
    server.notes().iter().map(|note| note.text.clone()).collect()
}

#[laravel::test]
async fn a_note_goes_to_the_server_at_once(app: Application) {
    let server = server(&app);
    let page = installed(&app).await;

    page.fill("text", "A heron by the river")
        .press("Save note")
        .assert_see_in("#saved", "A heron by the river")
        .assert_see_nothing_in("#waiting")
        .assert_see_in("#outbox", "Every note is saved.")
        .await;
    assert_eq!(texts(&server), ["A heron by the river"]);
}

#[laravel::test]
async fn notes_wait_for_the_network_and_survive_a_reload(app: Application) {
    let server = server(&app);
    let page = installed(&app).await;

    page.offline()
        .fill("text", "First")
        .press("Save note")
        .assert_see_in("#outbox", "1 waiting to be sent.")
        .fill("text", "Second")
        .press("Save note")
        .assert_see_in("#outbox", "2 waiting to be sent.")
        .await;

    // The page that the reload replaces can still reach the server, which the next test shows, so take it down too.
    server.go_down();
    page.refresh().assert_count("#waiting li", 2).await;
    assert!(server.notes().is_empty());
    server.come_back();

    // The browser tells the page that it's back, and the page sends its notes.
    page.online()
        .assert_see_in("#outbox", "Every note is saved.")
        .assert_count("#saved li", 2)
        .await;
    let mut saved = texts(&server);
    saved.sort();
    assert_eq!(saved, ["First", "Second"]);
}

/// Chrome tells the old page that it's online while a reload replaces it, and lets its requests out.
#[laravel::test]
#[ignore = "framework bug: a page that a reload replaces while offline can still reach the application; see README"]
async fn a_page_that_reloads_offline_sends_nothing(app: Application) {
    let server = server(&app);
    let page = installed(&app).await;

    page.offline()
        .execute(
            "const headers = { 'content-type': 'application/json', 'x-csrf-token': document.querySelector('meta[name=csrf-token]').content };
            addEventListener('online', () => fetch('/api/notes', { method: 'POST', headers, body: JSON.stringify({ id: '1', text: 'Escaped' }) }))",
        )
        .refresh()
        .assert_see("Ready to work offline.")
        .assert_script("navigator.onLine", false)
        .await;
    assert!(texts(&server).is_empty(), "the server has {:?}", texts(&server));
}

/// The script reads what the page keeps in IndexedDB, through a promise.
#[laravel::test]
async fn a_test_reads_indexed_db(app: Application) {
    server(&app);
    let page = installed(&app).await;

    page.offline().fill("text", "Offline").press("Save note").assert_see_in("#waiting", "Offline").await;
    let waiting: Vec<Note> = page.script("outbox('readonly', (store) => store.getAll())").await;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].text, "Offline");
}

#[laravel::test]
async fn notes_that_wait_stay_with_their_person(app: Application) {
    let server = server(&app);
    let ada = installed(&app).await;
    let grace = installed(&app).await;

    server.go_down();
    ada.fill("text", "Only Ada's").press("Save note").assert_see_in("#waiting", "Only Ada's").await;
    grace.refresh().assert_see_in("#outbox", "Every note is saved.").assert_see_nothing_in("#waiting").await;

    server.come_back();
    ada.press("Send again").assert_see_in("#saved", "Only Ada's").await;
    grace.refresh().assert_see_in("#saved", "Only Ada's").await;
}
