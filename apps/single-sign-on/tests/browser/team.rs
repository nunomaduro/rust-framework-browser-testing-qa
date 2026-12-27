//! Many requests to Acme ID at once, a page of megabytes from it, and a page that needs it while
//! it's down.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use crate::support::*;

#[laravel::test]
async fn thirty_pictures_come_from_acme_id_at_once(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/team").await;

    // The visit waited for the page to load, pictures and all...
    assert_eq!(page.text("#loaded").await, "30 of 30 pictures loaded");
    page.assert_count("#people img", 30)
        .assert_no_broken_images()
        .assert_script("[...document.images].every((picture) => picture.naturalWidth === 64)", true)
        .assert_see_in("@person-30", "Sophie Wilson")
        .assert_no_smoke()
        .await;

    let asked: HashSet<String> = (1..=30).map(|number| format!("/avatars/{number}.svg")).collect();
    assert!(asked.iter().all(|path| outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == *path).count() == 1));
    let named = outside.world.calls.lock().unwrap().iter().find(|call| call.party == Party::Identity && call.path == "/avatars/4.svg").cloned().unwrap();
    assert_eq!(named.input("name"), "Katherine Johnson");
    assert!(named.headers.get("referer").is_some_and(|referer| referer.starts_with("http://localhost/")));
}

#[laravel::test]
async fn a_page_of_megabytes_from_acme_id_opens_and_leads_back(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app
        .visit("/team")
        .click("Open the whole company directory on Acme ID")
        .assert_url_is(&format!("http://127.0.0.1:{}/directory", outside.identity))
        .assert_see_in("#end", &format!("End of the directory: {DIRECTORY_SIZE} people."))
        .assert_count("#directory tr", DIRECTORY_SIZE)
        .assert_see("employee20000@acme.test")
        .assert_dont_see("employee20001@acme.test")
        .await;
    assert!(page.content().await.len() > 1_500_000);

    page.click("Back to Workbench")
        .assert_url_is("http://localhost/team")
        .assert_see_in("#loaded", "30 of 30 pictures loaded")
        .back()
        .assert_see_in("#end", "End of the directory")
        .await;
}

#[laravel::test]
async fn the_team_page_opens_without_its_pictures_while_acme_id_is_down(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    let down = closed_port();
    app.swap(Partners { identity: format!("http://127.0.0.1:{}", down.port), ..outside.partners() });

    // A test's first visit also waits for a free browser, so the clock starts on a page that is open.
    let page = app.visit("/").await;
    let started = Instant::now();
    page.navigate("/team").await;

    assert_eq!(page.text("#loaded").await, "0 of 30 pictures loaded, 30 failed");
    assert!(started.elapsed() < Duration::from_secs(5), "the team page took {:?}", started.elapsed());
    page.assert_see_in("@person-1", "Ada Lovelace")
        .assert_no_javascript_errors()
        .click("Dashboard")
        .assert_path_is("/")
        .await;
}
