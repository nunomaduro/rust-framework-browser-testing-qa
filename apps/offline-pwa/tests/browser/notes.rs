//! Notes stay in IndexedDB until the server has them.

use crate::support::*;

#[laravel::test]
async fn a_note_goes_to_the_server_at_once(app: Application) {
    let server = app.swap(Server::default());
    let page = installed(&app).await;

    page.fill("text", "A heron by the river")
        .press("Save note")
        .assert_see_in("#saved", "A heron by the river")
        .assert_see_nothing_in("#waiting")
        .assert_see_in("#outbox", "Every note is saved.")
        .await;
    assert_eq!(server.notes().iter().map(|note| note.text.clone()).collect::<Vec<_>>(), ["A heron by the river"]);
}

#[laravel::test]
async fn notes_wait_for_the_network_and_survive_a_reload(app: Application) {
    let server = app.swap(Server::default());
    let page = installed(&app).await;

    page.offline()
        .fill("text", "First")
        .press("Save note")
        .assert_see_in("#outbox", "1 waiting to be sent.")
        .fill("text", "Second")
        .press("Save note")
        .assert_see_in("#outbox", "2 waiting to be sent.")
        .refresh()
        .assert_count("#waiting li", 2)
        .await;
    assert!(server.notes().is_empty());

    // The browser tells the page that it's back, and the page sends its notes.
    page.online()
        .assert_see_in("#outbox", "Every note is saved.")
        .assert_count("#saved li", 2)
        .await;
    let mut saved = server.notes().iter().map(|note| note.text.clone()).collect::<Vec<_>>();
    saved.sort();
    assert_eq!(saved, ["First", "Second"]);
}

/// Chrome tells the old page that it's online while a reload replaces it, but its requests stay offline.
#[laravel::test]
async fn a_page_that_reloads_offline_sends_nothing(app: Application) {
    let server = app.swap(Server::default());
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
    assert!(server.notes().iter().map(|note| note.text.clone()).collect::<Vec<_>>().is_empty(), "the server has {:?}", server.notes().iter().map(|note| note.text.clone()).collect::<Vec<_>>());
}

/// The script reads what the page keeps in IndexedDB, through a promise.
#[laravel::test]
async fn a_test_reads_indexed_db(app: Application) {
    app.swap(Server::default());
    let page = installed(&app).await;

    page.offline().fill("text", "Offline").press("Save note").assert_see_in("#waiting", "Offline").await;
    let waiting: Vec<Note> = page.script("outbox('readonly', (store) => store.getAll())").await;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].text, "Offline");
}

#[laravel::test]
async fn notes_that_wait_stay_with_their_person(app: Application) {
    let server = app.swap(Server::default());
    let ada = installed(&app).await;
    let grace = installed(&app).await;

    server.go_down();
    ada.fill("text", "Only Ada's").press("Save note").assert_see_in("#waiting", "Only Ada's").await;
    grace.refresh().assert_see_in("#outbox", "Every note is saved.").assert_see_nothing_in("#waiting").await;

    server.come_back();
    ada.press("Send again").assert_see_in("#saved", "Only Ada's").await;
    grace.refresh().assert_see_in("#saved", "Only Ada's").await;
}
