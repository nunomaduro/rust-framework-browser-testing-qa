//! Each row checks that it starts clean, then leaves every kind of state behind. Rows run on the
//! same few browsers one after another, so any state that leaked would fail a later row.

use crate::support::*;

async fn starts_clean(app: Application) {
    app.visit("/isolation")
        .await
        .assert_see_in("#views", "1")
        .assert_see_in("#theme", "none")
        .assert_dont_see_in("#cookies", "theme")
        .assert_see_in("#local", "empty")
        .assert_see_in("#session", "empty")
        .assert_no_console_logs()
        .assert_no_javascript_errors()
        .press("Leave a mess")
        .assert_see_in("#local", "draft")
        .assert_see_in("#session", "step")
        .refresh()
        .assert_see_in("#views", "2")
        .assert_see_in("#theme", "dark")
        .await;
}

cases!(starts_clean {
    clean_01: (),
    clean_02: (),
    clean_03: (),
    clean_04: (),
    clean_05: (),
    clean_06: (),
    clean_07: (),
    clean_08: (),
    clean_09: (),
    clean_10: (),
    clean_11: (),
    clean_12: (),
    clean_13: (),
    clean_14: (),
    clean_15: (),
    clean_16: (),
    clean_17: (),
    clean_18: (),
    clean_19: (),
    clean_20: (),
    clean_21: (),
    clean_22: (),
    clean_23: (),
    clean_24: (),
});

/// Noisy pages, interleaved with the clean rows, so the console of one never reaches another.
async fn noisy_then_clean(app: Application, page: &str) {
    app.visit("/isolation").await.assert_no_console_logs().assert_no_javascript_errors().await;
    app.visit(&format!("/console/{page}")).await.assert_see_in("#page", page).await;
}

cases!(noisy_then_clean {
    noise_from_a_log: ("log"),
    noise_from_a_warning: ("warn"),
    noise_from_an_error: ("error"),
    noise_from_a_throw: ("throw"),
    noise_from_a_rejection: ("reject"),
    noise_from_a_timer: ("later"),
    noise_from_an_info: ("info"),
    noise_from_a_log_again: ("log"),
    noise_from_a_throw_again: ("throw"),
});

#[laravel::test]
async fn visits_in_one_test_share_cookies_and_the_session(app: Application) {
    app.visit("/isolation").await.press("Leave a mess").await;

    app.visit("/isolation")
        .await
        .assert_see_in("#views", "2")
        .assert_see_in("#theme", "dark")
        .assert_see_in("#local", "draft")
        .await;
}

#[laravel::test]
async fn a_preset_cookie_is_only_for_its_test(app: Application) {
    app.visit("/isolation").cookie("theme", "contrast").await.assert_see_in("#theme", "contrast").await;
}

#[laravel::test]
async fn the_session_starts_empty(app: Application) {
    app.visit("/isolation").await.assert_see_in("#views", "1").refresh().refresh().assert_see_in("#views", "3").await;
}
