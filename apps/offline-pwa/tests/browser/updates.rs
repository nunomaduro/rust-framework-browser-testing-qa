//! A new version of the service worker waits until the user accepts it.

use crate::support::*;

#[laravel::test]
async fn an_update_waits_for_the_user_and_then_takes_over(app: Application) {
    let server = app.swap(Server::default());
    let page = installed(&app).await;
    page.assert_see("Version 1").assert_missing("#update").await;

    server.release(2);
    page.press("Check for updates")
        .assert_visible("#update")
        .refresh()
        .assert_see("Version 1")
        .assert_visible("#update")
        .press("Update now")
        .assert_see("Version 2")
        .assert_missing("#update")
        .assert_script("caches.keys()", ["field-notes-2"])
        .await;
}

#[laravel::test]
async fn checking_without_an_update_changes_nothing(app: Application) {
    app.swap(Server::default());
    let page = installed(&app).await;

    page.press("Check for updates")
        .execute("navigator.serviceWorker.ready.then((registration) => registration.update())")
        .assert_missing("#update")
        .assert_see("Version 1")
        .await;
}

/// Both tabs reload onto the new version, since a worker controls every tab of its site.
#[laravel::test]
async fn accepting_an_update_in_one_tab_moves_the_other_to_it(app: Application) {
    let server = app.swap(Server::default());
    let page = installed(&app).await;

    server.release(2);
    page.press("Check for updates")
        .assert_visible("#update")
        .execute("void window.open('/')")
        .assert_tab_count(2)
        .assert_visible("#update")
        .press("Update now")
        .assert_see("Version 2")
        .switch_to_tab(0)
        .refresh()
        .assert_see("Version 2")
        .await;
}
