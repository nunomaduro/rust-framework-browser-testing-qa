//! A popup that talks to the page that opened it. Opening it moves the test into it, and
//! `switch_to_tab(0)` goes back to the opener while it stays open. When it closes itself, the test
//! is back in the opener's tab.

use crate::support::*;

#[laravel::test]
async fn opening_the_helper_moves_the_test_into_it(app: Application) {
    app.visit("/")
        .await
        .click("Open the helper")
        .assert_path_is("/popup")
        .assert_title("Helper")
        .assert_value("greeting", "Hello")
        .await;
}

async fn greets(app: Application, greeting: &str) {
    app.visit("/")
        .await
        .click("Open the helper")
        .fill("greeting", greeting)
        .click("#send")
        .assert_see_in("#helper-status", "Sent.")
        .switch_to_tab(0)
        .assert_path_is("/")
        .assert_see_in(
            "#from-popup",
            &format!("The helper says: {greeting}").trim().to_owned(),
        )
        .assert_see_in("#popup-state", "The helper is open.")
        .assert_tab_count(2)
        .await;
}

cases!(greets {
    a_plain_greeting_reaches_the_opener: ("Hi there"),
    an_accented_greeting_reaches_the_opener: ("Olá, ça va?"),
    an_emoji_reaches_the_opener: ("Hello 👋"),
    a_right_to_left_greeting_reaches_the_opener: ("مرحبا"),
    markup_reaches_the_opener_as_text: ("<b>bold</b>"),
    a_long_greeting_reaches_the_opener: (&"hello ".repeat(30)),
    a_quote_reaches_the_opener: ("She said \"hi\""),
    an_empty_greeting_reaches_the_opener: (""),
    a_chinese_greeting_reaches_the_opener: ("你好"),
    a_number_reaches_the_opener_as_text: ("42"),
    an_ampersand_reaches_the_opener: ("Fish & chips"),
    a_greeting_with_a_tab_character_reaches_the_opener: ("tab\there"),
});

#[laravel::test]
async fn the_default_greeting_is_sent(app: Application) {
    let page = app
        .visit("/")
        .await
        .click("Open the helper")
        .click("#send")
        .await;
    close_helper(page)
        .await
        .assert_see_in("#from-popup", "The helper says: Hello")
        .await;
}

#[laravel::test]
async fn the_last_of_two_greetings_wins(app: Application) {
    let page = app
        .visit("/")
        .await
        .click("Open the helper")
        .fill("greeting", "First")
        .click("#send")
        .fill("greeting", "Second")
        .click("#send")
        .await;
    close_helper(page)
        .await
        .assert_see_in("#from-popup", "The helper says: Second")
        .await;
}

#[laravel::test]
async fn closing_without_sending_leaves_the_opener_unchanged(app: Application) {
    let page = app.visit("/").await.click("Open the helper").await;
    close_helper(page)
        .await
        .assert_see_nothing_in("#from-popup")
        .await;
}

#[laravel::test]
async fn the_helper_opens_again_after_closing(app: Application) {
    let page = app.visit("/").await.click("Open the helper").await;
    let page = close_helper(page)
        .await
        .click("Open the helper")
        .assert_path_is("/popup")
        .fill("greeting", "Again")
        .click("#send")
        .await;
    close_helper(page)
        .await
        .assert_see_in("#from-popup", "The helper says: Again")
        .await;
}

#[laravel::test]
async fn the_helper_knows_its_opener_and_name(app: Application) {
    app.visit("/")
        .await
        .click("Open the helper")
        .assert_script("window.opener.location.pathname", "/")
        .assert_script("window.name", "helper")
        .await;
}

#[laravel::test]
async fn the_helper_can_read_the_openers_page(app: Application) {
    app.visit("/")
        .await
        .click("Open the helper")
        .assert_script(
            "window.opener.document.getElementById('home-marker').textContent",
            "This is the home tab.",
        )
        .await;
}

#[laravel::test]
async fn the_opener_notes_the_helper_is_open(app: Application) {
    app.visit("/")
        .await
        .click("Open the helper")
        .switch_to_tab(0)
        .assert_see_in("#popup-state", "The helper is open.")
        .assert_see("This is the home tab.")
        .await;
}

