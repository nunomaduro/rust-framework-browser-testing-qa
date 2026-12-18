use crate::support::*;

#[laravel::test]
async fn a_clean_page_has_no_logs_or_errors(app: Application) {
    app.visit("/console/clean")
        .await
        .assert_see_in("#done", "Done")
        .assert_no_console_logs()
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
async fn an_unknown_console_page_is_not_found(app: Application) {
    app.visit("/console/nope").await.assert_title_contains("404").await;
}

/// Pages that only write to the console have no JavaScript errors.
async fn only_logs(app: Application, page: &str) {
    app.visit(&format!("/console/{page}")).await.assert_see_in("#done", "Done").assert_no_javascript_errors().await;
}

cases!(only_logs {
    a_log_is_not_an_error: ("log"),
    an_info_is_not_an_error: ("info"),
    a_warning_is_not_an_error: ("warn"),
    a_console_error_is_not_a_thrown_error: ("error"),
});

#[laravel::test]
#[should_panic(expected = "expected no console messages, but found 1:\n  - [log] hello from the page 42")]
async fn a_log_fails_the_console_assertion(app: Application) {
    app.visit("/console/log").await.assert_see_in("#done", "Done").assert_no_console_logs().await;
}

#[laravel::test]
#[should_panic(expected = "just so you know")]
async fn an_info_fails_the_console_assertion(app: Application) {
    app.visit("/console/info").await.assert_see_in("#done", "Done").assert_no_console_logs().await;
}

#[laravel::test]
#[should_panic(expected = "this is deprecated")]
async fn a_warning_fails_the_console_assertion(app: Application) {
    app.visit("/console/warn").await.assert_see_in("#done", "Done").assert_no_console_logs().await;
}

#[laravel::test]
#[should_panic(expected = "something went wrong")]
async fn a_console_error_fails_the_console_assertion(app: Application) {
    app.visit("/console/error").await.assert_see_in("#done", "Done").assert_no_console_logs().await;
}

#[laravel::test]
#[should_panic(expected = "boom at load")]
async fn a_throw_at_load_fails_the_error_assertion(app: Application) {
    app.visit("/console/throw").await.assert_see_in("#done", "Thrown").assert_no_javascript_errors().await;
}

#[laravel::test]
#[should_panic(expected = "thrown from a timer")]
async fn a_throw_from_a_timer_fails_once_it_happens(app: Application) {
    app.visit("/console/later").await.assert_see_in("#done", "Later").assert_no_javascript_errors().await;
}

#[laravel::test]
#[should_panic(expected = "nobody caught this")]
async fn an_unhandled_rejection_fails_the_error_assertion(app: Application) {
    app.visit("/console/reject").await.assert_see_in("#done", "Done").assert_no_javascript_errors().await;
}

#[laravel::test]
#[should_panic(expected = "clicked the button")]
async fn a_log_from_a_click_fails_the_console_assertion(app: Application) {
    app.visit("/console/clean")
        .await
        .assert_no_console_logs()
        .press("Log a click")
        .assert_see_in("#done", "Clicked")
        .assert_no_console_logs()
        .await;
}

#[laravel::test]
#[should_panic(expected = "the click failed")]
async fn a_throw_from_a_click_fails_the_error_assertion(app: Application) {
    app.visit("/console/clean")
        .await
        .assert_no_javascript_errors()
        .press("Throw on click")
        .assert_see_in("#done", "Thrown")
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
#[should_panic(expected = "boom at load")]
async fn errors_accumulate_across_the_pages_of_a_test(app: Application) {
    app.visit("/console/throw").await.navigate("/console/clean").assert_see_in("#done", "Done").assert_no_javascript_errors().await;
}

#[laravel::test]
#[should_panic(expected = "hello from the page 42")]
async fn logs_accumulate_across_the_pages_of_a_test(app: Application) {
    app.visit("/console/log").await.navigate("/console/clean").refresh().assert_see_in("#done", "Done").assert_no_console_logs().await;
}

#[laravel::test]
#[should_panic(expected = "found 2")]
async fn every_log_is_counted(app: Application) {
    app.visit("/console/clean")
        .await
        .press("Log a click")
        .press("Log a click")
        .assert_see_in("#done", "Clicked")
        .assert_no_console_logs()
        .await;
}

#[laravel::test]
#[should_panic(expected = "Console errors:")]
async fn a_failure_report_lists_the_console_errors(app: Application) {
    app.visit("/console/error").await.assert_see("Not on the page").await;
}

#[laravel::test]
#[should_panic(expected = "JavaScript errors:")]
async fn a_failure_report_lists_the_javascript_errors(app: Application) {
    app.visit("/console/throw").await.assert_see("Not on the page").await;
}

#[laravel::test]
async fn an_error_page_doesnt_stop_later_steps(app: Application) {
    app.visit("/console/throw")
        .await
        .assert_see_in("#page", "throw")
        .press("Log a click")
        .assert_see_in("#done", "Clicked")
        .await;
}
