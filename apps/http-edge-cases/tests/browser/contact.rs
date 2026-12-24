//! The contact page as a visitor uses it: links that open other programs, the form, and the
//! "acknowledge" button that answers `204`.

use crate::support::*;

#[laravel::test]
async fn a_message_with_a_mistake_comes_back_to_be_corrected(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/contact").await;

    // The browser checks the address itself, so the mistake that reaches the server is the empty message...
    page.fill("Email", "dana@example.com")
        .select("Topic", "An outage")
        .press("Send the message")
        .assert_path_is("/contact")
        .assert_count(".error", 1)
        .assert_see_in(".error", "message")
        .assert_value("Email", "dana@example.com")
        .assert_selected("Topic", "outage")
        .await;
    assert!(portal.state().messages.is_empty());

    page.fill("Message", "Webhooks arrive 40 minutes late.")
        .press("Send the message")
        .assert_see("Thanks. We'll answer dana@example.com within a day.")
        .assert_see("We've had 1 messages today.")
        .assert_value("Message", "")
        .await;
    let message = portal.state().messages[0].clone();
    assert_eq!(
        (message.email.as_str(), message.topic.as_str(), message.body.as_str()),
        ("dana@example.com", "outage", "Webhooks arrive 40 minutes late.")
    );
}

#[laravel::test]
#[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
async fn a_visitor_tries_the_links_writes_a_message_and_acknowledges(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/contact").await;
    let started = Instant::now();

    // The email and phone links open other programs, so the visitor copies the address instead...
    page.click("@email")
        .click("@phone")
        .press("Copy the address")
        .assert_see_in("#copied", "Copied support@beacon.test")
        .assert_tab_count(1)
        .await;
    page.fill("Email", "dana@example.com")
        .select("Topic", "billing")
        .fill("Message", "Invoice 1042 charges us twice.")
        .press("Send the message")
        .assert_see("Thanks. We'll answer dana@example.com within a day.")
        .await;
    // The button's `204` changes nothing on the page, which a reload then shows...
    page.press("Acknowledge the incident")
        .press("Copy the address")
        .assert_see_in("#copied", "Copied support@beacon.test")
        .assert_see_in("#acknowledged", "0")
        .assert_see("Thanks.")
        .refresh()
        .assert_see_in("#acknowledged", "1")
        .assert_dont_see("Thanks.")
        .await;

    assert_eq!(portal.state().messages.len(), 1);
    assert_eq!(portal.state().acknowledged, 1);
    assert_eq!(portal.statuses("/contact"), [200, 302, 200, 200]);
    let took = started.elapsed();
    assert!(took < QUICK * 2, "the visit took {took:?}");
}