#[laravel::test]
async fn the_opener_closes_its_helper(app: Application) {
    app.visit("/")
        .await
        .click("Open the helper")
        .assert_path_is("/popup")
        .switch_to_tab(0)
        .click("Close the helper")
        .assert_tab_count(1)
        .assert_see_in("#popup-state", "The helper is closed.")
        .assert_path_is("/")
        .await;
}

#[laravel::test]
async fn the_opener_hears_each_greeting_while_the_helper_stays_open(app: Application) {
    let mut page = app.visit("/").await.click("Open the helper").await;
    for greeting in ["One", "Two", "Three"] {
        page = page
            .switch_to_tab(1)
            .fill("greeting", greeting)
            .click("#send")
            .switch_to_tab(0)
            .assert_see_in("#from-popup", &format!("The helper says: {greeting}"))
            .await;
    }
    page.assert_tab_count(2).await;
}

#[laravel::test]
async fn the_helper_opens_again_after_the_opener_closes_it(app: Application) {
    app.visit("/")
        .await
        .click("Open the helper")
        .switch_to_tab(0)
        .click("Close the helper")
        .assert_tab_count(1)
        .click("Open the helper")
        .assert_path_is("/popup")
        .fill("greeting", "Back")
        .click("#send")
        .switch_to_tab(0)
        .assert_see_in("#from-popup", "The helper says: Back")
        .await;
}

#[laravel::test]
async fn closing_a_helper_that_never_opened(app: Application) {
    app.visit("/")
        .await
        .click("Close the helper")
        .assert_see_in("#popup-state", "The helper is closed.")
        .assert_path_is("/")
        .await;
}

#[laravel::test]
async fn a_helper_opened_by_a_script_takes_the_test_too(app: Application) {
    let page = app.visit("/").await;
    page.script("void window.open('/popup', 'helper', 'popup')")
        .await;
    page.assert_title("Helper")
        .assert_path_is("/popup")
        .assert_tab_count(2)
        .await;
}

#[laravel::test]
async fn the_helper_alone_has_no_one_to_send_to(app: Application) {
    app.visit("/popup")
        .await
        .click("#send")
        .assert_see_in("#helper-status", "There is no reading room to send to.")
        .await;
}

/// A script may close only a window that a script opened, so a tab the test opened stays.
#[laravel::test]
async fn a_tab_the_test_opened_wont_close_itself(app: Application) {
    let page = app.visit("/popup").await;
    page.script("window.close()").await;
    pause(page, 300)
        .await
        .assert_path_is("/popup")
        .assert_title("Helper")
        .await;
}

#[laravel::test]
async fn the_opener_ignores_messages_from_other_origins(app: Application) {
    let page = app.visit("/").await;
    page.script("window.dispatchEvent(new MessageEvent('message', { data: { greeting: 'forged' }, origin: 'http://evil.test' }))").await;
    // `dispatchEvent` runs the page's listener before it returns...
    page.assert_see_nothing_in("#from-popup").await;
}

#[laravel::test]
async fn the_opener_accepts_its_own_origin(app: Application) {
    let page = app.visit("/").await;
    page.script("window.dispatchEvent(new MessageEvent('message', { data: { greeting: 'local' }, origin: location.origin }))").await;
    page.assert_see_in("#from-popup", "The helper says: local")
        .await;
}

/// Opens and closes the helper with its own button six times. Several of these at once used to
/// make a close click hang, when the click was still running as the tab closed.
async fn closing_with_the_button(app: Application) {
    let mut page = app.visit("/").await;
    for round in 0..6 {
        page = page
            .click("Open the helper")
            .fill("greeting", &format!("Round {round}"))
            .click("#send")
            .click("Close me")
            .assert_path_is("/")
            .assert_see_in("#from-popup", &format!("The helper says: Round {round}"))
            .await;
    }
}

macro_rules! closing_cases {
    ($($name:ident),*) => {
        $(
            #[laravel::test]
            async fn $name(app: Application) {
                closing_with_the_button(app).await;
            }
        )*
    };
}

closing_cases!(
    closing_with_the_button_1,
    closing_with_the_button_2,
    closing_with_the_button_3,
    closing_with_the_button_4,
    closing_with_the_button_5,
    closing_with_the_button_6,
    closing_with_the_button_7,
    closing_with_the_button_8
);
