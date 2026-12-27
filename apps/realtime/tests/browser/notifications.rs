//! Notifications that arrive live: an unread badge, a toast, a list with the newest first, and
//! marking them read.

use crate::support::*;

async fn badge(app: Application, count: usize) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    for n in 1..=count {
        hub.notify("Ada", &format!("Notice {n}"));
    }

    page.assert_see_in("#badge", &count.to_string())
        .assert_data_attribute("#badge", "count", &count.to_string())
        .assert_see_in("#toast", &format!("Notice {count}"))
        .await;
}

cases!(badge {
    one_notice_shows_one: (1),
    two_notices_show_two: (2),
    five_notices_show_five: (5),
    twelve_notices_show_twelve: (12),
    three_notices_show_three: (3),
    twenty_notices_show_twenty: (20),
});

#[laravel::test]
async fn a_notice_for_someone_else_doesnt_count(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.notify("Grace", "Not for Ada");
    // Ada's own notice comes later on the same stream, so Grace's would have arrived first...
    hub.notify("Ada", "For Ada");

    page.assert_see_in("#toast", "For Ada")
        .assert_see_in("#badge", "1")
        .assert_script("window.received.filter((kind) => kind === 'notification').length", 1)
        .await;
}

#[laravel::test]
async fn a_mention_notifies_the_person_mentioned(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.post("Grace", "@Ada can you review?");

    page.assert_see_in("#badge", "1")
        .assert_see_in("#toast", "Grace mentioned you: @Ada can you review?")
        .await;
}

async fn mentions(app: Application, body: &str, notified: &[&str]) {
    let hub = app.swap(Hub::default());
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", body)
        .press("Send")
        .assert_see_in("#messages", body)
        .await;

    for name in ["Ada", "Bob", "Grace"] {
        assert_eq!(hub.unread(name), usize::from(notified.contains(&name)), "{name}'s notifications");
    }
}

cases!(mentions {
    a_mention_of_bob_notifies_bob: ("Hi @Bob", &["Bob"]),
    mentions_of_two_notify_both: ("@Bob and @Grace, look", &["Bob", "Grace"]),
    a_mention_with_punctuation_still_counts: ("Thanks, @Grace!", &["Grace"]),
    a_mention_of_yourself_notifies_no_one: ("Note to @Ada", &[]),
    an_email_address_is_not_a_mention: ("Mail bob@example.com", &[]),
    a_message_without_mentions_notifies_no_one: ("Hello all", &[]),
    a_lowercase_mention_misses_a_capitalised_name: ("@bob are you there", &[]),
    a_repeated_mention_notifies_once: ("@Bob @Bob", &["Bob"]),
    a_mention_repeated_later_notifies_once: ("@Bob hi again @Bob", &["Bob"]),
    three_mentions_with_yourself_notify_the_other_two: ("@Bob, @Grace and @Ada", &["Bob", "Grace"]),
    a_bare_at_sign_notifies_no_one: ("meet @ noon", &[]),
});

async fn toast(app: Application, text: &str) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.notify("Ada", text);

    page.assert_see_in("#toast", text).assert_not_present("#toast b").await;
}

cases!(toast {
    a_plain_notice_shows_in_the_toast: ("Deploy finished"),
    a_notice_with_markup_shows_as_text: ("<b>Build</b> failed"),
    a_notice_with_emoji_shows_in_the_toast: ("Release 🚀 is out"),
});

#[laravel::test]
async fn reading_on_the_server_lowers_the_chat_badge(app: Application) {
    let hub = app.swap(Hub::default());
    let first = hub.notify("Ada", "First");
    hub.notify("Ada", "Second");
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#badge", "2")
        .await;
    hub.mark_read("Ada", Some(first.id));
    page.assert_see_in("#badge", "1").await;
    hub.mark_read("Ada", None);

    page.assert_missing("#badge").assert_data_attribute("#badge", "count", "0").await;
}

#[laravel::test]
async fn marking_one_read_answers_with_the_unread_count(app: Application) {
    let hub = app.swap(Hub::default());
    let first = hub.notify("Ada", "First");
    hub.notify("Ada", "Second");
    hub.notify("Ada", "Third");

    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_script(&format!("post('/notifications/{}/read').then((response) => response.json()).then((data) => data.unread)", first.id), 2)
        .await;
}

