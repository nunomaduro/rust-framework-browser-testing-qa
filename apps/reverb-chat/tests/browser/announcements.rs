//! A public channel, which anyone may listen to.

use crate::support::*;

#[laravel::test(app = app)]
async fn an_announcement_reaches_every_open_page(app: Application) {
    let ada = user("Ada", "design").await;
    let guest = app.visit("/").assert_see("Listening for announcements.").await;
    let ada = app.visit("/").acting_as(&ada).assert_see("Listening for announcements.").await;

    announce("Lunch is ready").await;

    guest.assert_see_in("#announcements", "Lunch is ready").assert_count("#announcements li", 1).await;
    ada.assert_see_in("#announcements", "Lunch is ready").assert_count("#announcements li", 1).await;
}

#[laravel::test(app = app)]
async fn announcements_arrive_in_order(app: Application) {
    let guest = app.visit("/").assert_see("Listening for announcements.").await;

    for number in 1..=20 {
        announce(&format!("Number {number}")).await;
    }

    guest.assert_count("#announcements li", 20).await;
    let numbers: Vec<String> = guest
        .script("[...document.querySelectorAll('#announcements li')].map((item) => item.textContent)")
        .await;
    assert_eq!(numbers, (1..=20).map(|number| format!("Number {number}")).collect::<Vec<_>>());
}

/// Reverb reads the browser's `Origin` header, so the page has to keep the host it was opened on.
#[laravel::test(app = app_with_an_origin)]
async fn a_server_that_checks_origins_accepts_the_applications_host(app: Application) {
    let guest = app
        .visit("/")
        .assert_host_is("chat.localhost")
        .assert_see("Listening for announcements.")
        .await;

    announce("Lunch is ready").await;

    guest.assert_see_in("#announcements", "Lunch is ready").await;
}

#[laravel::test(app = app_with_an_origin)]
async fn a_server_that_checks_origins_refuses_another_host(app: Application) {
    app.visit("http://old.chat.localhost/")
        .assert_host_is("old.chat.localhost")
        .assert_data_attribute("#connection", "status", "disconnected")
        .assert_see_nothing_in("#subscribed")
        .await;
}
