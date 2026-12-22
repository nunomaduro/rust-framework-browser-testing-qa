//! Two people, each in a browser of their own, in one test: the test's application and a second
//! application on the same hub.

use crate::support::*;

#[laravel::test]
async fn each_sees_the_other_online(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    ada.assert_see_in("#online", "Ada, Bob").await;
    bob.assert_see_in("#online", "Ada, Bob").await;
}

#[laravel::test]
async fn a_message_reaches_the_other_browser(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    ada.fill("body", "Hi Bob").press("Send").await;
    bob.assert_see_in("#messages", "Ada: Hi Bob").await;
}

async fn reaches(app: Application, body: &str) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    ada.fill("body", body).press("Send").await;
    bob.assert_see_in("#messages", body).assert_count("#messages li", 1).await;
}

cases!(reaches {
    an_emoji_reaches_the_other_browser: ("Ça va 👍"),
    markup_reaches_the_other_browser_as_text: ("<b>bold?</b>"),
    right_to_left_text_reaches_the_other_browser: ("مرحبا"),
    a_full_length_message_reaches_the_other_browser: (&"z".repeat(280)),
});

#[laravel::test]
async fn a_reply_comes_back(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    ada.fill("body", "Ping").press("Send").await;
    bob.assert_see_in("#messages", "Ada: Ping").fill("body", "Pong").press("Send").await;
    ada.assert_see_in("#messages li:last-child", "Bob: Pong").await;
}

#[laravel::test]
async fn both_browsers_keep_the_same_order(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    for n in 1..=3 {
        ada.fill("body", &format!("Ada {n}")).press("Send").await;
        bob.assert_see_in("#messages li:last-child", &format!("Ada {n}"))
            .fill("body", &format!("Bob {n}"))
            .press("Send")
            .await;
        ada.assert_see_in("#messages li:last-child", &format!("Bob {n}")).await;
    }
    let order = "[...document.querySelectorAll('#messages li')].map((item) => item.textContent).join(' | ')";
    let ada_order: String = ada.script(order).await;
    let bob_order: String = bob.script(order).await;

    assert_eq!(ada_order, bob_order);
    assert_eq!(ada_order, "Ada: Ada 1 | Bob: Bob 1 | Ada: Ada 2 | Bob: Bob 2 | Ada: Ada 3 | Bob: Bob 3");
}

#[laravel::test]
async fn a_mention_lights_up_the_other_badge(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    ada.fill("body", "@Bob lunch?").press("Send").await;
    bob.assert_see_in("#badge", "1")
        .assert_see_in("#toast", "Ada mentioned you: @Bob lunch?")
        .await;
    ada.assert_missing("#badge").await;
}

#[laravel::test]
async fn the_other_person_reads_the_mention(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    ada.fill("body", "@Bob see this").press("Send").await;
    bob.assert_see_in("#badge", "1")
        .click("#bell")
        .assert_see_in("#list", "Ada mentioned you: @Bob see this")
        .click("#list .mark")
        .assert_missing("#badge")
        .await;
    assert_eq!(pair.hub.unread("Bob"), 0);
}

#[laravel::test]
async fn reading_in_one_browser_clears_the_badge_in_the_other(app: Application) {
    let pair = pair(&app).await;
    pair.hub.notify("Ada", "Deploy finished");
    let laptop = app.visit("/");
    laptop.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#badge", "1")
        .await;
    let phone = pair.other.visit("/");
    phone.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#badge", "1")
        .await;

    phone.click("#bell").press("Mark all as read").assert_missing("#badge").await;
    laptop.assert_missing("#badge").await;
}

#[laravel::test]
async fn reading_one_notice_shows_on_the_other_list(app: Application) {
    let pair = pair(&app).await;
    let notice = pair.hub.notify("Ada", "Review the release");
    let laptop = app.visit("/");
    laptop.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let phone = pair.other.visit("/");
    phone.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .click("#bell")
        .click(&format!(".mark[data-id='{}']", notice.id))
        .assert_missing("#badge")
        .await;
    laptop.assert_missing("#badge")
        .assert_attribute_contains(&format!("#list li[data-id='{}']", notice.id), "class", "read")
        .assert_not_present(".mark")
        .await;
}

#[laravel::test]
async fn one_person_online_in_two_browsers_counts_once(app: Application) {
    let pair = pair(&app).await;
    let laptop = app.visit("/");
    laptop.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    pair.other.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    laptop.assert_see_in("#online", "Ada").assert_dont_see_in("#online", "Ada, Ada").await;
    assert_eq!(pair.hub.online(), ["Ada"]);
}

#[laravel::test]
async fn leaving_in_one_browser_keeps_the_other_online(app: Application) {
    let pair = pair(&app).await;
    let laptop = app.visit("/");
    laptop.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    laptop.assert_see_in("#online", "Ada, Bob").await;

    bob.navigate("/").assert_see("Join the chat").await;
    laptop.assert_see_in("#online", "Ada").assert_dont_see_in("#online", "Bob").await;
}

#[laravel::test]
async fn typing_shows_in_the_other_browser(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .type_in_slowly("body", "Hel")
        .await;
    ada.assert_see_in("#typing", "Bob is typing…").await;
    bob.press("Send").await;
    ada.assert_see_nothing_in("#typing").assert_see_in("#messages", "Bob: Hel").await;
}

#[laravel::test]
async fn a_late_joiner_sees_the_history(app: Application) {
    let pair = pair(&app).await;
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", "Before Bob")
        .press("Send")
        .assert_see_in("#messages", "Before Bob")
        .await;

    pair.other.visit("/")
        .fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#messages", "Ada: Before Bob")
        .await;
}

#[laravel::test]
async fn the_server_and_two_people_talk_at_once(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    pair.hub.post("Server", "Maintenance at noon");
    ada.assert_see_in("#messages", "Server: Maintenance at noon").await;
    bob.assert_see_in("#messages", "Server: Maintenance at noon").await;
    ada.fill("body", "Noted").press("Send").await;
    bob.assert_see_in("#messages li:last-child", "Ada: Noted").await;
}

#[laravel::test]
async fn sessions_stay_apart_between_the_browsers(app: Application) {
    let pair = pair(&app).await;
    let ada = app.visit("/");
    ada.fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    let bob = pair.other.visit("/");
    bob.fill("name", "Bob")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;

    ada.assert_see_in("#me", "Ada").await;
    bob.assert_see_in("#me", "Bob").await;
}
