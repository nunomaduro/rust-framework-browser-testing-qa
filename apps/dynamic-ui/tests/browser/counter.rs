use crate::support::*;

/// Clicking + and − moves the count, within ten either way.
async fn counts(app: Application, increments: usize, decrements: usize, expected: i32) {
    let mut page = app.visit("/counter").await;
    for _ in 0..increments {
        page = page.click("#increment").await;
    }
    for _ in 0..decrements {
        page = page.click("#decrement").await;
    }

    page.assert_see_in("#count", &expected.to_string())
        .assert_see_in("#parity", if expected % 2 == 0 { "even" } else { "odd" })
        .await;
}

cases!(counts {
    starts_at_zero: (0, 0, 0),
    one_increment: (1, 0, 1),
    three_increments: (3, 0, 3),
    one_decrement: (0, 1, -1),
    up_and_down: (4, 2, 2),
    ten_increments_reach_the_limit: (10, 0, 10),
});

#[laravel::test]
async fn the_increment_button_disables_at_the_limit(app: Application) {
    let mut page = app.visit("/counter").await;
    for _ in 0..10 {
        page = page.press("#increment").await;
    }

    page.assert_button_disabled("#increment")
        .assert_button_enabled("#decrement")
        .assert_visible("#limit")
        .await;
}

#[laravel::test]
async fn a_bigger_step_reaches_the_limit_sooner(app: Application) {
    app.visit("/counter")
        .await
        .fill("step", "4")
        .press("#increment")
        .assert_see_in("#count", "4")
        .press("#increment")
        .press("#increment")
        .assert_see_in("#count", "10")
        .assert_button_disabled("#increment")
        .await;
}

#[laravel::test]
async fn a_bigger_step_reaches_the_lower_limit(app: Application) {
    app.visit("/counter")
        .await
        .fill("step", "10")
        .press("#decrement")
        .assert_see_in("#count", "-10")
        .assert_button_disabled("#decrement")
        .assert_visible("#limit")
        .await;
}

#[laravel::test]
async fn reset_returns_to_zero(app: Application) {
    app.visit("/counter")
        .await
        .press("#increment")
        .press("#increment")
        .press("Reset")
        .assert_see_in("#count", "0")
        .assert_missing("#limit")
        .await;
}

#[laravel::test]
async fn the_count_is_lost_on_reload(app: Application) {
    app.visit("/counter")
        .await
        .press("#increment")
        .assert_see_in("#count", "1")
        .refresh()
        .assert_see_in("#count", "0")
        .await;
}

#[laravel::test]
async fn reading_the_count_with_text(app: Application) {
    let page = app.visit("/counter").await.press("#increment").press("#increment").await;

    assert_eq!(page.text("#count").await, "2");
}
