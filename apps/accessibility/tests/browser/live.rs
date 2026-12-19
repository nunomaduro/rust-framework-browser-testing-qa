//! Live regions that exist, empty, before their message arrives, a busy state while it loads, and
//! a character count announced as you type.

use crate::support::*;

#[laravel::test]
async fn the_regions_wait_empty(app: Application) {
    app.visit("/live")
        .await
        .assert_present("#polite")
        .assert_present("#assertive")
        .assert_see_nothing_in("#polite")
        .assert_see_nothing_in("#assertive")
        .assert_aria_attribute("#polite", "live", "polite")
        .assert_aria_attribute("#assertive", "live", "assertive")
        .assert_see_in("#announcements", "0")
        .await;
}

async fn checks(app: Application, night: &str, region: &str, message: &str, other: &str) {
    app.visit("/live")
        .await
        .select("night", night)
        .click("Check availability")
        .assert_see_in(region, message)
        .assert_see_nothing_in(other)
        .assert_aria_attribute("#results", "busy", "false")
        .await;
}

cases!(checks {
    monday_is_announced_politely: ("monday", "#polite", "3 rooms left on Monday.", "#assertive"),
    a_sold_out_friday_is_announced_politely: ("friday", "#polite", "Sold out on Friday.", "#assertive"),
    the_last_room_is_announced_politely: ("saturday", "#polite", "1 room left on Saturday.", "#assertive"),
    an_error_is_announced_assertively: ("yesterday", "#assertive", "You can't book a night in the past.", "#polite"),
});

#[laravel::test]
async fn the_results_are_busy_while_loading(app: Application) {
    app.visit("/live")
        .await
        .click("Check availability")
        .assert_aria_attribute("#results", "busy", "true")
        .assert_button_disabled("Check availability")
        .assert_aria_attribute("#results", "busy", "false")
        .assert_button_enabled("Check availability")
        .await;
}

#[laravel::test]
async fn a_second_check_replaces_the_first(app: Application) {
    app.visit("/live")
        .await
        .click("Check availability")
        .assert_see_in("#polite", "Monday")
        .select("night", "yesterday")
        .click("Check availability")
        .assert_see_in("#assertive", "past")
        .assert_see_nothing_in("#polite")
        .await;
}

#[laravel::test]
async fn each_change_of_the_regions_counts(app: Application) {
    app.visit("/live")
        .await
        .click("Check availability")
        .assert_see_in("#polite", "Monday")
        .assert_see_in("#announcements", "1")
        .click("Check availability")
        .assert_aria_attribute("#results", "busy", "false")
        .assert_see_in("#announcements", "3")
        .await;
}

async fn counts(app: Application, text: &str, left: &str) {
    app.visit("/live")
        .await
        .type_slowly("message", text)
        .assert_see_in("#message-count", left)
        .await;
}

cases!(counts {
    one_letter_leaves_39: ("a", "39 characters left"),
    thirty_nine_letters_leave_one: (&"a".repeat(39), "1 character left"),
});

#[laravel::test]
async fn the_count_follows_a_fill(app: Application) {
    app.visit("/live")
        .await
        .fill("message", "Hello there")
        .assert_see_in("#message-count", "29 characters left")
        .assert_aria_attribute("message", "describedby", "message-count")
        .await;
}

#[laravel::test]
async fn the_limit_stops_typing(app: Application) {
    app.visit("/live")
        .await
        .fill("message", &"b".repeat(40))
        .type_slowly("message", "c")
        .assert_value("message", &"b".repeat(40))
        .assert_see_in("#message-count", "0 characters left")
        .await;
}
