use crate::support::*;

/// Content a timer reveals is waited for.
async fn appears(app: Application, id: &str, text: &str) {
    app.visit("/timers").await.assert_visible(id).assert_see_in(id, text).await;
}

cases!(appears {
    content_after_300_ms: ("#soon", "Arrived after 300 ms"),
    content_after_1500_ms: ("#later", "Arrived after 1500 ms"),
    content_after_4_seconds: ("#last", "Arrived after 4000 ms"),
});

#[laravel::test]
async fn assert_see_waits_for_late_text(app: Application) {
    app.visit("/timers").await.assert_see("Arrived after 4000 ms").await;
}

#[laravel::test]
async fn content_not_shown_yet_is_missing(app: Application) {
    app.visit("/timers").await.assert_missing("#later").assert_missing("#too-late").await;
}

#[laravel::test]
#[should_panic(expected = "the browser step `assert_visible(\"#too-late\")` failed")]
async fn content_after_seven_seconds_is_too_late(app: Application) {
    app.visit("/timers").await.assert_visible("#too-late").await;
}

#[laravel::test]
async fn removed_content_is_waited_out(app: Application) {
    app.visit("/timers")
        .await
        .assert_present("#vanishing")
        .assert_not_present("#vanishing")
        .assert_dont_see("This message goes away")
        .await;
}

#[laravel::test]
async fn a_countdown_reaches_liftoff(app: Application) {
    app.visit("/timers").await.assert_see_in("#countdown", "Liftoff").await;
}

#[laravel::test]
async fn a_disabled_button_is_clicked_once_it_unlocks(app: Application) {
    app.visit("/timers")
        .await
        .assert_button_disabled("Unlocks soon")
        .press("Unlocks soon")
        .assert_see_in("#unlocked", "Clicked once it unlocked")
        .await;
}

#[laravel::test]
async fn a_button_added_later_is_waited_for(app: Application) {
    app.visit("/timers")
        .await
        .assert_not_present("#late-button")
        .press("Late button")
        .assert_see_in("#late-result", "Late button works")
        .await;
}

#[laravel::test]
async fn a_field_added_later_is_waited_for(app: Application) {
    app.visit("/timers").await.fill("late", "typed late").assert_value("late", "typed late").await;
}

#[laravel::test]
async fn an_attribute_set_later_is_waited_for(app: Application) {
    app.visit("/timers").await.assert_data_attribute("#attribute", "state", "ready").await;
}

#[laravel::test]
async fn a_script_assertion_waits_for_its_value(app: Application) {
    app.visit("/timers").await.assert_script("document.getElementById('countdown').textContent", "Liftoff").await;
}
