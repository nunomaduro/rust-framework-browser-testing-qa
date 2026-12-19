//! The right-to-left layout: direction, mirrored order, logical margins, a field that stays left
//! to right, and an arrow that turns around.

use crate::support::*;

async fn direction(app: Application, lang: &str, direction: &str) {
    open_in(&app, lang, "/")
        .await
        .assert_script("getComputedStyle(document.body).direction", direction)
        .assert_script("getComputedStyle(document.getElementById('heading')).direction", direction)
        .await;
}

cases!(direction {
    arabic_runs_right_to_left: ("ar", "rtl"),
    english_runs_left_to_right: ("en", "ltr"),
    polish_runs_left_to_right: ("pl", "ltr"),
});

/// Whether the first link of the navigation sits to the right of the second.
const FIRST_ON_THE_RIGHT: &str = "document.getElementById('nav-home').getBoundingClientRect().left > document.getElementById('nav-book').getBoundingClientRect().left";

async fn order(app: Application, lang: &str, first_on_the_right: bool) {
    open_in(&app, lang, "/").await.assert_script(FIRST_ON_THE_RIGHT, first_on_the_right).await;
}

cases!(order {
    arabic_puts_the_first_link_on_the_right: ("ar", true),
    english_puts_the_first_link_on_the_left: ("en", false),
    german_puts_the_first_link_on_the_left: ("de", false),
});

async fn margins(app: Application, lang: &str, left: &str, right: &str) {
    open_in(&app, lang, "/")
        .await
        .assert_script("getComputedStyle(document.getElementById('facts')).marginLeft", left)
        .assert_script("getComputedStyle(document.getElementById('facts')).marginRight", right)
        .await;
}

cases!(margins {
    arabic_indents_from_the_right: ("ar", "0px", "32px"),
    english_indents_from_the_left: ("en", "32px", "0px"),
});

#[laravel::test]
async fn the_email_field_stays_left_to_right_in_arabic(app: Application) {
    open_in(&app, "ar", "/book")
        .await
        .assert_script("getComputedStyle(document.getElementById('email')).direction", "ltr")
        .assert_script("getComputedStyle(document.getElementById('name')).direction", "rtl")
        .await;
}

async fn arrow(app: Application, lang: &str, transform: &str) {
    open_in(&app, lang, "/")
        .await
        .assert_script("getComputedStyle(document.querySelector('.next-icon')).transform", transform)
        .await;
}

cases!(arrow {
    the_arrow_turns_around_in_arabic: ("ar", "matrix(-1, 0, 0, 1, 0, 0)"),
    the_arrow_points_ahead_in_english: ("en", "none"),
});

#[laravel::test]
async fn arabic_text_starts_at_the_right_edge(app: Application) {
    open_in(&app, "ar", "/")
        .await
        .assert_script(
            "(() => { const main = document.querySelector('main').getBoundingClientRect(); const range = document.createRange(); \
             range.selectNodeContents(document.getElementById('heading')); return Math.abs(range.getBoundingClientRect().right - main.right) < 2; })()",
            true,
        )
        .await;
}

#[laravel::test]
async fn switching_to_arabic_mirrors_the_page_at_once(app: Application) {
    open_in(&app, "en", "/")
        .await
        .assert_script(FIRST_ON_THE_RIGHT, false)
        .select("locale", "ar")
        .click("#switch")
        .assert_attribute(":is(html)", "dir", "rtl")
        .assert_script(FIRST_ON_THE_RIGHT, true)
        .await;
}

#[laravel::test]
async fn arabic_pages_fit_the_window(app: Application) {
    let mut page = open_in(&app, "ar", "/").await;
    for url in ["/", "/book"] {
        page = page
            .navigate(url)
            .assert_script("document.documentElement.scrollWidth <= window.innerWidth", true)
            .await;
    }
}