#[laravel::test]
async fn marking_all_read_with_nothing_unread_answers_zero(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_script("post('/notifications/read').then((response) => response.json()).then((data) => data.unread)", 0)
        .await;
}

#[laravel::test]
async fn marking_an_already_read_notice_again_succeeds(app: Application) {
    let hub = app.swap(Hub::default());
    let notice = hub.notify("Ada", "Once");
    hub.mark_read("Ada", Some(notice.id));

    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_script(&format!("post('/notifications/{}/read').then((response) => response.status)", notice.id), 200)
        .await;
}

#[laravel::test]
async fn the_badge_survives_a_reload(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.notify("Ada", "Persistent");

    page.assert_see_in("#badge", "1").refresh().assert_see_in("#badge", "1").await;
}

#[laravel::test]
async fn the_list_shows_the_newest_first(app: Application) {
    let hub = app.swap(Hub::default());
    hub.notify("Ada", "Older");
    hub.notify("Ada", "Newer");

    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .assert_path_is("/notifications")
        .assert_see_in("#list li:first-child", "Newer")
        .assert_see_in("#list li:last-child", "Older")
        .assert_see_in("#badge", "2")
        .await;
}

#[laravel::test]
async fn an_empty_list_says_so(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .assert_see_in("#none", "You have no notifications.")
        .assert_count("#list li", 0)
        .await;
}

#[laravel::test]
async fn marking_one_read_lowers_the_badge(app: Application) {
    let hub = app.swap(Hub::default());
    hub.notify("Ada", "First");
    hub.notify("Ada", "Second");

    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .click("#list li:first-child .mark")
        .assert_see_in("#badge", "1")
        .assert_attribute_contains("#list li:first-child", "class", "read")
        .assert_not_present("#list li:first-child .mark")
        .assert_present("#list li:last-child .mark")
        .await;

    assert_eq!(hub.unread("Ada"), 1);
}

#[laravel::test]
async fn marking_all_read_clears_the_badge(app: Application) {
    let hub = app.swap(Hub::default());
    for n in 1..=3 {
        hub.notify("Ada", &format!("Notice {n}"));
    }

    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .press("Mark all as read")
        .assert_missing("#badge")
        .assert_count("#list li.read", 3)
        .assert_count("#list .mark", 0)
        .refresh()
        .assert_count("#list .mark", 0)
        .await;
}

#[laravel::test]
async fn a_notice_arriving_on_the_list_goes_on_top(app: Application) {
    let hub = app.swap(Hub::default());
    hub.notify("Ada", "Already here");
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.notify("Ada", "Just arrived");

    page.assert_see_in("#list li:first-child", "Just arrived")
        .assert_count("#list li", 2)
        .assert_see_in("#badge", "2")
        .click("#list li:first-child .mark")
        .assert_see_in("#badge", "1")
        .await;
}

#[laravel::test]
async fn the_first_notice_on_an_empty_list_hides_the_empty_note(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.notify("Ada", "Hello");

    page.assert_missing("#none").assert_see_in("#list", "Hello").await;
}

#[laravel::test]
async fn marking_read_from_the_server_updates_the_page(app: Application) {
    let hub = app.swap(Hub::default());
    let first = hub.notify("Ada", "First");
    hub.notify("Ada", "Second");
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.mark_read("Ada", Some(first.id));

    page.assert_see_in("#badge", "1")
        .assert_attribute_contains("#list li:last-child", "class", "read")
        .await;
}

#[laravel::test]
async fn marking_a_missing_notice_is_not_found(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_script("post('/notifications/999/read').then((response) => response.status)", 404)
        .await;
}

#[laravel::test]
async fn marking_someone_elses_notice_is_not_found(app: Application) {
    let hub = app.swap(Hub::default());
    let graces = hub.notify("Grace", "For Grace");
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_script(&format!("post('/notifications/{}/read').then((response) => response.status)", graces.id), 404)
        .await;
    assert_eq!(hub.unread("Grace"), 1);
}

#[laravel::test]
async fn the_chat_link_returns_to_the_chat(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .click("Chat")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
}
