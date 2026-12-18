use crate::support::*;

#[laravel::test]
async fn the_first_request_fails(app: Application) {
    app.visit("/flaky")
        .await
        .assert_see_in("#message", "Failed (503): Try again")
        .assert_visible("#retry")
        .await;
}

#[laravel::test]
async fn retrying_loads_the_data(app: Application) {
    app.visit("/flaky")
        .await
        .press("Retry")
        .assert_see_in("#message", "Loaded on try 2")
        .assert_missing("#retry")
        .await;
}

#[laravel::test]
async fn a_refresh_after_the_failure_loads_the_data(app: Application) {
    app.visit("/flaky").await.assert_see("Failed (503)").refresh().assert_see_in("#message", "Loaded on try 2").await;
}

#[laravel::test]
async fn each_test_starts_with_a_failing_request(app: Application) {
    app.visit("/flaky").await.assert_see("Failed (503)").assert_dont_see("Loaded").await;
}

#[laravel::test]
async fn a_slow_fetch_then_a_redirect_from_script(app: Application) {
    app.visit("/flaky")
        .await
        .press("Sign and continue")
        .assert_path_is("/saved")
        .assert_see_in("#saved", "Saved: Signed")
        .await;
}

#[laravel::test]
async fn the_sign_button_says_it_is_working(app: Application) {
    app.visit("/flaky").await.press("Sign and continue").assert_see("Signing...").assert_path_is("/saved").await;
}

/// Each home page link reaches its page.
async fn links(app: Application, href: &str, title: &str) {
    app.visit("/").await.click(&format!("a[href='{href}']")).assert_path_is(href).assert_title(title).await;
}

cases!(links {
    the_home_reaches_the_feed: ("/feed", "Feed (5)"),
    the_home_reaches_the_job: ("/poll", "Job"),
    the_home_reaches_live_updates: ("/stream", "Live updates"),
    the_home_reaches_the_timers: ("/timers", "Timers"),
    the_home_reaches_the_search: ("/search", "Fruit search"),
    the_home_reaches_flaky_data: ("/flaky", "Flaky data"),
});
